//! Carnival: feathers and drums, two floats as high as houses, a night in Venice, and a street full of paper.

use super::figures::*;
use super::party::*;
use super::*;

const VIEW: [V4; 19] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(12.0, 0.0, 0.0, 0.20),
    v4(24.0, 0.0, 0.04, 0.30),
    v4(36.0, 0.0, 0.0, 0.0),
    v4(38.0, 0.0, 0.0, 0.0),
    v4(50.0, 0.0, 0.05, 0.15),
    v4(62.0, 0.0, 0.0, 0.0),
    v4(73.0, 0.0, 0.0, 0.05),
    v4(75.0, 0.0, 0.0, 0.0),
    v4(86.0, 0.0, -0.05, 0.25),
    v4(95.0, 0.0, 0.0, 0.0),
    v4(97.0, 0.0, 0.0, 0.0),
    v4(112.0, 0.0, 0.0, 0.25),
    v4(114.0, 0.0, 0.0, 0.0),
    v4(126.0, 0.0, -0.04, 0.20),
    v4(138.0, 0.0, 0.0, 0.0),
    v4(147.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the dancers, 1 the floats, 2 Venice, 3 the mask, 4 the band.
    const SETS: [f32; 4] = [37.0, 74.0, 96.0, 113.0];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().map(|c| during(t, c - 0.6, c + 0.6, 0.59)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, n as f32, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let side = if wide { 2.3 } else { 1.0 };
    let mut bits = vec![];
    match n {
        0 => {
            // Who dances where: they come in, change places, and turn.
            let many = if wide { 7 } else { 3 };
            for i in 0..many {
                let k = i as f32 - (many - 1) as f32 * 0.5;
                let swap = ss(17.0, 20.0, u) * if i % 2 == 0 { 1.0 } else { -1.0 } * 0.10;
                let x = k * if wide { 0.62 } else { 0.56 } + if wide { 0.55 } else { 0.0 } + 1.7 * side * sq(1.0 - ss(0.0, 7.0 + 1.5 * i as f32, u)) * if k < 0.0 || i == 0 { -1.0 } else { 1.0 } + swap + 0.05 * (u * 0.9 + k).sin();
                s.put(2 + i, (x, u * 7.4 + k * 0.4, 0.60 + 0.03 * h11(i as f32), i as f32));
            }
            s.put(9, (many as f32, 0.0, 0.0, 0.0));
        }
        1 => {
            // First the parrot, then the tiger.
            let go = |a: f32| lerp(1.55, 0.0, ss(0.0, 9.0, a)) - 1.75 * ss(17.0, 27.0, a);
            s.put(2, (go(u - 0.5) * side, (u * 1.9).sin(), ss(7.0, 9.0, u), on(u < 29.0)));
            // Where there is room, dancers go with them.
            for i in 0..5 {
                let k = i as f32;
                let (float, off) = if i < 2 { (0.5, [0.85, 1.42][i]) } else { (19.0, [-0.86, -1.44, 0.88][i - 2]) };
                s.put(4 + i, (go(u - float) * side + off, u * 7.4 + k * 1.1, if wide { 0.46 } else { 0.0 }, k + 2.0));
            }
            s.put(3, (go(u - 19.0) * side, 0.5 + 0.5 * (u * 1.3).sin(), during(frac(u / 6.0) * 6.0, 2.6, 4.9, 0.5), on(u > 17.5)));
        }
        2 => s.put(2, (lerp(1.25, -1.15, u / 22.0) * if wide { 1.7 } else { 1.0 }, (u * 1.5).sin(), 0.0, 0.0)),
        3 => {
            // Eyes behind the mask that look round, and wink.
            let look = v2(0.5 * ss(3.0, 3.6, u) - 1.0 * ss(6.0, 6.7, u) + 0.5 * ss(9.0, 9.6, u), 0.3 * during(u, 8.0, 12.0, 0.5));
            let shut = during(u, 2.2, 2.5, 0.12).max(during(u, 5.3, 5.6, 0.12)).max(during(u, 10.4, 10.7, 0.12));
            s.put(2, (look, shut, during(u, 12.4, 14.4, 0.25)));
        }
        _ => {
            // The band, and everybody who follows it.
            let hit = (u * 8.2).sin();
            let drum = pose(0.42, -0.06, 0.0, [0.17, -0.13 + 0.09 * hit.max(0.0), 0.15, -0.13 + 0.09 * (-hit).max(0.0)], [0.12 * (u * 4.1).sin(), -0.42 + 0.03 * (u * 4.1).cos().max(0.0), -0.12 * (u * 4.1).sin(), -0.42 + 0.03 * (-(u * 4.1).cos()).max(0.0)]);
            let horn = pose(0.43, -0.12 + 0.05 * (u * 4.1).sin(), -0.28, [0.20, 0.09, 0.24, 0.10], [0.09, -0.43, -0.09, -0.43]);
            let flag = pose(0.43, 0.0, 0.0, [0.14 + 0.05 * (u * 2.0).sin(), 0.12, 0.13 + 0.05 * (u * 2.0).sin(), 0.02], [0.10, -0.43, -0.10, -0.43]);
            let shake = pose(0.41 + 0.02 * hit.abs(), 0.05 * hit, 0.0, [0.235 + 0.02 * hit, 0.16, -0.20, 0.10], [0.10 + 0.04 * hit, -0.41, -0.11 + 0.04 * hit, -0.41]);
            let many = if wide { 8 } else { 5 };
            for i in 0..many {
                let k = i as f32;
                let x = [-0.66, -0.33, 0.0, 0.34, 0.68, -1.15, 1.25, 1.75][i];
                let p = [horn, drum, shake, drum, flag, drum, horn, shake][i];
                let b = Body { pose: p, at: v2(x + (1.0 - ss(0.0, 6.0 + k, u)) * if x < 0.0 { -1.6 } else { 1.6 } * side.sqrt(), -0.395 + 0.012 * (u * 8.2 + k).sin().abs()), face: if i == 3 || i == 4 || i == 6 { -1.0 } else { 1.0 }, size: 0.47 - 0.05 * on(i == 2), spin: 0.0 };
                b.put(s, 32 + 11 * i, 1.0, [1.0, 0.0, 2.0, 0.0, 3.0, 0.0, 1.0, 2.0][i]);
            }
            s.put(2, (many as f32, hit, 0.0, 0.0));
        }
    }
    launch(s, 10, 4, &if n == 4 { rockets(s, t, 117.0, 147.0, if wide { 0.6 } else { 1.0 }, 4) } else if n == 2 { rockets(s, t, 84.0, 94.0, 1.3, 4) } else { vec![] });
    // Paper everywhere, and now and then a cannon full of it.
    let many = [22, 13, 9, 10, 13][n];
    bits.extend(drift(s, many, t, if n == 3 { 0.10 } else { 0.13 }, 0.05, 0.03, |o, h, k| (o, 0.010 + 0.007 * h, k).into()));
    if n == 4 || n == 1 {
        for shot in 0..4 {
            let every = 7.5;
            let q = ((u - 1.5) / every).floor() - 0.0;
            let age = u - 1.5 - q * every - shot as f32 * 0.35;
            if q < 0.0 || !(0.0..4.6).contains(&age) {
                continue;
            }
            let way = if shot % 2 == 0 { 1.0 } else { -1.0 };
            let from = v2(-way * if wide { [1.9, 2.7, 0.9, 1.2][shot] } else { 0.95 }, -0.42);
            for i in 0..if wide { 13 } else { 18 } {
                let m = i as f32 + shot as f32 * 20.0;
                let g = h22(v2(m * 1.7, q));
                let v = v2(way * (0.35 + 1.05 * g.x), 1.05 + 0.75 * g.y);
                let drag = (1.0 - (-2.1 * age).exp()) / 2.1;
                let o = from + v * drag * 1.15 - v2(0.0, 0.055 * age * age) + v2(0.02 * (age * 4.0 + m).sin(), 0.0);
                bits.push((o, 0.03, (o, 0.011 + 0.008 * h11(m), m + 300.0).into()));
            }
        }
    }
    s.sort(14, 120, 136, &bits);
}
