//! Radios, power plans, Do Not Disturb, battery, and who may use the microphone and camera.

use crate::state::*;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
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
/// The link to it goes dead when Windows starts its notification service anew, and is then made again.
pub struct Focus(std::cell::RefCell<IQuietHours>);
impl Focus {
    fn link() -> Option<IQuietHours> {
        const ID: GUID = GUID::from_u128(0xf53321fa_34f8_4b7f_b9a3_361877cb94cf);
        unsafe { CoCreateInstance(&ID, None, CLSCTX_INPROC_SERVER | CLSCTX_LOCAL_SERVER) }.ok()
    }
    pub fn load() -> Option<Focus> {
        Some(Focus(std::cell::RefCell::new(Self::link()?)))
    }
    /// Asks, and once more over a new link if that fails.
    fn with<T>(&self, f: impl Fn(&IQuietHours) -> Option<T>) -> Option<T> {
        let first = f(&self.0.borrow());
        first.or_else(|| {
            self.0.replace(Self::link()?);
            f(&self.0.borrow())
        })
    }
    pub fn read(&self) -> Option<bool> {
        self.with(|q| unsafe {
            let mut p = PWSTR::null();
            q.profile(&mut p).ok().ok()?;
            let s = p.to_string().ok()?;
            CoTaskMemFree(Some(p.0 as _));
            Some(!s.ends_with("Unrestricted"))
        })
    }
    pub fn set(&self, on: bool) {
        let n = if on { w!("Microsoft.QuietHoursProfile.PriorityOnly") } else { w!("Microsoft.QuietHoursProfile.Unrestricted") };
        self.with(|q| unsafe { q.set_profile(n).ok().ok() });
    }
}

fn battery() -> Option<(u8, bool)> {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s).ok()? };
    (s.BatteryFlag & 128 == 0 && s.BatteryLifePercent <= 100).then_some((s.BatteryLifePercent, s.ACLineStatus == 1))
}

/// The Wi-Fi network in use and its bars, 0 to 5. Unlike the list of networks, this needs no location.
fn network() -> Option<(String, u8)> {
    use windows::Networking::Connectivity::*;
    for p in NetworkInformation::GetConnectionProfiles().ok()? {
        let on = p.IsWlanConnectionProfile().unwrap_or(false) && p.GetNetworkConnectivityLevel().is_ok_and(|l| l != NetworkConnectivityLevel::None);
        if on {
            let name = crate::notify::tidy(&p.ProfileName().ok()?.to_string());
            return Some((name, p.GetSignalBars().and_then(|b| b.Value()).unwrap_or(0).min(5))).filter(|n| !n.0.is_empty());
        }
    }
    None
}
pub fn subkeys(root: HKEY, path: &str) -> Vec<String> {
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

/// Hears of each new recording, on a thread of the sound service.
#[windows_core::implement(IAudioSessionNotification)]
struct Bell(Arc<AtomicBool>);
impl IAudioSessionNotification_Impl for Bell_Impl {
    fn OnSessionCreated(&self, _: windows::core::Ref<IAudioSessionControl>) -> windows::core::Result<()> {
        self.0.store(true, Relaxed);
        Ok(())
    }
}

/// One microphone and every recording session on it. Listing the sessions takes milliseconds, asking a known one
/// whether it runs takes none.
struct Mic {
    id: String,
    from: IAudioSessionManager2,
    bell: IAudioSessionNotification,
    new: Arc<AtomicBool>,
    listed: std::time::Instant,
    all: Vec<IAudioSessionControl>,
}
impl Mic {
    unsafe fn open(id: String, d: &IMMDevice) -> windows::core::Result<Mic> {
        let from: IAudioSessionManager2 = d.Activate(CLSCTX_ALL, None)?;
        let new = Arc::new(AtomicBool::new(true));
        let bell: IAudioSessionNotification = Bell(new.clone()).into();
        from.RegisterSessionNotification(&bell)?;
        Ok(Mic { id, from, bell, new, listed: std::time::Instant::now(), all: vec![] })
    }
    unsafe fn user(&mut self, me: u32) -> windows::core::Result<Option<u32>> {
        // Now and then without a sign too, to be sure.
        if self.new.swap(false, Relaxed) || self.listed.elapsed() > Duration::from_secs(20) {
            let l = self.from.GetSessionEnumerator()?;
            self.all = (0..l.GetCount()?).filter_map(|i| l.GetSession(i).ok()).collect();
            self.listed = std::time::Instant::now();
        }
        self.all.retain(|s| s.GetState().is_ok_and(|v| v != AudioSessionStateExpired));
        Ok(self.all.iter().find_map(|s| {
            if s.GetState().ok()? != AudioSessionStateActive {
                return None;
            }
            let pid = s.cast::<IAudioSessionControl2>().ok()?.GetProcessId().ok()?;
            (pid != 0 && pid != me).then_some(pid)
        }))
    }
}
impl Drop for Mic {
    fn drop(&mut self) {
        let _ = unsafe { self.from.UnregisterSessionNotification(&self.bell) };
    }
}

/// Hears of devices that come, go or change.
#[windows_core::implement(IMMNotificationClient)]
struct Plugs(Arc<AtomicBool>);
impl IMMNotificationClient_Impl for Plugs_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> windows::core::Result<()> {
        self.0.store(true, Relaxed);
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> windows::core::Result<()> {
        self.0.store(true, Relaxed);
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> windows::core::Result<()> {
        self.0.store(true, Relaxed);
        Ok(())
    }
    fn OnDefaultDeviceChanged(&self, _: EDataFlow, _: ERole, _: &PCWSTR) -> windows::core::Result<()> {
        self.0.store(true, Relaxed);
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> windows::core::Result<()> {
        Ok(())
    }
}

#[derive(Default)]
struct Mics {
    en: Option<(IMMDeviceEnumerator, IMMNotificationClient)>,
    changed: Arc<AtomicBool>,
    listed: Option<std::time::Instant>,
    all: Vec<Mic>,
}
impl Drop for Mics {
    fn drop(&mut self) {
        if let Some((e, c)) = &self.en {
            let _ = unsafe { e.UnregisterEndpointNotificationCallback(c) };
        }
    }
}
impl Mics {
    /// The first process recording from any microphone, other than `me`.
    fn user(&mut self, me: u32) -> Option<u32> {
        unsafe {
            if self.en.is_none() {
                let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
                let c: IMMNotificationClient = Plugs(self.changed.clone()).into();
                e.RegisterEndpointNotificationCallback(&c).ok()?;
                self.en = Some((e, c));
            }
            if self.changed.swap(false, Relaxed) || self.listed.is_none_or(|t| t.elapsed() > Duration::from_secs(20)) {
                self.list()?;
                self.listed = Some(std::time::Instant::now());
            }
            let mut found = None;
            for m in &mut self.all {
                match m.user(me) {
                    Ok(None) => {}
                    Ok(p) => {
                        found = p;
                        break;
                    }
                    Err(_) => {
                        // The sound service restarted.
                        *self = Mics::default();
                        break;
                    }
                }
            }
            found
        }
    }
    unsafe fn list(&mut self) -> Option<()> {
        let mics = self.en.as_ref()?.0.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE).ok()?;
        let mut now = vec![];
        for i in 0..mics.GetCount().ok()? {
            let Ok(d) = mics.Item(i) else { continue };
            let Ok(p) = d.GetId() else { continue };
            let id = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as _));
            match self.all.iter().position(|m| m.id == id) {
                Some(k) => now.push(self.all.swap_remove(k)),
                None => now.extend(Mic::open(id, &d).ok()),
            }
        }
        self.all = now;
        Some(())
    }
}

/// Who may use a device changes rarely, and asking takes Windows many milliseconds. When its settings were last
/// written costs nothing to see, so the question is only put again after a change, and now and then to be sure.
#[derive(Default)]
struct Doors {
    stamp: Vec<u64>,
    asked: Option<std::time::Instant>,
    shut: [bool; 2],
}
impl Doors {
    fn look(&mut self) -> [bool; 2] {
        let mut now = vec![];
        for d in ["microphone", "webcam"] {
            for root in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
                now.push(written(root, &store(d)));
                now.push(written(root, &format!(r"{}\NonPackaged", store(d))));
            }
        }
        if now != self.stamp || self.asked.is_none_or(|t| t.elapsed() > Duration::from_secs(30)) {
            self.shut = [denied("microphone"), denied("webcam")];
            (self.stamp, self.asked) = (now, Some(std::time::Instant::now()));
        }
        self.shut
    }
}
/// When a registry key was last written to; 0 if there is none.
fn written(root: HKEY, path: &str) -> u64 {
    unsafe {
        let (mut k, mut t) = (HKEY::default(), FILETIME::default());
        if RegOpenKeyExW(root, &HSTRING::from(path), None, KEY_READ, &mut k).is_err() {
            return 0;
        }
        let _ = RegQueryInfoKeyW(k, None, None, None, None, None, None, None, None, None, None, Some(&mut t));
        let _ = RegCloseKey(k);
        ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64
    }
}

/// The first other app recording from any microphone, and since when. `old` keeps the start time of one already known.
fn recording(mics: &mut Mics, old: Option<(String, u64)>) -> Option<(String, u64)> {
    let pid = mics.user(std::process::id())?;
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
    let mut net: (Option<std::time::Instant>, Option<(String, u8)>) = (None, None);
    let mut spot = None;
    let (mut mics, mut doors) = (Mics::default(), Doors::default());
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
                SysCmd::Hotspot(on) => crate::hotspot::switch(&hub, on),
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
        let old = hub.lock().sys.call.clone();
        let shut = doors.look();
        let mut new = System { brightness: None, wifi: is_on(RadioKind::WiFi), bluetooth: is_on(RadioKind::Bluetooth), hotspot: None, net: None, battery: battery(), power: power.read(), focus: focus.as_ref().and_then(|f| f.read()), call: recording(&mut mics, old), mic: Access::Allowed, camera: None, camera_app: None };
        // Takes some 40 ms, so while the notch is closed it is only kept roughly right.
        if hub.open.load(std::sync::atomic::Ordering::Relaxed) || net.0.is_none_or(|t| t.elapsed() > Duration::from_secs(30)) {
            net = (Some(std::time::Instant::now()), new.wifi.filter(|on| *on).and_then(|_| network()));
        }
        // Only the tile shows it.
        if hub.open.load(Relaxed) {
            spot = crate::hotspot::read();
        }
        new.hotspot = spot;
        new.net = net.1.clone().filter(|_| new.wifi == Some(true));
        new.mic = access(shut[0], new.call.is_some());
        new.camera_app = if films.is_ok() { crate::camera::user() } else { user_of("webcam").map(|u| u.0) };
        new.camera = camera_on().map(|on| access(!on || shut[1], new.camera_app.is_some()));
        let mut s = hub.lock();
        new.brightness = s.sys.brightness;
        let changed = s.sys != new;
        s.sys = new;
        drop(s);
        if changed {
            hub.wake();
        }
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
    #[ignore = "reads this PC's network"]
    fn live_network() {
        let _ = network();
        let t = std::time::Instant::now();
        let n = network();
        println!("found {}, bars {:?}, one look takes {:.2} ms", n.is_some(), n.map(|n| n.1), t.elapsed().as_secs_f64() * 1000.0);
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
        println!("before: {was}");
        let got = [!was, was].map(|on| {
            f.set(on);
            // It can take a moment, above all when Windows changes it too because of a fullscreen app.
            let ok = (0..40).any(|_| {
                std::thread::sleep(Duration::from_millis(50));
                f.read() == Some(on)
            });
            // Windows stores it a moment later; leaving sooner would lose it.
            std::thread::sleep(Duration::from_secs(1));
            (on, ok, f.read())
        });
        println!("{got:?}");
        assert!(got.iter().all(|g| g.1), "{got:?}");
    }
    #[test]
    fn names_are_readable() {
        assert_eq!(app_name("C:#Program Files#Zoom#bin#Zoom.exe"), "Zoom");
        assert_eq!(app_name("MSTeams_8wekyb3d8bbwe"), "MSTeams");
        assert_eq!(app_name("Microsoft.WindowsSoundRecorder_8wekyb3d8bbwe"), "WindowsSoundRecorder");
        assert_eq!(app_name("C:#x#discord.exe"), "Discord");
    }

    /// Opens the default microphone for a moment without reading it, and must see that through what was kept.
    #[test]
    #[ignore = "opens the microphone"]
    fn live_a_recording_is_seen_and_ends() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let mut mics = Mics::default();
            let before = mics.user(0);
            let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).unwrap();
            let Ok(d) = en.GetDefaultAudioEndpoint(eCapture, eConsole) else { return println!("no microphone") };
            if before.is_some() {
                return println!("NOT TESTED, something records already");
            }
            for _ in 0..2 {
                let c: IAudioClient = d.Activate(CLSCTX_ALL, None).unwrap();
                let f = c.GetMixFormat().unwrap();
                c.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 2_000_000, 0, f, None).unwrap();
                CoTaskMemFree(Some(f as _));
                c.Start().unwrap();
                std::thread::sleep(Duration::from_millis(300));
                assert_eq!(mics.user(0), Some(std::process::id()));
                assert_eq!(mics.user(std::process::id()), None, "its own use does not count");
                c.Stop().unwrap();
                drop(c);
                std::thread::sleep(Duration::from_millis(300));
                assert_eq!(mics.user(0), None);
            }
        }
    }
    #[test]
    #[ignore = "timing"]
    fn live_cost_of_each_look() {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let radios: Vec<Radio> = Radio::GetRadiosAsync().and_then(|o| o.join()).map(|v| v.into_iter().collect()).unwrap_or_default();
        let (power, focus) = (Power::load(), Focus::load());
        let time = |name: &str, f: &mut dyn FnMut()| {
            f();
            let cycles = || unsafe {
                let mut c = 0;
                let _ = windows::Win32::System::WindowsProgramming::QueryThreadCycleTime(windows::Win32::System::Threading::GetCurrentThread(), &mut c);
                c
            };
            let (t, c) = (std::time::Instant::now(), cycles());
            for _ in 0..40 {
                f();
            }
            println!("{name:12} {:6.2} ms  {:6.2} Mcycles", t.elapsed().as_secs_f64() * 25.0, (cycles() - c) as f64 / 4e7);
        };
        time("radios", &mut || radios.iter().for_each(|r| drop(r.State())));
        time("battery", &mut || { let _ = battery(); });
        time("power", &mut || { let _ = power.read(); });
        time("focus", &mut || { let _ = focus.as_ref().map(|f| f.read()); });
        let (mut mics, mut doors) = (Mics::default(), Doors::default());
        time("recording", &mut || { let _ = recording(&mut mics, None); });
        time("doors", &mut || { let _ = doors.look(); });
        time("denied mic", &mut || { let _ = denied("microphone"); });
        time("denied cam", &mut || { let _ = denied("webcam"); });
        time("camera on", &mut || { let _ = camera_on(); });
        time("camera user", &mut || { let _ = crate::camera::user(); });
        time("webcam reg", &mut || { let _ = user_of("webcam"); });
    }
}
