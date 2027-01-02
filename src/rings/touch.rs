//! Four-finger swipes, read from the touchpad itself: Windows tells apps nothing about them. Only the number of
//! fingers and where they are is looked at, and nothing is kept.
#![allow(non_snake_case)]
use std::ffi::c_void;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Instant;
use windows::core::*;
use windows::Win32::Devices::HumanInterfaceDevice::*;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Distances are in touchpad widths, to the right.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Swipe {
    /// Four fingers are down; they may start moving.
    Touch,
    Begin,
    Move(f32),
    /// Let go, at this speed in widths per second.
    End(f32),
    /// Four fingers up, or down: Windows' all-windows view, or the desktop.
    Up,
    Down,
}

/// Follows the fingers and picks out swipes.
#[derive(Default)]
pub struct Tracker {
    start: Option<(f32, f32)>,
    fingers: usize,
    on: bool,
    dead: bool,
    few: u32,
    last: (f32, f32),
    speed: f32,
}
impl Tracker {
    /// `n` fingers around (x, y) at time `t`.
    pub fn feed(&mut self, n: usize, x: f32, y: f32, t: f32) -> Vec<Swipe> {
        if n < 4 {
            self.few += 1;
            // A finger can be missed for a moment without having been lifted.
            let done = self.on && (n < 3 || self.few > 2);
            let v = if done { vec![Swipe::End(self.speed)] } else { vec![] };
            if done {
                self.on = false;
                self.dead = true;
            }
            if n == 0 {
                *self = Tracker::default();
            }
            return v;
        }
        self.few = 0;
        if self.dead {
            return vec![];
        }
        let Some(mut s) = self.start else {
            (self.start, self.fingers, self.last) = (Some((x, y)), n, (x, t));
            return vec![Swipe::Touch];
        };
        // One more or one less finger moves the middle, but not the hand.
        if n != self.fingers {
            s.0 += x - self.last.0;
            self.fingers = n;
            self.start = Some(s);
            self.last.0 = x;
        }
        let (dx, dy) = (x - s.0, y - s.1);
        let mut v = vec![];
        if !self.on {
            if dy.abs() > 0.05 && dy.abs() > dx.abs() {
                self.dead = true;
                v.push(if dy < 0.0 { Swipe::Up } else { Swipe::Down });
            } else if dx.abs() > 0.02 && dx.abs() > dy.abs() * 1.2 {
                self.on = true;
                v.push(Swipe::Begin);
            }
        }
        let dt = t - self.last.1;
        if dt > 0.0 {
            self.speed += ((x - self.last.0) / dt - self.speed) * (dt / 0.04).min(1.0);
            self.last = (x, t);
        }
        if self.on {
            v.push(Swipe::Move(dx));
        }
        v
    }
}

/// Desktops passed for each touchpad width.
pub const GAIN: f32 = 2.2;
/// How many desktops a finished swipe moves on: a flick always means one, more takes a longer way.
/// The ring turns with the hand: to the right goes on, to the left goes back.
pub fn steps(dx: f32, speed: f32) -> f32 {
    let far = dx * GAIN;
    let push = far + speed * 0.12 * GAIN;
    if push * far < 0.0 || push.abs() < 0.3 {
        0.0
    } else {
        far.abs().round().max(1.0) * far.signum()
    }
}

const PAD: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\PrecisionTouchPad");
const SLIDE: PCWSTR = w!("FourFingerSlideEnabled");
fn setting() -> Option<u32> {
    super::desktops::reg_bytes(PAD, SLIDE).filter(|b| b.len() == 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// Explorer keeps its own copy of this setting and only reads it again when told to, the way Windows' Settings app
/// does. The interface is undocumented; it is only used when Explorer answers to the exact id.
#[windows_core::interface("4214F6FA-EB36-4E2F-9CA2-23FDC1832DF7")]
unsafe trait ISettingsCache: IUnknown {
    fn Changed(&self, id: i32) -> HRESULT;
    fn GetFlag(&self, id: i32, v: *mut i32) -> HRESULT;
    fn GetNumber(&self, id: i32, v: *mut i32) -> HRESULT;
}
const SID_CACHE: GUID = GUID::from_u128(0x53660488_8855_460B_A9AB_5CFC6B5012CA);
const FOUR_SLIDE: i32 = 0x12;
/// Make Explorer read the setting again. Gives the value it now goes by, if it says.
fn reread() -> Option<i32> {
    use windows::Win32::System::Com::*;
    // On a thread of its own, so it does not matter how the caller uses COM.
    std::thread::spawn(|| unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let sp: IServiceProvider = CoCreateInstance(&super::desktops::CLSID_SHELL, None, CLSCTX_LOCAL_SERVER).ok()?;
        let c: ISettingsCache = sp.QueryService(&SID_CACHE).ok()?;
        c.Changed(FOUR_SLIDE).ok().ok()?;
        let mut v = -1;
        c.GetNumber(FOUR_SLIDE, &mut v).ok().ok()?;
        Some(v)
    })
    .join()
    .ok()
    .flatten()
}
/// The same, waiting a little for an Explorer that is still starting, as it is right after signing in.
fn settled() -> bool {
    (0..16).find_map(|i| {
        if i > 0 {
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        reread()
    }) == Some(0)
}
/// Windows really has let go of four-finger swipes.
static FREE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn note() -> std::path::PathBuf {
    crate::store::file().with_file_name("touchpad.txt")
}
/// Windows' own swipe was switched off by this app and not given back yet.
pub fn taken() -> bool {
    note().exists()
}

/// Take four-finger swipes over from Windows, or give them back. Windows would slide the desktops itself and drag
/// the ring along. What was set before is noted in a file, so it can be put back even after a crash. A swipe
/// that was set to something other than switching desktops stays as it is.
pub fn take_over(on: bool) {
    use windows::Win32::System::Registry::*;
    unsafe {
        let set = |v: u32| {
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, PAD, SLIDE, REG_DWORD.0, Some(&v as *const u32 as _), 4);
        };
        let (now, before) = (setting(), std::fs::read_to_string(note()).ok());
        if on {
            // Left over from a crash or the last sign-in: already set, only Explorer may not know.
            if before.is_some() && now == Some(0) {
                FREE.store(settled(), Relaxed);
                return;
            }
            if !matches!(now, None | Some(2) | Some(u32::MAX)) {
                return;
            }
            if let Some(d) = note().parent() { let _ = std::fs::create_dir_all(d); }
            // Without the note it could not be undone, so then leave it alone.
            if std::fs::write(note(), now.map_or("none".into(), |v| v.to_string())).is_err() {
                return;
            }
            set(0);
            // If Windows would go on sliding the desktops, two things would answer one swipe: then leave it all to Windows.
            if settled() {
                FREE.store(true, Relaxed);
            } else {
                drop(before);
                take_over(false);
            }
        } else {
            let Some(b) = before else { return };
            // Changed in Windows' settings meanwhile: that choice stands.
            if now == Some(0) {
                match b.trim().parse() {
                    Ok(v) => set(v),
                    Err(_) => {
                        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, PAD, SLIDE);
                    }
                }
            }
            let _ = std::fs::remove_file(note());
            FREE.store(false, Relaxed);
            reread();
        }
    }
}
/// Are four-finger swipes this app's to handle?
pub fn ours() -> bool {
    FREE.load(Relaxed) && setting() == Some(0)
}

/// How one touchpad writes its reports.
struct Pad {
    from: isize,
    data: Vec<u64>,
    slots: Vec<u16>,
    x: (i32, i32),
    y0: i32,
    /// Fingers of a report that comes in several parts.
    parts: Vec<(f32, f32)>,
    due: usize,
}
impl Pad {
    fn new(from: HANDLE) -> Option<Pad> {
        unsafe {
            let mut n = 0u32;
            GetRawInputDeviceInfoW(Some(from), RIDI_PREPARSEDDATA, None, &mut n);
            if n == 0 {
                return None;
            }
            let mut data = vec![0u64; n as usize / 8 + 1];
            let got = GetRawInputDeviceInfoW(Some(from), RIDI_PREPARSEDDATA, Some(data.as_mut_ptr() as *mut c_void), &mut n);
            if got == u32::MAX {
                return None;
            }
            let p = PHIDP_PREPARSED_DATA(data.as_ptr() as isize);
            let mut c = HIDP_CAPS::default();
            if HidP_GetCaps(p, &mut c) != HIDP_STATUS_SUCCESS {
                return None;
            }
            let mut k = c.NumberInputValueCaps;
            let mut caps = vec![HIDP_VALUE_CAPS::default(); k as usize];
            if HidP_GetValueCaps(HidP_Input, caps.as_mut_ptr(), &mut k, p) != HIDP_STATUS_SUCCESS {
                return None;
            }
            let of = |usage: u16| caps.iter().filter(move |c| c.UsagePage == 1 && !c.IsRange && c.Anonymous.NotRange.Usage == usage);
            // Each finger has its own X (0x30) and Y (0x31).
            let slots: Vec<u16> = of(0x30).map(|c| c.LinkCollection).collect();
            let (x, y) = (of(0x30).next()?, of(0x31).next()?);
            if x.LogicalMax <= x.LogicalMin {
                return None;
            }
            Some(Pad { from: from.0 as isize, slots, x: (x.LogicalMin, x.LogicalMax), y0: y.LogicalMin, data, parts: vec![], due: 0 })
        }
    }
    /// Fingers in this report, once all of it is here: how many, and their middle.
    fn read(&mut self, report: &mut [u8]) -> Option<(usize, f32, f32)> {
        unsafe {
            let p = PHIDP_PREPARSED_DATA(self.data.as_ptr() as isize);
            let value = |page: u16, at: Option<u16>, usage: u16, r: &[u8]| {
                let mut v = 0u32;
                (HidP_GetUsageValue(HidP_Input, page, at, usage, &mut v, p, r) == HIDP_STATUS_SUCCESS).then_some(v as i32)
            };
            // 0x54 is the number of fingers. Only the first part of a report says it; later parts say 0.
            let count = value(0x0D, None, 0x54, report)?.max(0) as usize;
            if count > 0 || self.due == 0 {
                self.parts.clear();
                self.due = count;
            }
            let wide = (self.x.1 - self.x.0) as f32;
            for s in &self.slots {
                if self.due == 0 {
                    break;
                }
                self.due -= 1;
                let (mut on, mut n) = ([0u16; 8], 8u32);
                // 0x42 means the finger touches; without it this is where it was lifted.
                if HidP_GetUsages(HidP_Input, 0x0D, Some(*s), on.as_mut_ptr(), &mut n, p, report) != HIDP_STATUS_SUCCESS || !on[..n as usize].contains(&0x42) {
                    continue;
                }
                if let (Some(x), Some(y)) = (value(1, Some(*s), 0x30, report), value(1, Some(*s), 0x31, report)) {
                    self.parts.push(((x - self.x.0) as f32 / wide, (y - self.y0) as f32 / wide));
                }
            }
            if self.due > 0 {
                return None;
            }
            let n = self.parts.len();
            let sum = self.parts.iter().fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
            Some((n, sum.0 / n.max(1) as f32, sum.1 / n.max(1) as f32))
        }
    }
}

/// Listen to touchpads until this thread is told to quit. Ordinary use of the touchpad never wakes the rest of the app.
pub fn listen(tell: impl Fn(Swipe)) {
    run(tell, |_| {}, None)
}

fn run(tell: impl Fn(Swipe), seen: impl Fn(usize), until: Option<Instant>) {
    unsafe {
        let Ok(h) = CreateWindowExW(WINDOW_EX_STYLE(0), w!("Static"), None, WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None) else { return };
        // Usage 5 of page 0x0D: precision touchpad.
        let d = RAWINPUTDEVICE { usUsagePage: 0x0D, usUsage: 5, dwFlags: RIDEV_INPUTSINK, hwndTarget: h };
        if RegisterRawInputDevices(&[d], size_of::<RAWINPUTDEVICE>() as u32).is_err() {
            return;
        }
        let (mut pads, mut t, born): (Vec<Pad>, _, _) = (vec![], Tracker::default(), Instant::now());
        let mut buf: Vec<u64> = vec![];
        loop {
            // Fingers that rest keep reporting, so silence in the middle of a swipe means it is over.
            let quiet = MsgWaitForMultipleObjectsEx(
                None,
                if t.on {
                    400
                } else if until.is_some() {
                    200
                } else {
                    u32::MAX
                },
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            ) == WAIT_TIMEOUT;
            if quiet && t.on {
                for s in t.feed(0, 0.0, 0.0, 0.0) {
                    tell(s);
                }
            }
            if until.is_some_and(|u| Instant::now() > u) {
                return;
            }
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                if m.message == WM_QUIT {
                    let off = RAWINPUTDEVICE { usUsagePage: 0x0D, usUsage: 5, dwFlags: RIDEV_REMOVE, hwndTarget: HWND::default() };
                    let _ = RegisterRawInputDevices(&[off], size_of::<RAWINPUTDEVICE>() as u32);
                    let _ = DestroyWindow(h);
                    return;
                }
                if m.message == WM_INPUT {
                    let (r, head) = (HRAWINPUT(m.lParam.0 as *mut c_void), size_of::<RAWINPUTHEADER>() as u32);
                    let mut n = 0u32;
                    GetRawInputData(r, RID_INPUT, None, &mut n, head);
                    buf.resize(n as usize / 8 + 1, 0);
                    let got = GetRawInputData(r, RID_INPUT, Some(buf.as_mut_ptr() as *mut c_void), &mut n, head);
                    let raw = &*(buf.as_ptr() as *const RAWINPUT);
                    if got != u32::MAX && got as usize >= size_of::<RAWINPUTHEADER>() + 8 && raw.header.dwType == RIM_TYPEHID.0 {
                        let (dev, size, count) = (raw.header.hDevice, raw.data.hid.dwSizeHid as usize, raw.data.hid.dwCount as usize);
                        if !pads.iter().any(|p| p.from == dev.0 as isize) {
                            if let Some(p) = Pad::new(dev) {
                                pads.push(p);
                            }
                        }
                        let first = std::ptr::addr_of!(raw.data.hid.bRawData) as *const u8;
                        let room = got as usize - (first as usize - buf.as_ptr() as usize);
                        if let Some(p) = pads.iter_mut().find(|p| p.from == dev.0 as isize) {
                            for i in 0..count {
                                if size == 0 || (i + 1) * size > room {
                                    break;
                                }
                                let mut one = std::slice::from_raw_parts(first.add(i * size), size).to_vec();
                                if let Some((n, x, y)) = p.read(&mut one) {
                                    seen(n);
                                    for s in t.feed(n, x, y, born.elapsed().as_secs_f32()) {
                                        tell(s);
                                    }
                                }
                            }
                        }
                    }
                }
                DispatchMessageW(&m);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Feed 4 fingers from (0.5, 0.5), moving by (dx, dy) in 20 steps of 8 ms, then lift.
    fn go(dx: f32, dy: f32, lift: &[usize]) -> Vec<Swipe> {
        let mut t = Tracker::default();
        let mut v = t.feed(2, 0.5, 0.5, 0.0);
        for i in 0..=20 {
            let k = i as f32 / 20.0;
            v.extend(t.feed(4, 0.5 + dx * k, 0.5 + dy * k, 0.01 + i as f32 * 0.008));
        }
        for (i, n) in lift.iter().enumerate() {
            v.extend(t.feed(*n, 0.1, 0.1, 0.18 + i as f32 * 0.008));
        }
        v
    }
    #[test]
    fn sideways_swipes_are_noticed_and_others_left_alone() {
        let v = go(-0.3, 0.05, &[3, 0]);
        assert_eq!(v[..2], [Swipe::Touch, Swipe::Begin]);
        let Swipe::End(s) = v[v.len() - 1] else { panic!("{v:?}") };
        assert!(s < -1.0 && v.iter().filter(|s| matches!(s, Swipe::End(_))).count() == 1);
        let Swipe::Move(d) = v[v.len() - 2] else { panic!("{v:?}") };
        assert!((d + 0.3).abs() < 0.001);
        assert_eq!(go(0.05, -0.3, &[0]), [Swipe::Touch, Swipe::Up]);
        assert_eq!(go(0.05, 0.3, &[3, 0]), [Swipe::Touch, Swipe::Down]);
        assert_eq!(go(0.0, 0.0, &[0]), [Swipe::Touch]);
    }
    #[test]
    fn a_missed_or_extra_finger_does_not_jump() {
        let mut t = Tracker::default();
        for i in 0..10 {
            t.feed(4, 0.5 + i as f32 * 0.01, 0.5, i as f32 * 0.008);
        }
        assert_eq!(t.feed(3, 0.2, 0.5, 0.08), []);
        assert!(matches!(t.feed(5, 0.8, 0.5, 0.09)[..], [Swipe::Move(d)] if (d - 0.09).abs() < 0.001));
        assert!(matches!(t.feed(0, 0.0, 0.0, 0.10)[..], [Swipe::End(_)]));
        assert_eq!(t.feed(4, 0.5, 0.5, 0.2), [Swipe::Touch]);
    }
    #[test]
    fn a_flick_is_one_desktop_and_a_long_way_is_more() {
        assert_eq!(steps(0.12, 1.5), 1.0);
        assert_eq!(steps(-0.12, -1.5), -1.0);
        assert_eq!(steps(0.4, 3.0), 1.0);
        assert_eq!(steps(0.75, 0.0), 2.0);
        assert_eq!(steps(-0.05, 0.0), 0.0);
        assert_eq!(steps(-0.3, 4.0), 0.0); // taken back
    }
    /// What Explorer goes by right now, without changing it: cargo test -- --ignored --nocapture cached
    #[test]
    #[ignore]
    fn cached() {
        println!("registry {:?}, Explorer {:?}", setting(), reread());
    }
    /// Takes the swipe over from Windows and gives it back.
    #[test] #[ignore = "changes a touchpad setting for a moment"] fn live_windows_lets_go_of_the_swipe() {
        let before = (setting(), reread());
        take_over(true);
        let during = (setting(), reread(), ours(), taken());
        take_over(false);
        println!("before {before:?}, during {during:?}, after {:?}", (setting(), reread(), taken()));
        assert_eq!((during.0, during.1, during.2, during.3), (Some(0), Some(0), true, true));
        assert_eq!(setting(), before.0);
    }
    /// Shows what the touchpad of this computer reports for PAD seconds: cargo test -- --ignored --nocapture pad
    #[test]
    #[ignore]
    fn pad() {
        unsafe {
            let (mut n, one) = (0u32, size_of::<RAWINPUTDEVICELIST>() as u32);
            GetRawInputDeviceList(None, &mut n, one);
            let mut v = vec![RAWINPUTDEVICELIST::default(); n as usize];
            GetRawInputDeviceList(Some(v.as_mut_ptr()), &mut n, one);
            for d in v {
                let (mut i, mut k) = (RID_DEVICE_INFO::default(), size_of::<RID_DEVICE_INFO>() as u32);
                i.cbSize = k;
                GetRawInputDeviceInfoW(Some(d.hDevice), RIDI_DEVICEINFO, Some(&mut i as *mut _ as _), &mut k);
                if i.dwType == RIM_TYPEHID && i.Anonymous.hid.usUsagePage == 0x0D && i.Anonymous.hid.usUsage == 5 {
                    match Pad::new(d.hDevice) {
                        Some(p) => println!("touchpad: fingers per report {}, width {:?}, first y {}", p.slots.len(), p.x, p.y0),
                        None => println!("touchpad: not understood"),
                    }
                }
            }
        }
        let secs = std::env::var("PAD").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
        let most = std::cell::RefCell::new([0u32; 11]);
        run(
            |s| {
                if !matches!(s, Swipe::Move(_)) {
                    println!("{s:?}")
                }
            },
            |n| most.borrow_mut()[n.min(10)] += 1,
            Some(Instant::now() + std::time::Duration::from_secs(secs)),
        );
        println!("reports by number of fingers: {:?}", most.borrow());
    }
}
