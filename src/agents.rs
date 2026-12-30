//! Coding agents on this PC: which need you, which are working, which are done.
//! Reads the status files Claude Code, Codex and Antigravity already keep. Changes nothing of theirs.

use crate::icons;
use crate::notify::{tell, tidy, Face, Go, Notice};
use crate::state::*;
use serde_json::Value;
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use windows::core::BOOL;
use windows::Win32::Foundation::{CloseHandle, FILETIME, HWND, LPARAM};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Claude,
    Codex,
    Antigravity,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Claude => "Claude",
            Kind::Codex => "Codex",
            Kind::Antigravity => "Antigravity",
        }
    }
}
/// In the order they are listed.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Mood {
    Needs,
    Works,
    Done,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Agent {
    pub id: String,
    pub kind: Kind,
    pub mood: Mood,
    pub title: String,
    pub project: String,
    /// What it is doing or asking, with an icon.
    pub detail: (&'static str, String),
    /// When this state began, in milliseconds since 1970.
    pub since: u64,
    /// The agent's process, when known.
    pub pid: Option<u32>,
}

/// Finished work is listed this long.
const KEEP: u64 = 12 * 3600 * 1000;

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn last_part(path: &str) -> String {
    path.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or("").to_string()
}

/// A tool call in a few plain words.
fn describe(tool: &str, input: &Value) -> (&'static str, String) {
    let s = |k: &str| input[k].as_str().filter(|s| !s.trim().is_empty());
    let file = || last_part(s("file_path").or(s("notebook_path")).unwrap_or("a file"));
    match tool {
        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => (icons::PENCIL, format!("Editing {}", file())),
        "Read" => (icons::FILE, format!("Reading {}", file())),
        "Bash" | "PowerShell" => (
            icons::TERMINAL,
            match s("description") {
                Some(d) => d.to_string(),
                None => format!("Running {}", s("command").and_then(|c| c.split_whitespace().next()).map(last_part).unwrap_or("a command".into())),
            },
        ),
        "Grep" | "Glob" | "ToolSearch" => (icons::FILE, "Searching".into()),
        "WebSearch" | "WebFetch" => (icons::GLOBE, "Looking on the web".into()),
        "Task" | "Agent" => (icons::GRID, s("description").map_or("Running a helper".into(), |d| format!("Helper: {d}"))),
        _ => {
            // mcp__server__tool_name
            let t = tool.rsplit("__").next().unwrap_or(tool).replace('_', " ");
            (icons::TERMINAL, format!("Using {t}"))
        }
    }
}

/// The last tool in a Claude transcript since the user last wrote: (name, description).
fn claude_activity(tail: &str) -> Option<(String, (&'static str, String))> {
    for l in tail.lines().rev() {
        let Ok(d) = serde_json::from_str::<Value>(l) else { continue };
        let c = &d["message"]["content"];
        match d["type"].as_str() {
            Some("assistant") => {
                if let Some(b) = c.as_array().and_then(|a| a.iter().rev().find(|b| b["type"] == "tool_use")) {
                    let n = b["name"].as_str()?;
                    return Some((n.into(), describe(n, &b["input"])));
                }
            }
            Some("user") if d["isMeta"] != true => {
                if !c.as_array().is_some_and(|a| a.iter().any(|b| b["type"] == "tool_result")) {
                    return None;
                }
            }
            _ => {}
        }
    }
    None
}

/// One of Claude Code's session files, plus the end of its transcript.
fn claude_agent(v: &Value, tail: &str, now: u64) -> Option<Agent> {
    let ms = |k: &str| v[k].as_u64();
    let since = ms("statusUpdatedAt").or(ms("updatedAt"))?;
    let act = claude_activity(tail);
    let asks = act.as_ref().is_some_and(|a| a.0 == "AskUserQuestion");
    let (mood, detail, since) = match v["status"].as_str()? {
        "waiting" | "blocked" => {
            let why = v["waitingFor"].as_str().unwrap_or("");
            let text = match (&act, why) {
                _ if asks || why == "input needed" => "Has a question for you".into(),
                (Some((t, _)), w) if w.contains("permission") || w.contains("approve") => format!("Allow {}?", t.rsplit("__").next().unwrap_or(t).replace('_', " ")),
                (_, w) if w.contains("permission") || w.contains("approve") => "Asks for permission".into(),
                _ => "Waiting for you".into(),
            };
            (Mood::Needs, (icons::BELL, text), since)
        }
        "busy" | "working" | "shell" => {
            if asks {
                (Mood::Needs, (icons::BELL, "Has a question for you".into()), since)
            } else {
                let start = ms("promptedAt").unwrap_or(since);
                (Mood::Works, act.map_or((icons::DOTS, "Thinking".into()), |a| a.1), start)
            }
        }
        "idle" | "done" => {
            // Opened but never asked anything.
            ms("promptedAt")?;
            (Mood::Done, (icons::CHECK, String::new()), since)
        }
        _ => return None,
    };
    if mood == Mood::Done && now.saturating_sub(since) > KEEP {
        return None;
    }
    let project = last_part(v["cwd"].as_str().unwrap_or(""));
    Some(Agent {
        id: v["sessionId"].as_str()?.into(),
        kind: Kind::Claude,
        mood,
        title: v["name"].as_str().filter(|s| !s.is_empty()).unwrap_or(&project).into(),
        project,
        detail,
        since,
        pid: ms("pid").map(|p| p as u32),
    })
}

/// State, detail and start time from the end of a Codex log.
fn codex_state(tail: &str) -> Option<(Mood, (&'static str, String), u64)> {
    let mut detail = None;
    let mut answered = false;
    for l in tail.lines().rev() {
        let Ok(d) = serde_json::from_str::<Value>(l) else { continue };
        let p = &d["payload"];
        let secs = |k: &str| p[k].as_f64().map_or(0, |s| (s * 1000.0) as u64);
        match p["type"].as_str().unwrap_or("") {
            "task_complete" => return Some((Mood::Done, (icons::CHECK, String::new()), secs("completed_at"))),
            "turn_aborted" => return Some((Mood::Done, (icons::CLOSE, "Stopped".into()), secs("completed_at"))),
            "task_started" => {
                let (m, t) = detail.unwrap_or((Mood::Works, (icons::DOTS, "Thinking".to_string())));
                return Some((m, t, secs("started_at")));
            }
            "function_call_output" | "custom_tool_call_output" => answered = true,
            "function_call" | "custom_tool_call" if detail.is_none() => {
                detail = Some(match p["name"].as_str().unwrap_or("") {
                    "request_user_input" if !answered => (Mood::Needs, (icons::BELL, "Has a question for you".into())),
                    "apply_patch" => (Mood::Works, (icons::PENCIL, "Editing files".into())),
                    _ => (Mood::Works, (icons::TERMINAL, "Running a command".into())),
                });
            }
            _ => {}
        }
    }
    None
}

/// The last `max` bytes, from the start of a line.
fn tail(path: &Path, max: u64) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    let from = len.saturating_sub(max);
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut b = vec![];
    f.take(max).read_to_end(&mut b).ok()?;
    let s = String::from_utf8_lossy(&b);
    Some(if from > 0 { s.split_once('\n').map_or(String::new(), |x| x.1.into()) } else { s.into() })
}

/// Is this the very process that wrote the file, not a later one with the same number?
fn alive(pid: u32, started: Option<u64>) -> bool {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let (mut a, mut b, mut c, mut d) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
        let ok = GetProcessTimes(h, &mut a, &mut b, &mut c, &mut d).is_ok();
        let mut code = 0;
        let running = GetExitCodeProcess(h, &mut code).is_ok() && code == 259;
        let _ = CloseHandle(h);
        let made = ((a.dwHighDateTime as u64) << 32) | a.dwLowDateTime as u64;
        // Times are in units of 100 ns; allow a second.
        ok && running && started.is_none_or(|s| s.abs_diff(made) < 10_000_000)
    }
}

#[derive(Default)]
struct Reader {
    /// Log tails, re-read only when the file grows.
    tails: HashMap<PathBuf, (SystemTime, u64, String)>,
    logs: HashMap<String, Option<PathBuf>>,
    /// Codex log: thread id and folder, or None for a helper thread.
    heads: HashMap<PathBuf, Option<(String, String)>>,
    agy: crate::agy::Tasks,
}

impl Reader {
    fn tail(&mut self, p: &Path) -> String {
        let Ok(m) = p.metadata() else { return String::new() };
        let key = (m.modified().unwrap_or(UNIX_EPOCH), m.len());
        if let Some((a, b, s)) = self.tails.get(p) {
            if (*a, *b) == key {
                return s.clone();
            }
        }
        let s = tail(p, 512 * 1024).unwrap_or_default();
        self.tails.insert(p.into(), (key.0, key.1, s.clone()));
        s
    }

    /// Claude names a project's folder after its path, with other characters as dashes.
    fn log_of(&mut self, root: &Path, id: &str, cwd: &str) -> Option<PathBuf> {
        if let Some(Some(p)) = self.logs.get(id) {
            return Some(p.clone());
        }
        let name = format!("{id}.jsonl");
        let dir: String = cwd.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        let p = Some(root.join(dir).join(&name)).filter(|p| p.exists()).or_else(|| {
            // Look everywhere once.
            if self.logs.contains_key(id) {
                return None;
            }
            std::fs::read_dir(root).ok()?.flatten().map(|d| d.path().join(&name)).find(|p| p.exists())
        });
        self.logs.insert(id.into(), p.clone());
        p
    }

    fn claude(&mut self, home: &Path, now: u64, out: &mut Vec<Agent>) {
        let Ok(dir) = std::fs::read_dir(home.join(".claude/sessions")) else { return };
        for e in dir.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")) {
            // The file may be half written; the next look a second later gets it.
            let Some(v) = std::fs::read_to_string(&e).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) else { continue };
            let Some(pid) = v["pid"].as_u64() else { continue };
            if v["spare"] == true || !alive(pid as u32, v["procStart"].as_str().and_then(|s| s.parse().ok())) {
                continue;
            }
            let id = v["sessionId"].as_str().unwrap_or("");
            let log = self.log_of(&home.join(".claude/projects"), id, v["cwd"].as_str().unwrap_or(""));
            let t = log.map(|p| self.tail(&p)).unwrap_or_default();
            out.extend(claude_agent(&v, &t, now));
        }
    }

    fn codex(&mut self, home: &Path, now: u64, out: &mut Vec<Agent>) {
        let root = home.join(".codex/sessions");
        let newest = |p: &Path, n: usize| -> Vec<PathBuf> {
            let mut v: Vec<_> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
            v.sort();
            v.into_iter().rev().take(n).collect()
        };
        // Year, month and day folders; the last week with any use.
        let days: Vec<_> = newest(&root, 2).iter().flat_map(|y| newest(y, 2)).flat_map(|m| newest(&m, 7)).take(7).collect();
        let mut names: Option<HashMap<String, String>> = None;
        for f in days.iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten() {
            let p = f.path();
            let age = f.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(0, |d| d.as_millis() as u64);
            if age > KEEP || p.extension().is_none_or(|x| x != "jsonl") {
                continue;
            }
            let head = self.heads.entry(p.clone()).or_insert_with(|| {
                use std::io::BufRead;
                let mut l = String::new();
                std::io::BufReader::new(std::fs::File::open(&p).ok()?).read_line(&mut l).ok()?;
                let v: Value = serde_json::from_str(&l).ok()?;
                let m = &v["payload"];
                // Helper threads carry details in `source`; people's own threads a plain name.
                m["source"].as_str()?;
                Some((m["id"].as_str()?.into(), m["cwd"].as_str().unwrap_or("").into()))
            });
            let Some((id, cwd)) = head.clone() else { continue };
            let t = self.tail(&p);
            let Some((mood, detail, since)) = codex_state(&t) else { continue };
            // Closed in the middle of something.
            if mood != Mood::Done && age > 10 * 60 * 1000 {
                continue;
            }
            if mood == Mood::Done && now.saturating_sub(since) > KEEP {
                continue;
            }
            let names = names.get_or_insert_with(|| {
                let s = tail(&home.join(".codex/session_index.jsonl"), 512 * 1024).unwrap_or_default();
                s.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter_map(|v| Some((v["id"].as_str()?.to_string(), v["thread_name"].as_str()?.to_string()))).collect()
            });
            let project = last_part(&cwd);
            out.push(Agent { title: names.get(&id).cloned().unwrap_or_else(|| project.clone()), id, kind: Kind::Codex, mood, project, detail, since, pid: None });
        }
    }

    fn all(&mut self, home: &Path, now: u64) -> Vec<Agent> {
        let mut v = vec![];
        self.claude(home, now, &mut v);
        self.codex(home, now, &mut v);
        v.extend(self.agy.read(home, now, KEEP, || !processes("antigravity").0.is_empty()));
        v.sort_by(|a, b| a.mood.partial_cmp(&b.mood).unwrap().then(b.since.cmp(&a.since)));
        self.tails.retain(|p, _| p.exists());
        v
    }
}

/// Notices when an agent is done or needs the person. What was so at the first look is no news.
#[derive(Default)]
struct News {
    was: Option<HashMap<String, Mood>>,
    /// Done at the last look. Some only pause for a moment between two steps.
    ending: HashMap<String, u64>,
}
impl News {
    fn look(&mut self, l: &[Agent]) -> Vec<Agent> {
        let Some(was) = &mut self.was else {
            self.was = Some(l.iter().map(|a| (a.id.clone(), a.mood)).collect());
            return vec![];
        };
        let mut out = vec![];
        for a in l {
            let before = was.get(&a.id).copied();
            if a.mood == Mood::Done && matches!(before, Some(Mood::Works | Mood::Needs)) {
                if self.ending.insert(a.id.clone(), a.since) != Some(a.since) {
                    continue;
                }
                // The person who stopped it knows.
                if a.detail.1 != "Stopped" {
                    out.push(a.clone());
                }
            } else if a.mood == Mood::Needs && before != Some(Mood::Needs) {
                out.push(a.clone());
            }
            self.ending.remove(&a.id);
            was.insert(a.id.clone(), a.mood);
        }
        was.retain(|id, _| l.iter().any(|a| a.id == *id));
        self.ending.retain(|id, _| l.iter().any(|a| a.id == *id));
        out
    }
}
fn notice(a: &Agent) -> Notice {
    let who = a.kind.name();
    let title = if a.mood == Mood::Needs { format!("{who} needs your input") } else { format!("{who} has finished") };
    Notice { face: Face::Agent(a.kind), title, text: tidy(&a.title), open: Some(Go::Agent(a.kind, a.pid)), at: Instant::now() }
}

pub fn run(hub: Arc<Hub>) {
    let Some(home) = std::env::var_os("USERPROFILE").map(PathBuf::from) else { return };
    #[cfg(debug_assertions)]
    let home = std::env::var_os("ISLAND_AGENTS").map_or(home, PathBuf::from);
    let mut r = Reader::default();
    let mut news = News::default();
    loop {
        // While the island is open, or to say what they have come to.
        hub.rest(|| !hub.wants.agents.load(Relaxed) && !hub.agent_news.load(Relaxed));
        let v = r.all(&home, now_ms());
        if hub.agent_news.load(Relaxed) {
            news.look(&v).iter().for_each(|a| tell(&hub, notice(a)));
        } else {
            news = News::default();
        }
        let seen = hub.wants.agents.load(Relaxed);
        let mut s = hub.lock();
        if s.agents != v {
            s.agents = v;
            drop(s);
            // The closed island does not list them.
            if seen {
                hub.wake();
            }
        } else {
            drop(s);
        }
        let on = hub.wants.agents.load(Relaxed);
        hub.nap(if on { 1000 } else { 1500 }, || hub.wants.agents.load(Relaxed) == on);
    }
}

/// The processes whose name starts like this, and the parent of every process.
fn processes(name: &str) -> (Vec<u32>, HashMap<u32, u32>) {
    let (mut named, mut parent) = (vec![], HashMap::new());
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return (named, parent) };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snap, &mut e).is_ok();
        while more {
            parent.insert(e.th32ProcessID, e.th32ParentProcessID);
            if String::from_utf16_lossy(&e.szExeFile).to_lowercase().starts_with(name) {
                named.push(e.th32ProcessID);
            }
            more = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    (named, parent)
}

/// Brings the window an agent runs in to the front.
pub fn show(kind: Kind, pid: Option<u32>) {
    let (named, parent) = processes(match kind {
        Kind::Codex => "codex",
        Kind::Antigravity => "antigravity",
        // Several can run, so only the one that is meant will do.
        Kind::Claude => "\0",
    });
    // The agent itself rarely has a window: try the terminal, editor or app that started it.
    let mut tries = named;
    let mut p = pid;
    while let Some(id) = p.filter(|p| *p != 0 && tries.len() < 64) {
        tries.push(id);
        p = parent.get(&id).copied().filter(|q| !tries.contains(q));
    }
    for id in tries {
        if let Some(h) = window_of(id) {
            unsafe {
                if IsIconic(h).as_bool() {
                    let _ = ShowWindowAsync(h, SW_RESTORE);
                }
                let _ = SetForegroundWindow(h);
            }
            return;
        }
    }
}

fn window_of(pid: u32) -> Option<HWND> {
    struct Look(u32, Option<HWND>);
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        let l = &mut *(out.0 as *mut Look);
        let mut p = 0;
        GetWindowThreadProcessId(h, Some(&mut p));
        let tool = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0;
        // The desktop and taskbar belong to Explorer and are not what anyone means.
        let mut class = [0u16; 32];
        let n = GetClassNameW(h, &mut class) as usize;
        let shell = ["Progman", "WorkerW", "Shell_TrayWnd"].contains(&String::from_utf16_lossy(&class[..n]).as_str());
        if p == l.0 && IsWindowVisible(h).as_bool() && !tool && !shell && GetWindowTextLengthW(h) > 0 {
            l.1 = Some(h);
            return false.into();
        }
        true.into()
    }
    let mut l = Look(pid, None);
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut l as *mut Look as isize));
    }
    l.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn news_is_told_once() {
        let a = |id: &str, mood, since| Agent { id: id.into(), kind: Kind::Claude, mood, title: "Fix it".into(), project: String::new(), detail: (icons::CHECK, String::new()), since, pid: None };
        let mut n = News::default();
        let mut look = |l: &[Agent]| n.look(l).iter().map(|a| (a.id.clone(), a.mood)).collect::<Vec<_>>();
        assert!(look(&[a("1", Mood::Works, 1), a("2", Mood::Done, 1), a("3", Mood::Needs, 1)]).is_empty(), "old news");
        assert!(look(&[a("1", Mood::Done, 2)]).is_empty(), "it may go on at once");
        assert!(look(&[a("1", Mood::Works, 3)]).is_empty(), "and did");
        assert!(look(&[a("1", Mood::Done, 4)]).is_empty());
        assert_eq!(look(&[a("1", Mood::Done, 4)]), [("1".to_string(), Mood::Done)]);
        assert!(look(&[a("1", Mood::Done, 4)]).is_empty(), "only once");
        assert_eq!(look(&[a("1", Mood::Done, 4), a("4", Mood::Needs, 5)]), [("4".to_string(), Mood::Needs)], "a new one that asks at once");
        assert!(look(&[a("4", Mood::Needs, 5)]).is_empty());
        assert!(look(&[a("4", Mood::Works, 6), a("5", Mood::Done, 6)]).is_empty(), "an old one that came into view");
        let mut stopped = a("4", Mood::Done, 7);
        stopped.detail.1 = "Stopped".into();
        assert!(look(&[stopped.clone()]).is_empty() && look(&[stopped]).is_empty(), "the person knows");
        assert_eq!(notice(&a("1", Mood::Done, 1)).title, "Claude has finished");
    }
    use serde_json::json;

    fn session(status: &str, why: Option<&str>) -> Value {
        json!({"pid": 7, "sessionId": "s", "cwd": r"C:\code\storefront", "name": "Fix tax", "status": status, "waitingFor": why, "statusUpdatedAt": 5000, "promptedAt": 1000})
    }
    fn uses(tool: &str, input: Value) -> String {
        json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "ok"}, {"type": "tool_use", "name": tool, "input": input}]}}).to_string()
    }

    #[test]
    fn claude_states() {
        let edit = uses("Edit", json!({"file_path": r"C:\a\Agents.cs"}));
        let a = claude_agent(&session("busy", None), &edit, 9000).unwrap();
        assert_eq!((a.mood, a.detail.1.as_str(), a.since, a.project.as_str()), (Mood::Works, "Editing Agents.cs", 1000, "storefront"));
        let a = claude_agent(&session("waiting", Some("permission prompt")), &uses("Bash", json!({"command": "ls"})), 9000).unwrap();
        assert_eq!((a.mood, a.detail.1.as_str(), a.since), (Mood::Needs, "Allow Bash?", 5000));
        let a = claude_agent(&session("busy", None), &uses("AskUserQuestion", json!({})), 9000).unwrap();
        assert_eq!((a.mood, a.detail.1.as_str()), (Mood::Needs, "Has a question for you"));
        assert_eq!(claude_agent(&session("idle", None), "", 9000).unwrap().mood, Mood::Done);
        assert_eq!(claude_agent(&session("idle", None), "", KEEP + 6000), None, "old work drops off");
        assert_eq!(claude_agent(&session("something new", None), "", 9000), None);
        let mut fresh = session("idle", None);
        fresh["promptedAt"] = Value::Null;
        assert_eq!(claude_agent(&fresh, "", 9000), None, "never asked anything");
    }

    #[test]
    fn activity_stops_at_the_last_prompt_and_skips_damage() {
        let edit = uses("Edit", json!({"file_path": "a.rs"}));
        let result = json!({"type": "user", "message": {"content": [{"type": "tool_result", "content": "x"}]}});
        let prompt = json!({"type": "user", "message": {"content": "next"}});
        assert_eq!(claude_activity(&format!("{edit}\n{result}\n{{half a li")).unwrap().0, "Edit");
        assert_eq!(claude_activity(&format!("{edit}\n{result}\n{prompt}\n")), None);
        assert_eq!(claude_activity(""), None);
    }

    #[test]
    fn codex_states() {
        let ev = |p: Value| json!({"type": "event_msg", "payload": p}).to_string();
        let start = ev(json!({"type": "task_started", "started_at": 100}));
        let call = |n: &str| ev(json!({"type": "function_call", "name": n}));
        let done = ev(json!({"type": "task_complete", "completed_at": 160}));
        let s = |v: &[&str]| codex_state(&v.join("\n")).map(|x| (x.0, x.1 .1, x.2));
        assert_eq!(s(&[&start]), Some((Mood::Works, "Thinking".into(), 100_000)));
        assert_eq!(s(&[&start, &call("apply_patch")]), Some((Mood::Works, "Editing files".into(), 100_000)));
        assert_eq!(s(&[&start, &call("request_user_input")]), Some((Mood::Needs, "Has a question for you".into(), 100_000)));
        assert_eq!(s(&[&start, &call("shell"), &done]), Some((Mood::Done, "".into(), 160_000)));
        assert_eq!(s(&[&done, &start]), Some((Mood::Works, "Thinking".into(), 100_000)));
        assert_eq!(s(&[]), None);
    }

    #[test]
    fn a_reused_process_number_is_not_the_agent() {
        let me = std::process::id();
        assert!(alive(me, None));
        assert!(!alive(me, Some(1)), "started at another time");
    }

    #[test]
    fn tail_starts_on_a_whole_line() {
        let p = std::env::temp_dir().join(format!("island-tail-{}", std::process::id()));
        std::fs::write(&p, "first line\nsecond\nthird\n").unwrap();
        assert_eq!(tail(&p, 10).unwrap(), "third\n");
        assert_eq!(tail(&p, 999).unwrap(), "first line\nsecond\nthird\n");
        let _ = std::fs::remove_file(p);
    }
}
