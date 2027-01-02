//! Onam: a carpet of flowers, the snake boats, the feast on a banana leaf, the king who comes home, tigers, a green face,
//! and a dance round the lamp.

use super::figures::*;
use super::party::*;
use super::*;
use std::f32::consts::TAU;

const VIEW: [V4; 20] = [
    v4(0.0, 0.0, 0.0, 0.25),
    v4(10.0, 0.0, 0.0, 0.10),
    v4(26.0, 0.0, 0.0, -0.05),
    v4(30.0, 0.0, 0.0, 0.0),
    v4(32.0, 0.0, 0.0, 0.0),
    v4(46.0, 0.0, -0.05, 0.15),
    v4(60.0, 0.0, 0.0, 0.0),
    v4(64.0, 0.0, 0.0, 0.10),
    v4(86.0, 0.0, 0.0, 0.0),
    v4(90.0, 0.0, 0.0, 0.0),
    v4(100.0, 0.0, 0.0, 0.10),
    v4(109.0, 0.0, 0.0, 0.0),
    v4(122.0, 0.0, 0.0, 0.05),
    v4(124.0, 0.0, 0.0, 0.0),
    v4(135.0, 0.0, 0.0, 0.12),
    v4(137.0, 0.0, 0.0, 0.0),
    v4(144.0, 0.0, 0.0, 0.05),
    v4(148.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];
/// Where each dish has its place on the leaf, and which one it is, in the order in which they are served.
const DISHES: [(f32, f32, f32); 14] = [
    (-0.76, 0.19, 0.0),  // banana chips
    (-0.58, 0.245, 1.0), // the sweet ones with jaggery
    (-0.415, 0.215, 2.0), // pickle
    (-0.265, 0.255, 3.0), // ginger
    (-0.085, 0.215, 4.0), // thoran
    (0.115, 0.250, 5.0), // olan
    (0.315, 0.205, 6.0), // avial
    (0.515, 0.235, 7.0), // pachadi, pink
    (0.695, 0.180, 8.0), // kichadi
    (-0.60, -0.165, 9.0), // a pappadam
    (-0.33, -0.255, 10.0), // a banana
    (0.06, -0.165, 11.0), // rice
    (0.07, -0.15, 12.0), // with dal, ghee and sambar
    (0.60, -0.175, 13.0), // payasam
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 flowers, 1 boats, 2 the feast, 3 the king, 4 the tigers, 5 the green face, 6 the dance.
    const SETS: [f32; 6] = [31.0, 61.0, 89.0, 110.0, 123.0, 136.0];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().map(|c| during(t, c - 0.5, c + 0.5, 0.49)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, n as f32, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let side: f32 = if wide { 2.2 } else { 1.0 };
    let mut bits = vec![];
    match n {
        0 => {
            // Ring after ring is laid; the hand goes round with it.
            let g = (u - 1.2) / 2.55;
            let (ring, f) = (g.floor().clamp(0.0, 8.0), if g >= 9.0 { 1.0 } else { frac(g.max(0.0)) });
            let r = 0.055 + 0.043 * ring;
            s.put(2, (g, ss(24.0, 28.0, u), 0.0, 0.0));
            s.put(3, (V2::at(TAU * (0.25 - f)) * r, during(g, -0.1, 9.0, 0.12), (g * 21.0).sin()));
        }
        1 => {
            // Two boats, side by side; the red one is ahead, then the yellow one, and at the end it is a matter of inches.
            let a = 0.34 * (u * 0.21).sin() + 0.10 * (u * 0.9).sin();
            let b = -0.30 * (u * 0.21 + 0.4).sin() + 0.10 * (u * 0.8 + 2.0).sin();
            let (a, b) = if wide { (a * 1.7 + 0.95, b * 1.7 + 0.15) } else { (a, b) };
            s.put(2, (a - 0.95 * side * (1.0 - ss(0.0, 5.0, u)), b - 1.05 * side * (1.0 - ss(0.5, 6.5, u)), u * (1.0 + 0.5 * ss(18.0, 25.0, u)), u * 7.6));
            s.put(3, (ss(22.0, 27.0, u), 0.0, 0.0, 0.0));
            for i in 0..if wide { 90 } else { 46 } {
                // What the paddles throw up.
                let k = i as f32;
                let q = u * 1.21 + h11(k * 1.7);
                let (l, id) = (frac(q), q.floor() * 97.0 + k);
                let near = i % 2 == 0;
                let far = if wide { 3.2 } else { 1.0 };
                let o = v2(lerp(-far, far, h11(id)) - 0.55 * l, if near { -0.395 } else { -0.195 } + (0.24 + 0.18 * h11(id + 2.0)) * l - 0.42 * l * l);
                bits.push((o, 0.02, (o, (0.005 + 0.008 * h11(id + 4.0)) * (1.0 - 0.7 * l), k).into()));
            }
        }
        2 => {
            // Dish by dish, always in the same order.
            let when = |i: f32| 1.0 + 1.62 * i;
            for (i, d) in DISHES.iter().enumerate() {
                let v = u - when(i as f32);
                let drop = ss(0.0, 0.35, v);
                s.put(4 + i, (d.0, d.1, if v > 0.0 { drop * (1.0 + 0.18 * (-v * 5.0).exp() * (v * 17.0).sin()) } else { 0.0 }, d.2));
            }
            let g = ((u - 1.0) / 1.62).clamp(0.0, 13.0);
            let (i, f) = (g.floor() as usize, frac(g));
            let (a, b) = (DISHES[i], DISHES[(i + 1).min(13)]);
            let o = lerp(v2(a.0, a.1), v2(b.0, b.1), ss(0.45, 0.95, f));
            s.put(18, (o, 1.0 - during(f, 0.0, 0.5, 0.2) * 0.5, during(u, 0.2, 23.6, 0.6)));
            s.put(19, (ss(23.0, 25.5, u), 0.0, 0.0, 0.0));
        }
        3 => {
            // The king walks in, stops before the children, and blesses them.
            let x = lerp(if wide { 1.10 } else { 1.25 }, 0.22, ss(0.5, 7.5, u)) - 1.55 * side * ss(15.0, 21.5, u);
            let bless = during(u, 8.2, 14.0, 0.9);
            let moving = on(u < 7.2 || u > 15.4);
            let p = walk(u * 0.72).mix(stand(u), 1.0 - moving).mix(pose(0.435, -0.05, 0.05, [0.20, 0.10 + 0.02 * (u * 2.0).sin(), -0.10, -0.06], [0.07, -0.435, -0.06, -0.435]), bless);
            let up = Pose { hands: [p.hands[0], v2(-0.10, -0.03)], ..p };
            let b = Body { pose: up, at: v2(x, -0.405), face: -1.0, size: 0.58, spin: 0.0 };
            b.put(s, 30, 1.0, 0.0);
            for i in 0..if wide { 6 } else { 3 } {
                let k = i as f32;
                let home = [-0.62, -0.42, -0.22, -0.92, -1.20, 0.92][i];
                let greet = ss(6.0 + 0.5 * k, 7.0 + 0.5 * k, u) * (1.0 - ss(14.2, 15.0, u));
                let hands = pose(0.43, 0.12, 0.10, [0.15, 0.04, 0.15, 0.05], [0.05, -0.43, -0.05, -0.43]);
                let b = Body { pose: cheer(u + k).mix(hands, greet), at: v2(home - 0.5 * side * (1.0 - ss(0.0, 3.0 + 0.6 * k, u)), -0.405 + 0.03 * (u * 6.0 + k).sin().abs() * (1.0 - greet)), face: if x > home { 1.0 } else { -1.0 }, size: 0.30 + 0.03 * h11(k), spin: 0.0 };
                b.put(s, 41 + 11 * i, 1.0, k);
            }
            s.put(2, (if wide { 6.0 } else { 3.0 }, bless, 0.0, 0.0));
        }
        4 => {
            // Tigers in the street, and the drums that drive them.
            for i in 0..if wide { 7 } else { 4 } {
                let k = i as f32;
                let drummer = i == 0 || i == 4;
                let a = u * 7.2 + k * 1.3;
                let (f, g) = (a.sin(), (a * 0.5).sin());
                let p = if drummer {
                    pose(0.42, 0.02, 0.0, [0.17, -0.12 + 0.10 * (a * 2.0).sin().max(0.0), 0.14, -0.12 + 0.10 * (-(a * 2.0).sin()).max(0.0)], [0.10, -0.42, -0.10, -0.42])
                } else {
                    pose(0.36 + 0.03 * f.abs(), 0.18 + 0.14 * g, -0.1, [0.20 + 0.05 * g, 0.10 + 0.10 * f, 0.13 - 0.05 * g, 0.14 - 0.10 * f], [0.17 + 0.05 * f, -0.34 + 0.10 * f.max(0.0), -0.17 + 0.05 * f, -0.34 + 0.10 * (-f).max(0.0)])
                };
                let x = [-0.66, -0.25, 0.14, 0.54, 1.20, -1.15, 0.88][i] + if drummer { 0.0 } else { 0.07 * (u * 0.9 + k).sin() };
                let face = if drummer { if x < 0.0 { 1.0 } else { -1.0 } } else if (u * 0.47 + k * 1.9).sin() > 0.0 { 1.0 } else { -1.0 };
                let b = Body { pose: p, at: v2(x, -0.405 + if drummer { 0.0 } else { 0.03 * f.abs() }), face, size: if drummer { 0.50 } else { 0.56 }, spin: 0.0 };
                b.put(s, 30 + 11 * i, 1.0, if drummer { 1.0 } else { 0.0 });
            }
            s.put(2, (if wide { 7.0 } else { 4.0 }, 0.0, 0.0, 0.0));
        }
        5 => {
            // The curtain is lowered; eyes go left, right, and wide open; the brows dance.
            let down = ss(1.5, 4.2, u) + 0.05 * (u * 21.0).sin() * during(u, 0.3, 4.0, 0.5);
            let look = v2(during(u, 4.5, 6.0, 0.25) - during(u, 6.0, 7.5, 0.25) + (u * 9.0).sin() * during(u, 9.0, 10.8, 0.2), 0.7 * during(u, 7.6, 9.0, 0.25) - 0.6 * during(u, 10.8, 11.6, 0.2));
            let brow = during(u, 5.0, 5.4, 0.15) + during(u, 6.6, 7.0, 0.15) + 0.5 * (u * 15.0).sin().abs() * during(u, 9.0, 10.8, 0.2) + during(u, 11.4, 12.9, 0.3);
            s.put(2, (look, down, brow.min(1.0)));
        }
        _ => {
            // Eight women in white and gold, always in step, round the lamp.
            for i in 0..8 {
                let k = i as f32;
                let a = TAU * (k / 8.0 + u * 0.030);
                let step = (u * 4.4).sin();
                let o = v2(a.cos() * if wide { 1.10 } else { 0.66 }, -0.235 - 0.125 * a.sin());
                s.put(4 + i, (o, a.sin(), step));
            }
            s.put(2, (ss(0.2, 2.2, u), (u * 2.2 * 0.5).sin(), 0.5 + 0.5 * (u * 4.4 * 0.5).sin(), 0.0));
        }
    }
    let many = [9, 0, 0, 7, 8, 0, 10][n];
    if many > 0 {
        bits.extend(drift(s, many, t, 0.05, 0.07, 0.03, |o, h, k| (o, 0.011 + 0.007 * h, k).into()));
    }
    s.sort(107, 123, 133, &bits);
}
