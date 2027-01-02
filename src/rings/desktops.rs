#![allow(non_snake_case)]
//! Virtual desktops: listing (registry), window membership (documented COM) and switching.
//! Switching without Windows' slide animation needs an undocumented interface; it is only used
//! when Explorer answers to the exact interface id, otherwise Ctrl+Win+Arrow is sent instead.
use std::ffi::c_void;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{Common::IObjectArray, IVirtualDesktopManager, VirtualDesktopManager};

const ROOT: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\VirtualDesktops");
pub const CLSID_SHELL: GUID = GUID::from_u128(0xC2F03A33_21F5_47FA_B4BB_156362A2F239);
const SID_MANAGER: GUID = GUID::from_u128(0xC5E0CDCA_7B6E_41B2_9FC4_D93975CC467B);
const IID_DESKTOP: GUID = GUID::from_u128(0x3F07F4BE_B107_441A_AF0F_39D82529072C);

#[windows_core::interface("53F5CA0B-158F-4124-900C-057158060B27")]
unsafe trait IManagerInternal: IUnknown {
    fn GetCount(&self, n: *mut u32) -> HRESULT;
    fn MoveViewToDesktop(&self, v: *mut c_void, d: *mut c_void) -> HRESULT;
    fn CanViewMoveDesktops(&self, v: *mut c_void, b: *mut i32) -> HRESULT;
    fn GetCurrentDesktop(&self, d: *mut *mut c_void) -> HRESULT;
    fn GetDesktops(&self, a: *mut *mut c_void) -> HRESULT;
    fn GetAdjacentDesktop(&self, d: *mut c_void, dir: i32, o: *mut *mut c_void) -> HRESULT;
    fn SwitchDesktop(&self, d: *mut c_void) -> HRESULT;
}

pub fn reg_bytes(path: PCWSTR, name: PCWSTR) -> Option<Vec<u8>> {
    unsafe {
        let mut n = 0u32;
        RegGetValueW(HKEY_CURRENT_USER, path, name, RRF_RT_ANY, None, None, Some(&mut n)).ok().ok()?;
        let mut b = vec![0u8; n as usize];
        RegGetValueW(HKEY_CURRENT_USER, path, name, RRF_RT_ANY, None, Some(b.as_mut_ptr() as _), Some(&mut n)).ok().ok()?;
        b.truncate(n as usize);
        Some(b)
    }
}

pub fn reg_string(path: PCWSTR, name: PCWSTR) -> Option<String> {
    let b = reg_bytes(path, name)?;
    let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
    Some(String::from_utf16_lossy(&u)).filter(|s| !s.is_empty())
}

fn guid(b: &[u8]) -> GUID {
    GUID::from_values(u32::from_le_bytes(b[0..4].try_into().unwrap()), u16::from_le_bytes(b[4..6].try_into().unwrap()), u16::from_le_bytes(b[6..8].try_into().unwrap()), b[8..16].try_into().unwrap())
}

/// All desktops in order, plus the index of the current one.
pub fn list() -> (Vec<GUID>, usize) {
    let ids: Vec<GUID> = reg_bytes(ROOT, w!("VirtualDesktopIDs")).unwrap_or_default().chunks_exact(16).map(guid).collect();
    let cur = reg_bytes(ROOT, w!("CurrentVirtualDesktop")).filter(|b| b.len() == 16).map(|b| guid(&b));
    let i = cur.and_then(|c| ids.iter().position(|d| *d == c)).unwrap_or(0);
    if ids.is_empty() {
        (vec![GUID::zeroed()], 0)
    } else {
        (ids, i)
    }
}

pub fn wallpaper(id: &GUID) -> Option<String> {
    let p = HSTRING::from(format!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\VirtualDesktops\\Desktops\\{{{:?}}}", id));
    reg_string(PCWSTR(p.as_ptr()), w!("Wallpaper")).or_else(|| reg_string(w!("Control Panel\\Desktop"), w!("WallPaper")))
}

pub struct Membership(IVirtualDesktopManager);
impl Membership {
    pub fn new() -> Result<Self> {
        unsafe { Ok(Self(CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_ALL)?)) }
    }
    pub fn on_current(&self, h: HWND) -> bool {
        unsafe { self.0.IsWindowOnCurrentVirtualDesktop(h).is_ok_and(|b| b.as_bool()) }
    }
    /// Desktop a window belongs to; `None` for windows that are not on any one desktop.
    pub fn of(&self, h: HWND) -> Option<GUID> {
        unsafe { self.0.GetWindowDesktopId(h).ok().filter(|g| *g != GUID::zeroed()) }
    }
}

fn internal() -> Result<IManagerInternal> {
    unsafe {
        let sp: IServiceProvider = CoCreateInstance(&CLSID_SHELL, None, CLSCTX_LOCAL_SERVER)?;
        sp.QueryService(&SID_MANAGER)
    }
}

fn switch_direct(i: usize) -> Result<()> {
    unsafe {
        let m = internal()?;
        let mut p = std::ptr::null_mut();
        m.GetDesktops(&mut p).ok()?;
        let arr = IObjectArray::from_raw(p);
        let vt = arr.vtable();
        let mut d = std::ptr::null_mut();
        (vt.GetAt)(arr.as_raw(), i as u32, &IID_DESKTOP, &mut d).ok()?;
        let keep = IUnknown::from_raw(d);
        let r = m.SwitchDesktop(d).ok();
        drop(keep);
        r
    }
}

/// Switch to desktop `i`. Returns true when it happened without Windows' own animation.
pub fn switch(i: usize) -> bool {
    let (_, cur) = list();
    if i == cur {
        return true;
    }
    if switch_direct(i).is_ok() {
        return true;
    }
    let key = if i > cur { VK_RIGHT } else { VK_LEFT };
    for _ in 0..i.abs_diff(cur) {
        send_keys(&[VK_LCONTROL, VK_LWIN, key]);
    }
    false
}

/// Press the keys in order, release in reverse.
pub fn send_keys(keys: &[VIRTUAL_KEY]) {
    let mk = |k: VIRTUAL_KEY, up: bool| {
        let mut f = KEYBD_EVENT_FLAGS(0);
        if [VK_LEFT, VK_RIGHT, VK_LWIN].contains(&k) {
            f |= KEYEVENTF_EXTENDEDKEY;
        }
        if up {
            f |= KEYEVENTF_KEYUP;
        }
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, dwFlags: f, ..Default::default() } } }
    };
    let v: Vec<INPUT> = keys.iter().map(|k| mk(*k, false)).chain(keys.iter().rev().map(|k| mk(*k, true))).collect();
    unsafe {
        SendInput(&v, size_of::<INPUT>() as i32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Looks at this computer without switching: cargo test -- --ignored --nocapture direct
    #[test]
    #[ignore]
    fn direct() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        println!("desktops {:?}", list());
        let m = match internal() {
            Ok(m) => m,
            Err(e) => {
                println!("manager: {e:?}");
                return;
            }
        };
        let mut n = 0;
        println!("count {:?} {n}", unsafe { m.GetCount(&mut n) });
        println!("n {n}");
        println!("to the current one: {:?}", switch_direct(list().1));
    }
}
