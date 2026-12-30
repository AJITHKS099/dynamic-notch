//! Screen brightness. Laptop panels go through Windows' display driver, separate monitors through DDC/CI.
//!
//! One change lands within milliseconds. After several in a row, though, some drivers replay old ones for most of
//! a second and the screen visibly jumps back. So a slider sets its value once, when it is let go.

use crate::state::*;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::{w, BOOL};
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR};
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Power::*;
use windows::Win32::System::SystemServices::GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS;
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::UI::WindowsAndMessaging::DEVICE_NOTIFY_CALLBACK;

const LEVELS: u32 = 0x230494;
const QUERY: u32 = 0x230498;
const SET: u32 = 0x23049C;

/// The nearest level the panel has; some offer only a handful.
fn nearest(levels: &[u8], v: f32) -> u8 {
    let want = (v.clamp(0.0, 1.0) * 100.0).round() as u8;
    levels.iter().copied().min_by_key(|l| l.abs_diff(want)).unwrap_or(want)
}

/// Kept open: closing it cancels a change that is still under way.
struct Panel {
    h: HANDLE,
    levels: Vec<u8>,
}
impl Panel {
    fn open() -> Option<Panel> {
        unsafe {
            let h = CreateFileW(w!(r"\\.\LCD"), 0xC000_0000, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None).ok()?;
            let mut p = Panel { h, levels: vec![] };
            p.read()?;
            let (mut b, mut n) = ([0u8; 256], 0);
            if DeviceIoControl(h, LEVELS, None, 0, Some(b.as_mut_ptr() as _), 256, Some(&mut n), None).is_ok() {
                p.levels = b[..(n as usize).min(256)].to_vec();
            }
            Some(p)
        }
    }
    fn read(&self) -> Option<u8> {
        let (mut b, mut n) = ([0u8; 3], 0);
        unsafe { DeviceIoControl(self.h, QUERY, None, 0, Some(b.as_mut_ptr() as _), 3, Some(&mut n), None).ok()? };
        (n == 3).then(|| if b[0] == 1 { b[1] } else { b[2] })
    }
    fn set(&self, v: u8) {
        let b = [3u8, v, v];
        let _ = unsafe { DeviceIoControl(self.h, SET, Some(b.as_ptr() as _), 3, None, 0, None, None) };
    }
}
impl Drop for Panel {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.h) };
    }
}

/// Separate monitors that answer over the video cable.
struct Monitors(Vec<(HANDLE, u32, u32)>);
impl Monitors {
    fn find() -> Monitors {
        unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
            let out = &mut *(out.0 as *mut Vec<(HANDLE, u32, u32)>);
            let mut n = 0;
            if GetNumberOfPhysicalMonitorsFromHMONITOR(m, &mut n).is_ok() && n > 0 {
                let mut v = vec![PHYSICAL_MONITOR::default(); n as usize];
                if GetPhysicalMonitorsFromHMONITOR(m, &mut v).is_ok() {
                    for p in v {
                        let h = p.hPhysicalMonitor;
                        let (mut lo, mut at, mut hi) = (0, 0, 0);
                        if GetMonitorBrightness(h, &mut lo, &mut at, &mut hi) != 0 && hi > lo {
                            out.push((h, lo, hi));
                        } else {
                            let _ = DestroyPhysicalMonitor(h);
                        }
                    }
                }
            }
            true.into()
        }
        let mut v: Vec<(HANDLE, u32, u32)> = vec![];
        let _ = unsafe { EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut v as *mut _ as isize)) };
        Monitors(v)
    }
    fn read(&self) -> Option<f32> {
        let (h, _, _) = self.0.first()?;
        let (mut lo, mut at, mut hi) = (0, 0, 0);
        (unsafe { GetMonitorBrightness(*h, &mut lo, &mut at, &mut hi) } != 0 && hi > lo).then(|| at.saturating_sub(lo) as f32 / (hi - lo) as f32)
    }
    fn set(&self, v: f32) {
        for (h, lo, hi) in &self.0 {
            unsafe { SetMonitorBrightness(*h, lo + ((hi - lo) as f32 * v).round() as u32) };
        }
    }
}
impl Drop for Monitors {
    fn drop(&mut self) {
        for (h, _, _) in &self.0 {
            let _ = unsafe { DestroyPhysicalMonitor(*h) };
        }
    }
}

/// Time a driver needs between two changes to keep them apart.
const APART: Duration = Duration::from_millis(500);

pub enum Want {
    /// A level, and whether it is final. A wheel's steps are not, letting go of the slider is.
    Level(f32, bool),
    /// The power plan is about to change. Windows then rescales the brightness, so guard this level for a while.
    Hold(f32),
    /// Windows says the level was changed, by the keys or in its settings.
    Turned,
}
use Want::*;

static TOLD: std::sync::OnceLock<Sender<Want>> = std::sync::OnceLock::new();
unsafe extern "system" fn told(_: *const std::ffi::c_void, _: u32, _: *const std::ffi::c_void) -> u32 {
    if let Some(t) = TOLD.get() {
        let _ = t.send(Turned);
    }
    0
}
/// Asks to be told about changes. This is the level people choose, so a light sensor does not count.
fn listen(tx: Sender<Want>) {
    let _ = TOLD.set(tx);
    let p = DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(told), Context: std::ptr::null_mut() };
    let mut h = std::ptr::null_mut();
    let _ = unsafe { PowerSettingRegisterNotification(&GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS, DEVICE_NOTIFY_CALLBACK, HANDLE(&raw const p as _), &mut h) };
}
fn plugged() -> u8 {
    let mut s = SYSTEM_POWER_STATUS::default();
    let _ = unsafe { GetSystemPowerStatus(&mut s) };
    s.ACLineStatus
}

/// The newest value once it is final: at once when a slider was let go, or when a wheel has come to rest.
fn settle(rx: &Receiver<Want>, mut v: f32, mut last: bool, free: Instant) -> f32 {
    loop {
        let rest = free.saturating_duration_since(Instant::now()).max(if last { Duration::ZERO } else { Duration::from_millis(130) });
        match rx.recv_timeout(rest) {
            Ok(Level(n, l)) => (v, last) = (n, l),
            Ok(Hold(_) | Turned) => {}
            Err(_) => return v,
        }
    }
}

impl Panel {
    /// Puts the level back whenever Windows moves it. Ends early when the user asks for something else.
    fn guard(&self, v: u8, rx: &Receiver<Want>) -> Option<Want> {
        let end = Instant::now() + Duration::from_secs(3);
        let mut free = Instant::now();
        while Instant::now() < end {
            match rx.recv_timeout(Duration::from_millis(10)) {
                Ok(Turned) | Err(_) => {}
                Ok(w) => return Some(w),
            }
            if Instant::now() >= free && self.read().is_some_and(|n| n != v) {
                self.set(v);
                free = Instant::now() + Duration::from_millis(300);
            }
        }
        None
    }
}

pub fn run(hub: Arc<Hub>, tx: Sender<Want>, rx: Receiver<Want>) {
    listen(tx);
    // Changes that nobody made by hand: at the start, by this app, or by plugging in.
    let mut own = Instant::now() + Duration::from_secs(2);
    let mut power = plugged();
    // Follows closely while somebody is turning it.
    let mut close = Instant::now();
    let tell = |v: Option<f32>| {
        let mut s = hub.lock();
        if s.sys.brightness != v {
            s.sys.brightness = v;
            drop(s);
            hub.wake();
        }
    };
    let mut panel = Panel::open();
    let mut others = Monitors(vec![]);
    let mut wait = Duration::ZERO;
    let mut free = Instant::now();
    // What was last asked of the panel, and how often it may be asked again if it does not stay.
    let mut asked: Option<(u8, u8)> = None;
    let mut next: Option<Want> = None;
    loop {
        match next.take().map_or_else(|| rx.recv_timeout(wait), Ok) {
            Err(RecvTimeoutError::Disconnected) => return,
            Ok(Turned) => {
                let p = plugged();
                if p != power {
                    (power, own) = (p, Instant::now() + Duration::from_secs(3));
                }
                close = Instant::now() + Duration::from_millis(1200);
                if let Some(n) = panel.as_ref().and_then(|p| p.read()) {
                    tell(Some(n as f32 / 100.0));
                    if Instant::now() > own {
                        crate::osd::touched(Knob::Brightness);
                        hub.lock().knob = Some(Knob::Brightness);
                        hub.wake();
                    }
                }
            }
            Ok(Hold(v)) => {
                if let Some(p) = &panel {
                    let l = nearest(&p.levels, v);
                    next = p.guard(l, &rx);
                    asked = next.is_none().then_some((l, 3));
                }
                own = Instant::now() + Duration::from_secs(3);
            }
            Ok(Level(v, last)) => {
                let v = settle(&rx, v, last, free);
                if let Some(p) = &panel {
                    let l = nearest(&p.levels, v);
                    p.set(l);
                    asked = Some((l, 3));
                    tell(Some(l as f32 / 100.0));
                } else {
                    others.set(v);
                    tell((!others.0.is_empty()).then_some(v));
                }
                free = Instant::now() + APART;
                own = Instant::now() + Duration::from_secs(2);
            }
            Err(_) => {
                power = plugged();
                let now = panel.as_ref().and_then(|p| p.read());
                match (now, asked.take()) {
                    (Some(n), Some((l, tries))) if n != l && tries > 0 => {
                        if let Some(p) = &panel {
                            p.set(l);
                        }
                        asked = Some((l, tries - 1));
                    }
                    (Some(n), _) => tell(Some(n as f32 / 100.0)),
                    (None, _) => {
                        panel = Panel::open();
                        if panel.is_some() {
                            continue;
                        }
                        others = Monitors::find();
                        tell(others.read());
                    }
                }
            }
        }
        // Asking a monitor is slow, so it happens rarely.
        wait = match &panel {
            Some(_) if Instant::now() < close => Duration::from_millis(40),
            Some(_) => Duration::from_secs(1),
            None => Duration::from_secs(30),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picks_a_level_the_panel_has() {
        assert_eq!(nearest(&[], 0.374), 37);
        assert_eq!(nearest(&[0, 25, 50, 75, 100], 0.4), 50);
        assert_eq!(nearest(&[10, 20], 2.0), 20);
    }

    #[test]
    fn only_the_final_value_counts() {
        let (tx, rx) = std::sync::mpsc::channel();
        for i in 1..5 {
            tx.send(Level(i as f32 / 10.0, false)).unwrap();
        }
        tx.send(Level(0.7, true)).unwrap();
        let t = Instant::now();
        assert_eq!(settle(&rx, 0.0, false, t), 0.7);
        assert!(t.elapsed() < Duration::from_millis(60), "letting go acts at once");
        assert_eq!(settle(&rx, 0.3, false, t), 0.3);
        assert!(t.elapsed() > Duration::from_millis(120), "a wheel first comes to rest");
    }

    /// Lets Windows change the brightness, the way its own slider does, and puts it back.
    #[test]
    #[ignore = "moves this PC's brightness by a few percent"]
    fn live_a_change_from_outside_is_shown() {
        let Some(p) = Panel::open() else { return };
        let was = p.read().unwrap();
        let hub = Hub::new();
        let (tx, rx) = std::sync::mpsc::channel();
        let (h, t) = (hub.clone(), tx.clone());
        std::thread::spawn(move || run(h, t, rx));
        std::thread::sleep(Duration::from_millis(2600));
        assert_eq!(hub.lock().knob.take(), None, "nobody has touched it yet");
        let to = if was > 50 { was - 6 } else { was + 6 };
        let set = |v: u8| std::process::Command::new("powershell").args(["-NoProfile", "-Command", &format!("(Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorBrightnessMethods | Invoke-CimMethod -MethodName WmiSetBrightness -Arguments @{{Timeout=[uint32]0;Brightness=[byte]{v}}}).ReturnValue")]).output().unwrap();
        set(to);
        std::thread::sleep(Duration::from_millis(300));
        let (k, v) = { let mut s = hub.lock(); (s.knob.take(), s.sys.brightness) };
        set(was);
        println!("asked {to}, knob {k:?}, level {v:?}");
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(p.read(), Some(was), "put back");
        assert_eq!(k, Some(Knob::Brightness));
        assert!((v.unwrap() * 100.0 - to as f32).abs() < 3.0);
    }

    /// Scrolls and drags the real brightness, checks that it never jumps back, then restores it.
    #[test]
    #[ignore]
    fn live_brightness_never_jumps_back() {
        let Some(p) = Panel::open() else { return };
        let was = p.read().unwrap();
        let hub = Hub::new();
        let (tx, rx) = std::sync::mpsc::channel();
        let t = tx.clone();
        std::thread::spawn(move || run(hub, t, rx));
        std::thread::sleep(Duration::from_millis(700));
        let mut seen = vec![was];
        let mut look = |ms: u64| {
            let t = Instant::now();
            while t.elapsed() < Duration::from_millis(ms) {
                let n = p.read().unwrap();
                if seen.last() != Some(&n) {
                    seen.push(n);
                }
                std::thread::sleep(Duration::from_millis(4));
            }
        };
        for v in [0.2, 0.25, 0.3, 0.35, 0.4] {
            tx.send(Level(v, false)).unwrap();
            look(40);
        }
        look(1400);
        tx.send(Level(0.26, true)).unwrap();
        look(1200);
        tx.send(Level(was as f32 / 100.0, true)).unwrap();
        look(1500);
        println!("levels seen: {seen:?}");
        assert_eq!(seen, [was, 40, 26, was]);
    }
}
