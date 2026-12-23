//! Everything drawn inside the island. The panel's own top-left corner is the origin.

mod agents;
mod clips;
mod consent;
mod idle;
mod lyrics;
mod media;
mod nearby;
mod panels;
mod reminders;
mod festive;
mod season;
mod settings;
mod shelf;
mod sky;
pub mod widgets;

pub use idle::{idle, idle_width};
pub use season::season;
pub use crate::world::SCENE_NAMES;
pub use settings::{overlay, OVERLAY};
pub use widgets::{hm, zones};

use crate::clipboard::{Entry, Kind};
use crate::gfx::*;
use crate::icons;
use crate::net::Share;
use crate::state::*;
use crate::store::Config;
use crate::ui::*;
use std::path::PathBuf;

pub const W: f32 = 750.0;
pub const IDLE_H: f32 = 66.0;
/// Height of the slit shown while a window is maximized.
pub const SLIT_H: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tab {
    Music,
    Web,
    Agents,
    Shelf,
    Clips,
    Widgets,
    Controls,
    Launch,
    Calls,
}
pub const TABS: [(Tab, &str); 9] = [
    (Tab::Music, icons::MUSIC),
    (Tab::Web, icons::GLOBE),
    (Tab::Agents, icons::TERMINAL),
    (Tab::Shelf, icons::FOLDER),
    (Tab::Clips, icons::CLIPBOARD),
    (Tab::Widgets, icons::GRID),
    (Tab::Controls, icons::SLIDERS),
    (Tab::Launch, icons::DOTS),
    (Tab::Calls, icons::HEADPHONES),
];

impl Tab {
    /// What the log calls it.
    pub fn name(self) -> &'static str {
        match self {
            Tab::Music => "opened Music",
            Tab::Web => "opened Web",
            Tab::Agents => "opened AI agents",
            Tab::Shelf => "opened Shelf",
            Tab::Clips => "opened Clipboard",
            Tab::Widgets => "opened Widgets",
            Tab::Controls => "opened Controls",
            Tab::Launch => "opened Launcher",
            Tab::Calls => "opened Calls",
        }
    }
    pub fn height(self) -> f32 {
        match self {
            Tab::Music => 279.0,
            Tab::Web => 434.0,
            Tab::Agents => 372.0,
            Tab::Shelf => 290.0,
            Tab::Clips => 365.0,
            Tab::Widgets => 358.0,
            Tab::Controls => 380.0,
            Tab::Launch => 298.0,
            Tab::Calls => 327.0,
        }
    }
}

pub enum Action {
    Drag(PathBuf),
    Pick(Pick),
    Open(String),
    Screenshot,
    Snip,
    Record,
    Copy(Kind),
    /// Open the phone page, offering these files.
    Share(Vec<PathBuf>),
    Layout,
    Autostart(bool),
    /// The answer to whether a log may be kept, and sent.
    Log(bool, bool),
    ShowLog,
    Collapse,
    Quit,
}

/// What the views remember between frames.
pub struct View {
    pub tab: Tab,
    pub settings: bool,
    pub clips: Vec<Entry>,
    pub clip_tab: usize,
    pub copied: Option<(usize, f64)>,
    pub page: usize,
    pub adding: bool,
    pub city_edit: bool,
    /// The tab last noted in the log.
    pub noted: Option<Tab>,
    /// The country list in the settings is open.
    pub countries: bool,
    /// Height of everything in the settings card.
    pub settings_h: f32,
    /// Country and day last asked about.
    pub fest_asked: (String, i32),
    pub timer: Option<(f64, f64)>,
    pub timer_rang: Option<f64>,
    pub share: Option<Share>,
    pub share_failed: bool,
    /// The phone screen covers the shelf.
    pub phone: bool,
    /// Progress of files going to or from the phone.
    pub sending: Option<f32>,
    pub press: (f32, f32),
    /// When something on show is next due to change by itself.
    pub wake: Option<std::time::Instant>,
    /// The song whose words were last asked for.
    pub asked: Option<(String, String)>,
    /// Which line the lyrics are resting on, or gliding towards.
    pub lyric: f32,
    /// Line shown on the closed notch, and how far it has faded in.
    pub notch_line: (f32, f32),
    pub gliding: bool,
    /// Enter was pressed on a reminder without a time.
    pub no_time: bool,
    /// Reminders already announced, by due time.
    pub announced: i64,
    pub reminded: Option<std::time::Instant>,
    /// Values just asked for on the tall sliders, and when.
    pub want: [(f32, f64); 2],
    /// How far the picture is dimmed below the screen's minimum, 0 to 1. Not kept over a restart, so that one always helps.
    pub dim: f32,
    /// The screen's own level while dimmed.
    pub dim_from: f32,
    /// The night dimming's own state: whether it was night at the last look, the settings then, and whether it dimmed.
    pub dusk: (Option<bool>, (usize, usize), bool),
    /// The clipboard history changed and has yet to be stored.
    pub clips_at: Option<std::time::Instant>,
    /// A made-up time of day for sample pictures.
    pub pretend: Option<i32>,
    /// The list of networks or devices that covers the tiles.
    pub near: Option<crate::near::Radio>,
    /// The one the worker is looking for now.
    pub near_on: Option<crate::near::Radio>,
    /// The network whose password is being typed, and whether it can be read.
    pub near_ask: Option<String>,
    pub near_show: bool,
    pub autostart: bool,
    pub drag: Option<(Id, f32)>,
    pub bands: [f32; 5],
    /// Where the festive scene is, if one is showing.
    pub gap: Option<(R, [i32; 4])>,
    /// Finished agents the user cleared: (session, when it finished).
    pub cleared: Vec<(String, u64)>,
}
impl View {
    pub fn new() -> View {
        View { tab: Tab::Music, settings: false, clips: vec![], clip_tab: 0, copied: None, page: 0, adding: false, city_edit: false, countries: false, noted: None, near: None, near_on: None, near_ask: None, near_show: false, settings_h: 1400.0, fest_asked: (String::new(), 0), timer: None, timer_rang: None, share: None, share_failed: false, phone: false, sending: None, wake: None, asked: None, lyric: -1.0, notch_line: (-2.0, 1.0), gliding: false, no_time: false, announced: 0, reminded: None, press: (0.0, 0.0), want: [(0.0, 0.0); 2], dim: 0.0, dim_from: f32::MAX, dusk: (None, (0, 0), false), clips_at: None, pretend: None, autostart: false, drag: None, bands: [0.0; 5], gap: None, cleared: vec![] }
    }
}

impl View {
    /// Draws again in this many seconds, if nothing else does first.
    pub fn wake_in(&mut self, secs: f32) {
        let t = std::time::Instant::now() + std::time::Duration::from_secs_f32(secs.clamp(0.0, 60.0));
        self.wake = Some(self.wake.map_or(t, |w| w.min(t)));
    }
}

/// Panel height, with room for the words when the song has them.
pub fn height(tab: Tab, s: &Shared, c: &Config) -> f32 {
    if consent::open(c) {
        return consent::HEIGHT;
    }
    let words = tab == Tab::Music && c.lyrics > 0 && lyrics::words(s).is_some();
    tab.height() + if words { lyrics::ROOM } else { 0.0 }
}

pub struct Cx<'a> {
    pub ui: &'a mut Ui,
    pub s: &'a mut Shared,
    pub c: &'a mut Config,
    pub v: &'a mut View,
    pub cmd: &'a Cmds,
    pub act: &'a mut Vec<Action>,
}

impl Cx<'_> {
    pub fn card(&mut self, b: R) {
        let c = self.ui.th.card;
        self.ui.g.rect(b, 28.0, c);
    }
    /// The picture for a file, requested on first use.
    pub fn thumb(&mut self, p: &PathBuf) -> Option<std::sync::Arc<Img>> {
        if let Some(t) = self.s.thumbs.get(p) {
            return t.clone();
        }
        self.s.thumbs.insert(p.clone(), None);
        let _ = self.cmd.thumb.send(p.clone());
        None
    }
    /// A value being dragged shows at once, before Windows confirms it.
    pub fn dragged(&mut self, id: Id, now: Option<f32>, actual: f32) -> f32 {
        if let Some(v) = now {
            self.v.drag = Some((id, v));
            return v;
        }
        match self.v.drag {
            Some((i, v)) if i == id => {
                if (v - actual).abs() < 0.02 || !self.ui.inp.down {
                    self.v.drag = None;
                }
                v
            }
            _ => actual,
        }
    }
}

pub const T21: St = St(21.0, 400, false);
pub const T21M: St = St(21.0, 500, false);
pub const T20: St = St(20.0, 400, false);
pub const T19: St = St(19.0, 400, false);
pub const M20: St = St(20.0, 400, true);

/// The row of tab icons.
pub fn header(cx: &mut Cx) {
    let (step, y) = (41.2, 23.0);
    let x0 = W / 2.0 - (step * (TABS.len() as f32 + 0.75)) / 2.0;
    for (i, (tab, icon)) in TABS.iter().enumerate() {
        let x = x0 + i as f32 * step;
        let h = cx.ui.hit(("tab", i), r(x - step / 2.0, 0.0, step, 48.0));
        let on = cx.ui.fade(("tabon", i), cx.v.tab == *tab, 20.0);
        cx.ui.g.icon(icon, x, y, 24.0, FAINT.mix(FG, on.max(h.t * 0.7)));
        if on > 0.0 {
            cx.ui.g.rect(r(x - 2.5, 41.0, 5.0, 5.0), 1.0, FG.a(on));
        }
        // Someone is waiting for an answer.
        if *tab == Tab::Agents && cx.s.agents.iter().any(|a| a.mood == crate::agents::Mood::Needs) {
            cx.ui.g.circle(x + 11.0, y - 9.0, 6.5, cx.ui.th.bg);
            cx.ui.g.circle(x + 11.0, y - 9.0, 4.0, hex(0xFFB340));
        }
        if h.clicked {
            cx.v.tab = *tab;
            cx.v.settings = false;
        }
    }
    let x = x0 + TABS.len() as f32 * step;
    cx.ui.g.rect(r(x - 6.0, 14.0, 1.5, 18.0), 0.5, FG.a(0.2));
    let x = x + step * 0.75;
    let h = cx.ui.hit(("tab", 99), r(x - step / 2.0, 0.0, step, 48.0));
    let on = cx.v.settings as i32 as f32;
    cx.ui.g.icon(icons::GEAR, x, y, 24.0, FAINT.mix(FG, on.max(h.t * 0.7)));
    if h.clicked {
        cx.v.settings = !cx.v.settings;
    }
}

pub fn body(cx: &mut Cx, tab: Tab) {
    if consent::open(cx.c) {
        return consent::draw(cx);
    }
    match tab {
        Tab::Music => media::draw(cx),
        Tab::Web => panels::web(cx),
        Tab::Agents => agents::draw(cx),
        Tab::Shelf => shelf::draw(cx),
        Tab::Clips => clips::draw(cx),
        Tab::Widgets => widgets::draw(cx),
        Tab::Controls => panels::controls(cx),
        Tab::Launch => panels::launch(cx),
        Tab::Calls => panels::calls(cx),
    }
}

/// Art-coloured backdrop behind the music tab, when switched on.
pub fn backdrop(cx: &mut Cx, h: f32, tab: Tab) {
    let on = cx.ui.fade(("backdrop", 0), cx.c.art_backdrop && tab == Tab::Music, 9.0);
    if on > 0.0 {
        if let Some(img) = cx.s.media.as_ref().and_then(|m| m.soft.clone()) {
            cx.ui.g.image_stretch(&img, r(0.0, 0.0, W, h), 0.0, on);
            cx.ui.g.rect(r(0.0, 0.0, W, h), 0.0, hex(0).a(0.38 * on));
        }
    }
}

pub fn themes(i: usize) -> Theme {
    let t = |bg, card, edge, accent| Theme { bg: hex(bg), card: hex(card), edge: hex(edge), accent: hex(accent) };
    match i {
        1 => t(0x232427, 0x33343A, 0x4A4C52, 0xE4E6EA),
        2 => t(0x24141A, 0x37212A, 0x6B3B4B, 0xF7A8BD),
        3 => t(0x1B1729, 0x2A2540, 0x4F4678, 0xBFB0FF),
        4 => t(0x261910, 0x3A281B, 0x70492D, 0xFFB98A),
        5 => t(0x27161F, 0x3C2431, 0x7A4560, 0xFFB3D4),
        _ => t(0x0C0C0C, 0x1B1B1B, 0x2A2A2A, 0xF2F0EC),
    }
}
pub const SURFACES: [&str; 6] = ["Black", "Graphite", "Rosé", "Lavender", "Peach", "Sakura"];
pub const SHAPES: [&str; 2] = ["Island", "Notch"];
pub const PROGRESS: [&str; 6] = ["Wave", "Pixels", "Comet", "Song shape", "Simple", "Hearts"];
pub const VISUALS: [&str; 4] = ["Pixels", "Bars", "Wave", "Off"];
pub const SIZES: [&str; 3] = ["Small", "Medium", "Large"];
