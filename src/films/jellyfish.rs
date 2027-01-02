//! The deep: where each jellyfish is and how it beats, and who passes by.

use super::*;
use std::f32::consts::TAU;

const VIEW: [V4; 11] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(60.0, 0.0, 0.0, 0.0),
    v4(64.5, -0.05, 0.05, 0.45),
    v4(70.0, 0.12, -0.02, 0.95),
    v4(74.0, 0.0, 0.0, 0.1),
    v4(79.0, -0.08, 0.1, 0.55),
    v4(83.5, -0.02, 0.07, 0.85),
    v4(87.5, 0.04, 0.04, 1.0),
    v4(91.5, 0.0, 0.0, 0.15),
    v4(96.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];
/// Where each one drifts, its size, its pace and its colours; the first six are those of the small strip.
const KIND: [V4; 14] = [
    v4(-0.72, 0.070, 0.30, 0.0),
    v4(0.34, 0.058, 0.37, 1.0),
    v4(0.84, 0.066, 0.33, 2.0),
    v4(0.56, 0.150, 0.40, 1.0),
    v4(-0.56, 0.170, 0.35, 2.0),
    v4(0.03, 0.225, 0.30, 0.0),
    v4(-1.28, 0.062, 0.34, 1.0),
    v4(1.50, 0.072, 0.31, 0.0),
    v4(2.72, 0.060, 0.36, 2.0),
    v4(1.22, 0.165, 0.36, 0.0),
    v4(-1.72, 0.205, 0.31, 1.0),
    v4(2.02, 0.215, 0.30, 2.0),
    v4(3.18, 0.180, 0.34, 1.0),
    v4(2.52, 0.140, 0.39, 0.0),
];
/// Far ones first.
const ORDER: [usize; 14] = [0, 1, 2, 6, 7, 8, 13, 3, 9, 4, 12, 10, 11, 5];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    s.put(1, shot(&VIEW, t).held(time));
    let u = (t - 47.0) / 27.0;
    let combs = if t > 58.0 && t < 80.0 { if wide { 3 } else { 1 } } else { 0 };
    s.put(2, (if wide { lerp(4.9, -3.7, u) } else { lerp(2.9, -2.9, u) }, 0.05 + 0.06 * (u * 6.0).sin(), combs as f32, 0.0));
    // Comb jellies: glass, with rows of small oars.
    for i in 0..combs {
        let (from, late) = [(-0.62, 0.0), (1.35, 0.6), (-1.95, -0.5)][i];
        let n = i as f32;
        let here = ss(59.0, 63.0, t) * (1.0 - ss(75.5, 79.0, t));
        s.put(6 + i, (from + 1.2 * (t - 59.0) / 20.0, 0.17 + 0.05 * (n * 2.0).sin() - 0.012 * (t - 59.0) + 0.020 * (t * 0.9 + n * 2.0).sin(), -0.55 + late, here));
    }
    // The angler, its lamp, and someone small and curious.
    let u = t - 73.0;
    let (come, leave) = (ss(5.0, 11.0, u), ss(17.0, 21.5, u));
    let o = v2(0.34 - 0.10 * come + if wide { 4.2 } else { 1.5 } * leave, 0.03 + 0.03 * (t * 0.7).sin());
    let lure = o + v2(-0.34 + 0.03 * (t * 1.3).sin(), 0.10 + 0.035 * (t * 1.9).sin());
    s.put(3, (o, lure));
    let (near, flees) = (ss(if wide { 1.0 } else { 3.0 }, 12.6, u), ss(13.3, 14.4, u));
    let side = if wide { 2.6 } else { 1.1 };
    let w = lerp(v2(-side, -0.22), lure + v2(-0.11, -0.03), near) + v2(-side - 0.5, 0.25) * (flees * flees) + v2((t * 3.0).sin(), (t * 2.3).cos()) * 0.012;
    s.put(4, (w, flees, 0.0));
    // The giant, and the diving boat.
    let u = (t - 93.0) / 27.0;
    let giant = v2(if wide { lerp(4.1, -5.0, u) } else { lerp(1.55, -2.6, u) }, 0.24 + 0.05 * (t * 0.5).sin());
    let u = t - 117.0;
    let off = sq((u - 19.5).max(0.0) / 5.0);
    let from = if wide { 2.7 } else { 1.45 };
    s.put(5, (giant, v2(-from + (from - 0.45) * ss(0.0, 8.0, u) + 0.05 * (t * 0.4).sin() - if wide { 2.6 } else { 1.3 } * off, -0.10 + 0.03 * (t * 0.6).sin() + 0.5 * off)));

    // The jellyfish, weaving slowly past one another. Gone while it is black.
    let away = during(t, 46.0, 95.0, 5.0).max(during(t, 97.0, if wide { 114.0 } else { 117.0 }, 3.0) * 0.8);
    let answer = during(t, 124.0, 137.0, 2.0);
    let mut many = 0;
    for &i in ORDER.iter().filter(|&&i| wide || i < 6) {
        let (k, j) = (KIND[i], i as f32);
        let clock = time * k.z * (1.9 - k.y * 3.2) + j * 0.37;
        // A push upward with every beat, and a slow sinking between.
        let beat = frac(clock);
        let push = 0.16 * k.y * (ss(0.03, 0.42, beat) - beat);
        let x = k.x + 0.17 * (t * 0.083 + j * 2.1).sin() + 0.05 * (t * 0.21 + j).sin();
        let small = k.y < 0.1;
        let y = if small { 0.20 } else { 0.115 } + 0.165 * (t * 0.067 + j * 2.4).sin() + push * 1.6 + away * (1.35 + 0.3 * (i % 3) as f32);
        if y > 0.95 {
            continue;
        }
        let z = k.y * (1.0 + 0.13 * (t * 0.059 + j * 1.3).sin());
        let lean = 0.22 * (t * 0.13 + j * 1.7).sin() + 0.10 * (t * 0.083 + j * 2.1).cos();
        let (skin, heart) = [(v3(0.20, 0.52, 1.0), v3(1.0, 0.30, 0.62)), (v3(0.75, 0.22, 0.95), v3(1.0, 0.55, 0.25)), (v3(0.10, 0.85, 0.80), v3(0.55, 1.0, 0.45))][k.w as usize];
        // They answer the lights of the boat.
        let lit = v3(0.0, 0.33, 0.67) + V3::splat(t * 0.35 + j * 0.17);
        let skin = lerp(skin, V3::splat(0.5) + cos(lit * TAU) * 0.5, answer * 0.8);
        s.put(16 + many * 4, (x, y, z, if small { 0.30 } else { 0.85 } * (1.0 + 0.5 * answer)));
        s.put(17 + many * 4, (V2::at(lean), clock, j * 3.3));
        s.put(18 + many * 4, (skin, if small { 0.10 } else { 0.012 }));
        s.put(19 + many * 4, heart);
        many += 1;
    }
    s.put(0, (t, during(t, 71.0, 93.0, 3.0), ss(138.0, 147.0, t) * (1.0 - ss(148.5, 150.0, t)), many as f32));
}
