//! The dragon's night: where it flies, and everything that follows it.

use super::*;
use std::f32::consts::{PI, TAU};

const LONG: f32 = 4.3;
const N: usize = 46;
const R: f32 = 0.200; // of the coil
// The lengths of the parts of its way.
const OVER: f32 = 2.75;
const BEND: f32 = 0.581;
const BACK: f32 = 0.98;
const UP: f32 = 3.0;
const NECK: f32 = 0.46;
const STAY: f32 = OVER + BEND + BACK + UP + NECK;
/// When each act begins: the moon, the pearl, the storm, the lake, the other one.
const ACT: [f32; 6] = [0.0, 38.0, 66.0, 93.0, 120.0, 150.0];

/// Across the moon to the right, round, back, up in a coil, and on; +z is nearer.
fn moonway(mut s: f32) -> V3 {
    if s < OVER {
        return v3(-1.95 + s, 0.150 + 0.120 * (s * 4.6 + 0.4).sin() * (1.0 - ss(OVER - 0.9, OVER, s)), 0.12 * (s * 4.6).cos());
    }
    s -= OVER;
    if s < BEND {
        let a = PI / 2.0 - s / BEND * PI;
        return v3(0.80 + 0.185 * a.cos(), -0.035 + 0.185 * a.sin(), 0.10 - 0.20 * s / BEND);
    }
    s -= BEND;
    if s < BACK {
        let q = s / BACK;
        return v3(0.80 - 1.07 * q, -0.220 - 0.050 * ss(0.0, 1.0, q) + 0.050 * (q * TAU).sin(), lerp(-0.10, -R, q));
    }
    s -= BACK;
    if s < UP {
        let q = s / UP;
        let (a, r) = (-PI / 2.0 - q * 2.5 * TAU, R * (1.0 - 0.14 * q));
        return v3(-0.27 + a.cos() * r, -0.270 + 0.375 * q, a.sin() * r);
    }
    s -= UP;
    if s < NECK {
        let q = s / NECK;
        return v3(-0.27 + 0.30 * q, 0.105 + 0.130 * ss(0.0, 1.0, q) + 0.03 * (q * PI).sin(), 0.172 - 0.07 * q);
    }
    s -= NECK;
    v3(0.03 + 0.72 * s, 0.235 + 0.12 * (s * 3.6).sin() * ss(0.0, 0.6, s) - 0.03 * s, 0.10 * (s * 3.4).cos())
}
/// The pearl's path: loops that never close, and the dragon some way behind on the same path.
fn chase(s: f32) -> V3 {
    v3(-1.5 + 1.55 * ss(0.0, 2.2, s) + 0.74 * (s * 0.92).sin() * ss(0.4, 2.2, s) + 1.9 * sq((s - 15.2).max(0.0) * 0.42), 0.02 + 0.25 * (s * 1.39 + 0.7).sin() + 0.07 * (s * 2.7).sin(), 0.22 * (s * 1.84 + 1.0).sin())
}
/// Up and down through the clouds of the storm.
fn stormway(s: f32) -> V3 {
    v3(lerp(1.9, 0.05, ss(0.0, 2.4, s)) - 0.80 * (s * 0.83 - 0.9).sin() * ss(0.8, 3.0, s) + 0.16 * (s * 2.2).sin() - 1.1 * sq((s - 10.6).max(0.0)), 0.02 + 0.30 * (s * 1.27 + 2.4).sin() + 0.09 * (s * 2.9).sin(), 0.22 * (s * 1.45 + 1.0).cos())
}
/// Low over the water, up in an arc, down again; then back in leaps, diving under between them.
fn lakeway(s: f32) -> V3 {
    if s < 5.5 {
        return v3(-1.7 + 0.62 * s, -0.045 + 0.24 * sq((s * 0.80 - 0.6).sin().max(0.0)) + 0.035 * (s * 3.1).sin(), 0.10 * (s * 2.0).cos());
    }
    let s = s - 5.5;
    v3(1.72 - 0.58 * s, lerp(-0.06, -0.245 + 0.36 * (s * 2.05 - 1.3).sin(), ss(0.4, 1.3, s)), 0.10 * (s * 2.0 + 11.0).cos())
}
/// Two that circle one another.
fn circle(s: f32, side: f32) -> V3 {
    let (a, near, r) = (s * 1.52 + if side > 0.0 { 0.0 } else { PI }, ss(-1.2, 2.6, s), 0.46);
    let off = (s - 16.5).max(0.0);
    v3(a.cos() * r - side * 1.7 * (1.0 - near) + side * 0.42 * off * off, a.sin() * r * 0.50 + 0.01 + 0.10 * off * off, (a + 0.8).sin() * 0.26)
}

pub fn cast(s: &mut Stage) {
    let (time, t) = (s.t, s.t % 150.0);
    let act = ACT[1..5].iter().filter(|a| t >= **a).count();
    let u = t - ACT[act];
    const MOON: V3 = v3(0.95, 0.88, 0.70);
    let strike = (t / 3.1).floor();
    let b = frac(t / 3.1) * 3.1;
    let flash = if act == 2 && h11(strike + 2.0) >= 0.3 { (-b * 6.0).exp() + if b >= 0.155 { 0.8 * (-(b - 0.155) * 9.0).exp() } else { 0.0 } } else { 0.0 };
    s.put(0, (t, act as f32, u, flash));
    s.put(1, [MOON, MOON * 0.75, v3(0.34, 0.42, 0.62), v3(1.35, 0.66, 0.34), v3(1.0, 0.62, 0.48)][act] + v3(0.9, 1.0, 1.4) * flash);
    s.put(2, match act {
        2 => v3(0.045, 0.055, 0.085),
        3 => v3(0.16, 0.10, 0.15),
        _ => v3(0.045, 0.065, 0.13),
    });
    // From one act to the next through a moment of dark.
    let dark = ACT[1..].iter().map(|a| ss(0.05, 0.9, (t - a).abs())).fold(ss(0.0, 0.7, t), f32::min);

    let pearl_at = 0.62 * (u - 0.9) + 0.12 * (u * 0.9).sin() + 0.62 + 0.10 * (u * 2.1).sin();
    if act == 1 {
        let q = chase(pearl_at);
        s.put(3, (q.x, q.y - q.z * 0.14, 0.0, dark));
        for n in 0..9 {
            let (h, n1) = (chase(pearl_at - 0.05 - 0.07 * n as f32), n as f32);
            s.put(124 + n, (h.x + 0.02 * (n1 * 5.0 + t * 3.0).sin(), h.y - h.z * 0.14 + 0.02 * (n1 * 3.0 + t * 4.0).cos(), 1.0 - n1 / 9.0, 0.0));
        }
    } else {
        s.put(3, (0.0, 0.0, 0.0, dark));
    }

    for who in 0..if act == 4 { 2 } else { 1 } {
        let (at, mut held, mut back, mut out, mut fire, mut breath, jaw);
        (held, back, out, fire, breath) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let twice = |a: f32, b: f32| during(u, a, b, 0.4) + during(u, 17.5, 20.5, 0.4);
        match act {
            0 => {
                // Out over 14 seconds, slowing down; from 23 on, away again. On a whole notch it comes from farther out.
                let (q, from) = (sat(t / 14.5), if s.wide() { -1.1 } else { 0.2 });
                at = if t < 23.0 { from + (STAY - from) * (1.0 - (1.0 - q) * (1.0 - q) * (0.55 + 0.45 * (1.0 - q))) } else { STAY + 0.80 * (t - 23.0) * ss(0.0, 1.0, (t - 23.0) / 1.4) };
                held = during(t, 13.6, 23.8, 1.0);
                // It draws back, then throws its head forward; the jaw stays open while it burns.
                back = ss(15.2, 16.7, t) * (1.0 - ss(16.9, 17.2, t));
                out = ss(16.9, 17.25, t) * (1.0 - ss(21.6, 22.4, t));
                breath = back;
                fire = ss(17.0, 17.4, t) * (1.0 - ss(20.9, 21.5, t));
                jaw = 0.10 + 0.30 * back + 0.95 * ss(16.9, 17.15, t) * (1.0 - ss(21.2, 21.9, t)) + 0.10 * (time * 2.0).sin() * (1.0 - held);
            }
            1 => (at, jaw) = (0.62 * (u - 0.9) + 0.12 * (u * 0.9).sin(), 0.25 + 0.35 * ss(0.3, 0.9, (u * 1.7).sin())),
            2 => {
                let roar = during(u, 11.5, 14.5, 0.5);
                (at, jaw) = (0.46 * u + 0.15 * (u * 0.8).sin(), 0.12 + 0.9 * roar);
                breath = 0.55 * roar;
            }
            3 => (at, jaw) = (0.46 * u, 0.12),
            _ => {
                at = 0.62 * u - 1.0 + 0.9 * ss(21.0, 27.0, u);
                // The one breathes fire, the other answers with blue.
                fire = if who == 1 { twice(12.6, 15.4) } else { twice(9.0, 12.0) };
                jaw = 0.10 + 0.9 * fire;
            }
        }
        let long = LONG * if act == 4 { 0.80 } else { 1.0 };
        let mut spine = [V3::default(); N + 1];
        for (i, p) in spine.iter_mut().enumerate() {
            let u = i as f32 / N as f32;
            let s = at - u * long;
            let mut a = match act {
                0 => moonway(s),
                1 => chase(s),
                2 => stormway(s),
                3 => lakeway(s),
                _ => circle(s, if who == 1 { -1.0 } else { 1.0 }),
            };
            // Seen a little from above.
            a.y -= a.z * if act == 0 { 0.34 } else { 0.14 };
            let w = ss(0.75, 0.0, u * LONG) * held;
            a.x += w * (-0.085 * back + 0.045 * out + 0.006 * (time * 37.0).sin() * fire);
            a.y += w * (0.030 * back - 0.010 * out + 0.004 * (time * 31.0).sin() * fire) + (0.008 * (time * 1.7 - s * 2.0).sin() + 0.004 * (time * 3.1 + s * 5.0).sin()) * (1.0 + held);
            *p = a;
        }
        let head = spine[0];
        let aim = held * (0.10 * (time * 0.8).sin() * (1.0 - out) - 0.14 * out + 0.32 * back);
        let ahead = lerp((spine[0] - spine[2]).unit(), v3(aim.cos(), aim.sin(), 0.25), held).unit();
        let crown = (v3(0.0, 1.0, 0.0) - ahead * ahead.y).unit();
        let k = 4 + who * 60;
        s.put(k, (head, fire));
        s.put(k + 1, (ahead, jaw));
        s.put(k + 2, (crown, breath));
        s.put(k + 3, if who == 1 { v3(0.42, 0.020, 0.016) } else { v3(0.012, 0.235, 0.130) });
        let (since, rest) = match (act, who) {
            (0, _) => (t - 17.0, 20.9 - t),
            (4, 0) => if u < 15.0 { (u - 9.0, 11.6 - u) } else { (u - 17.5, 20.1 - u) },
            (4, _) => if u < 16.0 { (u - 12.6, 15.0 - u) } else { (u - 17.5, 20.1 - u) },
            _ => (0.0, 0.0),
        };
        s.put(k + 4, (since, rest, 0.0, 0.0));
        // Its body in eight parts, each with the room it takes.
        for g in 0..8 {
            let part = &spine[g * 6..(g * 6 + 7).min(N + 1)];
            let (mut lo, mut hi) = (v2(9.0, 9.0), v2(-9.0, -9.0));
            for p in part {
                (lo, hi) = (v2(lo.x.min(p.x), lo.y.min(p.y)), v2(hi.x.max(p.x), hi.y.max(p.y)));
            }
            let room = 0.135 - 0.060 * (g * 6) as f32 / N as f32;
            s.put(k + 5 + g, ((lo + hi) / 2.0, (hi - lo) / 2.0 + v2(room, room)));
        }
        for (i, p) in spine.iter().enumerate() {
            s.put(k + 13 + i, *p);
        }
        // Where its body goes through the water of the lake.
        if act == 3 {
            const LAKE: f32 = -0.235;
            let cuts: Vec<_> = spine.windows(2).filter(|w| (w[0].y - LAKE) * (w[1].y - LAKE) < 0.0).map(|w| w[0].x).take(8).collect();
            for (i, x) in cuts.iter().enumerate() {
                s.put(133 + i, (*x, 0.0, 0.0, 0.0));
            }
            s.put(141, (cuts.len() as f32, 0.0, 0.0, 0.0));
        }
    }
    // A bolt in the open, with two branches.
    if flash > 0.05 {
        let mut a = v2(h11(strike) * 1.6 - 0.8, 0.52);
        for n in 0..10 {
            s.put(142 + n, (a, a + v2((h11(strike + n as f32 * 3.0 - 3.0) - 0.5) * 0.34, -0.11)));
            a += v2((h11(strike * 11.0 + n as f32) - 0.5) * 0.17, -0.085);
        }
    }
    // When it has gone, another one, very far away, swims across the moon.
    let x = lerp(0.62, -0.95, (t - 29.5) / 8.0);
    for f in 0..14 {
        let f1 = f as f32;
        s.put(152 + f, (x + 0.026 * f1, 0.135 + 0.020 * (f1 * 0.62 - t * 3.4).sin() + 0.03 * (t * 0.7).sin(), 0.0, 0.0));
    }
}
