//! Living backgrounds for the widget cards. The light follows the time of day and the weather comes on top,
//! so rain in the morning falls through a morning sky. Each is a pure function of time.
//! The lake and the weather are shaders, in `scenes/scenes.hlsl`.

use super::season::{rnd, still, spread};
use super::*;
use crate::gfx::{Scene, Shown};
use crate::anim::smooth;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sort {
    Clear,
    Partly,
    Cloudy,
    Fog,
    Rain,
    Snow,
    Storm,
}
use Sort::*;

/// Kind of weather and its strength, from the service's code.
pub fn sort(code: u32) -> (Sort, f32) {
    match code {
        0 | 1 => (Clear, 0.0),
        2 => (Partly, 0.0),
        45 | 48 => (Fog, 0.0),
        51..=57 => (Rain, 0.35),
        61 | 66 | 80 => (Rain, 0.6),
        58..=67 | 81 | 82 => (Rain, 1.0),
        71 | 77 | 85 => (Snow, 0.5),
        72..=76 | 86 => (Snow, 1.0),
        95..=99 => (Storm, 1.0),
        _ => (Cloudy, 0.0),
    }
}

/// The sun's height from -1 to 1, and how far along the sun, or at night the moon, is on its way. Minutes after midnight.
fn course(m: i32, (rise, set): (i32, i32)) -> (f32, f32) {
    let (m, rise, set) = (m as f32, rise as f32, set as f32);
    if (rise..set).contains(&m) {
        let p = (m - rise) / (set - rise);
        return ((p * PI).sin(), p);
    }
    // From sunset, across midnight, to sunrise.
    let p = ((m - set).rem_euclid(1440.0) / (1440.0 - set + rise).max(1.0)).clamp(0.0, 1.0);
    (-(p * PI).sin(), p)
}

/// Seconds for the scenes; stands still when Windows' animations are off or the battery is low.
fn beat(cx: &mut Cx, fps: f32) -> f32 {
    if still(cx).is_some() {
        return 5.2;
    }
    let c = 1.0 / fps;
    cx.ui.calm = if cx.ui.calm > 0.0 { cx.ui.calm.min(c) } else { c };
    (cx.ui.now % 7200.0) as f32
}

/// Rounds off whatever was drawn in a card by painting the panel's colour over its corners.
fn corners(g: &Gfx, b: R, rad: f32, bg: Col) {
    for (sx, sy, x, y) in [(1.0, 1.0, b.x, b.y), (-1.0, 1.0, b.x + b.w, b.y), (1.0, -1.0, b.x, b.y + b.h), (-1.0, -1.0, b.x + b.w, b.y + b.h)] {
        let mut p = vec![(x - sx, y - sy), (x + sx * rad, y - sy)];
        p.extend((0..=12).map(|i| i as f32 / 12.0 * PI / 2.0).map(|a| (x + sx * rad * (1.0 - a.sin()), y + sy * rad * (1.0 - a.cos()))));
        p.push((x - sx, y + sy * rad));
        g.fill_poly(&p, bg);
    }
}

/// Keeps what is drawn inside a card, until `end`. On a see-through notch its corners cannot be painted over.
fn begin(g: &Gfx, b: R) -> bool {
    if g.glass {
        if let Ok(o) = g.island(b, 28.0, 0.0, 28.0) {
            g.layer(Some(&o), b, 1.0);
            return true;
        }
    }
    g.clip(b);
    false
}
fn end(g: &Gfx, b: R, bg: Col, masked: bool) {
    if masked {
        return g.unlayer();
    }
    g.unclip();
    corners(g, b, 28.0, bg);
}

/// A card's living picture, drawn by the graphics chip.
fn scene(cx: &mut Cx, which: Scene, b: R, m: i32, sun: (i32, i32), (kind, force): (f32, f32)) {
    let t = beat(cx, 30.0);
    let (e, p) = course(m, sun);
    let a = 0.4 * b.w / b.h;
    let x = a * (2.0 * p - 1.0);
    // Below the horizon the other one waits where it last was.
    let c = [0.0, 0.0, t, t * 0.05, e, m as f32 / 1440.0, kind, force, x, -0.05 + 0.61 * e, x, -0.05 - 0.61 * e];
    let shown = cx.ui.g.scene(which, b, 28.0, c);
    // The first time takes a moment. Then the picture fades in over its own colours.
    let id = ("scene", which as usize);
    if shown == Shown::Soon {
        cx.ui.fades.insert(id, 0.0);
    }
    let a = cx.ui.fade(id, shown == Shown::Yes, 9.0);
    if shown == Shown::Soon {
        cx.ui.calm = 1.0 / 60.0;
    }
    if a < 1.0 {
        let (top, low) = if e > 0.0 { (hex(0x2C5C93), hex(0x3D6B78)) } else { (hex(0x0B1024), hex(0x141B33)) };
        cx.ui.g.gradient(b, 28.0, (0.0, b.y), (0.0, b.y + b.h), &[(0.0, top.a(1.0 - a)), (1.0, low.a(1.0 - a))]);
    }
}
/// The clock's lake.
pub fn lake(cx: &mut Cx, b: R, m: i32, sun: (i32, i32)) {
    scene(cx, Scene::Lake, b, m, sun, (0.0, 0.0));
    // Keeps the words readable on a bright sky and on the water.
    cx.ui.g.gradient(b, 28.0, (0.0, b.y), (0.0, b.y + b.h), &[(0.0, hex(0).a(0.34)), (0.5, hex(0).a(0.06)), (1.0, hex(0).a(0.42))]);
}
/// Warm enough, in degrees, for the camel.
const HOT: f32 = 33.0;
/// Which plain to show, and the number its shader knows the weather by.
fn plain(code: u32, temp: f32) -> (Scene, f32) {
    match sort(code).0 {
        Clear | Partly if temp >= HOT => (Scene::Hot, 7.0),
        k @ (Clear | Partly | Cloudy) => (Scene::Mild, k as i32 as f32),
        k @ (Rain | Storm) => (Scene::Wet, k as i32 as f32),
        k @ (Snow | Fog) => (Scene::Chill, k as i32 as f32),
    }
}
/// An open plain with the animals that like the weather there: frogs in the rain, a camel in the heat.
pub fn weather(cx: &mut Cx, b: R, m: i32, sun: (i32, i32), code: u32, temp: f32) {
    let (place, kind) = plain(code, temp);
    scene(cx, place, b, m, sun, (kind, sort(code).1));
    cx.ui.g.gradient(b, 28.0, (0.0, b.y), (0.0, b.y + b.h), &[(0.0, hex(0).a(0.26)), (0.5, hex(0).a(0.04)), (0.68, hex(0).a(0.12)), (1.0, hex(0).a(0.62))]);
}

/// A liquid filled to `level`, with waves on top.
fn liquid(g: &Gfx, b: R, level: f32, t: f32, c: Col) {
    for (k, a) in [(0.0, 0.16), (2.2, 0.2)] {
        let y = |x: f32| b.y + b.h * (1.0 - level) + ((x - b.x) * 0.035 + t * (1.3 + k * 0.2) + k).sin() * 3.2 * (1.0 - (level * 2.0 - 1.0).powi(8));
        let mut p: Vec<_> = (0..=42).map(|i| b.x + b.w * i as f32 / 42.0).map(|x| (x, y(x))).collect();
        p.extend([(b.x + b.w, b.y + b.h + 1.0), (b.x, b.y + b.h + 1.0)]);
        g.fill_poly(&p, c.a(a));
    }
}

/// The battery card fills like a tank; charging sends bubbles up.
pub fn tank(cx: &mut Cx, b: R, level: f32, charging: bool, c: Col) {
    let t = beat(cx, 41.0);
    cx.card(b);
    let bg = cx.ui.th.bg;
    let g = &cx.ui.g;
    let m = begin(g, b);
    liquid(g, b, level, t, c);
    if charging {
        let high = b.h * level;
        for i in 0..12 {
            let p = spread(i) + t * (0.12 + 0.12 * rnd(i, 1));
            let q = p.fract();
            let x = b.x + b.w * rnd(i, 5 + p as i32) + (t * 1.7 + i as f32).sin() * 3.0;
            let a = (q * PI).sin();
            g.circle(x, b.y + b.h - q * high, 1.5 + 2.6 * rnd(i, 2), c.mix(FG, 0.5).a(0.34 * a));
        }
    }
    end(g, b, bg, m);
}

/// To-dos drift up and tick themselves off; when everything is done, they celebrate.
pub fn ticks(cx: &mut Cx, b: R, done: bool) {
    const HUES: [Col; 5] = [hex(0xFFB340), hex(0xFF5E7A), hex(0x5AC8FA), hex(0xB58CFF), GREEN];
    let t = beat(cx, 41.0);
    let (card, bg) = (cx.ui.th.card, cx.ui.th.bg);
    let g = &cx.ui.g;
    g.gradient(b, 28.0, (b.x, b.y), (b.x + b.w, b.y + b.h), &[(0.0, card.mix(hex(0x5B7CFF), 0.2)), (1.0, card.mix(hex(0x9B6BFF), 0.07))]);
    let m = begin(g, b);
    for i in 0..9 {
        let p = spread(i) + t * (0.045 + 0.03 * rnd(i, 1));
        let (n, q) = (p as i32, p.fract());
        let x = b.x + b.w * (0.08 + 0.84 * rnd(i, 10 + n)) + (t * 0.7 + i as f32).sin() * 5.0;
        let y = b.y + b.h + 10.0 - q * (b.h + 20.0);
        let z = 6.0 + 4.0 * rnd(i, 3);
        let a = (q * PI).sin() * if done { 0.5 } else { 0.2 };
        let c = if done { HUES[(i + n) as usize % 5] } else { hex(0xB9C6FF) };
        g.ring(x, y, z, 1.4, c.a(a));
        let k = smooth(0.35, 0.5, q);
        if k > 0.0 {
            let at = |u: f32, v: f32| (x + u * z, y + v * z);
            g.line(&[at(-0.42, 0.02), at(-0.42 + 0.3 * k, 0.02 + 0.32 * k), at(-0.12 + 0.55 * k, 0.34 - 0.66 * k)], 1.6, c.a(a * k));
        }
    }
    end(g, b, bg, m);
}

/// A dial behind the timer. While it runs the card empties with the time left.
pub fn dial(cx: &mut Cx, b: R, left: Option<(f32, f32)>, rang: bool) {
    let t = beat(cx, 60.0);
    let amber = hex(0xFFB340);
    cx.card(b);
    let bg = cx.ui.th.bg;
    let g = &cx.ui.g;
    let m = begin(g, b);
    let (x, y, rad) = (b.x + b.w - 52.0, b.y + 50.0, 104.0);
    if rang {
        let a = 0.5 + 0.5 * (t * 3.0).sin();
        g.glow(b.cx(), b.y + 106.0, 90.0 + 26.0 * a, amber.a(0.1 + 0.16 * a));
    }
    let (lit, secs) = match left {
        Some((secs, part)) => {
            liquid(g, b, part, t, amber);
            (0.34, -secs)
        }
        None => (0.13, t % 60.0),
    };
    let c = if left.is_some() { amber } else { FG };
    for i in 0..60 {
        let a = i as f32 / 60.0 * TAU;
        let l = if i % 5 == 0 { 11.0 } else { 5.0 };
        // Ticks light up as the hand passes.
        let near = 1.0 - ((secs - i as f32).rem_euclid(60.0) / 9.0).min(1.0);
        g.line(&[(x + a.sin() * (rad - l), y - a.cos() * (rad - l)), (x + a.sin() * rad, y - a.cos() * rad)], if i % 5 == 0 { 2.0 } else { 1.2 }, c.a(lit * (0.6 + near)));
    }
    let a = secs / 60.0 * TAU;
    g.line(&[(x - a.sin() * 12.0, y + a.cos() * 12.0), (x + a.sin() * (rad - 16.0), y - a.cos() * (rad - 16.0))], 2.2, c.a(lit * 1.5));
    g.circle(x, y, 4.0, c.a(lit * 1.8));
    end(g, b, bg, m);
}

#[cfg(test)]
mod tests {
    use super::*;
    const SUN: (i32, i32) = (390, 1100);

    #[test]
    fn the_sun_keeps_its_course() {
        assert_eq!(course(745, SUN), (1.0, 0.5), "halfway through the day");
        assert!(course(25, SUN).0 < -0.99, "halfway through the night");
        for m in [391, 1099, 389, 1101] {
            assert!(course(m, SUN).0.abs() < 0.02, "{m}: on the horizon");
        }
        assert!(course(700, (-9000, 9000)).0 > 0.9, "midnight sun");
        assert!(course(1, (9000, 9001)).0 <= 0.0 && course(700, (9000, 9001)).0 < 0.0, "polar night");
    }

    #[test]
    fn the_camel_needs_heat_and_sun() {
        assert_eq!(plain(0, 38.0), (Scene::Hot, 7.0));
        assert_eq!(plain(0, 24.0), (Scene::Mild, 0.0));
        assert_eq!(plain(65, 38.0), (Scene::Wet, 4.0));
        assert_eq!([3, 45, 75, 95].map(|c| plain(c, 10.0).1), [2.0, 3.0, 5.0, 6.0]);
    }

    #[test]
    fn every_code_has_weather() {
        assert_eq!([0, 2, 3, 48, 53, 65, 75, 96].map(|c| sort(c).0), [Clear, Partly, Cloudy, Fog, Rain, Rain, Snow, Storm]);
        assert!(sort(51).1 < sort(61).1 && sort(61).1 < sort(82).1);
    }
}
