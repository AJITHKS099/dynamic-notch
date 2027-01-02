//! Spring: a bough whose buds open over a lake, a meadow that grows while one watches, an orchard, and its trees by night.

use super::party::*;
use super::*;
use std::f32::consts::PI;

const VIEW: [V4; 17] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(12.0, 0.0, 0.06, 0.35),
    v4(26.0, 0.0, 0.03, 0.15),
    v4(37.0, 0.0, 0.0, 0.0),
    v4(39.0, 0.0, 0.0, 0.0),
    v4(52.0, 0.0, -0.05, 0.25),
    v4(66.0, 0.0, 0.0, 0.0),
    v4(75.0, 0.0, 0.0, 0.0),
    v4(77.0, 0.0, 0.0, 0.0),
    v4(90.0, 0.0, -0.04, 0.25),
    v4(104.0, 0.0, 0.0, 0.0),
    v4(113.0, 0.0, 0.0, 0.0),
    v4(115.0, 0.0, 0.0, 0.0),
    v4(130.0, 0.0, -0.03, 0.15),
    v4(146.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

/// A bough with its twigs: the wood, and the flowers on it, each of which opens when it likes.
fn bough(wood: &mut Vec<Four>, bits: &mut Vec<(V2, f32, Four)>, t: f32, from: V2, way: f32, seed: f32, open: impl Fn(f32) -> f32) {
    let mut o = from;
    for i in 0..5 {
        let k = i as f32;
        let h = |n: f32| h11(seed * 7.0 + k * 3.1 + n);
        let a = if way > 0.0 { -0.42 } else { PI + 0.42 } + (h(0.0) - 0.5) * 0.7;
        let sway = v2(0.0, 0.005 * k * (t * 0.8 + k * 0.6 + seed).sin());
        let end = o + V2::at(a) * 0.150 + sway * 0.4;
        wood.push((o, end).into());
        let twig = end + V2::at(a + if i % 2 == 0 { 0.9 } else { -0.9 }) * (0.07 + 0.05 * h(1.0)) + sway;
        wood.push((end, twig).into());
        for j in 0..4 {
            let n = j as f32;
            let g = h11(seed * 11.0 + k * 5.0 + n * 1.7);
            let at = if j == 3 { lerp(o, end, 0.5) } else { twig + (h22(v2(seed + k, n)) - V2::splat(0.5)) * 0.075 };
            bits.push((at, 0.05, (at, 0.029 + 0.012 * h11(g * 90.0), 10.0 + 2.0 * (g * 15.0).floor() + 0.98 * open(g)).into()));
        }
        o = end;
    }
}

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the bough over the lake, 1 the meadow that grows, 2 the orchard, 3 the same trees by night.
    const SETS: [f32; 3] = [38.0, 76.0, 114.0];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().map(|c| during(t, c - 0.6, c + 0.6, 0.59)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, n as f32, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    let gust = if n == 2 { during(u, 17.0, 27.0, 3.0) } else { 0.0 };
    s.put(1, (at, near, gust));
    let side = if wide { 2.4 } else { 1.0 };
    let (mut wood, mut bits) = (vec![], vec![]);
    match n {
        0 | 3 => {
            let open = |h: f32| if n == 0 { ss(3.0 + 20.0 * h, 8.0 + 20.0 * h, u) } else { 1.0 };
            let all: &[(f32, f32, f32)] = match (n, wide) {
                (0, false) => &[(-1.05, 0.56, 1.0), (1.02, 0.40, -1.0)],
                (0, true) => &[(-1.25, 0.58, 1.0), (1.35, 0.50, -1.0), (2.9, 0.56, -1.0)],
                (_, false) => &[(1.05, 0.60, -1.0)],
                _ => &[(1.45, 0.62, -1.0), (-2.0, 0.60, 1.0)],
            };
            for (i, b) in all.iter().enumerate() {
                bough(&mut wood, &mut bits, t, v2(b.0, b.1), b.2, i as f32 + 1.0 + n as f32, open);
            }
            // A boat goes over the lake; by night a train goes over the bridge.
            s.put(36, (lerp(-1.15, 1.1, u / 38.0) * side, ss(0.0, 34.0, u), lerp(-2.6, 2.9, (u - 9.0) / 11.0) * side, on((9.0..20.0).contains(&u) && n == 3)));
        }
        1 => {
            // Every plant comes up in its own time.
            let many = if wide { 17 } else { 8 };
            for i in 0..many {
                let k = i as f32;
                let (a, far) = (1.0 + 9.0 * h11(k * 2.7 + 1.0), if wide { 3.1 } else { 0.82 });
                let g = ss(a, a + 9.0, u);
                let x = lerp(-far * if wide { 0.68 } else { 1.0 }, far, (k + 0.5 + 0.35 * (h11(k) - 0.5)) / many as f32);
                s.put(36 + i, (x, (0.30 + 0.25 * h11(k + 4.0)) * g, ss(a + 7.0, a + 13.0, u), ((k * 5.0) % 6.0) + 0.9 * h11(k + 8.0)));
            }
            // Bees on their rounds, one ladybird on its way up.
            for i in 0..3 {
                let k = i as f32;
                let a = u * (0.75 + 0.14 * k) + k * 2.0;
                let o = v2(0.55 * (a * 0.8).sin() * side.sqrt() + 0.10 * (a * 3.1).sin() + 0.25 * (k - 1.0), 0.10 + 0.15 * (a * 1.3).cos() + 0.02 * (a * 9.0).sin());
                let way = if (a * 0.8).cos() * 0.44 * side.sqrt() + 0.31 * (a * 3.1).cos() > 0.0 { 1.0 } else { -1.0 };
                s.put(53 + i, (o, way * 0.055 * ss(8.0 + 3.0 * k, 10.0 + 3.0 * k, u), k));
            }
            s.put(56, (many as f32, 2.0, ss(15.0, 31.0, u), ss(31.0, 33.0, u) * (u - 31.0).max(0.0)));
        }
        _ => {
            // The swing, the dog that jumps after the petals, the seconds of a picnic.
            let jump = frac(u / 3.4);
            s.put(36, (0.52 * (u * 1.75).sin() * (0.75 + 0.25 * ss(0.0, 10.0, u)), 0.13 * 4.0 * (sat(jump * 2.6) * (1.0 - sat(jump * 2.6))), lerp(-0.1, 0.12, (u * 0.37).sin() * 0.5 + 0.5), on(jump < 0.38)));
        }
    }
    s.put(2, (wood.len() as f32, 0.0, 0.0, 0.0));
    for (i, v) in wood.into_iter().enumerate() {
        s.put(3 + i, v);
    }
    let (many, pace) = [(7, 0.050), (0, 0.0), (26, 0.060), (20, 0.055)][n];
    let fall = ss(if n == 0 { 16.0 } else { -9.0 }, if n == 0 { 26.0 } else { 0.0 }, u);
    if many > 0 {
        let blow = 1.3 * if n == 2 { ss(17.0, 29.0, u) * 7.0 } else { 0.0 };
        let far = if wide { 3.55 } else { 1.12 };
        bits.extend(drift(s, many, t, pace, 0.07, 0.045, |o, h, k| {
            // The gust takes them along.
            let x = (frac((o.x + blow * (0.7 + 0.6 * h)) / (2.0 * far) + 0.5) - 0.5) * 2.0 * far;
            (v2(x, o.y + gust * 0.10 * (x * 5.0 + t * 3.0).sin()), (0.014 + 0.010 * h) * fall, k / 512.0).into()
        }).into_iter().map(|(_, r, f)| (v2(f.0[0], f.0[1]), r, f)));
    }
    s.sort(57, 73, 183, &bits);
}
