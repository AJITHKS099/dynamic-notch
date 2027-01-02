//! Holi: a fire the night before, and then a white street that does not stay white.

use super::party::*;
use super::*;
use std::f32::consts::TAU;

const VIEW: [V4; 15] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(12.0, 0.0, -0.05, 0.35),
    v4(23.0, 0.0, 0.0, 0.0),
    v4(25.0, 0.0, 0.0, 0.0),
    v4(36.0, 0.0, -0.05, 0.30),
    v4(50.0, 0.0, 0.0, 0.0),
    v4(62.0, -0.15, -0.06, 0.45),
    v4(74.0, 0.0, 0.0, 0.0),
    v4(88.0, 0.0, -0.04, 0.25),
    v4(100.0, 0.0, 0.0, 0.0),
    v4(112.0, 0.10, -0.06, 0.45),
    v4(124.0, 0.0, 0.0, 0.0),
    v4(138.0, 0.0, 0.0, 0.10),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];
/// Everybody who plays: where they stand, and how tall they are.
const PEOPLE: [(f32, f32); 11] = [(-0.62, 0.30), (-0.38, 0.33), (-0.13, 0.27), (0.12, 0.32), (0.37, 0.29), (0.63, 0.33), (-1.35, 0.31), (-1.75, 0.28), (1.30, 0.30), (1.85, 0.33), (2.60, 0.29)];

/// The throws: every one starts in somebody's hand, bursts over the street and stains whoever stands there.
fn throw(n: f32, many: f32) -> (f32, usize, V2, f32) {
    let from = 27.0 + n * 1.02 - 0.0022 * n * n;
    let who = (h11(n * 1.7 + 3.0) * many) as usize;
    let to = v2(PEOPLE[(h11(n * 2.9 + 8.0) * many) as usize].0 + 0.16 * (h11(n) - 0.5), -0.04 + 0.26 * h11(n + 5.0));
    (from, who, to, frac(n * 0.381_966 + 0.02))
}

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let place = on(t > 24.0);
    s.put(0, (t, place, t - 24.0 * place, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + during(t, 23.3, 24.7, 0.68)));
    let (at, near, _) = shot(&VIEW, t).held(time);
    let many = if wide { 11 } else { 6 };
    s.put(1, (at, near, many as f32));
    // Clouds of powder: those of the last six seconds hang in the air.
    let mut clouds = vec![];
    let mut stains = [[0.0f32; 4]; 11];
    for i in 0..112 {
        let n = i as f32;
        let (from, who, to, hue) = throw(n, many as f32);
        if t < from || from > 139.0 {
            continue;
        }
        let u = t - from;
        // What once has hit somebody stays on the shirt, and the street gets more and more colourful.
        for (k, p) in PEOPLE.iter().enumerate().take(many) {
            if (p.0 - to.x).abs() < 0.17 && u > 0.7 {
                let old = stains[k];
                let a = (1.0 - old[1]) * 0.42;
                stains[k] = [hue, (old[1] + a).min(0.92), old[0], frac(n * 0.27)];
            }
        }
        if u < 6.2 {
            let hand = v2(PEOPLE[who].0, -0.06);
            clouds.push((u, hand, to, hue, n));
        }
    }
    clouds.reverse();
    for i in 0..8 {
        if let Some((u, hand, to, hue, n)) = clouds.get(i) {
            let f = ss(0.0, 0.55, *u);
            let o = if *u < 0.55 { lerp(*hand, *to, f) + v2(0.0, 0.10 * 4.0 * f * (1.0 - f)) } else { *to + v2(0.018 * u * (n * 2.0).sin(), 0.10 - 0.030 * (u - 0.55) - 0.10 * (-(u - 0.55) * 3.0).exp()) };
            s.put(4 + i, (o, *u, hue + n.floor()));
        } else {
            s.put(4 + i, (99.0, 0.0, 9.0, 0.0));
        }
    }
    for (i, (x, size)) in PEOPLE.iter().enumerate().take(many) {
        let n = i as f32;
        let last = (0..112).map(|k| throw(k as f32, many as f32)).filter(|k| k.1 == i && t >= k.0 - 0.45 && t < k.0 + 0.35).map(|k| t - k.0).next_back();
        let arm = last.map_or(0.0, |u| if u < 0.0 { ss(-0.45, -0.1, u) * -1.0 } else { 1.0 - ss(0.05, 0.35, u) });
        // They dance, more and more wildly.
        let wild = 0.3 + 0.7 * ss(40.0, 80.0, t);
        s.put(12 + i * 2, (x + 0.030 * wild * (t * 1.9 + n * 2.3).sin(), *size, t * (4.2 + 0.5 * h11(n)) + n * 1.7, arm));
        s.k[13 + i * 2] = stains[i];
    }
    // Water: two long syringes, balloons that burst, and a rain of colour at the end.
    s.put(2, (during(t, 52.0, 72.0, 0.6), 0.5 + 0.5 * (t * 0.9).sin(), ss(124.0, 134.0, t), during(t, 96.0, 122.0, 2.0)));
    s.put(3, (ss(24.0, 120.0, t), during(t, 76.0, 95.0, 1.5), frac(t * 0.37), (t * 0.37).floor()));
    let mut bits = drift(s, 26, t, if place > 0.5 { 0.06 } else { -0.16 }, 0.07, 0.03, |o, h, n| (o, 0.005 + 0.007 * h, n + 0.5 * h).into());
    if (76.0..96.0).contains(&t) {
        // Balloons full of water, from roof to roof.
        for i in 0..14 {
            let n = i as f32;
            let u = (t - 76.6 - n * 1.28) / 0.9;
            if !(0.0..1.7).contains(&u) {
                continue;
            }
            let (a, b) = (if i % 2 == 0 { -0.9 } else { 0.9 }, lerp(-0.5, 0.5, h11(n + 4.0)));
            if u < 1.0 {
                let o = v2(lerp(a, b, u), lerp(0.28, -0.12, u) + 0.9 * u * (1.0 - u));
                bits.push((o, 0.06, (o, 0.030, 1000.0 + n).into()));
            } else {
                for k in 0..11 {
                    let (h, v) = (h22(v2(k as f32, n)), (u - 1.0) * 0.9);
                    let o = v2(b, -0.12) + V2::at(TAU * h.x) * (0.55 * v * (0.4 + h.y)) + v2(0.0, 0.35 * v - 1.3 * v * v);
                    bits.push((o, 0.03, (o, 0.013 * (1.0 - v), 2000.0 + n).into()));
                }
            }
        }
    }
    s.sort(36, 52, 200, &bits);
}
