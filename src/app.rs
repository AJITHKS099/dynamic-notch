//! Ties state, motion and views together into one frame.

use windows::Win32::Graphics::Direct2D::ID2D1PathGeometry1;
use crate::anim::{smooth, Spring};
use crate::gfx::*;
use crate::state::*;
use crate::store::Config;
use crate::ui::*;
use crate::views::{self, Action, Cx, Tab, View, IDLE_H, OVERLAY, W};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;

/// Window size in design units; the island hangs from the top centre.
pub const WIN_W: f32 = 900.0;
pub const WIN_H: f32 = 640.0;

/// Between notch (0) and island (1): the curves at the screen edge go first, and only then does it come off the edge.
fn loose(float: f32) -> f32 {
    ((float - 0.35) / 0.65).clamp(0.0, 1.0)
}

pub struct App {
    pub ui: Ui,
    pub hub: Arc<Hub>,
    pub cmd: Cmds,
    pub cfg: Config,
    pub view: View,
    pub open: bool,
    w: Spring,
    h: Spring,
    shown: Tab,
    /// Content fade during a tab change; negative while fading out.
    fade: f32,
    over: f32,
    /// A window is maximized: the closed island is a thin slit.
    pub slit: bool,
    /// That window is a web browser, whose tabs lie right under the slit.
    pub browser: bool,
    /// Nothing is behind the slit there.
    pub clear: bool,
    /// 0 is a notch hanging from the edge, 1 a floating island.
    float: f32,
    /// Visibility of the closed notch's contents, and how wide it was with them last.
    idle: f32,
    rest_w: f32,
    resting: bool,
    /// The last outline drawn, and the size it was made for.
    outline: Option<([f32; 7], ID2D1PathGeometry1)>,
    /// What the closed notch is saying, with its width.
    note: Option<(crate::notify::Notice, f32)>,
    /// When it has been said.
    note_end: f64,
    /// Another one follows, so the notch keeps its size.
    note_more: bool,
    /// How visible it is.
    note_a: f32,
    /// The level somebody is changing now, until when it shows, how visible it is, and the level drawn.
    knob: Option<Knob>,
    knob_end: f64,
    knob_a: f32,
    knob_v: f32,
    /// Area that takes the mouse, in design units.
    pub area: R,
}

impl App {
    pub fn new(g: Gfx, hub: Arc<Hub>, cmd: Cmds, cfg: Config) -> App {
        let ui = Ui::new(g, views::theme(&cfg));
        let float = (cfg.shape == 0) as i32 as f32;
        let mut view = View::new();
        if cfg.keep_place {
            let p = &cfg.place;
            view.tab = views::TABS.iter().map(|t| t.0).find(|t| format!("{t:?}") == p.tab).unwrap_or(view.tab);
            (view.page, view.clip_tab) = (p.page, p.clips);
        }
        App { ui, hub, cmd, cfg, view, open: false, w: Spring::new(330.0), h: Spring::new(IDLE_H), shown: Tab::Music, fade: 1.0, over: 0.0, slit: false, browser: false, clear: false, float, idle: 1.0, rest_w: 0.0, resting: true, outline: None, note: None, note_end: 0.0, note_more: false, note_a: 0.0, knob: None, knob_end: 0.0, knob_a: 0.0, knob_v: 0.0, area: r(0.0, 0.0, 1.0, 1.0) }
    }

    /// Height of the closed notch.
    fn rest_h(&self) -> f32 {
        IDLE_H * self.cfg.look.tall
    }
    /// 0 for the slit, 1 at the closed notch's height and above.
    fn full(&self, h: f32) -> f32 {
        let slit = self.cfg.look.slit;
        ((h - slit) / (self.rest_h() - slit)).clamp(0.0, 1.0)
    }

    /// Where a shape of this height sits: a floating island tucks closer to the edge as a slit.
    fn box_of(&self, w: f32, h: f32) -> R {
        let y = (6.0 + 6.0 * self.full(h)) * loose(self.float);
        r(WIN_W / 2.0 - w / 2.0, y, w, h)
    }

    /// Over a web browser it is an island, which leaves the tabs in sight around it. With no tab there it can stay a notch.
    fn island(&self) -> bool {
        self.cfg.shape == 0 || (self.browser && !(self.cfg.yield_tabs && self.clear))
    }
    /// Where to look for tabs, while the closed slit rests over a browser: below it, and on to the right. Tabs fill
    /// the bar from the left, so with one behind the slit there is always something there: its cross, the next tab
    /// or the plus sign.
    pub fn strip(&self) -> Option<R> {
        let rests = self.slit && !self.open && self.h.x == self.h.target && self.w.x == self.w.target && self.idle == 0.0 && self.note.is_none() && self.knob.is_none();
        if !self.cfg.yield_tabs || !self.browser || !rests || self.cfg.shape == 0 {
            return None;
        }
        let b = self.box_of(self.w.x, self.h.x);
        let top = 6.0 + self.cfg.look.slit + 3.0;
        Some(r(b.x - 4.0, top, b.w + 360.0, (42.0 - top).max(14.0)))
    }

    /// Where it starts to feel the mouse. Over a browser the strip above it belongs to the tabs,
    /// so a mouse pushed against the top of the screen never touches it.
    fn brink(&self) -> f32 {
        if self.browser { 4.0 * loose(self.float) } else { 0.0 }
    }

    /// Opens for someone who came to look around: never on a tab they have hidden.
    pub fn visit(&mut self) {
        if !self.open {
            if !self.cfg.keep_place {
                (self.view.tab, self.view.page) = (views::first(&self.cfg), 0);
            }
            self.view.tab = views::landing(&self.cfg, self.view.tab);
        }
        self.set_open(true);
    }

    /// Nothing is going on that a restart would cut short or forget.
    pub fn idle(&self) -> bool {
        let v = &self.view;
        let now = crate::remind::now();
        let going = v.timer.is_some() || v.timer_rang.is_some() || v.share.is_some() || v.sending.is_some() || v.dim > 0.0 || self.note.is_some();
        !self.open && !self.ui.moving && !going && !matches!(self.hub.lock().pack, crate::pack::Pack::Busy(_)) && !self.cfg.reminders.iter().any(|r| (now..now + 60).contains(&r.due))
    }

    /// Only an empty slit is on screen: no clock, countdown or progress that could move on.
    pub fn bare(&self) -> bool {
        self.slit && !self.open && self.view.timer.is_none() && self.view.share.is_none() && self.view.sending.is_none() && self.note.is_none() && self.knob.is_none()
    }
    /// As good as closed: nothing of the open card is left to see.
    pub fn shut(&self) -> bool {
        !self.open && (self.h.x - self.h.target).abs() < 2.0 && (self.w.x - self.w.target).abs() < 4.0
    }
    /// The closed notch is saying something.
    pub fn noting(&self) -> bool {
        !self.open && self.note.is_some() && (self.ui.now < self.note_end || self.note_more)
    }
    /// Ends it early. Gives what a click on it opens.
    pub fn end_note(&mut self) -> Option<crate::notify::Go> {
        self.note_end = self.ui.now;
        self.note.as_ref().and_then(|n| n.0.open.clone())
    }
    /// The closed notch shows a level that is being changed.
    fn turning(&self) -> bool {
        !self.open && self.knob.is_some() && self.ui.now < self.knob_end
    }
    /// Takes up what the workers heard about volume and brightness.
    fn knobs(&mut self) {
        let hub = self.hub.clone();
        let mut s = hub.lock();
        if let Some(k) = s.knob.take().filter(|_| self.cfg.knob_note && !self.open) {
            if self.knob != Some(k) {
                self.knob_v = views::notice::knob(&s, k).0;
            }
            self.knob = Some(k);
            self.knob_end = self.ui.now + 1.7;
            // What was being said goes on afterwards.
            if self.note.is_some() && self.ui.now < self.note_end {
                self.note_end = self.note_end.max(self.knob_end + 2.5);
            }
        }
        if self.open || (self.knob_a == 0.0 && self.ui.now >= self.knob_end) {
            (self.knob, self.knob_a) = (None, 0.0);
        }
    }

    /// Takes the next thing to say, and keeps the one on show while the mouse rests on it.
    fn notes(&mut self) {
        const LONG: std::time::Duration = std::time::Duration::from_secs(20);
        let hub = self.hub.clone();
        let mut s = hub.lock();
        // Waiting behind the open panel or a game, they grow old.
        if let Some(c) = s.banners.take() {
            self.cfg.banners = c;
        }
        let quiet = self.cfg.quiet;
        s.notices.retain(|n| (!quiet || matches!(n.face, crate::notify::Face::Own)) && n.at.elapsed() < LONG && (self.cfg.device_note || !matches!(n.face, crate::notify::Face::Device(..))));
        if self.open {
            self.note = None;
            self.note_a = 0.0;
        } else if self.note.is_none() || (self.note_a == 0.0 && self.ui.now >= self.note_end) {
            self.note = s.notices.pop_front().map(|n| {
                let w = views::notice::width(&mut self.ui.g, &n);
                (n, w)
            });
            self.note_end = self.ui.now + if s.notices.is_empty() { 4.6 } else { 2.8 };
        } else if self.ui.now < self.note_end && self.over(self.ui.inp.x, self.ui.inp.y) {
            self.note_end = self.note_end.max(self.ui.now + 0.7);
        }
        self.note_more = !s.notices.is_empty();
    }

    pub fn set_open(&mut self, on: bool) {
        if self.open == on {
            return;
        }
        if on && !self.cfg.keep_place {
            self.view.near = None;
        }
        self.open = on;
        self.hub.open.store(on, std::sync::atomic::Ordering::Relaxed);
        if !on {
            self.view.settings = false;
            self.view.also = None;
            self.view.share_failed = false;
            self.view.city_edit = false;
            self.view.adding = false;
            self.ui.focus = None;
        }
    }

    /// Jumps straight to the end of every animation (for snapshots).
    pub fn settle(&mut self) {
        for _ in 0..120 {
            self.ui.dt = 0.05;
            self.motion();
        }
    }

    fn motion(&mut self) -> bool {
        let (tw, th) = if self.open {
            (W, views::height(&self.view, &self.hub.lock(), &self.cfg))
        } else if self.turning() {
            (views::notice::KNOB_W, IDLE_H)
        } else if let Some((_, w)) = self.note.as_ref().filter(|_| self.noting()) {
            (*w, views::notice::HEIGHT)
        } else {
            let w = views::idle_width(&mut self.ui.g, &self.hub.lock(), &self.cfg, &self.view, self.slit);
            let l = &self.cfg.look;
            if self.slit {
                (w * 0.5 * l.slit_long, l.slit)
            } else {
                self.rest_w = (w + l.long) * l.tall;
                (self.rest_w, IDLE_H * l.tall)
            }
        };
        self.w.target = tw;
        self.h.target = th;
        let dt = self.ui.dt * self.cfg.look.speed;
        let mut m = self.w.step(dt) | self.h.step(dt);
        let loose = self.island() as i32 as f32;
        m |= self.float != loose;
        self.float = crate::anim::ease(self.float, loose, 14.0, dt);
        if self.view.tab != self.shown && self.open {
            // Out in 80 ms, then in over 180 ms.
            self.fade -= dt / 0.08;
            if self.fade <= 0.0 {
                self.fade = 0.0;
                self.shown = self.view.tab;
            }
            m = true;
        } else if self.fade < 1.0 {
            self.fade = (self.fade + dt / 0.18).min(1.0);
            m = true;
        }
        if !self.open {
            self.shown = self.view.tab;
            self.fade = 1.0;
        }
        let to = (self.view.settings && self.open) as i32 as f32;
        self.over = crate::anim::ease(self.over, to, 20.0, dt);
        let turning = self.turning();
        self.knob_a = crate::anim::ease(self.knob_a, turning as i32 as f32, if turning { 16.0 } else { 26.0 }, dt);
        let level = self.knob.map_or(self.knob_v, |k| views::notice::knob(&self.hub.lock(), k).0);
        self.knob_v = crate::anim::ease(self.knob_v, level, 22.0, dt);
        let said = (self.noting() && !turning && self.ui.now < self.note_end) as i32 as f32;
        self.note_a = crate::anim::ease(self.note_a, said, if said > 0.0 { 13.0 } else { 26.0 }, dt);
        let show = (!self.open && !self.slit && !self.noting() && !turning) as i32 as f32;
        self.idle = crate::anim::ease(self.idle, show, if show > 0.0 { 16.0 } else { 30.0 }, dt);
        m | (self.over != to) | (self.idle != show) | (self.note_a != said) | (self.knob_a != turning as i32 as f32) | (self.knob_v != level)
    }

    /// Looks up words once per song, and only while they could be seen.
    fn ask_words(&mut self) {
        if self.cfg.lyrics == 0 || (self.slit && !self.open) || (!self.open && self.cfg.lyrics < 2) {
            return;
        }
        let mut s = self.hub.lock();
        let Some(m) = s.media.as_ref().filter(|m| m.playing) else { return };
        if self.view.asked.as_ref().is_some_and(|a| a.0 == m.title && a.1 == m.artist) {
            return;
        }
        let song = crate::lyrics::Song { title: m.title.clone(), artist: m.artist.clone(), len: m.len };
        self.view.asked = Some((song.title.clone(), song.artist.clone()));
        self.view.lyric = -1.0;
        s.lyrics = None;
        let _ = self.cmd.ask.send(Ask::Lyrics(song, self.cfg.latin_words));
    }

    /// Works out the day's festival once per day and country.
    fn ask_festival(&mut self) {
        if let Some(Ok(w)) = &self.hub.lock().weather {
            if !w.country.is_empty() && w.country != self.cfg.near {
                self.cfg.near = w.country.clone();
            }
        }
        if self.cfg.decor == 0 && !self.view.settings {
            return;
        }
        let key = (crate::world::country(&self.cfg), crate::world::day(crate::world::today()));
        if key != self.view.fest_asked {
            crate::world::ask(&self.hub, key.0.clone(), key.1);
            self.view.fest_asked = key;
        }
    }

    /// Announces reminders that have come due. Over a fullscreen app it only makes the sound.
    pub fn remind(&mut self, hidden: bool) {
        let now = crate::remind::now();
        let Some(due) = self.cfg.reminders.iter().map(|r| r.due).filter(|d| *d <= now && *d > self.view.announced).max() else { return };
        // Never pull a text field away while someone is typing.
        if self.ui.focus.is_some() {
            return;
        }
        self.view.announced = due;
        let _ = self.cmd.audio.send(AudioCmd::TestSpeakers);
        if !hidden {
            self.view.reminded = Some(std::time::Instant::now());
            views::board::show(&self.cfg, &mut self.view, views::board::Panel::Reminders);
            self.set_open(true);
        }
    }

    /// Opens for a question from another computer that wants to send files.
    pub fn offered(&mut self, hidden: bool) {
        let Some(n) = self.hub.lock().lan.offer.as_ref().map(|o| o.n) else { return };
        if hidden || n <= self.view.offer || self.ui.focus.is_some() {
            return;
        }
        (self.view.offer, self.view.offered) = (n, Some(std::time::Instant::now()));
        (self.view.tab, self.view.lan, self.view.settings) = (Tab::Shelf, true, false);
        self.view.browse.open = false;
        self.set_open(true);
    }

    /// Draws only the festive scene, over an otherwise unchanged frame.
    pub fn draw_scene(&mut self) {
        let Some((gap, _)) = self.view.gap else { return };
        let b = self.box_of(self.w.x, self.h.x);
        let (hub, mut act) = (self.hub.clone(), vec![]);
        let tall = self.cfg.look.tall;
        let mut shared = hub.lock();
        let mut cx = Cx { ui: &mut self.ui, s: &mut shared, c: &mut self.cfg, v: &mut self.view, cmd: &self.cmd, act: &mut act };
        cx.ui.enter(b.x, b.y);
        cx.ui.g.turn(0.0, tall, 0.0, 0.0);
        views::season(&mut cx, gap);
        cx.ui.g.pop();
        cx.ui.leave(b.x, b.y);
    }

    /// Dims at night and ends it in the morning. In between, the person's own changes stand.
    pub fn schedule(&mut self) {
        let set = (self.cfg.dim_at, self.cfg.dim_by);
        let night = views::widgets::dark(&self.hub.lock(), self.view.pretend, set.0);
        let Some((dim, slow)) = dusk(&mut self.view.dusk, set, night) else { return };
        if dim == self.view.dim {
            return;
        }
        if self.view.dim == 0.0 {
            self.view.dim_from = f32::MAX;
        }
        self.view.dim = dim;
        let c = &self.cfg;
        let _ = self.cmd.night.send(crate::night::Look { night: c.night, warmth: c.warmth, mono: c.mono, dim, slow });
    }

    /// Ends the extra dimming when the screen is made brighter elsewhere, such as with the keyboard.
    fn undim(&mut self) {
        if self.view.dim == 0.0 {
            return;
        }
        let Some(b) = self.hub.lock().sys.brightness else { return };
        if b > self.view.dim_from + 0.015 && self.ui.now - self.view.want[0].1 > 4.0 {
            self.view.dim = 0.0;
            let c = &self.cfg;
            let _ = self.cmd.night.send(crate::night::Look { night: c.night, warmth: c.warmth, mono: c.mono, dim: 0.0, slow: false });
        }
        self.view.dim_from = self.view.dim_from.min(b);
    }

    /// Draws everything except starting and presenting the frame. Returns actions to carry out.
    pub fn draw(&mut self) -> Vec<Action> {
        let mut act = vec![];
        self.ui.moving = false;
        self.ui.calm = 0.0;
        self.view.gap = None;
        self.ui.live = None;
        self.view.sending = self.view.share.as_ref().and_then(|s| s.progress()).or(self.hub.lock().lan.progress());
        self.ui.hand = false;
        self.ui.th = views::theme(&self.cfg);
        self.ui.g.glass = self.cfg.look.glass > 0.0;
        self.ui.g.light = self.cfg.surface == views::WHITE;
        if let Some((end, _)) = self.view.timer {
            if self.ui.now >= end {
                self.view.timer = None;
                self.view.timer_rang = Some(self.ui.now);
                views::board::show(&self.cfg, &mut self.view, views::board::Panel::Timer);
                let _ = self.cmd.audio.send(AudioCmd::TestSpeakers);
                self.set_open(true);
            }
        }
        self.undim();
        self.knobs();
        self.notes();
        let gliding = self.motion();
        self.ui.moving |= gliding;
        self.ui.g.glide = gliding;
        self.view.gliding = gliding;
        self.view.wake = None;
        if self.noting() {
            self.view.wake_in((self.note_end - self.ui.now) as f32 + 0.01);
        }
        if self.turning() {
            self.view.wake_in((self.knob_end - self.ui.now) as f32 + 0.01);
        }
        self.ask_words();
        self.ask_festival();
        let b = self.box_of(self.w.x.max(40.0), self.h.x.max(4.0));
        let target = self.box_of(self.w.target, self.h.target);
        // How open the shape is, 0 to 1.
        // Height counts too, because a closed notch with lyrics on it is wide.
        let ih = self.rest_h();
        let p = ((self.w.x - 397.0) / (W - 397.0)).min((self.h.x - ih) / (Tab::Music.height() - ih)).clamp(0.0, 1.0);
        let (f, free) = (self.full(b.h), loose(self.float));
        let hung = 7.0 + 19.0 * f + 36.0 * p;
        let rad = (hung + (ih / 2.0 + 21.0 * p - hung) * free) * self.cfg.look.round;
        // Where it meets the screen's edge it curves outward, and once off the edge it is round there as well.
        let flare = (3.0 + 7.0 * f + 6.0 * p) * (1.0 - self.float / 0.35).max(0.0);
        let th = self.ui.th;
        // A notch starts just above the screen, which hides the outline along its top edge.
        let up = 2.0 * (1.0 - free);
        let key = [b.x, b.y - up, b.w, b.h + up, rad, flare, rad * free];
        let geo = match &self.outline {
            Some((k, g)) if *k == key => g.clone(),
            _ => {
                let Ok(g) = self.ui.g.island(r(key[0], key[1], key[2], key[3]), rad, flare, rad * free) else { return act };
                self.outline = Some((key, g.clone()));
                g
            }
        };
        // A notch that is all film has no colour of its own.
        let filled = std::mem::take(&mut self.view.filled) && self.idle >= 1.0 && !gliding && p == 0.0;
        if !filled {
            self.ui.g.fill_geo(&geo, th.bg.a(1.0 - self.cfg.look.glass));
        }

        let hub = self.hub.clone();
        let mut shared = hub.lock();
        let tab = self.shown;
        let idle_a = self.idle * (1.0 - smooth(0.02, 0.3, p)) * smooth(0.25, 0.9, f);
        let open_a = smooth(0.25, 0.8, p);
        let fade = smooth(0.0, 1.0, self.fade);
        // Coming in, new content rises a little into place.
        let rise = if self.shown == self.view.tab { (1.0 - fade) * 7.0 } else { 0.0 };
        let over = self.over;
        let mouse = self.ui.inp;
        if self.view.settings || over > 0.5 {
            // The settings card covers the panel, except for the tab row.
            if self.ui.inp.y > b.y + 50.0 {
                self.ui.inp = Input { x: -9999.0, y: -9999.0, ..Default::default() };
            }
        }
        let mut cx = Cx { ui: &mut self.ui, s: &mut shared, c: &mut self.cfg, v: &mut self.view, cmd: &self.cmd, act: &mut act };
        if open_a > 0.0 {
            // Content keeps its final size and place, and is revealed by the growing shape. Scaling it as well made
            // thin lines and letters shimmer.
            let x0 = WIN_W / 2.0 - W / 2.0;
            // At rest only a full-bleed picture still needs masking to the outline.
            let mask = gliding || open_a < 1.0 || (tab == Tab::Music && cx.c.art_backdrop) || cx.ui.fade(("backdrop", 0), false, 0.0) > 0.0;
            if mask {
                cx.ui.g.layer(Some(&geo), b, open_a);
            }
            cx.ui.enter(x0, b.y);
            if cx.ui.inp.pressed {
                cx.v.press = (cx.ui.inp.x, cx.ui.inp.y);
            }
            let live = self.open && p > 0.6;
            let keep = cx.ui.inp;
            if !live {
                cx.ui.inp = Input { x: -9999.0, y: -9999.0, ..Default::default() };
            }
            views::backdrop(&mut cx, self.h.x, tab);
            views::header(&mut cx);
            if fade < 1.0 {
                cx.ui.g.layer(None, r(0.0, 0.0, W, b.h.max(400.0) + 40.0), fade);
                cx.ui.g.offset(0.0, rise);
            }
            views::body(&mut cx, tab);
            if fade < 1.0 {
                cx.ui.g.pop();
                cx.ui.g.unlayer();
            }
            cx.ui.inp = keep;
            cx.ui.leave(x0, b.y);
            if mask {
                cx.ui.g.unlayer();
            }
        }
        if idle_a > 0.0 {
            // Masking to the outline is costly, and at rest everything fits inside it.
            let mask = gliding || idle_a < 1.0;
            if mask {
                cx.ui.g.layer(Some(&geo), b, idle_a);
            }
            // Contents stay centred while the notch grows out of a slit.
            let y = b.y + ((b.h - ih) / 2.0).min(0.0);
            let tall = cx.c.look.tall;
            let light = cx.ui.g.light;
            if views::whole(cx.s, cx.c) {
                // The picture keeps its size while a smaller shape grows, and grows along with a larger one.
                let w0 = if self.rest_w > 0.0 { self.rest_w } else { b.w };
                let zoom = (b.w / w0).max(b.h / ih).max(1.0);
                let all = r(b.cx() - w0 * zoom / 2.0, y, w0 * zoom, ih * zoom);
                let beats = cx.s.media.as_ref().is_some_and(|m| m.playing) && cx.c.look.song && cx.c.visualizer < 3;
                let beside = if beats { views::Beside::Lively } else { views::Beside::Still };
                let on = views::fill(&mut cx, all, zoom, (!mask).then_some((&geo, key)), beside);
                cx.v.filled = on && !mask;
                // Words on a picture are light, with a little shade, on a white notch too.
                (cx.ui.g.light, cx.ui.g.shade) = (light && !on, on);
            }
            cx.ui.enter(b.x, y);
            cx.ui.g.turn(0.0, tall, 0.0, 0.0);
            views::idle(&mut cx, b.w / tall);
            cx.ui.g.pop();
            cx.ui.leave(b.x, y);
            (cx.ui.g.light, cx.ui.g.shade) = (light, false);
            if mask {
                cx.ui.g.unlayer();
            }
        }
        let note_a = self.note_a * smooth(0.35, 0.95, b.h / views::notice::HEIGHT);
        if let Some((n, w)) = self.note.as_ref().filter(|_| note_a > 0.0 && !self.open) {
            let mask = gliding || note_a < 1.0;
            if mask {
                cx.ui.g.layer(Some(&geo), b, note_a);
            }
            // It keeps its own size and place while the notch grows around it.
            let (x, y) = (WIN_W / 2.0 - w / 2.0, b.y + (b.h - views::notice::HEIGHT).min(0.0) * 0.5);
            cx.ui.enter(x, y);
            views::notice::draw(&mut cx, n, *w);
            cx.ui.leave(x, y);
            if mask {
                cx.ui.g.unlayer();
            }
        }
        let knob_a = self.knob_a * smooth(0.35, 0.95, b.h / IDLE_H);
        if let Some(k) = self.knob.filter(|_| knob_a > 0.0 && !self.open) {
            let mask = gliding || knob_a < 1.0;
            if mask {
                cx.ui.g.layer(Some(&geo), b, knob_a);
            }
            let (x, y) = (WIN_W / 2.0 - views::notice::KNOB_W / 2.0, b.y + (b.h - IDLE_H).min(0.0) * 0.5);
            cx.ui.enter(x, y);
            views::notice::level_bar(&mut cx, k, self.knob_v);
            cx.ui.leave(x, y);
            if mask {
                cx.ui.g.unlayer();
            }
        }
        // A hairline of progress along the closed island while files move.
        if let Some(q) = cx.v.sending.filter(|_| p == 0.0) {
            let side = 12.0 + 24.0 * f;
            let t = r(b.x + side, b.y + b.h - 5.5, b.w - side * 2.0, 2.6);
            cx.ui.g.rect(t, 1.3, FG.a(0.18));
            cx.ui.g.rect(r(t.x, t.y, (t.w * q).max(2.6), t.h), 1.3, GREEN);
        }
        // On the slit, amber for a waiting reminder and red while OBS records or streams.
        if f < 1.0 && p == 0.0 && cx.v.sending.is_none() {
            let bell = cx.c.reminders.iter().any(|r| r.due <= crate::remind::now());
            let on = |r: &Option<crate::obs::Run>| r.as_ref().is_some_and(|r| !r.paused);
            if bell || on(&cx.s.obs.rec) || on(&cx.s.obs.live) {
                let n = 34.0;
                cx.ui.g.rect(r(b.cx() - n / 2.0, b.y + b.h - 6.0, n, 3.0), 1.5, if bell { hex(0xFFB340) } else { RED }.a(1.0 - f));
            }
        }
        cx.ui.g.stroke_geo(&geo, 1.5, th.edge.a(if cx.c.surface == 0 { 0.55 } else { 0.9 }));
        cx.ui.inp = mouse;
        let x0 = WIN_W / 2.0 - W / 2.0;
        if over > 0.0 {
            let o = OVERLAY;
            cx.ui.enter(x0, b.y + (1.0 - over) * 16.0);
            let ob = r(o.x - 20.0, o.y - 20.0, o.w + 40.0, o.h + 60.0);
            cx.ui.g.layer(None, ob, over);
            views::overlay(&mut cx);
            cx.ui.g.unlayer();
            cx.ui.leave(x0, b.y + (1.0 - over) * 16.0);
        }
        drop(shared);
        // Clicking away from a text field leaves it.
        if self.ui.inp.pressed && self.ui.focus.is_some() && !self.ui.pressing_focus() {
            self.ui.focus = None;
        }
        self.ui.end_frame();
        self.ui.moving |= self.ui.focus.is_some();

        // While moving, take the mouse over the whole path so nothing is cut off.
        let mut a = target;
        if b != target {
            a = a.union(&b);
            a = r(a.x - 16.0, a.y, a.w + 32.0, a.h + 16.0);
        }
        // Up to the very edge, where a quick move of the mouse ends, unless that is a browser's.
        let top = self.brink();
        a = r(a.x - 17.0, top, a.w + 34.0, a.y + a.h + 1.0 - top);
        if over > 0.0 {
            a = a.union(&r(x0 + OVERLAY.x - 14.0, b.y, OVERLAY.w + 28.0, OVERLAY.y + OVERLAY.h + 20.0));
        }
        // Reshaping the clickable area costs a frame, so do it once at the start and once at the end.
        let resting = !gliding;
        self.area = if resting || self.resting { a } else { self.area.union(&a) };
        self.resting = resting;

        let tab = self.open.then_some(self.view.tab);
        if tab != self.view.noted {
            self.view.noted = tab;
            if let Some(t) = tab {
                crate::log::used(t.name());
            }
        }
        if self.view.tab != Tab::Controls {
            self.view.near = None;
        }
        if self.open && self.cfg.keep_place {
            let p = crate::store::Place { tab: format!("{:?}", self.view.tab), page: self.view.page, clips: self.view.clip_tab };
            if p != self.cfg.place {
                self.cfg.place = p;
            }
        }
        let near = self.view.near.filter(|_| self.open);
        if near != self.view.near_on {
            self.view.near_on = near;
            let _ = self.cmd.near.send(crate::near::Ask::Look(near));
        }
        let w = &hub.wants;
        let playing = hub.lock().media.as_ref().is_some_and(|m| m.playing);
        let turned = [
            (&w.mic_level, self.open && self.view.tab == Tab::Calls),
            (&w.agents, self.open),
            (&w.stats, self.open && self.view.tab == Tab::Widgets && views::board::page(&self.cfg, &self.view).contains(&views::board::Panel::Stats)),
            (&w.spectrum, !self.open && !self.slit && playing && self.cfg.visualizer < 3 && self.cfg.look.song),
        ]
        .into_iter()
        .fold(false, |t, (a, on)| (a.swap(on, Relaxed) != on) | t);
        if turned {
            hub.turned();
            let _ = self.cmd.audio.send(AudioCmd::Look);
        }
        act
    }

    /// True when (x, y) in window design units is over the island or its settings card.
    pub fn over(&self, x: f32, y: f32) -> bool {
        let t = self.box_of(self.w.target, self.h.target);
        let b = self.box_of(self.w.x, self.h.x).union(&t);
        let top = if self.brink() > 0.0 { self.brink() } else { -5.0 };
        let grown = r(b.x - 14.0, top, b.w + 28.0, b.y + b.h + 14.0 - top);
        let o = OVERLAY;
        grown.has(x, y) || (self.view.settings && r(WIN_W / 2.0 - W / 2.0 + o.x, o.y, o.w, o.h + 24.0).has(x, y))
    }
}

/// What the night dimming should do now, if anything: how far to dim, and whether to take its time.
fn dusk(state: &mut (Option<bool>, (usize, usize), bool), set: (usize, usize), night: bool) -> Option<(f32, bool)> {
    let (was, old, ours) = *state;
    let was = was.filter(|_| set == old);
    if was == Some(night) {
        return None;
    }
    *state = (Some(night), set, night);
    match night {
        true => Some((views::widgets::DIMS[set.1.min(2)], was.is_some())),
        false => ours.then_some((0.0, was.is_some())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::widgets::DIMS;

    #[test]
    fn night_dimming_acts_only_when_something_changes() {
        let mut s = (None, (0, 0), false);
        assert_eq!(dusk(&mut s, (2, 1), false), None, "started by day");
        assert_eq!(dusk(&mut s, (2, 1), true), Some((DIMS[1], true)), "evening, slowly");
        assert_eq!(dusk(&mut s, (2, 1), true), None, "own changes stand");
        assert_eq!(dusk(&mut s, (2, 2), true), Some((DIMS[2], false)), "chosen in the settings, at once");
        assert_eq!(dusk(&mut s, (2, 2), false), Some((0.0, true)), "morning");
        assert_eq!(dusk(&mut s, (2, 2), false), None);
        dusk(&mut s, (2, 2), true);
        assert_eq!(dusk(&mut s, (0, 2), false), Some((0.0, false)), "switched off at night");
        let mut s = (None, (0, 0), false);
        assert_eq!(dusk(&mut s, (2, 1), true), Some((DIMS[1], false)), "started at night");
    }
}
