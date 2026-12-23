//! A small log of errors and of which parts are used, kept only for people who said yes.
//!
//! Without a yes nothing is written, and a no deletes what was there. The app never sends it.
//! What can be noted is limited by the types: fixed words from this source code, and numbers. A file, song,
//! network or city name cannot be passed in. Keep it so. If it is ever to hold more, ask people again.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const MAX: u64 = 256 * 1024;
const HEAD: &str = "Dynamic Notch log. It holds errors, which parts were used, and the kind of PC.\r\nIt has no personal information, is not sent to third-party companies, and is only used to improve the app.\r\nIt stays on this PC unless you share this file. Turning it off in Settings deletes it.\r\n\r\n";

/// The graphics chip in use.
pub static GPU: OnceLock<String> = OnceLock::new();
static LOG: Log = Log { on: AtomicBool::new(false), file: Mutex::new(()) };
static OUT: Mutex<Option<Sender<String>>> = Mutex::new(None);
static SEEN: Mutex<Option<HashMap<(&'static str, i64), Instant>>> = Mutex::new(None);

struct Log {
    on: AtomicBool,
    file: Mutex<()>,
}
impl Log {
    fn write(&self, dir: &Path, line: &str) {
        // A crash may happen while this is held; then the line is dropped rather than waited for.
        let Ok(_one) = self.file.try_lock().or_else(|_| {
            std::thread::sleep(Duration::from_millis(50));
            self.file.try_lock()
        }) else {
            return;
        };
        // Asked again in here, so nothing can be written after a no.
        if !self.on.load(SeqCst) {
            return;
        }
        let path = dir.join("log.txt");
        let _ = std::fs::create_dir_all(dir);
        let size = std::fs::metadata(&path).map_or(0, |m| m.len());
        if size > MAX {
            // The older half goes.
            if let Ok(s) = std::fs::read_to_string(&path) {
                let half = s.char_indices().map(|c| c.0).find(|i| *i >= s.len() / 2).unwrap_or(0);
                let rest = s[half..].split_once('\n').map_or("", |x| x.1);
                let _ = std::fs::write(&path, format!("{HEAD}{rest}"));
            }
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = f.write_all(format!("{}{line}\r\n", if size == 0 { HEAD } else { "" }).as_bytes());
        }
    }
    fn allow(&self, dir: &Path, yes: bool) {
        self.on.store(yes, SeqCst);
        if !yes {
            let _one = self.file.lock().unwrap_or_else(|e| e.into_inner());
            if dir.exists() {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
    }
}

fn dir() -> PathBuf {
    crate::store::dir().join("log")
}
fn stamp() -> String {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}  ", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}
fn put(line: String) {
    if !LOG.on.load(SeqCst) {
        return;
    }
    // Written on its own thread, so that a slow disk never holds up the drawing.
    let mut out = OUT.lock().unwrap_or_else(|e| e.into_inner());
    let tx = out.get_or_insert_with(|| {
        let (tx, rx) = channel::<String>();
        std::thread::spawn(move || {
            for l in rx {
                LOG.write(&dir(), &l);
            }
        });
        tx
    });
    let _ = tx.send(stamp() + &line);
}

/// Something was used.
pub fn used(what: &'static str) {
    put(what.into());
}
/// Something was used, with a number that says more.
pub fn count(what: &'static str, n: i64) {
    put(format!("{what}: {n}"));
}
/// Something went wrong. The same fault is noted once an hour.
pub fn fault(what: &'static str, code: i64) {
    if !LOG.on.load(SeqCst) {
        return;
    }
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    let seen = seen.get_or_insert_default();
    if seen.get(&(what, code)).is_some_and(|t| t.elapsed() < Duration::from_secs(3600)) {
        return;
    }
    seen.insert((what, code), Instant::now());
    put(format!("ERROR {what}: {code}"));
}
/// The last line before the app ends, written at once.
pub fn end() {
    LOG.write(&dir(), &(stamp() + "closed"));
}

/// Takes the person's answer. A no deletes the log.
pub fn allow(yes: bool) {
    LOG.allow(&dir(), yes);
    if yes {
        start();
    }
}
/// Call once at the start, with the answer given earlier, if any.
pub fn init(answer: Option<bool>) {
    LOG.allow(&dir(), answer == Some(true));
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        // Where it broke, not the message, which could quote something of the person's.
        if let Some(l) = p.location() {
            let f = l.file().rsplit(['/', '\\']).next().unwrap_or_default();
            LOG.write(&dir(), &format!("{}CRASH in {f} line {}", stamp(), l.line()));
        }
        old(p);
    }));
    if answer == Some(true) {
        start();
    }
}
/// The version and the kind of PC.
fn start() {
    use windows::core::w;
    use windows::Win32::System::{Registry::*, SystemInformation::*};
    use windows::Win32::UI::{HiDpi::GetDpiForSystem, WindowsAndMessaging::*};
    unsafe {
        let (mut b, mut n) = ([0u16; 32], 64u32);
        let _ = RegGetValueW(HKEY_LOCAL_MACHINE, w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"), w!("CurrentBuildNumber"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n));
        let build = String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]);
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        let _ = GlobalMemoryStatusEx(&mut m);
        put(format!(
            "started {}, Windows {build}, screen {}x{} at {}%, {} screens, memory {} GB, graphics {}",
            env!("CARGO_PKG_VERSION"),
            GetSystemMetrics(SM_CXSCREEN),
            GetSystemMetrics(SM_CYSCREEN),
            GetDpiForSystem() * 100 / 96,
            GetSystemMetrics(SM_CMONITORS),
            (m.ullTotalPhys as f64 / (1u64 << 30) as f64).round(),
            GPU.get().map_or("unknown", |s| s)
        ));
    }
}

/// Shows the file in its folder, ready to be read or attached.
pub fn show() {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", dir().join("log.txt").display())).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("notch-log-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }
    fn log() -> Log {
        Log { on: AtomicBool::new(false), file: Mutex::new(()) }
    }

    #[test]
    fn nothing_is_kept_without_a_yes() {
        let (l, d) = (log(), temp("no"));
        l.write(&d, "one");
        assert!(!d.exists(), "not answered");
        l.allow(&d, false);
        l.write(&d, "two");
        assert!(!d.exists(), "answered no");
    }
    #[test]
    fn a_no_later_deletes_it() {
        let (l, d) = (log(), temp("later"));
        l.allow(&d, true);
        l.write(&d, "one");
        assert!(std::fs::read_to_string(d.join("log.txt")).unwrap().ends_with("\r\none\r\n"));
        l.allow(&d, false);
        l.write(&d, "two");
        assert!(!d.exists());
    }
    #[test]
    fn it_does_not_grow_for_ever() {
        let (l, d) = (log(), temp("size"));
        l.allow(&d, true);
        for i in 0..5000 {
            l.write(&d, &format!("{i} {}", "x".repeat(100)));
        }
        let s = std::fs::read_to_string(d.join("log.txt")).unwrap();
        assert!(s.len() < MAX as usize + 4000 && s.starts_with("Dynamic Notch log") && s.contains("\n4999 "));
        assert_eq!(s.matches("It holds errors").count(), 1);
        l.allow(&d, false);
    }
}
