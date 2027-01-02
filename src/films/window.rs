//! A cat at the window: the weather, the camera, and what everybody does.
#![allow(non_snake_case, unused_mut, unused_assignments)]

use super::*;

const VIEW: [V4; 27] = [v4(0.0, 0.0, 0.0, 0.0), v4(7.0, -0.18, -0.06, 0.7), v4(12.0, -0.2, -0.02, 0.8), v4(17.0, -0.14, 0.0, 1.05), v4(23.0, -0.1, 0.02, 0.55), v4(28.5, 0.1, 0.05, 0.2), v4(34.0, 0.4, -0.1, 0.95), v4(38.0, -0.05, -0.02, 0.75), v4(42.0, -0.12, 0.0, 1.05), v4(47.0, 0.0, 0.05, 0.3), v4(53.0, 0.0, 0.0, 0.05), v4(58.5, -0.1, 0.1, 0.75), v4(63.0, 0.02, -0.06, 0.55), v4(68.0, 0.36, -0.13, 1.2), v4(74.0, 0.34, -0.12, 1.1), v4(79.0, -0.16, -0.01, 1.3), v4(84.0, -0.1, -0.08, 0.8), v4(89.5, -0.08, -0.14, 1.15), v4(96.0, -0.04, -0.14, 1.05), v4(101.0, 0.05, -0.05, 0.25), v4(106.0, 0.0, -0.14, 0.8), v4(112.0, -0.14, -0.17, 0.95), v4(118.0, 0.0, 0.0, 0.0), v4(126.0, -0.16, -0.17, 1.1), v4(135.0, -0.1, -0.14, 0.9), v4(143.0, 0.0, 0.0, 0.0), v4(151.0, 0.0, 0.0, 0.0)];

pub fn cast(s: &mut Stage) {
    let (time, t) = (s.t, s.t % 150.0);
    let wet = 1.0 - ss(48.0, 60.0, t);
    let dawn = ss(120.0, 138.0, t) * (1.0 - ss(145.0, 149.5, t));
    s.put(0, (t, wet, ss(110.0, 117.0, t) * (1.0 - ss(145.0, 149.0, t)), dawn));
    let mut flash = 0.0;
    for b in [9.5, 21.0, 33.5, 44.0] {
        let u = t - b;
        if u >= 0.0 {
            flash += (-u * 5.0).exp() * (0.6 + 0.4 * (t * 47.0).sin()) + if u >= 0.4 { (-(u - 0.4) * 7.0).exp() * 0.8 } else { 0.0 };
        }
    }
    let asleep = ss(107.5, 109.5, t) * (1.0 - ss(141.5, 143.5, t));
    s.put(1, (ss(56.0, 66.0, t) * (1.0 - ss(106.0, 113.0, t)), (0.35 + 0.65 * ss(0.25, 0.75, n1(t * 0.055 + 3.0))) * wet, flash, asleep));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(2, (at, near, 0.0));

    // The cat sits and looks; strikes at a drop; watches the moth, then the bird; lies down when the other one comes.
    let wander = n1(t * 0.17 + 4.0);
    let look = ss(0.52, 0.60, wander) - ss(0.44, 0.36, wander);
    let look = lerp(look, 1.0, during(t, 61.0, 82.0, 1.0).max(during(t, 86.0, 99.0, 0.8)));
    let look = lerp(look, -1.0, during(t, 100.5, 107.0, 0.6));
    let reach = during(t, 14.5, 19.5, 0.7) + during(t, 38.0, 42.5, 0.7) + 0.7 * during(t, 88.5, 92.0, 0.6);
    s.put(3, (look, ss(0.80, 0.90, n1(time * 1.9)) * (time * 31.0).sin() * 0.5, reach, (t * 7.5).sin() * reach));
    // Its tail hangs over the edge, and the tip has a life of its own.
    let (e, curl) = (v2(0.166 + 0.012 * (time * 0.9).sin(), -0.052), 0.9 * (time * 1.1).sin());
    s.put(4, (e, e + v2((0.3 + curl).sin(), -curl.cos()) * 0.055));

    let moth = during(t, 62.0, 82.0, 1.5);
    s.put(5, (ss(57.0, 59.0, t) * (1.0 - ss(132.0, 134.0, t)), 0.9 + 0.1 * n1(t * 9.0), moth, 1.0 - ss(55.0, 85.0, t) + ss(140.0, 148.0, t)));
    let a = t * 3.1 + (t * 1.7).sin() * 1.4;
    let away = 0.5 * (1.0 - moth);
    s.put(6, (v2(0.455 + 0.115 * a.cos() + away, -0.140 + 0.060 * (a * 1.3).sin() + away), 0.5 + 0.5 * (t * 29.0).sin().abs(), 0.0));

    // A bird on the ledge outside, shaking its feathers.
    let (come, go) = (ss(86.0, 87.4, t), ss(97.6, 98.8, t));
    let hop = if frac(t * 0.31) >= 0.5 { 0.012 * (t * 5.0).sin().abs() } else { 0.0 };
    s.put(7, (v2(0.06 + 1.1 * (1.0 - come) - 1.3 * go, -0.255 + 0.35 * (1.0 - come) + 0.5 * go + hop), if (t * 1.3).sin() > -0.2 { -1.0 } else { 1.0 }, 1.0 - come * (1.0 - go)));
    s.put(8, (on(t > 86.0 && t < 100.0), (t * 30.0).sin(), on(t > 99.0 && t < 148.0), 0.0));

    // The visitor comes along the sill, rubs its head, and curls up too.
    let (walk, leave) = (ss(99.0, 104.0, t), ss(141.0, 147.5, t));
    let moves = on(walk <= 0.995) + on(leave > 0.0 && leave < 0.99);
    let from = if s.wide() { -2.9 } else { -1.30 };
    let x = lerp(from, -0.555, walk) - if s.wide() { 2.4 } else { 1.0 } * leave;
    s.put(9, (x, ss(107.0, 109.5, t) * (1.0 - ss(140.5, 141.5, t)), 0.0, if leave > 0.0 { -1.0 } else { 1.0 }));
    let foot = |i: f32| ((t - 99.0) * 9.0 + i * 1.7).sin() * 0.026 * moves;
    s.put(10, (foot(0.0), foot(1.0), foot(2.0), foot(3.0)));
    s.put(11, (-0.120 + 0.018 * (t * 2.0).sin(), 0.205, 0.0, 0.0));

    // Cars on the wet street: white ones coming, red ones going.
    for j in 0..8 {
        let n = j as f32;
        let way = if j % 2 == 1 { 1.0 } else { -1.0 };
        let on = frac(time * (0.045 + 0.018 * h11(n + 3.0)) + h11(n * 2.7));
        s.put(12 + j, (way * (on * 2.6 - 1.3), -0.305 - 0.045 * (j % 2) as f32, 0.0, 0.0));
    }
    // Dreams.
    for z in 0..3 {
        let n = z as f32;
        let l = frac(t * 0.21 + n / 3.0);
        s.put(20 + z, (-0.14 + 0.03 * (l * 7.0 + n).sin() + 0.07 * l, -0.13 + 0.26 * l, 0.6 + 0.7 * l, (l * std::f32::consts::PI).sin()));
    }
}
