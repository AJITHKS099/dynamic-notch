//! Brightness, radios, power, battery, and which app is using the microphone.

use crate::state::*;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::Duration;
use windows::core::{s, w, GUID, HSTRING, PCWSTR, PWSTR};
use windows::Devices::Radios::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Registry::*;
use windows::Win32::System::IO::DeviceIoControl;

const QUERY_BRIGHTNESS: u32 = 0x230498;
const SET_BRIGHTNESS: u32 = 0x23049C;

unsafe fn lcd() -> Option<HANDLE> {
    CreateFileW(w!(r"\\.\LCD"), 0xC000_0000, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None).ok()
}
fn brightness() -> Option<f32> {
    unsafe {
        let h = lcd()?;
        let (mut b, mut n) = ([0u8; 3], 0);
        let ok = DeviceIoControl(h, QUERY_BRIGHTNESS, None, 0, Some(b.as_mut_ptr() as _), 3, Some(&mut n), None);
        let _ = CloseHandle(h);
        ok.ok()?;
        (n == 3).then(|| if b[0] == 1 { b[1] } else { b[2] } as f32 / 100.0)
    }
}
fn set_brightness(v: f32) {
    unsafe {
        if let Some(h) = lcd() {
            let l = (v.clamp(0.0, 1.0) * 100.0) as u8;
            let b = [3u8, l, l];
            let _ = DeviceIoControl(h, SET_BRIGHTNESS, Some(b.as_ptr() as _), 3, None, 0, None, None);
            let _ = CloseHandle(h);
        }
    }
}

const MODES: [GUID; 3] = [
    GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a),
    GUID::from_u128(0),
    GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238),
];
type GetFn = unsafe extern "system" fn(*mut GUID) -> u32;
type SetFn = unsafe extern "system" fn(GUID) -> u32;
struct PowerMode {
    get: GetFn,
    set: SetFn,
}
impl PowerMode {
    fn load() -> Option<PowerMode> {
        unsafe {
            let m = LoadLibraryW(w!("powrprof.dll")).ok()?;
            let get = GetProcAddress(m, s!("PowerGetEffectiveOverlayScheme"))?;
            let set = GetProcAddress(m, s!("PowerSetActiveOverlayScheme"))?;
            Some(PowerMode { get: std::mem::transmute::<_, GetFn>(get), set: std::mem::transmute::<_, SetFn>(set) })
        }
    }
    fn read(&self) -> Option<usize> {
        let mut g = GUID::zeroed();
        if unsafe { (self.get)(&mut g) } != 0 {
            return None;
        }
        MODES.iter().position(|m| *m == g)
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

/// Windows records who holds the microphone: a stop time of zero means "still in use".
fn mic_user() -> Option<(String, u64)> {
    const ROOT: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone";
    let me = std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase())).unwrap_or_default();
    let desktop = format!(r"{ROOT}\NonPackaged");
    let packaged = subkeys(HKEY_CURRENT_USER, ROOT).into_iter().filter(|k| k != "NonPackaged").map(|k| (format!(r"{ROOT}\{k}"), k));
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

pub fn run(hub: Arc<Hub>, rx: Receiver<SysCmd>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let _ = Radio::RequestAccessAsync().and_then(|o| o.join());
    let radios: Vec<Radio> = Radio::GetRadiosAsync().and_then(|o| o.join()).map(|v| v.into_iter().collect()).unwrap_or_default();
    let find = |k: RadioKind| radios.iter().find(|r| r.Kind().is_ok_and(|x| x == k));
    let is_on = |k| find(k).and_then(|r| r.State().ok()).map(|s| s == RadioState::On);
    let power = PowerMode::load();
    loop {
        let mut next = match rx.recv_timeout(Duration::from_secs(2)) {
            Err(RecvTimeoutError::Disconnected) => return,
            r => r.ok(),
        };
        // While a slider is dragged only the newest value matters.
        let mut bright = None;
        while let Some(c) = next {
            let set = |k, on| {
                if let Some(r) = find(k) {
                    let _ = r.SetStateAsync(if on { RadioState::On } else { RadioState::Off }).and_then(|o| o.join());
                }
            };
            match c {
                SysCmd::Brightness(v) => bright = Some(v),
                SysCmd::Wifi(on) => set(RadioKind::WiFi, on),
                SysCmd::Bluetooth(on) => set(RadioKind::Bluetooth, on),
                SysCmd::Power(i) => {
                    if let Some(p) = &power {
                        unsafe { (p.set)(MODES[i.min(2)]) };
                    }
                }
            }
            next = rx.try_recv().ok();
        }
        if let Some(v) = bright {
            set_brightness(v);
        }
        let new = System { brightness: brightness(), wifi: is_on(RadioKind::WiFi), bluetooth: is_on(RadioKind::Bluetooth), battery: battery(), power: power.as_ref().and_then(|p| p.read()), call: mic_user() };
        hub.lock().sys = new;
        hub.wake();
    }
}

#[cfg(test)]
mod tests {
    use super::app_name;
    #[test]
    fn names_are_readable() {
        assert_eq!(app_name("C:#Program Files#Zoom#bin#Zoom.exe"), "Zoom");
        assert_eq!(app_name("MSTeams_8wekyb3d8bbwe"), "MSTeams");
        assert_eq!(app_name("Microsoft.WindowsSoundRecorder_8wekyb3d8bbwe"), "WindowsSoundRecorder");
        assert_eq!(app_name("C:#x#discord.exe"), "Discord");
    }
}
