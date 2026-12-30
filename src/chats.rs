//! Which apps are for chatting, and a second way to notice their messages: when Windows passes no notifications on,
//! the taskbar button still flashes or its title counts. That tells the app, not who wrote.

use crate::notify::{tell, Face, Notice};
use crate::state::*;
use std::collections::HashMap;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::{w, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const APPS: [(&str, &str); 14] = [
    ("whatsapp", "WhatsApp"),
    ("discord", "Discord"),
    ("telegram", "Telegram"),
    ("signal", "Signal"),
    ("slack", "Slack"),
    ("msteams", "Teams"),
    ("ms-teams", "Teams"),
    ("microsoftteams", "Teams"),
    ("messenger", "Messenger"),
    ("instagram", "Instagram"),
    ("viber", "Viber"),
    ("wechat", "WeChat"),
    ("skype", "Skype"),
    ("zalo", "Zalo"),
];

/// The chat app a program, app id or web address belongs to.
pub fn known(s: &str) -> Option<&'static str> {
    let s = s.to_lowercase();
    // Whole words only: "signal" is also in the middle of other names.
    let words: Vec<&str> = s.split(|c: char| !c.is_alphanumeric() && c != '-').collect();
    APPS.iter().find(|a| words.iter().any(|w| w.strip_prefix(a.0).is_some_and(|r| ["", "desktop", "ptb", "canary", "beta", "app"].contains(&r)) || w.ends_with(&format!("-{}", a.0)))).map(|a| a.1).or_else(|| s.contains("whatsappdesktop").then_some("WhatsApp"))
}

/// "Ann sent you a message", however long the name is.
pub fn words(who: &str, app: &str) -> (String, String) {
    let mut n: String = who.chars().take(28).collect();
    if n.len() < who.len() {
        n = n.trim_end().to_string() + "…";
    }
    let title = if n.is_empty() || n == app { "You have a new message".into() } else { format!("{n} sent you a message") };
    (title, format!("on {app}"))
}

/// The number in "(3) Discord".
fn count(title: &str) -> u32 {
    title.trim_start().strip_prefix('(').and_then(|t| t.split_once(')')).and_then(|t| t.0.trim_end_matches('+').parse().ok()).unwrap_or(0)
}

fn program(h: HWND) -> String {
    unsafe {
        let mut p = 0;
        GetWindowThreadProcessId(h, Some(&mut p));
        let Ok(o) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, p) else { return String::new() };
        let (mut b, mut n) = ([0u16; 520], 520);
        let ok = QueryFullProcessImageNameW(o, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(o);
        let s = if ok { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() };
        let f = s.rsplit('\\').next().unwrap_or("");
        f.strip_suffix(".exe").unwrap_or(f).to_string()
    }
}

/// Decides whether a flash or a new title is a message.
#[derive(Default)]
struct Signs {
    counts: HashMap<&'static str, u32>,
    told: HashMap<&'static str, Instant>,
}
impl Signs {
    fn sign(&mut self, app: &'static str, title: &str, flash: bool, front: bool, now: Instant) -> bool {
        let n = count(title);
        let more = self.counts.insert(app, n).is_some_and(|was| n > was);
        // It is being read, or it is the same message told a second way.
        if front || !(more || flash) || self.told.get(app).is_some_and(|t| now.duration_since(*t) < Duration::from_secs(4)) {
            return false;
        }
        self.told.insert(app, now);
        true
    }
}

pub fn run(hub: Arc<Hub>) {
    unsafe {
        // Windows tells its shell news only to real windows. This one is never shown.
        let Ok(h) = CreateWindowExW(WS_EX_TOOLWINDOW, w!("Static"), None, WS_POPUP, 0, 0, 0, 0, None, None, None, None) else { return };
        if !RegisterShellHookWindow(h).as_bool() {
            return;
        }
        let news = RegisterWindowMessageW(w!("SHELLHOOK"));
        let mut signs = Signs::default();
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            // Posted, so it is seen here before any window procedure.
            let flash = m.wParam.0 == 0x8006;
            if m.message == news && (flash || m.wParam.0 == HSHELL_REDRAW as usize) && hub.chat_signs.load(Relaxed) {
                let w = HWND(m.lParam.0 as _);
                if let Some(app) = known(&program(w)) {
                    let mut b = [0u16; 256];
                    let n = GetWindowTextW(w, &mut b).max(0) as usize;
                    if signs.sign(app, &String::from_utf16_lossy(&b[..n]), flash, GetForegroundWindow() == w, Instant::now()) {
                        let (title, text) = words("", app);
                        tell(&hub, Notice { face: Face::App(None), title, text, open: None, at: Instant::now() });
                    }
                }
            }
            DispatchMessageW(&m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_apps_are_known_by_name() {
        for (s, app) in [
            ("5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App", Some("WhatsApp")),
            ("WhatsApp.Root", Some("WhatsApp")),
            ("com.squirrel.Discord.Discord", Some("Discord")),
            ("DiscordPTB", Some("Discord")),
            ("web.whatsapp.com", Some("WhatsApp")),
            ("ms-teams", Some("Teams")),
            ("MSTeams_8wekyb3d8bbwe!MSTeams", Some("Teams")),
            ("Telegram.TelegramDesktop", Some("Telegram")),
            ("SignalRgb", None),
            ("Brave", None),
            ("", None),
        ] {
            assert_eq!(known(s), app, "{s}");
        }
    }
    #[test]
    fn a_message_is_told_in_one_way() {
        assert_eq!(words("Ann", "Discord"), ("Ann sent you a message".into(), "on Discord".into()));
        assert_eq!(words("", "WhatsApp").0, "You have a new message");
        assert!(words(&"é".repeat(60), "Slack").0.starts_with(&("é".repeat(28) + "…")));
        assert_eq!((count("(3) Discord | Friends"), count("Discord"), count("(99+) x"), count("(a) b")), (3, 0, 99, 0));
    }
    #[test]
    fn a_flash_or_a_higher_count_is_a_message() {
        let mut s = Signs::default();
        let t = Instant::now();
        let at = |n| t + Duration::from_secs(n);
        assert!(!s.sign("Discord", "(2) Discord", false, false, at(0)), "what was there before is old");
        assert!(s.sign("Discord", "(3) Discord", false, false, at(1)));
        assert!(!s.sign("Discord", "(3) Discord", true, false, at(2)), "the same one, flashing");
        assert!(!s.sign("Discord", "(1) Discord", false, false, at(9)), "read");
        assert!(!s.sign("Discord", "(2) Discord", false, true, at(10)), "being read");
        assert!(s.sign("WhatsApp", "WhatsApp", true, false, at(10)));
    }
    #[test]
    #[ignore = "opens a window for a moment"]
    fn live_a_flash_is_heard() {
        unsafe {
            let h = CreateWindowExW(WS_EX_TOOLWINDOW, w!("Static"), None, WS_POPUP, 0, 0, 0, 0, None, None, None, None).unwrap();
            assert!(RegisterShellHookWindow(h).as_bool());
            let news = RegisterWindowMessageW(w!("SHELLHOOK"));
            // Off to the side, with a taskbar button, and not in front.
            let t = CreateWindowExW(WS_EX_APPWINDOW | WS_EX_NOACTIVATE, w!("Static"), w!("Flash test"), WS_POPUP | WS_VISIBLE, -500, 0, 50, 50, None, None, None, None).unwrap();
            std::thread::sleep(Duration::from_millis(300));
            let _ = FlashWindow(t, true);
            let (mut heard, end) = (false, Instant::now() + Duration::from_secs(2));
            let mut m = MSG::default();
            while Instant::now() < end {
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    heard |= m.message == news && m.wParam.0 == 0x8006 && m.lParam.0 == t.0 as isize;
                    DispatchMessageW(&m);
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            let _ = DestroyWindow(t);
            assert!(heard);
        }
    }
}
