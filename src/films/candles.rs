//! Hanukkah: eight evenings at one window, each with one light more; a top that spins; and a town of stone by night.

use super::*;

const VIEW: [V4; 17] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(20.0, 0.0, 0.0, 0.12),
    v4(44.0, 0.0, -0.02, 0.20),
    v4(60.0, 0.0, 0.05, 0.35),
    v4(69.0, 0.0, 0.0, 0.0),
    v4(71.0, 0.0, 0.0, 0.0),
    v4(84.0, 0.0, -0.02, 0.15),
    v4(98.0, 0.0, 0.0, 0.0),
    v4(103.0, 0.0, 0.0, 0.0),
    v4(105.0, 0.0, 0.0, 0.0),
    v4(118.0, 0.0, -0.05, 0.25),
    v4(130.0, 0.0, 0.05, 0.05),
    v4(140.0, 0.0, 0.0, 0.0),
    v4(147.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
    v4(152.0, 0.0, 0.0, 0.0),
];
/// How long one evening takes at the window.
const NIGHT: f32 = 8.4;

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the window, 1 the top, 2 the town.
    const SETS: [f32; 2] = [70.0, 104.0];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().map(|c| during(t, c - 0.6, c + 0.6, 0.59)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, n as f32, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let side: f32 = if wide { 2.2 } else { 1.0 };
    let mut bits = vec![];
    match n {
        0 => {
            // Each evening the sky goes dark, the helper in the middle is lit, and gives its flame to one candle more.
            let (day, v) = ((u / NIGHT).floor().min(7.0), u - (u / NIGHT).floor().min(7.0) * NIGHT);
            let dusk = ss(0.0, 2.4, v) * (1.0 - ss(NIGHT - 1.3, NIGHT, v) * on(day < 7.0));
            s.put(2, (day, v, dusk, ss(1.5, 2.2, v) * (1.0 - ss(NIGHT - 1.5, NIGHT - 0.6, v) * on(day < 7.0))));
            for i in 0..8 {
                // The newest one first, and then from left to right.
                let k = i as f32;
                let order = day - k;
                let lit = if k <= day { ss(2.7 + 0.26 * order, 3.0 + 0.26 * order, v) * (1.0 - ss(NIGHT - 1.5, NIGHT - 0.6, v) * on(day < 7.0)) } else { 0.0 };
                let burn = 1.0 - 0.45 * ss(3.0, NIGHT, v);
                s.put(3 + i, (lit, on(k <= day) * burn, k, 0.0));
            }
            // The helper in the hand that lights the others.
            let hand = during(v, 2.3, 3.3 + 0.26 * day, 0.35);
            let x = lerp(day, 0.0, ss(2.8, 3.0 + 0.26 * day, v));
            s.put(12, (hand, x, 0.0, 0.0));
        }
        1 => {
            // It dances across the table, slows, staggers, and lies down; then once more.
            let (q, round) = (frac(u / 17.0) * 17.0, (u / 17.0).floor());
            let drop = 1.0 - ss(0.0, 0.5, q);
            let fast = (1.0 - q / 15.0).max(0.0);
            let angle = 46.0 * (1.0 - (-q * 0.16).exp()) * if round < 1.0 { 1.0 } else { -1.0 };
            let wob = 0.05 + 0.34 * ss(7.5, 12.2, q);
            let lean = wob * (q * (5.0 + 2.0 * fast)).sin() * (1.0 - ss(12.2, 12.6, q));
            let fall = ss(12.2, 12.75, q);
            let x = 0.33 * side.sqrt() * (q * 0.62 + round * 2.0).sin() * (1.0 - 0.4 * ss(9.0, 12.0, q));
            s.put(2, (x, drop * 0.75 + 0.02 * (q * 9.0).sin().abs() * ss(8.0, 12.0, q) * (1.0 - fall), angle, lean + 1.38 * fall * if round < 1.0 { 1.0 } else { -1.0 }));
            s.put(3, (ss(12.9, 13.6, q), fast, round, fall));
            // And then it rains coins of chocolate.
            if q > 12.9 {
                let v = q - 12.9;
                for i in 0..if wide { 50 } else { 30 } {
                    let k = i as f32 + 60.0 * round;
                    let g = h22(v2(k * 1.9, 5.0));
                    let a = v - 1.3 * h11(k * 2.3);
                    if a < 0.0 {
                        continue;
                    }
                    let land = -0.30 - 0.14 * g.y;
                    let mut y = 0.58 - 1.5 * a * a;
                    if y < land {
                        let hit = ((0.58 - land) / 1.5).sqrt();
                        y = land + 0.05 * (1.0 - sat((a - hit) / 0.5)) * ((a - hit) * 12.0).sin().abs();
                    }
                    let far = if wide { 3.0 } else { 0.92 };
                    bits.push((v2(lerp(-far, far, h11(k + 3.0)), y), 0.04, (v2(lerp(-far, far, h11(k + 3.0)), y), 0.030, k).into()));
                }
            }
        }
        _ => {
            // Window after window lights up, and at last the stars find each other.
            s.put(2, (ss(1.5, 20.0, u), ss(22.0, 31.0, u), ss(31.0, 33.0, u), u));
        }
    }
    s.sort(14, 32, 200, &bits);
}
