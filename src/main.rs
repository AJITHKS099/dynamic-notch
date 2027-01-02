#![windows_subsystem = "windows"]

mod agents;
mod agy;
mod chats;
mod anim;
mod app;
mod audio;
mod banners;
mod battery;
mod osd;
mod bright;
mod camera;
mod clipboard;
mod fans;
mod films;
mod gfx;
mod hotspot;
mod icons;
mod install;
mod log;
mod keep;
mod lan;
mod latin;
mod lyrics;
mod media;
mod net;
mod near;
mod night;
mod notify;
mod obs;
#[cfg(debug_assertions)]
mod perf;
mod pack;
mod remind;
mod rings;
mod sensors;
mod shell;
mod snapshot;
mod state;
mod stats;
mod store;
mod system;
mod ui;
mod update;
mod views;
mod watch;
mod world;

use app::{App, WIN_H, WIN_W};
use state::*;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};
use views::{Action, Tab};
use windows::core::{w, Result};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::DataExchange::AddClipboardFormatListener;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::{IDropTarget, OleInitialize, RegisterDragDrop, RevokeDragDrop};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Window messages become plain events, handled outside the window procedure.
enum Ev {
    Move,
    Down,
    Up,
    Right,
    Wheel(f32),
    Char(char),
    Clip,
    Mute,
    Layout,
    Blur,
    Wake,
    /// Another app asks for the controls.
    Show,
    /// Another app switches desktops: how to look, and for how many milliseconds.
    Slit(usize, u64),
    Drag(shell::Drop),
    #[cfg(debug_assertions)]
    Report,
}

#[cfg(debug_assertions)]
const TEST_POINTER: u32 = WM_APP + 1;
#[cfg(debug_assertions)]
const TEST_REPORT: u32 = WM_APP + 2;
#[cfg(debug_assertions)]
thread_local!(static TEST: Cell<Option<POINT>> = const { Cell::new(None) });

thread_local! {
    static EVENTS: RefCell<Vec<Ev>> = const { RefCell::new(vec![]) };
    static HAND: Cell<bool> = const { Cell::new(false) };
    static STEP: Cell<Option<*mut dyn FnMut()>> = const { Cell::new(None) };
}
fn push(e: Ev) {
    EVENTS.with(|q| q.borrow_mut().push(e));
}

/// Sent by the user's other apps, such as the MacDock top bar, to open the controls. Answered with 1.
fn show_message() -> u32 {
    static ID: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *ID.get_or_init(|| unsafe { RegisterWindowMessageW(w!("DynamicNotch.ShowControls")) })
}

/// Sent by the user's other apps while they switch desktops: 1 to be a slit, 2 to be the closed notch, 0 to decide
/// for itself again. The second number says for how many milliseconds, so a lost message cannot leave it stuck.
fn slit_message() -> u32 {
    static ID: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *ID.get_or_init(|| unsafe { RegisterWindowMessageW(w!("DynamicNotch.Slit")) })
}

extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => push(Ev::Move),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            unsafe { SetCapture(h) };
            push(Ev::Down);
        }
        WM_LBUTTONUP => {
            let _ = unsafe { ReleaseCapture() };
            push(Ev::Up);
        }
        WM_RBUTTONUP => push(Ev::Right),
        WM_MOUSEWHEEL => push(Ev::Wheel((wp.0 >> 16) as i16 as f32 / 120.0)),
        WM_MOUSEHWHEEL => push(Ev::Wheel(-((wp.0 >> 16) as i16 as f32) / 120.0)),
        WM_CHAR => {
            // Characters outside the basic plane arrive as two halves.
            thread_local!(static HIGH: Cell<u16> = const { Cell::new(0) });
            let u = wp.0 as u16;
            if (0xD800..0xDC00).contains(&u) {
                HIGH.set(u);
            } else if (0xDC00..0xE000).contains(&u) {
                if let Some(Ok(c)) = char::decode_utf16([HIGH.get(), u]).next() {
                    push(Ev::Char(c));
                }
            } else if let Some(c) = char::from_u32(u as u32) {
                push(Ev::Char(c));
            }
        }
        // Only while something is dragged out: Windows runs the show then, and the notch still has to move.
        WM_TIMER => {
            if let Some(f) = STEP.take() {
                unsafe { (*f)() };
                STEP.set(Some(f));
            }
        }
        WM_CLIPBOARDUPDATE => push(Ev::Clip),
        WM_HOTKEY => push(Ev::Mute),
        WM_DISPLAYCHANGE | WM_DPICHANGED => push(Ev::Layout),
        WM_ACTIVATE if wp.0 as u16 == 0 => push(Ev::Blur),
        WM_APP => push(Ev::Wake),
        // Debug builds accept a pretend pointer, so tests need not move the real mouse.
        #[cfg(debug_assertions)]
        TEST_POINTER => {
            TEST.set(Some(POINT { x: wp.0 as i32, y: lp.0 as i32 }));
            push(Ev::Move);
        }
        #[cfg(debug_assertions)]
        TEST_REPORT => push(Ev::Report),
        WM_SETCURSOR => {
            unsafe { SetCursor(LoadCursorW(None, if HAND.get() { IDC_HAND } else { IDC_ARROW }).ok()) };
            return LRESULT(1);
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
        }
        _ if m == show_message() => {
            push(Ev::Show);
            return LRESULT(1);
        }
        _ if m == slit_message() => {
            push(Ev::Slit(wp.0, lp.0.clamp(0, 5000) as u64));
            return LRESULT(1);
        }
        _ => return unsafe { DefWindowProcW(h, m, wp, lp) },
    }
    LRESULT(0)
}

/// Position and size of the window for the main screen: x, y, width, height, scale.
fn place(size: usize) -> (i32, i32, i32, i32, f32) {
    unsafe {
        let mon = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(mon, &mut mi);
        let (mut dx, mut dy) = (96, 96);
        let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let b = mi.rcMonitor;
        let mut z = dx as f32 / 96.0 * [0.54, 0.62, 0.72, 0.47, 0.84][size.min(4)];
        z = z.min((b.right - b.left) as f32 / WIN_W);
        let (w, h) = ((WIN_W * z).ceil() as i32, (WIN_H * z).ceil() as i32);
        (b.left + (b.right - b.left - w) / 2, b.top, w, h, z)
    }
}

/// How many refreshes of the screen each frame stays, for the `fps` setting.
fn pace(fps: usize, battery: bool, period: f32) -> u32 {
    let most = match fps {
        1 if battery => 60.0,
        2 => 60.0,
        3 => 30.0,
        _ => return 1,
    };
    (1.0 / (period * most)).round().max(1.0) as u32
}

/// Lets the mouse through to whatever is under the window, or takes it again.
fn pass(hwnd: HWND, on: bool) {
    unsafe {
        let was = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let bits = (WS_EX_TRANSPARENT | WS_EX_LAYERED).0 as isize;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, if on { was | bits } else { was & !bits });
        if on {
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
        }
    }
}

/// How long mouse and keyboard must rest before the notch may restart for an update.
const AWAY: Duration = Duration::from_secs(if cfg!(debug_assertions) { 2 } else { 120 });
/// How long nobody has touched them.
fn unused() -> Duration {
    let mut l = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    let ok = unsafe { GetLastInputInfo(&mut l) }.as_bool();
    Duration::from_millis(if ok { unsafe { windows::Win32::System::SystemInformation::GetTickCount() }.wrapping_sub(l.dwTime) as u64 } else { 0 })
}

/// Asks Windows to run this thread promptly and at full speed. Background apps are otherwise
/// moved to slow cores, which shows up as stutter.
fn prefer_smooth() {
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        let s = PROCESS_POWER_THROTTLING_STATE { Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION, ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED, StateMask: 0 };
        let _ = SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, &s as *const _ as _, size_of_val(&s) as u32);
    }
}

/// In how many seconds the next picture of a calm scene is due: whole refreshes after the start of this one.
fn again(calm: f32, every: f32, period: f32, began: Instant) -> f32 {
    ((calm / period).round().max(every) * period - began.elapsed().as_secs_f32()).max(0.001)
}

/// How far to advance motion for a frame that took `gap` seconds to arrive.
/// Screens show frames at even steps, so motion advances in even steps too.
fn step(gap: f32, period: f32, was_moving: bool) -> f32 {
    if !was_moving {
        // The wait before an animation is not part of it.
        return period;
    }
    let n = (gap / period).round().max(1.0);
    let even = n * period;
    if (gap - even).abs() < period * 0.3 || gap < period { even } else { gap }.min(0.05)
}

fn main() -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        OleInitialize(None)?;
    }
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "--snapshot") {
        return snapshot::run(&PathBuf::from(args.get(2).cloned().unwrap_or("snapshots".into())), args.get(3).and_then(|z| z.parse().ok()).unwrap_or(1.0));
    }
    if args.get(1).is_some_and(|a| a == "--fans") {
        let of = |i: usize| args.get(i).map_or("", |s| s.as_str());
        std::process::exit(!fans::switch_here(of(2), of(3)) as i32);
    }
    if args.get(1).is_some_and(|a| a == "--camera") {
        let on = args.get(2).is_some_and(|a| a == "on");
        let ok = camera::switch_here(on);
        if !ok {
            install::alert(if on { "Windows could not switch the camera on. Restarting the PC may help." } else { "Windows could not switch the camera off. Close the apps that use it and try again." });
        }
        std::process::exit(!ok as i32);
    }
    let exe = std::env::current_exe().unwrap_or_default();
    let has = |s: &str| args.iter().any(|a| a == s);
    let silent = has("--silent");
    match install::job(&exe, args.get(1).map(|a| a.as_str())) {
        install::Job::Install => return Ok(install::install(silent, has("--update"))),
        install::Job::Remove => return Ok(install::remove(silent)),
        install::Job::Run => {}
    }
    let _one = unsafe { CreateMutexW(None, true, w!("DynamicIslandSingleInstance"))? };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return Ok(());
    }
    // Without this, a PC that cannot show the island would show nothing at all.
    run().inspect_err(|e| install::alert(&format!("Dynamic Notch could not start.\n\n{}", e.message())))
}

fn run() -> Result<()> {
    prefer_smooth();
    let cfg = store::load(&store::file());
    let (mut x, mut y, mut ww, mut wh, mut z) = place(cfg.size);
    let hwnd = unsafe {
        let inst = GetModuleHandleW(None)?.into();
        let class = w!("DynamicIsland");
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class, ..Default::default() });
        CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class, w!("Dynamic Notch"), WS_POPUP, x, y, ww, wh, None, None, Some(inst), None)?
    };
    let hub = Hub::new();
    hub.hwnd.store(hwnd.0 as isize, std::sync::atomic::Ordering::Relaxed);
    let (media, r1) = channel();
    let (audio, r2) = channel();
    let (sys, r3) = channel();
    let (bright, r8) = channel();
    let (night, r9) = channel();
    let (near, r10) = channel();
    let (ask, r4) = channel();
    let (thumb, r5) = channel();
    let (chore, r6) = channel();
    let (clip, r7) = channel();
    let (update, r11) = channel();
    let (notify, r12) = channel();
    let (fans, r14) = channel();
    let (lan, r15) = channel();
    // The names show up in debuggers and profilers.
    let go = |name: &str, f: Box<dyn FnOnce(std::sync::Arc<Hub>) + Send>| {
        let h = hub.clone();
        let _ = std::thread::Builder::new().name(name.into()).spawn(move || f(h));
    };
    go("media", Box::new(|h| media::run(h, r1)));
    go("audio", {
        let t = audio.clone();
        Box::new(|h| audio::run(h, t, r2))
    });
    let b = bright.clone();
    go("system", Box::new(move |h| system::run(h, r3, b)));
    go("bright", {
        let t = bright.clone();
        Box::new(|h| bright::run(h, t, r8))
    });
    go("night", Box::new(|_| night::run(r9)));
    go("near", Box::new(|h| near::run(h, r10)));
    go("net", Box::new(|h| net::run(h, r4)));
    go("thumbs", Box::new(|h| shell::thumbs(h, r5)));
    go("update", Box::new(|h| update::run(h, r11)));
    go("notify", Box::new(|h| notify::run(h, r12)));
    go("chats", Box::new(chats::run));
    go("osd", Box::new(osd::run));
    go("battery", Box::new(|h| battery::run(h)));
    go("lan", Box::new(|h| lan::run(h, r15)));
    go("fans", Box::new(|h| fans::run(h, r14)));
    let _ = (update.send(update::Ask::Auto(cfg.auto_update)), notify.send(notify::Say::Start(cfg.notices, cfg.banners)));
    if std::env::args().any(|a| a == "--updated") {
        let n = notify::Notice { face: notify::Face::Own, title: "Dynamic Notch is up to date".into(), text: if views::asks(&cfg) { "New: chat messages in the notch. Click to set it up.".into() } else { format!("Now version {}", env!("CARGO_PKG_VERSION")) }, open: None, at: Instant::now() };
        notify::tell(&hub, n);
    }
    go("stats", Box::new(stats::run));
    rings::choose(&hub, cfg.rings());
    go("windows", Box::new(watch::windows));
    go("agents", Box::new(agents::run));
    go("obs", Box::new(obs::run));
    go("chores", Box::new(|h| watch::chores(h, r6)));
    let kept = cfg.keep_clips;
    go("clips", Box::new(move |h| watch::clips(h, r7, kept)));
    go("zones", Box::new(|_| {
        views::zones();
    }));
    if !cfg.city.is_empty() {
        let _ = ask.send(Ask::City(cfg.city.clone()));
    }
    let cmd = Cmds { media, audio, sys, bright, night, near, ask, thumb, chore, update, notify, fans, lan };
    if cfg.night || cfg.mono {
        let _ = cmd.night.send(night::Look { night: cfg.night, warmth: cfg.warmth, mono: cfg.mono, dim: 0.0, slow: false });
    }
    let mut saved = cfg.clone();
    let mut app = App::new(gfx::Gfx::new(Some(hwnd), ww as u32, wh as u32, z)?, hub.clone(), cmd, cfg);
    app.view.autostart = shell::autostart();
    log::init(app.cfg.log, app.cfg.send);
    shell::tidy_pictures(Duration::from_secs(3600));
    let (mut slow, mut worst, mut shown) = (0i64, 0f32, false);
    unsafe {
        let _ = AddClipboardFormatListener(hwnd);
        // Fails when another app owns the shortcut; the Calls tab still works.
        let _ = RegisterHotKey(Some(hwnd), 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'M' as u32);
        let t: IDropTarget = shell::Target { send: Box::new(|d| push(Ev::Drag(d))) }.into();
        let _ = RegisterDragDrop(hwnd, &t);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }

    let t0 = Instant::now();
    let mut last = Instant::now();
    let mut dirty = true;
    let mut region = (0, 0, 0, 0);
    // Where the tabs of a browser are looked for now.
    let mut strip = None;
    // Whether other computers can send files here, and whether they are looked for now.
    let (mut share, mut looking) = (false, false);
    let mut hover: Option<Instant> = None;
    let mut away: Option<Instant> = None;
    let mut dropping = false;
    let mut hold = Instant::now();
    // A newcomer has yet to learn that it opens, so the first time it does so by itself.
    // When another app opened the controls. The mouse still has to get here, so they wait for it.
    let mut called: Option<Instant> = None;
    // Another app decides for a moment whether this is a slit.
    let mut told: Option<(bool, Instant)> = None;
    let mut greet = (!app.cfg.welcomed).then(Instant::now);
    let mut hidden = false;
    let mut checked = Instant::now();
    let mut drawn = Instant::now();
    let mut back: Option<HWND> = None;
    let mut typing = false;
    let mut changed: Option<Instant> = None;
    // When the island last did something worth keeping memory ready for; none once that has been given back.
    let mut used = Some(Instant::now());
    // Starting up leaves plenty behind, so the first time comes soon. Later it waits until the island is
    // really left alone, because the next opening then drops a few frames.
    let mut rest = Duration::from_secs(20);
    #[cfg(debug_assertions)]
    let mut perf = perf::Perf::default();
    let scene = unsafe { CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0) }?;
    let mut moved = false;
    // Whole frames drawn since anything but the scene changed. The screen cycles through three buffers.
    let mut same = 0;
    // When the update was last told that now is a good time.
    let mut offered: Option<Instant> = None;
    // Folders the phone page has as ZIP files already.
    let mut zipped: Vec<PathBuf> = vec![];
    // Windows' snipping bar is asked for once the notch has closed: it freezes the screen as it is then.
    let mut snip: Option<(Instant, VIRTUAL_KEY)> = None;
    loop {
        app.ui.g.every = if moved { pace(app.cfg.fps, hub.lock().sys.battery.is_some_and(|b| !b.1), app.ui.g.period) } else { 1 };
        // Wait for something to do.
        let mut tick = false;
        if !dirty && !app.ui.moving && app.ui.live.is_none() {
            let ms = if hover.is_some() || app.open { 16 } else { 500 };
            let ms = told.map_or(ms, |t| ms.min(t.1.saturating_duration_since(Instant::now()).as_millis() as u32 + 1));
            let ms = if snip.is_some() { 16 } else { ms };
            let ms = app.view.wake.map_or(ms, |t| ms.min(t.saturating_duration_since(Instant::now()).as_millis() as u32 + 1));
            // A slow background scene draws on its own timer; anything else still wakes us at once.
            if app.ui.calm > 0.0 && !hidden {
                let hit = unsafe { MsgWaitForMultipleObjectsEx(Some(&[scene]), ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE) };
                tick = hit == WAIT_OBJECT_0;
            } else {
                unsafe { MsgWaitForMultipleObjectsEx(None, ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE) };
            }
        } else if !hidden {
            app.ui.g.wait();
        }
        if app.view.wake.is_some_and(|t| t <= Instant::now()) {
            app.view.wake = None;
            dirty = true;
        }
        if let Some((t, k)) = snip {
            let since = t.elapsed();
            if since > Duration::from_millis(150) && app.shut() || since > Duration::from_millis(700) {
                snip = None;
                shell::keys(&[VK_LWIN, VK_SHIFT, k]);
            }
        }
        #[cfg(debug_assertions)]
        perf.mark("screen wait");
        let mut m = MSG::default();
        while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
            if m.message == WM_QUIT {
                night::restore();
                osd::restore();
                rings::give_back();
                let _ = store::save(&store::file(), &app.cfg);
                log::end();
                if app.cfg.keep_clips && app.view.clips_at.is_some() {
                    keep::save(&keep::dir(), &app.view.clips);
                }
                return Ok(());
            }
            unsafe {
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        #[cfg(debug_assertions)]
        perf.mark("messages");
        // Mouse position comes from the system, so it is right even outside the window.
        let mut p = POINT::default();
        let _ = unsafe { GetCursorPos(&mut p) };
        #[cfg(debug_assertions)]
        if let Some(t) = TEST.get() {
            p = t;
        }
        (app.ui.inp.x, app.ui.inp.y) = ((p.x - x) as f32 / z, (p.y - y) as f32 / z);
        let inside = app.over(app.ui.inp.x, app.ui.inp.y);

        app.ui.inp.pressed = false;
        app.ui.inp.released = false;
        app.ui.inp.right = false;
        app.ui.inp.wheel = 0.0;
        for e in EVENTS.with(|q| std::mem::take(&mut *q.borrow_mut())) {
            // While one part moves, its next frame also notices the mouse; anything it starts then redraws all.
            dirty |= !(matches!(e, Ev::Move) && app.ui.live.is_some() && !app.ui.inp.down);
            match e {
                Ev::Move => {
                    if !app.open && hover.is_none() && inside && !app.noting() {
                        hover = Some(Instant::now());
                    }
                }
                Ev::Down => {
                    app.ui.inp.pressed = true;
                    app.ui.inp.down = true;
                    if !app.open {
                        app.ui.inp.pressed = false;
                        // A message opens its app; anything else opens the notch.
                        match app.noting().then(|| app.end_note()).flatten() {
                            Some(go) => {
                                let _ = app.cmd.chore.send(match go {
                                    notify::Go::Link(s) => watch::Chore::Open(s),
                                    notify::Go::Agent(k, pid) => watch::Chore::Show(k, pid),
                                });
                            }
                            None => app.visit(),
                        }
                    }
                }
                Ev::Up => {
                    app.ui.inp.released = true;
                    app.ui.inp.down = false;
                }
                Ev::Right if app.noting() => {
                    app.end_note();
                }
                Ev::Right => app.ui.inp.right = true,
                Ev::Wheel(d) => app.ui.inp.wheel += d,
                Ev::Char('\u{16}') => {
                    let t = clipboard::text(hwnd).unwrap_or_default();
                    app.ui.typed.extend(t.chars().filter(|c| !c.is_control()));
                }
                Ev::Char(c) => app.ui.typed.push(c),
                Ev::Clip => {
                    let _ = clip.send(());
                }
                Ev::Mute => {
                    let _ = app.cmd.audio.send(AudioCmd::ToggleMic);
                }
                Ev::Layout => {
                    (x, y, ww, wh, z) = place(app.cfg.size);
                    let _ = unsafe { SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, ww, wh, SWP_NOACTIVATE) };
                    app.ui.g.resize(ww as u32, wh as u32, z);
                    region = (0, 0, 0, 0);
                }
                Ev::Blur => app.ui.focus = None,
                Ev::Wake => {}
                Ev::Slit(how, ms) => {
                    told = (how == 1 || how == 2).then(|| (how == 1, Instant::now() + Duration::from_millis(ms)));
                    if how == 1 && app.open && !dropping {
                        app.set_open(false);
                    }
                }
                Ev::Show if hidden => {}
                Ev::Show if app.open && app.view.tab == Tab::Controls && !app.view.settings => {
                    called = None;
                    app.set_open(false);
                }
                Ev::Show => {
                    app.set_open(true);
                    app.view.settings = false;
                    app.view.tab = Tab::Controls;
                    called = Some(Instant::now());
                }
                #[cfg(debug_assertions)]
                Ev::Report => perf.report(1000.0 / 165.0),
                Ev::Drag(d) => match d {
                    shell::Drop::Over => {
                        dropping = true;
                        app.view.tab = Tab::Shelf;
                        app.view.phone = false;
                        app.view.browse.open = false;
                        app.set_open(true);
                    }
                    shell::Drop::Left => dropping = false,
                    shell::Drop::Files(v) => {
                        dropping = false;
                        add_to_shelf(&mut app, v);
                    }
                },
            }
        }
        let (picked, copied, gone, old) = {
            let mut s = hub.lock();
            (std::mem::take(&mut s.picked), std::mem::take(&mut s.copied), std::mem::take(&mut s.gone), std::mem::take(&mut s.old_clips))
        };
        if !old.is_empty() {
            clipboard::restore(&mut app.view.clips, old);
        }
        for k in copied {
            clipboard::add(&mut app.view.clips, k);
            app.view.clips_at = Some(Instant::now());
        }
        if app.view.clips_at.is_some_and(|t| t.elapsed() > Duration::from_secs(1)) {
            app.view.clips_at = None;
            let _ = app.cmd.chore.send(watch::Chore::Clips(app.cfg.keep_clips.then(|| app.view.clips.clone())));
        }
        app.cfg.shelf.retain(|p| !gone.contains(p));
        told = told.filter(|t| t.1 > Instant::now());
        let slit = told.map_or(hub.maximized.load(Relaxed), |t| t.0);
        let browser = hub.browser.load(Relaxed);
        let clear = hub.clear.load(Relaxed);
        if (slit, browser, clear) != (app.slit, app.browser, app.clear) {
            (app.slit, app.browser, app.clear) = (slit, browser, clear);
            dirty = true;
        }
        for (why, v) in picked {
            match why {
                Pick::Got => add_to_shelf(&mut app, v),
                Pick::Phone => {
                    let (dirs, files): (Vec<_>, Vec<_>) = v.into_iter().partition(|f| f.is_dir());
                    zipped.extend(dirs);
                    share_files(&mut app, &hub, files);
                    app.view.tab = Tab::Shelf;
                    if !hidden {
                        app.set_open(true);
                        hold = Instant::now() + Duration::from_millis(1800);
                    }
                    dirty = true;
                }
                Pick::Shelf => {
                    add_to_shelf(&mut app, v);
                    // Shows for a moment that the files arrived.
                    if !hidden {
                        // They are at the end of the row.
                        app.ui.scroll.entry("shelf").or_insert((0.0, 0.0)).1 = f32::MAX;
                        app.view.tab = Tab::Shelf;
                        app.set_open(true);
                        hold = Instant::now() + Duration::from_millis(1800);
                        dirty = true;
                    }
                }
                Pick::App => app.cfg.apps.extend(v.into_iter().take(6usize.saturating_sub(app.cfg.apps.len()))),
                Pick::SaveTo => {
                    if let Some(d) = v.into_iter().next() {
                        shell::copy_into(app.cfg.shelf.clone(), d);
                    }
                }
            }
        }

        // Open after a rest on the notch, close shortly after leaving.
        if let Some(t) = hover {
            if !inside {
                hover = None;
            } else if t.elapsed() > Duration::from_millis(app.cfg.look.open_after as u64) {
                hover = None;
                app.visit();
                hold = Instant::now();
                dirty = true;
            }
        }
        if let Some(t) = greet {
            if app.cfg.welcomed || (app.open && inside) || t.elapsed() > Duration::from_secs(30) {
                greet = None;
            } else if !app.open && !hidden && t.elapsed() > Duration::from_millis(1200) {
                app.visit();
                dirty = true;
            }
        }
        if app.open {
            let pairing = app.view.near == Some(near::Radio::Bluetooth) && {
                let n = &hub.lock().near;
                n.pin.is_some() || n.busy.as_ref().is_some_and(|b| n.list.iter().any(|f| f.id == *b && !f.known))
            };
            let busy = pairing || app.view.offered.is_some_and(|t| t.elapsed() < Duration::from_secs(20) && hub.lock().lan.offer.is_some()) || dropping || app.ui.dragging() || typing || (app.view.phone && app.view.share.as_ref().is_some_and(|s| s.waiting())) || app.view.timer_rang.is_some_and(|t| app.ui.now - t < 12.0) || (app.view.reminded.is_some_and(|t| t.elapsed() < Duration::from_secs(15)) && app.cfg.reminders.iter().any(|r| r.due <= remind::now()));
            if inside || called.is_some_and(|t| t.elapsed() > Duration::from_secs(6)) {
                called = None;
            }
            if inside || busy || greet.is_some() || called.is_some() {
                away = None;
            } else {
                let t = *away.get_or_insert_with(Instant::now);
                if t.elapsed() > Duration::from_millis(app.cfg.look.close_after as u64) && hold.elapsed() > Duration::from_millis(500) {
                    app.set_open(false);
                    away = None;
                    dirty = true;
                }
            }
        } else {
            away = None;
        }
        hub.levels.store(app.cfg.knob_note, Relaxed);
        if share != app.cfg.lan {
            share = app.cfg.lan;
            let _ = app.cmd.lan.send(lan::Ask::On(share));
            looking = false;
        }
        let look = share && app.open && app.view.lan && app.view.tab == views::Tab::Shelf;
        if look != looking {
            looking = look;
            let _ = app.cmd.lan.send(lan::Ask::Look(look));
        }
        app.offered(hidden);
        let news = app.cfg.agent_note && !app.cfg.quiet;
        if hub.agent_news.swap(news, Relaxed) != news {
            hub.turned();
        }
        let f = hub.fullscreen.load(Relaxed) || hub.snipping.load(Relaxed);
        if f != hidden {
            hidden = f;
            app.set_open(false);
            // Listening to a film for bars that nobody sees would only cost power. Drawing asks for it again.
            if f && hub.quiet() {
                let _ = app.cmd.audio.send(AudioCmd::Look);
            }
            unsafe {
                let _ = ShowWindow(hwnd, if f { SW_HIDE } else { SW_SHOWNOACTIVATE });
            }
        }
        if checked.elapsed() > Duration::from_millis(900) && !app.ui.moving {
            checked = Instant::now();
            if !hidden && app.ui.live.is_none() {
                // Stay above other always-on-top windows.
                unsafe {
                    let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                }
            }
            app.remind(hidden);
            let calm = !hidden && app.idle() && unused() > AWAY;
            hub.calm.store(calm, Relaxed);
            if calm && app.cfg.auto_update && offered.is_none_or(|t| t.elapsed() > Duration::from_secs(600)) && matches!(hub.lock().update, update::State::Ready(_)) {
                offered = Some(Instant::now());
                let _ = app.cmd.update.send(update::Ask::Quietly);
            }
            // Not in the middle of a game or a film.
            if !hidden {
                app.schedule();
            }
            // Nothing on a bare slit changes by the second, so it is drawn again only now and then.
            if !app.bare() || drawn.elapsed() > Duration::from_secs(5) {
                dirty = true;
            }
        }
        if app.open || app.ui.moving {
            used = Some(Instant::now());
            hub.calm.store(false, Relaxed);
        } else if used.is_some_and(|t| t.elapsed() > rest) {
            (used, rest) = (None, Duration::from_secs(120));
            app.ui.g.trim();
            shell::give_back();
            dirty = true;
        }
        if hidden {
            dirty = false;
            app.ui.moving = false;
            app.ui.live = None;
            app.ui.inp.down = false;
            std::thread::sleep(Duration::from_millis(30));
            continue;
        }
        if app.view.share.as_ref().is_some_and(|s| s.over()) {
            app.view.share = None;
            app.view.phone = false;
            dirty = true;
        }
        if !dirty && !app.ui.moving && app.ui.live.is_none() && !tick {
            continue;
        }
        if dirty || app.ui.moving {
            same = 0;
        }
        let still = same >= 3 && !app.ui.g.lost;
        let how = match (app.ui.live, app.view.gap) {
            (Some(p), _) if still => gfx::Frame::Part(p),
            (None, Some((_, p))) if still => gfx::Frame::Over(p),
            _ => gfx::Frame::Whole,
        };

        // Only a film moves: its next picture is a frame of its own, and nothing else is looked at.
        if let gfx::Frame::Over(_) = how {
            let at = Instant::now();
            app.ui.now = t0.elapsed().as_secs_f64();
            if app.ui.g.film_again(app.ui.now, false) {
                let every = pace(app.cfg.fps, hub.lock().sys.battery.is_some_and(|b| !b.1), app.ui.g.period) as f32;
                let due = -((again(app.ui.calm, every, app.ui.g.period, at) * 1e7) as i64);
                let _ = unsafe { SetWaitableTimer(scene, &due, 0, None, None, false) };
                (last, drawn, moved) = (at, at, false);
                continue;
            }
        }
        let dt = last.elapsed().as_secs_f32();
        last = Instant::now();
        if moved && dt > 0.05 {
            (slow, worst) = (slow + 1, worst.max(dt));
        }
        if shown && !app.open && slow > 0 {
            log::count("slow frames", slow);
            log::count("slowest frame, ms", (worst * 1000.0) as i64);
            (slow, worst) = (0, 0.0);
        }
        shown = app.open;
        app.ui.dt = step(dt, app.ui.g.period, moved);
        app.ui.beat += app.ui.dt;
        app.ui.now = t0.elapsed().as_secs_f64();
        #[cfg(debug_assertions)]
        perf.mark("chores");
        if app.ui.g.begin(how).is_err() {
            // The graphics driver is restarting: try again shortly.
            std::thread::sleep(Duration::from_millis(250));
            dirty = true;
            continue;
        }
        #[cfg(debug_assertions)]
        perf.mark("begin");
        let acts = match how {
            gfx::Frame::Over(_) => {
                app.draw_scene();
                vec![]
            }
            _ => {
                let was = app.ui.live;
                let acts = app.draw();
                // A different area needs whole frames again before it can be drawn alone.
                same = if app.ui.live == was { same + 1 } else { 0 };
                acts
            }
        };
        #[cfg(debug_assertions)]
        perf.mark("draw");
        let moving = app.ui.moving || app.ui.live.is_some();
        moved = moving;
        if app.ui.calm > 0.0 && !moving {
            let every = pace(app.cfg.fps, hub.lock().sys.battery.is_some_and(|b| !b.1), app.ui.g.period) as f32;
            let due = -((again(app.ui.calm, every, app.ui.g.period, last) * 1e7) as i64);
            let _ = unsafe { SetWaitableTimer(scene, &due, 0, None, None, false) };
        }
        #[cfg(debug_assertions)]
        let work = last.elapsed();
        app.ui.g.end(moving);
        #[cfg(debug_assertions)]
        perf.frame(work, moving, app.ui.g.shown());
        dirty = false;
        drawn = Instant::now();
        HAND.set((app.ui.hand && app.open) || app.noting());

        let look = app.strip().map(|s| [x + (s.x * z) as i32, y + (s.y * z) as i32, (s.w * z) as i32, (s.h * z) as i32]);
        if look != strip {
            strip = look;
            *hub.strip.lock().unwrap_or_else(|e| e.into_inner()) = look;
        }
        let a = app.area;
        let rg = ((a.x * z).floor() as i32, (a.y * z).floor() as i32, ((a.x + a.w) * z).ceil() as i32, ((a.y + a.h) * z).ceil() as i32);
        if rg != region {
            region = rg;
            // Windows owns the region afterwards. Clicks outside it reach whatever is behind.
            unsafe { SetWindowRgn(hwnd, Some(CreateRectRgn(rg.0, rg.1, rg.2, rg.3)), false) };
        }
        // Typing needs keyboard focus; give it back afterwards.
        let want = app.ui.focus.is_some();
        if want != typing {
            typing = want;
            unsafe {
                if want {
                    back = Some(GetForegroundWindow()).filter(|h| *h != hwnd);
                    let _ = SetForegroundWindow(hwnd);
                    let _ = SetFocus(Some(hwnd));
                } else if let Some(h) = back.take().filter(|_| GetForegroundWindow() == hwnd) {
                    let _ = SetForegroundWindow(h);
                }
            }
        }
        for act in acts {
            dirty = true;
            match act {
                Action::Drag(_) | Action::DragPicture(_) => {
                    let files = match act {
                        Action::Drag(v) => v,
                        Action::DragPicture(d) => shell::picture_file(&d).into_iter().collect(),
                        _ => vec![],
                    };
                    log::used("dragged out");
                    let (mut out, mut at) = (false, Instant::now());
                    let mut step = || {
                        let mut p = POINT::default();
                        let _ = unsafe { GetCursorPos(&mut p) };
                        if !out && !app.over((p.x - x) as f32 / z, (p.y - y) as f32 / z) {
                            // Out of the way, so that the whole page can take the file.
                            out = true;
                            app.set_open(false);
                            pass(hwnd, true);
                        } else if !out || !app.ui.moving {
                            at = Instant::now();
                            return;
                        }
                        app.ui.inp = ui::Input { x: -9999.0, y: -9999.0, ..Default::default() };
                        app.ui.dt = at.elapsed().as_secs_f32().clamp(0.001, 0.05);
                        at = Instant::now();
                        app.ui.now = t0.elapsed().as_secs_f64();
                        app.ui.g.every = 1;
                        if app.ui.g.begin(gfx::Frame::Whole).is_ok() {
                            app.draw();
                            app.ui.g.end(true);
                        }
                    };
                    let f: *mut dyn FnMut() = unsafe { std::mem::transmute(&mut step as &mut dyn FnMut()) };
                    STEP.set(Some(f));
                    unsafe {
                        let _ = ReleaseCapture();
                        SetTimer(Some(hwnd), 1, USER_TIMER_MINIMUM, None);
                    }
                    shell::drag_out(hwnd, &files);
                    unsafe {
                        let _ = KillTimer(Some(hwnd), 1);
                    }
                    STEP.set(None);
                    if out {
                        pass(hwnd, false);
                    }
                    // The notch saw its own file pass over it.
                    EVENTS.with(|q| q.borrow_mut().retain(|e| !matches!(e, Ev::Drag(_))));
                    app.ui.inp.down = false;
                    app.ui.inp.released = true;
                    app.ui.end_frame();
                    dropping = false;
                    hold = Instant::now();
                }
                Action::Share(files) => {
                    log::used("shared with a phone");
                    if app.view.share.is_none() {
                        zipped.clear();
                    }
                    let files: Vec<_> = files.into_iter().filter(|f| !zipped.contains(f)).collect();
                    if files.iter().any(|f| f.is_dir()) {
                        pack::for_phone(hub.clone(), files);
                    } else {
                        share_files(&mut app, &hub, files);
                    }
                }
                Action::Log(keep, send) => {
                    log::allow(keep, send);
                    dirty = true;
                }
                Action::ShowLog => log::show(),
                Action::Zip(v) => {
                    log::used("shelf zip");
                    pack::start(hub.clone(), v);
                }
                Action::Pick(w) => shell::pick(hub.clone(), w),
                Action::Open(s) => {
                    let _ = app.cmd.chore.send(watch::Chore::Open(s));
                }
                Action::Screenshot => {
                    app.set_open(false);
                    unsafe {
                        let _ = ShowWindow(hwnd, SW_HIDE);
                    }
                    std::thread::sleep(Duration::from_millis(140));
                    shell::keys(&[VK_LWIN, VK_SNAPSHOT]);
                    std::thread::sleep(Duration::from_millis(700));
                    unsafe {
                        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    }
                }
                Action::Snip => {
                    app.set_open(false);
                    snip = Some((Instant::now(), VK_S));
                }
                Action::Record => {
                    app.set_open(false);
                    snip = Some((Instant::now(), VK_R));
                }
                Action::Copy(k) => clipboard::write(hwnd, &k),
                Action::Layout => push(Ev::Layout),
                Action::Autostart(on) => shell::set_autostart(on),
                Action::Collapse => app.set_open(false),
                Action::Quit => unsafe {
                    let _ = RevokeDragDrop(hwnd);
                    let _ = DestroyWindow(hwnd);
                },
            }
        }
        // Save a moment after the last change rather than on every keystroke.
        if app.cfg != saved {
            saved = app.cfg.clone();
            changed = Some(Instant::now());
            rings::choose(&hub, app.cfg.rings());
        }
        if changed.is_some_and(|t| t.elapsed() > Duration::from_millis(400)) {
            changed = None;
            let _ = app.cmd.chore.send(watch::Chore::Save(Box::new(app.cfg.clone())));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::step;
    const P: f32 = 1.0 / 165.0;
    /// A window like the notch lets the mouse through while it stays in sight, and takes it again.
    #[test]
    #[ignore]
    fn live_clicks_pass_through_and_the_picture_stays() {
        use super::*;
        unsafe {
            let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            extern "system" fn plain(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
                unsafe { DefWindowProcW(h, m, wp, lp) }
            }
            let class = w!("NotchPassTest");
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(plain), lpszClassName: class, ..Default::default() });
            let h = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class, w!("test"), WS_POPUP, 300, 300, 200, 100, None, None, None, None).unwrap();
            let mut g = gfx::Gfx::new(Some(h), 200, 100, 1.0).unwrap();
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            let mut look = |on: bool| {
                pass(h, on);
                for _ in 0..12 {
                    g.begin(gfx::Frame::Whole).unwrap();
                    g.rect(gfx::r(0.0, 0.0, 200.0, 100.0), 0.0, gfx::hex(0x3CC850));
                    g.end(true);
                    let mut m = MSG::default();
                    while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                        DispatchMessageW(&m);
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
                let dc = GetDC(None);
                let c = GetPixel(dc, 400, 350).0;
                ReleaseDC(None, dc);
                (WindowFromPoint(POINT { x: 400, y: 350 }) == h, c)
            };
            let all = [look(false), look(true), look(false)];
            DestroyWindow(h).unwrap();
            println!("{all:x?}");
            assert_eq!(all.map(|a| a.0), [true, false, true], "takes the mouse");
            assert_eq!([all[1].1, all[2].1], [all[0].1; 2], "the picture stays");
        }
    }
    #[test]
    fn slower_frames_are_whole_refreshes() {
        use super::pace;
        assert_eq!([0, 1, 2, 3].map(|f| pace(f, false, P)), [1, 1, 3, 6], "165 Hz");
        assert_eq!([0, 1, 2, 3].map(|f| pace(f, true, 1.0 / 60.0)), [1, 1, 1, 2], "60 Hz on battery");
        assert_eq!([1, 3].map(|f| pace(f, true, 1.0 / 144.0)), [2, 5]);
        for n in [3.0, 6.0] {
            assert_eq!(step(P * n * 1.02, P, true), P * n);
        }
    }
    #[test]
    fn motion_advances_in_whole_refreshes() {
        assert_eq!(step(0.480, P, false), P, "idle time never leaks into an animation");
        assert_eq!(step(P * 1.2, P, true), P);
        assert_eq!(step(P * 0.4, P, true), P);
        assert_eq!(step(P * 2.1, P, true), P * 2.0);
        assert_eq!(step(P * 2.45, P, true), P * 2.45, "a changed refresh rate is followed as is");
        assert_eq!(step(3.0, P, true), 0.05);
    }
}

/// Opens the phone page with these files, or adds them to the one that is open.
fn share_files(app: &mut App, hub: &std::sync::Arc<Hub>, files: Vec<PathBuf>) {
    match &app.view.share {
        Some(s) => s.add(files),
        None => {
            let h = hub.clone();
            let notify = move |got: Option<PathBuf>| {
                h.lock().picked.extend(got.map(|p| (Pick::Got, vec![p])));
                h.wake();
            };
            app.view.share = net::share(files, shell::downloads(), Box::new(notify));
        }
    }
    app.view.phone = app.view.share.is_some();
    app.view.lan = false;
    app.view.browse.open = false;
    app.view.share_failed = !app.view.phone;
}
fn add_to_shelf(app: &mut App, v: Vec<PathBuf>) {
    for p in v {
        if !app.cfg.shelf.contains(&p) {
            app.cfg.shelf.push(p);
        }
    }
}
