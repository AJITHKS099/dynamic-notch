//! Everything drawn inside the island. The panel's own top-left corner is the origin.

mod agents;
pub mod board;
pub mod browse;
mod custom;
mod clips;
mod chat_ask;
mod consent;
mod computers;
mod idle;
mod lyrics;
mod media;
mod nearby;
pub mod notice;
mod panels;
mod reminders;
mod season;
mod settings;
mod shelf;
mod sky;
mod welcome;
pub mod widgets;

pub use idle::{idle, idle_width};
pub use season::{fill, season, whole, Beside};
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
    /// What the settings call it.
    pub fn label(self) -> &'static str {
        match self {
            Tab::Agents => "Agents",
            Tab::Controls => "Controls",
            Tab::Launch => "Launch",
            t => t.name().trim_start_matches("opened "),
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

/// Every tab in the person's order, and whether it is shown. At least one always is. The widgets go with their
/// last panel.
pub fn arranged(c: &Config) -> Vec<(Tab, &'static str, bool)> {
    let key = |t: Tab| format!("{t:?}");
    let mut l: Vec<_> = TABS.iter().enumerate().map(|(i, (t, icon))| {
        let k = key(*t);
        let at = c.tab_order.iter().position(|o| *o == k).unwrap_or(100 + i);
        (at, (*t, *icon, !c.tab_hidden.contains(&k) && (*t != Tab::Widgets || board::panels(c).iter().any(|p| p.3))))
    }).collect();
    l.sort_by_key(|e| e.0);
    let mut l: Vec<_> = l.into_iter().map(|e| e.1).collect();
    if l.iter().all(|t| !t.2) {
        // Not an empty one.
        let i = l.iter().position(|t| t.0 != Tab::Widgets).unwrap_or(0);
        l[i].2 = true;
    }
    l
}
/// The tab to open with, when `now` is hidden.
pub fn landing(c: &Config, now: Tab) -> Tab {
    let l = arranged(c);
    let shown = |t: &&(Tab, &str, bool)| t.2;
    l.iter().filter(shown).find(|t| t.0 == now).or(l.iter().find(shown)).map_or(now, |t| t.0)
}

/// The first tab there is.
pub fn first(c: &Config) -> Tab {
    arranged(c).iter().find(|t| t.2).map_or(Tab::Music, |t| t.0)
}

pub enum Action {
    /// Drag these files out to another app.
    Drag(Vec<PathBuf>),
    /// The same for a copied picture, as the clipboard keeps it.
    DragPicture(std::sync::Arc<Vec<u8>>),
    Pick(Pick),
    Open(String),
    Screenshot,
    Snip,
    Record,
    Copy(Kind),
    /// Open the phone page, offering these files and folders.
    Share(Vec<PathBuf>),
    Layout,
    Autostart(bool),
    /// The answer to whether a log may be kept, and sent.
    Log(bool, bool),
    ShowLog,
    /// Pack these into one file.
    Zip(Vec<PathBuf>),
    Collapse,
    Quit,
}

/// The mouse went down on this and has moved on since: it is being dragged.
pub fn pulled(cx: &Cx, h: &crate::ui::Hit) -> bool {
    h.held && cx.ui.inp.down && (cx.ui.inp.x - cx.v.press.0).hypot(cx.ui.inp.y - cx.v.press.1) > 9.0
}

/// What the views remember between frames.
pub struct View {
    pub tab: Tab,
    pub settings: bool,
    pub clips: Vec<Entry>,
    pub clip_tab: usize,
    pub copied: Option<(usize, f64)>,
    pub page: usize,
    /// A panel shown although it is switched off, because it has something to say.
    pub also: Option<board::Panel>,
    /// Until when a second click resets the look.
    pub sure: f64,
    /// The settings card shows its Customize page.
    pub custom: bool,
    /// How far a long line of lyrics has moved: which line, and by how much.
    pub slid: (f32, f32),
    pub adding: bool,
    pub city_edit: bool,
    /// The tab last noted in the log.
    pub noted: Option<Tab>,
    /// The country list in the settings is open.
    pub countries: bool,
    /// Height of everything on the two pages of the settings card.
    pub settings_h: [f32; 2],
    /// Country and day last asked about.
    pub fest_asked: (String, i32),
    pub timer: Option<(f64, f64)>,
    pub timer_rang: Option<f64>,
    pub share: Option<Share>,
    pub share_failed: bool,
    /// The phone screen covers the shelf.
    pub phone: bool,
    /// The other computers cover the shelf.
    pub lan: bool,
    /// The picker covers both.
    pub browse: browse::Browse,
    /// The last offer from one that was announced, and when.
    pub offer: u64,
    pub offered: Option<std::time::Instant>,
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
    /// A film that will fill the whole closed notch is on its way, and it fills it already.
    pub coming: bool,
    pub filled: bool,
    /// Finished agents the user cleared: (session, when it finished).
    pub cleared: Vec<(String, u64)>,
    /// Which welcome card is showing.
    pub welcome: usize,
    /// Things on their way to a place, such as tabs being rearranged.
    pub slides: std::collections::HashMap<Id, f32>,
    /// The tile picked up in the settings: where it was grabbed, where the mouse was, and whether it moved.
    pub carry: Option<(Id, f32, f32, bool)>,
}
impl View {
    pub fn new() -> View {
        View { tab: Tab::Music, settings: false, clips: vec![], clip_tab: 0, copied: None, page: 0, also: None, custom: false, lan: false, browse: Default::default(), offer: 0, offered: None, sure: 0.0, slid: (-2.0, 0.0), adding: false, city_edit: false, countries: false, noted: None, near: None, near_on: None, near_ask: None, near_show: false, settings_h: [1400.0; 2], fest_asked: (String::new(), 0), timer: None, timer_rang: None, share: None, share_failed: false, phone: false, sending: None, wake: None, asked: None, lyric: -1.0, notch_line: (-2.0, 1.0), gliding: false, no_time: false, announced: 0, reminded: None, press: (0.0, 0.0), want: [(0.0, 0.0); 2], dim: 0.0, dim_from: f32::MAX, dusk: (None, (0, 0), false), clips_at: None, pretend: None, autostart: false, drag: None, bands: [0.0; 5], gap: None, coming: false, filled: false, cleared: vec![], welcome: 0, slides: Default::default(), carry: None }
    }
}

impl View {
    /// Draws again in this many seconds, if nothing else does first.
    pub fn wake_in(&mut self, secs: f32) {
        let t = std::time::Instant::now() + std::time::Duration::from_secs_f32(secs.clamp(0.0, 60.0));
        self.wake = Some(self.wake.map_or(t, |w| w.min(t)));
    }
}

/// Will opening the notch show the question about chat messages?
pub fn asks(c: &Config) -> bool {
    chat_ask::open(c)
}

/// Panel height, with room for the words when the song has them.
pub fn height(v: &View, s: &Shared, c: &Config) -> f32 {
    let tab = v.tab;
    if welcome::open(c) {
        return welcome::HEIGHT;
    }
    if consent::open(c) {
        return consent::HEIGHT;
    }
    if chat_ask::open(c) {
        return chat_ask::HEIGHT;
    }
    if tab == Tab::Shelf && v.browse.open && !v.phone {
        return browse::HEIGHT;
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
    /// Where something is now that belongs at `to`: it glides there.
    pub fn slide(&mut self, id: Id, to: f32) -> f32 {
        let e = self.v.slides.entry(id).or_insert(to);
        *e = crate::anim::ease(*e, to, 20.0, self.ui.dt);
        self.ui.moving |= *e != to;
        *e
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
    if cx.v.settings {
        // One just hidden there gives way to the first that is left.
        cx.v.tab = landing(cx.c, cx.v.tab);
    }
    // A reminder or a dropped file can bring up a tab that is hidden otherwise.
    let tabs: Vec<_> = arranged(cx.c).into_iter().filter(|t| t.2 || t.0 == cx.v.tab).collect();
    let x0 = W / 2.0 - (step * (tabs.len() as f32 + 0.75)) / 2.0;
    for (n, (tab, icon, _)) in tabs.iter().enumerate() {
        let i = *tab as usize;
        let x = cx.slide(("head", i), x0 + n as f32 * step);
        let h = cx.ui.hit(("tab", i), r(x - step / 2.0, 0.0, step, 48.0));
        let on = cx.ui.fade(("tabon", i), cx.v.tab == *tab, 20.0);
        cx.ui.g.icon(icon, x, y, 24.0, FAINT.mix(FG, on.max(h.t * 0.7)));
        if on > 0.0 {
            cx.ui.g.rect(r(x - 2.5, 41.0, 5.0, 5.0), 1.0, cx.ui.th.mark.a(on));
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
    let x = cx.slide(("head", 99), x0 + tabs.len() as f32 * step);
    cx.ui.g.rect(r(x - 6.0, 14.0, 1.5, 18.0), 0.5, FG.a(0.2));
    let x = x + step * 0.75;
    let h = cx.ui.hit(("tab", 99), r(x - step / 2.0, 0.0, step, 48.0));
    let on = cx.v.settings as i32 as f32;
    cx.ui.g.icon(icons::GEAR, x, y, 24.0, FAINT.mix(FG, on.max(h.t * 0.7)));
    // A new version can be had.
    if cx.s.update.news() {
        cx.ui.g.circle(x + 11.0, y - 9.0, 6.5, cx.ui.th.bg);
        cx.ui.g.circle(x + 11.0, y - 9.0, 4.0, BLUE);
    }
    if h.clicked {
        cx.v.settings = !cx.v.settings;
    }
    // Silent: nothing slides out of the closed notch by itself.
    let x = 693.0;
    let h = cx.ui.hit(("tab", 98), r(x - 24.0, 0.0, 48.0, 48.0));
    let on = cx.ui.fade(("quiet", 0), cx.c.quiet, 16.0);
    let c = FAINT.mix(FG, h.t * 0.7).mix(hex(0xFFB340), on);
    cx.ui.g.icon(if cx.c.quiet { icons::BELL_OFF } else { icons::BELL }, x, y, 24.0, c);
    if h.clicked {
        cx.c.quiet = !cx.c.quiet;
        crate::log::count("silent", cx.c.quiet as i64);
    }
}

/// The Wi-Fi sign with as many of its four parts lit as the signal has strength. The rest stay grey.
pub fn wifi(cx: &mut Cx, x: f32, y: f32, size: f32, parts: u8, c: Col) {
    if parts < 4 {
        cx.ui.g.icon(icons::WIFI, x, y, size, c.a(c.3 * 0.28));
    }
    if parts > 0 {
        cx.ui.g.icon([icons::WIFI_0, icons::WIFI_1, icons::WIFI_2, icons::WIFI][parts.min(4) as usize - 1], x, y, size, c);
    }
}

pub fn body(cx: &mut Cx, tab: Tab) {
    if welcome::open(cx.c) {
        return welcome::draw(cx);
    }
    if consent::open(cx.c) {
        return consent::draw(cx);
    }
    if chat_ask::open(cx.c) {
        return chat_ask::draw(cx);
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

/// The surface, with the person's own colours over it.
pub fn theme(c: &Config) -> Theme {
    let (mut t, l) = (themes(c.surface), &c.look);
    if l.depth > 0.0 {
        let d = l.depth;
        (t.bg, t.card, t.edge) = (hsv(l.hue, 0.62, 0.05 + 0.15 * d), hsv(l.hue, 0.5, 0.11 + 0.17 * d), hsv(l.hue, 0.42, 0.18 + 0.27 * d));
    }
    if let Some(h) = l.accent {
        t.mark = hsv(h, 0.5, 1.0);
        t.accent = t.mark;
    }
    t
}
fn themes(i: usize) -> Theme {
    let t = |bg, card, edge, accent| Theme { bg: hex(bg), card: hex(card), edge: hex(edge), accent: hex(accent), mark: FG };
    match i {
        1 => t(0x232427, 0x33343A, 0x4A4C52, 0xE4E6EA),
        2 => t(0x24141A, 0x37212A, 0x6B3B4B, 0xF7A8BD),
        3 => t(0x1B1729, 0x2A2540, 0x4F4678, 0xBFB0FF),
        4 => t(0x261910, 0x3A281B, 0x70492D, 0xFFB98A),
        5 => t(0x27161F, 0x3C2431, 0x7A4560, 0xFFB3D4),
        // Drawn as its light counterpart: a white notch with pale grey cards.
        WHITE => t(0x020202, 0x141416, 0x343438, 0xF2F0EC),
        _ => t(0x0C0C0C, 0x1B1B1B, 0x2A2A2A, 0xF2F0EC),
    }
}
pub const SURFACES: [&str; 7] = ["Black", "Graphite", "Rosé", "Lavender", "Peach", "Sakura", "White"];
pub const WHITE: usize = 6;
pub const SHAPES: [&str; 2] = ["Island", "Notch"];
pub const PROGRESS: [&str; 6] = ["Wave", "Pixels", "Comet", "Song shape", "Simple", "Hearts"];
pub const VISUALS: [&str; 4] = ["Pixels", "Bars", "Wave", "Off"];
/// The first three were there first; the others came later. `SIZE_ORDER` is how they are listed.
pub const SIZES: [&str; 5] = ["Smallest", "Small", "Medium", "Large", "Largest"];
pub const SIZE_ORDER: [usize; 5] = [3, 0, 1, 2, 4];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_follow_the_persons_choice() {
        let mut c = Config::default();
        let plain: Vec<Tab> = arranged(&c).iter().map(|t| t.0).collect();
        assert_eq!(plain, TABS.map(|t| t.0), "nothing changes until asked");
        assert!(arranged(&c).iter().all(|t| t.2));
        c.tab_order = vec!["Shelf".into(), "Gone".into(), "Music".into()];
        c.tab_hidden = vec!["Web".into()];
        let l = arranged(&c);
        assert_eq!((l.len(), l[0].0, l[1].0, l[2].0), (9, Tab::Shelf, Tab::Music, Tab::Web), "unknown names are ignored, the rest follow");
        assert_eq!((landing(&c, Tab::Web), landing(&c, Tab::Calls)), (Tab::Shelf, Tab::Calls));
        c.tab_hidden = TABS.iter().map(|t| format!("{:?}", t.0)).collect();
        assert_eq!(arranged(&c).iter().filter(|t| t.2).count(), 1, "never none at all");
        assert_eq!(landing(&c, Tab::Web), Tab::Shelf);
        c.tab_hidden.clear();
        c.panel_hidden = board::PANELS.iter().map(|p| format!("{:?}", p.0)).collect();
        assert!(!arranged(&c).iter().any(|t| t.0 == Tab::Widgets && t.2), "no empty tab");
    }
}
