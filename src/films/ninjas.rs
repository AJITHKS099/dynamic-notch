//! Naruto against Sasuke at the waterfall: from the heads of two stone giants to the last fists in the rain, and home.

use super::figures::*;
use super::*;
use std::f32::consts::{PI, TAU};

const VIEW: [V4; 38] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(5.0, 0.0, 0.05, 0.10),
    v4(6.6, -0.50, 0.18, 1.20),
    v4(9.6, 0.50, 0.18, 1.20),
    v4(12.0, 0.0, 0.0, 0.0),
    v4(15.0, 0.0, -0.05, 0.35),
    v4(21.0, 0.0, -0.06, 0.55),
    v4(25.0, 0.0, -0.02, 0.15),
    v4(31.0, 0.05, -0.02, 0.20),
    v4(34.0, 0.30, -0.04, 0.70),
    v4(37.6, 0.0, 0.0, 0.0),
    v4(42.0, 0.0, 0.0, 0.10),
    v4(44.0, -0.42, -0.08, 1.15),
    v4(47.0, 0.42, -0.08, 1.15),
    v4(49.4, 0.0, 0.0, 0.05),
    v4(54.0, 0.0, 0.0, 0.25),
    v4(58.0, 0.0, 0.02, 0.0),
    v4(64.0, -0.20, 0.05, 0.35),
    v4(68.0, 0.20, 0.06, 0.35),
    v4(72.0, 0.0, 0.0, 0.0),
    v4(82.0, 0.0, 0.0, 0.10),
    v4(88.0, 0.0, 0.0, 0.0),
    v4(92.0, 0.0, -0.08, 0.60),
    v4(99.0, 0.0, -0.06, 0.90),
    v4(104.0, 0.0, -0.06, 0.75),
    v4(108.0, 0.0, 0.0, 0.10),
    v4(112.0, 0.0, 0.0, 0.0),
    v4(119.0, 0.0, -0.10, 0.35),
    v4(124.0, 0.0, -0.16, 1.00),
    v4(130.0, 0.0, -0.12, 0.70),
    v4(133.0, 0.0, 0.0, 0.0),
    v4(137.0, 0.0, -0.04, 0.35),
    v4(140.0, -0.10, -0.08, 0.95),
    v4(142.6, 0.05, -0.08, 0.95),
    v4(145.0, 0.0, 0.0, 0.10),
    v4(149.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];
const G: f32 = -0.36;
const SIZE: f32 = 0.52;
/// The heads of the statues they stand on at first.
const TOP: f32 = 0.06;

const NARUTO: &[Key] = &[
    (0.0, stand, -0.56, TOP, 1.0, 0.0),
    (7.0, hips, -0.56, TOP, 1.0, 0.4),
    (9.0, point, -0.56, TOP, 1.0, 0.4),
    (12.0, crouch, -0.56, TOP, 1.0, 0.3),
    (12.6, jump, -0.34, TOP + 0.10, 1.0, 0.4),
    (13.2, tuck, -0.20, G, 1.0, 0.7),
    (13.9, dash, -0.16, G, 1.0, 0.2),
    (14.3, punch, -0.15, G, 1.0, 0.12),
    (14.9, block, -0.16, G, 1.0, 0.12),
    (15.5, kick, -0.14, G, 1.0, 0.14),
    (16.2, flurry, -0.16, G, 1.0, 0.16),
    (17.8, struck, -0.24, G, 1.0, 0.12),
    (18.6, low_kick, -0.14, G, 1.0, 0.16),
    (19.4, uppercut, -0.10, G, 1.0, 0.14),
    (20.4, axe, -0.10, G + 0.06, 1.0, 0.18),
    (21.3, guard, -0.34, G, 1.0, 0.4),
    (23.2, cup, -0.40, G, 1.0, 0.4),
    (24.4, guard, -0.44, G, 1.0, 0.3),
    (26.0, dash, -0.10, G, 1.0, 1.2),
    (30.5, flung, -0.46, G + 0.08, 1.0, 0.4),
    (31.2, guard, -0.48, G, 1.0, 0.3),
    (36.0, tuck, -0.52, G + 0.10, 1.0, 0.3),
    (37.4, guard, -0.52, G, 1.0, 0.3),
    (42.4, gather, -0.44, G, 1.0, 0.5),
    (49.4, windup, -0.46, G, 1.0, 0.3),
    (50.0, dash, -0.40, G, 1.0, 0.2),
    (50.2, dash, -0.20, G + 0.16, 1.0, 1.2),
    (51.4, straight, -0.215, G + 0.16, 1.0, 0.18),
    (55.0, flung, -0.62, G + 0.10, 1.0, 0.5),
    (56.4, kneel, -0.56, G, 1.0, 0.5),
    (57.6, gather, -0.52, G, 1.0, 0.4),
    (60.0, hover, -0.52, G + 0.06, 1.0, 0.6),
    (86.5, flung, -0.30, G + 0.20, 1.0, 0.4),
    (88.2, kneel, -0.24, G, 1.0, 0.6),
    (90.4, stagger, -0.18, G, 1.0, 0.8),
    (92.4, windup, -0.16, G, 1.0, 0.7),
    (93.4, straight, -0.15, G, 1.0, 0.16),
    (94.6, stagger, -0.18, G, 1.0, 0.5),
    (95.9, struck, -0.20, G, 1.0, 0.14),
    (97.0, stagger, -0.18, G, 1.0, 0.5),
    (98.4, windup, -0.16, G, 1.0, 0.6),
    (99.2, punch, -0.15, G, 1.0, 0.16),
    (100.6, stagger, -0.19, G, 1.0, 0.5),
    (101.9, struck, -0.22, G, 1.0, 0.14),
    (103.0, stagger, -0.24, G, 1.0, 0.6),
    (106.0, gather, -0.50, G, 1.0, 0.5),
    (109.6, dash, -0.46, G, 1.0, 0.2),
    (109.8, dash, -0.22, G + 0.20, 1.0, 1.1),
    (110.9, straight, -0.205, G + 0.20, 1.0, 0.14),
    (117.0, lie, -0.235, G - 0.01, -1.0, 0.0),
    (133.0, walk, -1.50, G, 1.0, 0.0),
    (133.1, walk, -0.26, G, 1.0, 5.4),
    (138.5, wave, -0.20, G, 1.0, 0.4),
    (140.6, palm, -0.185, G, 1.0, 0.4),
    (142.8, hips, -0.20, G, 1.0, 0.5),
    (144.8, cheer, -0.20, G, 1.0, 0.4),
];
const SASUKE: &[Key] = &[
    (0.0, folded, 0.56, TOP, -1.0, 0.0),
    (12.0, crouch, 0.56, TOP, -1.0, 0.3),
    (12.6, jump, 0.34, TOP + 0.10, -1.0, 0.4),
    (13.2, tuck, 0.22, G, -1.0, 0.7),
    (13.9, guard, 0.17, G, -1.0, 0.2),
    (14.3, block, 0.16, G, -1.0, 0.10),
    (14.9, kick, 0.15, G, -1.0, 0.14),
    (15.5, block, 0.17, G, -1.0, 0.12),
    (16.2, flurry, 0.16, G, -1.0, 0.16),
    (17.7, straight, 0.10, G, -1.0, 0.12),
    (18.7, jump, 0.20, G + 0.14, -1.0, 0.18),
    (19.5, struck, 0.20, G, -1.0, 0.14),
    (20.4, block, 0.18, G, -1.0, 0.14),
    (21.3, guard, 0.36, G, -1.0, 0.4),
    (26.2, kick, 0.30, G, -1.0, 0.16),
    (27.0, straight, 0.26, G, -1.0, 0.14),
    (27.8, axe, 0.24, G + 0.10, -1.0, 0.16),
    (28.6, low_kick, 0.28, G, -1.0, 0.16),
    (29.4, uppercut, 0.24, G, -1.0, 0.14),
    (30.3, kick, 0.20, G, -1.0, 0.14),
    (31.4, guard, 0.34, G, -1.0, 0.3),
    (32.4, cup, 0.36, G, -1.0, 0.3),
    (33.6, yawn, 0.36, G, -1.0, 0.3),
    (37.6, guard, 0.42, G, -1.0, 0.4),
    (45.4, kneel, 0.42, G, -1.0, 0.5),
    (49.4, windup, 0.46, G, -1.0, 0.3),
    (50.0, dash, 0.40, G, -1.0, 0.2),
    (50.2, dash, 0.20, G + 0.16, -1.0, 1.2),
    (51.4, straight, 0.215, G + 0.16, -1.0, 0.18),
    (55.0, flung, 0.62, G + 0.10, -1.0, 0.5),
    (56.4, kneel, 0.56, G, -1.0, 0.5),
    (59.6, stand, 0.52, G, -1.0, 0.4),
    (61.6, folded, 0.52, G + 0.06, -1.0, 0.6),
    (86.5, flung, 0.30, G + 0.20, -1.0, 0.4),
    (88.2, kneel, 0.24, G, -1.0, 0.6),
    (90.4, stagger, 0.18, G, -1.0, 0.8),
    (93.45, struck, 0.20, G, -1.0, 0.12),
    (94.8, windup, 0.17, G, -1.0, 0.5),
    (95.8, straight, 0.14, G, -1.0, 0.16),
    (97.0, stagger, 0.18, G, -1.0, 0.5),
    (99.25, struck, 0.21, G, -1.0, 0.12),
    (100.8, windup, 0.17, G, -1.0, 0.5),
    (101.8, punch, 0.13, G, -1.0, 0.16),
    (103.0, stagger, 0.24, G, -1.0, 0.6),
    (106.0, kneel, 0.50, G, -1.0, 0.5),
    (109.6, dash, 0.46, G, -1.0, 0.2),
    (109.8, dash, 0.22, G + 0.20, -1.0, 1.1),
    (110.9, straight, 0.205, G + 0.20, -1.0, 0.14),
    (117.0, lie, 0.235, G - 0.01, 1.0, 0.0),
    (133.0, folded, 0.26, G, -1.0, 0.0),
    (139.0, stand, 0.26, G, -1.0, 0.5),
    (141.2, palm, 0.20, G, -1.0, 0.4),
    (143.0, stand, 0.22, G, -1.0, 0.5),
    (145.4, walk, 0.22, G, 1.0, 0.4),
    (145.8, walk, 1.20, G, 1.0, 4.2),
];
const BLOWS: [(f32, f32, f32, f32); 22] = [
    (14.38, 0.0, 0.0, 0.010),
    (15.0, -0.02, 0.0, 0.008),
    (15.6, 0.04, 0.0, 0.010),
    (17.8, -0.12, 0.05, 0.014),
    (18.75, 0.04, -0.22, 0.006),
    (19.5, 0.06, 0.08, 0.012),
    (20.5, 0.06, 0.08, 0.014),
    (26.35, 0.12, -0.02, 0.008),
    (27.1, 0.02, 0.0, 0.008),
    (27.95, -0.04, 0.10, 0.010),
    (28.75, 0.06, -0.22, 0.006),
    (29.5, 0.04, 0.08, 0.010),
    (30.4, -0.02, 0.0, 0.016),
    (51.5, 0.0, 0.10, 0.040),
    (73.0, 0.0, 0.12, 0.030),
    (77.2, 0.04, 0.0, 0.030),
    (80.6, -0.06, 0.16, 0.034),
    (93.5, 0.06, 0.04, 0.012),
    (95.9, -0.08, 0.05, 0.012),
    (99.3, 0.06, 0.02, 0.014),
    (101.9, -0.08, 0.03, 0.014),
    (111.0, 0.0, 0.14, 0.060),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let place = on(t > 132.9);
    // Clouds draw together over the fight, rain comes with it, and in the morning it is clear again.
    let storm = ss(52.0, 62.0, t) * (1.0 - ss(117.0, 126.0, t));
    let rain = ss(84.0, 91.0, t) * (1.0 - ss(112.0, 119.0, t));
    let dawn = ss(117.0, 129.0, t);
    let dark = 1.0 - ss(0.0, 1.0, t) + ss(149.0, 149.95, t) + during(t, 132.3, 133.5, 0.55) + during(t, 115.6, 118.4, 0.9) * 0.85;
    s.put(0, (t, place, storm, rain));
    let shaking = shake(BLOWS.iter().map(|b| (b.0, b.3)), t) + v2(n1(time * 31.0) - 0.5, n1(time * 27.0 + 9.0) - 0.5) * (0.012 * during(t, 51.5, 54.9, 0.4) + 0.008 * during(t, 60.0, 64.0, 1.0) + 0.020 * during(t, 82.0, 86.4, 0.8) + 0.016 * during(t, 111.0, 114.5, 0.6));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at + shaking, near, dark));
    let white = (ss(54.5, 54.8, t) * (1.0 - ss(54.9, 55.7, t))).max(ss(86.0, 86.3, t) * (1.0 - ss(86.4, 87.3, t)) * 0.9).max(ss(113.6, 114.3, t) * (1.0 - ss(114.8, 116.4, t)));
    s.put(2, (dawn, white, on(!(117.0..133.0).contains(&t)), 0.0));

    // On the statues' heads they are far away; they come nearer as they jump.
    let size = lerp(0.34, SIZE, ss(12.4, 13.4, t));
    let (mut a, mut b) = (play(NARUTO, t, size), play(SASUKE, t, size));
    if t > 133.0 {
        (a.size, b.size) = (0.50, 0.52);
        if !wide && t < 138.5 {
            a.at.x = a.at.x.max(-1.25);
        }
    }
    if (55.0..56.4).contains(&t) || (86.5..88.2).contains(&t) {
        let u = if t < 60.0 { (t - 55.0) / 1.4 } else { (t - 86.5) / 1.7 };
        (a.spin, b.spin) = (-TAU * sat(u), -TAU * sat(u));
    }
    // Inside the giants they only show small.
    let huge = during(t, 62.0, 86.4, 1.6);
    if huge > 0.0 {
        let sway = 0.05 * (t * 1.3).sin();
        // Three times the giants meet in the middle.
        let meet = [73.0, 77.2, 80.6, 86.0].into_iter().map(|m: f32| ss(m - 0.9, m, t) * (1.0 - ss(m + 0.25, m + 1.4, t))).fold(0.0, f32::max);
        let far = if wide { 1.05 } else { 0.56 };
        let x = lerp(far, 0.30, meet);
        s.put(3, (-x, 0.02 + sway * 0.4, huge, meet));
        s.put(4, (x, 0.02 - sway * 0.4, huge, meet));
        for (f, side) in [(&mut a, -1.0), (&mut b, 1.0)] {
            f.size = lerp(SIZE, 0.17, huge);
            f.at = lerp(f.at, v2(side * (x + 0.02), 0.02 - 0.42 * f.size), huge);
        }
    }
    let (ja, jb) = (a.put(s, 14, 1.0, huge), b.put(s, 25, 1.0, ss(44.5, 45.5, t)));
    // The ball of wind in one hand, a thousand birds of lightning in the other.
    let charge = during(t, 42.8, 54.7, 1.2).max(during(t, 106.4, 114.6, 1.0));
    let (ha, hb) = (ja.hands[1], jb.hands[1]);
    let clash = during(t, 51.45, 54.9, 0.1).max(during(t, 110.95, 115.0, 0.1));
    let mid = (ha + hb) * 0.5;
    s.put(5, (lerp(ha + v2(0.035, 0.01), mid, clash), 0.036 + 0.010 * (time * 17.0).sin().abs() + 0.10 * clash * ss(51.5, 54.6, t), charge));
    s.put(6, (lerp(hb - v2(0.030, 0.0), mid, clash), clash, if t > 90.0 { ss(111.0, 114.2, t) } else { ss(51.5, 54.6, t) }));
    // The fireball: breathed out, and swallowing half the valley.
    let fire = during(t, 33.9, 37.3, 0.5);
    let mouth = jb.head - v2(0.05, 0.02);
    s.put(7, (lerp(mouth, v2(-0.34, -0.12), ss(33.9, 35.4, t)), 0.02 + 0.27 * ss(34.0, 35.8, t), fire));

    // Copies of himself, in clouds of smoke.
    let clones = during(t, 24.2, 30.9, 0.05) > 0.0;
    for i in 0..3 {
        let n = i as f32;
        let u = t - 24.2 - 0.25 * n;
        let mut c = a;
        let x = [0.56, -0.62, 0.06][i] * if wide && i < 2 { 1.35 } else { 1.0 };
        let hit = 27.2 + 1.1 * n;
        c.face = if x > b.at.x { -1.0 } else { 1.0 };
        c.at = lerp(v2(x, G), v2(b.at.x - c.face * 0.27, G), ss(hit - 0.8, hit, t));
        c.at.y += if i == 2 { 0.50 * ss(0.0, 1.0, u) * (1.0 - ss(hit - 0.6, hit, t)) } else { 0.0 };
        c.pose = guard(t + n).mix(if t > hit - 0.8 { [punch, kick, axe][i](t) } else { run(t + n) }, ss(hit - 1.6, hit - 0.8, t));
        let gone = hit + 0.25;
        let seen = on(clones && u > 0.0 && t < gone);
        c.put(s, 36 + i * 11, seen, 0.0);
        let puff = if t > gone { t - gone } else { u };
        s.put(8 + i, (if t > gone { v2(b.at.x - c.face * 0.27, G + 0.2) } else { v2(x, G + 0.22 + if i == 2 { 0.5 * ss(0.0, 1.0, u) } else { 0.0 }) }, if clones || t < 32.0 { puff } else { 9.0 }, 0.0));
    }
    let now: Vec<_> = BLOWS.iter().filter(|b| t >= b.0 && t < b.0 + 0.55).collect();
    for i in 0..2 {
        s.put(11 + i, now.get(i).map_or(v4(0.0, 0.0, 9.0, 0.3), |b| v4(b.1, b.2, t - b.0, 0.22 + 9.0 * b.3)));
    }
    // A black ball grows before the fox's mouth, flies, and is cut in two.
    let fly_ = ss(72.5, 73.15, t);
    let ball = lerp(v2(s.k[3][0] + 0.40, 0.10), v2(s.k[4][0] - 0.16, 0.06), fly_);
    s.put(13, (during(t, 57.8, 62.6, 0.8), ball.x, ball.y, 0.085 * ss(69.2, 72.0, t) * on(t < 73.25) * (1.0 + 0.05 * (time * 23.0).sin())));

    // Throwing stars in the air; water thrown up where they strike; leaves at the end.
    let mut bits = vec![];
    for i in 0..18 {
        let n = i as f32;
        let u = (t - 21.5 - n * 0.14) / 0.75;
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let (p, q) = (ja.hands[0], jb.hands[0]);
        let o = lerp(p, q, if side > 0.0 { u } else { 1.0 - u }) + v2(0.0, side * 0.05 + 0.04 * (n * 1.7).sin() + 0.07 * (u * PI).sin());
        bits.push((o, 0.04, (o, 0.021, n + 0.25).into()));
    }
    for (from, x, much) in [(13.9, -0.20, 1.0f32), (13.9, 0.22, 1.0), (20.5, 0.1, 0.8), (30.5, -0.46, 1.0), (37.4, -0.5, 0.9), (51.5, 0.0, 1.5), (55.9, -0.6, 1.2), (55.9, 0.6, 1.2), (73.0, 0.0, 1.8), (77.2, 0.0, 1.8), (80.6, 0.0, 1.8), (88.0, 0.0, 1.3), (111.0, 0.0, 2.0)] {
        let u = t - from;
        if !(0.0..1.4).contains(&u) {
            continue;
        }
        for i in 0..14 {
            let r = h22(v2(i as f32, from));
            let v = v2((r.x - 0.5) * 1.3, 0.5 + 0.75 * r.y) * much.min(1.5);
            let o = v2(x + (r.x - 0.5) * 0.1, G) + v * u + v2(0.0, -1.25 * u * u);
            if o.y > G - 0.04 {
                bits.push((o, 0.03, (o, 0.006 + 0.008 * r.y, 40.0 + 0.25).into()));
            }
        }
    }
    if t > 133.0 {
        for i in 0..if wide { 46 } else { 20 } {
            let n = i as f32;
            let q = t * (0.055 + 0.03 * h11(n)) + h11(n * 2.1);
            let (l, id) = (frac(q), q.floor() * 50.0 + n);
            let far = if wide { 3.4 } else { 1.2 };
            let o = v2(lerp(-far, far, h11(id)) - 0.5 * l + 0.05 * (l * 20.0 + n).sin(), 0.56 - 1.0 * l);
            bits.push((o, 0.035, (o, 0.013 + 0.008 * h11(n + 5.0), 80.0 + (n * 3.0) % 19.0 + 0.5).into()));
        }
    }
    s.sort(69, 85, 170, &bits);
}
