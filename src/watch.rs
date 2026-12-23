//! Background chores, so the drawing thread never waits for Windows or the disk.

use crate::state::*;
use crate::{clipboard, shell, store};
use std::path::PathBuf;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub enum Chore {
    Save(Box<store::Config>),
    /// Store the clipboard history, or forget it.
    Clips(Option<Vec<clipboard::Entry>>),
    /// Report which of these files are gone.
    Check(Vec<PathBuf>),
    Open(String),
    /// Bring an agent's window forward.
    Show(crate::agents::Kind, Option<u32>),
}

/// A fullscreen game, video or presentation has the screen to itself.
fn fullscreen() -> bool {
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|s| [QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE].contains(&s))
}

/// The window seen behind the notch. One buried under other windows does not count. None when there is only the
/// desktop, and an error when windows came and went during the look.
fn behind() -> Result<Option<HWND>, ()> {
    let at = POINT { x: unsafe { GetSystemMetrics(SM_CXSCREEN) } / 2, y: 6 };
    // Front to back. Going from one to the next is much cheaper than having Windows list them all.
    let mut next = unsafe { GetTopWindow(None) };
    for _ in 0..3000 {
        let h = match next {
            Ok(h) => h,
            // The end of the list is an error that says nothing went wrong.
            Err(e) => return if e.code().is_ok() { Ok(None) } else { Err(()) },
        };
        if covers(h, at) {
            return Ok(Some(h));
        }
        next = unsafe { GetWindow(h, GW_HWNDNEXT) };
    }
    Err(())
}
/// Is this a real window over that point? The cheapest questions come first.
fn covers(h: HWND, at: POINT) -> bool {
    unsafe {
        let mut r = RECT::default();
        if !IsWindowVisible(h).as_bool() || GetWindowRect(h, &mut r).is_err() || at.x < r.left || at.x >= r.right || at.y < r.top || at.y >= r.bottom || IsIconic(h).as_bool() {
            return false;
        }
        let style = WINDOW_EX_STYLE(GetWindowLongPtrW(h, GWL_EXSTYLE) as u32);
        if style.0 & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT).0 != 0 {
            return false;
        }
        // Windows on other virtual desktops and suspended store apps are "cloaked".
        let mut cloak = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloak as *mut _ as _, 4);
        cloak == 0
    }
}
/// Is that window maximized or snapped to part of the screen?
fn maximized(was: bool) -> bool {
    match behind() {
        // "Arranged" is Windows' word for snapped: halves, thirds and quarters of the screen.
        Ok(h) => h.is_some_and(|h| unsafe { IsZoomed(h) }.as_bool() || arranged(h)),
        Err(()) => was,
    }
}

pub fn windows(hub: Arc<Hub>) {
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let mut slow = Instant::now() - Duration::from_secs(9);
    loop {
        let mut wake = false;
        let m = maximized(hub.maximized.load(Relaxed));
        wake |= hub.maximized.swap(m, Relaxed) != m;
        if slow.elapsed() > Duration::from_millis(700) {
            slow = Instant::now();
            let f = fullscreen();
            wake |= hub.fullscreen.swap(f, Relaxed) != f;
        }
        if wake {
            hub.wake();
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub fn chores(hub: Arc<Hub>, rx: Receiver<Chore>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    for c in rx {
        match c {
            Chore::Save(c) => {
                let _ = store::save(&store::file(), &c);
            }
            Chore::Clips(Some(l)) => {
                let _ = crate::keep::save(&crate::keep::dir(), &l);
            }
            Chore::Clips(None) => crate::keep::forget(&crate::keep::dir()),
            Chore::Open(s) => shell::open(&s),
            Chore::Show(k, pid) => crate::agents::show(k, pid),
            Chore::Check(v) => {
                // A sleeping network drive can take many seconds to answer.
                let hub = hub.clone();
                std::thread::spawn(move || {
                    let gone: Vec<_> = v.into_iter().filter(|p| !p.exists()).collect();
                    if !gone.is_empty() {
                        hub.lock().gone.extend(gone);
                        hub.wake();
                    }
                });
            }
        }
    }
}

/// Reads each new clipboard entry, in order.
pub fn clips(hub: Arc<Hub>, rx: Receiver<()>, kept: bool) {
    if kept {
        let old = crate::keep::load(&crate::keep::dir());
        hub.lock().old_clips = old;
        hub.wake();
    }
    for _ in rx {
        if let Some(k) = clipboard::read().map(clipboard::pack) {
            hub.lock().copied.push(k);
            hub.wake();
        }
    }
}
/// Looked up while running, because a program that asks for it up front will not start where Windows lacks it.
fn arranged(h: HWND) -> bool {
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    type Ask = unsafe extern "system" fn(HWND) -> i32;
    static ASK: std::sync::OnceLock<Option<Ask>> = std::sync::OnceLock::new();
    let f = ASK.get_or_init(|| unsafe {
        let m = GetModuleHandleW(windows::core::w!("user32.dll")).ok()?;
        GetProcAddress(m, windows::core::s!("IsWindowArranged")).map(|p| std::mem::transmute::<_, Ask>(p))
    });
    f.is_some_and(|f| unsafe { f(h) } != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::BOOL;
    use windows::Win32::Foundation::LPARAM;

    /// The same window as a full list from Windows gives, for whatever is on screen now.
    #[test]
    #[ignore = "looks at the open windows"]
    fn live_the_quick_walk_agrees_with_the_full_list() {
        unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
            let o = &mut *(out.0 as *mut (POINT, Option<HWND>, u32));
            o.2 += 1;
            if covers(h, o.0) {
                o.1 = Some(h);
            }
            o.1.is_none().into()
        }
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let (mut quick, mut full, mut n) = (Duration::ZERO, Duration::ZERO, 0);
        for _ in 0..200 {
            let t = Instant::now();
            let a = behind();
            quick += t.elapsed();
            let mut o = (POINT { x: unsafe { GetSystemMetrics(SM_CXSCREEN) } / 2, y: 6 }, None, 0);
            let t = Instant::now();
            let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut o as *mut _ as isize)) };
            full += t.elapsed();
            n = o.2;
            assert_eq!(a, Ok(o.1));
            std::thread::sleep(Duration::from_millis(3));
        }
        println!("found after {n} windows: {:?} instead of {:?}", quick / 200, full / 200);
    }
}
