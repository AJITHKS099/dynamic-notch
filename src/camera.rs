//! Who is using the camera, as Windows' camera service reports it, and a switch that closes it to every app.
//!
//! The privacy settings also keep a usage record, but newer versions of Windows do not always write it.

use crate::state::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use windows::core::{implement, s, w, Interface, Ref, Result, HRESULT, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Foundation::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};

/// The app filming right now, and whether anything is.
static APP: Mutex<String> = Mutex::new(String::new());
static BUSY: AtomicBool = AtomicBool::new(false);

pub fn user() -> Option<String> {
    BUSY.load(Relaxed).then(|| APP.lock().unwrap_or_else(|e| e.into_inner()).clone())
}

pub fn app_of(pid: u32) -> String {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return "An app".into() };
        let (mut b, mut n) = ([0u16; 600], 600);
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(p);
        let path = String::from_utf16_lossy(&b[..if ok { n as usize } else { 0 }]);
        match path.rsplit('\\').next().unwrap_or("") {
            "" => "An app".into(),
            "WindowsCamera.exe" => "Camera".into(),
            f => crate::system::app_name(f),
        }
    }
}

#[implement(IMFSensorActivitiesReportCallback)]
struct Report(Arc<Hub>);
impl IMFSensorActivitiesReportCallback_Impl for Report_Impl {
    fn OnActivitiesReport(&self, all: Ref<IMFSensorActivitiesReport>) -> Result<()> {
        let mut who = None;
        unsafe {
            let all = all.ok()?;
            for i in 0..all.GetCount()? {
                let cam = all.GetActivityReport(i)?;
                for k in 0..cam.GetProcessCount()? {
                    let p = cam.GetProcessActivity(k)?;
                    if p.GetStreamingState()?.as_bool() {
                        who = Some(p.GetProcessId()?);
                    }
                }
            }
        }
        if let Some(pid) = who {
            *APP.lock().unwrap_or_else(|e| e.into_inner()) = app_of(pid);
        }
        BUSY.store(who.is_some(), Relaxed);
        // Shown at once, rather than at the next look around.
        let mut s = self.0.lock();
        s.sys.camera = s.sys.camera.map(|c| if c == Access::Blocked { c } else if who.is_some() { Access::InUse } else { Access::Allowed });
        s.sys.camera_app = user();
        drop(s);
        self.0.wake();
        Ok(())
    }
}

/// Keeps reporting for as long as the result is held. The thread must have started COM. Fails on Windows versions without it.
pub fn watch(hub: &Arc<Hub>) -> Result<IMFSensorActivityMonitor> {
    type Make = unsafe extern "system" fn(*mut std::ffi::c_void, *mut *mut std::ffi::c_void) -> HRESULT;
    unsafe {
        let make: Make = std::mem::transmute(GetProcAddress(LoadLibraryW(w!("mfsensorgroup.dll"))?, s!("MFCreateSensorActivityMonitor")).ok_or(windows::core::Error::from(E_NOTIMPL))?);
        // Looked up as it runs, since some editions of Windows come without media features.
        type Startup = unsafe extern "system" fn(u32, u32) -> HRESULT;
        let startup: Startup = std::mem::transmute(GetProcAddress(LoadLibraryW(w!("mfplat.dll"))?, s!("MFStartup")).ok_or(windows::core::Error::from(E_NOTIMPL))?);
        startup(MF_VERSION, MFSTARTUP_LITE).ok()?;
        let back: IMFSensorActivitiesReportCallback = Report(hub.clone()).into();
        let mut p = std::ptr::null_mut();
        make(back.as_raw(), &mut p).ok()?;
        let m = IMFSensorActivityMonitor::from_raw(p);
        m.Start()?;
        Ok(m)
    }
}

/// Set while Windows asks for permission.
pub static ASKING: AtomicBool = AtomicBool::new(false);

/// Switches every camera on or off, for all apps. Only an administrator may, so Windows asks first.
/// Newer versions of Windows ignore programs that change the camera's privacy setting; this they respect.
pub fn switch(on: bool) -> bool {
    if ASKING.swap(true, Relaxed) {
        return false;
    }
    let exe = HSTRING::from(std::env::current_exe().unwrap_or_default().as_os_str());
    let args = HSTRING::from(if on { "--camera on" } else { "--camera off" });
    let mut i = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOCLOSEPROCESS, lpVerb: w!("runas"), lpFile: PCWSTR(exe.as_ptr()), lpParameters: PCWSTR(args.as_ptr()), ..Default::default() };
    let done = unsafe {
        ShellExecuteExW(&mut i).is_ok() && {
            WaitForSingleObject(i.hProcess, 60_000);
            let mut code = 1;
            let _ = GetExitCodeProcess(i.hProcess, &mut code);
            let _ = CloseHandle(i.hProcess);
            code == 0
        }
    };
    ASKING.store(false, Relaxed);
    done
}

/// The part that runs with permission: `--camera on` or `--camera off`.
pub fn switch_here(on: bool) -> bool {
    let all: Vec<_> = crate::system::cameras(true).iter().filter_map(|c| crate::system::node(c)).collect();
    let mut ok = !all.is_empty();
    for (dev, off) in all {
        if off == on {
            ok &= unsafe { if on { CM_Enable_DevNode(dev, 0) } else { CM_Disable_DevNode(dev, CM_DISABLE_PERSIST) } } == CR_SUCCESS;
        }
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints who films during ten seconds. Open a camera app meanwhile.
    #[test]
    #[ignore]
    fn live_camera_watch() {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        let hub = Hub::new();
        hub.lock().sys.camera = Some(Access::Allowed);
        let m = watch(&hub).expect("this Windows reports camera use");
        let (mut last, t) = (None, std::time::Instant::now());
        while t.elapsed().as_secs() < 10 {
            let now = (hub.lock().sys.camera, user());
            if last.as_ref() != Some(&now) {
                println!("{:>5} ms {now:?}", t.elapsed().as_millis());
                last = Some(now);
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        unsafe { m.Stop().unwrap() };
    }
}
