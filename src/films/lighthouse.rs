//! The lighthouse: weather and daylight, the turning light, and who comes by.

use super::*;
use std::f32::consts::PI;

const VIEW: [V4; 14] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(5.0, 0.0, 0.0, 0.0),
    v4(28.0, 0.1, -0.02, 0.45),
    v4(34.0, 0.28, -0.06, 0.95),
    v4(40.0, 0.0, 0.0, 0.0),
    v4(47.5, -0.25, -0.06, 0.6),
    v4(58.0, 0.02, -0.05, 0.75),
    v4(64.0, 0.0, 0.0, 0.0),
    v4(104.0, 0.0, 0.0, 0.0),
    v4(110.0, 0.1, 0.05, 0.35),
    v4(121.0, -0.15, -0.04, 0.3),
    v4(125.5, 0.5, 0.1, 1.5),
    v4(129.5, 0.48, 0.04, 1.2),
    v4(134.0, 0.0, 0.0, 0.0),
];
const LAMP: V2 = v2(0.52, 0.195);

/// Height of the sea's surface for row i, 0 far to 4 near, as the shader has it.
fn swell(x: f32, i: i32, time: f32, storm: f32) -> f32 {
    let n = i as f32;
    let (a, f, v) = ((0.010 + 0.017 * n) * (0.38 + 0.80 * storm), 9.5 / (1.0 + n * 0.62), 0.35 + 0.16 * n);
    let u = x * f + time * v + n * 2.1;
    let w = 1.0 - (u + 0.5 * (u * 0.6 + time * 0.2).sin()).sin().abs();
    let w2 = 1.0 - (u * 1.9 - time * 0.6 + n).sin().abs();
    -0.155 - 0.070 * n + a * (w * w * 1.5 + w2 * 0.45 - 0.6)
}

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // The small boat: thrown about in the storm, later back with the fishermen in the morning.
    let side = if wide { 2.7 } else { 1.25 };
    let early = t < 50.0;
    let x = if early { lerp(-side, 0.30, t / 33.0) } else { lerp(-0.05, -side - 0.1, (t - 112.0) / 24.0) };
    let mut cam = if t < 134.0 { shot(&VIEW, t) } else { Cam { at: V2::default(), near: 0.0 } };
    cam.follow(v2(x + 0.14, -0.13), 0.95, during(t, 8.0, 27.0, 3.0));
    let (at, near, _) = cam.held(time);

    let storm = 1.0 - ss(33.0, 44.0, t) + ss(132.0, 146.0, t);
    let fog = ss(70.0, 77.0, t) * (1.0 - ss(95.0, 103.0, t));
    let (dawn, day) = (ss(100.0, 112.0, t) * (1.0 - ss(138.0, 149.0, t)), ss(114.0, 124.0, t));
    let lit = 1.0 - ss(110.0, 112.0, t) + ss(139.0, 140.0, t);
    let (b, id) = (frac(t / 7.3), (t / 7.3).floor());
    let flash = storm * (1.0 - dawn) * on(h11(id + 3.0) >= 0.35) * ((-b * 7.3 * 6.0).exp() + 0.8 * on(b >= 0.02) * (-(b - 0.020).max(0.0) * 7.3 * 9.0).exp()) * (0.7 + 0.3 * (time * 61.0).sin());
    s.put(0, (t, storm, flash, fog));
    // The turning light. It sweeps past us once a round; there are two beams, opposite each other.
    let turn = t * 0.78;
    let mut face = 0.0;
    for i in 0..2 {
        let a = turn + i as f32 * PI;
        face += sat(a.sin()).powi(26);
        s.put(3 + i, (v2(a.cos(), -0.035).unit(), a.cos().abs(), a.sin()));
    }
    s.put(1, (dawn, day, lit, face));
    s.put(2, (at, near, 0.55 + 0.45 * turn.cos().abs()));
    let there = if t < 36.0 { 1.0 } else if t > 112.0 && t < 136.0 { -1.0 } else { 0.0 };
    let steep = (swell(x + 0.03, 1, time, storm) - swell(x - 0.03, 1, time, storm)) / 0.06;
    s.put(5, (v2(x, swell(x, 1, time, storm) + 0.012), V2::at(-steep.atan() * 0.8)));
    let liner = (t - 76.0) / 25.0;
    let dolphins = if t > 47.0 && t < 71.0 { if wide { 8 } else { 3 } } else { 0 };
    s.put(6, (there, if wide { lerp(4.5, -3.2, liner) } else { lerp(1.9, -2.2, liner) }, lerp(-0.28, 0.22, ss(101.0, 124.0, t)), dolphins as f32));

    // Lightning: a crooked line from the top, with two branches.
    if flash > 0.04 {
        let x = if wide { lerp(-1.9, 2.9, h11(id + 9.0)) } else { lerp(-0.85, 0.15, h11(id + 9.0)) };
        let mut a = v2(x, 0.5);
        for i in 0..9 {
            let n = i as f32;
            let e = a + v2((h11(id * 11.0 + n) - 0.5) * 0.15, -0.078);
            s.put(7 + i, (a, e));
            if i == 3 || i == 5 {
                s.put(16 + i / 5, (e, e + v2((h11(id + n * 3.0) - 0.5) * 0.30, -0.10)));
            }
            a = e;
        }
    }
    // Dolphins leap, three to a school.
    for i in 0..dolphins {
        let (n, school) = ((i % 4) as f32, (i / 4) as f32);
        let l = (t - 47.0 - n * 0.42 - school * 1.9) / 4.6;
        let (nth, l) = (l.floor(), frac(l) * 4.6);
        let u = l / 1.5;
        let away = on(!(0.0..=1.5).contains(&l) || !(0.0..=3.0).contains(&nth)) * 99.0;
        let from = if wide { [-1.9, 1.15][i / 4] + 0.30 * nth } else { -0.98 + 0.15 * nth };
        let o = v2(from + 0.28 * n + 0.32 * u + away, -0.300 + 0.020 * n + 0.25 * 4.0 * u * (1.0 - u) * (0.75 + 0.25 * h11(n + nth)));
        s.put(20 + i * 2, (o, V2::at(-(0.5 - u) * 2.2)));
        s.put(21 + i * 2, (-0.285 + 0.02 * n, 0.0, 0.0, 0.0));
    }
    // Gulls round the tower.
    let gulls = if t > 106.0 && t < 140.0 { if wide { 16 } else { 7 } } else { 0 };
    s.put(18, (gulls as f32, 0.0, 0.0, 0.0));
    let here = ss(106.0, 111.0, t) * (1.0 - ss(133.0, 139.0, t));
    for i in 0..gulls {
        let n = i as f32;
        let a = t * (0.5 + 0.12 * h11(n)) + n * 1.3;
        let far = if i < 7 { 0.34 } else { 0.9 + 0.22 * (n - 7.0) };
        let o = LAMP + v2(far * a.cos() * (0.7 + 0.5 * h11(n + 2.0)), 0.05 + 0.10 * (a * 1.3 + n).sin()) + v2(if wide { -3.4 } else { -1.6 }, 0.4) * (1.0 - here);
        s.put(40 + i, (o, 0.8 + 0.4 * a.sin(), 0.012 * (t * (5.0 + n * 0.3)).sin() * ss(-0.3, 0.5, (t * 0.9 + n).sin())));
    }
}
