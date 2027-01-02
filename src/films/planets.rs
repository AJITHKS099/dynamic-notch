//! The planets: which one it is now, and what goes round it.

use super::*;
use std::f32::consts::{PI, TAU};

/// Sun, Mercury, Venus, Earth, Mars, the belt of rocks, Jupiter, Saturn, Uranus, Neptune, Pluto: by the number the shader
/// knows each one by, how large it is, and how its axis stands.
const TOUR: [(f32, f32, f32); 11] =
    [(5.0, 0.360, 0.50), (6.0, 0.250, 0.50), (7.0, 0.375, 0.50), (0.0, 0.375, 0.41), (1.0, 0.375, 0.44), (10.0, 0.375, 0.50), (2.0, 0.375, 0.06), (3.0, 0.245, 0.30), (8.0, 0.300, 1.62), (4.0, 0.375, 0.50), (9.0, 0.285, 0.20)];
/// The moons a wide picture has room for: whose, where beside it at the start and how far that moves (in radii of the
/// planet), how high, how large, and its colour.
const MOONS: [(f32, f32, f32, f32, f32, V3); 17] = [
    (1.0, -2.2, 0.7, 0.30, 0.055, v3(0.36, 0.28, 0.23)),
    (1.0, 3.3, -0.4, -0.25, 0.036, v3(0.40, 0.34, 0.29)),
    (2.0, -2.5, 0.8, 0.22, 0.056, v3(0.85, 0.78, 0.66)),
    (2.0, 2.9, -0.7, 0.30, 0.088, v3(0.52, 0.45, 0.38)),
    (2.0, 4.6, 0.5, -0.20, 0.080, v3(0.30, 0.26, 0.23)),
    (3.0, 3.2, 0.9, 0.55, 0.050, v3(0.95, 0.97, 1.0)),
    (3.0, -4.3, 0.6, -0.35, 0.135, v3(0.95, 0.56, 0.17)),
    (3.0, 5.2, -0.7, -0.30, 0.065, v3(0.72, 0.70, 0.66)),
    (3.0, 7.2, 0.4, 0.35, 0.070, v3(0.46, 0.35, 0.27)),
    (8.0, -2.6, 0.5, 0.55, 0.050, v3(0.70, 0.70, 0.72)),
    (8.0, 2.9, 0.6, -0.45, 0.075, v3(0.60, 0.55, 0.53)),
    (8.0, 4.9, -0.5, 0.30, 0.078, v3(0.52, 0.47, 0.46)),
    (4.0, -2.8, -0.6, -0.30, 0.100, v3(0.92, 0.77, 0.74)),
    (4.0, 3.8, 0.5, 0.35, 0.045, v3(0.44, 0.43, 0.44)),
    (9.0, 2.8, -0.5, 0.25, 0.500, v3(0.58, 0.51, 0.48)),
    (9.0, -3.1, 0.5, 0.60, 0.055, v3(0.76, 0.72, 0.70)),
    (9.0, 5.6, 0.4, -0.55, 0.048, v3(0.70, 0.67, 0.64)),
];

pub fn cast(s: &mut Stage) {
    let (time, wide) = (s.t, s.wide());
    let q = time / 15.0 + 0.5;
    let (i, f) = (q.floor(), frac(q));
    let high = -0.012 + 0.02 * (time * 0.3).sin();
    // Each one glides in, turns below us, and glides on. On a wide picture they lie along one path, just so far apart that
    // the next one shows when this one leaves.
    let apart = s.half + 0.65;
    let gone = ss(0.83, 1.17, f) + ss(0.83, 1.17, f + 1.0) - 1.0;
    let x = if wide { -apart * (0.05 * (f - 0.5) + 0.95 * gone) } else { 1.42 * (1.0 - ss(-0.02, 0.17, f)) - 1.42 * ss(0.85, 1.02, f) - 0.16 * (f - 0.5) };
    let two = [(i, f, x), if x > 0.0 { (i - 1.0, f + 1.0, x - apart) } else { (i + 1.0, f - 1.0, x + apart) }];
    let first = (wide && x > 0.0) as usize;
    let border = if wide { x + if x > 0.0 { -0.5 } else { 0.5 } * apart } else { 99.0 };
    let pass = if wide { (i - x / apart) * 1.9 } else { (i + ss(0.85, 1.02, f) * 0.5 + ss(-0.02, 0.17, f) * 0.5) * 0.9 };
    s.put(6, (border, pass + time * 0.003, if wide { 1.5 } else { 0.9 }, 0.0));
    s.put(7, (99.0, 0.0, 0.0, 0.0));
    let lean = 0.30 + 0.05 * (time * 0.09).sin();
    for side in 0..1 + wide as usize {
        let (i, f, x) = two[side ^ first];
        let (k, at) = (side * 40, v2(x, high));
        let (kind, size, tilt) = TOUR[(i as i32).rem_euclid(11) as usize];
        let size = size * (1.0 + 0.10 * (f * PI).sin());
        s.put(k, (kind, f, size, 0.0));
        s.put(k + 2, (V2::at(tilt), V2::at(lean)));
        s.put(k + 3, (V2::at((time * if kind == 2.0 { 0.13 } else { 0.085 } + i * 1.9) % TAU), v2(0.0, 0.0)));
        let mut moons = 0;
        if kind == 10.0 {
            // Between Mars and Jupiter: rocks great and small, and a comet that comes close.
            let rocks = if wide { 44 } else { 13 };
            s.put(7, (if wide { lerp(3.6, -2.8, ss(0.05, 0.98, f)) + x } else { lerp(1.25, -0.95, ss(0.05, 0.95, f)) }, 0.26 - 0.34 * f, rocks as f32, 0.0));
            for i in 0..rocks {
                let n = i as f32;
                let r = h22(v2(n, 4.4));
                let z = (0.020 + 0.115 * r.x * r.x) * if i == 12 { 1.25 } else { 1.0 };
                let far = frac(r.y + f * (0.25 + 1.9 * z) * if wide { 0.35 } else { 1.0 } + 0.1);
                s.put(80 + i * 2, (if wide { far * 7.4 - 3.7 + x } else { far * 3.0 - 1.5 }, -0.42 + 0.84 * h11(n + 6.0), z, 0.0));
                s.put(81 + i * 2, (V2::at(time * (h11(n) - 0.5) * 0.9), 0.0, 0.0));
            }
        } else if wide {
            for (_, far, goes, up, r, tint) in MOONS.iter().filter(|m| m.0 == kind) {
                s.put(k + 20 + moons * 2, (at + v2(far + goes * (f - 0.5), *up) * size, r * size * if kind == 9.0 { 1.0 } else { 1.25 }, 0.0));
                s.put(k + 21 + moons * 2, (*tint, moons as f32 * 5.3 + kind));
                moons += 1;
            }
        }
        s.put(k + 1, (at, 0.0, moons as f32));
    }
}
