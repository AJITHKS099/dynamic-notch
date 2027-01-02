//! Thanksgiving: a wood in all its colours, a scarecrow and a crow, a table that fills, and a heap of leaves.

use super::figures::*;
use super::party::*;
use super::*;

const VIEW: [V4; 18] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(12.0, 0.0, -0.05, 0.25),
    v4(26.0, 0.0, 0.02, 0.10),
    v4(37.0, 0.0, 0.0, 0.0),
    v4(39.0, 0.0, 0.0, 0.0),
    v4(50.0, 0.0, 0.03, 0.15),
    v4(64.0, 0.0, -0.03, 0.10),
    v4(74.0, 0.0, 0.0, 0.0),
    v4(76.0, 0.0, 0.0, 0.0),
    v4(88.0, 0.0, -0.06, 0.25),
    v4(98.0, 0.0, 0.0, 0.0),
    v4(111.0, 0.0, 0.0, 0.05),
    v4(113.0, 0.0, 0.0, 0.0),
    v4(121.0, 0.0, -0.06, 0.25),
    v4(132.0, 0.0, 0.0, 0.0),
    v4(146.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the wood, 1 the field, 2 the table, 3 the evening before the house.
    const SETS: [f32; 3] = [38.0, 75.0, 112.0];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().map(|c| during(t, c - 0.6, c + 0.6, 0.59)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, n as f32, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let side = if wide { 2.2 } else { 1.0 };
    let mut bits = vec![];
    match n {
        0 => {
            // The squirrel: it comes in hops, eats, finds another one, and is gone up the trunk.
            let keys: [(f32, f32, f32); 8] = [(0.0, -1.2 * side, 0.0), (3.0, -0.35, 0.0), (5.2, -0.35, 0.0), (11.5, 0.05, 0.0), (13.2, 0.05, 0.0), (21.0, 0.44, 0.0), (23.0, 0.525, 0.0), (29.0, 0.525, 1.05)];
            let i = keys.iter().rposition(|k| u >= k.0).unwrap_or(0).min(6);
            let (a, b) = (keys[i], keys[i + 1]);
            let run = b.1 != a.1 || b.2 != a.2;
            let f = if run { if i % 2 == 0 { sat((u - a.0) / (b.0 - a.0)) } else { sat((u - a.0 - (b.0 - a.0) * 0.72) / ((b.0 - a.0) * 0.28)) } } else { 1.0 };
            let moving = run && f > 0.0 && f < 1.0;
            s.put(2, (lerp(a.1, b.1, f), lerp(a.2, b.2, f), if moving { (f * (b.1 - a.1).abs().max(1.0) * 14.0).sin().abs() } else { 0.0 }, on(i == 6 && moving)));
            s.put(3, (on(moving), on(!moving && u > 3.0), 0.0, 0.0));
            // A stag at the edge of the wood.
            s.put(4, (lerp(1.2, -0.42, ss(7.0, 20.0, u)) * if wide { 1.3 } else { 1.0 } - 1.0 * ss(28.0, 37.0, u) * side, u * 4.2, 1.0 - ss(7.0, 20.0, u) * (1.0 - ss(28.0, 30.0, u)), during(u, 21.0, 24.0, 0.8)));
        }
        1 => {
            // The crow sits down, pecks, and learns that straw can move.
            let (come, go) = (ss(4.0, 8.0, u), ss(20.6, 24.0, u));
            let seat = v2(-0.235, 0.085);
            let o = lerp(v2(-1.3 * side, 0.42), seat, come) + v2(1.7 * side, 0.55) * sq(go) + v2(0.0, 0.05 * (come * 9.0).sin() * on(come < 1.0));
            s.put(2, (o, on(come >= 1.0 && go <= 0.0), during(frac(u / 2.1) * 2.1, 0.9, 1.3, 0.15)));
            s.put(3, (during(u, 14.0, 17.5, 0.7), ss(20.2, 20.6, u) * (1.0 - ss(26.0, 27.0, u)), (u * 9.0).sin(), if wide { lerp(3.4, -2.9, u / 32.0) } else { 9.0 }));
            // A turkey that is very proud of itself.
            s.put(4, (lerp(1.25, -1.35, (u - 9.0) / 24.0) * side, u * 5.2, during(u, 17.0, 23.0, 1.5), 0.0));
            for i in 0..if wide { 15 } else { 9 } {
                // Geese on their way south.
                let k = i as f32;
                let row = ((k + 1.0) * 0.5).floor() * if i % 2 == 0 { 1.0 } else { -1.0 };
                let w = (u - 1.0) / 30.0;
                let o = v2(lerp(-1.6, 1.9, w) * side - 0.075 * row.abs(), 0.33 + 0.034 * row + 0.01 * (u + k).sin());
                bits.push((o, 0.06, (o, 0.030, 3000.0 + u * 6.0 + k * 0.7).into()));
            }
        }
        2 => s.put(2, (ss(1.0, 15.0, u), during(u, 19.0, 27.0, 1.2), during(u, 27.5, 34.0, 0.6), 0.0)),
        _ => {
            // Twice into the leaves, first the dog and then the child.
            let plunge = |from: f32, start: f32| -> (V2, f32, f32) {
                let a = u - from;
                let x = lerp(start, 0.02, sat(a / 3.2));
                let air = sat((a - 2.5) / 0.95);
                (v2(x, 0.34 * 4.0 * air * (1.0 - air) - 0.10 * air), on(a > 2.5), air)
            };
            let (dog, leap, air) = plunge(3.0, -1.5 * side);
            let back = ss(8.5, 9.5, u);
            s.put(2, (lerp(dog, v2(0.28, 0.0), back) + v2(0.0, 0.02 * (u * 8.0).sin().abs() * back), (if back > 0.0 { 0.0 } else { 1.0 }) * (1.0 - leap * 0.6), u * 15.0));
            s.put(3, (air, back, ss(26.0, 37.0, u), 0.0));
            let (kid, jump, k_air) = plunge(12.0, -1.5 * side);
            let out = ss(18.0, 19.0, u);
            let p = if u < 14.5 { run(u) } else { fly(u).mix(cheer(u), out) };
            let b = Body { pose: p, at: lerp(kid, v2(-0.06, -0.06), out) + v2(0.0, -0.385), face: 1.0, size: 0.36, spin: 0.25 * jump * (1.0 - out) };
            b.put(s, 30, on(u > 11.5), 0.0);
            s.put(4, (k_air, out, 0.0, 0.0));
            // What flies up when they land.
            for (k, at) in [(0.0, 6.3), (1.0, 15.3)] {
                let age: f32 = u - at;
                if (0.0..5.0).contains(&age) {
                    for i in 0..34 {
                        let m = i as f32 + 50.0 * k;
                        let g = h22(v2(m * 1.7, k));
                        let v = v2((g.x - 0.5) * 1.5, 0.55 + 0.85 * g.y);
                        let drag = (1.0 - (-2.4 * age).exp()) / 2.4;
                        let o = v2(0.02, -0.30) + v * drag * 1.3 - v2(0.0, 0.085 * age * age) + v2(0.03 * (age * 3.0 + m).sin(), 0.0);
                        if o.y > -0.47 {
                            bits.push((o, 0.04, (o, 0.021 + 0.011 * h11(m), m).into()));
                        }
                    }
                }
            }
        }
    }
    if n == 3 && (15.0..30.0).contains(&u) {
        // A gust takes along whatever lies loose.
        for i in 0..if wide { 52 } else { 26 } {
            let k = i as f32;
            let v = u - 17.0 - 7.0 * h11(k * 1.3);
            let far = if wide { 3.4 } else { 1.15 };
            let x = -far + v * (0.55 + 0.35 * h11(k + 2.0)) * if wide { 1.5 } else { 1.0 };
            if v > 0.0 && x < far {
                let o = v2(x, lerp(-0.36, 0.30, h11(k + 5.0)) + 0.09 * (x * 5.0 + k).sin() + 0.03 * (v * 5.0 + k).sin());
                bits.push((o, 0.045, (o, 0.019 + 0.011 * h11(k + 7.0), k + 200.0).into()));
            }
        }
    }
    let many = [13, 8, 0, 9][n];
    if many > 0 {
        bits.extend(drift(s, many, t, 0.060, 0.09, 0.045, |o, h, k| (o, 0.019 + 0.013 * h, k).into()));
    }
    s.sort(14, 42, 200, &bits);
}
