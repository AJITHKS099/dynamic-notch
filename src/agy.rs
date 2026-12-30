//! Google Antigravity's tasks. It keeps them in small databases of its own, which are only ever read here, with the
//! SQLite that comes with Windows.

use crate::agents::{Agent, Kind, Mood};
use crate::icons;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::time::SystemTime;

#[link(name = "winsqlite3", kind = "raw-dylib")]
extern "system" {
    fn sqlite3_open_v2(file: *const c_char, db: *mut *mut c_void, flags: c_int, vfs: *const c_char) -> c_int;
    fn sqlite3_busy_timeout(db: *mut c_void, ms: c_int) -> c_int;
    fn sqlite3_prepare_v2(db: *mut c_void, sql: *const c_char, n: c_int, st: *mut *mut c_void, tail: *mut *const c_char) -> c_int;
    fn sqlite3_step(st: *mut c_void) -> c_int;
    fn sqlite3_column_text(st: *mut c_void, i: c_int) -> *const c_char;
    fn sqlite3_finalize(st: *mut c_void) -> c_int;
    fn sqlite3_close(db: *mut c_void) -> c_int;
}

/// The rows of a question to a database that is opened for reading only. None if that does not work.
fn ask(file: &Path, sql: &str, columns: usize) -> Option<Vec<Vec<String>>> {
    const READ_ONLY: c_int = 1;
    let name = CString::new(file.to_str()?).ok()?;
    let sql = CString::new(sql).ok()?;
    unsafe {
        let (mut db, mut st) = (null_mut(), null_mut());
        let mut out = None;
        if sqlite3_open_v2(name.as_ptr(), &mut db, READ_ONLY, null()) == 0 {
            sqlite3_busy_timeout(db, 60);
            if sqlite3_prepare_v2(db, sql.as_ptr(), -1, &mut st, null_mut()) == 0 {
                let mut rows = vec![];
                let end = loop {
                    match sqlite3_step(st) {
                        100 => rows.push(
                            (0..columns)
                                .map(|i| {
                                    let t = sqlite3_column_text(st, i as c_int);
                                    if t.is_null() { String::new() } else { CStr::from_ptr(t).to_string_lossy().into_owned() }
                                })
                                .collect(),
                        ),
                        e => break e,
                    }
                };
                out = (end == 101).then_some(rows);
            }
            sqlite3_finalize(st);
        }
        sqlite3_close(db);
        out
    }
}

/// What a task is doing, from its own state and its last steps, newest first: (kind of step, state of the step).
fn mood(run: &str, steps: &[(u32, u32)]) -> (Mood, (&'static str, String)) {
    // Pending, running, generating, waiting, queued.
    let open = |s: u32| matches!(s, 1 | 2 | 8 | 9 | 11);
    const WAITS: u32 = 9;
    const QUESTION: u32 = 138;
    if let Some(s) = steps.iter().find(|s| s.1 == WAITS || (s.0 == QUESTION && open(s.1))) {
        let t = if s.0 == QUESTION { "Has a question for you" } else { "Asks for permission" };
        return (Mood::Needs, (icons::BELL, t.into()));
    }
    let busy = ["RUNNING", "BUSY", "CANCELING"].iter().any(|w| run.ends_with(w));
    if !busy {
        return (Mood::Done, (icons::CHECK, String::new()));
    }
    let d = match steps.iter().find(|s| open(s.1)).map_or(0, |s| s.0) {
        5 | 86 | 126 => (icons::PENCIL, "Editing files"),
        7 | 8 | 9 | 25 | 73 => (icons::FILE, "Reading files"),
        21 | 28 | 100 | 112 => (icons::TERMINAL, "Running a command"),
        31 | 33 | 56 | 61..=68 | 74..=80 | 85 => (icons::GLOBE, "Looking on the web"),
        127 => (icons::GRID, "Running a helper"),
        _ => (icons::DOTS, "Thinking"),
    };
    (Mood::Works, (d.0, d.1.into()))
}

/// The last folder of `["file:///c%3A/Users/me/my%20app"]`.
fn folder(uris: &str) -> String {
    let first = uris.trim_matches(['[', ']', ' ']).split("\",").next().unwrap_or("").trim_matches('"');
    let last = first.trim_end_matches('/').rsplit('/').next().unwrap_or("").as_bytes();
    let (mut out, mut i) = (vec![], 0);
    while i < last.len() {
        let code = last.get(i + 1..i + 3).filter(|_| last[i] == b'%').and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        out.push(code.unwrap_or(last[i]));
        i += if code.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A file and when it last changed, so that nothing is opened in vain.
type Stamp = Vec<(PathBuf, SystemTime)>;

#[derive(Default)]
pub struct Tasks {
    seen: Stamp,
    list: Vec<Agent>,
}
impl Tasks {
    /// `running` says whether Antigravity itself is there: without it nothing works or waits any more.
    pub fn read(&mut self, home: &Path, now: u64, keep: u64, running: impl Fn() -> bool) -> Vec<Agent> {
        let mut seen: Stamp = vec![];
        let roots = ["antigravity", "antigravity-ide"].map(|d| home.join(".gemini").join(d));
        for root in &roots {
            let time = |p: PathBuf| p.metadata().and_then(|m| m.modified()).ok().map(|t| (p, t));
            let sums = ["conversation_summaries.db", "conversation_summaries.db-wal"].map(|f| time(root.join(f)));
            // Nothing lately: the folder with the tasks need not be looked through.
            let fresh = sums.iter().flatten().any(|s| s.1.elapsed().map_or(true, |t| (t.as_millis() as u64) < keep));
            seen.extend(sums.into_iter().flatten());
            if fresh {
                let logs = std::fs::read_dir(root.join("conversations")).into_iter().flatten().flatten().map(|e| e.path());
                seen.extend(logs.filter(|p| p.extension().is_some_and(|x| x == "db-wal")).filter_map(time));
            }
        }
        if seen != self.seen {
            // A database that is busy just now is read at the next look.
            if let Some(l) = roots.iter().filter(|r| r.join("conversation_summaries.db").exists()).map(|r| tasks(r)).collect::<Option<Vec<_>>>() {
                (self.seen, self.list) = (seen, l.concat());
            }
        }
        let mut l: Vec<Agent> = self.list.iter().filter(|a| now.saturating_sub(a.since) < keep || a.mood != Mood::Done).cloned().collect();
        if l.iter().any(|a| a.mood != Mood::Done) && !running() {
            l.retain(|a| a.mood == Mood::Done);
        }
        l
    }
}

fn tasks(root: &Path) -> Option<Vec<Agent>> {
    let rows = ask(
        &root.join("conversation_summaries.db"),
        "SELECT conversation_id, title, workspace_uris, status, killed, \
         CAST(strftime('%s', last_modified_time) AS INTEGER) * 1000, CAST(strftime('%s', last_user_input_time) AS INTEGER) * 1000 \
         FROM conversation_summaries WHERE parent_conversation_id = '' ORDER BY last_modified_time DESC LIMIT 12",
        7,
    )?;
    let mut out = vec![];
    for (i, r) in rows.iter().enumerate() {
        let changed: u64 = r[5].parse().unwrap_or(0);
        let asked: u64 = r[6].parse().unwrap_or(0);
        // Only what is at work, and the newest few, can be waiting for an answer.
        let steps = if i < 4 || !r[3].ends_with("IDLE") {
            ask(&root.join("conversations").join(format!("{}.db", r[0])), "SELECT step_type, status FROM steps ORDER BY idx DESC LIMIT 8", 2)
                .unwrap_or_default()
                .iter()
                .map(|s| (s[0].parse().unwrap_or(0), s[1].parse().unwrap_or(0)))
                .collect()
        } else {
            vec![]
        };
        let (mood, mut detail) = mood(&r[3], &steps);
        if mood == Mood::Done && r[4] == "1" {
            detail = (icons::CLOSE, "Stopped".into());
        }
        let project = folder(&r[2]);
        let title = crate::notify::tidy(&r[1]);
        let since = if mood == Mood::Works && asked > 0 { asked } else { changed };
        let title = if !title.is_empty() { title } else if !project.is_empty() { project.clone() } else { "Untitled task".into() };
        out.push(Agent { id: r[0].clone(), kind: Kind::Antigravity, mood, title, project, detail, since, pid: None });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tasks_state_is_read_from_its_steps() {
        let m = |run, steps: &[(u32, u32)]| {
            let (m, d) = mood(run, steps);
            (m, d.1)
        };
        assert_eq!(m("CASCADE_RUN_STATUS_IDLE", &[(15, 3), (132, 3)]), (Mood::Done, String::new()));
        assert_eq!(m("CASCADE_RUN_STATUS_RUNNING", &[(21, 9), (15, 3)]), (Mood::Needs, "Asks for permission".into()));
        assert_eq!(m("CASCADE_RUN_STATUS_IDLE", &[(138, 9)]), (Mood::Needs, "Has a question for you".into()));
        assert_eq!(m("CASCADE_RUN_STATUS_RUNNING", &[(5, 2), (15, 3)]), (Mood::Works, "Editing files".into()));
        assert_eq!(m("CASCADE_RUN_STATUS_BUSY", &[]), (Mood::Works, "Thinking".into()));
        assert_eq!(m("CASCADE_RUN_STATUS_IDLE", &[(138, 3)]).0, Mood::Done, "answered");
    }
    #[test]
    fn folders_are_named_plainly() {
        assert_eq!(folder(r#"["file:///c%3A/Users/me/my%20app"]"#), "my app");
        assert_eq!(folder(r#"["file:///c:/one/","file:///c:/two"]"#), "one");
        assert_eq!((folder(""), folder("[]"), folder("[\"file:///x/50%\"]")), (String::new(), String::new(), "50%".into()));
    }
    #[test]
    fn a_missing_database_is_no_trouble() {
        assert!(ask(Path::new("C:/no/such/file.db"), "SELECT 1", 1).is_none());
        assert!(Tasks::default().read(Path::new("C:/no/such/home"), 0, 1, || true).is_empty());
    }
    #[test]
    #[ignore = "reads this PC's Antigravity tasks"]
    fn live_tasks_can_be_read() {
        let home = PathBuf::from(std::env::var_os("USERPROFILE").unwrap());
        let mut t = Tasks::default();
        let at = std::time::Instant::now();
        let l = t.read(&home, crate::agents::now_ms(), u64::MAX, || true);
        let first = at.elapsed();
        println!("{} tasks in {first:?}", l.len());
        for _ in 0..4 {
            let (at, was) = (std::time::Instant::now(), t.seen.clone());
            t.read(&home, crate::agents::now_ms(), u64::MAX, || true);
            println!("again in {:?}, read anew {}", at.elapsed(), was != t.seen);
        }
        l.iter().for_each(|a| println!("{:?} named {} in a folder {} since {}", a.mood, !a.title.is_empty(), !a.project.is_empty(), a.since));
        assert!(!l.is_empty());
    }
}
