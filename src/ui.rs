//! Immediate-mode controls: hit testing, hover fades and text fields.

use crate::anim::ease;
use crate::gfx::*;
use crate::icons;
use std::collections::HashMap;

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub x: f32,
    pub y: f32,
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
    pub right: bool,
    pub wheel: f32,
}

#[derive(Default, Clone, Copy)]
pub struct Hit {
    pub hover: bool,
    pub held: bool,
    pub pressed: bool,
    pub clicked: bool,
    pub right: bool,
    /// Hover fade, 0 to 1.
    pub t: f32,
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub bg: Col,
    pub card: Col,
    pub edge: Col,
    pub accent: Col,
    /// What is switched on or chosen.
    pub mark: Col,
}

pub const FG: Col = hex(0xF2F0EC);
pub const DIM: Col = hex(0x9A9894);
pub const FAINT: Col = hex(0x6E6D6A);
pub const DARK: Col = hex(0x151515);
pub const GREEN: Col = hex(0x35E065);
pub const RED: Col = hex(0xFF453A);
pub const BLUE: Col = hex(0x1E8BF5);

pub type Id = (&'static str, usize);

pub struct Ui {
    pub g: Gfx,
    pub inp: Input,
    pub dt: f32,
    pub now: f64,
    /// Advances in whole refreshes, so repeating motion has no jitter.
    pub beat: f32,
    /// Seconds until a slow background scene wants its next frame; 0 for none.
    pub calm: f32,
    pub th: Theme,
    /// Set by anything that needs another frame soon.
    pub moving: bool,
    /// Pixels that keep changing while everything else rests: left, top, right, bottom.
    pub live: Option<[i32; 4]>,
    pub hand: bool,
    active: Option<Id>,
    pub fades: HashMap<Id, f32>,
    pub focus: Option<Id>,
    pub focus_buf: String,
    pub typed: Vec<char>,
    pub scroll: HashMap<&'static str, (f32, f32)>,
}

impl Ui {
    pub fn new(g: Gfx, th: Theme) -> Ui {
        Ui { g, inp: Input::default(), dt: 0.0, now: 0.0, beat: 0.0, calm: 0.0, th, moving: false, live: None, hand: false, active: None, fades: HashMap::new(), focus: None, focus_buf: String::new(), typed: vec![], scroll: HashMap::new() }
    }

    /// Asks for frames that redraw just this area, for motion that repeats or runs on.
    pub fn live(&mut self, b: R) {
        let n = self.g.pixels(b);
        self.live = Some(self.live.map_or(n, |o| [o[0].min(n[0]), o[1].min(n[1]), o[2].max(n[2]), o[3].max(n[3])]));
    }

    /// Moves both drawing and the mouse to a local origin.
    pub fn enter(&mut self, x: f32, y: f32) {
        self.g.offset(x, y);
        self.inp.x -= x;
        self.inp.y -= y;
    }
    pub fn leave(&mut self, x: f32, y: f32) {
        self.g.pop();
        self.inp.x += x;
        self.inp.y += y;
    }

    pub fn end_frame(&mut self) {
        if self.inp.released {
            self.active = None;
        }
        self.typed.clear();
    }

    /// True when the control being pressed is the focused text field, or just gave focus away.
    pub fn pressing_focus(&self) -> bool {
        self.active.is_some() && (self.active == self.focus || self.active.is_some_and(|a| a.0 == "keep"))
    }

    pub fn dragging(&self) -> bool {
        self.active.is_some()
    }

    pub fn fade(&mut self, id: Id, on: bool, rate: f32) -> f32 {
        let to = on as i32 as f32;
        let e = self.fades.entry(id).or_insert(0.0);
        *e = ease(*e, to, rate, self.dt);
        if *e != to {
            self.moving = true;
        }
        *e
    }

    pub fn hit(&mut self, id: Id, b: R) -> Hit {
        let hover = b.has(self.inp.x, self.inp.y);
        let mut h = Hit { hover, ..Default::default() };
        if hover {
            self.hand = true;
            if self.inp.pressed {
                self.active = Some(id);
                h.pressed = true;
            }
            h.right = self.inp.right;
        }
        h.held = self.active == Some(id);
        h.clicked = h.held && self.inp.released && hover;
        h.t = self.fade(id, hover || h.held, 16.0);
        h
    }

    /// A text button. `on` gives the bright, selected look.
    pub fn pill(&mut self, id: Id, b: R, s: &str, on: bool, st: St) -> bool {
        let h = self.hit(id, b);
        let sel = self.fade((id.0, id.1 + 10_000), on, 18.0);
        let bg = FG.a(0.07 + 0.09 * h.t).mix(self.th.mark, sel);
        self.g.rect(b, b.h / 2.0, bg);
        self.g.text(s, b, st, DIM.mix(FG, h.t).mix(DARK, sel), Al::C);
        h.clicked
    }

    /// A bright button with an icon in front of its label.
    pub fn button(&mut self, id: Id, b: R, icon: &'static str, s: &str, bg: Col, fg: Col) -> bool {
        let h = self.hit(id, b);
        self.g.rect(b, b.h / 2.0, bg.mix(hex(0xFFFFFF), h.t * 0.12));
        let st = St(21.0, 500, false);
        let w = self.g.measure(s, st);
        let x = b.cx() - (w + 30.0) / 2.0;
        self.g.icon(icon, x + 10.0, b.cy(), 23.0, fg);
        self.g.text(s, r(x + 30.0, b.y, w + 6.0, b.h), st, fg, Al::L);
        h.clicked
    }

    pub fn icon_button(&mut self, id: Id, cx: f32, cy: f32, icon: &'static str, size: f32) -> bool {
        let b = r(cx - 21.0, cy - 21.0, 42.0, 42.0);
        let h = self.hit(id, b);
        self.g.rect(b, 13.0, FG.a(h.t * 0.12));
        self.g.icon(icon, cx, cy, size, DIM.mix(FG, h.t));
        h.clicked
    }

    /// Horizontal slider: returns the new value while dragged.
    pub fn slide(&mut self, id: Id, b: R) -> (Hit, Option<f32>) {
        let h = self.hit(id, b);
        let v = h.held.then(|| ((self.inp.x - b.x) / b.w).clamp(0.0, 1.0));
        (h, v)
    }

    pub fn focus(&mut self, id: Id, text: &str) {
        self.focus = Some(id);
        self.focus_buf = text.to_string();
        self.typed.clear();
    }

    /// Text field. Returns the text when Enter is pressed.
    pub fn field(&mut self, id: Id, b: R, hint: &str) -> Option<String> {
        self.entry(id, b, hint, None)
    }
    /// The same for a password: shown as dots, taken as typed, and not kept.
    pub fn secret(&mut self, id: Id, b: R, hint: &str, shown: bool) -> Option<String> {
        self.entry(id, b, hint, Some(shown))
    }
    fn entry(&mut self, id: Id, b: R, hint: &str, secret: Option<bool>) -> Option<String> {
        let h = self.hit(id, b);
        if h.clicked && self.focus != Some(id) {
            self.focus(id, "");
        }
        let on = self.focus == Some(id);
        self.g.rect(b, 16.0, self.th.card.mix(FG, 0.08 * h.t));
        self.g.stroke(b.inset(0.75), 16.0, 1.5, self.th.accent.a(if on { 0.8 } else { 0.0 }));
        let st = St(21.0, 400, false);
        let inner = r(b.x + 18.0, b.y, b.w - 36.0, b.h);
        let mut done = None;
        if on {
            for c in std::mem::take(&mut self.typed) {
                match c {
                    '\r' => {
                        done = Some(if secret.is_some() { std::mem::take(&mut self.focus_buf) } else { self.focus_buf.trim().to_string() });
                        self.focus = None;
                        break;
                    }
                    '\u{1b}' => {
                        self.focus = None;
                        break;
                    }
                    '\u{8}' => {
                        self.focus_buf.pop();
                    }
                    c if !c.is_control() && self.focus_buf.chars().count() < 400 => self.focus_buf.push(c),
                    _ => {}
                }
            }
            let buf = if secret == Some(false) { "\u{2022}".repeat(self.focus_buf.chars().count()) } else { self.focus_buf.clone() };
            let w = self.g.measure(&buf, st);
            let shift = (w - inner.w + 4.0).max(0.0);
            self.g.clip(inner);
            self.g.text(&buf, r(inner.x - shift, b.y, w + 40.0, b.h), st, FG, Al::L);
            if self.now.fract() < 0.55 {
                self.g.rect(r(inner.x - shift + w + 1.0, b.cy() - 13.0, 2.0, 26.0), 1.0, self.th.accent);
            }
            self.g.unclip();
        } else {
            self.g.text(hint, inner, st, FAINT, Al::L);
        }
        done
    }

    /// Eased scroll offset for a strip of `content` length seen through `view`.
    pub fn scroller(&mut self, name: &'static str, over: R, content: f32, view: f32, step: f32) -> f32 {
        let max = (content - view).max(0.0);
        let over = over.has(self.inp.x, self.inp.y);
        let e = self.scroll.entry(name).or_insert((0.0, 0.0));
        if over {
            e.1 -= self.inp.wheel * step;
        }
        e.1 = e.1.clamp(0.0, max);
        let n = e.0 + (e.1 - e.0) * (1.0 - (-14.0 * self.dt).exp());
        e.0 = if (n - e.1).abs() < 0.4 { e.1 } else { n };
        if e.0 != e.1 {
            self.moving = true;
        }
        e.0
    }

    /// Round arrows at the ends of a strip, shown when there is more to see.
    pub fn arrows(&mut self, name: &'static str, left: f32, right: f32, cy: f32, content: f32, view: f32, step: f32) {
        let max = (content - view).max(0.0);
        let at = self.scroll.get(name).map_or(0.0, |e| e.1);
        for (i, (show, x, icon, dir)) in [(at > 1.0, left, icons::LEFT, -1.0), (at < max - 1.0, right, icons::RIGHT, 1.0)].into_iter().enumerate() {
            if !show {
                continue;
            }
            let h = self.hit((name, 5000 + i), r(x - 24.0, cy - 24.0, 48.0, 48.0));
            self.g.circle(x, cy, 24.0, hex(0x2A2A2A).mix(hex(0x3C3C3C), h.t).a(0.96));
            self.g.ring(x, cy, 23.5, 1.0, FG.a(0.12));
            self.g.icon(icon, x, cy, 25.0, FG);
            if h.clicked {
                self.scroll.entry(name).or_insert((0.0, 0.0)).1 = (at + dir * step).clamp(0.0, max);
                self.moving = true;
            }
        }
    }
}
