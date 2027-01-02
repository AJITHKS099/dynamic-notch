//! New Year: the city waits, the clock counts down, the sky bursts, and the first morning comes.

use super::party::*;
use super::*;

const VIEW: [V4; 17] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(9.0, 0.0, 0.0, 0.0),
    v4(15.0, 0.0, 0.03, 0.55),
    v4(20.0, 0.0, 0.06, 0.95),
    v4(30.6, 0.0, 0.07, 1.05),
    v4(33.0, 0.0, 0.0, 0.0),
    v4(50.0, 0.0, 0.03, 0.0),
    v4(58.0, -0.30, -0.16, 0.75),
    v4(66.0, 0.10, -0.16, 0.65),
    v4(72.0, 0.0, 0.0, 0.0),
    v4(96.0, 0.0, 0.0, 0.0),
    v4(98.0, 0.0, 0.0, 0.0),
    v4(112.0, 0.0, 0.0, 0.0),
    v4(124.0, 0.0, 0.0, 0.0),
    v4(138.0, 0.0, 0.0, 0.10),
    v4(149.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];
/// Midnight.
const ZERO: f32 = 31.0;

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 over the river, 1 glasses on a balcony, 0 again until the morning.
    let place = on((97.0..111.6).contains(&t));
    let cuts = during(t, 96.5, 97.5, 0.48) + during(t, 111.1, 112.1, 0.48);
    let dawn = ss(124.0, 143.0, t);
    s.put(0, (t, place, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts, dawn));
    let (at, near, _) = shot(&VIEW, t).held(time);
    let boom = if t > ZERO && t < ZERO + 1.6 { (-(t - ZERO) * 3.0).exp() * 0.012 } else { 0.0 };
    s.put(1, (at + v2((time * 71.0).sin(), (time * 83.0).cos()) * boom, near, 0.0));
    // The clock: ten seconds are counted, each with a stroke.
    let left = ZERO - t;
    let second = if left > 10.0 { 10.0 } else { left.ceil().max(0.0) };
    s.put(2, (left, second, if left < 10.0 && left > 0.0 { (-(1.0 - frac(left)) * 4.0).exp() } else { 0.0 }, ss(ZERO, ZERO + 0.4, t) * (1.0 - ss(ZERO + 3.2, ZERO + 4.4, t))));
    // Two boats, one with lanterns; drones that draw the new year into the sky.
    s.put(3, (lerp(-1.4, 1.5, t / 150.0) * if wide { 2.2 } else { 1.0 }, lerp(1.5, -1.3, frac(t / 97.0)) * if wide { 2.2 } else { 1.0 }, during(t, 73.0, 88.0, 2.5), ss(99.5, 103.0, t)));
    // The sky: single ones at first, for the impatient; at midnight all at once; a pause; then the great finale.
    let mut all = rockets(s, t, 5.0, 19.0, 4.1, 2);
    all.extend(rockets(s, t, ZERO + 0.2, 56.0, if wide { 0.48 } else { 0.72 }, 7));
    all.extend(rockets(s, t, 58.0, 72.0, 1.3, 3).into_iter().map(|b| v4(b.x, b.y, b.z, b.w * 3.0 + 3.0)));
    all.extend(rockets(s, t, 72.5, 90.0, 2.6, 2));
    all.extend(rockets(s, t, 90.0, 122.0, if wide { 0.40 } else { 0.60 }, 8));
    all.extend(rockets(s, t, 124.0, 131.0, 2.9, 2));
    launch(s, 4, 9, &all);
    // Golden rain from the bridge, and fans that sweep to both sides.
    s.put(13, (during(t, 46.0, 57.0, 1.5) + during(t, 104.0, 121.0, 1.5), during(t, ZERO, 41.0, 0.8) + during(t, 112.0, 122.0, 0.8), 0.0, 0.0));
    // Lanterns rise over the water towards morning; paper falls at midnight.
    let mut bits = vec![];
    if t > 58.0 && t < 146.0 && place == 0.0 {
        for i in 0..if wide { 34 } else { 15 } {
            let n = i as f32;
            let from = if i % 2 == 0 { 58.0 } else { 121.0 } + 9.0 * h11(n * 1.9);
            let u = t - from;
            if !(0.0..24.0).contains(&u) {
                continue;
            }
            let far = if wide { 3.2 } else { 0.95 };
            let o = v2(lerp(-far, far, h11(n + 4.0)) + 0.06 * (u * 0.5 + n).sin() + 0.012 * u, -0.30 + 0.038 * u + 0.0012 * u * u);
            bits.push((o, 0.09, (o, 0.020 + 0.014 * h11(n + 2.0), 0.5 * ss(0.0, 2.0, u) * ss(24.0, 20.0, u)).into()));
        }
    }
    if (ZERO..44.0).contains(&t) || place == 1.0 {
        bits.extend(drift(s, 30, t, 0.16, 0.05, 0.03, |o, h, n| (o, 0.011, 1.0 + n + h * 0.9).into()));
    }
    s.sort(20, 40, 210, &bits);
}
