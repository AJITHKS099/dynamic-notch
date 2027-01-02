//! Valentine's Day: one red thread of a story, from a letter to a tree full of hearts.

use super::party::*;
use super::*;
use std::f32::consts::PI;

const VIEW: [V4; 20] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(5.0, 0.0, 0.0, 0.15),
    v4(14.0, 0.0, 0.0, 0.0),
    v4(26.0, 0.0, 0.0, 0.0),
    v4(32.0, 0.0, 0.05, 0.50),
    v4(44.0, 0.0, 0.06, 0.70),
    v4(51.0, 0.0, 0.0, 0.0),
    v4(56.0, 0.0, 0.0, 0.0),
    v4(66.0, 0.0, -0.05, 0.45),
    v4(74.0, 0.0, 0.0, 0.0),
    v4(82.0, 0.0, 0.0, 0.0),
    v4(92.0, 0.0, -0.05, 0.50),
    v4(100.0, 0.0, 0.0, 0.0),
    v4(106.0, 0.0, 0.0, 0.0),
    v4(116.0, 0.0, 0.0, 0.0),
    v4(122.0, 0.10, -0.10, 0.70),
    v4(132.0, 0.0, 0.0, 0.10),
    v4(142.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the letter flies over the town, 1 two birds build a nest, 2 a boat under the stars, 3 the swing, 4 the tree.
    const SETS: [f32; 4] = [26.5, 54.0, 81.0, 107.5];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().map(|c| during(t, c - 0.6, c + 0.6, 0.59)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, n as f32, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let side: f32 = if wide { 2.3 } else { 1.0 };
    match n {
        // A letter with wings finds the one window it is meant for.
        0 => {
            let k = ss(1.0, 21.0, t);
            let o = lerp(v2(-1.15 * side, 0.30), v2(0.36, -0.005), k) + v2(0.0, 0.10 * (t * 1.1).sin() * (1.0 - k) + 0.13 * (k * PI).sin());
            s.put(2, (o, 0.16 * (t * 1.3).sin(), (t * 11.0).sin() * (1.0 - ss(20.0, 21.4, t))));
            s.put(3, (ss(21.0, 22.4, t), ss(22.4, 24.0, t), lerp(1.25, -1.45, t / 26.0) * side.sqrt() + if wide { 0.5 } else { 0.0 }, 0.26 + 0.025 * (t * 0.8).sin()));
        }
        1 => {
            // He brings twig after twig; she says what she thinks of it.
            for i in 0..2 {
                let k = i as f32;
                let nest = v2(0.09 - 0.17 * k, 0.045);
                let q = (u + 1.0) / 6.3;
                let (away, trip) = (ss(0.10, 0.45, frac(q)) * (1.0 - ss(0.55, 0.92, frac(q))), q.floor());
                let far = on(i == 1 && u < 19.0) * away;
                let out = v2((if h11(trip) > 0.5 { 1.0 } else { -1.0 }) * 0.95 * side.min(1.5), 0.30);
                let o = lerp(nest, out, far) + v2(0.0, 0.16 * (far * PI).sin() + 0.010 * (t * 5.0 + k * 2.0).sin().abs() * (1.0 - far));
                s.put(2 + i, (o, if i == 1 { lerp(1.0, if out.x > 0.0 { 1.0 } else { -1.0 }, on(far > 0.0) * if frac(q) < 0.5 { 1.0 } else { -1.0 }) } else { -1.0 }, far.max(0.0)));
            }
            s.put(4, (ss(1.0, 19.0, u), ss(20.0, 22.5, u), (t * 24.0).sin(), ss(5.0, 24.0, u)));
        }
        2 => s.put(2, (lerp(-0.34, 0.20, ss(0.0, 26.0, u)), ss(5.0, 17.0, u), ss(17.0, 19.5, u), (t * 1.05).sin())),
        3 => {
            let a = 0.52 * (u * 1.75).sin() * ss(-2.0, 5.0, u);
            s.put(2, (a, ss(12.0, 15.0, u), 0.0, 0.0));
        }
        _ => {
            s.put(2, (ss(0.5, 17.0, u), ss(23.0, 30.0, u), ss(8.0, 11.0, u), 0.0));
            s.put(3, (ss(28.5, 43.0, u), 0.0, 0.0, 0.0));
        }
    }
    // Hearts of paper, petals, sparks: whatever the place has in its air.
    let mut bits = match n {
        0 | 4 => drift(s, if n == 0 { 9 } else { 18 }, t, if n == 0 { -0.055 } else { 0.075 }, 0.05, 0.05, |o, h, k| (o, 0.014 + 0.014 * h, k + 0.5 * h).into()),
        1 => drift(s, 14, t, 0.085, 0.06, 0.04, |o, h, k| (o, 0.014 + 0.006 * h, 600.0 + k).into()),
        3 => drift(s, 12, t, 0.07, 0.07, 0.04, |o, h, k| (o, 0.013 + 0.008 * h, 600.0 + k).into()),
        _ => vec![],
    };
    if n == 4 && u > 27.5 {
        // By night they let go, one after the other, and rise like lanterns.
        for i in 0..if wide { 60 } else { 28 } {
            let k = i as f32;
            let v = u - 27.5 - 0.40 * k * if wide { 0.42 } else { 1.0 };
            if v < 0.0 {
                continue;
            }
            let tree = if wide { (i % 5) as f32 - 1.0 } else { 0.0 };
            let from = V2::at(h11(k * 1.9) * 2.0 * PI) * (0.30 * h11(k + 5.0).sqrt()) * v2(1.35, 0.75) + v2(1.16 * tree, if tree == 0.0 { 0.12 } else { 0.02 });
            let o = from + v2((h11(k + 9.0) - 0.5) * 0.10 * side * v + 0.05 * (v * 0.9 + k).sin(), 0.022 * v * v.min(3.0));
            bits.push((o, 0.09, (o, 0.020 + 0.010 * h11(k + 3.0), 1200.0 + k).into()));
        }
    }
    s.sort(20, 40, 200, &bits);
}
