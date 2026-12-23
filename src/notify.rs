//! Messages from other apps, for the closed notch. Reads nothing unless switched on in the settings, keeps
//! nothing, and never puts any of it in the log.

use crate::gfx::Img;
use crate::state::*;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::{w, Result};
use windows::Foundation::Size;
use windows::Storage::Streams::DataReader;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::UI::Notifications::Management::*;
use windows::UI::Notifications::*;

#[derive(Clone)]
pub enum Face {
    /// An app's own picture, where it has one.
    App(Option<Arc<Img>>),
    /// A device, and how full its battery is.
    Device(crate::near::What, Option<u8>),
    /// A word from this app itself.
    Own,
}

/// Something the closed notch slides out to say.
#[derive(Clone)]
pub struct Notice {
    pub face: Face,
    pub title: String,
    pub text: String,
    /// What a click opens.
    pub open: Option<String>,
    pub at: Instant,
}

/// Adds one to the queue. When many come at once, the newest matter.
pub fn tell(hub: &Hub, n: Notice) {
    let mut s = hub.lock();
    s.notices.push_back(n);
    if s.notices.len() > 4 {
        s.notices.pop_front();
    }
    drop(s);
    hub.wake();
}

/// One line without breaks, not longer than could ever be shown.
pub fn tidy(s: &str) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    s.chars().filter(|c| !c.is_control()).take(160).collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Why {
    /// Windows does not let this app read them.
    Blocked,
    /// The person has switched notifications off for all of Windows.
    Off,
}
impl Why {
    pub fn page(self) -> &'static str {
        match self {
            Why::Blocked => "ms-settings:privacy-notifications",
            Why::Off => "ms-settings:notifications",
        }
    }
}
fn off() -> bool {
    let (mut v, mut n) = (1u32, 4u32);
    let e = unsafe { RegGetValueW(HKEY_CURRENT_USER, w!(r"Software\Microsoft\Windows\CurrentVersion\PushNotifications"), w!("ToastEnabled"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)) };
    e == ERROR_SUCCESS && v == 0
}

struct App {
    name: String,
    id: String,
    face: Option<Arc<Img>>,
}

fn picture(i: &windows::ApplicationModel::AppInfo) -> Result<Vec<u8>> {
    let st = i.DisplayInfo()?.GetLogo(Size { Width: 64.0, Height: 64.0 })?.OpenReadAsync()?.join()?;
    let rd = DataReader::CreateDataReader(&st)?;
    rd.LoadAsync(st.Size()?.min(4_000_000) as u32)?.join()?;
    let mut v = vec![0u8; rd.UnconsumedBufferLength()? as usize];
    rd.ReadBytes(&mut v)?;
    Ok(v)
}

/// Who sent it, kept so that each app's picture is fetched once.
fn app<'a>(n: &UserNotification, known: &'a mut HashMap<String, App>) -> Option<&'a App> {
    let i = n.AppInfo().ok()?;
    let id = i.AppUserModelId().ok()?.to_string();
    if known.len() > 40 {
        known.clear();
    }
    Some(known.entry(id.clone()).or_insert_with(|| {
        let name = i.DisplayInfo().and_then(|d| d.DisplayName()).unwrap_or_default().to_string();
        App { name, id, face: picture(&i).ok().and_then(|b| crate::shell::decode_image(&b, 96)) }
    }))
}

/// The title and the rest of a message.
fn words(n: &UserNotification) -> Result<(String, String)> {
    let b = n.Notification()?.Visual()?.GetBinding(&KnownNotificationBindings::ToastGeneric()?)?;
    let l: Vec<String> = b.GetTextElements()?.into_iter().filter_map(|t| t.Text().ok()).map(|t| tidy(&t.to_string())).filter(|t| !t.is_empty()).collect();
    let mut l = l.into_iter();
    Ok((l.next().unwrap_or_default(), l.collect::<Vec<_>>().join("  ")))
}

struct Reader {
    from: UserNotificationListener,
    seen: HashSet<u32>,
    apps: HashMap<String, App>,
}
impl Reader {
    /// None when Windows does not allow it.
    fn open() -> Option<Reader> {
        let from = UserNotificationListener::Current().ok()?;
        let ok = |s| s == UserNotificationListenerAccessStatus::Allowed;
        if !ok(from.GetAccessStatus().ok()?) && !ok(from.RequestAccessAsync().ok()?.join().ok()?) {
            return None;
        }
        let mut r = Reader { from, seen: HashSet::new(), apps: HashMap::new() };
        // What is already there is old news.
        r.seen = r.list().ok()?.iter().filter_map(|n| n.Id().ok()).collect();
        Some(r)
    }
    fn list(&self) -> Result<Vec<UserNotification>> {
        Ok(self.from.GetNotificationsAsync(NotificationKinds::Toast)?.join()?.into_iter().collect())
    }
    /// Those that came since the last look.
    fn fresh(&mut self, full: bool) -> Result<Vec<Notice>> {
        let l = self.list()?;
        let new: Vec<_> = l.iter().filter(|n| n.Id().is_ok_and(|i| !self.seen.contains(&i))).cloned().collect();
        self.seen = l.iter().filter_map(|n| n.Id().ok()).collect();
        Ok(new.iter().filter_map(|n| self.notice(n, full)).collect())
    }
    fn notice(&mut self, n: &UserNotification, full: bool) -> Option<Notice> {
        let from = app(n, &mut self.apps);
        let name = from.map(|a| a.name.clone()).filter(|n| !n.is_empty()).unwrap_or("A message".into());
        let open = from.filter(|a| a.id.contains('!')).map(|a| format!(r"shell:AppsFolder\{}", a.id));
        let face = Face::App(from.and_then(|a| a.face.clone()));
        let (title, text) = if full { words(n).unwrap_or_default() } else { Default::default() };
        let (title, text) = match (title.is_empty(), text.is_empty()) {
            (true, _) => (name, if full { text } else { "New message".into() }),
            (false, true) => (name, title),
            _ => (title, text),
        };
        Some(Notice { face, title, text, open, at: Instant::now() })
    }
}

/// Changes whenever Windows stores a message. Only the size and time of its file are looked at.
fn stamp() -> Option<(u64, std::time::SystemTime)> {
    let m = std::fs::metadata(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Microsoft\Windows\Notifications\wpndatabase.db-wal")).ok()?;
    Some((m.len(), m.modified().ok()?))
}

/// `rx` carries the setting: 0 off, 1 only which app, 2 the message too.
pub fn run(hub: Arc<Hub>, rx: Receiver<usize>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let (mut mode, mut reader) = (0, None::<Reader>);
    let (mut was, mut looked) = (None, Instant::now());
    loop {
        // Windows tells only installed store apps about new messages, so this looks for itself.
        let m = if mode == 0 { rx.recv().map_err(|_| RecvTimeoutError::Disconnected) } else { rx.recv_timeout(Duration::from_millis(500)) };
        match m {
            Ok(m) => {
                mode = m;
                if mode == 0 {
                    reader = None;
                } else if reader.is_none() {
                    reader = Reader::open();
                }
                tell_why(&hub, mode, reader.is_none());
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {
                if reader.is_none() {
                    // Allowed in Windows' settings since?
                    std::thread::sleep(Duration::from_secs(2));
                    reader = Reader::open();
                    tell_why(&hub, mode, reader.is_none());
                    continue;
                }
                tell_why(&hub, mode, false);
                // A real look takes several milliseconds, so it waits for a sign, or for a while in case there is none.
                let now = stamp();
                if now == was && looked.elapsed() < Duration::from_secs(if now.is_some() { 10 } else { 2 }) {
                    continue;
                }
                (was, looked) = (now, Instant::now());
                let new = reader.as_mut().map(|r| r.fresh(mode == 2));
                match new {
                    Some(Ok(l)) => {
                        // Focus means quiet. They stay in Windows' own list.
                        let quiet = hub.lock().sys.focus == Some(true);
                        for n in l.into_iter().filter(|_| !quiet) {
                            tell(&hub, n);
                        }
                    }
                    Some(Err(e)) => {
                        crate::log::fault("messages", e.code().0 as i64);
                        reader = None;
                    }
                    None => {}
                }
            }
        }
    }
}

fn tell_why(hub: &Hub, mode: usize, blocked: bool) {
    let why = if mode == 0 { None } else if blocked { Some(Why::Blocked) } else { off().then_some(Why::Off) };
    let mut s = hub.lock();
    if s.silent != why {
        s.silent = why;
        drop(s);
        hub.wake();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_becomes_one_short_line() {
        assert_eq!(tidy("  Lunch\r\n at\tone? "), "Lunch at one?");
        assert_eq!(tidy(&"é".repeat(500)).chars().count(), 160);
    }

    #[test]
    fn a_flood_keeps_the_newest() {
        let hub = Hub::new();
        for i in 0..9 {
            tell(&hub, Notice { face: Face::Own, title: i.to_string(), text: String::new(), open: None, at: Instant::now() });
        }
        assert_eq!(hub.lock().notices.iter().map(|n| n.title.as_str()).collect::<Vec<_>>(), ["5", "6", "7", "8"]);
    }

    #[test]
    #[ignore = "reads this PC's notifications"]
    fn live_reading_is_allowed_and_cheap() {
        let Some(mut r) = Reader::open() else { return println!("not allowed") };
        let t = Instant::now();
        for _ in 0..50 {
            r.fresh(true).unwrap();
        }
        println!("{} there now, {:.2} ms a look", r.seen.len(), t.elapsed().as_secs_f64() * 20.0);
    }

    #[test]
    #[ignore = "shows a Windows notification"]
    fn live_message_arrives() {
        use std::os::windows::process::CommandExt;
        let hub = Hub::new();
        let (tx, rx) = std::sync::mpsc::channel();
        let h = hub.clone();
        std::thread::spawn(move || run(h, rx));
        tx.send(2).unwrap();
        std::thread::sleep(Duration::from_secs(2));
        let why = hub.lock().silent;
        if why.is_some() {
            return println!("NOT TESTED, Windows says {why:?}");
        }
        let send = |a: &str, b: &str| {
            let code = format!(
                r#"[void][Windows.UI.Notifications.ToastNotificationManager,Windows.UI.Notifications,ContentType=WindowsRuntime]
$x=[Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent(1)
$x.LoadXml("<toast><visual><binding template='ToastGeneric'><text>{a}</text><text>{b}</text></binding></visual><audio silent='true'/></toast>")
$n=[Windows.UI.Notifications.ToastNotification]::new($x);$n.ExpirationTime=(Get-Date).AddSeconds(20)
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('{{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}}\WindowsPowerShell\v1.0\powershell.exe').Show($n)"#
            );
            std::process::Command::new("powershell").args(["-NoProfile", "-Command", &code]).creation_flags(0x0800_0000).status().unwrap();
            Instant::now()
        };
        let wait = |t: Instant| loop {
            if let Some(n) = hub.lock().notices.pop_front() {
                return Some((n, t.elapsed()));
            }
            if t.elapsed() > Duration::from_secs(12) {
                return None;
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let (n, took) = wait(send("Test from Dynamic Notch", "This goes away by itself")).expect("nothing came");
        println!("after {took:?}: {} / {} opens {:?}, picture {}", n.title, n.text, n.open, matches!(n.face, Face::App(Some(_))));
        assert_eq!((n.title.as_str(), n.text.as_str()), ("Test from Dynamic Notch", "This goes away by itself"));
        // Focus keeps it quiet.
        hub.lock().sys.focus = Some(true);
        let t = send("Test during Focus", "You should not see this in the notch");
        std::thread::sleep(Duration::from_secs(3));
        assert!(hub.lock().notices.is_empty(), "{:?}", t.elapsed());
        // And only the app's name when that is what was chosen.
        hub.lock().sys.focus = Some(false);
        tx.send(1).unwrap();
        let (n, _) = wait(send("A secret", "that stays one")).expect("nothing came");
        println!("name only: {} / {}", n.title, n.text);
        assert!(!format!("{}{}", n.title, n.text).contains("secret") && n.text == "New message");
    }
}
