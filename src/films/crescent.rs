//! Eid: a caravan looks for the new moon, a city of domes lights its lamps, and the morning of the feast.

use super::figures::*;
use super::party::*;
use super::*;

const VIEW: [V4; 16] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(14.0, 0.0, -0.05, 0.30),
    v4(28.0, 0.0, 0.05, 0.15),
    v4(36.0, 0.0, 0.0, 0.0),
    v4(38.0, 0.0, 0.0, 0.0),
    v4(52.0, 0.0, 0.02, 0.25),
    v4(66.0, 0.0, 0.0, 0.0),
    v4(74.0, 0.0, 0.0, 0.0),
    v4(86.0, 0.0, 0.0, 0.10),
    v4(104.0, 0.0, 0.0, 0.0),
    v4(112.0, 0.0, 0.0, 0.0),
    v4(122.0, 0.0, -0.05, 0.25),
    v4(134.0, 0.0, -0.03, 0.10),
    v4(146.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the desert, 1 the city, 2 the star that unfolds, 3 the morning.
    const SETS: [f32; 3] = [37.0, 73.0, 105.0];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().map(|c| during(t, c - 0.6, c + 0.6, 0.59)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, n as f32, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let side = if wide { 2.4 } else { 1.0 };
    // Five camels, one behind the other, over the crest of a dune.
    for i in 0..if wide { 7 } else { 5 } {
        let k = i as f32;
        s.put(2 + i, (lerp(-1.15, 0.95, u / 37.0) * side - 0.30 * (k - 1.5), t * 2.1 + k * 1.3, k, 0.0));
    }
    s.put(9, (if wide { 7.0 } else { 5.0 }, ss(18.0, 31.0, t), ss(30.0, 32.0, t) * (1.0 - ss(33.5, 35.5, t)), 0.0));
    // Lamps of the city; lanterns swinging before it.
    s.put(10, (ss(1.0, 17.0, u), ss(20.0, 30.0, u), ss(0.0, 25.0, u), ss(6.0, 11.0, u)));
    launch(s, 11, 4, &if n == 1 { rockets(s, t, 60.0, 72.0, if wide { 0.9 } else { 1.5 }, 4) } else { vec![] });
    let mut bits = vec![];
    match n {
        // Doves rise from the court.
        3 => {
            // Two families meet before the table: a walk, an embrace, presents, and balloons that are let go.
            // Where there is room, there are two more, a little later.
            s.put(33, (if wide { 12.0 } else { 6.0 }, 0.0, 0.0, 0.0));
            for who in 0..if wide { 12 } else { 6 } {
                let (i, second) = (who % 6, who >= 6);
                let u = if second { u - 4.5 } else { u };
                let k = who as f32;
                let left = i < 3;
                let (home, size) = ([-0.13, -0.36, -0.55, 0.13, 0.36, 0.56][i], [0.52, 0.50, 0.31, 0.51, 0.50, 0.33][i] * if second { 0.94 } else { 1.0 });
                let come = ss(2.0 + 0.5 * i as f32, 11.5 + 0.4 * i as f32, u);
                let x = lerp(if left { -1.25 } else { 1.25 } * if second { 1.0 } else { side } - 0.2 * (home as f32), home, come) + if second { 2.02 } else { 0.0 };
                let hug = during(u, 12.5, 18.5, 0.8) * on(i == 0 || i == 3);
                let glad = during(u, 20.0 + 0.7 * k, 44.5, 0.7) * on(i == 2 || i == 5) + during(u, 28.0, 36.0, 0.8) * on(i == 1 || i == 4);
                let arms = pose(0.43, 0.10, 0.06, [0.24, 0.00, 0.22, 0.05], [0.08, -0.43, -0.08, -0.43]);
                let p = walk(u * 0.9 + k).mix(stand(u + k), ss(0.93, 1.0, come)).mix(arms, hug).mix(cheer(u * 0.8 + k), 0.8 * glad);
                let b = Body { pose: p, at: v2(x + 0.055 * hug * if left { 1.0 } else { -1.0 }, -0.335), face: if left { 1.0 } else { -1.0 }, size, spin: 0.0 };
                let j = b.put(s, 120 + 11 * who, 1.0, k);
                // Balloons on strings for the small ones; later they fly.
                for m in 0..if i == 2 || i == 5 { 3 } else { 0 } {
                    let g = m as f32;
                    let free = (u - 33.0 - 1.1 * g - 0.5 * k * 0.3).max(0.0);
                    let o = j.hands[0] + v2((g - 1.0) * 0.055 + 0.012 * (u * 1.3 + g).sin() + 0.02 * free * (g - 0.7), 0.17 + 0.03 * on(m == 1) + 0.030 * free * free.min(2.5));
                    if u > 18.5 + 0.5 * g && o.y < 0.66 {
                        bits.push((o, 0.06, (o, 0.040 * ss(18.5 + 0.5 * g, 19.3 + 0.5 * g, u), 2000.0 + g + k * 4.0 + 0.5 * on(free > 0.0)).into()));
                    }
                }
            }
            for i in 0..if wide { 46 } else { 24 } {
                let k = i as f32;
                let v = u - 4.0 - 1.6 * h11(k * 1.9) - (i % 3) as f32 * 11.0;
                if !(0.0..15.0).contains(&v) {
                    continue;
                }
                let way = if h11(k + 7.0) > 0.5 { 1.0 } else { -1.0 };
                let o = v2(lerp(-0.7, 0.7, h11(k + 2.0)) * side + way * (0.035 * v * v * 0.5 + 0.03 * v), -0.28 + 0.10 * v - 0.0035 * v * v + 0.03 * (v * 1.7 + k).sin());
                bits.push((o, 0.07, (o, way * (0.046 + 0.020 * h11(k + 5.0)), t * (9.0 + 3.0 * h11(k)) + k).into()));
            }
        }
        _ => {
            // Sand in the wind, or dust of gold in the light.
            bits = drift(s, 20, t, if n == 0 { 0.03 } else { -0.035 }, 0.06, 0.03, |o, h, _| (o, 0.0035 + 0.004 * h, 1000.0 + h).into());
        }
    }
    // In the morning the people need some of the room.
    s.sort(16, 34, if n == 3 { 86 } else { 220 }, &bits);
}
