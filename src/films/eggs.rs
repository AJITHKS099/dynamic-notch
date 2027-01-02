//! Easter: a rabbit paints, hides what it has painted, and a meadow finds it again.

use super::party::*;
use super::*;
use std::f32::consts::PI;

const VIEW: [V4; 16] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(10.0, 0.0, -0.05, 0.30),
    v4(26.0, 0.0, -0.04, 0.45),
    v4(37.0, 0.0, 0.0, 0.0),
    v4(39.0, 0.0, 0.0, 0.0),
    v4(50.0, 0.0, -0.05, 0.25),
    v4(64.0, 0.0, 0.0, 0.0),
    v4(74.0, 0.0, 0.0, 0.0),
    v4(84.0, 0.0, -0.08, 0.70),
    v4(97.0, 0.0, -0.06, 0.60),
    v4(103.0, 0.0, 0.0, 0.0),
    v4(112.0, 0.0, 0.0, 0.0),
    v4(126.0, 0.0, -0.04, 0.20),
    v4(140.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the workshop, 1 the meadow in the morning mist, 2 the nest, 3 the great finding.
    const SETS: [f32; 3] = [38.0, 73.0, 104.0];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().map(|c| during(t, c - 0.6, c + 0.6, 0.59)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, n as f32, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let side = if wide { 2.3 } else { 1.0 };
    match n {
        0 => {
            // One egg after the other rolls to the easel, turns under the brush, and rolls on.
            let q = u / 6.2;
            let (k, f) = (q.floor(), frac(q));
            let x = lerp(-1.25 * side, 0.0, ss(0.0, 0.18, f)) + 1.25 * side * ss(0.84, 1.0, f);
            s.put(2, (x, k, ss(0.20, 0.80, f), (u * 7.0).sin() * during(f, 0.2, 0.82, 0.05)));
        }
        1 => {
            // The rabbit hops through the grass with its basket; where it stops, an egg stays.
            let hops = u * 0.62;
            let (k, f) = (hops.floor(), ss(0.10, 0.62, frac(hops)));
            let x = (lerp(-1.15, 1.25, (k + f) / 21.0)) * side;
            s.put(2, (x, 0.13 * (f * PI).sin(), (f * PI).cos() * on(f > 0.0 && f < 1.0), k));
            s.put(3, (ss(2.0, 30.0, u), 0.0, 0.0, 0.0));
        }
        2 => s.put(2, (ss(3.0, 12.5, u), ss(12.5, 13.2, u), (u * 9.0).sin(), ss(20.0, 24.0, u))),
        _ => {
            for i in 0..3 {
                let k = i as f32;
                let way = lerp([-1.3, 1.4, -1.7][i], [0.34, -0.30, 0.02][i], ss(1.5 + k, 15.0 + 2.0 * k, u) * 0.999) * if u < 17.0 { side.sqrt() } else { 1.0 };
                let run = 1.0 - ss(13.0 + 2.0 * k, 15.0 + 2.0 * k, u);
                s.put(2 + i, (way, run, t * 11.0 + k * 2.0, ss(16.0 + 2.0 * k, 17.0 + 2.0 * k, u)));
            }
            s.put(5, (ss(20.0, 30.0, u), (u * 2.6).sin(), u - 29.0, 0.0));
        }
    }
    let mut bits = vec![];
    if n == 1 || n == 3 {
        // Butterflies, and seeds on their parachutes.
        for i in 0..if wide { 20 } else { 9 } {
            let k = i as f32;
            let a = t * (0.5 + 0.3 * h11(k)) + k * 2.0;
            let far = if wide { 3.1 } else { 1.0 };
            let o = v2(lerp(-far, far, h11(k + 4.0)) + 0.17 * a.sin() + 0.05 * (a * 3.1).sin(), lerp(-0.20, 0.30, h11(k + 9.0)) + 0.07 * (a * 1.7).cos());
            bits.push((o, 0.06, (o, 0.022 + 0.010 * h11(k + 1.0), k + 0.5).into()));
        }
        bits.extend(drift(s, 9, t, -0.022, 0.08, 0.03, |o, h, k| (o, 0.010 + 0.006 * h, 1000.0 + k).into()));
    }
    s.sort(6, 24, 232, &bits);

}
