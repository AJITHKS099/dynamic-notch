//! The reef: who swims where, by day and by night.
#![allow(non_snake_case, unused_mut, unused_assignments)]

use super::*;
use std::f32::consts::TAU;

// Where a clownfish is.
fn home(t: f32, i: f32) -> V2 {
    let s = t * 0.42 + i * 2.6;
    let out_ = ss(0.1, 0.9, sin(t * 0.21 + i * 1.7)); // from time to time one ventures out
    return v2(-0.34 + (0.20 + 0.48 * out_) * sin(s) + 0.13 * sin(s * 2.3 + i), -0.055 + 0.10 * out_ + (0.055 + 0.07 * out_) * sin(s * 1.7 + i * 2.0) + 0.05 * i);
}
const VIEW: [V4; 27] = [v4(0.0, 0.0, 0.0, 0.0), v4(3.0, -0.20, -0.08, 0.45), v4(11.5, 0.05, 0.04, 0.30), v4(15.0, 0.50, 0.20, 1.00), v4(20.5, -0.10, 0.20, 1.05), v4(24.5, -0.10, 0.06, 0.35), v4(31.0, 0.0, 0.0, 0.0), v4(37.5, -0.35, 0.05, 0.25), v4(42.0, -0.62, 0.17, 0.75), v4(47.0, 0.0, 0.18, 0.95), v4(51.5, 0.62, 0.18, 0.85), v4(56.0, 0.15, 0.0, 0.12), v4(64.0, 0.0, 0.0, 0.0), v4(69.0, -0.10, 0.0, 0.10), v4(71.5, -0.36, -0.23, 1.55), v4(76.0, -0.36, -0.20, 1.35), v4(80.0, 0.0, 0.0, 0.05), v4(86.5, 0.32, 0.12, 0.80), v4(94.5, 0.20, 0.07, 0.90), v4(99.0, 0.0, 0.0, 0.15), v4(106.0, -0.30, -0.06, 0.20), v4(110.5, -0.60, -0.10, 1.05), v4(115.0, 0.0, -0.09, 1.20), v4(119.5, 0.62, -0.09, 1.05), v4(124.5, 0.52, -0.25, 1.25), v4(131.0, 0.48, -0.10, 0.95), v4(138.0, 0.0, 0.0, 0.05)];
const LATER: [V4; 3] = [v4(138.0, 0.0, 0.0, 0.05), v4(146.0, 0.0, 0.0, 0.0), v4(160.0, 0.0, 0.0, 0.0)];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let far = if wide { 2.1 } else { 1.0 };
    let night = ss(97.0, 107.0, t) * (1.0 - ss(136.0, 143.0, t));
    let scare = ss(60.0, 62.5, t) * (1.0 - ss(74.0, 79.0, t));
    s.put(0, (t, night, scare, ss(82.0, 94.0, t) * (1.0 - ss(98.0, 106.0, t)) + 0.8 * ss(139.0, 144.0, t) * (1.0 - ss(146.0, 150.0, t))));
    let mut cam = if t < 138.0 { shot(&VIEW, t) } else { shot(&LATER, t) };
    cam.follow(home(time, 1.0), 1.45, during(t, 2.5, 12.0, 2.2));
    let (at, near, _) = cam.held(time);
    let lanterns = if wide { 20 } else { 9 };
    s.put(1, (at, near, lanterns as f32));
    // The clownfish hide among the arms of their anemone from the shark, and to sleep.
    let hide = (ss(60.5, 62.0, t) * (1.0 - ss(75.0, 78.0, t))).max(ss(99.0, 103.0, t) * (1.0 - ss(141.0, 145.0, t)));
    for f in 0..2 {
        let n = f as f32;
        let side = if f == 1 { 1.0 } else { -1.0 };
        let nest = v2(-0.36 + if f == 1 { 0.060 } else { -0.055 } + 0.012 * (time * 0.9 + n * 2.0).sin(), -0.255 + 0.010 * (time * 1.3 + n).sin());
        let at = lerp(home(time, n), nest, hide);
        let v = (at - lerp(home(time - 0.12, n), nest + v2(0.004 * side, 0.0), hide)) / 0.12;
        let way = v.x / (v.x * v.x + 0.006).sqrt();
        s.put(2 + f, (at, way, 0.0));
        let tilt = V2::at(-(v.y * 1.6).clamp(-0.5, 0.5) * if way < 0.0 { -1.0 } else { 1.0 });
        // The beat is counted in whole turns, so that it stays exact however long this runs.
        let beat = (-time * (9.0 + 14.0 * v.len().min(0.5)) - n * 2.0) % TAU;
        s.put(4 + f, (tilt, beat, 0.0));
    }
    // The school: every one flashes as it turns.
    let mut school = vec![];
    for i in 0..if wide { 34 } else { 13 } {
        let n = i as f32;
        let r = h22(v2(n, 2.7));
        let a = time * 0.23 - 0.07 * r.x - 0.012 * (i % 13) as f32 + (i / 13) as f32 * 1.9;
        let o = v2(0.95 * far * a.sin() - 1.9 * far * scare - 2.6 * far * night, 0.165 + 0.09 * (a * 2.1).sin()) + v2((r.x - 0.5) * 0.50, (r.y - 0.5) * 0.24) + v2((time * 1.3 + n).sin(), (time * 1.7 + n * 2.0).cos()) * 0.012;
        let z = 0.085 + 0.025 * r.y;
        school.push((o, z * 1.1, (o, a.cos(), n + z).into()));
    }
    s.sort(160, 176, 76, &school);
    // Others on their way: a blue tang, and a butterfly fish.
    for g in 0..2 {
        let n = g as f32;
        let q = t * [0.071, 0.057][g] + n * 0.55 + 0.2;
        let dir = if q.floor() % 2.0 < 1.0 { 1.0 } else { -1.0 };
        let x = (frac(q) * 2.9 - 1.45) * dir * far + (scare + night) * 3.0 * far * if g == 1 { 1.0 } else { -1.0 };
        s.put(6 + g, (x, [0.06, -0.17][g] + 0.045 * (time * 0.6 + n * 3.0).sin() + 0.03 * h11(q.floor() + n), dir, 0.0));
    }
    let along = |from: f32, to: f32| (t - from) / (to - from);
    s.put(36, (if wide { 3.0 - (t - 8.0) * 0.25 } else { 1.35 - (t - 8.0) * 0.115 }, 0.215 + 0.05 * ((t - 8.0) * 0.35).sin(), 0.0, 0.0));
    let u = along(36.0, 58.0);
    s.put(37, (lerp(-1.6, 1.6, u) * far, 0.19 + 0.06 * (u * 7.0).sin(), 0.0, 0.0));
    let u = along(61.0, 75.0);
    s.put(38, (lerp(1.9, -1.9, u) * if wide { 1.8 } else { 1.0 }, 0.09 - 0.11 * ss(0.2, 0.6, u) + 0.03 * (u * 9.0).sin(), 0.0, 0.0));
    let u = along(106.0, 124.0);
    s.put(39, (lerp(-1.35, 1.35, u) * far, -0.125 + 0.07 * (u * 11.0).sin(), 0.0, 0.0));
    // Lanternfish, a few lights each, blinking to one another.
    for i in 0..lanterns {
        let n = i as f32;
        let h = h22(v2(n, 8.3));
        let dir = if h.y > 0.5 { 1.0 } else { -1.0 };
        let o = v2((frac(t * (0.05 + 0.05 * h.x) / far + h.y) * 2.6 - 1.3) * dir * far, -0.10 + 0.50 * h11(n + 4.0) + 0.03 * (t * 0.8 + n).sin());
        s.put(16 + i, (o, dir, ss(0.2, 0.8, (t * (1.2 + h.x) + n * 2.0).sin())));
    }
    // One night a year the corals spawn: small glowing pearls rise from them all at once.
    let mut pearls = vec![];
    if t > 122.0 && t < 143.0 {
        for i in 0..if wide { 66 } else { 54 } {
            let n = i as f32;
            let h = h22(v2(n, 17.3));
            let u = t - 122.8 - 9.0 * h11(n * 1.9 + 2.0);
            if u < 0.0 {
                continue;
            }
            let x = if i < 54 { lerp(0.02, 0.98, h.x) } else { lerp(-2.6, 3.2, h.x) };
            let o = v2(x + 0.045 * (u * 0.8 + n).sin() + 0.022 * u * (h.y - 0.5), -0.36 + 0.10 * h11(n + 5.0) + 0.050 * u + 0.0035 * u * u);
            pearls.push((o, 0.05, (o, ss(0.0, 0.6, u), h.y).into()));
        }
    }
    s.sort(40, 56, 104, &pearls);
    // Bubbles from under the reef, wobbling upward.
    for i in 0..8 {
        let n = i as f32;
        let l = frac(time * 0.115 + h11(n + 1.1) + (n / 4.0).floor() * 0.5);
        let x = if i < 4 { 0.13 } else { -0.08 } + 0.05 * (time * 1.9 + n * 2.0).sin() * (0.3 + l) + 0.05 * h11(n);
        s.put(8 + i, (x, -0.42 + 1.05 * l, (0.006 + 0.008 * h11(n + 6.6)) * (0.6 + 0.6 * l), l));
    }
}
