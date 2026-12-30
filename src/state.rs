//! What the worker threads know, shared with the UI thread.

use crate::gfx::{Col, Img};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Instant;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

#[derive(Clone)]
pub struct Media {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub pos: f64,
    pub at: Instant,
    pub len: f64,
    pub art: Option<Arc<Img>>,
    pub soft: Option<Arc<Img>>,
    pub accent: Col,
}
impl Media {
    pub fn now(&self) -> f64 {
        let p = if self.playing { self.pos + self.at.elapsed().as_secs_f64() } else { self.pos };
        p.clamp(0.0, self.len.max(0.0))
    }
}

#[derive(Default, Clone)]
pub struct Audio {
    pub volume: f32,
    pub muted: bool,
    pub mic_muted: bool,
    pub has_mic: bool,
    pub out_name: String,
    pub mic_name: String,
    pub out_level: f32,
    pub mic_level: f32,
    pub bands: [f32; 5],
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Access {
    #[default]
    Allowed,
    Blocked,
    InUse,
}

#[derive(Default, Clone, PartialEq)]
pub struct System {
    pub brightness: Option<f32>,
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    pub battery: Option<(u8, bool)>,
    /// 0 battery, 1 balanced, 2 performance.
    pub power: Option<usize>,
    /// Do Not Disturb; none where Windows lacks it.
    pub focus: Option<bool>,
    /// App using the microphone, and when it started (seconds since 1601).
    pub call: Option<(String, u64)>,
    pub mic: Access,
    /// None without a camera.
    pub camera: Option<Access>,
    /// App using the camera.
    pub camera_app: Option<String>,
}

#[derive(Default, Clone, PartialEq, Debug)]
pub struct Stats {
    pub cpu: Option<f32>,
    pub cpu_temp: Option<f32>,
    pub gpu: Option<f32>,
    pub gpu_temp: Option<f32>,
    pub ram: Option<f32>,
    pub argus: bool,
    /// Argus is installed, whether open or not.
    pub has_argus: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Weather {
    pub temp: f32,
    pub hi: f32,
    pub lo: f32,
    pub code: u32,
    pub day: bool,
    pub place: String,
    /// Two-letter code.
    pub country: String,
    /// The place's clock, in seconds ahead of UTC.
    pub offset: i64,
    /// Sunrise and sunset there, in minutes after midnight.
    pub sun: (i32, i32),
}

#[derive(Default)]
pub struct Shared {
    /// Networks and devices, while their list is open.
    pub near: crate::near::Nearby,
    pub media: Option<Media>,
    pub audio: Audio,
    pub sys: System,
    pub stats: Stats,
    pub weather: Option<Result<Weather, String>>,
    pub thumbs: HashMap<PathBuf, Option<Arc<Img>>>,
    /// Paths chosen in a file dialog: (purpose, paths).
    pub picked: Vec<(Pick, Vec<PathBuf>)>,
    /// New clipboard entries, oldest first.
    pub copied: Vec<crate::clipboard::Kind>,
    pub fest: crate::world::Festive,
    /// Clipboard history from before the restart.
    pub old_clips: Vec<crate::clipboard::Entry>,
    /// Shelf files found to be missing.
    pub gone: Vec<PathBuf>,
    pub agents: Vec<crate::agents::Agent>,
    pub lyrics: Option<crate::lyrics::Lyrics>,
    pub obs: crate::obs::Obs,
    pub update: crate::update::State,
    /// What the closed notch has yet to say.
    pub notices: std::collections::VecDeque<crate::notify::Notice>,
    /// Why no messages arrive although they are wanted.
    pub silent: Option<crate::notify::Why>,
    /// None where no way to set the fans was found.
    pub fans: Option<crate::fans::Fans>,
    pub pack: crate::pack::Pack,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pick {
    /// Files that came from the phone.
    Got,
    Shelf,
    App,
    SaveTo,
}

pub enum MediaCmd {
    Toggle,
    Next,
    Prev,
    Seek(f64),
}
pub enum AudioCmd {
    Volume(f32),
    ToggleMute,
    ToggleMic,
    TestSpeakers,
    /// Something is about to show: read everything now.
    Look,
}
pub enum SysCmd {
    Focus(bool),
    /// Open or close the camera to every app.
    Camera(bool),
    Wifi(bool),
    Bluetooth(bool),
    Power(usize),
}

/// Something to look up online.
pub enum Ask {
    City(String),
    Lyrics(crate::lyrics::Song),
}

#[derive(Clone)]
pub struct Cmds {
    pub media: Sender<MediaCmd>,
    pub audio: Sender<AudioCmd>,
    pub sys: Sender<SysCmd>,
    pub bright: Sender<crate::bright::Want>,
    /// Night light: on, and how warm. Then black and white.
    pub night: Sender<crate::night::Look>,
    pub near: Sender<crate::near::Ask>,
    pub ask: Sender<Ask>,
    pub thumb: Sender<PathBuf>,
    pub chore: Sender<crate::watch::Chore>,
    pub update: Sender<crate::update::Ask>,
    /// Which messages to show, as in the settings.
    pub notify: Sender<usize>,
    /// Whether to say so when a Bluetooth device connects.
    pub battery: Sender<bool>,
    /// A fan mode, by its place in the list.
    pub fans: Sender<usize>,
}

/// Which costly readings are on screen right now.
#[derive(Default)]
pub struct Wants {
    pub mic_level: AtomicBool,
    pub stats: AtomicBool,
    pub spectrum: AtomicBool,
    pub agents: AtomicBool,
}

pub struct Hub {
    pub shared: Mutex<Shared>,
    pub wants: Wants,
    pub hwnd: AtomicIsize,
    pub maximized: AtomicBool,
    pub fullscreen: AtomicBool,
    /// The window behind the notch is a web browser.
    pub browser: AtomicBool,
    /// The slit lets clicks through to that browser.
    pub ghost: AtomicBool,
    /// Nobody would notice if the notch were gone for a moment.
    pub calm: AtomicBool,
    /// Where the slit is on the screen: left, right and bottom.
    pub slit: [AtomicI32; 3],
    /// Counts the changes in `wants`, for workers that sleep until there is one.
    turns: Mutex<u32>,
    turn: Condvar,
}

impl Hub {
    pub fn new() -> Arc<Hub> {
        Arc::new(Hub { shared: Mutex::default(), wants: Wants::default(), hwnd: AtomicIsize::new(0), maximized: AtomicBool::new(false), fullscreen: AtomicBool::new(false), browser: AtomicBool::new(false), ghost: AtomicBool::new(false), calm: AtomicBool::new(false), slit: Default::default(), turns: Mutex::new(0), turn: Condvar::new() })
    }
    pub fn lock(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn on_slit(&self, x: i32, y: i32) -> bool {
        let [l, r, b] = [0, 1, 2].map(|i| self.slit[i].load(Ordering::Relaxed));
        (l..r).contains(&x) && y < b
    }
    /// Nothing is on screen: every costly reading stops.
    pub fn quiet(&self) -> bool {
        let w = &self.wants;
        let any = [&w.mic_level, &w.stats, &w.spectrum, &w.agents].into_iter().fold(false, |t, a| a.swap(false, Ordering::Relaxed) | t);
        if any {
            self.turned();
        }
        any
    }
    /// Tells sleeping workers that something else is wanted now.
    pub fn turned(&self) {
        *self.turns.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        self.turn.notify_all();
    }
    /// Sleeps for as long as `idle` holds, without waking the processor.
    pub fn rest(&self, idle: impl Fn() -> bool) {
        let g = self.turns.lock().unwrap_or_else(|e| e.into_inner());
        drop(self.turn.wait_while(g, |_| idle()));
    }
    /// Sleeps this long, or until `on` no longer holds.
    pub fn nap(&self, ms: u64, on: impl Fn() -> bool) {
        let g = self.turns.lock().unwrap_or_else(|e| e.into_inner());
        drop(self.turn.wait_timeout_while(g, std::time::Duration::from_millis(ms), |_| on()));
    }
    /// Asks the UI thread to draw again.
    pub fn wake(&self) {
        let h = self.hwnd.load(Ordering::Relaxed);
        if h != 0 {
            unsafe {
                let _ = PostMessageW(Some(HWND(h as _)), WM_APP, WPARAM(0), LPARAM(0));
            }
        }
    }
}
