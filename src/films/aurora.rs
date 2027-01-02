//! A northern night: how the light grows and fades, and who is out on the ice.

use super::*;

/// Peaks: where, how high, how steep, and a number of their own.
const PEAK: [V4; 8] = [
    v4(-0.62, 0.33, 1.25, 0.0),
    v4(0.30, 0.25, 1.05, 1.0),
    v4(1.35, 0.33, 1.2, 2.0),
    v4(-0.30, 0.22, 1.0, 3.0),
    v4(0.66, 0.345, 1.2, 4.0),
    v4(-0.98, 0.20, 1.10, 5.0),
    v4(0.02, 0.40, 1.15, 6.0),
    v4(1.02, 0.24, 1.0, 7.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let dusk = 1.0 - ss(0.0, 17.0, t) + ss(146.0, 150.0, t);
    let dawn = ss(124.0, 138.0, t) * (1.0 - ss(145.0, 149.5, t));
    let cloud = ss(88.0, 95.0, t) * (1.0 - ss(103.0, 111.0, t));
    let moon = ss(103.0, 110.0, t) * (1.0 - ss(128.0, 138.0, t));
    // Quiet at first, then green all over, and for a while the whole sky burns.
    let strong = 0.10 * ss(8.0, 16.0, t) + 0.30 * ss(18.0, 30.0, t) + 0.62 * ss(52.0, 60.0, t) * (1.0 - ss(76.0, 86.0, t)) - 0.22 * ss(104.0, 112.0, t);
    s.put(0, (t, strong, dusk, dawn));
    let howl = during(t, 27.0, 37.0, 1.2) + during(t, 62.0, 69.0, 1.2) + 0.9 * during(t, 113.0, 119.0, 1.2);
    s.put(1, (cloud, moon, howl, (0.90 + 0.10 * n1(time * 4.1)) * ss(7.0, 8.0, t) * (1.0 - ss(139.0, 140.0, t))));
    // The wolf comes up the rock, and goes again.
    let stay = ss(17.0, 23.0, t) * (1.0 - ss(121.0, 126.0, t));
    let steps = if stay * (1.0 - stay) >= 0.01 { 0.006 * (t * 7.0).sin().abs() } else { 0.0 };
    s.put(2, (v2(-0.30 + 0.0022 * (t - 104.0), lerp(-0.22, 0.30, ss(102.0, 128.0, t))), v2((1.0 - stay) * 0.34, steps)));
    for i in 0..3 {
        let n = i as f32;
        let all = (0.30 + 0.75 * strong) * (1.0 - dusk) * (1.0 - dawn) * (1.0 - 0.92 * cloud) * ss(0.02, 0.25, strong);
        s.put(5 + i, (time * (0.060 + 0.014 * n), 0.55 + 0.45 * (time * 0.21 + n * 2.0).sin(), all, [if wide { -1.0 } else { 1.0 }, 0.0, stay][i]));
    }
    // A falling star now and then.
    let (l, id) = (frac(t / 12.7) * 12.7, (t / 12.7).floor());
    let seen = l < 0.7 && cloud + dusk + dawn <= 0.3;
    let from = v2(if wide { lerp(-1.6, 2.6, h11(id + 5.0)) } else { lerp(-0.5, 0.6, h11(id + 5.0)) }, 0.47);
    let dir = v2(if h11(id) > 0.5 { 0.9 } else { -0.9 }, -0.34).unit();
    s.put(3, (from + dir * (l * 1.2 - 0.25).max(0.0), from + dir * (l * 1.2)));
    let herd = if t > 38.0 && t < 60.0 { if wide { 11 } else { 6 } } else { 0 };
    let sledge = v2(if wide { lerp(4.0, 0.72, ss(71.0, 86.0, t)) } else { lerp(-1.45, 0.30, ss(71.0, 86.0, t)) }, -0.335 + 0.004 * (t * 9.0).sin());
    s.put(4, (if seen { ss(0.7, 0.1, l) } else { 0.0 }, herd as f32, sledge.x, sledge.y));
    // Reindeer cross the ice, one behind the other.
    for i in 0..herd {
        let n = i as f32;
        let z = if i == 4 || i == 8 { 0.62 } else { 0.92 + 0.25 * h11(n + 3.0) };
        let x = if wide { lerp(3.75, -4.6, (t - 38.0) / 22.0) } else { lerp(1.35, -1.5, (t - 38.0) / 22.0) } + 0.215 * n + 0.03 * (n * 5.0).sin();
        let g = (t * if wide { 2.2 } else { 1.15 } + n * 0.37) * 3.3;
        s.put(24 + i, (x, -0.318 - 0.020 * (i % 2) as f32 + 0.004 * g.sin().abs(), z, g));
    }
    // The mountains. In a wide picture the range goes on.
    let mut range = vec![];
    for i in 0..if wide { 24 } else { 8 } {
        let (k, block) = (PEAK[i % 8], [0.0, 1.0, -1.0][i / 8]);
        let r = if block == 0.0 { 0.5 } else { h11(k.w * 3.1 + block * 7.0) };
        let (x, high) = (k.x + block * 2.40 + (r - 0.5) * 0.12, k.y * (0.80 + 0.40 * r));
        range.push((v2(x, 0.0), high / k.z + 0.02, (x, high, k.z, k.w + block * 8.0).into()));
    }
    s.sort(8, 40, 216, &range);
}
