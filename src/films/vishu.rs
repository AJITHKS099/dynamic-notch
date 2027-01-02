//! Vishu: by lamplight somebody lays out the Kani, a child opens its eyes before it, golden blossoms at sunrise, a coin from
//! an old hand into a small one, and crackers in the evening.

use super::figures::*;
use super::party::*;
use super::*;
use std::f32::consts::TAU;

const VIEW: [V4; 19] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(14.0, 0.0, -0.05, 0.15),
    v4(36.0, 0.0, 0.0, 0.05),
    v4(43.0, 0.0, 0.0, 0.0),
    v4(45.0, 0.0, 0.0, 0.0),
    v4(60.0, 0.0, 0.0, 0.0),
    v4(70.0, 0.0, 0.06, 0.45),
    v4(80.0, 0.0, 0.0, 0.0),
    v4(83.0, 0.0, 0.0, 0.0),
    v4(94.0, 0.0, 0.02, 0.15),
    v4(105.0, 0.0, 0.0, 0.0),
    v4(107.0, 0.0, 0.0, 0.0),
    v4(125.0, 0.0, 0.0, 0.05),
    v4(127.0, 0.0, 0.0, 0.0),
    v4(138.0, 0.0, 0.02, 0.10),
    v4(146.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
    v4(152.0, 0.0, 0.0, 0.0),
];
/// What belongs to the Kani, and where: x, y, what it is, and at which second it is laid down.
const KANI: [(f32, f32, f32, f32); 14] = [
    (0.0, -0.335, 0.0, 2.0),    // the wide bowl of bronze
    (0.0, -0.215, 1.0, 5.0),    // rice in it
    (-0.085, -0.150, 2.0, 8.0),  // the golden cucumber
    (0.115, -0.165, 3.0, 10.8),  // half a coconut
    (0.02, -0.125, 4.0, 13.4),   // mangoes
    (0.47, -0.290, 5.0, 16.0),   // a jackfruit
    (-0.46, -0.300, 6.0, 18.6),  // bananas
    (-0.40, -0.345, 7.0, 21.2),  // betel leaves and nuts
    (0.355, -0.350, 8.0, 23.6),  // gold coins
    (-0.345, -0.110, 9.0, 26.0), // the mirror
    (0.345, -0.215, 10.0, 28.4), // new cloth and the book
    (0.0, 0.070, 11.0, 31.0),    // Krishna
    (0.0, 0.0, 12.0, 34.4),      // blossoms of the konna over everything
    (0.0, 0.0, 13.0, 37.5),      // and the light
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the night before, 1 eyes that open, 2 what they see, 3 sunrise, 4 the coin, 5 the evening.
    const SETS: [f32; 5] = [44.0, 60.0, 82.0, 106.0, 126.0];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().enumerate().map(|(i, c)| if i == 1 { 0.0 } else { during(t, c - 0.5, c + 0.5, 0.49) }).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    // The first three are the same place.
    s.put(19, (n as f32, 0.0, 0.0, 0.0));
    s.put(0, (t, (n as f32 - 2.0).max(0.0), u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let side: f32 = if wide { 2.2 } else { 1.0 };
    let mut bits = vec![];
    if n < 3 {
        for (i, k) in KANI.iter().enumerate() {
            let on = if n == 0 { ss(k.3, k.3 + 0.9, u) } else { 1.0 };
            s.put(4 + i, (k.0, k.1 + 0.10 * (1.0 - on), on, k.2));
        }
        // The hand goes from one thing to the next.
        let i = KANI.iter().rposition(|k| u >= k.3 - 1.3).unwrap_or(0).min(11);
        let f = ss(KANI[i].3 - 1.3, KANI[i].3, u) * (1.0 - ss(KANI[i].3 + 0.5, KANI[i].3 + 1.35, u));
        s.put(18, (v2(KANI[i].0, KANI[i].1 + 0.10), if n == 0 && i < 12 { f } else { 0.0 }, 0.0));
        // A small lamp is there from the beginning; then the big one.
        s.put(2, (if n == 0 { 0.16 * ss(0.0, 1.5, u) + 0.84 * ss(37.5, 41.0, u) } else { 1.0 }, if n == 0 { ss(37.5, 39.0, u) } else { 1.0 }, 0.0, 0.0));
        // Lids: dark, a blink, another one, and then wide open.
        let lids = if n == 1 { (0.16 * during(u, 4.6, 5.6, 0.3) + 0.42 * during(u, 6.6, 8.2, 0.4) + 1.25 * ss(9.2, 11.6, u) - 0.9 * during(u, 12.6, 13.0, 0.18)).max(0.0) } else { 2.0 };
        s.put(3, (lids, if n == 1 { ss(4.0, 3.0, u) } else { 0.0 }, if n == 1 { 1.0 - ss(9.0, 12.0, u) } else { 0.0 }, if n == 2 { u } else { 0.0 }));
    }
    match n {
        3 => {
            // Bullocks draw the first furrow of the year.
            s.put(2, (lerp(1.15, -1.25, (u - 2.0) / 21.0) * side.sqrt(), u * 3.4, ss(0.0, 20.0, u), during(frac(u / 5.2) * 5.2, 1.0, 2.6, 0.15)));
        }
        4 => {
            // Three children, one after the other, each with open hands.
            let q = u / 6.5;
            let (k, f) = (q.floor().min(2.0), frac(q) * 6.5);
            let come = ss(0.0, 1.3, f) * (1.0 - ss(5.3, 6.4, f));
            let give = during(f, 1.5, 3.6, 0.7);
            let fall = ((f - 2.5) / 0.55).clamp(0.0, 1.0);
            s.put(2, (come, give, if f < 2.45 { -1.0 } else { fall }, k));
            s.put(3, (ss(3.0, 3.3, f) * (1.0 - ss(5.3, 6.4, f)), (f - 3.05).max(0.0), 0.0, 0.0));
        }
        5 => {
            // Who holds the sparklers; what they draw with them.
            for i in 0..if wide { 6 } else { 3 } {
                let k = i as f32;
                let way = if i % 2 == 0 { 1.0 } else { -1.0 };
                let a = u * (5.0 + 0.6 * k) * way + k;
                let p = pose(0.43 + 0.01 * (u * 5.0 + k).sin(), -0.04, -0.15, [0.19 + 0.06 * a.cos(), 0.13 + 0.09 * a.sin(), -0.05, -0.27], [0.08, -0.43, -0.08, -0.43]);
                let x = [-0.52, 0.50, -0.14, -1.15, 1.20, 1.85][i];
                let b = Body { pose: p, at: v2(x, -0.405 + 0.02 * (u * 4.5 + k).sin().abs()), face: if i == 2 { 1.0 } else if x < 0.0 { 1.0 } else { -1.0 }, size: [0.36, 0.38, 0.29, 0.37, 0.35, 0.38][i], spin: 0.0 };
                let j = b.put(s, 30 + 11 * i, 1.0, k);
                let tip = j.hands[0] + v2(0.045 * b.face, 0.075) * (b.size / 0.36);
                s.put(4 + i, (tip, j.hands[0]));
                for m in 0..6 {
                    // The trail, where the tip has been.
                    let e = m as f32 * 0.055;
                    let c = (u - e) * (5.0 + 0.6 * k) * way + k;
                    let o = tip + v2(0.06 * (c.cos() - a.cos()) * b.face, 0.09 * (c.sin() - a.sin())) * b.size;
                    bits.push((o, 0.03, (o, 0.021 * (1.0 - m as f32 / 6.5), 2000.0 + k).into()));
                }
                for m in 0..5 {
                    let g = h22(v2(m as f32 + k * 9.0, (u * 14.0).floor()));
                    let o = tip + V2::at(TAU * g.x) * (0.012 + 0.060 * g.y);
                    bits.push((o, 0.02, (o, 0.0060, 3000.0).into()));
                }
            }
            s.put(2, (if wide { 6.0 } else { 3.0 }, during(u, 2.0, 12.0, 1.0) + during(u, 15.0, 23.0, 1.0), during(u, 6.0, 20.0, 1.5), u));
        }
        _ => {}
    }
    launch(s, 20, 4, &if n == 5 { rockets(s, t, 130.0, 147.0, if wide { 0.6 } else { 1.0 }, 4) } else { vec![] });
    let many = [0, 5, 8, 13, 0, 0][n];
    if many > 0 {
        bits.extend(drift(s, many, t, 0.05, 0.07, 0.03, |o, h, k| (o, 0.011 + 0.006 * h, k).into()));
    }
    s.sort(107, 123, 133, &bits);
}
