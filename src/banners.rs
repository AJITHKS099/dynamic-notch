//! Windows' own notification switch and Do Not Disturb. A message only reaches this app when Windows has notifications
//! on; Do Not Disturb then keeps Windows' own banners away. Touched only after a clear yes, and put back afterwards.

use crate::system::Focus;
use std::mem::size_of;
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::*;
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Services::*;
use windows::Win32::System::Threading::GetCurrentProcessId;

const KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\PushNotifications");
const NAME: PCWSTR = w!("ToastEnabled");

/// What this app changed in Windows: notifications on, Do Not Disturb on.
pub type Changed = (bool, bool);

/// The person has notifications switched off for all of Windows.
pub fn off() -> bool {
    let (mut v, mut n) = (1u32, 4u32);
    let e = unsafe { RegGetValueW(HKEY_CURRENT_USER, KEY, NAME, RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)) };
    e == ERROR_SUCCESS && v == 0
}

fn switch(on: bool) -> bool {
    let v = on as u32;
    let e = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, KEY, NAME, REG_DWORD.0, Some(&v as *const _ as _), 4) };
    e == ERROR_SUCCESS && again().is_some()
}

struct Handle(SC_HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        let _ = unsafe { CloseServiceHandle(self.0) };
    }
}

/// Starts this person's notification service anew, because it reads the switch only then. Needs no administrator.
fn again() -> Option<()> {
    let session = |pid: u32| {
        let mut s = 0;
        unsafe { ProcessIdToSessionId(pid, &mut s) }.ok().map(|_| s)
    };
    let mine = session(unsafe { GetCurrentProcessId() })?;
    unsafe {
        let all = Handle(OpenSCManagerW(None, None, SC_MANAGER_CONNECT).ok()?);
        for n in crate::system::subkeys(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Services").iter().filter(|n| n.starts_with("WpnUserService_")) {
            let Ok(s) = OpenServiceW(all.0, &HSTRING::from(n.as_str()), SERVICE_START | SERVICE_STOP | SERVICE_QUERY_STATUS) else { continue };
            let s = Handle(s);
            let state = || {
                let (mut st, mut need) = (SERVICE_STATUS_PROCESS::default(), 0);
                let b = std::slice::from_raw_parts_mut(&mut st as *mut _ as *mut u8, size_of::<SERVICE_STATUS_PROCESS>());
                QueryServiceStatusEx(s.0, SC_STATUS_PROCESS_INFO, Some(b), &mut need).ok().map(|_| st)
            };
            let wait = |want| {
                let t = Instant::now();
                while t.elapsed() < Duration::from_secs(10) {
                    if state().is_some_and(|s| s.dwCurrentState == want) {
                        return true;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                false
            };
            // Someone else may be signed in too.
            if !state().is_some_and(|s| s.dwCurrentState == SERVICE_RUNNING && session(s.dwProcessId) == Some(mine)) {
                continue;
            }
            let mut st = SERVICE_STATUS::default();
            ControlService(s.0, SERVICE_CONTROL_STOP, &mut st).ok()?;
            wait(SERVICE_STOPPED);
            // Windows may have started it again by itself.
            let _ = StartServiceW(s.0, None);
            return wait(SERVICE_RUNNING).then_some(());
        }
    }
    None
}

/// Needed once on every thread that asks for Do Not Disturb; more often does no harm.
fn com() {
    use windows::Win32::System::Com::*;
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
}

/// Lets messages reach the notch without any banner of Windows' own. Where notifications are on already, everything
/// stays as the person has it.
pub fn set_up() -> Changed {
    if !off() {
        return (false, false);
    }
    com();
    let Some(f) = Focus::load() else { return (false, false) };
    let had = f.read() == Some(true);
    // Without Do Not Disturb, every app's banners would start to appear.
    if !hold(&f, true) {
        return (false, false);
    }
    // Starting the service anew can forget what was set a moment ago, so it is set and looked at again.
    if switch(true) && hold(&f, true) {
        return (true, !had);
    }
    put_back((true, !had));
    (false, false)
}
/// Sets Do Not Disturb and sees to it that it stays so.
fn hold(f: &Focus, on: bool) -> bool {
    let (t, mut good) = (Instant::now(), None);
    while t.elapsed() < Duration::from_secs(5) {
        if f.read() == Some(on) {
            if good.get_or_insert_with(Instant::now).elapsed() > Duration::from_millis(600) {
                return true;
            }
        } else {
            good = None;
            f.set(on);
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    false
}
/// Something may have ended Do Not Disturb since: then every message would come twice, from Windows and from here.
/// Only where this app was allowed to switch it on.
pub fn keep((_, disturb): Changed) -> bool {
    if !disturb || off() {
        return false;
    }
    com();
    Focus::load().is_some_and(|f| f.read() == Some(false) && hold(&f, true))
}
/// Undoes that, except what the person has changed since.
pub fn put_back((notifications, disturb): Changed) {
    if notifications && !off() {
        switch(false);
    }
    com();
    if let Some(f) = Focus::load().filter(|f| disturb && f.read() == Some(true)) {
        hold(&f, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "switches Do Not Disturb off and on"]
    fn live_it_is_kept() {
        com();
        let f = Focus::load().unwrap();
        let before = f.read();
        assert!(!off() && hold(&f, false));
        assert!(!keep((true, false)) && f.read() == Some(false), "never without a yes");
        assert!(keep((true, true)) && f.read() == Some(true));
        assert!(!keep((true, true)), "nothing left to do");
        println!("before {before:?}, now {:?}", f.read());
        assert!(hold(&f, before == Some(true)));
    }

    #[test]
    #[ignore = "switches Windows' notifications off and on again"]
    fn live_set_up_and_put_back() {
        com();
        let f = Focus::load().unwrap();
        let before = (off(), f.read());
        println!("before: notifications off {}, do not disturb {:?}", before.0, before.1);
        // As on a PC where both are off.
        assert!(switch(false) && off());
        assert!(hold(&f, false));
        let t = Instant::now();
        let c = set_up();
        println!("set up in {:?}: {c:?}", t.elapsed());
        assert_eq!((c, off(), f.read()), ((true, true), false, Some(true)));
        assert_eq!(set_up(), (false, false), "nothing left to do");
        put_back(c);
        assert_eq!((off(), f.read()), (true, Some(false)));
        // As it was before the test.
        assert!(switch(!before.0));
        assert!(hold(&f, before.1 == Some(true)));
        std::thread::sleep(Duration::from_secs(3));
        assert_eq!((off(), f.read()), before, "and it lasts");
    }
}
