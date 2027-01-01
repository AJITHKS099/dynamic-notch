//! What the worker threads know, shared with the UI thread.

use crate::gfx::{Col, Img};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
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

/// Windows' mobile hotspot.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hotspot {
    /// With how many devices on it.
    On(u32),
    Off,
    /// Being switched.
    Busy,
    /// There is no internet to share.
    Offline,
    Failed(&'static str),
}

#[derive(Default, Clone, PartialEq)]
pub struct System {
    pub brightness: Option<f32>,
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    /// None where the PC has no hotspot.
    pub hotspot: Option<Hotspot>,
    /// The Wi-Fi network in use, and how strong it is, 0 to 5.
    pub net: Option<(String, u8)>,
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

/// What the closed notch can show the level of.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Knob {
    Volume,
    Brightness,
}

/// A connected Bluetooth device.
#[derive(Clone, PartialEq, Debug)]
pub struct Linked {
    pub name: String,
    pub what: crate::near::What,
    pub battery: Option<u8>,
}

#[derive(Default)]
pub struct Shared {
    /// Somebody is turning this right now. Taken by the UI.
    pub knob: Option<Knob>,
    /// The Bluetooth devices connected now, the most telling first.
    pub linked: Vec<Linked>,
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
    /// The folder the shelf's picker is looking into.
    pub listing: crate::views::browse::Listing,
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
    /// What has just been changed in Windows for the messages, to be remembered.
    pub banners: Option<crate::banners::Changed>,
    /// Why no messages arrive although they are wanted.
    pub silent: Option<crate::notify::Why>,
    /// None where no way to set the fans was found.
    pub fans: Option<crate::fans::Fans>,
    pub pack: crate::pack::Pack,
    /// Files to and from other computers on this network.
    pub lan: crate::lan::Lan,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pick {
    /// Files that came from the phone.
    Got,
    /// Folders packed for the phone: the folders, their ZIP files and the other files to share.
    Phone,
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
    /// Windows says the volume was changed.
    Turned,
    /// Windows says a sound device came or went.
    Plugs,
}
pub enum SysCmd {
    Focus(bool),
    /// Open or close the camera to every app.
    Camera(bool),
    Wifi(bool),
    Bluetooth(bool),
    Hotspot(bool),
    Power(usize),
}

/// Something to look up online.
pub enum Ask {
    City(String),
    /// The song, and whether Indian languages are written in English letters.
    Lyrics(crate::lyrics::Song, bool),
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
    pub notify: Sender<crate::notify::Say>,
    /// Whether to say so when a Bluetooth device connects.
    /// A fan mode, by its place in the list.
    pub fans: Sender<usize>,
    pub lan: Sender<crate::lan::Ask>,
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
    /// Windows' snipping bar is open, or records: it has its buttons where the notch is.
    pub snipping: AtomicBool,
    /// The window behind the notch is a web browser.
    pub browser: AtomicBool,
    /// Nothing but the bare tab bar is behind the slit there.
    pub clear: AtomicBool,
    /// Where to look for that, in pixels: beside and below the closed slit. None while the notch is any larger.
    pub strip: Mutex<Option<[i32; 4]>>,
    /// The closed notch says when a coding agent is done or needs an answer.
    pub agent_news: AtomicBool,
    /// Messages from chat apps are wanted, but Windows passes none on.
    pub chat_signs: AtomicBool,
    /// The closed notch shows volume and brightness.
    pub levels: AtomicBool,
    /// The notch is open.
    pub open: AtomicBool,
    /// Nobody would notice if the notch were gone for a moment.
    pub calm: AtomicBool,
    /// Counts the changes in `wants`, for workers that sleep until there is one.
    turns: Mutex<u32>,
    turn: Condvar,
}

impl Hub {
    pub fn new() -> Arc<Hub> {
        Arc::new(Hub { shared: Mutex::default(), wants: Wants::default(), hwnd: AtomicIsize::new(0), maximized: AtomicBool::new(false), fullscreen: AtomicBool::new(false), snipping: AtomicBool::new(false), browser: AtomicBool::new(false), clear: AtomicBool::new(false), strip: Mutex::new(None), levels: AtomicBool::new(false), agent_news: AtomicBool::new(false), chat_signs: AtomicBool::new(false), open: AtomicBool::new(false), calm: AtomicBool::new(false), turns: Mutex::new(0), turn: Condvar::new() })
    }
    pub fn lock(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(|e| e.into_inner())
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
