//! Switching windows (Alt+Tab) and desktops (Ctrl+Alt+Tab, or four fingers on the touchpad) in a ring that turns in
//! space. Brought over from MacDock. All of it is off until asked for in Settings. It has threads of its own, and what
//! takes memory only exists while something is being switched, and for a moment afterwards.

mod capture;
mod desktops;
mod geom;
mod gfx;
mod overlay;
mod touch;
mod wins;

use crate::state::Hub;
use overlay::{Mode, Overlay, Pane};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MonitorFromWindow, MONITOR_DEFAULTTONULL, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use wins::hwnd;

/// What is wanted, as chosen in Settings.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Choice {
    pub windows: bool,
    pub desktops: bool,
    /// Turn the desktops with four fingers, in place of Windows' own slide.
    pub swipes: bool,
    /// Index into `PACES`.
    pub speed: usize,
}
/// Slow, normal and fast.
pub const PACES: [f32; 3] = [1.6, 1.0, 0.6];
impl Choice {
    fn any(self) -> bool {
        self.windows || self.desktops
    }
    fn fingers(self) -> bool {
        self.desktops && self.swipes
    }
}

static WINDOWS: AtomicBool = AtomicBool::new(false);
static DESKTOPS: AtomicBool = AtomicBool::new(false);
static SPEED: AtomicU32 = AtomicU32::new(1);
/// The threads that run: the ring itself, the keys and the touchpad. 0 while there is none.
static RING: AtomicU32 = AtomicU32::new(0);
static KEYS: AtomicU32 = AtomicU32::new(0);
static PAD: AtomicU32 = AtomicU32::new(0);
/// Alt is held since an Alt+Tab of ours.
static SWITCHING: AtomicBool = AtomicBool::new(false);
/// The window of a ring that is open and listens to the keyboard; 0 while there is none.
static OPEN: AtomicIsize = AtomicIsize::new(0);

const WM_NEXT: u32 = WM_APP + 2;
const WM_PICK: u32 = WM_APP + 4;
const WM_SWIPE: u32 = WM_APP + 6;
const WM_WARM: u32 = WM_APP + 7;
/// Unassigned key code: counts as input but means nothing to any app.
const NOTHING: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);
/// How long the pictures stay after the last switch.
const LINGER: Duration = Duration::from_secs(if cfg!(test) { 3 } else { 30 });

/// MacDock runs and does all this itself. Two rings for one key would be one too many.
pub fn elsewhere() -> bool {
    unsafe { FindWindowW(w!("MacDockWnd"), None).is_ok_and(|h| !h.is_invalid()) }
}
/// MacDock is going to be there after the next sign-in, and takes the touchpad over by itself.
fn dock_at_home() -> bool {
    elsewhere() || desktops::reg_string(w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"), w!("MacDock")).is_some()
}

/// Starts a thread with a message queue and gives its number.
fn thread(name: &str, at: &'static AtomicU32, f: impl FnOnce() + Send + 'static) {
    let (up, ready) = channel();
    let made = std::thread::Builder::new().name(name.into()).spawn(move || {
        unsafe {
            // Asking for a message makes the queue.
            let _ = PeekMessageW(&mut MSG::default(), None, WM_USER, WM_USER, PM_NOREMOVE);
            let _ = up.send(GetCurrentThreadId());
        }
        f();
    });
    if made.is_ok() {
        at.store(ready.recv().unwrap_or(0), Relaxed);
    }
}
fn end(at: &AtomicU32) {
    let id = at.swap(0, Relaxed);
    if id != 0 {
        unsafe {
            let _ = PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}
fn post(m: u32, w: usize, l: isize) {
    unsafe {
        let _ = PostThreadMessageW(RING.load(Relaxed), m, WPARAM(w), LPARAM(l));
    }
}
/// Nudge the ring's loop from another thread.
fn wake() {
    post(WM_NULL, 0, 0);
}

/// Starts and stops what the settings ask for. Called whenever they may have changed.
pub fn choose(hub: &Arc<Hub>, c: Choice) {
    static LAST: Mutex<Option<Choice>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let was = last.replace(c);
    if was == Some(c) {
        return;
    }
    WINDOWS.store(c.windows, Relaxed);
    DESKTOPS.store(c.desktops, Relaxed);
    SPEED.store(c.speed as u32, Relaxed);
    let was = was.unwrap_or_default();
    if c.any() && !was.any() {
        let h = hub.clone();
        thread("ring", &RING, move || run(h));
        thread("ring keys", &KEYS, keys);
    }
    if !c.any() && was.any() {
        end(&KEYS);
        end(&RING);
    }
    if c.fingers() && !was.fingers() && !dock_at_home() {
        thread("ring touchpad", &PAD, || {
            touch::listen(|s| {
                let (k, v) = match s {
                    touch::Swipe::Touch => (0, 0.0),
                    touch::Swipe::Begin => (1, 0.0),
                    touch::Swipe::Move(d) => (2, d),
                    touch::Swipe::End(v) => (3, v),
                    touch::Swipe::Up => (4, 0.0),
                    touch::Swipe::Down => (5, 0.0),
                };
                post(WM_SWIPE, k, (v * 1e4) as isize);
            })
        });
        std::thread::spawn(|| touch::take_over(true));
    } else if !c.fingers() && (was.fingers() || touch::taken()) {
        // Also after a crash, when the switch was turned off elsewhere.
        end(&PAD);
        std::thread::spawn(|| touch::take_over(false));
    }
}
/// Puts Windows' own swipe back. For when this app ends or is removed.
pub fn give_back() {
    if touch::taken() {
        touch::take_over(false);
    }
}

/// Windows keeps Alt+Tab and Ctrl+Alt+Tab for itself, so they have to be picked out here. Every other key is passed
/// straight on; nothing is stored.
unsafe extern "system" fn keyhook(c: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if c == 0 {
        let press = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
        let key = VIRTUAL_KEY(k.vkCode as u16);
        let down = |v: VIRTUAL_KEY| GetAsyncKeyState(v.0 as i32) < 0;
        // Something else may have the keyboard although a ring is open. Its keys still have to work, or there would be
        // no way out of it.
        let open = OPEN.load(Relaxed);
        if open != 0 && steers(key) && GetForegroundWindow().0 as isize != open && (!down(VK_MENU) || key == VK_ESCAPE) {
            if press {
                let _ = PostMessageW(Some(hwnd(open)), WM_KEYDOWN, WPARAM(key.0 as usize), LPARAM(0));
            }
            SWITCHING.store(false, Relaxed);
            return LRESULT(1);
        }
        // What the ring needs takes a moment to make, and Tab follows Alt closely.
        if press && key == VK_LMENU && !down(VK_MENU) {
            post(WM_WARM, down(VK_CONTROL) as usize, 0);
        }
        if press && key == VK_TAB && down(VK_MENU) && !down(VK_LWIN) && !down(VK_RWIN) {
            let desks = down(VK_CONTROL);
            let on = if desks { &DESKTOPS } else { &WINDOWS };
            // In games and films they stay with Windows.
            if on.load(Relaxed) && !elsewhere() && !wins::fullscreen(GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) {
                if !desks {
                    SWITCHING.store(true, Relaxed);
                }
                post(WM_NEXT, down(VK_SHIFT) as usize | (!desks as usize) << 1, 0);
                return LRESULT(1);
            }
        }
        if SWITCHING.load(Relaxed) {
            // Alt+Escape means something else to Windows, so it must not get through.
            if press && key == VK_ESCAPE {
                SWITCHING.store(false, Relaxed);
                post(WM_PICK, 1, 0);
                return LRESULT(1);
            }
            if !press && matches!(key, VK_MENU | VK_LMENU | VK_RMENU) {
                SWITCHING.store(false, Relaxed);
                post(WM_PICK, 0, 0);
            }
        }
    }
    CallNextHookEx(None, c, w, l)
}
/// Is this a key the ring goes by?
fn steers(k: VIRTUAL_KEY) -> bool {
    matches!(k, VK_TAB | VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_RETURN | VK_SPACE | VK_ESCAPE) || (VK_1.0..=VK_9.0).contains(&k.0)
}
fn keys() {
    unsafe {
        let Ok(hook) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyhook), None, 0) else { return };
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {}
        let _ = UnhookWindowsHookEx(hook);
    }
    SWITCHING.store(false, Relaxed);
}

thread_local! { static EVENTS: RefCell<VecDeque<(u32, usize, isize)>> = const { RefCell::new(VecDeque::new()) }; }

unsafe extern "system" fn wndproc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        // Only queued here; everything is done in the loop, so nothing re-enters.
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEWHEEL | WM_KEYDOWN | WM_SYSKEYDOWN | WM_KILLFOCUS => {
            EVENTS.with(|q| q.borrow_mut().push_back((m, w.0, l.0)));
            LRESULT(0)
        }
        // No menu here for Alt to open.
        WM_SYSKEYUP | WM_SYSCHAR | WM_CLOSE => LRESULT(0),
        // Signing out without coming back by itself: then the touchpad must be as it was.
        WM_ENDSESSION => {
            if w.0 != 0 && !crate::shell::autostart() {
                give_back();
            }
            LRESULT(0)
        }
        WM_MOUSEACTIVATE if GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_NOACTIVATE.0 != 0 => LRESULT(MA_NOACTIVATE as isize),
        _ => DefWindowProcW(h, m, w, l),
    }
}
fn window(name: PCWSTR, ex: WINDOW_EX_STYLE, x: i32, y: i32, w: i32, h: i32) -> Result<HWND> {
    unsafe {
        let i = Some(GetModuleHandleW(None)?.into());
        let c = WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: i.unwrap(), lpszClassName: name, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() };
        RegisterClassW(&c);
        let h = CreateWindowExW(ex | WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_TOPMOST, name, name, WS_POPUP, x, y, w, h, None, None, i, None)?;
        // Or Windows takes it for a fullscreen app and puts the taskbar away.
        let _ = SetPropW(h, w!("NonRudeHWND"), Some(HANDLE(1 as _)));
        Ok(h)
    }
}

/// What the threads that look at windows send back.
enum Got {
    /// With a small copy to keep.
    Window(isize, capture::Img, Arc<capture::Img>),
    /// With a blurred one.
    Desk(capture::Img, capture::Img),
    Icon(String, capture::Img),
}

/// Pictures of every window of this desktop, being taken.
struct Shoot {
    list: Vec<wins::Win>,
    /// The window in front when it began.
    before: isize,
    got: Receiver<Got>,
    out: Sender<Got>,
    /// How many are worth waiting for.
    due: usize,
    at: Instant,
}

struct Rings {
    hub: Arc<Hub>,
    over_h: HWND,
    sw: i32,
    sh: i32,
    scale: f32,
    g: Option<gfx::Gfx>,
    over: Overlay,
    over_s: Option<gfx::Surface>,
    mem: desktops::Membership,
    open: wins::Apps,
    /// Pictures of whole desktops, on their way.
    shots: (Sender<(GUID, capture::Img)>, Receiver<(GUID, capture::Img)>),
    got: Option<Receiver<Got>>,
    /// Begun when Alt went down: Tab follows a moment later, and then they are there.
    ahead: Option<Shoot>,
    /// When the desktops were asked for ahead, and when the one in view last came.
    asked: Option<Instant>,
    came: Option<Instant>,
    /// Small pictures of windows, for when they are minimised and cannot be photographed.
    seen: HashMap<isize, Arc<capture::Img>>,
    icons: HashMap<String, Option<windows::Win32::Graphics::Direct2D::ID2D1Bitmap1>>,
    label: Option<(gfx::Surface, usize, bool)>,
    font: Option<windows::Win32::Graphics::DirectWrite::IDWriteTextFormat>,
    used: Instant,
    /// Pictures are being kept.
    heavy: bool,
    /// A ring was shown since the graphics were started.
    spent: bool,
    /// The desktop being landed on: does a window fill it?
    land: Option<bool>,
    /// The ring is fading to show the desktop.
    veil: bool,
    /// A surface was made for a swipe that may not come.
    ready: Option<Instant>,
    /// A ring has just been put up: what that took does not count as time it moved.
    fresh: bool,
    /// Fingers are on their way sideways, this far, and the ring is not open yet.
    held: Option<f32>,
    /// A swipe down cleared the desktop.
    bare: bool,
    /// What the notch was told last.
    told: (usize, Instant),
    /// Windows' own minimise animation, as it was before it was held back.
    still: Option<bool>,
}

fn order(ids: &[GUID], cur: usize) -> Vec<GUID> {
    let mut v = vec![ids[cur]];
    v.extend(ids.iter().enumerate().filter(|i| i.0 != cur).map(|i| *i.1));
    v
}
/// Windows only lets the app that received the last input change focus; a no-op key press counts.
fn activate(h: HWND) {
    unsafe {
        if SetForegroundWindow(h).as_bool() && GetForegroundWindow() == h {
            return;
        }
        desktops::send_keys(&[NOTHING]);
        let _ = SetForegroundWindow(h);
    }
}
fn icon(key: &str) -> Option<capture::Img> {
    crate::shell::thumb(std::path::Path::new(key)).map(|i| capture::Img { w: i.w as i32, h: i.h as i32, px: i.px.clone() })
}
fn own_apartment() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
}

impl Shoot {
    fn add(&self, f: impl FnOnce() -> Option<Got> + Send + 'static) {
        let out = self.out.clone();
        std::thread::spawn(move || {
            unsafe {
                SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            }
            own_apartment();
            if let Some(g) = f() {
                let _ = out.send(g);
                wake();
            }
        });
    }
}

impl Rings {
    fn new(hub: Arc<Hub>) -> Result<Rings> {
        let over_h = window(w!("DynamicNotchRing"), WINDOW_EX_STYLE(0), 0, 0, 8, 8)?;
        let now = Instant::now();
        Ok(Rings {
            hub,
            over_h,
            sw: 0,
            sh: 0,
            scale: 1.0,
            g: None,
            over: Overlay::new(8, 8),
            over_s: None,
            mem: desktops::Membership::new()?,
            open: Default::default(),
            shots: channel(),
            got: None, ahead: None, asked: None, came: None,
            seen: HashMap::new(),
            icons: HashMap::new(),
            label: None,
            used: now, heavy: false, spent: false,
            land: None,
            veil: false,
            ready: None, held: None, fresh: false, font: None,
            bare: false,
            told: (0, now),
            still: None,
        })
    }

    /// Everything a ring needs, made when first asked for.
    fn prepare(&mut self) -> bool {
        (self.used, self.heavy) = (Instant::now(), true);
        let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        if (w, h) != (self.sw, self.sh) {
            self.forget();
            (self.sw, self.sh) = (w, h);
            self.scale = unsafe { GetDpiForSystem() } as f32 / 96.0;
            self.over = Overlay::new(w, h);
            unsafe {
                let _ = SetWindowPos(self.over_h, None, 0, 0, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
            }
        }
        if self.g.is_none() {
            self.g = gfx::Gfx::new().ok();
        }
        self.g.is_some()
    }
    /// Lets go of everything.
    fn forget(&mut self) {
        self.lighten();
        self.g = None;
    }
    /// Lets go of the pictures. What draws them stays: starting that anew would take a fifth of a second.
    fn lighten(&mut self) {
        self.uncaption();
        self.over_s = None;
        self.over.mode = Mode::Off;
        self.over.pics.clear();
        self.over.glass = None;
        self.icons.clear();
        (self.got, self.ahead) = (None, None);
        while self.shots.1.try_recv().is_ok() {}
        self.heavy = false;
        if let Some(g) = self.g.as_ref() {
            g.rest();
        }
    }

    fn busy(&self) -> bool {
        !self.over.off() && self.over.hide_at.is_none()
    }
    fn fullscreen(&self) -> bool {
        wins::fullscreen(self.sw, self.sh)
    }

    /// Takes pictures of these desktops, one after the other, without holding anything up.
    fn photograph(&self, ids: Vec<GUID>) {
        let (out, w, h, scale) = (self.shots.0.clone(), self.sw, self.sh, self.scale);
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            }
            let Ok(mem) = desktops::Membership::new() else { return };
            let here = desktops::wallpaper(&ids[0]);
            let desk = capture::desk(w, h);
            for id in ids {
                let wall = desktops::wallpaper(&id);
                let other = (wall != here).then(|| wall.and_then(|p| capture::cover(&p, w, h).ok())).flatten();
                let mut pic = other.unwrap_or_else(|| desk.clone());
                let mut open: Vec<_> = wins::top_level().into_iter().filter(|x| wins::is_app_window(*x, &mem) && unsafe { !IsIconic(*x).as_bool() } && mem.of(*x).is_none_or(|g| g == id)).collect();
                // Nothing behind a maximised window can be seen, so do not photograph it.
                if let Some(n) = open.iter().position(|x| unsafe { IsZoomed(*x).as_bool() }) {
                    open.truncate(n + 1);
                }
                for x in open.into_iter().rev() {
                    let r = capture::frame_rect(x);
                    let rad = if unsafe { IsZoomed(x).as_bool() } { 0 } else { (8.0 * scale) as i32 };
                    if let Some(i) = capture::window(x) {
                        capture::paste(&mut pic, &i, r.left, r.top, rad);
                    }
                }
                if out.send((id, pic)).is_err() {
                    return;
                }
                wake();
            }
        });
    }
    fn store(&mut self, id: GUID, i: &capture::Img) {
        let (ids, cur) = desktops::list();
        if ids[cur] == id {
            self.came = Some(Instant::now());
        }
        let front = ids[cur] == id && self.over.off();
        if let Some(g) = &self.g {
            self.over.store(g, id, i, front);
        }
    }
    /// Waits for the picture of the desktop in view.
    fn await_shot(&mut self, id: GUID, ms: u64) -> bool {
        let until = Instant::now() + Duration::from_millis(ms);
        while let Ok((got, i)) = self.shots.1.recv_timeout(until.saturating_duration_since(Instant::now())) {
            self.store(got, &i);
            if got == id {
                break;
            }
        }
        self.over.pics.contains_key(&id)
    }

    /// Does a window fill that desktop, up to where the notch is?
    fn covered(&self, on: GUID) -> bool {
        let work = wins::work_area();
        wins::top_level().into_iter().filter(|h| wins::is_app_window(*h, &self.mem) && self.mem.of(*h) == Some(on)).any(|h| unsafe {
            if IsIconic(h).as_bool() || MonitorFromWindow(h, MONITOR_DEFAULTTONULL) != MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) {
                return false;
            }
            let f = capture::frame_rect(h);
            IsZoomed(h).as_bool() || f.top <= work.top + 8 && f.bottom >= work.bottom - 8 && f.left < self.sw / 2 && f.right > self.sw / 2
        })
    }
    /// While desktops are being switched the notch is a slit. It comes back during the landing, unless a window has
    /// its place there.
    fn follow(&mut self) {
        let Mode::Ring(r) = &self.over.mode else {
            self.land = None;
            return;
        };
        if !r.panes.is_empty() {
            return;
        }
        let Some((at, _, _, to)) = r.closing else {
            self.land = None;
            return self.tell_notch(1);
        };
        let (id, home, quick) = (r.ids[to], r.home, r.quick);
        let over = match self.land {
            Some(o) => o,
            None => {
                // Windows changes desktops behind the ring, so it is ready by the time the ring goes.
                if to != home || quick {
                    std::thread::spawn(move || {
                        own_apartment();
                        desktops::switch(to);
                    });
                }
                let o = self.covered(id);
                self.land = Some(o);
                o
            }
        };
        if over {
            self.tell_notch(1);
        } else if at.elapsed() > Duration::from_millis(240) {
            self.tell_notch(2);
        }
    }
    /// 1: be a slit, 2: be the closed notch. It holds for a moment after the last word, until the notch has seen for
    /// itself.
    fn tell_notch(&mut self, how: usize) {
        if self.told.0 == how && self.told.1.elapsed() < Duration::from_millis(600) {
            return;
        }
        self.told = (how, Instant::now());
        unsafe {
            let _ = PostMessageW(Some(hwnd(self.hub.hwnd.load(Relaxed))), crate::slit_message(), WPARAM(how), LPARAM(1500));
        }
    }

    /// Draws one frame. Its big surface only exists while a ring does.
    fn effect(&mut self, dt: f32) -> bool {
        self.over.pace = PACES[(SPEED.load(Relaxed) as usize).min(2)];
        let Some(g) = &self.g else { return true };
        if self.over_s.is_none() {
            self.over_s = g.surface(self.over_h, self.sw, self.sh, gfx::Kind::Solid).ok();
        }
        // Without a surface there is nothing to show; end it, so that its result still happens.
        let Some(s) = &self.over_s else { return true };
        self.over.frame(g, s, dt)
    }
    fn show_overlay(&mut self, focus: bool) {
        (self.fresh, self.spent) = (true, true);
        unsafe {
            let h = self.over_h;
            let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, keep | SWP_SHOWWINDOW);
            if focus {
                activate(h);
                let _ = SetFocus(Some(h));
            }
            // The taskbar and the notch belong above it.
            let bar = wins::taskbar().filter(|b| IsWindowVisible(*b).as_bool());
            for h in [bar, Some(hwnd(self.hub.hwnd.load(Relaxed)))].into_iter().flatten() {
                let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, keep | SWP_ASYNCWINDOWPOS);
            }
        }
    }

    fn next(&mut self, back: bool, wins: bool) {
        // Alt+Tab again while the last switch is still landing: finish that one first.
        if wins && matches!(&self.over.mode, Mode::Ring(r) if r.closing.is_some() && !r.panes.is_empty()) {
            if self.over.hide_at.is_none() {
                self.landed();
            }
            self.over.hide_at = None;
            self.over.mode = Mode::Off;
        }
        // The same for desktops, once Windows shows the chosen one.
        if matches!(&self.over.mode, Mode::Ring(r) if self.over.hide_at.is_some() && r.panes.is_empty() && r.closing.is_some_and(|c| c.3 == desktops::list().1)) {
            (self.over.hide_at, self.land) = (None, None);
            self.over.mode = Mode::Off;
        }
        self.veil = false;
        if let Mode::Ring(r) = &mut self.over.mode {
            r.turn(if back { -1.0 } else { 1.0 });
            return;
        }
        if !self.prepare() || self.busy() {
            return;
        }
        crate::log::used(if wins { "switched windows in the ring" } else { "switched desktops in the ring" });
        if wins {
            return self.next_window(back);
        }
        // The app in front saw Alt go down but not Tab; without another key it would open its menu.
        desktops::send_keys(&[NOTHING]);
        let (ids, cur) = desktops::list();
        let asked = self.asked.take().filter(|t| t.elapsed() < Duration::from_millis(900));
        if asked.is_none() {
            self.photograph(order(&ids, cur));
        }
        // Start from an up-to-date picture, so that the desktop seems to lift off the screen.
        let here = asked.is_some() && self.came > asked && self.over.pics.contains_key(&ids[cur]);
        if !here && !self.await_shot(ids[cur], 300) {
            return;
        }
        if self.ready.take().is_none() {
            self.over_s = None;
        }
        self.over.open_ring(ids, cur);
        self.effect(0.0);
        if let (Some(g), Some(s)) = (&self.g, &self.over_s) {
            let _ = g.fade(s, 0.0, 1.0, 0.12);
        }
        self.show_overlay(true);
    }

    /// Alt went down. Gets everything ready, in case Tab follows.
    fn expect(&mut self, desks: bool) {
        let on = if desks { &DESKTOPS } else { &WINDOWS };
        if !self.prepare() || !self.over.off() || !on.load(Relaxed) || self.fullscreen() || elsewhere() {
            return;
        }
        if desks {
            let (ids, cur) = desktops::list();
            self.asked = Some(Instant::now());
            self.photograph(order(&ids, cur));
        } else {
            self.ahead = self.shoot();
        }
        if (desks || self.ahead.is_some()) && self.over_s.is_none() {
            self.over_s = self.g.as_ref().and_then(|g| g.surface(self.over_h, self.sw, self.sh, gfx::Kind::Solid).ok());
            self.ready = Some(Instant::now());
        }
    }
    /// Takes a picture of every window of this desktop, each on a thread of its own, so that a slow one holds up
    /// nobody else.
    fn shoot(&mut self) -> Option<Shoot> {
        let list: Vec<_> = self.open.windows(&self.mem).into_iter().filter(|w| self.mem.on_current(hwnd(w.h)) && !wins::gadget(hwnd(w.h))).take(24).collect();
        if list.is_empty() {
            return None;
        }
        let (out, got) = channel();
        let mut s = Shoot { before: unsafe { GetForegroundWindow().0 as isize }, got, out, due: 1, at: Instant::now(), list: vec![] };
        let (w, h) = (self.sw, self.sh);
        s.add(move || {
            let i = capture::desk(w, h);
            let soft = capture::blurred(&i);
            Some(Got::Desk(i, soft))
        });
        for w in &list {
            let small = unsafe { IsIconic(hwnd(w.h)).as_bool() };
            if small && self.seen.contains_key(&w.h) {
                continue;
            }
            s.due += !small as usize;
            let (id, key) = (w.h, w.key.clone());
            s.add(move || {
                let i = (!small).then(|| capture::window(hwnd(id))).flatten().unwrap_or_else(|| capture::card(icon(&key).as_ref()));
                let less = Arc::new(capture::small(&i));
                Some(Got::Window(id, i, less))
            });
        }
        let mut want: Vec<String> = list.iter().map(|w| w.key.clone()).filter(|k| !self.icons.contains_key(k)).collect();
        want.sort();
        want.dedup();
        for key in want {
            s.add(move || icon(&key).map(|i| Got::Icon(key, i)));
        }
        s.list = list;
        Some(s)
    }

    /// Every window of this desktop lifts into a ring, the previous one in front.
    fn next_window(&mut self, back: bool) {
        let born = Instant::now();
        let say = |what: &str| {
            if cfg!(test) {
                println!("    {what} at {} ms", born.elapsed().as_millis());
            }
        };
        desktops::send_keys(&[NOTHING]);
        let front = unsafe { GetForegroundWindow().0 as isize };
        // Older pictures could show something that has changed since.
        let ahead = self.ahead.take().filter(|a| a.before == front && a.at.elapsed() < Duration::from_millis(900));
        let was_ahead = ahead.is_some();
        let Some(Shoot { list, before, got, mut due, .. }) = ahead.or_else(|| self.shoot()) else { return };
        say(if was_ahead { "begun with Alt" } else { "begun" });
        let mut have: HashMap<isize, Arc<capture::Img>> = HashMap::new();
        let mut panes = vec![];
        for w in &list {
            let h = hwnd(w.h);
            let small = unsafe { IsIconic(h).as_bool() };
            if let Some(i) = self.seen.get(&w.h).filter(|_| small).cloned() {
                have.insert(w.h, i);
            }
            // A minimised one comes up out of the taskbar.
            let rect = if small {
                let (x, y, k) = (self.sw as f32 / 2.0, self.sh as f32 - 40.0 * self.scale, 20.0 * self.scale);
                [x - k, y, x + k, y + k * 1.3]
            } else {
                let r = capture::frame_rect(h);
                [r.left as f32, r.top as f32, r.right as f32, r.bottom as f32]
            };
            let round = if unsafe { IsZoomed(h).as_bool() } { 0.0 } else { 8.0 * self.scale };
            panes.push(Pane { win: w.h, key: w.key.clone(), title: wins::title(h), size: (self.sw as f32 * 0.6, self.sh as f32 * 0.6), rect, tex: None, round });
        }
        // Fresh pictures make the lift-off seamless; whatever is late appears during the flight.
        let until = Instant::now() + Duration::from_millis(130);
        let mut desk = None;
        while due > 0 {
            match got.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(Got::Window(h, i, small)) => {
                    due -= 1;
                    have.insert(h, Arc::new(i));
                    self.seen.insert(h, small);
                }
                Ok(Got::Desk(i, soft)) => {
                    due -= 1;
                    desk = Some((i, soft));
                }
                Ok(Got::Icon(k, i)) => self.keep_icon(k, &i),
                Err(_) => break,
            }
        }
        say("pictures");
        self.seen.retain(|h, _| unsafe { IsWindow(Some(hwnd(*h))).as_bool() });
        let Some(g) = &self.g else { return };
        for p in &mut panes {
            if let Some(i) = have.get(&p.win) {
                (p.tex, p.size) = (g.texture(i).ok(), as_seen(i, p.rect));
            }
        }
        let wall = desk.and_then(|(i, soft)| {
            self.over.glass = g.texture(&soft).ok();
            g.texture(&i).ok()
        });
        say("textures");
        self.got = Some(got);
        // Coming from the desktop itself, the window used last is the first choice.
        let home = panes.iter().position(|p| p.win == before);
        let to = match (home, back) {
            (Some(h), false) => h as f32 + 1.0,
            (Some(h), true) => h as f32 - 1.0,
            (None, false) => 0.0,
            (None, true) => -1.0,
        };
        if self.ready.take().is_none() {
            self.over_s = None;
        }
        self.over.open_windows(panes, wall, before, home.unwrap_or(0), to);
        self.effect(0.0);
        say("first frame");
        self.show_overlay(true);
        self.make_label();
        self.fresh = true;
        say("shown");
    }
    fn keep_icon(&mut self, key: String, i: &capture::Img) {
        let b = self.g.as_ref().and_then(|g| g.bitmap(i).ok());
        self.icons.insert(key, b);
    }
    /// Pictures that were late.
    fn gather(&mut self) {
        while let Some(Ok(g)) = self.got.as_ref().map(|r| r.try_recv()) {
            let Some(gfx) = &self.g else { return };
            match g {
                Got::Window(h, i, small) => {
                    if let Mode::Ring(r) = &mut self.over.mode {
                        if let Some(p) = r.panes.iter_mut().find(|p| p.win == h) {
                            (p.tex, p.size) = (gfx.texture(&i).ok(), as_seen(&i, p.rect));
                        }
                    }
                    self.seen.insert(h, small);
                }
                Got::Desk(i, soft) => {
                    self.over.glass = gfx.texture(&soft).ok();
                    if let Mode::Ring(r) = &mut self.over.mode {
                        r.wall = gfx.texture(&i).ok();
                    }
                }
                Got::Icon(k, i) => self.keep_icon(k, &i),
            }
        }
        let gliding = matches!(&self.over.mode, Mode::Ring(r) if r.closing.is_some());
        while !gliding && self.g.is_some() {
            let Ok((id, i)) = self.shots.1.try_recv() else { break };
            self.store(id, &i);
        }
    }

    fn pick(&mut self, cancel: bool) {
        let work = wins::work_area();
        let Mode::Ring(r) = &mut self.over.mode else { return };
        if r.panes.is_empty() || r.closing.is_some() {
            return;
        }
        if cancel {
            return r.drop_it();
        }
        let f = r.front();
        r.land(f, work);
    }

    /// A ring has closed: do the real thing underneath, then uncover it.
    fn landed(&mut self) {
        let mut wait = 60;
        if let Mode::Ring(r) = &self.over.mode {
            let to = r.closing.map_or(r.home, |c| c.3);
            if !r.panes.is_empty() {
                let h = hwnd(if r.dropped { r.before } else { r.panes[to].win });
                if !r.dropped && unsafe { IsIconic(h).as_bool() } {
                    if self.still.is_none() {
                        self.still = Some(wins::minimise_animation(false));
                    }
                    unsafe {
                        let _ = ShowWindowAsync(h, SW_RESTORE);
                    }
                    wait = 180;
                } else {
                    wait = 90;
                }
                activate(h);
                self.got = None;
            } else {
                match wins::first_on(&self.mem, &r.ids[to]) {
                    Some(h) => activate(h),
                    None => {
                        if let Ok(p) = unsafe { FindWindowW(w!("Progman"), None) } {
                            activate(p);
                        }
                    }
                }
            }
        }
        self.over.hide_at = Some(Instant::now() + Duration::from_millis(wait));
    }

    /// Takes the ring away once what is under it is there, and everything else once nobody needs it.
    fn tidy(&mut self) {
        // Uncover only once Windows really shows the chosen desktop, but do not wait forever.
        let late = match (&self.over.mode, self.over.hide_at) {
            (Mode::Ring(r), Some(_)) => r.closing.is_some_and(|c| r.panes.is_empty() && (c.3 != r.home || r.quick) && c.0.elapsed() < Duration::from_millis(1800) && desktops::list().1 != c.3),
            _ => false,
        };
        let due = !late && self.over.hide_at.is_some_and(|t| t <= Instant::now());
        // Fades out over the real desktop: its picture may be a little old.
        let soft = matches!(&self.over.mode, Mode::Ring(r) if r.panes.is_empty());
        if let (true, true, false, Some(s), Some(g)) = (due, soft, self.veil, &self.over_s, &self.g) {
            if g.fade(s, 1.0, 0.0, 0.16).is_ok() {
                self.veil = true;
                self.over.hide_at = Some(Instant::now() + Duration::from_millis(180));
            }
        }
        if due && self.over.hide_at.is_some_and(|t| t <= Instant::now()) {
            self.hide();
        }
        // Alt was for something else.
        if self.ahead.as_ref().is_some_and(|a| a.at.elapsed() > Duration::from_secs(1)) {
            self.ahead = None;
        }
        if self.ready.is_some_and(|t| t.elapsed() > Duration::from_secs(2)) && self.over.off() {
            (self.ready, self.over_s) = (None, None);
        }
        if self.heavy && self.over.off() && self.used.elapsed() > LINGER {
            // The driver holds on to most of what a ring took, also when asked for it. A new start returns all of it,
            // and made now, while nobody waits, the next ring is as quick as ever.
            if std::mem::take(&mut self.spent) {
                self.forget();
                self.g = gfx::Gfx::new().ok();
            } else {
                self.lighten();
            }
            crate::shell::give_back();
        }
    }
    fn hide(&mut self) {
        self.veil = false;
        self.over.hide_at = None;
        self.over.mode = Mode::Off;
        self.used = Instant::now();
        unsafe {
            let _ = ShowWindow(self.over_h, SW_HIDE);
        }
        self.over_s = None;
        if let Some(on) = self.still.take() {
            wins::minimise_animation(on);
        }
    }

    /// Name and icon of the window in front of the ring.
    fn caption(&mut self) {
        let now = match &self.over.mode {
            Mode::Ring(r) if !r.panes.is_empty() && r.ready() => Some((r.front(), self.icons.contains_key(&r.panes[r.front()].key))),
            _ => None,
        };
        if now == self.label.as_ref().map(|l| (l.1, l.2)) || now.is_none() && self.label.as_ref().is_some_and(|l| l.1 == usize::MAX) && !self.over.off() {
            return;
        }
        let Some((n, known)) = now else { return self.uncaption() };
        let k = self.scale;
        let (w, h) = ((640.0 * k) as i32, (48.0 * k) as i32);
        let new = self.label.as_ref().is_none_or(|l| l.1 == usize::MAX);
        self.make_label();
        let Some(g) = &self.g else { return };
        let Mode::Ring(r) = &self.over.mode else { return };
        let p = &r.panes[n];
        let mut t = p.title.clone();
        if t.chars().count() > 58 {
            t = t.chars().take(57).collect::<String>() + "…";
        }
        if self.font.is_none() {
            self.font = g.font(w!("Segoe UI Variable Text"), 15.0 * k, false).ok();
        }
        let Some(font) = &self.font else { return };
        let icon = self.icons.get(&p.key).cloned().flatten();
        let Some((s, at, had)) = &mut self.label else { return };
        (*at, *had) = (n, known);
        if new {
            let _ = g.fade(s, 0.0, 1.0, 0.18);
        }
        let _ = g.draw(s, false, |g| {
            let (w, h) = (w as f32, h as f32);
            let tw = g.text_width(&t, font).min(w - 64.0 * k);
            let all = tw + 60.0 * k;
            let l = (w - all) / 2.0;
            g.round_rect(gfx::rect(l, 0.0, l + all, h), 16.0 * k, gfx::color(0.047, 0.047, 0.047, 0.96), Some(gfx::color(1.0, 1.0, 1.0, 0.10)));
            if let Some(b) = &icon {
                g.image(b, gfx::rect(l + 11.0 * k, 10.0 * k, l + 39.0 * k, 38.0 * k), 1.0);
            }
            g.text(&t, font, gfx::rect(l + 46.0 * k, 0.0, l + 47.0 * k + tw, h), gfx::color(1.0, 1.0, 1.0, 1.0));
        });
    }
    /// The window for it, still empty. Made ahead, because making it in the middle of the movement would show.
    fn make_label(&mut self) {
        let Some(g) = self.g.as_ref().filter(|_| self.label.is_none()) else { return };
        let k = self.scale;
        let (w, h) = ((640.0 * k) as i32, (48.0 * k) as i32);
        // Clear of the taskbar.
        let bottom = wins::work_area().bottom.min(self.sh - (48.0 * k) as i32);
        let Ok(hw) = window(w!("DynamicNotchRingLabel"), WS_EX_NOACTIVATE | WS_EX_TRANSPARENT, (self.sw - w) / 2, bottom - h - (26.0 * k) as i32, w, h) else { return };
        let Ok(s) = g.surface(hw, w, h, gfx::Kind::Draw) else { return };
        unsafe {
            let _ = ShowWindow(hw, SW_SHOWNOACTIVATE);
        }
        if self.font.is_none() {
            self.font = g.font(w!("Segoe UI Variable Text"), 15.0 * k, false).ok();
        }
        // Writing something nobody sees fetches the letters, which would otherwise hold up a picture later.
        if let Some(f) = &self.font {
            let _ = g.draw(&s, false, |g| g.text("The quick brown fox jumps over the lazy dog, 0123456789 – ABCDEFGHIJKLMNOPQRSTUVWXYZ", f, gfx::rect(0.0, 0.0, w as f32, h as f32), gfx::color(1.0, 1.0, 1.0, 0.0)));
        }
        self.label = Some((s, usize::MAX, false));
    }
    fn uncaption(&mut self) {
        if let Some((s, ..)) = self.label.take() {
            let h = s.hwnd;
            drop(s);
            unsafe {
                let _ = DestroyWindow(h);
            }
        }
    }

    /// Four fingers sideways: the same ring as with the keys, turned by hand.
    fn swipe(&mut self, s: touch::Swipe) {
        use touch::Swipe::*;
        if cfg!(test) && !matches!(s, Move(_)) {
            let (ids, cur) = desktops::list();
            println!("  {s:?}: ours {}, dock {}, busy {}, fullscreen {}, picture {}", touch::ours(), elsewhere(), self.busy(), self.fullscreen(), self.over.pics.contains_key(&ids[cur]));
        }
        if !touch::ours() || elsewhere() {
            return;
        }
        let front = || wins::class(unsafe { GetForegroundWindow() });
        let desks = matches!(&self.over.mode, Mode::Ring(r) if r.panes.is_empty());
        match s {
            Up | Down if self.busy() || self.fullscreen() => {}
            // What Windows does with these: up shows all windows, down the desktop, and each undoes the other.
            Up => {
                let bare = std::mem::take(&mut self.bare) && matches!(front().as_str(), "Progman" | "WorkerW");
                desktops::send_keys(&[VK_LWIN, if bare { VK_D } else { VK_TAB }]);
            }
            Down => match front().as_str() {
                "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame" => desktops::send_keys(&[VK_LWIN, VK_TAB]),
                "Progman" | "WorkerW" => {}
                _ => {
                    self.bare = true;
                    desktops::send_keys(&[VK_LWIN, VK_D]);
                }
            },
            Touch => {
                if self.busy() || !self.prepare() || self.fullscreen() {
                    return;
                }
                let (ids, cur) = desktops::list();
                if ids.len() > 1 {
                    self.photograph(order(&ids, cur));
                    // Its big surface takes a moment to make, so have it ready before the fingers move.
                    if self.over.off() && self.over_s.is_none() {
                        self.over_s = self.g.as_ref().and_then(|g| g.surface(self.over_h, self.sw, self.sh, gfx::Kind::Solid).ok());
                        self.ready = Some(Instant::now());
                    }
                }
            }
            Begin if desks => {
                if let (true, Some(s), Some(g)) = (self.veil, &self.over_s, &self.g) {
                    let _ = g.fade(s, 0.5, 1.0, 0.08);
                }
                (self.veil, self.land, self.over.hide_at) = (false, None, None);
                if let Mode::Ring(r) = &mut self.over.mode {
                    r.take();
                }
            }
            Begin => {
                self.held = Some(0.0);
                self.lift(60);
            }
            Move(d) => {
                if self.held.is_some() {
                    self.held = Some(d);
                    self.lift(0);
                }
                self.drag(d);
            }
            End(v) => {
                // A short flick can be over before there is a picture to show. It still counts.
                if let Some(d) = self.held {
                    self.lift(600);
                    self.drag(d);
                    self.held = None;
                }
                if let Mode::Ring(r) = &mut self.over.mode {
                    if let Some(g) = r.grab {
                        r.fling(touch::steps((r.target - g) / touch::GAIN, v));
                    }
                }
            }
        }
    }
    fn drag(&mut self, d: f32) {
        if let Mode::Ring(r) = &mut self.over.mode {
            if let Some(g) = r.grab {
                r.target = g + d * touch::GAIN;
            }
        }
    }
    /// Opens the ring under the fingers, once there is a picture of the desktop. That was asked for when they touched,
    /// and may take this many milliseconds more.
    fn lift(&mut self, ms: u64) {
        if self.busy() || !self.prepare() || self.fullscreen() {
            return;
        }
        let (ids, cur) = desktops::list();
        if ids.len() < 2 || !self.over.pics.contains_key(&ids[cur]) && !self.await_shot(ids[cur], ms) {
            return;
        }
        self.held = None;
        crate::log::used("switched desktops by swipe");
        if self.ready.take().is_none() {
            self.over_s = None;
        }
        self.over.open_ring(ids, cur);
        if let Mode::Ring(r) = &mut self.over.mode {
            r.take();
        }
        self.effect(0.0);
        // Not the keyboard: Windows moves that itself when it changes desktops, which would look like leaving.
        self.show_overlay(false);
    }

    fn on_ring(&mut self, m: u32, w: usize, l: isize) {
        let (x, y) = ((l & 0xffff) as i16 as f32, (l >> 16 & 0xffff) as i16 as f32);
        let hit = if m == WM_LBUTTONUP { self.over.pick(x, y) } else { None };
        let (width, work, over_h) = (self.sw as f32, wins::work_area(), self.over_h);
        let Mode::Ring(r) = &mut self.over.mode else { return };
        if r.closing.is_some() {
            return;
        }
        match m {
            WM_KEYDOWN | WM_SYSKEYDOWN => match VIRTUAL_KEY(w as u16) {
                VK_TAB => r.turn(if unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0 { -1.0 } else { 1.0 }),
                VK_RIGHT | VK_DOWN => r.turn(1.0),
                VK_LEFT | VK_UP => r.turn(-1.0),
                VK_RETURN | VK_SPACE => {
                    let f = r.front();
                    r.land(f, work);
                }
                VK_ESCAPE => r.drop_it(),
                k if (VK_1.0..=VK_9.0).contains(&k.0) && ((k.0 - VK_1.0) as usize) < r.len() => r.land((k.0 - VK_1.0) as usize, work),
                _ => {}
            },
            WM_MOUSEWHEEL => r.turn(if (w >> 16) as i16 > 0 { -1.0 } else { 1.0 }),
            WM_LBUTTONDOWN => {
                r.drag = Some((x, r.target, 0.0));
                unsafe { SetCapture(over_h) };
            }
            WM_MOUSEMOVE => {
                if let Some((from, start, far)) = &mut r.drag {
                    *far = far.max((x - *from).abs());
                    if *far > 8.0 {
                        r.target = *start - (x - *from) / (width * 0.42);
                    }
                }
            }
            WM_LBUTTONUP => {
                unsafe {
                    let _ = ReleaseCapture();
                }
                match r.drag.take() {
                    Some((_, _, far)) if far > 8.0 => r.target = r.target.round(),
                    Some(_) => match hit {
                        Some(to) => r.land(to, work),
                        None => r.drop_it(),
                    },
                    None => {}
                }
            }
            WM_KILLFOCUS if r.ready() => r.drop_it(),
            _ => {}
        }
    }

    /// How long the loop may sleep while nothing moves. For good, if there is nothing to take away later.
    fn nap(&self) -> u32 {
        match self.over.hide_at {
            Some(t) => (t.saturating_duration_since(Instant::now()).as_millis() as u32 + 1).min(30),
            None if self.heavy => 1000,
            None => u32::MAX,
        }
    }
}
/// A window's picture may be a small copy; in the ring it counts as large as the window is.
fn as_seen(i: &capture::Img, rect: [f32; 4]) -> (f32, f32) {
    let k = ((rect[2] - rect[0]) / i.w as f32).max(1.0);
    (i.w as f32 * k, i.h as f32 * k)
}

fn run(hub: Arc<Hub>) {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    own_apartment();
    let Ok(mut a) = Rings::new(hub) else { return };
    let (mut last, mut lively) = (Instant::now(), false);
    // Starting the graphics takes a moment. Done quietly soon after the start, the first switch need not wait for it.
    let mut warm = Some(Instant::now() + Duration::from_millis(2500));
    let mut beat: Vec<f32> = vec![];
    loop {
        if warm.is_some_and(|t| t <= Instant::now()) {
            warm = None;
            if a.g.is_none() && a.prepare() {
                a.lighten();
            }
        }
        if !lively {
            let nap = warm.map_or(a.nap(), |t| a.nap().min(t.saturating_duration_since(Instant::now()).as_millis() as u32 + 1));
            unsafe { MsgWaitForMultipleObjectsEx(None, nap, QS_ALLINPUT, MWMO_INPUTAVAILABLE) };
            last = Instant::now() - Duration::from_millis(6);
        }
        let mut m = MSG::default();
        while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
            let w = m.wParam.0;
            match m.message {
                WM_QUIT => {
                    OPEN.store(0, Relaxed);
                    a.hide();
                    a.forget();
                    unsafe {
                        let _ = DestroyWindow(a.over_h);
                    }
                    return;
                }
                WM_WARM => a.expect(w != 0),
                WM_NEXT => a.next(w & 1 != 0, w & 2 != 0),
                WM_PICK => a.pick(w != 0),
                WM_SWIPE => {
                    let v = m.lParam.0 as f32 / 1e4;
                    a.swipe(match w {
                        0 => touch::Swipe::Touch,
                        1 => touch::Swipe::Begin,
                        2 => touch::Swipe::Move(v),
                        3 => touch::Swipe::End(v),
                        4 => touch::Swipe::Up,
                        _ => touch::Swipe::Down,
                    });
                }
                _ => {
                    unsafe { DispatchMessageW(&m) };
                }
            }
        }
        while let Some((m, w, l)) = EVENTS.with(|q| q.borrow_mut().pop_front()) {
            a.on_ring(m, w, l);
        }
        a.gather();
        a.tidy();
        let dt = if std::mem::take(&mut a.fresh) { 0.006 } else { last.elapsed().as_secs_f32().min(0.05) };
        // How evenly the pictures came, for the live test.
        if cfg!(test) {
            if lively {
                beat.push(last.elapsed().as_secs_f32() * 1000.0);
            } else if beat.len() > 5 {
                let all = beat.len();
                println!("    {all} pictures, ms apart at first: {}", beat.iter().take(45).map(|b| format!("{b:.0}")).collect::<Vec<_>>().join(" "));
                beat.clear();
            }
        }
        last = Instant::now();
        a.follow();
        if a.busy() && a.effect(dt) {
            a.landed();
        }
        a.caption();
        lively = a.busy();
        // A ring turned by hand closes by itself; there the keyboard stays where it is.
        let listens = matches!(&a.over.mode, Mode::Ring(r) if r.closing.is_none() && !r.quick);
        OPEN.store(if listens { a.over_h.0 as isize } else { 0 }, Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_touchpad_needs_the_desktop_ring() {
        let c = |windows, desktops, swipes| Choice { windows, desktops, swipes, speed: 1 };
        assert!(!Choice::default().any() && !c(false, false, true).any());
        assert!(c(true, false, false).any() && c(false, true, false).any());
        assert!(!c(true, false, true).fingers() && c(false, true, true).fingers());
    }
    #[test]
    fn only_its_own_keys_steer_the_ring() {
        assert!([VK_TAB, VK_ESCAPE, VK_RETURN, VK_LEFT, VK_1, VK_9].into_iter().all(steers));
        assert!(![VK_A, VK_0, VK_LWIN, VK_F4, VK_LMENU, VK_BACK].into_iter().any(steers));
    }
    #[test]
    fn a_small_copy_counts_as_large_as_its_window() {
        let i = capture::Img::solid(320, 200, [0; 4]);
        assert_eq!(as_seen(&i, [0.0, 0.0, 1280.0, 800.0]), (1280.0, 800.0));
        assert_eq!(as_seen(&i, [0.0, 0.0, 40.0, 26.0]), (320.0, 200.0));
    }
    /// One desktop on and back again, with the signals a swipe gives.
    #[test]
    #[ignore = "switches desktops for some seconds"]
    fn live_swipes() {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let hub = Hub::new();
        hub.hwnd.store(unsafe { FindWindowW(w!("DynamicIsland"), None) }.map_or(0, |h| h.0 as isize), Relaxed);
        choose(&hub, Choice { windows: false, desktops: true, swipes: true, speed: 1 });
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        let t = Instant::now();
        while !touch::ours() && t.elapsed() < Duration::from_secs(9) {
            wait(5);
        }
        println!("the swipe is ours after {} ms: {}", t.elapsed().as_millis(), touch::ours());
        wait(3500);
        let (ids, home) = desktops::list();
        for (way, to) in [(1.0, (home + 1) % ids.len()), (-1.0, home)] {
            post(WM_SWIPE, 0, 0);
            wait(90);
            post(WM_SWIPE, 1, 0);
            for i in 0..=24 {
                post(WM_SWIPE, 2, (way * 0.30 * i as f32 / 24.0 * 1e4) as isize);
                wait(8);
            }
            post(WM_SWIPE, 3, (way * 1.2 * 1e4) as isize);
            let t = Instant::now();
            while desktops::list().1 != to && t.elapsed() < Duration::from_secs(4) {
                wait(5);
            }
            println!("desktop {} {} ms after letting go, wanted {}", desktops::list().1 + 1, t.elapsed().as_millis(), to + 1);
            wait(1500);
            assert_eq!(desktops::list().1, to);
        }
        choose(&hub, Choice::default());
        wait(600);
        assert!(!touch::taken(), "given back");
    }
    /// What stays behind after the rings were used: says when to look at this program's memory.
    #[test]
    #[ignore = "takes over the screen for some seconds"]
    fn live_memory() {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let hub = Hub::new();
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        let mark = |n: &str| {
            println!("MARK {n}");
            wait(400);
        };
        let keys = |k: &[VIRTUAL_KEY], up: bool| unsafe {
            let v: Vec<INPUT> = k.iter().map(|k| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: *k, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } } }).collect();
            SendInput(&v, size_of::<INPUT>() as i32);
        };
        mark("before anything");
        choose(&hub, Choice { windows: true, desktops: true, swipes: false, speed: 1 });
        wait(4500);
        mark("ready, never used");
        for round in 1..=3 {
            for desks in [false, false, true] {
                if desks {
                    keys(&[VK_LCONTROL], false);
                }
                keys(&[VK_LMENU], false);
                wait(70);
                keys(&[VK_TAB], false);
                keys(&[VK_TAB], true);
                if desks {
                    keys(&[VK_LMENU, VK_LCONTROL], true);
                }
                wait(700);
                keys(&[VK_ESCAPE], false);
                keys(&[VK_ESCAPE], true);
                if !desks {
                    keys(&[VK_LMENU], true);
                }
                wait(900);
            }
            mark(&format!("{} rings used", round * 3));
            wait(4500);
            mark("  at rest again");
        }
        choose(&hub, Choice::default());
        wait(1500);
        mark("switched off");
    }
    /// Shows both rings for some seconds, as if the keys were pressed: RING=folder for pictures.
    #[test]
    #[ignore = "takes over the screen for some seconds"]
    fn live_rings() {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let hub = Hub::new();
        unsafe {
            let n = FindWindowW(w!("DynamicIsland"), None).map_or(0, |h| h.0 as isize);
            hub.hwnd.store(n, Relaxed);
        }
        let before = unsafe { GetForegroundWindow() };
        choose(&hub, Choice { windows: true, desktops: true, swipes: false, speed: 1 });
        let keys = |k: &[VIRTUAL_KEY], up: bool| unsafe {
            let v: Vec<INPUT> = k
                .iter()
                .map(|k| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: *k, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } } })
                .collect();
            SendInput(&v, size_of::<INPUT>() as i32);
        };
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        let shown = || unsafe { FindWindowW(w!("DynamicNotchRing"), None).is_ok_and(|h| IsWindowVisible(h).as_bool()) };
        let until = |want: bool| {
            let t = Instant::now();
            while shown() != want && t.elapsed() < Duration::from_secs(4) {
                wait(2);
            }
            t.elapsed().as_millis()
        };
        let snap = |n: &str| println!("SNAP {n}");
        wait(300);
        for round in ["first", "again"] {
            keys(&[VK_LMENU], false);
            wait(70);
            keys(&[VK_TAB], false);
            keys(&[VK_TAB], true);
            println!("windows, {round}: open after {} ms", until(true));
            wait(900);
            snap("windows");
            wait(500);
            keys(&[VK_ESCAPE], false);
            keys(&[VK_ESCAPE], true);
            keys(&[VK_LMENU], true);
            println!("  gone {} ms after Escape", until(false));
            wait(300);
            assert_eq!(unsafe { GetForegroundWindow() }, before, "Escape goes back to where it was");
        }
        keys(&[VK_LCONTROL, VK_LMENU], false);
        wait(70);
        keys(&[VK_TAB], false);
        keys(&[VK_TAB, VK_LMENU, VK_LCONTROL], true);
        println!("desktops: open after {} ms, {:?}", until(true), desktops::list().0.len());
        wait(1100);
        snap("desktops");
        wait(500);
        keys(&[VK_ESCAPE], false);
        keys(&[VK_ESCAPE], true);
        println!("  gone {} ms after Escape", until(false));
        // For real: to another window, and to another desktop and back. Needs windows that may be switched between.
        if std::env::var_os("SWITCH").is_some() {
            keys(&[VK_LMENU], false);
            wait(70);
            keys(&[VK_TAB], false);
            keys(&[VK_TAB], true);
            until(true);
            wait(700);
            snap("before letting go");
            wait(300);
            keys(&[VK_LMENU], true);
            until(false);
            wait(150);
            let now = unsafe { GetForegroundWindow() };
            println!("switched from {:?} to {:?}", wins::title(before), wins::title(now));
            assert!(now != before);
            // And quickly back again, as most people do it.
            keys(&[VK_LMENU], false);
            wait(50);
            keys(&[VK_TAB], false);
            keys(&[VK_TAB], true);
            wait(60);
            keys(&[VK_LMENU], true);
            until(true);
            println!("a quick tap takes {} ms", until(false));
            wait(150);
            assert_eq!(unsafe { GetForegroundWindow() }, before);
            let (ids, home) = desktops::list();
            for to in [(home + 1) % ids.len(), home] {
                keys(&[VK_LCONTROL, VK_LMENU, VK_TAB], false);
                keys(&[VK_TAB, VK_LMENU, VK_LCONTROL], true);
                until(true);
                wait(900);
                let n = VIRTUAL_KEY(VK_1.0 + to as u16);
                keys(&[n], false);
                keys(&[n], true);
                let ms = until(false);
                wait(200);
                println!("desktop {} after {ms} ms, Windows is on {}", to + 1, desktops::list().1 + 1);
                assert_eq!(desktops::list().1, to);
            }
            wait(500);
        }
        choose(&hub, Choice::default());
        wait(300);
        // The notch in use may have one of its own.
        let left = wins::top_level().into_iter().any(|h| wins::pid(h) == std::process::id() && wins::class(h) == "DynamicNotchRing");
        assert!(!left, "nothing stays once it is off");
    }
}
