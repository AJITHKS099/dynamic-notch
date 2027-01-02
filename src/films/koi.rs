//! Koi pond: where everybody is.

use super::*;
use std::f32::consts::PI;

const M: usize = 13;
const LONG: [f32; 5] = [0.60, 0.56, 0.42, 0.52, 0.47];
const LEAF: [V2; 4] = [v2(-0.80, 0.30), v2(-0.02, 0.33), v2(0.60, 0.10), v2(0.83, -0.32)];

/// Where fish j swims. The last two are seen only when the whole notch is the pond.
fn route(t: f32, j: usize) -> V2 {
    let (speed, from) = [(0.245, 0.0), (0.245, PI), (-0.21, 1.1), (-0.19, 2.0), (0.225, 0.0)][j];
    let (a, n) = (t * speed + from, j as f32);
    let (o, wide) = match j {
        2 => (v2(0.02 + 0.05 * (t * 0.05).sin(), -0.01), v2(0.78, 0.27)),
        3 | 4 => (v2(if j == 3 { -1.95 } else { 2.05 }, 0.02 * (t * 0.07).sin()), v2(0.66 + 0.12 * (t * 0.061 + n).sin(), 0.22)),
        _ => (v2(0.02 + 0.05 * (t * 0.05).sin(), -0.01), v2(0.50 + 0.10 * (t * 0.071).sin(), 0.205 + 0.035 * (t * 0.093).sin())),
    };
    let o = o + wide * V2::at(a) + v2((a * 2.7 + n).sin(), (a * 3.1 + n).cos()) * 0.035;
    // Feeding: they crowd and turn in the middle.
    let u = t % 150.0;
    let eat = ss(25.5, 29.0, u) * (1.0 - ss(41.0, 46.0, u)) * on(j < 3);
    lerp(o, v2(-0.06, 0.0) + v2(0.27, 0.125) * V2::at(a * 2.1 + n * 2.2), eat)
}
/// The frog's leaps: where it is, where it looks, how high, and whether it is under water.
fn frog(t: f32) -> (V2, V2, f32, bool) {
    let hop = |a: V2, b: V2, from: f32, takes: f32, high: f32| {
        let p = way(from, from + takes, t);
        (lerp(a, b, p), b - a, high * p * (1.0 - p))
    };
    let pond = v2(0.28, 0.24);
    let edge = LEAF[2] - v2(0.10, 0.0);
    let (at, look, high) = match t {
        t if t > 85.0 => hop(LEAF[3], v2(1.5, -0.55), 85.0, 0.8, 4.0),
        t if t > 81.0 => hop(LEAF[2], LEAF[3], 81.0, 0.7, 4.0),
        t if t > 76.6 => hop(edge, LEAF[2], 76.6, 0.5, 1.6),
        t if t > 72.2 => (lerp(pond, edge, ss(72.2, 76.4, t)), v2(1.0, -0.4), 0.0),
        t if t > 71.5 => hop(LEAF[1], pond, 71.5, 0.6, 3.2),
        t if t > 69.5 => hop(LEAF[0], LEAF[1], 69.5, 0.7, 4.0),
        _ => hop(v2(-1.35, 0.48), LEAF[0], 66.0, 0.7, 4.0),
    };
    (at, look.unit(), high, t > 72.1 && t <= 76.6)
}

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let rain = ss(46.0, 50.0, t) * (1.0 - ss(63.0, 68.0, t));
    let eve = ss(86.0, 97.0, t) * (1.0 - ss(102.0, 110.0, t));
    let night = ss(100.0, 110.0, t) * (1.0 - ss(132.0, 142.0, t));
    let dawn = ss(130.0, 138.0, t) * (1.0 - ss(143.0, 150.0, t));
    let food = ss(25.0, 26.0, t) * (1.0 - ss(44.0, 46.0, t));
    let autumn = t >= 66.0 && t <= 125.0;
    s.put(0, (t, rain, night, eve));
    s.put(2, lerp(lerp(lerp(v3(1.0, 1.0, 1.0), v3(1.25, 0.70, 0.42), eve), v3(0.10, 0.15, 0.30), night) * (1.0 - 0.3 * rain), v3(1.1, 0.85, 0.75), dawn));
    let sky = lerp(lerp(lerp(v3(0.050, 0.085, 0.105), v3(0.085, 0.100, 0.110), rain), v3(0.27, 0.098, 0.040), eve), v3(0.010, 0.016, 0.042), night);
    s.put(3, lerp(sky, v3(0.20, 0.125, 0.115), dawn));

    // Rings on the water: from food, the frog and petals. Where, since when, how strong.
    let mut rings: Vec<(V2, f32, f32)> = vec![];
    let mut ring = |o: V2, since: f32, amp: f32| {
        if since > 0.0 && since < 6.0 && rings.len() < 14 {
            rings.push((o, since, amp));
        }
    };
    for f in 0..7 {
        let f = f as f32;
        ring(v2(-0.06, 0.0) + (h22(v2(f, 3.1)) - v2(0.5, 0.5)) * v2(0.62, 0.36), (t - 26.1 - f * 2.05) * 1.5, 0.85);
    }
    ring(v2(0.28, 0.24), t - 72.15, 1.5);
    ring(v2(0.28, 0.24), t - 72.45, 1.0);
    let dry = rain <= 0.3;
    for e in 0..3 {
        // Petals in spring light, red maple leaves after the rain.
        let life = time / 8.1 + e as f32 / 3.0;
        let (n, u) = (life.floor(), frac(life) * 8.1 - 2.6);
        let o = (h22(v2(n, e as f32 * 7.3)) - v2(0.5, 0.5)) * v2(1.6, 0.66);
        if dry {
            ring(o, u, 1.0);
        }
        let high = (-u).max(0.0) / 2.6;
        let z = if autumn { 0.046 } else { 0.030 } * (1.0 + 0.9 * high);
        let turn = V2::at(time * if high > 0.0 { 2.4 } else { 0.25 } + n * 5.0) / z;
        s.put(6 + e, (o + v2(-0.34 * high + 0.07 * (high * 9.0).sin() * high, 0.42 * high * high) + v2(0.010, -0.004) * u.max(0.0), turn));
        let flat = if high > 0.0 { 1.0 / (0.45 + 0.55 * (time * 3.1 + e as f32).cos().abs()) } else { 1.0 };
        s.put(9 + e, (ss(5.5, 4.4, u) * (1.0 - rain) * (1.0 - food) * (1.0 - night), z, flat, high));
    }
    if wide && dry {
        for e in 0..4 {
            let life = time / 9.3 + e as f32 / 4.0 + 0.1;
            let (n, e1) = (life.floor(), e as f32);
            let side = if e & 1 == 1 { 1.0 } else { -1.0 };
            ring(v2(side * (1.25 + 1.1 * h21(v2(n, e1))), h21(v2(e1, n)) * 0.7 - 0.35), frac(life) * 9.3 - 1.0, 0.8);
        }
    }
    s.put(1, (food, dawn, rings.len() as f32, if wide { 5.0 } else { 3.0 }));
    for (i, r) in rings.iter().enumerate() {
        s.put(14 + i, *r);
    }

    let there = t > 65.9 && t < 86.0;
    let (at, look, high, dive) = frog(t);
    s.put(4, (at, look));
    s.put(5, (high, if high > 0.0 { 1.0 } else { on(dive) * (0.5 + 0.5 * (t * 7.0).sin()) }, on(dive), on(there)));

    // Lilies at the corners, and two where the frog will need them. The second half lies far out.
    #[rustfmt::skip]
    const PAD: [[f32; 4]; 16] = [[-0.80, 0.30, 0.215, 0.6], [-0.98, -0.02, 0.15, 2.4], [-0.56, 0.44, 0.12, -1.2], [0.83, -0.32, 0.23, 3.5], [0.60, -0.46, 0.13, 1.9], [1.02, -0.06, 0.13, 4.4], [-0.02, 0.33, 0.115, 2.2], [0.60, 0.10, 0.125, -0.6],
        [-1.52, -0.36, 0.21, 1.2], [-1.84, -0.44, 0.13, 4.0], [-2.55, 0.33, 0.24, 0.2], [-2.20, 0.45, 0.13, 3.0], [1.60, 0.38, 0.20, 5.2], [1.93, 0.46, 0.12, 2.0], [2.62, -0.33, 0.25, 3.9], [3.02, -0.10, 0.15, 0.9]];
    for (l, p) in PAD.iter().enumerate().take(if wide { 16 } else { 8 }) {
        let (o, n) = (v2(p[0], p[1]), l as f32);
        // The rings lift it, and the frog presses it down.
        let lift = rings.iter().fold(V2::default(), |g, r| {
            let d = o - r.0;
            let w = d.len() - r.1 * 0.155;
            g + d / d.len().max(0.01) * ((w * 62.0).sin() * (-sq(w * 11.0) - r.1 * 0.72).exp() * 0.020 * r.2)
        });
        let press = if there && high <= 0.0 { 0.03 * (-(o - at).dot(o - at) * 90.0).exp() } else { 0.0 };
        s.put(28 + l, (o + v2((time * 0.6 + n).sin(), (time * 0.5 + n * 2.0).cos()) * 0.006 + lift * 0.5, p[2] * (1.0 - press), p[3]));
    }

    // A dragonfly: hangs in the air, darts, sits on the lotus.
    const P: [V2; 11] = [v2(1.4, 0.5), v2(0.35, 0.18), v2(-0.15, 0.30), v2(-0.45, -0.05), v2(-0.10, -0.25), v2(0.25, 0.02), v2(0.74, -0.225), v2(0.74, -0.225), v2(0.74, -0.225), v2(-0.2, 0.2), v2(-1.5, 0.6)];
    let u = (t - 82.0).max(0.0) / 2.3;
    let n = u as usize;
    let (a, b) = (P[n.min(9)], P[(n + 1).min(10)]);
    let sits = (6..9).contains(&n);
    let dir = if sits { v2(-0.6, 0.8) } else { b - a + v2(0.02, 0.012) }.unit();
    let hover = v2((t * 3.0).sin(), (t * 2.3).cos()) * 0.010 * on(!(5..8).contains(&n));
    s.put(12, (lerp(a, b, ss(0.0, 0.22, frac(u))) + hover, dir));
    s.put(13, (on(t > 82.0 && t < 104.0), 0.5 + 0.5 * (t * 47.0).sin(), on(autumn), (1.0 - ss(96.0, 106.0, t) * 0.72 + ss(134.0, 145.0, t) * 0.72).min(1.0)));

    // Lanterns drift by in the dark; fireflies.
    let (span, slow, air) = if wide { (6.6, 0.5, 6.2) } else { (3.0, 1.0, 2.1) };
    for i in 0..9 {
        let n = i as f32;
        let x = frac((t - 100.0) * (0.021 + 0.004 * (i % 5) as f32) * slow + h11(n * 3.1)) * span - span / 2.0;
        s.put(44 + i, (v2(x, lerp(-0.36, 0.36, frac(n * 0.618 + 0.2)) + 0.025 * (t * 0.4 + n * 2.0).sin()), V2::at(0.2 * (t * 0.3 + n).sin())));
    }
    for i in 0..16 {
        let n = i as f32;
        let o = v2((h11(n) - 0.5) * air + 0.12 * (t * 0.5 + n * 2.0).sin(), (h11(n + 4.0) - 0.5) * 0.9 + 0.08 * (t * 0.7 + n).sin());
        s.put(53 + i, (o, ss(0.3, 0.9, (t * (1.1 + 0.5 * h11(n + 2.0)) + n * 3.0).sin()), 0.82 + 0.18 * n1(t * 5.0 + n * 9.0)));
    }

    // The fish: their backs, where the tail swings and the head hardly.
    for j in 0..if wide { 5 } else { 3 } {
        let n = j as f32;
        let v = (route(time, j) - route(time - 0.2, j)).len() / 0.2;
        let beat = time * (2.6 + n * 0.5);
        let mut back = [V2::default(); M + 1];
        for (i, o) in back.iter_mut().enumerate() {
            let s = i as f32 / (M - 1) as f32;
            let ago = s * LONG[j] / v.max(0.07);
            let a = route(time - ago, j);
            let d = (a - route(time - ago - 0.15, j)).unit();
            *o = a + d.left() * ((beat - s * 4.3).sin() * (0.006 + 0.046 * s * s) * LONG[j] * 1.9);
        }
        let (mut lo, mut hi) = (back[0], back[0]);
        for b in &back[..M] {
            (lo, hi) = (v2(lo.x.min(b.x), lo.y.min(b.y)), v2(hi.x.max(b.x), hi.y.max(b.y)));
        }
        let room = LONG[j] * 0.27;
        s.put(69 + j, ((lo + hi) / 2.0, (hi - lo) / 2.0 + v2(room, room)));
        s.put(74 + j, (0.5 + 0.5 * (time * 1.7 + n * 2.0).sin(), 0.5 * (beat - 5.1).sin(), 0.0, 0.0));
        for i in 0..M {
            s.put(79 + j * M + i, (back[i], back[i + 1] - back[i]));
        }
    }
}
