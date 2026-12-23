//! What the closed notch slides out to say: a message, or a device that connected.

use super::*;
use crate::notify::{Face, Notice};

pub const HEIGHT: f32 = 84.0;
const TEXT: f32 = 84.0;
const RING: f32 = 96.0;

fn level(n: &Notice) -> Option<u8> {
    match n.face {
        Face::Device(_, l) => l,
        _ => None,
    }
}

/// As wide as its words need, within reason.
pub fn width(g: &mut Gfx, n: &Notice) -> f32 {
    let words = g.measure(&n.title, T21M).max(g.measure(&n.text, T19));
    (TEXT + words + if level(n).is_some() { RING } else { 34.0 }).clamp(410.0, 660.0)
}

pub fn draw(cx: &mut Cx, n: &Notice, w: f32) {
    let cy = HEIGHT / 2.0;
    let pic = r(18.0, cy - 25.0, 50.0, 50.0);
    match &n.face {
        Face::App(Some(i)) => cx.ui.g.image(i, pic.inset(3.0), 10.0, 1.0),
        f => {
            let (icon, c) = match f {
                Face::Device(k, _) => (nearby::icon(*k), BLUE.mix(FG, 0.35)),
                Face::App(_) => (icons::BELL, FG),
                Face::Own => (icons::CHECK, GREEN),
            };
            cx.ui.g.rect(pic, 15.0, c.a(0.16));
            cx.ui.g.icon(icon, pic.cx(), pic.cy(), 26.0, c);
        }
    }
    let mut right = w - 26.0;
    if let Some(p) = level(n) {
        // A small battery that is as full as the device's.
        let c = if p <= 20 { RED } else { GREEN };
        let s = format!("{p}%");
        let st = St(20.0, 600, false);
        let tw = cx.ui.g.measure(&s, st);
        cx.ui.g.text(&s, r(right - tw - 2.0, 0.0, tw + 4.0, HEIGHT), st, FG, Al::R);
        let b = r(right - tw - 44.0, cy - 8.0, 30.0, 16.0);
        cx.ui.g.stroke(b, 5.0, 1.5, FG.a(0.45));
        cx.ui.g.rect(r(b.x + b.w + 1.5, cy - 3.0, 2.0, 6.0), 1.0, FG.a(0.45));
        cx.ui.g.rect(r(b.x + 3.0, b.y + 3.0, ((b.w - 6.0) * p as f32 / 100.0).max(2.0), b.h - 6.0), 2.5, c);
        right = b.x - 14.0;
    }
    let room = right - TEXT;
    if n.text.is_empty() {
        return cx.ui.g.text_fade(&n.title, r(TEXT, 0.0, room, HEIGHT), T21M, FG);
    }
    cx.ui.g.text_fade(&n.title, r(TEXT, 14.0, room, 28.0), T21M, FG);
    cx.ui.g.text_fade(&n.text, r(TEXT, 42.0, room, 28.0), T19, FG.a(0.72));
}
