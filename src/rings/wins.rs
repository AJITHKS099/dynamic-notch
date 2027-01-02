//! Which windows are open, whose they are, and what covers the screen.
use super::desktops::Membership;
use std::collections::HashMap;
use std::ffi::c_void;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Storage::EnhancedStorage::*;
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::PropertiesSystem::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// `key` is what starts the app: a lowercase exe path or shell:AppsFolder\<id>.
#[derive(Clone)]
pub struct Win {
    pub h: isize,
    pub key: String,
}

pub fn hwnd(h: isize) -> HWND {
    HWND(h as *mut _)
}
pub fn class(h: HWND) -> String {
    let mut b = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut b) };
    String::from_utf16_lossy(&b[..n as usize])
}
pub fn title(h: HWND) -> String {
    let mut b = [0u16; 256];
    let n = unsafe { GetWindowTextW(h, &mut b) };
    String::from_utf16_lossy(&b[..n as usize])
}
pub fn pid(h: HWND) -> u32 {
    let mut p = 0;
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut p));
    }
    p
}

/// Every top-level window, front to back.
pub fn top_level() -> Vec<HWND> {
    unsafe extern "system" fn f(h: HWND, l: LPARAM) -> BOOL {
        (*(l.0 as *mut Vec<HWND>)).push(h);
        true.into()
    }
    let mut v: Vec<HWND> = vec![];
    unsafe {
        let _ = EnumWindows(Some(f), LPARAM(&mut v as *mut _ as isize));
    }
    v
}

/// A small tool that keeps itself above everything and out of pictures, such as the bar of a screen recorder.
pub fn gadget(h: HWND) -> bool {
    unsafe {
        let mut how = 0u32;
        GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 && GetWindowDisplayAffinity(h, &mut how).is_ok() && how != 0
    }
}

/// Would Windows give this window a taskbar button?
pub fn is_app_window(h: HWND, mem: &Membership) -> bool {
    unsafe {
        if !IsWindowVisible(h).as_bool() || pid(h) == GetCurrentProcessId() {
            return false;
        }
        let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        let app = ex & WS_EX_APPWINDOW.0 != 0;
        if !app && (ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0 || GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid())) {
            return false;
        }
        if GetWindowTextLengthW(h) == 0 {
            return false;
        }
        let mut cloak = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloak as *mut _ as _, 4);
        // Cloaked is normal on another desktop; otherwise it is a suspended Store app.
        if cloak != 0 && (cloak != DWM_CLOAKED_SHELL || mem.of(h).is_none() || mem.on_current(h)) {
            return false;
        }
        !matches!(class(h).as_str(), "Progman" | "WorkerW" | "Windows.UI.Core.CoreWindow")
    }
}

fn key_of(h: HWND) -> Option<String> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid(h)).ok()?;
        let (mut b, mut n) = ([0u16; 1024], 1024u32);
        let path = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).ok().map(|_| String::from_utf16_lossy(&b[..n as usize]).to_lowercase());
        let (mut a, mut m) = ([0u16; 256], 256u32);
        let mut id = (GetApplicationUserModelId(p, &mut m, Some(PWSTR(a.as_mut_ptr()))).is_ok() && m > 1).then(|| String::from_utf16_lossy(&a[..m as usize - 1]));
        let _ = CloseHandle(p);
        let path = path?;
        if path.ends_with("applicationframehost.exe") {
            let s: IPropertyStore = SHGetPropertyStoreForWindow(h).ok()?;
            id = Some(s.GetValue(&PKEY_AppUserModel_ID).ok()?.to_string()).filter(|s| s.contains('!'));
        }
        Some(id.map(|i| format!("shell:AppsFolder\\{i}")).unwrap_or(path))
    }
}

#[derive(Default)]
pub struct Apps {
    keys: HashMap<isize, Option<String>>,
}
impl Apps {
    /// Open app windows, front to back.
    pub fn windows(&mut self, mem: &Membership) -> Vec<Win> {
        let all = top_level();
        self.keys.retain(|k, _| all.iter().any(|h| h.0 as isize == *k));
        all.into_iter()
            .filter(|h| is_app_window(*h, mem))
            .filter_map(|h| {
                let k = self.keys.entry(h.0 as isize).or_insert_with(|| key_of(h)).clone()?;
                Some(Win { h: h.0 as isize, key: k })
            })
            .collect()
    }
}

/// The Windows taskbar.
pub fn taskbar() -> Option<HWND> {
    unsafe {
        let mut h = None;
        loop {
            h = FindWindowExW(None, h, w!("Shell_TrayWnd"), None).ok().filter(|h| !h.is_invalid());
            match h {
                None => return None,
                Some(x) if pid(x) != GetCurrentProcessId() => return Some(x),
                _ => {}
            }
        }
    }
}

pub fn work_area() -> RECT {
    unsafe {
        let mut r = RECT::default();
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut r as *mut _ as *mut c_void), Default::default());
        r
    }
}

/// Turn Windows' own minimise animation on or off for this session; returns the previous state.
pub fn minimise_animation(on: bool) -> bool {
    unsafe {
        let mut a = ANIMATIONINFO { cbSize: size_of::<ANIMATIONINFO>() as u32, iMinAnimate: 0 };
        let _ = SystemParametersInfoW(SPI_GETANIMATION, a.cbSize, Some(&mut a as *mut _ as _), Default::default());
        let was = a.iMinAnimate != 0;
        a.iMinAnimate = on as i32;
        let _ = SystemParametersInfoW(SPI_SETANIMATION, a.cbSize, Some(&mut a as *mut _ as _), Default::default());
        was
    }
}

/// Where a minimised window will come back.
pub fn restored(h: isize, work: RECT) -> Option<[f32; 4]> {
    unsafe {
        let h = hwnd(h);
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        if !IsIconic(h).as_bool() || GetWindowPlacement(h, &mut p).is_err() {
            return None;
        }
        // Windows counts this rectangle from the corner of the work area.
        let r = p.rcNormalPosition;
        let r = if p.flags.0 & WPF_RESTORETOMAXIMIZED.0 != 0 { work } else { RECT { left: r.left + work.left, top: r.top + work.top, right: r.right + work.left, bottom: r.bottom + work.top } };
        Some([r.left as f32, r.top as f32, r.right as f32, r.bottom as f32])
    }
}

/// Is a game, video or slideshow covering the whole screen?
pub fn fullscreen(sw: i32, sh: i32) -> bool {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() || pid(h) == GetCurrentProcessId() {
            return false;
        }
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        r.left <= 0
            && r.top <= 0
            && r.right >= sw
            && r.bottom >= sh
            && !IsZoomed(h).as_bool()
            && !matches!(class(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Windows.UI.Core.CoreWindow" | "XamlExplorerHostIslandWindow" | "ForegroundStaging" | "MultitaskingViewFrame")
    }
}

/// Front-most window that belongs to the given desktop.
pub fn first_on(mem: &super::desktops::Membership, id: &GUID) -> Option<HWND> {
    top_level().into_iter().find(|h| is_app_window(*h, mem) && unsafe { !IsIconic(*h).as_bool() } && mem.of(*h) == Some(*id))
}
