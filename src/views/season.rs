//! Small scenes for the gap in the closed notch, chosen by the date.
//! Each is a pure function of time, so frames can be skipped or paused freely.

use super::everyday::*;
use super::festive::*;
use super::legends::{dragon, duel, onam, vishu};
use super::{sports, tales};
use super::*;
use crate::anim::smooth;
use crate::world::{Fest, Scene, Scene::*, SCENES};
use std::f32::consts::{PI, TAU};

/// The scene for the `decor` setting: 0 off, 1 by date, then a fixed one.
fn chosen(decor: usize, today: Option<Fest>) -> Option<Scene> {
    match decor {
        0 => None,
        1 => today.map(|f| f.1),
        n => SCENES.get(n - 2).copied(),
    }
}

/// Why the scenes stand still, if they do.
pub fn still(cx: &Cx) -> Option<&'static str> {
    if cx.c.always_move {
        return None;
    }
    if cx.s.sys.battery.is_some_and(|(p, ac)| !ac && p <= 20) {
        return Some("Standing still now to save the battery.");
    }
    (!motion_allowed()).then_some("Standing still now, because Windows' own animation effects are off.")
}
/// Windows' own "Animation effects" switch.
fn motion_allowed() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::*;
    let mut on = windows::core::BOOL(1);
    let _ = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    on.as_bool()
}

/// Does a scene play in the closed notch today?
pub fn any(s: &Shared, c: &Config) -> bool {
    chosen(c.decor, s.fest.now).is_some()
}

pub fn season(cx: &mut Cx, b: R) {
    let Some(s) = chosen(cx.c.decor, cx.s.fest.now).filter(|_| b.w > 50.0) else { return };
    let still = still(cx).is_some();
    let t = if still { 5.2 } else { (cx.ui.now % 7200.0) as f32 };
    if !still {
        cx.ui.calm = if matches!(s, Fireworks | Holi | Water | Confetti | Pumpkins | Race | Tire | Rocket | Ball | Heartbeat | Duel | Dragon | Curses | Football | Racers | Ninjas | Sabers | Tennis | Boxing) { 1.0 / 41.0 } else { 1.0 / 33.0 };
    }
    // On a see-through notch nothing can be painted over, so there the whole frame is drawn again.
    let solid = !cx.ui.g.glass;
    cx.v.gap = solid.then(|| (b, cx.ui.g.pixels(r(b.x - 5.0, b.y, b.w + 10.0, b.h))));
    let g = &cx.ui.g;
    // Kept clear of the outline. Painting the background makes this enough for a frame of its own.
    let area = r(b.x - 4.0, b.y + 2.2, b.w + 8.0, b.h - 4.4);
    g.clip(area);
    if solid {
        g.rect(area, 0.0, cx.ui.th.bg);
    }
    match s {
        Snow => snow(g, b, t),
        Fireworks => fireworks(g, b, t),
        Kites => kites(g, b, t),
        Colours => colours(g, b, t, cx.ui.th.bg, cx.s.fest.colours),
        Hearts => hearts(g, b, t),
        Holi => holi(g, b, t),
        Diwali => diwali(g, b, t),
        Lanterns => lanterns(g, b, t),
        Crescent => crescent(g, b, t),
        Eggs => eggs(g, b, t),
        Pumpkins => pumpkins(g, b, t),
        Blossom => blossom(g, b, t),
        Water => water(g, b, t),
        Confetti => confetti(g, b, t),
        Banners => banners(g, b, t, cx.ui.th.bg),
        Leaves => leaves(g, b, t),
        Clover => clover(g, b, t),
        Candles => candles(g, b, t),
        Race => race(g, b, t),
        Tire => tire(g, b, t),
        Rocket => rocket(g, b, t),
        Train => train(g, b, t),
        Plane => plane(g, b, t),
        Ball => ball(g, b, t),
        Fish => fish(g, b, t),
        Campfire => campfire(g, b, t),
        Heartbeat => heartbeat(g, b, t),
        Duel => duel(g, b, t),
        Dragon => dragon(g, b, t),
        Onam => onam(g, b, t),
        Vishu => vishu(g, b, t),
        Curses => tales::curses(g, b, t),
        Ninjas => tales::ninjas(g, b, t),
        Sabers => tales::sabers(g, b, t),
        Football => sports::football(g, b, t),
        Racers => sports::racers(g, b, t),
        Tennis => sports::tennis(g, b, t),
        Boxing => sports::boxing(g, b, t),
    }
    g.unclip();
}

/// A repeatable random number from 0 to 1.
pub fn rnd(a: i32, b: i32) -> f32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFFFF) as f32 / 65535.0
}
/// Even spacing for a handful of things, without an obvious pattern.
pub fn spread(i: i32) -> f32 {
    (i as f32 * 0.618_034).fract()
}
/// Fades things out toward the clock and the icons.
pub fn edge(b: R, x: f32) -> f32 {
    smooth(0.0, 14.0, x - b.x) * smooth(0.0, 14.0, b.x + b.w - x)
}
/// Light around a flame or a flash, brightest in the middle.
pub fn halo(g: &Gfx, x: f32, y: f32, rad: f32, c: Col) {
    for k in 1..=14 {
        g.circle(x, y, rad * (k as f32 / 14.0).powf(1.25), c.a(c.3 / 14.0));
    }
}
/// Soft powder made of a few faint discs.
fn puff(g: &Gfx, x: f32, y: f32, rad: f32, c: Col, a: f32) {
    for k in 1..=4 {
        g.circle(x, y, rad * k as f32 / 4.0, c.a(a * 0.25));
    }
}

fn snow(g: &Gfx, b: R, t: f32) {
    let fall = |from: i32, to: i32| {
        for i in from..to {
            let near = rnd(i, 1);
            let p = spread(i) + t * (7.0 + 9.0 * near) / (b.h + 8.0);
            let y = b.y - 4.0 + p.fract() * (b.h + 8.0);
            let x = b.x + b.w * (spread(i * 3) + rnd(i, 10 + p as i32) * 0.4).fract() + (t * (0.5 + rnd(i, 3)) + i as f32).sin() * 3.5;
            g.circle(x, y, 0.9 + 1.0 * near, FG.a((0.3 + 0.6 * near) * edge(b, x)));
        }
    };
    fall(0, 13);
    let (x, base) = (b.cx(), b.y + b.h - 6.0);
    let hill: Vec<_> = (0..=24).map(|i| i as f32 / 24.0).map(|p| (x - 36.0 + 72.0 * p, b.y + b.h + 1.0 - 9.0 * (p * PI).sin().powi(2))).collect();
    g.rect(r(x - 1.5, base - 5.0, 3.0, 6.0), 0.5, hex(0x7A5236));
    for (k, (w, y, h)) in [(12.5, 4.0, 13.0), (10.0, 12.0, 12.0), (7.0, 19.5, 11.0)].into_iter().enumerate() {
        g.fill_poly(&[(x - w, base - y), (x, base - y - h), (x + w, base - y)], hex(0x1F7A45).mix(hex(0x43B06B), k as f32 / 2.0));
    }
    for (i, (dx, dy, c)) in [(-6.0, 7.0, RED), (4.5, 8.5, hex(0xFFB340)), (-2.0, 14.5, hex(0x5AC8FA)), (4.0, 16.5, RED), (-0.5, 22.5, hex(0xFFB340))].into_iter().enumerate() {
        let a = 0.35 + 0.65 * (0.5 + 0.5 * (t * 1.9 + i as f32 * 2.1).sin());
        g.circle(x + dx, base - dy, 1.4, c.a(a));
    }
    let top = base - 31.0;
    halo(g, x, top, 9.0, hex(0xFFD60A).a(0.4 + 0.12 * (t * 1.6).sin()));
    let star: Vec<_> = (0..10).map(|i| (i as f32 * PI / 5.0 - PI / 2.0, if i % 2 == 0 { 3.8 } else { 1.6 })).map(|(a, d)| (x + a.cos() * d, top + a.sin() * d)).collect();
    g.fill_poly(&star, hex(0xFFD977));
    g.fill_poly(&hill, hex(0xE9EDF5));
    fall(13, 20);
}

/// Sparks thrown from a point: slowed by the air, pulled down, fading. `p` runs 0 to 1.
fn burst(g: &Gfx, b: R, (x, y): (f32, f32), n: i32, reach: f32, p: f32, seed: i32, col: impl Fn(i32) -> Col) {
    let out = 1.0 - (-4.0 * p).exp();
    let a = (1.0 - smooth(0.45, 1.0, p)) * smooth(0.0, 0.04, p);
    for i in 0..n {
        let ang = (i as f32 + rnd(i, seed) * 0.6) / n as f32 * TAU;
        let d = reach * (0.72 + 0.28 * rnd(i, seed + 1));
        let at = |o: f32| (x + ang.cos() * d * o, y + ang.sin() * d * o + 9.0 * p * p);
        let (tip, tail) = (at(out), at((out - 0.22 * (1.0 - p)).max(0.0)));
        let c = col(i);
        let a = a * edge(b, tip.0);
        g.line(&[tail, tip], 1.1, c.a(a * 0.4));
        g.circle(tip.0, tip.1, 1.25, c.mix(FG, 0.35).a(a));
    }
}

fn fireworks(g: &Gfx, b: R, t: f32) {
    const HUES: [Col; 5] = [hex(0xFFB340), hex(0xFF5E7A), hex(0x5AC8FA), hex(0xB58CFF), hex(0x5FE08A)];
    // Three launchers, offset so the sky is rarely empty.
    for k in 0..3 {
        let c = t / 2.7 + k as f32 / 3.0;
        let (n, p) = (c as i32 * 3 + k, c.fract());
        let (x, y) = (b.x + b.w * (0.24 + 0.52 * rnd(n, 5)), b.y + b.h * (0.3 + 0.2 * rnd(n, 6)));
        let hue = HUES[(rnd(n, 7) * 4.99) as usize];
        if p < 0.24 {
            let q = 1.0 - (1.0 - p / 0.24).powi(2);
            let from = b.y + b.h + 2.0;
            let at = from + (y - from) * q;
            g.line(&[(x, at + 7.0 * (1.0 - q) + 1.5), (x, at)], 1.4, hue.mix(FG, 0.5).a(0.85));
        } else {
            let p = (p - 0.24) / 0.76;
            let flash = 1.0 - smooth(0.0, 0.35, p);
            if flash > 0.0 {
                halo(g, x, y, 24.0, hue.a(0.42 * flash));
            }
            burst(g, b, (x, y), 13, 19.0, p, n, |_| hue);
        }
    }
}

fn kites(g: &Gfx, b: R, t: f32) {
    for (i, (px, py, z, c, c2)) in [(0.27, 0.40, 9.5, hex(0xFF5E7A), hex(0xFFB340)), (0.72, 0.31, 7.0, hex(0x5AC8FA), hex(0xE9EDF5))].into_iter().enumerate() {
        let k = i as f32 * 2.3;
        let (x, y) = (b.x + b.w * px + (t * 0.7 + k).sin() * 5.0, b.y + b.h * py + (t * 1.1 + k).sin() * 3.0);
        let a = 0.35 * (t * 0.9 + k).sin() + 0.2;
        let at = |u: f32, v: f32| (x + (u * a.cos() - v * a.sin()) * z, y + (u * a.sin() + v * a.cos()) * z);
        // The string runs down out of the notch.
        let foot = (b.cx() + (px - 0.5) * 12.0, b.y + b.h + 2.0);
        let string: Vec<_> = (0..=12).map(|j| j as f32 / 12.0).map(|p| (x + (foot.0 - x) * p, y + (foot.1 - y) * p + (p * PI).sin() * 4.0)).collect();
        g.line(&string, 0.8, FG.a(0.3));
        g.fill_poly(&[at(0.0, -1.1), at(0.9, 0.0), at(0.0, 1.1), at(-0.9, 0.0)], c);
        g.fill_poly(&[at(0.0, -1.1), at(0.9, 0.0), at(0.0, 0.0)], c2);
        g.fill_poly(&[at(0.0, 1.1), at(-0.9, 0.0), at(0.0, 0.0)], c2);
        let tail: Vec<_> = (0..=8).map(|j| j as f32 / 8.0).map(|p| at((p * 5.0 - t * 4.0).sin() * 0.28 * p, 1.1 + p * 1.1)).collect();
        g.line(&tail, 1.3, c2.a(0.9));
    }
}

/// A waving ribbon in a country's colours, one above the other or side by side.
fn colours(g: &Gfx, b: R, t: f32, bg: Col, list: &str) {
    let side = list.starts_with('/');
    let hues: Vec<Col> = if list.len() < 2 { "OWG" } else { list.trim_start_matches('/') }
        .chars()
        .map(|c| match c {
            'R' => hex(0xE23B44),
            'W' => hex(0xF4F1EA),
            'B' => hex(0x2F62D9),
            'G' => hex(0x2FA84F),
            'Y' => hex(0xFFCB3D),
            'O' => hex(0xFF9A3C),
            'L' => hex(0x74C4F2),
            'M' => hex(0x9C2B45),
            // Black, light enough to be seen on the notch.
            _ => hex(0x4B4B52),
        })
        .collect();
    let n = (b.w / 2.0) as i32;
    let each = 24.6 / hues.len() as f32;
    for i in 0..n {
        let x = b.x + i as f32 * 2.0;
        let p = i as f32 / n as f32;
        let ph = p * 5.6 - t * 1.9;
        let y = b.cy() + ph.sin() * 4.2 + (ph * 0.5 + 1.0).sin() * 1.8;
        // Folds catch the light on one side.
        let light = 0.84 + 0.16 * ph.cos();
        if side {
            // The outer colours also fill the ends that fade away.
            let q = ((p - 0.14) / 0.72).clamp(0.0, 0.999);
            g.rect(r(x, y - 12.3, 3.5, 24.6), 0.0, hex(0).mix(hues[(q * hues.len() as f32) as usize], light));
        } else {
            for (k, c) in hues.iter().enumerate() {
                g.rect(r(x, y - 12.3 + k as f32 * each, 3.5, each - if hues.len() < 4 { 0.9 } else { 0.0 }), 0.0, hex(0).mix(*c, light));
            }
        }
    }
    // The ends melt into the notch.
    let (l, e) = (b.x - 1.0, b.x + b.w + 3.0);
    let ends = [(0.0, bg), (0.15, bg.a(0.9)), (0.5, bg.a(0.5)), (0.85, bg.a(0.08)), (1.0, bg.a(0.0))];
    g.gradient(r(l, b.y + 8.0, 34.0, 50.0), 0.0, (l, 0.0), (l + 34.0, 0.0), &ends);
    g.gradient(r(e - 34.0, b.y + 8.0, 34.0, 50.0), 0.0, (e, 0.0), (e - 34.0, 0.0), &ends);
}

fn hearts(g: &Gfx, b: R, t: f32) {
    for i in 0..8 {
        let p = spread(i) + t * (0.11 + 0.03 * rnd(i, 2));
        let (n, q) = (p as i32, p.fract());
        let x = b.x + b.w * (0.12 + 0.76 * (i as f32 + 0.8 * rnd(i, 20 + n)) / 8.0) + (t * 1.2 + i as f32 * 1.7).sin() * 3.0;
        let y = b.y + b.h + 6.0 - q * (b.h + 8.0);
        let z = (3.0 + 3.6 * rnd(i, 3)) * smooth(0.0, 0.2, q);
        let a = (1.0 - smooth(0.55, 1.0, q)) * edge(b, x);
        if a < 0.01 || z < 0.3 {
            continue;
        }
        let pts: Vec<_> = (0..22)
            .map(|j| j as f32 / 22.0 * TAU)
            .map(|u| (x + z * u.sin().powi(3), y - z * (13.0 * u.cos() - 5.0 * (2.0 * u).cos() - 2.0 * (3.0 * u).cos() - (4.0 * u).cos()) / 16.0))
            .collect();
        g.fill_poly(&pts, hex(0xFF2D55).mix(hex(0xFF9FB6), rnd(i, 4)).a(a));
    }
}

/// Handfuls of coloured powder.
fn holi(g: &Gfx, b: R, t: f32) {
    const HUES: [Col; 5] = [hex(0xFF3D8B), hex(0xFFC42E), hex(0x35D0C0), hex(0x9B6BFF), hex(0x6FDB5B)];
    for k in 0..4 {
        let c = t / 3.4 + k as f32 / 4.0;
        let (n, p) = (c as i32 * 4 + k, c.fract());
        let (x, y) = (b.x + b.w * (0.2 + 0.2 * k as f32), b.y + b.h * (0.38 + 0.24 * rnd(n, 2)));
        let hue = HUES[(n / 4 + k * 2) as usize % 5];
        let out = 1.0 - (-5.0 * p).exp();
        let a = 1.0 - smooth(0.25, 1.0, p);
        for i in 0..6 {
            let ang = rnd(i, n) * TAU;
            let d = 9.0 * out * rnd(i, n + 50);
            let px = x + ang.cos() * d;
            puff(g, px, y + ang.sin() * d - 3.0 * p, (5.0 + 5.0 * rnd(i, n + 9)) * out, hue, 0.3 * a * edge(b, px));
        }
        for i in 0..14 {
            let ang = rnd(i, n + 3) * TAU;
            let d = (6.0 + 16.0 * rnd(i, n + 4)) * out;
            let px = x + ang.cos() * d;
            g.circle(px, y + ang.sin() * d * 0.9 + 7.0 * p * p, 0.7 + 0.8 * rnd(i, n + 5), hue.mix(FG, 0.2).a(a * edge(b, px)));
        }
    }
}

/// Clay lamps with live flames.
fn diwali(g: &Gfx, b: R, t: f32) {
    for (i, (px, z)) in [(0.2, 0.82), (0.5, 1.0), (0.8, 0.82)].into_iter().enumerate() {
        let k = i as f32 * 1.9;
        let (x, y) = (b.x + b.w * px, b.y + b.h * 0.66);
        let flick = 0.5 + 0.28 * (t * 5.1 + k).sin() + 0.22 * (t * 8.3 + k * 2.0).sin();
        halo(g, x, y - 9.0 * z, (23.0 + 3.0 * flick) * z, hex(0xFF9A2E).a(0.46 + 0.12 * flick));
        let (h, lean) = ((13.5 + 3.0 * flick) * z, (t * 2.3 + k).sin() * 1.3);
        let flame = |s: f32| -> Vec<(f32, f32)> {
            (0..20)
                .map(|j| j as f32 / 20.0 * TAU)
                .map(|u| {
                    let up = (1.0 - u.cos()) / 2.0;
                    (x + u.sin() * (u / 2.0).sin().abs().mul_add(-0.55, 1.0) * 4.6 * z * s + lean * up * up, y - 1.0 - up * h * s)
                })
                .collect()
        };
        g.fill_poly(&flame(1.0), hex(0xFF9A2E));
        g.fill_poly(&flame(0.58), hex(0xFFE9A8));
        let bowl: Vec<_> = (0..=14).map(|j| j as f32 / 14.0 * PI).map(|u| (x - u.cos() * 11.0 * z, y + u.sin() * 8.0 * z)).collect();
        g.fill_poly(&bowl, hex(0xB5562F));
        g.rect(r(x - 11.5 * z, y - 1.2, 23.0 * z, 2.6), 1.3, hex(0xE08A4F));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_picks_a_scene() {
        assert_eq!(chosen(0, Some(("", Snow))), None);
        assert_eq!(chosen(2, None), Some(Snow));
        assert_eq!(chosen(8, None), Some(Diwali));
        assert_eq!(chosen(99, None), None);
        assert_eq!(chosen(1, Some(("", Eggs))), Some(Eggs));
        assert_eq!(chosen(1, None), None);
    }
}
