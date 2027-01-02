//! A national day in the country's own colours: smoke behind jets, a great flag, a parade, drones, and a sky on fire.

use super::party::*;
use super::*;

const VIEW: [V4; 14] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(10.0, 0.0, 0.0, 0.0),
    v4(24.0, 0.0, 0.0, 0.25),
    v4(34.0, 0.0, 0.05, 0.60),
    v4(42.0, 0.0, 0.0, 0.0),
    v4(56.0, 0.0, -0.12, 0.45),
    v4(68.0, 0.0, -0.12, 0.60),
    v4(76.0, 0.0, 0.0, 0.0),
    v4(90.0, 0.0, 0.04, 0.05),
    v4(106.0, 0.0, 0.0, 0.0),
    v4(122.0, 0.0, 0.0, 0.10),
    v4(140.0, 0.0, 0.05, 0.35),
    v4(149.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let (dusk, night) = (ss(66.0, 82.0, t), ss(80.0, 92.0, t));
    s.put(0, (t, dusk, night, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t)));
    let (at, near, _) = shot(&VIEW, t).held(time);
    // The flag goes up its pole while the sun rises, and stays in the wind.
    s.put(1, (at, near, ss(17.0, 27.0, t)));
    let flag = s.flag;
    for (i, c) in flag.iter().enumerate() {
        s.put(2 + i, (*c, 0.0));
    }
    // Jets: one formation that draws three stripes, later another that draws a heart.
    let side = if wide { 2.6 } else { 1.0 };
    let u = (t - 4.0) / 7.0;
    s.put(5, (lerp(-1.7, 2.4, u) * side, 0.26 + 0.10 * ss(0.5, 1.2, u), ss(4.0, 5.0, t) * (1.0 - ss(15.0, 23.0, t)), (t - 4.0).max(0.0)));
    s.put(6, (ss(44.0, 51.0, t), ss(43.6, 44.4, t) * (1.0 - ss(53.0, 62.0, t)), (t - 44.0).max(0.0), 0.0));
    // The parade comes by from 52 to 78 seconds: drums, people with flags, a float.
    s.put(7, ((t - 50.0) * 0.16, during(t, 49.0, 80.0, 3.0), 0.0, 0.0));
    // Two hundred drones: a globe, a bird, and the flag itself.
    s.put(8, (ss(90.0, 94.0, t) * (1.0 - ss(117.0, 120.0, t)), ss(99.0, 101.5, t), ss(108.0, 110.5, t), 0.0));
    let shells = if t < 30.0 { vec![] } else if t < 90.0 { rockets(s, t, 82.0, 90.0, 2.1, 3) } else { rockets(s, t, 119.0, 147.0, if wide { 0.42 } else { 0.66 }, 7) };
    launch(s, 9, 7, &shells);
    let mut bits = vec![];
    if (24.0..82.0).contains(&t) || t > 126.0 {
        bits = drift(s, 24, t, 0.13, 0.05, 0.03, |o, h, n| (o, 0.011, (n % 3.0) + 0.9 * h).into());
    }
    // Balloons let go when the flag has reached the top.
    for i in 0..if wide { 34 } else { 15 } {
        let n = i as f32;
        let u = t - 27.4 - 2.6 * h11(n * 1.7);
        if !(0.0..15.0).contains(&u) {
            continue;
        }
        let x = lerp(-0.9, 0.9, h11(n + 3.0)) * side + if wide { 0.5 } else { 0.0 };
        let o = v2(x + 0.05 * (u * 1.1 + n).sin() + 0.02 * u, -0.48 + (0.10 + 0.05 * h11(n + 8.0)) * u);
        bits.push((o, 0.13, (o, 0.045 + 0.018 * h11(n), 10.0 + (n % 3.0) + 0.5).into()));
    }
    s.sort(20, 40, 210, &bits);
}
