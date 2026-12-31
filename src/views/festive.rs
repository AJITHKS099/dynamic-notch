//! More festive scenes, for the rest of the world. Like those in `season`, each is a pure function of time.

use super::season::{edge, halo, rnd, spread};
use super::*;
use crate::anim::smooth;
use std::f32::consts::{PI, TAU};

/// A turned oval. `pinch` narrows its top, as on an egg.
pub fn oval(g: &Gfx, (x, y): (f32, f32), (rx, ry): (f32, f32), turn: f32, pinch: f32, c: Col) {
    let (s, k) = turn.sin_cos();
    let p: Vec<_> = (0..20)
        .map(|i| i as f32 / 20.0 * TAU)
        .map(|a| {
            let (u, v) = (a.cos() * rx * (1.0 + pinch * a.sin()), a.sin() * ry);
            (x + u * k - v * s, y + u * s + v * k)
        })
        .collect();
    g.fill_poly(&p, c);
}

/// Something falling again and again: its lap, how far down it is (0 to 1), and where.
fn fall(b: R, t: f32, i: i32, speed: f32) -> (i32, f32, (f32, f32)) {
    let p = spread(i) + t * speed * (0.8 + 0.5 * rnd(i, 1));
    let (n, q) = (p as i32, p.fract());
    let x = b.x + b.w * (spread(i * 3) + 0.4 * rnd(i, 10 + n)).fract() + (t * (0.7 + rnd(i, 2)) + i as f32).sin() * 5.0;
    (n, q, (x, b.y - 6.0 + q * (b.h + 12.0)))
}

/// Red paper lanterns on strings.
pub fn lanterns(g: &Gfx, b: R, t: f32) {
    let (red, gold) = (hex(0xE5352B), hex(0xFFC74A));
    for (i, (px, drop, z)) in [(0.2, 0.42, 0.85), (0.52, 0.52, 1.05), (0.83, 0.40, 0.8)].into_iter().enumerate() {
        let k = i as f32 * 1.7;
        let sway = (t * 1.1 + k).sin() * 0.13;
        let top = (b.x + b.w * px, b.y);
        let len = b.h * drop;
        let at = |d: f32, u: f32| (top.0 + sway.sin() * d + u * sway.cos(), top.1 + sway.cos() * d - u * sway.sin());
        g.line(&[top, at(len - 8.0 * z, 0.0)], 0.9, gold.a(0.6));
        let mid = at(len, 0.0);
        halo(g, mid.0, mid.1, 20.0 * z, hex(0xFF6A3D).a(0.4 + 0.08 * (t * 2.1 + k).sin()));
        oval(g, mid, (11.0 * z, 8.6 * z), -sway, 0.0, red);
        oval(g, mid, (6.5 * z, 8.6 * z), -sway, 0.0, red.mix(hex(0xFF8A4A), 0.45));
        oval(g, mid, (2.2 * z, 8.6 * z), -sway, 0.0, red.mix(gold, 0.6));
        for d in [-8.4, 8.4] {
            g.line(&[at(len + d * z, -4.6 * z), at(len + d * z, 4.6 * z)], 2.2 * z, gold);
        }
        let swing = (t * 1.1 + k - 0.7).sin() * 1.6;
        let foot = at(len + 18.0 * z, swing);
        g.line(&[at(len + 9.0 * z, 0.0), foot], 1.6 * z, red.mix(gold, 0.35));
        g.circle(foot.0, foot.1, 1.3 * z, gold);
    }
}

/// A golden crescent among stars, two of them on strings.
pub fn crescent(g: &Gfx, b: R, t: f32) {
    let gold = hex(0xFFD36B);
    for i in 0..12 {
        let (x, y) = (b.x + b.w * spread(i * 5 + 2), b.y + 7.0 + (b.h - 16.0) * rnd(i, 1));
        let a = 0.35 + 0.35 * (t * (0.7 + rnd(i, 2)) + i as f32 * 2.0).sin();
        g.circle(x, y, 0.7 + 0.6 * rnd(i, 3), FG.a(a * edge(b, x)));
    }
    let (x, y) = (b.cx() - 2.0, b.cy() + (t * 0.8).sin() * 1.2);
    halo(g, x, y, 25.0, gold.a(0.34 + 0.06 * (t * 1.3).sin()));
    let outer = (0..=22).map(|i| i as f32 / 22.0 * PI - PI / 2.0).map(|a| (14.0 * a.cos(), 14.0 * a.sin()));
    let inner = (0..=22).map(|i| PI / 2.0 - i as f32 / 22.0 * PI).map(|a| (6.2 * a.cos(), 14.0 * a.sin()));
    // Open to the upper right.
    let (s, c) = (2.55f32 + 0.04 * (t * 0.9).sin()).sin_cos();
    let moon: Vec<_> = outer.chain(inner).map(|(u, v)| (x + 3.0 + u * c - v * s, y + u * s + v * c)).collect();
    g.fill_poly(&moon, gold);
    for (px, len, k) in [(0.13, 0.52, 0.0), (0.87, 0.40, 2.0)] {
        let sx = b.x + b.w * px;
        let (hx, hy) = (sx + (t * 1.2 + k).sin() * 1.8, b.y + b.h * len);
        g.line(&[(sx, b.y), (hx, hy - 5.0)], 0.8, gold.a(0.5));
        let turn = (t * 0.7 + k).sin() * 0.3;
        let star: Vec<_> = (0..10).map(|i| (i as f32 * PI / 5.0 - PI / 2.0 + turn, if i % 2 == 0 { 5.6 } else { 2.4 })).map(|(a, d)| (hx + a.cos() * d, hy + a.sin() * d)).collect();
        g.fill_poly(&star, gold.mix(FG, 0.3));
    }
}

/// Painted eggs rocking in the grass.
pub fn eggs(g: &Gfx, b: R, t: f32) {
    let base = b.y + b.h - 11.0;
    for (i, (px, z, c, c2)) in [(0.21, 0.9, hex(0x7FC8F8), hex(0xFFF3B0)), (0.52, 1.12, hex(0xFF9EC4), hex(0xFFFFFF)), (0.82, 0.88, hex(0xFFD166), hex(0x8E7BFF))].into_iter().enumerate() {
        let turn = (t * 1.4 + i as f32 * 1.9).sin() * 0.16;
        let (x, y) = (b.x + b.w * px + turn * 14.0, base - 11.0 * z);
        let (s, k) = turn.sin_cos();
        let at = |u: f32, v: f32| (x + (u * k - v * s) * z, y + (u * s + v * k) * z);
        oval(g, (x, y), (9.6 * z, 13.0 * z), turn, 0.14, c);
        let zig = |v: f32, half: f32| -> Vec<_> { (0..=8).map(|j| at(-half + half * j as f32 / 4.0, v + if j % 2 == 0 { -1.4 } else { 1.4 })).collect() };
        g.line(&zig(-4.0, 7.6), 1.7, c2);
        g.line(&zig(5.0, 9.0), 1.7, c2);
        for u in [-5.4, 0.0, 5.4] {
            let p = at(u, 0.6);
            g.circle(p.0, p.1, 1.4 * z, c2);
        }
    }
    for i in 0..30 {
        let x = b.x + b.w * (i as f32 + 0.5) / 30.0;
        let h = 7.0 + 7.0 * rnd(i, 4);
        let lean = (t * 1.5 + i as f32 * 0.5).sin() * 1.8 + (rnd(i, 5) - 0.5) * 5.0;
        g.fill_poly(&[(x - 1.9, b.y + b.h), (x + lean, base + 9.0 - h), (x + 1.9, b.y + b.h)], hex(0x2E9E4F).mix(hex(0x7ED957), rnd(i, 6)).a(edge(b, x)));
    }
}

/// A lantern with a grin, and bats.
pub fn pumpkins(g: &Gfx, b: R, t: f32) {
    let (x, y) = (b.cx(), b.y + b.h - 20.0);
    let flick = 0.5 + 0.3 * (t * 5.3).sin() + 0.2 * (t * 8.9).sin();
    halo(g, x, y, 30.0, hex(0xFF7A1A).a(0.36 + 0.14 * flick));
    g.line(&[(x, y - 11.0), (x + 1.0, y - 15.0), (x + 4.5, y - 17.5)], 3.2, hex(0x4F8A3C));
    for (dx, rx, k) in [(-10.5, 8.0, 0.28), (10.5, 8.0, 0.28), (-5.5, 8.5, 0.12), (5.5, 8.5, 0.12), (0.0, 7.5, 0.0)] {
        oval(g, (x + dx, y), (rx, 13.0), 0.0, 0.0, hex(0xFF8A1F).mix(hex(0xA8430A), k));
    }
    let lit = hex(0xFFD24A).mix(hex(0xFFF6C8), flick);
    for s in [-1.0, 1.0] {
        g.fill_poly(&[(x + s * 3.2, y - 1.2), (x + s * 9.8, y - 1.8), (x + s * 7.0, y - 7.4)], lit);
    }
    let grin = [(-11.0, 2.0), (-7.0, 4.0), (-4.6, 1.8), (-2.2, 4.8), (0.0, 2.8), (2.2, 4.8), (4.6, 1.8), (7.0, 4.0), (11.0, 2.0), (6.5, 8.6), (3.6, 9.4), (1.8, 7.2), (-1.8, 7.2), (-3.6, 9.4), (-6.5, 8.6)];
    g.fill_poly(&grin.map(|(u, v)| (x + u, y + v)), lit);
    for i in 0..2 {
        let p = (t * (0.085 + 0.03 * i as f32) + i as f32 * 0.55).fract();
        let dir = if i == 0 { 1.0 } else { -1.0 };
        let bx = b.cx() + dir * (p - 0.5) * (b.w + 24.0);
        let by = b.y + 14.0 + 7.0 * i as f32 + (t * 2.3 + i as f32 * 2.0).sin() * 4.0;
        let (z, flap) = (1.0 - 0.18 * i as f32, (t * 11.0 + i as f32).sin() * 4.0);
        let half = [(0.0, -2.2), (1.4, -3.6), (2.2, -1.6), (6.5, -3.2 - flap), (11.0, -1.0 - flap * 0.7), (7.8, 0.4 - flap * 0.4), (5.0, 0.0), (2.6, 2.2), (0.0, 3.2)];
        let wing = |s: f32| half.iter().map(|(u, v)| (bx + s * u * z, by + v * z)).collect::<Vec<_>>();
        let c = hex(0x9A86C8).a(edge(b, bx));
        g.fill_poly(&wing(1.0), c);
        g.fill_poly(&wing(-1.0), c);
    }
}

/// A branch in flower, letting petals go.
pub fn blossom(g: &Gfx, b: R, t: f32) {
    let sway = (t * 0.9).sin() * 1.2;
    let bark = hex(0x8A5A44);
    let p = |u: f32, v: f32| (b.x + b.w * u, b.y + b.h * v + sway * u * 1.5);
    g.line(&[(b.x + 2.0, b.y - 1.0), p(0.2, 0.2), p(0.45, 0.27), p(0.72, 0.2)], 2.6, bark);
    g.line(&[p(0.45, 0.27), p(0.6, 0.45), p(0.7, 0.5)], 1.8, bark);
    for i in 0..13 {
        let (n, q, (x, y)) = fall(b, t, i, 0.12);
        let turn = t * (0.9 + rnd(i, 4)) + i as f32;
        let c = hex(0xFFB3CF).mix(hex(0xFFE6EF), rnd(i, 5 + n));
        oval(g, (x, y), (3.3, 1.2 + 0.9 * (turn * 1.3).sin().abs()), turn, 0.3, c.a(0.9 * edge(b, x) * smooth(0.0, 0.2, q)));
    }
    for (i, (u, v, z)) in [(0.2, 0.2, 1.0), (0.36, 0.3, 0.8), (0.52, 0.22, 1.05), (0.72, 0.2, 0.9), (0.7, 0.5, 1.0)].into_iter().enumerate() {
        let (x, y) = p(u, v);
        let turn = i as f32 + (t * 0.7 + i as f32).sin() * 0.12;
        for k in 0..5 {
            let a = turn + k as f32 / 5.0 * TAU;
            g.circle(x + a.cos() * 3.7 * z, y + a.sin() * 3.7 * z, 3.1 * z, hex(0xFF9CC2).mix(hex(0xFFD3E3), (k % 2) as f32 * 0.6));
        }
        g.circle(x, y, 1.9 * z, hex(0xFFE08A));
    }
}

/// Splashes thrown from both sides, over small waves.
pub fn water(g: &Gfx, b: R, t: f32) {
    let (deep, light) = (hex(0x2A8FE0), hex(0xA9E4FF));
    for k in 0..4 {
        let c = t / 1.9 + k as f32 / 4.0;
        let (n, q) = (c as i32 * 4 + k, c.fract());
        let left = k % 2 == 0;
        let from = b.x + b.w * if left { 0.12 } else { 0.88 };
        for i in 0..11 {
            let (vx, vy) = ((0.15 + 0.6 * rnd(i, n)) * b.w * if left { 1.0 } else { -1.0 }, 62.0 + 58.0 * rnd(i, n + 7));
            let at = |q: f32| (from + vx * q, b.y + b.h - 6.0 - vy * q * 1.5 + 128.0 * q * q);
            let (tip, tail) = (at(q), at((q - 0.045).max(0.0)));
            let a = (1.0 - smooth(0.75, 1.0, q)) * smooth(0.0, 0.05, q) * edge(b, tip.0);
            let col = deep.mix(light, 0.35 + 0.65 * rnd(i, 3));
            g.line(&[tail, tip], 1.5 + 1.3 * rnd(i, 4), col.a(0.9 * a));
            g.circle(tip.0, tip.1, 1.0 + 1.1 * rnd(i, 4), col.mix(FG, 0.3).a(a));
        }
    }
    for (k, a) in [(0.0, 0.5), (1.9, 0.85)] {
        let y = |x: f32| b.y + b.h - 9.0 + k * 1.6 + ((x - b.x) * 0.13 + t * (2.1 + 0.3 * k) + k).sin() * 2.2;
        let mut p: Vec<_> = (0..=30).map(|i| b.x + b.w * i as f32 / 30.0).map(|x| (x, y(x))).collect();
        p.extend([(b.x + b.w, b.y + b.h), (b.x, b.y + b.h)]);
        g.fill_poly(&p, deep.mix(light, 0.25 * k / 1.9).a(a));
    }
}

const PARTY: [Col; 6] = [hex(0xFF3D8B), hex(0xFFC42E), hex(0x35D0C0), hex(0x9B6BFF), hex(0x6FDB5B), hex(0x5AC8FA)];

/// Paper bits tumbling down between streamers.
pub fn confetti(g: &Gfx, b: R, t: f32) {
    for (i, px) in [0.14, 0.5, 0.86].into_iter().enumerate() {
        let k = i as f32 * 2.1;
        let p: Vec<_> = (0..=26).map(|j| j as f32 / 26.0).map(|q| (b.x + b.w * px + (q * 13.0 - t * 2.4 + k).sin() * (2.0 + 4.0 * q), b.y + q * b.h * (0.62 + 0.08 * (t * 0.8 + k).sin()))).collect();
        g.line(&p, 2.2, PARTY[i * 2].a(0.85));
    }
    for i in 0..26 {
        let (n, _, (x, y)) = fall(b, t, i, 0.24);
        let (s, k) = (t * (1.2 + 2.0 * rnd(i, 3)) + i as f32).sin_cos();
        let (w, h) = (2.9 * (t * (2.5 + 2.0 * rnd(i, 4)) + i as f32).cos(), 1.9);
        let c = PARTY[(i + n) as usize % 6].mix(FG, 0.15).a(edge(b, x));
        g.fill_poly(&[(-w, -h), (w, -h), (w, h), (-w, h)].map(|(u, v)| (x + u * k - v * s, y + u * s + v * k)), c);
    }
}

/// Cut-paper flags over candle light, with marigold petals.
pub fn banners(g: &Gfx, b: R, t: f32, bg: Col) {
    for (row, (y0, n)) in [(0.07, 4), (0.44, 3)].into_iter().enumerate() {
        let line = |p: f32| (b.x + b.w * p, b.y + b.h * y0 + 5.0 * (p * PI).sin());
        g.line(&(0..=16).map(|i| line(i as f32 / 16.0)).collect::<Vec<_>>(), 0.9, FG.a(0.5));
        let w = b.w / n as f32 - 3.0;
        for i in 0..n {
            let mid = line((i as f32 + 0.5) / n as f32);
            let sway = (t * 1.7 + i as f32 * 0.9 + row as f32 * 1.3).sin() * 1.8;
            let h = 17.0;
            let at = |u: f32, v: f32| (mid.0 + u * w / 2.0 + sway * v, mid.1 + v * h);
            let mut p = vec![at(-1.0, 0.0), at(1.0, 0.0), at(1.0, 0.8)];
            // A scalloped lower edge.
            p.extend((0..=12).map(|j| 1.0 - j as f32 / 6.0).map(|u| at(u, 0.8 + 0.2 * (u * PI * 1.5).cos().abs())));
            p.push(at(-1.0, 0.8));
            g.fill_poly(&p, PARTY[(i * 2 + row * 3) % 6]);
            for (u, v, z) in [(-0.36, 0.36, 2.0), (0.36, 0.36, 2.0), (0.0, 0.62, 1.6), (-0.62, 0.68, 1.0), (0.62, 0.68, 1.0)] {
                let c = at(u, v);
                g.circle(c.0, c.1, z, bg);
            }
        }
    }
    for i in 0..10 {
        let (_, q, (x, y)) = fall(b, t, i, 0.13);
        let turn = t * 1.3 + i as f32;
        oval(g, (x, y), (2.8, 1.5), turn, 0.2, hex(0xFF8A1F).mix(hex(0xFFC23D), rnd(i, 7)).a(edge(b, x) * smooth(0.0, 0.3, q)));
    }
}

/// Maple-coloured leaves drifting onto a pile.
pub fn leaves(g: &Gfx, b: R, t: f32) {
    const HUES: [Col; 4] = [hex(0xE8562A), hex(0xF59E2E), hex(0xC93A2B), hex(0xE9C046)];
    let leaf = |x: f32, y: f32, z: f32, turn: f32, c: Col| {
        let (s, k) = turn.sin_cos();
        let at = |(u, v): (f32, f32)| (x + (u * k - v * s) * z, y + (u * s + v * k) * z);
        let half = [(0.0, -7.0), (1.7, -4.2), (4.4, -4.8), (3.7, -2.0), (6.6, -0.6), (4.0, 1.0), (4.0, 3.2), (0.9, 2.6)];
        let mut p: Vec<_> = half.iter().map(|q| at(*q)).collect();
        p.extend(half.iter().rev().map(|(u, v)| at((-u, *v))));
        g.fill_poly(&p, c);
        g.line(&[at((0.0, -4.5)), at((0.0, 6.5))], 0.9, hex(0).mix(c, 0.6).a(c.3));
    };
    for i in 0..9 {
        let (n, q, (x, y)) = fall(b, t, i, 0.12);
        let turn = (t * (0.8 + 0.6 * rnd(i, 3)) + i as f32).sin() * 1.3 + i as f32;
        leaf(x, y, 0.85 + 0.4 * rnd(i, 4), turn, HUES[(i + n) as usize % 4].a(edge(b, x) * smooth(0.0, 0.12, q)));
    }
    for i in 0..13 {
        let p = (i as f32 + 0.5) / 13.0;
        let x = b.x + b.w * p;
        leaf(x, b.y + b.h - 3.0 - 5.0 * (p * PI).sin() * rnd(i, 8), 0.95, rnd(i, 9) * TAU, HUES[(i * 3 % 4) as usize].a(edge(b, x)));
    }
}

/// Clover, some of it lucky.
pub fn clover(g: &Gfx, b: R, t: f32) {
    let one = |x: f32, y: f32, z: f32, turn: f32, n: i32, c: Col| {
        let stem: Vec<_> = (0..=6).map(|j| j as f32 / 6.0).map(|q| (q * 10.0, 0.5 + q * 0.35)).map(|(d, a)| (x + (turn + PI / 2.0 + a - 0.5).cos() * d * z, y + (turn + PI / 2.0 + a - 0.5).sin() * d * z)).collect();
        g.line(&stem, 1.4 * z, hex(0).mix(c, 0.75).a(c.3));
        for k in 0..n {
            // Leaves are hearts with their points at the middle.
            let a = turn - PI / 2.0 + k as f32 / n as f32 * TAU;
            let (s, co) = a.sin_cos();
            let heart: Vec<_> = (0..18)
                .map(|j| j as f32 / 18.0 * TAU)
                .map(|u| (4.0 + (13.0 * u.cos() - 5.0 * (2.0 * u).cos() - 2.0 * (3.0 * u).cos() - (4.0 * u).cos()) * 0.24, u.sin().powi(3) * 4.0))
                .map(|(d, w)| (x + (d * co - w * s) * z, y + (d * s + w * co) * z))
                .collect();
            g.fill_poly(&heart, c.mix(FG, 0.1 * (k % 2) as f32));
        }
    };
    for i in 0..9 {
        let (n, q, (x, y)) = fall(b, t, i, 0.1);
        let near = rnd(i, 3);
        let turn = (t * 0.7 + i as f32).sin() * 0.9 + i as f32;
        let c = hex(0x1F9D55).mix(hex(0x6FE08A), rnd(i, 6));
        one(x, y, 0.62 + 0.45 * near, turn, if (i + n) % 4 == 0 { 4 } else { 3 }, c.a((0.55 + 0.45 * near) * edge(b, x) * smooth(0.0, 0.15, q)));
    }
}

/// Nine candles, the middle one raised.
pub fn candles(g: &Gfx, b: R, t: f32) {
    let gold = hex(0xE9B949);
    let (x, foot) = (b.cx(), b.y + b.h - 8.0);
    let step = (b.w * 0.84 / 8.0).min(10.0);
    let top = b.y + b.h * 0.56;
    halo(g, x, top - 8.0, 36.0, hex(0xFF9A2E).a(0.26));
    // Four pairs of arms curve up from the stem.
    for k in 1..=4 {
        let w = k as f32 * step;
        let arm: Vec<_> = (0..=20).map(|j| j as f32 / 20.0 * PI).map(|a| (x - a.cos() * w, top + 2.0 + a.sin() * (3.0 + 3.6 * k as f32))).collect();
        g.line(&arm, 1.6, gold);
    }
    g.line(&[(x, top - 5.0), (x, foot)], 2.2, gold);
    g.line(&[(x - 10.0, foot), (x + 10.0, foot)], 2.6, gold);
    for i in -4..=4 {
        let cx = x + i as f32 * step;
        let y = if i == 0 { top - 5.0 } else { top + 1.0 };
        g.rect(r(cx - 1.4, y - 7.5, 2.8, 8.0), 0.8, hex(0xDCE8FF));
        let k = i as f32 * 1.7;
        let h = 6.0 + 1.3 * (t * 5.0 + k).sin() + 0.7 * (t * 8.1 + k * 2.0).sin();
        let lean = (t * 2.1 + k).sin() * 0.8;
        let tip = |z: f32| [(cx, y - 7.8), (cx + 1.9 * z, y - 7.8 - h * 0.35 * z), (cx + lean, y - 7.8 - h * z), (cx - 1.9 * z, y - 7.8 - h * 0.35 * z)];
        g.fill_poly(&tip(1.0), hex(0xFF9A2E));
        g.fill_poly(&tip(0.55), hex(0xFFF0B8));
    }
}
