//! The lantern festival: a street of red lanterns, a lion that is woken, a dragon, and the moon with its rabbit.

use super::party::*;
use super::*;
use std::f32::consts::TAU;

const VIEW: [V4; 17] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(10.0, 0.0, 0.05, 0.30),
    v4(22.0, 0.0, 0.0, 0.0),
    v4(30.0, 0.0, -0.06, 0.45),
    v4(42.0, 0.0, -0.05, 0.60),
    v4(52.0, 0.0, 0.0, 0.0),
    v4(66.0, 0.0, 0.0, 0.0),
    v4(78.0, 0.0, 0.0, 0.10),
    v4(86.0, 0.0, 0.0, 0.0),
    v4(88.0, 0.0, 0.0, 0.0),
    v4(100.0, 0.0, 0.04, 0.35),
    v4(112.0, 0.0, 0.0, 0.0),
    v4(116.0, 0.0, 0.0, 0.0),
    v4(128.0, 0.0, 0.0, 0.10),
    v4(140.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the street, 1 the lake under the moon.
    let place = on(t > 87.0);
    s.put(0, (t, place, t - 87.0 * place, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + during(t, 86.3, 87.7, 0.68)));
    let (at, near, _) = shot(&VIEW, t).held(time);
    let boom = during(t, 50.0, 58.0, 0.3) * 0.006;
    s.put(1, (at + v2((time * 61.0).sin(), (time * 73.0).cos()) * boom, near, ss(1.0, 15.0, t)));
    let side = if wide { 2.2 } else { 1.0 };
    // The lion: it sleeps, blinks, leaps, and eats the green that hangs from the pole.
    let wake = ss(23.0, 26.0, t);
    let leap = (ss(28.0, 40.0, t) * 4.0).fract() * on((28.0..40.0).contains(&t)) + ss(42.6, 43.4, t) * (1.0 - ss(44.4, 45.2, t)) * 0.5;
    let x = lerp(-0.45 * side, -0.05, ss(27.0, 40.0, t)) + 2.8 * side * sq(sat((t - 54.0) / 8.0));
    let up = 0.16 * 4.0 * leap * (1.0 - leap);
    s.put(2, (x, up, wake, (t * 6.5).sin() * wake));
    s.put(3, (ss(44.0, 44.5, t), during(t, 46.0, 50.0, 0.3), during(t, 50.0, 58.5, 0.3), ss(24.0, 24.4, frac(t / 3.7) * 30.0)));
    // The dragon and those who carry it, 60 to 87 seconds.
    let head = |t: f32| {
        let u = (t - 60.0) / 26.0;
        v2(lerp(-1.5, 1.75, u) * side, 0.06 + 0.17 * (u * 15.0).sin() * (1.0 - 0.2 * u))
    };
    for i in 0..18 {
        s.put(4 + i, (head(t - i as f32 * 0.42 / side.sqrt()), on((59.0..87.0).contains(&t)), i as f32));
    }
    // The pearl it runs after.
    s.put(22, (head(t + 1.1 / side.sqrt()) + v2(0.05, 0.05 * (t * 5.0).sin()), on((59.5..87.0).contains(&t)), 0.0));
    // On the lake: the moon rises, and who lives in it pounds the rice.
    let u = t - 87.0;
    s.put(23, (ss(0.0, 14.0, u), ss(14.0, 18.0, u), (u * 2.4).sin(), ss(40.0, 52.0, u)));
    let shells = if t < 87.0 { rockets(s, t, 46.0, 84.0, if wide { 0.9 } else { 1.7 }, 4) } else { rockets(s, t, 122.0, 147.0, if wide { 0.6 } else { 1.0 }, 4) };
    launch(s, 24, 4, &shells);
    let mut bits = vec![];
    if (50.0..59.0).contains(&t) {
        // Strings of crackers: red paper, sparks, smoke.
        for i in 0..90 {
            let n = i as f32;
            let q = t * 2.6 + h11(n * 1.7);
            let (l, id) = (frac(q), q.floor() * 91.0 + n);
            let (h, from) = (h22(v2(id, 1.0)), if i % 2 == 0 { -0.72 } else { 0.72 });
            let o = v2(from, 0.28 - 0.44 * h11(id + 2.0)) + V2::at(TAU * h.x) * (0.30 * l * h.y) + v2(0.0, -0.25 * l * l);
            bits.push((o, 0.03, (o, 0.009 * (1.0 - 0.5 * l) * during(t, 50.0, 58.5, 0.3), if i % 3 == 0 { 1.5 } else { 0.5 }).into()));
        }
    }
    if place > 0.5 {
        // Lanterns by the hundred go up; lotus lights go out on the water.
        for i in 0..if wide { 84 } else { 36 } {
            let n = i as f32;
            let d = h11(n * 2.3);
            let v = (u - 12.0) * 0.030 * (0.6 + 0.7 * d) - 0.62 * h11(n + 7.0) * 1.3;
            let far = if wide { 3.4 } else { 1.1 };
            let o = v2(lerp(-far, far, h11(n + 3.0)) + 0.05 * (u * 0.5 + n).sin(), -0.27 + v);
            if v > 0.0 && o.y < 0.62 {
                bits.push((o, 0.05 + 0.05 * d, (o, (0.011 + 0.026 * d * d) * ss(0.0, 0.05, v), 3.0 + 0.9 * h11(n)).into()));
            }
        }
        for i in 0..if wide { 26 } else { 11 } {
            let n = i as f32;
            let d = h11(n * 1.9);
            let far = if wide { 3.4 } else { 1.1 };
            let o = v2((frac(h11(n + 4.0) + t * 0.006 * (1.0 + d)) * 2.0 - 1.0) * far, -0.285 - 0.19 * d + 0.003 * (t * 1.2 + n).sin());
            bits.push((o, 0.09, (o, 0.014 + 0.020 * d, 5.0 + 0.9 * h11(n)).into()));
        }
    }
    s.sort(28, 44, 212, &bits);
}
