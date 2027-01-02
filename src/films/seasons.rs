//! A year: the season, the light, the wind in the tree, and where the camera looks.
#![allow(non_snake_case, unused_mut, unused_assignments)]

use super::*;
use std::f32::consts::TAU;

const VIEW: [V4; 26] = [v4(0.0, 0.24, 0.17, 1.55), v4(4.0, 0.16, 0.18, 1.25), v4(8.5, -0.34, 0.0, 0.32), v4(14.0, -0.40, 0.03, 0.50), v4(21.0, -0.30, 0.0, 0.30), v4(26.5, 0.0, 0.0, 0.0), v4(32.5, 0.06, 0.02, 0.12), v4(35.0, 0.035, 0.115, 2.1), v4(39.5, 0.05, 0.13, 1.9), v4(43.5, 0.28, -0.10, 0.95), v4(58.0, 0.30, -0.08, 0.80), v4(63.0, -0.25, -0.06, 0.45), v4(67.5, -0.42, -0.19, 1.45), v4(71.5, -0.38, -0.17, 1.30), v4(76.0, -0.1, 0.05, 0.15), v4(82.0, 0.36, -0.13, 0.95), v4(90.0, 0.40, -0.20, 1.45), v4(97.0, 0.05, -0.16, 0.95), v4(110.0, 0.06, -0.12, 0.80), v4(112.0, 0.27, 0.125, 2.0), v4(115.0, 0.275, 0.125, 2.15), v4(117.0, 0.05, 0.0, 0.45), v4(120.0, -0.48, -0.19, 1.05), v4(128.0, -0.36, -0.12, 0.70), v4(133.0, 0.0, 0.02, 0.0), v4(150.0, 0.24, 0.17, 1.55)];
const LATE: [V4; 5] = [v4(133.0, 0.0, 0.02, 0.0), v4(138.0, -0.02, 0.27, 1.05), v4(141.5, -0.10, 0.06, 0.35), v4(145.0, -0.05, 0.02, 0.10), v4(150.1, 0.24, 0.17, 1.55)];
const BRANCH: [V4; 13] = [v4(0.010, -0.33, -0.030, -0.10), v4(-0.030, -0.10, 0.010, 0.06), v4(-0.022, -0.05, -0.16, 0.07), v4(-0.16, 0.07, -0.32, 0.10), v4(-0.16, 0.07, -0.20, 0.20), v4(0.010, 0.06, -0.05, 0.20), v4(0.010, 0.06, 0.10, 0.17), v4(-0.002, 0.00, 0.17, 0.055), v4(0.17, 0.055, 0.36, 0.085), v4(0.17, 0.055, 0.22, 0.18), v4(-0.05, 0.20, -0.02, 0.32), v4(0.10, 0.17, 0.13, 0.28), v4(-0.05, 0.20, -0.15, 0.29)];
const CLUMP: [V3; 11] = [v3(-0.02, 0.305, 0.150), v3(-0.19, 0.225, 0.145), v3(0.17, 0.240, 0.150), v3(-0.34, 0.105, 0.115), v3(0.33, 0.125, 0.120), v3(-0.09, 0.165, 0.130), v3(0.08, 0.140, 0.125), v3(-0.23, 0.060, 0.090), v3(0.23, 0.050, 0.090), v3(0.44, 0.045, 0.070), v3(-0.44, 0.030, 0.065)];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let y = t / 150.0 * 4.0; // 0 spring, 1 summer, 2 autumn, 3 winter
    let spring = ss(3.72, 4.0, y) + 1.0 - ss(0.72, 1.02, y);
    let summer = ss(0.72, 1.02, y) * (1.0 - ss(1.72, 2.02, y));
    let autumn = ss(1.72, 2.02, y) * (1.0 - ss(2.72, 2.95, y));
    let winter = ss(2.72, 2.95, y) * (1.0 - ss(3.72, 4.0, y));
    // Buds open at the end of winter; the leaves go one by one in autumn.
    let leaves = if y > 3.0 { ss(3.76, 4.0, y) } else { 1.0 - ss(2.25, 2.84, y) };
    let fall = ss(2.10, 2.35, y) * (1.0 - ss(2.80, 2.95, y));
    let dusk = ss(1.40, 1.62, y) * (1.0 - ss(1.80, 2.02, y));
    let shower = during(t, 25.5, 31.0, 1.2);
    let of = |a: V3, b: V3, c: V3, d: V3| a * spring + b * summer + c * autumn + d * winter;
    let sun = lerp(of(v3(1.05, 0.92, 0.80), v3(1.15, 1.02, 0.72), v3(1.20, 0.74, 0.40), v3(0.50, 0.60, 0.84)), v3(0.95, 0.36, 0.22), dusk * 0.85) * (1.0 - 0.45 * shower);
    let air = lerp(of(v3(0.16, 0.19, 0.28), v3(0.13, 0.22, 0.27), v3(0.20, 0.145, 0.15), v3(0.15, 0.20, 0.32)), v3(0.075, 0.055, 0.135), dusk);
    let wind = 0.5 * (time * 0.7).sin() + 0.3 * (time * 1.73 + 1.0).sin() + 0.2 * (time * 3.1).sin() + 1.6 * during(t, 88.0, 97.0, 2.0) * (0.6 + 0.4 * (time * 2.3).sin());
    s.put(0, (t, shower, leaves, fall));
    s.put(1, (spring, summer, autumn, winter));
    s.put(2, (sun, dusk));
    s.put(3, (air, wind));
    let (at, near, _) = shot(if t < 133.0 { &VIEW } else { &LATE }, t).held(time);
    s.put(4, (at, near, 0.0));
    let low = of(v3(0.30, 0.165, 0.225), v3(0.095, 0.215, 0.250), v3(0.36, 0.165, 0.070), v3(0.100, 0.145, 0.225));
    let high = of(v3(0.045, 0.050, 0.135), v3(0.012, 0.050, 0.125), v3(0.060, 0.040, 0.095), v3(0.018, 0.032, 0.080));
    // A child comes to the swing in summer.
    let child = ss(41.0, 44.0, t) * (1.0 - ss(59.0, 61.5, t));
    s.put(5, (lerp(low, v3(0.46, 0.115, 0.075), dusk), child));
    let flies = if wide { 26 } else { 11 };
    s.put(6, (lerp(high, v3(0.028, 0.020, 0.085), dusk), flies as f32));
    let idle = 0.34 * (time * 1.55).sin() * (0.35 + 0.65 * n1(time * 0.11)) * (1.0 - 0.6 * winter);
    let a = lerp(idle, 0.72 * ss(43.5, 50.0, t) * (t * 2.1).sin(), child);
    s.put(7, (v2(0.245 + 0.01 * wind, 0.062), v2(a.sin(), -a.cos())));
    for (i, c) in CLUMP.iter().enumerate() {
        let n = i as f32;
        let sway = v2(0.010, 0.003) * (wind * (1.0 + c.y * 3.0)) + v2((time * 1.9 + n).sin(), (time * 2.3 + n * 2.0).cos()) * 0.003;
        s.put(8 + i, (v2(c.x, c.y) + sway, c.z * (0.55 + 0.45 * leaves), 0.0));
    }
    for (i, b) in BRANCH.iter().enumerate() {
        let bend = |x: f32, y: f32| v2(x + wind * 0.010 * sat(y + 0.1) * 2.0, y);
        s.put(19 + i, (bend(b.x, b.y), bend(b.z, b.w)));
    }
    // Fairy lights for the dark days.
    for i in 0..30 {
        let n = i as f32;
        let c = CLUMP[(h22(v2(n, 6.6)).x * 10.99) as usize];
        let o = v2(c.x, c.y) * v2(0.92, 0.90) + (h22(v2(n, 2.2)) - v2(0.5, 0.5)) * 0.17;
        s.put(32 + i, (o, 0.45 + 0.55 * (t * 2.6 + n * 2.4).sin(), 0.0));
    }
    // What falls: petals and leaves, from this tree and from those to both sides.
    let (many, mut all) = (sat(spring * 0.55 + fall), vec![]);
    if many > 0.02 {
        for i in 0..if wide { 45 } else { 15 } {
            let n = i as f32;
            let life = time * (0.075 + 0.055 * h11(n + 2.2)) / 0.55 + h11(n * 1.9);
            let (l, id) = (frac(life), life.floor() * 15.0 + n);
            if h11(id + 4.0) > many {
                continue;
            }
            let small = if i < 15 { 1.0 } else { 0.58 };
            let x = ((h11(id) - 0.5) * 0.92 + 0.24 * l * (1.0 + 0.6 * wind) + 0.055 * (l * 17.0 + id).sin()) * small + if i < 15 { 0.0 } else if i < 30 { 1.80 } else { -1.80 };
            let y = lerp(-0.34, 0.24 * small - 0.08 * (1.0 - small), 1.0 - l);
            let show = ss(0.0, 0.06, l) * ss(1.0, 0.94, l);
            all.push((v2(x, y), 0.02, (v2(x, y), (l * 23.0 + id) % TAU, (show * 100.0).floor() * 100.0 + h11(id + 7.0) * 99.0).into()));
        }
    }
    s.sort(62, 78, 62, &all);
    for i in 0..flies {
        let n = i as f32;
        let o = v2((h11(n) - 0.5) * if wide { 5.4 } else { 1.5 } + 0.09 * (time * 0.5 + n * 2.0).sin(), -0.24 + 0.26 * h11(n + 5.0) + 0.05 * (time * 0.8 + n).sin());
        s.put(140 + i, (o, ss(0.45, 0.9, (time * (1.0 + 0.5 * h11(n + 2.0)) + n * 4.0).sin()), 0.0));
    }
}
