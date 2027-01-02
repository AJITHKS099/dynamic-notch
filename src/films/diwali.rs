//! Diwali: one lamp lights the next, a pattern draws itself, and then the whole city answers.

use super::party::*;
use super::*;

const VIEW: [V4; 15] = [
    v4(0.0, 0.0, -0.06, 0.95),
    v4(7.0, 0.0, -0.06, 0.95),
    v4(17.0, 0.0, 0.0, 0.0),
    v4(26.0, 0.0, 0.0, 0.0),
    v4(40.0, 0.0, 0.0, 0.10),
    v4(50.0, 0.0, 0.0, 0.0),
    v4(53.0, 0.0, 0.0, 0.0),
    v4(66.0, 0.0, -0.06, 0.45),
    v4(80.0, 0.0, 0.0, 0.0),
    v4(92.0, 0.0, 0.0, 0.0),
    v4(104.0, 0.0, 0.0, 0.0),
    v4(120.0, 0.0, -0.05, 0.30),
    v4(132.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the steps with the lamps, 1 the pattern from above, 2 the yard with sparklers, 3 the river and the palace.
    const SETS: [f32; 3] = [24.5, 51.5, 91.5];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().map(|c| during(t, c - 0.6, c + 0.6, 0.59)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, n as f32, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let shells = match n {
        0 => rockets(s, t, 17.0, 24.0, 2.3, 2),
        2 => rockets(s, t, 74.0, 91.0, if wide { 0.9 } else { 1.6 }, 4),
        3 => rockets(s, t, 104.0, 147.0, if wide { 0.50 } else { 0.8 }, 6),
        _ => vec![],
    };
    launch(s, 2, 6, &shells);
    // Who lights the lamps, with one in the hand; how many burn already.
    let lit = 1.0 + 11.0 * sat((t - 5.0) / 15.0);
    s.put(8, (lit, lerp(-0.02, 1.3, ss(5.0, 21.0, t)), 0.0, 0.0));
    // The ground wheel, the fountains and the sparkler.
    let spin = during(u, 20.0, 32.0, 0.8);
    s.put(9, (during(u, 1.5, 17.0, 1.0), during(u, 11.0, 30.0, 1.2), spin, 0.20 * (t * 0.7).sin()));
    let mut bits = vec![];
    if n == 2 {
        // Sparks of two fountains and of the wheel: thrown up, and falling as gold.
        for i in 0..120 {
            let k = i as f32;
            let q = t * (0.62 + 0.2 * h11(k)) + h11(k * 1.9);
            let (l, id) = (frac(q), q.floor() * 121.0 + k);
            let (r, side) = (h22(v2(id, 3.0)), if i % 2 == 0 { -1.0 } else { 1.0 });
            let much = during(u, 11.0, 30.0, 1.2);
            if i % 3 == 2 {
                let a = t * 15.0 - l * 9.0 + k;
                let o = v2(0.20 * (t * 0.7).sin(), -0.325) + v2(a.cos() * (0.05 + 0.32 * l), a.sin() * (0.05 + 0.32 * l) * 0.38);
                bits.push((o, 0.03, (o, 0.0065 * spin * (1.0 - l), 1.0).into()));
            } else {
                let v = 1.15 * l;
                let o = v2(side * if wide { 0.95 } else { 0.62 }, -0.31) + v2((r.x - 0.5) * 0.42 * v, (0.85 + 0.35 * r.y) * v - 0.78 * v * v);
                bits.push((o, 0.03, (o, 0.0070 * much * (1.0 - 0.8 * l), 0.0).into()));
            }
        }
    }
    if n == 3 {
        // Lamps on leaves drift down the river, lanterns go up.
        for i in 0..if wide { 50 } else { 22 } {
            let k = i as f32;
            let far = if wide { 3.4 } else { 1.15 };
            let d = h11(k * 1.7);
            let x = (frac(h11(k + 3.0) + t * (0.006 + 0.008 * d)) * 2.0 - 1.0) * far;
            let o = v2(x, -0.235 - 0.22 * d * d + 0.003 * (t * 1.3 + k).sin());
            let on_ = ss(0.3 * k, 0.3 * k + 1.0, u * 1.2);
            bits.push((o, 0.06, (o, (0.008 + 0.014 * d) * on_, 2.0).into()));
        }
        for i in 0..if wide { 30 } else { 13 } {
            let k = i as f32;
            let v = u - 20.0 - 1.1 * h11(k) * 14.0;
            if !(0.0..26.0).contains(&v) {
                continue;
            }
            let far = if wide { 3.2 } else { 0.9 };
            let o = v2(lerp(-far, far, h11(k + 5.0)) + 0.05 * (v * 0.5 + k).sin(), -0.18 + 0.032 * v);
            bits.push((o, 0.08, (o, 0.014 + 0.014 * h11(k + 1.0), 3.0 + 0.9 * ss(0.0, 2.0, v) * ss(26.0, 21.0, v)).into()));
        }
    }
    s.sort(12, 30, 226, &bits);
}
