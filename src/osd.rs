//! Keeps Windows' own volume and brightness display out of sight while the notch shows the level itself.
//! Windows has no setting for it, so its window is hidden the moment it appears. It is left alone whenever the
//! notch would show nothing: behind a fullscreen app, while the notch is open, or when switched off.

use crate::state::*;
use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::*;

/// A display and the change behind it belong together when they are this close, whichever comes first.
const NEAR: u64 = 700;
/// Between two presses the window stays see-through, or its last picture would flash.
const REST: u64 = 2500;

static HUB: OnceLock<Arc<Hub>> = OnceLock::new();
static THREAD: AtomicU32 = AtomicU32::new(0);
/// When volume or brightness was last changed, and which.
static TOUCH: AtomicU64 = AtomicU64::new(0);
static WHICH: Mutex<Option<Knob>> = Mutex::new(None);
/// The window made see-through, as a number. Shared, so that quitting can give it back.
static CLEAR: Mutex<Option<isize>> = Mutex::new(None);
thread_local! {
    /// Windows' display as last seen, and when.
    static SEEN: RefCell<Option<(HWND, u64)>> = const { RefCell::new(None) };
}

fn now() -> u64 {
    static T: OnceLock<Instant> = OnceLock::new();
    // Not from zero, which stands for never.
    T.get_or_init(Instant::now).elapsed().as_millis() as u64 + 100_000
}

/// Someone changed the volume or the brightness, even if it was at its end already.
pub fn touched(k: Knob) {
    *WHICH.lock().unwrap_or_else(|e| e.into_inner()) = Some(k);
    TOUCH.store(now(), Relaxed);
    let t = THREAD.load(Relaxed);
    if t != 0 {
        let _ = unsafe { PostThreadMessageW(t, WM_APP, WPARAM(0), LPARAM(0)) };
    }
}

fn class(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}
/// Is this the display? The class also serves Alt+Tab and the like, which are far larger or take the keyboard.
fn display(class: &str, ex: u32, size: (i32, i32), screen: (i32, i32)) -> bool {
    let kind = match class {
        "XamlExplorerHostIslandWindow" => ex & WS_EX_NOACTIVATE.0 != 0,
        // Windows 10.
        "NativeHWNDHost" => true,
        _ => false,
    };
    kind && ex & WS_EX_TOPMOST.0 != 0 && size.0 < screen.0 / 2 && size.1 < screen.1 / 4
}
fn is_display(h: HWND) -> bool {
    let c = class(h);
    if c != "XamlExplorerHostIslandWindow" && c != "NativeHWNDHost" {
        return false;
    }
    let mut r = RECT::default();
    unsafe {
        let _ = GetWindowRect(h, &mut r);
        let screen = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        display(&c, GetWindowLongPtrW(h, GWL_EXSTYLE) as u32, (r.right - r.left, r.bottom - r.top), screen)
    }
}

fn clear(h: HWND) {
    let mut c = CLEAR.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        if c.is_none() && ex as u32 & WS_EX_LAYERED.0 == 0 {
            SetWindowLongPtrW(h, GWL_EXSTYLE, ex | WS_EX_LAYERED.0 as isize);
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), 0, LWA_ALPHA);
            *c = Some(h.0 as isize);
        }
    }
}
fn solid(h: HWND) {
    unsafe {
        let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
        SetWindowLongPtrW(h, GWL_EXSTYLE, GetWindowLongPtrW(h, GWL_EXSTYLE) & !(WS_EX_LAYERED.0 as isize));
    }
}
/// Gives Windows its display back.
pub fn restore() {
    if let Some(h) = CLEAR.lock().unwrap_or_else(|e| e.into_inner()).take() {
        solid(HWND(h as _));
    }
}
/// The same after this app was ended by force in the wrong moment.
fn repair() {
    for h in displays() {
        let mut a = 255;
        if unsafe { GetLayeredWindowAttributes(h, None, Some(&mut a), None) }.is_ok() && a == 0 {
            solid(h);
        }
    }
}
/// Asked for by name, because Windows leaves it out of its list of windows.
fn displays() -> Vec<HWND> {
    let mut out = vec![];
    for c in [w!("XamlExplorerHostIslandWindow"), w!("NativeHWNDHost")] {
        let mut h = None;
        while let Ok(n) = unsafe { FindWindowExW(None, h, c, None) } {
            // The list can change underneath, so it does not go on for ever.
            if n.is_invalid() || out.len() > 50 {
                break;
            }
            h = Some(n);
            out.push(n);
        }
    }
    out.retain(|h| is_display(*h));
    out
}

/// Hides the display if the notch is showing the same thing.
fn hush() {
    let Some(hub) = HUB.get() else { return };
    let Some((h, at)) = SEEN.get_or_none() else { return };
    let t = TOUCH.load(Relaxed);
    if !hub.levels.load(Relaxed) || hub.open.load(Relaxed) || hub.fullscreen.load(Relaxed) || t.abs_diff(at) > NEAR {
        // Something else, such as flight mode, uses the same window.
        return restore();
    }
    unsafe {
        let _ = ShowWindow(h, SW_HIDE);
    }
    clear(h);
    // At the end of the scale nothing changes, but Windows shows its display, and so does the notch.
    if let Some(k) = *WHICH.lock().unwrap_or_else(|e| e.into_inner()) {
        hub.lock().knob = Some(k);
        hub.wake();
    }
}
trait Get {
    fn get_or_none(&'static self) -> Option<(HWND, u64)>;
}
impl Get for std::thread::LocalKey<RefCell<Option<(HWND, u64)>>> {
    fn get_or_none(&'static self) -> Option<(HWND, u64)> {
        self.with(|s| *s.borrow())
    }
}

unsafe extern "system" fn shown(_: HWINEVENTHOOK, _: u32, h: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object == OBJID_WINDOW.0 && is_display(h) {
        SEEN.with(|s| *s.borrow_mut() = Some((h, now())));
        hush();
    }
}

fn shell() -> u32 {
    let mut p = 0;
    unsafe { GetWindowThreadProcessId(FindWindowW(w!("Shell_TrayWnd"), None).unwrap_or_default(), Some(&mut p)) };
    p
}

pub fn run(hub: Arc<Hub>) {
    let _ = HUB.set(hub);
    unsafe {
        // Makes the queue, so that no word is lost.
        let mut m = MSG::default();
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
        THREAD.store(GetCurrentThreadId(), Relaxed);
        repair();
        let (mut of, mut hook) = (0, HWINEVENTHOOK::default());
        let mut looked: Option<Instant> = None;
        loop {
            // Only Explorer's windows. It can be started anew at any time.
            if looked.is_none_or(|t| t.elapsed() > Duration::from_secs(9)) {
                looked = Some(Instant::now());
                let p = shell();
                if p != of {
                    if !hook.is_invalid() {
                        let _ = UnhookWinEvent(hook);
                    }
                    of = p;
                    hook = if p == 0 { HWINEVENTHOOK::default() } else { SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, None, Some(shown), p, 0, WINEVENT_OUTOFCONTEXT) };
                }
            }
            let held = CLEAR.lock().unwrap_or_else(|e| e.into_inner()).is_some();
            MsgWaitForMultipleObjectsEx(None, if held { 300 } else { 10_000 }, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                if m.message == WM_APP {
                    // The change came after its display.
                    if SEEN.get_or_none().is_some_and(|s| now() - s.1 < NEAR && IsWindowVisible(s.0).as_bool()) {
                        hush();
                    }
                } else {
                    DispatchMessageW(&m);
                }
            }
            if held && SEEN.get_or_none().is_none_or(|s| now() - s.1 > REST) {
                restore();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clear_for_test(h: HWND) {
        clear(h);
        *CLEAR.lock().unwrap() = None;
    }

    #[test]
    #[ignore = "presses the volume keys of this PC"]
    fn live_the_display_stays_away() {
        use windows::Win32::UI::Input::KeyboardAndMouse::*;
        // How long the display could be seen, over six presses up and six down.
        let press = || {
            let mut seen = 0;
            for k in [VK_VOLUME_UP, VK_VOLUME_DOWN].into_iter().flat_map(|k| [k; 6]) {
                unsafe {
                    keybd_event(k.0 as u8, 0, KEYBD_EVENT_FLAGS(0), 0);
                    keybd_event(k.0 as u8, 0, KEYEVENTF_KEYUP, 0);
                }
                let t = Instant::now();
                while t.elapsed() < Duration::from_millis(130) {
                    let clear = CLEAR.lock().unwrap().is_some();
                    seen += displays().iter().filter(|h| !clear && unsafe { IsWindowVisible(**h) }.as_bool()).count();
                    std::thread::sleep(Duration::from_millis(4));
                }
            }
            std::thread::sleep(Duration::from_millis(3500));
            seen
        };
        let hub = Hub::new();
        let (tx, rx) = std::sync::mpsc::channel();
        let (h, t) = (hub.clone(), tx.clone());
        std::thread::spawn(move || crate::audio::run(h, t, rx));
        let h = hub.clone();
        // As if the app had been ended by force while the display was see-through.
        let d = displays();
        assert!(!d.is_empty(), "the display was not found");
        d.iter().for_each(|h| clear_for_test(*h));
        std::thread::spawn(move || run(h));
        std::thread::sleep(Duration::from_millis(3200));
        assert!(d.iter().all(|h| unsafe { GetWindowLongPtrW(*h, GWL_EXSTYLE) } as u32 & WS_EX_LAYERED.0 == 0), "repaired");
        hub.levels.store(true, Relaxed);
        let with = press();
        let back = CLEAR.lock().unwrap().is_none();
        hub.levels.store(false, Relaxed);
        let without = press();
        println!("looks that saw it: {with} with the notch's own, {without} without");
        assert!(back, "given back");
        assert!(hub.lock().knob == Some(Knob::Volume));
        assert!(without > 50 && with <= 6);
    }

    #[test]
    fn only_the_small_display_counts() {
        let s = (1920, 1200);
        assert!(display("XamlExplorerHostIslandWindow", 0x8200088, (292, 77), s), "as seen on Windows 11");
        assert!(display("NativeHWNDHost", 0x8000088, (65, 140), s), "as described for Windows 10");
        assert!(!display("XamlExplorerHostIslandWindow", 0x8200088, (1920, 1200), s), "Alt+Tab");
        assert!(!display("XamlExplorerHostIslandWindow", 0x200088, (292, 77), s), "takes the keyboard");
        assert!(!display("Chrome_WidgetWin_1", 0x8000088, (292, 77), s));
    }
}
