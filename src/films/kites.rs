//! The kite festival: a sky full of paper from the first light to the lanterns at night, and a fight over the roofs.

use super::party::*;
use super::*;

const VIEW: [V4; 16] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(12.0, 0.0, -0.10, 0.45),
    v4(20.0, 0.0, 0.05, 0.10),
    v4(34.0, -0.10, 0.10, 0.55),
    v4(44.0, 0.10, 0.10, 0.75),
    v4(51.0, 0.0, 0.0, 0.0),
    v4(60.0, 0.25, -0.14, 0.60),
    v4(68.0, 0.0, 0.0, 0.0),
    v4(84.0, 0.0, 0.05, 0.10),
    v4(94.0, 0.0, 0.0, 0.0),
    v4(108.0, -0.20, 0.0, 0.40),
    v4(116.0, 0.0, 0.0, 0.0),
    v4(128.0, 0.0, 0.05, 0.25),
    v4(140.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let (dusk, night) = (ss(84.0, 104.0, t) * (1.0 - ss(112.0, 124.0, t)), ss(108.0, 124.0, t));
    s.put(0, (t, ss(0.0, 10.0, t), dusk, night));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t)));
    let side = if wide { 2.35 } else { 1.0 };
    // The two that fight: they circle, cross their lines, and one of them is cut at 47 seconds.
    let cut = 47.0;
    let fight = |k: f32, t: f32| {
        let a = t * 1.25 + k * 3.1;
        let hard = ss(30.0, 36.0, t);
        v2((0.16 + 0.10 * (t * 0.31 + k).sin()) * a.cos() + (k - 0.5) * 0.32 * (1.0 - 0.6 * hard), 0.15 + (0.07 + 0.05 * hard) * (a * 1.3 + k).sin())
    };
    let hue = [0.02, 0.60, 0.12, 0.36, 0.86, 0.08, 0.52, 0.72, 0.16, 0.92];
    let many = if wide { 22 } else { 11 };
    for i in 0..many {
        let n = i as f32;
        let wind = 0.05 * (t * 0.7 + n * 1.9).sin() + 0.02 * (t * 1.9 + n).sin();
        let up = ss(1.5 + 0.9 * n, 9.0 + 0.9 * n, t);
        let (mut o, mut size, mut foot) = if i < 2 {
            (fight(n, t), 0.105, v2(-0.30 + 0.62 * n, -0.30))
        } else {
            let x = lerp(-0.92, 0.92, frac(n * 0.618 + 0.2)) * side + if wide { 0.5 } else { 0.0 };
            let far = 0.4 + 0.6 * h11(n * 3.1);
            (v2(x + wind, lerp(0.02, 0.43, h11(n + 2.0)) + 0.03 * (t * 1.1 + n * 2.0).sin()), 0.042 + 0.045 * far, v2(x * 0.9 + 0.12 * (h11(n) - 0.5), -0.28 - 0.06 * far))
        };
        o = lerp(foot + v2(0.0, 0.06), o, up);
        let mut angle = wind * 4.0 + 0.25 * (t * 1.3 + n * 2.0).sin();
        let mut line = 1.0;
        if i == 1 && t > cut {
            // Cut loose, it tumbles away over the roofs, and the children run.
            let u = t - cut;
            o = fight(1.0, cut) + v2(0.085 * u + 0.05 * (u * 2.3).sin(), -0.018 * u - 0.0016 * u * u + 0.02 * (u * 3.0).sin());
            angle = u * 1.1 + 0.6 * (u * 2.0).sin();
            line = 0.0;
            size *= on(u < 16.5);
            foot = o;
        }
        if t > 126.0 {
            size *= 1.0 - 0.85 * ss(126.0, 138.0, t) * on(i > 1);
        }
        s.put(2 + i * 2, (o, size, angle));
        s.put(3 + i * 2, (foot, hue[i % 10], line));
    }
    s.k[1][2] = near;
    // A dragon of paper, longer than the picture; its body follows its head.
    let (from, to) = (66.0, 92.0);
    let head = |t: f32| {
        let u = (t - from) / (to - from);
        v2(lerp(-1.5, 1.9, u) * side, 0.16 + 0.15 * (u * 11.0).sin() * (1.0 - 0.3 * u))
    };
    for i in 0..16 {
        let o = head(t - i as f32 * 0.46 / side.sqrt());
        s.put(48 + i, (o, on((from - 1.0..to + 9.0).contains(&t)), i as f32));
    }
    // Those who stand on the roofs: they pull, they point, they run after the lost one.
    for i in 0..if wide { 9 } else { 5 } {
        let n = i as f32;
        let mut x = [-0.30, 0.32, -0.74, 0.70, 0.02, -1.35, 1.35, 2.0, 2.75][i];
        let run = during(t, cut + 1.0, 62.5, 0.8) * on(i == 1 || i == 3 || i == 4);
        x += 0.42 * ss(cut + 1.0, 61.0, t) * on(i == 1 || i == 3 || i == 4) * (0.7 + 0.2 * n);
        s.put(66 + i, (x, run, t * 11.0 + n * 2.0, n));
    }
    s.put(64, (many as f32, if wide { 9.0 } else { 5.0 }, cut, side));
    // Which of them a part of the picture has to look at, the far ones first.
    let all: Vec<_> = (0..many)
        .rev()
        .map(|i| {
            let (k, l) = (s.k[2 + i * 2], s.k[3 + i * 2]);
            let (lo, hi) = (k[0].min(l[0]), k[0].max(l[0]));
            (v2((lo + hi) / 2.0, 0.0), (hi - lo) / 2.0 + k[2] * 3.0 + 0.03, (i as f32, 0.0, 0.0, 0.0).into())
        })
        .collect();
    s.sort(80, 96, 160, &all);
    // At night lanterns hang on the lines, one over the other.
    s.put(65, (ss(112.0, 126.0, t), ss(118.0, 122.0, t) * (1.0 - ss(144.0, 148.0, t)), 0.0, 0.0));
    let shells = if t > 116.0 { rockets(s, t, 120.0, 146.0, if wide { 1.3 } else { 2.3 }, 4) } else { vec![] };
    launch(s, 76, 4, &shells);
}
