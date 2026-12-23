//! Three short cards for someone who has just installed it.

use super::*;
use crate::anim::smooth;

pub const HEIGHT: f32 = 384.0;
const PIC: R = r(215.0, 58.0, 320.0, 148.0);
const LOOP: f64 = 4.2;

pub fn open(c: &Config) -> bool {
    !c.welcomed
}

pub fn draw(cx: &mut Cx) {
    let n = cx.v.welcome.min(2);
    let (head, a, b) = [
        ("Rest the mouse here to open it", "Move away and it closes. With a large window open it shrinks", "to a thin line at the top, out of your way."),
        ("Drop files on it", "They wait on the Shelf until you drag them out again,", "or send them to your phone with a code."),
        ("Which city are you in?", "For the weather, sunset and local festivals. Only the city goes to", "Open-Meteo, the weather service. You can leave this empty."),
    ][n];
    if n < 2 {
        scene(cx, n == 1);
    } else {
        city(cx);
    }
    cx.ui.g.text(head, r(30.0, 218.0, 690.0, 36.0), St(25.0, 600, false), FG, Al::C);
    cx.ui.g.text(a, r(30.0, 255.0, 690.0, 26.0), T19, FG.a(0.75), Al::C);
    cx.ui.g.text(b, r(30.0, 281.0, 690.0, 26.0), T19, FG.a(0.75), Al::C);
    for i in 0..3 {
        let on = cx.ui.fade(("welcomedot", i), i == n, 16.0);
        cx.ui.g.circle(W / 2.0 - 16.0 + 16.0 * i as f32, 344.0, 3.5, FG.a(0.22 + 0.7 * on));
    }
    let mut done = false;
    if n < 2 && cx.ui.pill(("welcome", 0), r(30.0, 323.0, 96.0, 42.0), "Skip", false, T20) {
        done = true;
    }
    // Named "keep" so that pressing it does not throw away a city that is still being typed.
    let next = r(W - 30.0 - 120.0, 323.0, 120.0, 42.0);
    if cx.ui.pill(("keep", 700), next, if n < 2 { "Next" } else { "Done" }, true, T20) {
        if n < 2 {
            cx.v.welcome += 1;
        } else {
            let typed = cx.ui.focus_buf.trim().to_string();
            if cx.ui.focus == Some(CITY) && !typed.is_empty() {
                set_city(cx, typed);
            }
            done = true;
        }
    }
    if done {
        cx.ui.focus = None;
        cx.c.welcomed = true;
    }
}

const CITY: Id = ("welcomecity", 0);
fn set_city(cx: &mut Cx, t: String) {
    cx.c.city = t.clone();
    cx.s.weather = None;
    let _ = cx.cmd.ask.send(Ask::City(t));
}

fn city(cx: &mut Cx) {
    let field = r(PIC.x, PIC.y + 26.0, PIC.w, 50.0);
    if let Some(t) = cx.ui.field(CITY, field, "City").filter(|t| !t.is_empty()) {
        set_city(cx, t);
    }
    let line = r(PIC.x + 16.0, PIC.y + 86.0, PIC.w - 32.0, 36.0);
    let s = match &cx.s.weather {
        Some(Ok(w)) => format!("{}  {}°", w.place, w.temp.round()),
        Some(Err(e)) => e.clone(),
        None if !cx.c.city.is_empty() => "Looking\u{2026}".into(),
        None => "Type it and press Enter".into(),
    };
    let known = matches!(cx.s.weather, Some(Ok(_)));
    cx.ui.g.text(&s, line, if known { T21M } else { T20 }, if known { FG } else { DIM }, Al::C);
}

/// A tiny screen on which a pointer opens the notch, or carries a file to it.
fn scene(cx: &mut Cx, file: bool) {
    let t = (cx.ui.now % LOOP) as f32;
    cx.ui.live(PIC);
    let g = &mut cx.ui.g;
    g.rect(PIC, 22.0, hex(0x2C4A6E));
    // A taskbar, so that it reads as a screen.
    g.rect(r(PIC.cx() - 62.0, PIC.y + PIC.h - 22.0, 124.0, 14.0), 7.0, hex(0xFFFFFF).a(0.14));
    // There, a rest, and back again.
    let there = smooth(0.3, 1.3, t);
    let back = smooth(3.0, 3.8, t);
    let grown = smooth(1.35, 1.75, t) * (1.0 - smooth(3.15, 3.5, t));
    let (w, h) = (74.0 + 116.0 * grown, 15.0 + 47.0 * grown);
    let n = r(PIC.cx() - w / 2.0, PIC.y - 6.0, w, h + 6.0);
    g.rect(n, 7.0 + 6.0 * grown, hex(0x0C0C0C));
    let inside = smooth(0.7, 1.0, grown);
    if inside > 0.0 {
        for i in 0..3 {
            let b = r(PIC.cx() - 68.0 + 48.0 * i as f32, PIC.y + 16.0, 40.0, 34.0);
            let last = file && i == 2;
            // The dropped file takes the free place.
            let full = if last { smooth(2.1, 2.4, t) } else { 1.0 };
            g.rect(b, 9.0, hex(0xFFFFFF).a((if file { 0.08 } else { 0.16 }) * inside));
            if file {
                g.icon(icons::FILE, b.cx(), b.cy(), 19.0, FG.a(0.9 * inside * full));
            }
        }
    }
    let k = there * (1.0 - back);
    let (sx, sy) = (PIC.x + 262.0, PIC.y + 116.0);
    let (tx, ty) = if file { (PIC.cx() + 48.0, PIC.y + 32.0) } else { (PIC.cx() + 6.0, PIC.y + 9.0) };
    let (x, y) = (sx + (tx - sx) * k, sy + (ty - sy) * k);
    if file {
        let a = smooth(0.0, 0.25, t) * (1.0 - smooth(2.05, 2.3, t));
        g.icon(icons::FILE, x - 2.0, y - 2.0, 26.0, FG.a(a));
    }
    g.icon(icons::POINTER, x + 9.0, y + 10.0, 22.0, hex(0x10151C));
    g.icon(icons::POINTER, x + 8.0, y + 9.0, 20.0, hex(0xFFFFFF));
}
