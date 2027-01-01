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
    /// Read a folder for the shelf's picker, or the places to start from.
    List(Option<PathBuf>),
    Open(String),
    /// Bring an agent's window forward.
    Show(crate::agents::Kind, Option<u32>),
}

/// A fullscreen game, video or presentation has the screen to itself.
fn fullscreen(was: bool) -> bool {
    match unsafe { SHQueryUserNotificationState() } {
        Ok(QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE) => true,
        // Windows also says "busy" for see-through overlays as large as the screen, such as NVIDIA's, which stay
        // there all day. So look for a window that really fills it.
        Ok(QUNS_BUSY) => match behind() {
            Ok(h) => h.is_some_and(fills),
            Err(()) => was,
        },
        _ => false,
    }
}
/// Does this window take up the whole main screen?
fn fills(h: HWND) -> bool {
    unsafe {
        let s = RECT { left: 0, top: 0, right: GetSystemMetrics(SM_CXSCREEN), bottom: GetSystemMetrics(SM_CYSCREEN) };
        let mut r = RECT::default();
        // The desktop itself fills it too.
        GetWindowRect(h, &mut r).is_ok() && h != GetShellWindow() && !["Progman", "WorkerW"].contains(&class(h).as_str()) && covering(r, s, IsZoomed(h).as_bool() && GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0)
    }
}
/// A maximized window with a title bar sticks out a little on every side; it can cover the screen when the taskbar hides itself.
fn covering(r: RECT, s: RECT, titled: bool) -> bool {
    let all = r.left <= s.left && r.top <= s.top && r.right >= s.right && r.bottom >= s.bottom;
    all && !(titled && r.left < s.left && r.top < s.top)
}
fn class(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut b) } as usize;
    String::from_utf16_lossy(&b[..n])
}
/// Overlays that lie over everything without being in the way. They do not always say so in their style.
fn overlay(h: HWND) -> bool {
    let mut b = [0u16; 64];
    let n = unsafe { GetWindowTextW(h, &mut b) } as usize;
    class(h) == "CEF-OSC-WIDGET" || String::from_utf16_lossy(&b[..n]).starts_with("NVIDIA GeForce Overlay")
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
        cloak == 0 && !overlay(h)
    }
}
/// Is that window maximized or snapped to part of the screen?
fn maximized(h: HWND) -> bool {
    // "Arranged" is Windows' word for snapped: halves, thirds and quarters of the screen.
    unsafe { IsZoomed(h) }.as_bool() || arranged(h) || {
        // Apps that put themselves back where they were are neither, though they fill half the screen all the same.
        let (mut r, mut work) = (RECT::default(), RECT::default());
        unsafe { GetWindowRect(h, &mut r).is_ok() && SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut work as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).is_ok() && tall(r, work) }
    }
}
/// From the top edge down to the taskbar, or to the bottom where that hides itself.
fn tall(r: RECT, work: RECT) -> bool {
    r.top <= work.top + 2 && r.bottom >= work.bottom - 2
}
/// Is this program a web browser?
fn browser(exe: &str) -> bool {
    const ALL: [&str; 29] = [
        "chrome", "msedge", "brave", "firefox", "opera", "opera_gx", "vivaldi", "arc", "zen", "librewolf", "waterfox", "floorp", "chromium", "thorium", "duckduckgo", "iexplore", "comet", "dia", "helium", "browser", "whale", "maxthon", "palemoon",
        "sidekick", "ulaa", "mullvadbrowser", "seamonkey", "basilisk", "avastbrowser",
    ];
    let name = exe.rsplit('\\').next().unwrap_or("").to_lowercase();
    ALL.contains(&name.strip_suffix(".exe").unwrap_or(&name))
}
fn program(h: HWND) -> String {
    use windows::Win32::System::Threading::*;
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
        let (mut b, mut n) = ([0u16; 600], 600);
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = windows::Win32::Foundation::CloseHandle(p);
        String::from_utf16_lossy(&b[..if ok { n as usize } else { 0 }])
    }
}

/// The pixels in this part of the screen, as blue, green, red and nothing. They are looked at and forgotten.
fn peek([x, y, w, h]: [i32; 4]) -> Option<Vec<u8>> {
    use windows::Win32::Graphics::Gdi::*;
    unsafe {
        let screen = GetDC(None);
        let mem = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(mem, bmp.into());
        let mut px = vec![0u8; (w * h * 4) as usize];
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let ok = BitBlt(mem, 0, 0, w, h, Some(screen), x, y, SRCCOPY).is_ok();
        SelectObject(mem, old);
        let ok = ok && GetDIBits(mem, bmp, 0, h as u32, Some(px.as_mut_ptr() as _), &mut info, DIB_RGB_COLORS) == h;
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        ok.then_some(px)
    }
}
/// Is there anything but one plain colour, such as letters or the edge of a tab? A slow change of colour is plain too.
fn busy(px: &[u8], w: usize) -> bool {
    let row = |r: &[u8]| -> usize {
        let at = |i: usize| [r[i * 4] as i32, r[i * 4 + 1] as i32, r[i * 4 + 2] as i32];
        (3..w).filter(|i| at(*i).iter().zip(at(i - 3)).any(|(a, b)| (a - b).abs() > 9)).count()
    };
    let across: usize = px.chunks_exact(w * 4).map(row).sum();
    // The lower edge of a tab runs along the strip.
    let down = px.chunks_exact(w * 4).zip(px.chunks_exact(w * 4).skip(2)).map(|(a, b)| (0..w).filter(|i| (0..3).any(|k| (a[i * 4 + k] as i32 - b[i * 4 + k] as i32).abs() > 9)).count()).max().unwrap_or(0);
    across > 5 || down > w / 8
}

/// Windows' Snipping Tool: whose it is, and when it was last seen.
#[derive(Default)]
struct Snip(Option<(u32, Instant)>);
impl Snip {
    /// Is its bar on the screen? While choosing what to take there is a window of a kind of its own. While it records
    /// only small ones are left, so from then on any window it keeps above all others counts.
    fn look(&mut self) -> bool {
        unsafe {
            let of = |h: HWND| {
                let mut pid = 0;
                GetWindowThreadProcessId(h, Some(&mut pid));
                pid
            };
            if let Ok(h) = FindWindowW(windows::core::w!("SnipOverlayRootWindow"), None) {
                if IsWindowVisible(h).as_bool() {
                    self.0 = Some((of(h), Instant::now()));
                    return true;
                }
            }
            let Some((pid, seen)) = &mut self.0 else { return false };
            // The windows above all others come first.
            let mut next = GetTopWindow(None);
            for _ in 0..300 {
                let Ok(h) = next else { break };
                if GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 == 0 {
                    break;
                }
                let (mut r, mut cloak) = (RECT::default(), 0u32);
                if IsWindowVisible(h).as_bool() && of(h) == *pid && GetWindowRect(h, &mut r).is_ok() && r.right - r.left > 40 && r.bottom - r.top > 16 {
                    let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloak as *mut _ as _, 4);
                    if cloak == 0 {
                        *seen = Instant::now();
                        return true;
                    }
                }
                next = GetWindow(h, GW_HWNDNEXT);
            }
            if seen.elapsed() > Duration::from_secs(20) {
                self.0 = None;
            }
            false
        }
    }
}

pub fn windows(hub: Arc<Hub>) {
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let mut last = None;
    let mut slow = Instant::now() - Duration::from_secs(9);
    let (mut snip, mut aside) = (Snip::default(), None::<Instant>);
    // When the tab bar was last looked at, and how often in a row it was bare.
    let (mut looked, mut bare) = (Instant::now(), 0);
    loop {
        // Between choosing the area and recording it there is a moment with no bar at all.
        if snip.look() {
            aside = Some(Instant::now());
        }
        let s = aside.is_some_and(|t| t.elapsed() < Duration::from_millis(700));
        let mut wake = hub.snipping.swap(s, Relaxed) != s;
        if let Ok(h) = behind() {
            if h != last {
                // Asked once for each window that comes to the front.
                last = h;
                let b = h.is_some_and(|h| browser(&program(h)));
                wake |= hub.browser.swap(b, Relaxed) != b;
                (looked, bare) = (Instant::now() - Duration::from_secs(9), 0);
            }
            let m = h.is_some_and(maximized);
            wake |= hub.maximized.swap(m, Relaxed) != m;
        }
        if slow.elapsed() > Duration::from_millis(700) {
            slow = Instant::now();
            let f = fullscreen(hub.fullscreen.load(Relaxed));
            wake |= hub.fullscreen.swap(f, Relaxed) != f;
        }
        let strip = *hub.strip.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(s) = strip.filter(|_| !hub.fullscreen.load(Relaxed) && looked.elapsed() > Duration::from_millis(450)) {
            looked = Instant::now();
            // Something there counts at once. An empty place has to stay empty for a moment.
            bare = match peek(s) {
                Some(px) if !busy(&px, s[2] as usize) => (bare + 1).min(2),
                _ => 0,
            };
            let clear = bare == 2;
            if bare != 1 {
                wake |= hub.clear.swap(clear, Relaxed) != clear;
            }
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
            Chore::List(d) => {
                let hub = hub.clone();
                std::thread::spawn(move || {
                    use crate::views::browse;
                    let v = d.as_ref().map_or_else(|| Ok(browse::places()), |d| browse::list(d));
                    let mut s = hub.lock();
                    // The person may have gone on meanwhile.
                    if s.listing.dir == d {
                        s.listing.items = Some(v.map(Arc::new).map_err(|_| ()));
                    }
                    drop(s);
                    hub.wake();
                });
            }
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
    /// Prints what the notch makes of the windows on screen now.
    #[test]
    #[ignore]
    fn live_what_is_behind() {
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let h = behind().unwrap();
        println!("behind: {:?}", h.map(|h| (program(h).rsplit('\\').next().unwrap_or("").to_string(), "slit", maximized(h), "browser", browser(&program(h)))));
    }
    #[test]
    fn a_window_from_top_to_bottom_counts_as_snapped() {
        let r = |left, top, right, bottom| RECT { left, top, right, bottom };
        let (hidden, shown) = (r(0, 0, 1920, 1200), r(0, 0, 1920, 1140));
        assert!(tall(r(951, 0, 1934, 1210), hidden), "Claude on the right half, restored rather than snapped");
        assert!(tall(r(0, 0, 960, 1149), shown));
        assert!(!tall(r(951, 0, 1934, 1000), hidden) && !tall(r(300, 40, 1500, 1210), hidden), "ordinary windows");
    }
    #[test]
    fn letters_and_tabs_are_told_from_a_bare_bar() {
        let (w, h) = (200usize, 14usize);
        let paint = |f: &dyn Fn(usize, usize) -> u8| -> Vec<u8> { (0..h).flat_map(|y| (0..w).flat_map(move |x| [(x, y); 4])).map(|(x, y)| f(x, y)).collect() };
        assert!(!busy(&paint(&|_, _| 32), w));
        assert!(!busy(&paint(&|x, _| 30 + (x / 10) as u8), w), "a soft change of colour");
        assert!(busy(&paint(&|x, y| if (90..94).contains(&x) && (4..9).contains(&y) { 200 } else { 32 }), w), "a letter");
        assert!(busy(&paint(&|x, _| if x > 120 { 60 } else { 32 }), w), "the side of a tab");
        assert!(busy(&paint(&|_, y| if y > 7 { 60 } else { 32 }), w), "the bottom of a tab");
    }
    /// Prints how long a look takes and what it makes of the middle of the screen's top.
    #[test]
    #[ignore]
    fn live_peek() {
        let _ = unsafe { windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        for x in [100, 890, 1400, 100, 890, 1400] {
            let at = Instant::now();
            let px = peek([x, 14, 408, 18]).unwrap();
            println!("{x}: {:?}, busy {}", at.elapsed(), busy(&px, 408));
        }
    }
    #[test]
    fn knows_web_browsers() {
        assert!(browser(r"C:\Program Files\Google\Chrome\Application\chrome.exe") && browser(r"D:\x\Brave.EXE") && browser("firefox.exe"));
        assert!(!browser(r"C:\Windows\explorer.exe") && !browser(r"C:\chrome\Code.exe") && !browser(""));
    }
    #[test]
    fn only_a_real_window_counts_as_fullscreen() {
        let s = RECT { left: 0, top: 0, right: 1920, bottom: 1200 };
        let r = |left, top, right, bottom| RECT { left, top, right, bottom };
        assert!(covering(s, s, false) && covering(s, s, true), "a film, a game");
        assert!(!covering(r(-8, -8, 1928, 1208), s, true), "maximized, and the taskbar hides itself");
        assert!(!covering(r(0, 0, 1920, 1152), s, false), "the taskbar shows");
    }

    /// Something like NVIDIA's overlay, but without its styles, must neither hide the notch nor count as a window.
    #[test]
    #[ignore]
    fn live_a_screen_sized_overlay_is_ignored() {
        use windows::core::w;
        unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
            extern "system" fn proc(h: HWND, m: u32, w: windows::Win32::Foundation::WPARAM, l: windows::Win32::Foundation::LPARAM) -> windows::Win32::Foundation::LRESULT {
                unsafe { DefWindowProcW(h, m, w, l) }
            }
            for (c, film) in [(w!("CEF-OSC-WIDGET"), false), (w!("SomeFilmPlayer"), true)] {
                RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), lpszClassName: c, ..Default::default() });
                let before = behind();
                let h = CreateWindowExW(WS_EX_TOPMOST, c, w!("test"), WS_POPUP, 0, 0, sw, sh, None, None, None, None).unwrap();
                let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
                let mut seen = false;
                for _ in 0..12 {
                    let mut m = MSG::default();
                    while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                        DispatchMessageW(&m);
                    }
                    std::thread::sleep(Duration::from_millis(100));
                    seen |= fullscreen(false);
                }
                let state = SHQueryUserNotificationState();
                let now = behind();
                DestroyWindow(h).unwrap();
                let tell = |h: Option<HWND>| h.map(|h| (class(h), program(h).rsplit('\\').next().unwrap_or("").to_string(), fills(h), IsZoomed(h).as_bool()));
                println!("{state:?}, hidden: {seen}, before {:?}, now {:?}", before.map(tell), now.map(tell));
                assert_eq!(now == Ok(Some(h)), film);
                if !film {
                    assert_eq!(now, before);
                    // Only what was there already may count, such as a film that is really playing.
                    assert_eq!(seen, before.is_ok_and(|h| h.is_some_and(fills)));
                } else if state.is_ok_and(|s| s == QUNS_BUSY) {
                    assert!(seen);
                }
            }
        }
    }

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
