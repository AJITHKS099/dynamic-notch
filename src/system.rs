//! Radios, power plans, Do Not Disturb, battery, and who may use the microphone and camera.

use crate::state::*;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::Duration;
use windows::core::{s, w, Interface, GUID, HRESULT, HSTRING, PCWSTR, PWSTR};
use windows::Devices::Enumeration::{DeviceAccessInformation, DeviceAccessStatus, DeviceClass};
use windows::Devices::Radios::*;
use windows::Win32::Foundation::*;
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Devices::Properties::DEVPKEY_Device_InstanceId;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Power::*;
use windows::Win32::System::Registry::*;

const SAVER: GUID = GUID::from_u128(0xa1841308_3541_4fab_bc81_f71556f20b4a);
const BALANCED: GUID = GUID::from_u128(0x381b4222_f694_41f0_9685_ff5bb260df2e);
const HIGH: GUID = GUID::from_u128(0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c);
/// Finer steps that newer Windows offers within the Balanced plan.
const MODES: [GUID; 3] = [GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a), GUID::from_u128(0), GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238)];
const PLANS: [GUID; 3] = [SAVER, BALANCED, HIGH];
const VIDEO: GUID = GUID::from_u128(0x7516b95f_f776_4464_8c53_06167f40cc99);
const BRIGHTNESS: GUID = GUID::from_u128(0xaded5e82_b909_4619_9949_f5d71dac0bcb);
const NO_GROUP: GUID = GUID::from_u128(0xfea3413e_7e05_4911_9a71_700331f1c294);
/// What a plan is meant for: 0 saving power, 1 speed, 2 both.
const PERSONALITY: GUID = GUID::from_u128(0x245d8541_3943_4422_b025_13a784f679b7);

/// Our mode (0 battery, 1 balanced, 2 performance) for a plan's personality.
fn mode_of(personality: u32) -> usize {
    [0, 2, 1].get(personality as usize).copied().unwrap_or(1)
}
/// The plan for a mode: Windows' own if this PC lists it, else one made for the same purpose.
fn pick(plans: &[(GUID, usize)], mode: usize) -> Option<GUID> {
    let own = plans.iter().find(|p| p.0 == PLANS[mode]);
    own.or(plans.iter().find(|p| p.1 == mode)).map(|p| p.0)
}

type GetFn = unsafe extern "system" fn(*mut GUID) -> u32;
type SetFn = unsafe extern "system" fn(GUID) -> u32;
/// The power plans from Control Panel, plus the finer modes where Windows has them.
struct Power {
    get: Option<GetFn>,
    set: Option<SetFn>,
}
impl Power {
    fn load() -> Power {
        unsafe {
            let m = LoadLibraryW(w!("powrprof.dll")).unwrap_or_default();
            // The "effective" mode can stay put whatever is chosen, so ask for the chosen one.
            let get = GetProcAddress(m, s!("PowerGetActualOverlayScheme")).or(GetProcAddress(m, s!("PowerGetEffectiveOverlayScheme")));
            let set = GetProcAddress(m, s!("PowerSetActiveOverlayScheme"));
            Power { get: get.map(|f| std::mem::transmute::<_, GetFn>(f)), set: set.map(|f| std::mem::transmute::<_, SetFn>(f)) }
        }
    }
    fn purpose(g: &GUID) -> usize {
        if let Some(i) = PLANS.iter().position(|p| p == g) {
            return i;
        }
        let mut v = 2;
        let _ = unsafe { PowerReadACValueIndex(None, Some(g), Some(&NO_GROUP), Some(&PERSONALITY), &mut v) };
        mode_of(v)
    }
    fn plans() -> Vec<(GUID, usize)> {
        let mut v = vec![];
        for i in 0.. {
            let (mut g, mut n) = (GUID::zeroed(), 16);
            if unsafe { PowerEnumerate(None, None, None, ACCESS_SCHEME, i, Some(&mut g as *mut _ as _), &mut n) } != ERROR_SUCCESS {
                break;
            }
            v.push((g, Self::purpose(&g)));
        }
        v
    }
    fn active() -> Option<GUID> {
        unsafe {
            let mut p = std::ptr::null_mut();
            if PowerGetActiveScheme(None, &mut p) != ERROR_SUCCESS || p.is_null() {
                return None;
            }
            let g = *p;
            LocalFree(Some(HLOCAL(p as _)));
            Some(g)
        }
    }
    fn read(&self) -> Option<usize> {
        let plan = Self::purpose(&Self::active()?);
        if plan != 1 {
            return Some(plan);
        }
        let mut g = GUID::zeroed();
        let fine = self.get.filter(|f| unsafe { f(&mut g) } == 0).and_then(|_| MODES.iter().position(|m| *m == g));
        Some(fine.unwrap_or(1))
    }
    fn choose(&self, mode: usize, bright: Option<f32>) {
        let mode = mode.min(2);
        let mut plan = pick(&Self::plans(), mode);
        if plan.is_none() {
            // Many PCs list only Balanced. This makes a visible copy of Windows' own hidden plan.
            let mut p = std::ptr::null_mut();
            if unsafe { PowerDuplicateScheme(None, &PLANS[mode], &mut p) } == ERROR_SUCCESS && !p.is_null() {
                plan = Some(unsafe { *p });
                unsafe { LocalFree(Some(HLOCAL(p as _))) };
            }
        }
        // Plans carry their own brightness. Handing over the present one first means the screen does not jump.
        if let (Some(g), Some(b)) = (plan, bright) {
            let b = (b * 100.0).round() as u32;
            unsafe {
                if battery().is_some_and(|(_, plugged)| !plugged) {
                    let _ = PowerWriteDCValueIndex(None, &g, Some(&VIDEO), Some(&BRIGHTNESS), b);
                } else {
                    let _ = PowerWriteACValueIndex(None, &g, Some(&VIDEO), Some(&BRIGHTNESS), b);
                }
            }
        }
        unsafe {
            let ok = plan.is_some_and(|g| PowerSetActiveScheme(None, Some(&g)) == ERROR_SUCCESS && Self::active() == Some(g));
            if !ok {
                let _ = PowerSetActiveScheme(None, Some(&BALANCED));
            }
            if let Some(f) = self.set {
                f(MODES[mode]);
            }
        }
    }
}

/// Windows' Do Not Disturb. It has no public interface; this is the one its own settings use.
#[windows_core::interface("6bff4732-81ec-4ffb-ae67-b6c1bc29631f")]
unsafe trait IQuietHours: windows_core::IUnknown {
    fn profile(&self, out: *mut PWSTR) -> HRESULT;
    fn set_profile(&self, name: PCWSTR) -> HRESULT;
}
struct Focus(IQuietHours);
impl Focus {
    fn load() -> Option<Focus> {
        const ID: GUID = GUID::from_u128(0xf53321fa_34f8_4b7f_b9a3_361877cb94cf);
        unsafe { CoCreateInstance(&ID, None, CLSCTX_INPROC_SERVER | CLSCTX_LOCAL_SERVER) }.ok().map(Focus)
    }
    fn read(&self) -> Option<bool> {
        unsafe {
            let mut p = PWSTR::null();
            self.0.profile(&mut p).ok().ok()?;
            let s = p.to_string().ok()?;
            CoTaskMemFree(Some(p.0 as _));
            Some(!s.ends_with("Unrestricted"))
        }
    }
    fn set(&self, on: bool) {
        let n = if on { w!("Microsoft.QuietHoursProfile.PriorityOnly") } else { w!("Microsoft.QuietHoursProfile.Unrestricted") };
        let _ = unsafe { self.0.set_profile(n) };
    }
}

fn battery() -> Option<(u8, bool)> {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s).ok()? };
    (s.BatteryFlag & 128 == 0 && s.BatteryLifePercent <= 100).then_some((s.BatteryLifePercent, s.ACLineStatus == 1))
}

fn subkeys(root: HKEY, path: &str) -> Vec<String> {
    let mut v = vec![];
    unsafe {
        let mut k = HKEY::default();
        if RegOpenKeyExW(root, &HSTRING::from(path), None, KEY_READ, &mut k).is_err() {
            return v;
        }
        for i in 0.. {
            let mut b = [0u16; 256];
            let mut n = 256;
            if RegEnumKeyExW(k, i, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None).is_err() {
                break;
            }
            v.push(String::from_utf16_lossy(&b[..n as usize]));
        }
        let _ = RegCloseKey(k);
    }
    v
}
fn qword(root: HKEY, path: &str, name: PCWSTR) -> Option<u64> {
    let (mut v, mut n) = (0u64, 8u32);
    let e = unsafe { RegGetValueW(root, &HSTRING::from(path), name, RRF_RT_REG_QWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)) };
    (e == ERROR_SUCCESS).then_some(v)
}

/// "C:#Program Files#Zoom#Zoom.exe" and "MSTeams_8wekyb3d8bbwe" become readable names.
pub fn app_name(key: &str) -> String {
    let last = key.rsplit('#').next().unwrap_or(key);
    let base = last.strip_suffix(".exe").or(last.strip_suffix(".EXE")).unwrap_or(last);
    let base = base.split('_').next().unwrap_or(base).rsplit('.').next().unwrap_or(base);
    let mut c = base.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// Where Windows keeps who may use a device, and who does.
fn store(device: &str) -> String {
    format!(r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\{device}")
}
/// The first other app holding the device, and since when: a stop time of zero means "still in use".
fn user_of(device: &str) -> Option<(String, u64)> {
    let root = store(device);
    let me = std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase())).unwrap_or_default();
    let desktop = format!(r"{root}\NonPackaged");
    let packaged = subkeys(HKEY_CURRENT_USER, &root).into_iter().filter(|k| k != "NonPackaged").map(|k| (format!(r"{root}\{k}"), k));
    let plain = subkeys(HKEY_CURRENT_USER, &desktop).into_iter().map(|k| (format!(r"{desktop}\{k}"), k));
    packaged
        .chain(plain)
        .filter(|(_, k)| !k.to_lowercase().ends_with(&me))
        .find_map(|(p, k)| {
            let start = qword(HKEY_CURRENT_USER, &p, w!("LastUsedTimeStart"))?;
            let stop = qword(HKEY_CURRENT_USER, &p, w!("LastUsedTimeStop"))?;
            (stop == 0 && start > 0).then(|| (app_name(&k), start / 10_000_000))
        })
}
/// True when Windows' privacy settings close the device to every app, for this PC or this account.
fn denied(device: &str) -> bool {
    let kind = if device == "webcam" { DeviceClass::VideoCapture } else { DeviceClass::AudioCapture };
    let said = DeviceAccessInformation::CreateFromDeviceClass(kind).and_then(|d| d.CurrentStatus());
    said.is_ok_and(|s| s == DeviceAccessStatus::DeniedByUser || s == DeviceAccessStatus::DeniedBySystem)
        || [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER].into_iter().any(|root| {
            let (mut b, mut n) = ([0u16; 16], 32u32);
            let e = unsafe { RegGetValueW(root, &HSTRING::from(store(device)), w!("Value"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
            e == ERROR_SUCCESS && String::from_utf16_lossy(&b).starts_with("Deny")
        })
}
fn access(blocked: bool, used: bool) -> Access {
    match (blocked, used) {
        (true, _) => Access::Blocked,
        (_, true) => Access::InUse,
        _ => Access::Allowed,
    }
}

/// The cameras Windows knows: those working now, or all it has seen.
pub fn cameras(all: bool) -> Vec<String> {
    const CAMERAS: GUID = GUID::from_u128(0xe5323777_f976_4f5b_9b55_b94699c46e44);
    let which = if all { CM_GET_DEVICE_INTERFACE_LIST_ALL_DEVICES } else { CM_GET_DEVICE_INTERFACE_LIST_PRESENT };
    unsafe {
        let mut n = 0;
        if CM_Get_Device_Interface_List_SizeW(&mut n, &CAMERAS, PCWSTR::null(), which) != CR_SUCCESS || n < 2 {
            return vec![];
        }
        let mut b = vec![0u16; n as usize];
        if CM_Get_Device_Interface_ListW(&CAMERAS, PCWSTR::null(), &mut b, which) != CR_SUCCESS {
            return vec![];
        }
        b.split(|c| *c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect()
    }
}
/// The device behind a camera, and whether it is switched off. None when it is not plugged in.
pub fn node(camera: &str) -> Option<(u32, bool)> {
    unsafe {
        let (mut kind, mut id, mut n) = (Default::default(), [0u16; 400], 800u32);
        if CM_Get_Device_Interface_PropertyW(&HSTRING::from(camera), &DEVPKEY_Device_InstanceId, &mut kind, Some(id.as_mut_ptr() as _), &mut n, 0) != CR_SUCCESS {
            return None;
        }
        let (mut dev, mut status, mut problem) = (0, Default::default(), Default::default());
        let ok = CM_Locate_DevNodeW(&mut dev, PCWSTR(id.as_ptr()), CM_LOCATE_DEVNODE_NORMAL) == CR_SUCCESS && CM_Get_DevNode_Status(&mut status, &mut problem, dev, 0) == CR_SUCCESS;
        ok.then_some((dev, problem == CM_PROB_DISABLED))
    }
}
/// Whether a camera is ready, or only switched off (as some laptops' camera keys do). None without one.
pub fn camera_on() -> Option<bool> {
    if !cameras(false).is_empty() {
        return Some(true);
    }
    cameras(true).iter().any(|c| node(c).is_some_and(|n| n.1)).then_some(false)
}

/// The first other app recording from any microphone, and since when. `old` keeps the start time of one already known.
fn recording(old: Option<(String, u64)>) -> Option<(String, u64)> {
    let pid = unsafe {
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let mics = en.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE).ok()?;
        (0..mics.GetCount().ok()?).find_map(|i| {
            let all = mics.Item(i).ok()?.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None).ok()?.GetSessionEnumerator().ok()?;
            (0..all.GetCount().ok()?).find_map(|k| {
                let s: IAudioSessionControl2 = all.GetSession(k).ok()?.cast().ok()?;
                let pid = s.GetProcessId().ok()?;
                (s.GetState().ok()? == AudioSessionStateActive && pid != 0 && pid != std::process::id()).then_some(pid)
            })
        })?
    };
    let app = crate::camera::app_of(pid);
    let since = old.filter(|o| o.0 == app).map_or(crate::clipboard::now() as u64 + 11_644_473_600, |o| o.1);
    Some((app, since))
}

pub fn run(hub: Arc<Hub>, rx: Receiver<SysCmd>, bright: std::sync::mpsc::Sender<crate::bright::Want>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let _ = Radio::RequestAccessAsync().and_then(|o| o.join());
    let radios: Vec<Radio> = Radio::GetRadiosAsync().and_then(|o| o.join()).map(|v| v.into_iter().collect()).unwrap_or_default();
    let find = |k: RadioKind| radios.iter().find(|r| r.Kind().is_ok_and(|x| x == k));
    let is_on = |k| find(k).and_then(|r| r.State().ok()).map(|s| s == RadioState::On);
    let power = Power::load();
    let focus = Focus::load();
    let films = crate::camera::watch(&hub);
    loop {
        let mut next = match rx.recv_timeout(Duration::from_secs(2)) {
            Err(RecvTimeoutError::Disconnected) => return,
            r => r.ok(),
        };
        while let Some(c) = next {
            let set = |k, on| {
                if let Some(r) = find(k) {
                    let _ = r.SetStateAsync(if on { RadioState::On } else { RadioState::Off }).and_then(|o| o.join());
                }
            };
            match c {
                SysCmd::Wifi(on) => set(RadioKind::WiFi, on),
                SysCmd::Bluetooth(on) => set(RadioKind::Bluetooth, on),
                SysCmd::Camera(on) => {
                    // Waits for the person's answer, so not on this thread.
                    let h = hub.clone();
                    std::thread::spawn(move || {
                        crate::camera::switch(on);
                        h.wake();
                    });
                }
                SysCmd::Focus(on) => {
                    if let Some(f) = &focus {
                        f.set(on);
                    }
                }
                SysCmd::Power(i) => {
                    let b = hub.lock().sys.brightness;
                    if let Some(b) = b {
                        let _ = bright.send(crate::bright::Want::Hold(b));
                    }
                    power.choose(i, b);
                }
            }
            next = rx.try_recv().ok();
        }
        let mut new = System { brightness: None, wifi: is_on(RadioKind::WiFi), bluetooth: is_on(RadioKind::Bluetooth), battery: battery(), power: power.read(), focus: focus.as_ref().and_then(|f| f.read()), call: recording(hub.lock().sys.call.clone()), mic: Access::Allowed, camera: None, camera_app: None };
        new.mic = access(denied("microphone"), new.call.is_some());
        new.camera_app = if films.is_ok() { crate::camera::user() } else { user_of("webcam").map(|u| u.0) };
        new.camera = camera_on().map(|on| access(!on || denied("webcam"), new.camera_app.is_some()));
        let mut s = hub.lock();
        new.brightness = s.sys.brightness;
        s.sys = new;
        drop(s);
        hub.wake();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_device_is_never_in_use() {
        assert_eq!([access(false, false), access(true, false), access(true, true), access(false, true)], [Access::Allowed, Access::Blocked, Access::Blocked, Access::InUse]);
        println!("camera {:?} denied {} user {:?}", camera_on(), denied("webcam"), user_of("webcam"));
    }

    #[test]
    fn plans_are_matched_by_purpose() {
        let own = GUID::from_u128(7);
        assert_eq!([0, 1, 2, 9].map(mode_of), [0, 2, 1, 1]);
        let l = [(BALANCED, 1), (own, 0)];
        assert_eq!([0, 1, 2].map(|m| pick(&l, m)), [Some(own), Some(BALANCED), None]);
        assert_eq!(pick(&[(own, 0), (SAVER, 0)], 0), Some(SAVER));
    }

    /// Flips Do Not Disturb for a moment, then puts it back.
    #[test]
    #[ignore]
    fn live_focus_switches() {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let f = Focus::load().unwrap();
        let was = f.read().unwrap();
        for on in [!was, was] {
            f.set(on);
            assert_eq!(f.read(), Some(on));
            // Windows stores it a moment later; leaving sooner would lose it.
            std::thread::sleep(Duration::from_secs(1));
        }
    }
    #[test]
    fn names_are_readable() {
        assert_eq!(app_name("C:#Program Files#Zoom#bin#Zoom.exe"), "Zoom");
        assert_eq!(app_name("MSTeams_8wekyb3d8bbwe"), "MSTeams");
        assert_eq!(app_name("Microsoft.WindowsSoundRecorder_8wekyb3d8bbwe"), "WindowsSoundRecorder");
        assert_eq!(app_name("C:#x#discord.exe"), "Discord");
    }
}
