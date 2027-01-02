//! The Day of the Dead: an altar is lit, those who have been remembered play, cross a bridge of petals, and dance.

use super::figures::*;
use super::party::*;
use super::*;

const VIEW: [V4; 19] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(12.0, 0.0, -0.03, 0.15),
    v4(26.0, 0.0, 0.06, 0.45),
    v4(37.0, 0.0, 0.0, 0.0),
    v4(39.0, 0.0, 0.0, 0.0),
    v4(50.0, 0.0, -0.05, 0.25),
    v4(64.0, 0.0, 0.0, 0.05),
    v4(75.0, 0.0, 0.0, 0.0),
    v4(77.0, 0.0, 0.0, 0.0),
    v4(90.0, 0.0, 0.03, 0.15),
    v4(104.0, 0.0, 0.0, 0.0),
    v4(112.0, 0.0, 0.0, 0.0),
    v4(114.0, 0.0, 0.0, 0.0),
    v4(126.0, 0.0, -0.05, 0.20),
    v4(135.0, 0.0, 0.0, 0.0),
    v4(137.0, 0.0, 0.0, 0.0),
    v4(147.0, 0.0, 0.0, 0.10),
    v4(150.0, 0.0, 0.0, 0.10),
    v4(151.0, 0.0, 0.0, 0.0),
];
/// How high the bridge is at x.
fn deck(x: f32) -> f32 {
    -0.235 + 0.165 * (x * 1.15).cos()
}

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the altar, 1 the musicians, 2 the bridge, 3 the dance, 4 the skulls sing.
    const SETS: [f32; 4] = [38.0, 76.0, 113.0, 136.0];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().map(|c| during(t, c - 0.6, c + 0.6, 0.59)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, n as f32, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let side = if wide { 2.2 } else { 1.0 };
    let mut bits = vec![];
    // Monarchs: they bring those who come.
    let moths = |many: usize, from: f32| -> Vec<(V2, f32, Four)> {
        let fly = |i: usize| {
            let k = i as f32;
            let a = t * (0.42 + 0.25 * h11(k)) + k * 2.3;
            let far = if wide { 3.1 } else { 0.95 };
            let o = v2(lerp(-far, far, h11(k + 4.0)) + 0.22 * a.sin() + 0.06 * (a * 3.3).sin(), lerp(-0.12, 0.36, h11(k + 9.0)) + 0.08 * (a * 1.7).cos());
            (o, 0.07, (o, (0.028 + 0.016 * h11(k + 1.0)) * ss(from + 4.0 * h11(k), from + 3.0 + 4.0 * h11(k), u), 2000.0 + k).into())
        };
        (0..if wide { many * 2 } else { many }).map(fly).collect()
    };
    match n {
        0 => {
            // One candle after the other.
            for i in 0..7 {
                let k = i as f32;
                s.put(3 + i, (ss(2.5 + 2.7 * k, 3.4 + 2.7 * k, u) * (1.0 + 0.25 * during(u, 2.5 + 2.7 * k, 3.9 + 2.7 * k, 0.6)), k, 0.0, 0.0));
            }
            s.put(2, (ss(2.5, 22.0, u), ss(20.0, 26.0, u), during(frac(u / 4.3) * 4.3, 2.0, 2.2, 0.09), ss(29.0, 30.5, u)));
            bits.extend(moths(3, 27.0));
        }
        1 => {
            let beat = u * 7.0;
            for i in 0..if wide { 5 } else { 3 } {
                let k = i as f32;
                let strum = (beat * 2.0 + k).sin();
                let step = (beat * 0.5 + k).sin();
                let p = match i {
                    0 | 3 => pose(0.43 + 0.008 * beat.sin(), -0.04, 0.05 * step, [0.10 + 0.02 * strum, -0.19 + 0.035 * strum, 0.255, -0.02 + 0.03 * (u * 1.9).sin()], [0.09, -0.43, -0.09, -0.43]),
                    1 => pose(0.43 + 0.008 * beat.sin(), -0.10 + 0.05 * step, -0.24, [0.20, 0.10, 0.23, 0.11], [0.09, -0.43, -0.09, -0.43]),
                    _ => pose(0.43 + 0.008 * beat.sin(), 0.02 + 0.04 * step, 0.10, [0.15 + 0.075 * (beat * 0.9).sin(), 0.07 + 0.02 * (beat * 0.9).sin(), 0.265, 0.04], [0.09, -0.43, -0.09, -0.43]),
                };
                let x = [-0.47, 0.02, 0.48, -1.10, 1.12][i];
                let hop = 0.045 * during(u, 24.0, 33.0, 1.0) * (beat * 0.5 + k).sin().abs();
                let b = Body { pose: p, at: v2(x - 1.4 * side * (1.0 - ss(0.0, 5.0 + k, u)), -0.40 + hop), face: if i == 2 || i == 4 { -1.0 } else { 1.0 }, size: 0.56, spin: 0.0 };
                b.put(s, 30 + 11 * i, 1.0, [0.0, 1.0, 2.0, 3.0, 1.0][i]);
            }
            s.put(2, (if wide { 5.0 } else { 3.0 }, 0.5 + 0.5 * (beat * 0.5).sin(), beat, 0.0));
        }
        2 => {
            // Over the bridge, each as fast as his bones allow.
            for i in 0..if wide { 5 } else { 4 } {
                let k = i as f32;
                let x = (lerp(-1.25, 1.35, u / 36.0) + 0.55 - 0.34 * k) * side.sqrt() + if wide { 0.2 } else { 0.0 };
                let size = [0.33, 0.33, 0.21, 0.34, 0.33][i];
                let p = if i == 2 { run(u * 0.55) } else { walk(u * 0.8 + k) };
                let b = Body { pose: p, at: v2(x + if i == 2 { 0.06 * (u * 0.9).sin() } else { 0.0 }, deck(x) + 0.008), face: 1.0, size, spin: 0.0 };
                b.put(s, 30 + 11 * i, 1.0, [5.0, 4.0, 6.0, 5.0, 4.0][i]);
            }
            s.put(2, (if wide { 5.0 } else { 4.0 }, 0.0, 0.0, 0.0));
            // A beast in all colours flies past: wings, horns, and a tail of light.
            let w = (u - 11.0) / 15.0;
            let path = |w: f32| v2(lerp(1.45, -1.5, w) * side, 0.20 + 0.12 * (w * 9.0).sin());
            let (o, d) = (path(w), path(w + 0.01) - path(w - 0.01));
            s.put(3, (o, (d.y / d.x.abs()).atan(), on((0.0..1.0).contains(&w))));
            for i in 0..12 {
                let k = i as f32;
                let q = path(w - 0.012 * k - 0.05) + v2(0.0, 0.02 * (u * 4.0 + k).sin());
                bits.push((q, 0.10, (q, 0.050 * (1.0 - k / 13.0) * on((0.0..1.1).contains(&w)), 1000.0 + k).into()));
            }
            bits.extend(moths(7, 0.0));
        }
        3 => {
            // Couples who turn.
            for i in 0..if wide { 4 } else { 2 } {
                let pair = (i / 2) as f32;
                let he = i % 2 == 0;
                let a = u * (1.5 + 0.1 * pair) + pair;
                let gap = 0.105 * a.cos();
                let x = if wide { [-0.35, 1.0][i / 2] } else { 0.0 } + 0.16 * (u * 0.45 + pair * 2.0).sin() + if he { -gap } else { gap };
                let face = if (if he { a.cos() } else { -a.cos() }) >= 0.0 { 1.0 } else { -1.0 };
                let st = (u * 6.0).sin();
                let p = pose(0.43, if he { 0.02 } else { -0.05 }, 0.0, if he { [0.20, -0.06, 0.24, 0.06] } else { [0.18, 0.02, 0.24, 0.06] }, [0.09 * st, -0.43 + 0.03 * (u * 6.0).cos().max(0.0), -0.09 * st, -0.43 + 0.03 * (-(u * 6.0).cos()).max(0.0)]);
                let b = Body { pose: p, at: v2(x, -0.40), face: face * a.cos().abs().max(0.35), size: if he { 0.62 } else { 0.58 }, spin: 0.0 };
                b.put(s, 30 + 11 * i, 1.0, if he { 5.0 } else { 4.0 });
            }
            s.put(2, (if wide { 4.0 } else { 2.0 }, 0.0, 0.0, 0.0));
            bits.extend(moths(4, 0.0));
        }
        _ => {
            // They sing together, and at the very end one of them winks.
            let sing = |k: f32| (0.5 + 0.5 * (u * 7.0 + k).sin()) * (0.35 + 0.65 * (0.5 + 0.5 * (u * 2.3 + k * 2.0).sin()));
            s.put(2, (sing(0.0) * (1.0 - ss(10.3, 10.8, u)), sing(1.3), during(u, 11.0, 12.9, 0.2), ss(0.0, 2.5, u)));
        }
    }
    launch(s, 10, 4, &if n == 3 { rockets(s, t, 115.0, 134.5, if wide { 0.7 } else { 1.2 }, 4) } else { vec![] });
    bits.extend(drift(s, if n == 2 { 20 } else { 9 }, t, if n == 2 { -0.05 } else { 0.05 }, 0.06, 0.03, |o, h, k| (o, 0.011 + 0.007 * h, k / 512.0).into()));
    s.sort(14, 86, 170, &bits);
}
