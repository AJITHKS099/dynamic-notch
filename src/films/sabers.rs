//! Luke against Vader: the freezing chamber, the long fall, and the throne room, with a battle outside its window.

use super::figures::*;
use super::*;


const VIEW: [V4; 36] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(9.0, 0.0, 0.0, 0.0),
    v4(10.0, 0.0, 0.0, 0.15),
    v4(14.0, -0.30, -0.02, 0.85),
    v4(18.5, 0.34, 0.04, 1.00),
    v4(21.5, 0.0, 0.0, 0.25),
    v4(27.0, 0.0, -0.02, 0.50),
    v4(33.0, 0.08, 0.0, 0.70),
    v4(38.0, 0.0, 0.0, 0.25),
    v4(43.0, -0.12, -0.02, 0.60),
    v4(47.5, 0.0, 0.0, 0.10),
    v4(50.0, 0.0, 0.0, 0.05),
    v4(56.0, 0.0, 0.0, 0.30),
    v4(61.0, 0.0, 0.0, 0.0),
    v4(65.5, 0.0, 0.0, 0.0),
    v4(68.0, -0.05, 0.0, 0.35),
    v4(73.0, 0.28, 0.06, 1.05),
    v4(78.0, -0.38, 0.05, 1.05),
    v4(81.0, 0.0, 0.0, 0.15),
    v4(83.0, 0.0, 0.0, 0.0),
    v4(91.9, 0.0, 0.0, 0.0),
    v4(92.0, 0.0, 0.0, 0.0),
    v4(97.0, 0.10, -0.02, 0.45),
    v4(101.0, 0.0, 0.0, 0.20),
    v4(108.0, 0.0, 0.0, 0.50),
    v4(114.0, 0.15, -0.04, 0.80),
    v4(118.0, -0.05, 0.0, 0.30),
    v4(122.0, -0.28, 0.0, 0.75),
    v4(126.0, 0.0, 0.0, 0.15),
    v4(130.5, 0.20, 0.0, 0.35),
    v4(134.0, 0.0, 0.0, 0.0),
    v4(138.0, 0.0, 0.0, 0.0),
    v4(142.0, -0.10, -0.02, 0.55),
    v4(147.0, 0.0, 0.0, 0.05),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];
const G: f32 = -0.36;
const SIZE: f32 = 0.56;

const LUKE: &[Key] = &[
    (0.0, stand, -1.3, G, 1.0, 0.0),
    (10.2, walk, -1.1, G, 1.0, 0.0),
    (10.3, walk, -0.36, G, 1.0, 3.0),
    (13.4, stand, -0.36, G, 1.0, 0.3),
    (16.0, guard, -0.36, G, 1.0, 0.4),
    (22.0, dash, -0.18, G, 1.0, 0.4),
    (22.5, straight, -0.17, G, 1.0, 0.16),
    (23.3, raise, -0.18, G, 1.0, 0.2),
    (23.8, punch, -0.16, G, 1.0, 0.14),
    (24.8, block, -0.20, G, 1.0, 0.16),
    (25.8, low_kick, -0.18, G, 1.0, 0.2),
    (26.5, uppercut, -0.15, G, 1.0, 0.16),
    (27.5, windup, -0.20, G, 1.0, 0.25),
    (28.1, straight, -0.15, G, 1.0, 0.14),
    (29.2, block, -0.22, G, 1.0, 0.16),
    (30.4, doubled, -0.30, G, 1.0, 0.2),
    (31.6, guard, -0.28, G, 1.0, 0.4),
    (33.0, block, -0.18, G, 1.0, 0.25),
    (36.0, flung, -0.50, G + 0.08, 1.0, 0.35),
    (37.0, kneel, -0.46, G, 1.0, 0.5),
    (39.0, jump, -0.30, G + 0.42, 1.0, 0.45),
    (40.0, axe, -0.14, G + 0.10, 1.0, 0.35),
    (40.5, straight, -0.12, G, 1.0, 0.14),
    (41.6, flurry, -0.16, G, 1.0, 0.2),
    (44.0, guard, -0.22, G, 1.0, 0.3),
    (48.6, guard, -0.34, G, 1.0, 0.3),
    (50.6, block, -0.34, G, 1.0, 0.3),
    (52.0, straight, -0.34, G, 1.0, 0.16),
    (53.0, struck, -0.38, G, 1.0, 0.14),
    (54.0, punch, -0.36, G, 1.0, 0.2),
    (55.2, doubled, -0.42, G, 1.0, 0.16),
    (56.6, block, -0.40, G, 1.0, 0.25),
    (58.6, flung, -0.56, G + 0.14, 1.0, 0.3),
    (60.0, flung, -2.0, G + 0.22, 1.0, 2.2),
    (64.0, guard, -0.24, G, 1.0, 0.0),
    (66.0, block, -0.26, G, 1.0, 0.2),
    (67.2, straight, -0.24, G, 1.0, 0.16),
    (68.4, struck, -0.30, G, 1.0, 0.12),
    (69.4, kneel, -0.40, G, 1.0, 0.5),
    (76.0, stagger, -0.46, G, 1.0, 0.6),
    (79.0, yawn, -0.50, G, 1.0, 0.5),
    (81.0, lie, -0.62, G + 0.04, 1.0, 0.6),
    (82.9, hover, 0.0, 0.30, 1.0, 0.0),
    (92.0, folded, -0.36, G, 1.0, 0.0),
    (98.0, guard, -0.30, G, 1.0, 0.3),
    (99.0, dash, -0.16, G, 1.0, 0.3),
    (99.4, straight, -0.16, G, 1.0, 0.14),
    (100.2, block, -0.18, G, 1.0, 0.16),
    (101.2, kick, -0.16, G, 1.0, 0.16),
    (102.2, raise, -0.20, G, 1.0, 0.25),
    (102.8, punch, -0.15, G, 1.0, 0.14),
    (104.0, guard, -0.34, G, 1.0, 0.4),
    (106.2, hips, -0.40, G, 1.0, 0.4),
    (108.6, windup, -0.22, G, 1.0, 0.3),
    (109.2, straight, -0.10, G, 1.0, 0.12),
    (109.8, raise, -0.06, G, 1.0, 0.16),
    (110.2, punch, -0.02, G, 1.0, 0.12),
    (110.8, raise, 0.02, G, 1.0, 0.16),
    (111.2, straight, 0.05, G, 1.0, 0.12),
    (111.8, raise, 0.08, G, 1.0, 0.16),
    (112.2, punch, 0.10, G, 1.0, 0.12),
    (114.6, stand, 0.04, G, 1.0, 0.5),
    (117.0, palm, -0.05, G, 1.0, 0.3),
    (118.6, stand, -0.20, G, 1.0, 0.6),
    (120.0, flung, -0.40, G + 0.02, 1.0, 0.25),
    (121.0, lie, -0.30, G, 1.0, 0.3),
    (129.6, kneel, -0.26, G, 1.0, 0.7),
    (132.0, stand, -0.20, G, 1.0, 0.6),
    (136.0, stand, -0.52, G, 1.0, 0.0),
    (146.0, wave, -0.52, G, 1.0, 0.5),
];
const VADER: &[Key] = &[
    (0.0, stand, 0.42, G + 0.06, -1.0, 0.0),
    (10.0, hips, 0.42, G + 0.06, -1.0, 0.0),
    (16.6, palm, 0.42, G + 0.06, -1.0, 0.4),
    (21.0, walk, 0.30, G + 0.03, -1.0, 0.5),
    (21.8, guard, 0.18, G, -1.0, 0.6),
    (22.6, palm, 0.18, G, -1.0, 0.14),
    (23.8, block, 0.18, G, -1.0, 0.14),
    (24.7, straight, 0.15, G, -1.0, 0.16),
    (25.8, block, 0.18, G, -1.0, 0.16),
    (26.5, palm, 0.20, G, -1.0, 0.16),
    (28.1, block, 0.18, G, -1.0, 0.14),
    (29.1, raise, 0.14, G, -1.0, 0.25),
    (30.3, straight, 0.06, G, -1.0, 0.14),
    (31.6, stand, 0.14, G, -1.0, 0.4),
    (33.0, punch, 0.10, G, -1.0, 0.2),
    (35.6, push, 0.02, G, -1.0, 0.2),
    (37.4, stand, 0.16, G, -1.0, 0.5),
    (39.4, block, 0.16, G, -1.0, 0.3),
    (41.6, flurry, 0.17, G, -1.0, 0.2),
    (44.0, struck, 0.28, G, -1.0, 0.2),
    (46.0, flung, 0.66, G - 0.05, -1.0, 0.5),
    (48.5, stand, 0.44, G, -1.0, 0.0),
    (49.6, palm, 0.44, G, -1.0, 0.4),
    (51.4, raise, 0.44, G, -1.0, 0.3),
    (54.0, palm, 0.44, G, -1.0, 0.3),
    (56.6, push, 0.44, G, -1.0, 0.3),
    (60.0, stand, 0.44, G, -1.0, 0.6),
    (64.0, walk, 0.40, G, -1.0, 0.0),
    (64.1, walk, 0.16, G, -1.0, 1.6),
    (65.8, straight, 0.10, G, -1.0, 0.16),
    (67.2, block, 0.12, G, -1.0, 0.14),
    (68.2, punch, 0.02, G, -1.0, 0.14),
    (70.0, stand, 0.10, G, -1.0, 0.4),
    (72.6, palm, 0.10, G, -1.0, 0.7),
    (80.6, palm, 0.04, G, -1.0, 0.6),
    (92.0, folded, 0.30, G, -1.0, 0.0),
    (98.2, guard, 0.22, G, -1.0, 0.3),
    (99.4, block, 0.18, G, -1.0, 0.14),
    (100.2, straight, 0.14, G, -1.0, 0.16),
    (101.2, struck, 0.28, G, -1.0, 0.16),
    (102.4, block, 0.20, G, -1.0, 0.2),
    (104.4, stand, 0.30, G, -1.0, 0.5),
    (106.0, point, 0.30, G, -1.0, 0.4),
    (108.8, block, 0.24, G, -1.0, 0.2),
    (110.0, doubled, 0.30, G, -1.0, 0.3),
    (111.0, block, 0.34, G, -1.0, 0.2),
    (112.25, struck, 0.40, G, -1.0, 0.12),
    (113.2, kneel, 0.42, G, -1.0, 0.4),
    (123.6, stand, 0.40, G, -1.0, 1.0),
    (125.6, raise, 0.44, G, 1.0, 0.5),
    (128.6, push, 0.50, G, 1.0, 0.25),
    (130.4, kneel, 0.36, G, -1.0, 0.7),
    (136.0, stand, 0.48, G, -1.0, 0.0),
];
/// Blades that meet, and how hard.
const CLASHES: [(f32, f32, f32); 30] = [
    (22.62, 0.0, 0.10),
    (23.9, 0.02, 0.16),
    (24.8, -0.03, 0.02),
    (25.9, 0.0, -0.10),
    (26.6, 0.03, 0.14),
    (28.2, 0.01, 0.06),
    (29.3, 0.0, 0.16),
    (30.4, -0.08, 0.0),
    (33.1, -0.03, 0.10),
    (34.0, -0.03, 0.10),
    (40.55, 0.02, 0.14),
    (41.8, 0.0, 0.06),
    (42.25, 0.02, 0.12),
    (42.7, 0.0, 0.0),
    (43.2, 0.02, 0.10),
    (52.05, -0.18, 0.06),
    (54.05, -0.2, 0.02),
    (65.9, -0.06, 0.06),
    (67.3, -0.05, 0.04),
    (68.3, -0.12, 0.0),
    (99.5, 0.0, 0.10),
    (100.3, -0.02, 0.04),
    (102.85, 0.02, 0.10),
    (109.25, 0.06, 0.08),
    (110.25, 0.14, 0.04),
    (111.25, 0.20, 0.08),
    (112.3, 0.26, 0.02),
    (121.0, -0.3, -0.2),
    (128.9, 0.6, -0.1),
    (45.9, 0.4, 0.0),
];

/// Where a blade points: along the lower arm, lifted more the higher the hand is, and swung in every blow.
fn blade(j: &Joints, at: f32, size: f32, side: f32, lift: f32) -> (V2, V2) {
    let (h, e) = (j.hands[0], j.elbows[0]);
    let d = (h - e).unit().turn(side * (lift + at));
    (h + d * (0.02 * size), h + d * (0.56 * size))
}

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 over the clouds, 1 the freezing chamber, 2 a corridor with a window, 3 the bridge over the shaft, 4 the fall,
    // 5 the throne room, 6 the wood at night.
    let place = [9.6, 48.0, 63.4, 82.6, 91.6, 135.4].iter().filter(|x| t >= **x).count();
    let cuts = [9.6, 48.0, 63.4, 82.6, 91.6, 135.4].iter().map(|c| during(t, c - 0.45, c + 0.45, 0.44)).fold(0.0, f32::max);
    let dark = 1.0 - ss(0.0, 1.0, t) + ss(148.9, 149.95, t) + cuts;
    s.put(0, (t, place as f32, 0.0, 0.0));
    let shaking = shake(CLASHES.iter().map(|c| (c.0, 0.006)), t) + v2(n1(time * 31.0) - 0.5, n1(time * 27.0 + 9.0) - 0.5) * (0.010 * during(t, 58.0, 61.5, 0.4) + 0.012 * during(t, 120.0, 128.0, 0.5) + 0.022 * during(t, 129.0, 131.0, 0.3));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at + shaking, near, dark));
    let (mut l, v) = (play(LUKE, t, SIZE), play(VADER, t, SIZE * 1.13));
    let there = matches!(place, 1 | 2 | 3 | 5);
    if (58.6..63.0).contains(&t) {
        l.spin = -(t - 58.6) * 4.0;
    }
    if place == 4 {
        // He falls, turning slowly, until he hangs from a vane under the city.
        let u = t - 82.6;
        l.at = v2(0.06 * (u * 1.7).sin(), lerp(0.55, -0.20, ss(0.0, 2.0, u)) - 0.05 * u);
        l.spin = u * 1.6;
        l.size = 0.34;
        l.pose = flung(t).mix(jump(t), 0.5 + 0.5 * (u * 1.3).sin());
        if t > 87.2 {
            l.at = v2(0.0, -0.30 + 0.01 * (t * 1.9).sin());
            l.spin = 0.10 * (t * 1.9).sin();
            l.pose = raise(t);
            l.pose.feet = [v2(0.05 + 0.04 * (t * 1.9).sin(), -0.40), v2(-0.05 + 0.04 * (t * 1.9).sin(), -0.41)];
        }
    }
    let jl = l.put(s, 14, on(there || place == 4 || place == 6 && t < 149.0), 0.0);
    let jv = v.put(s, 25, if there { 1.0 } else if place == 6 { 0.45 * ss(141.5, 143.5, t) } else { 0.0 }, 0.0);
    // Their blades: they hum out of the hilt, and swing through an arc with every blow.
    let (ll, lv) = (ss(15.2, 15.7, t) * on(t < 68.35) + ss(97.4, 97.9, t) * (1.0 - ss(117.8, 118.1, t)), ss(17.4, 17.9, t) * (1.0 - ss(70.4, 70.8, t)) + ss(97.8, 98.3, t) * on(t < 112.3));
    let swing = |t: f32, k: f32| {
        let near = CLASHES.iter().map(|c| t - c.0).filter(|u| *u > -0.35 && *u < 0.3).fold(9.0f32, |a, u| if u.abs() < a.abs() { u } else { a });
        if near < 9.0 { k * (0.9 * ss(-0.35, -0.08, near) * ss(0.02, -0.06, near) - 0.75 * ss(-0.05, 0.05, near) * ss(0.3, 0.1, near)) } else { 0.0 }
    };
    let idle = 0.10 * (time * 1.7).sin();
    let (la, lb) = blade(&jl, swing(t, 1.0) + idle, SIZE, if l.face < 0.0 { -1.0 } else { 1.0 }, 0.75);
    let (va, vb) = blade(&jv, swing(t, 1.0) - idle, SIZE * 1.05, if v.face < 0.0 { -1.0 } else { 1.0 }, 0.65);
    s.put(2, (la, lerp(la, lb, ll)));
    s.put(3, (va, lerp(va, vb, lv)));
    s.put(4, (ll, lv, on(t > 90.0), 0.0));
    let hit = CLASHES.iter().filter(|c| t >= c.0 && t < c.0 + 0.5).next_back();
    // Where the blades touch is between their middles.
    let touch = ((la + lb) * 0.5 + (va + vb) * 0.5) * 0.5;
    s.put(5, hit.map_or(v4(0.0, 0.0, 9.0, 1.0), |c| if t < 120.0 && c.0 != 45.9 { v4(touch.x, touch.y, t - c.0, 0.20) } else { v4(c.1, c.2, t - c.0, 0.45) }));
    // His cape.
    let back = play(VADER, t - 0.18, SIZE * 1.13);
    let drag = v.at - back.at;
    let fall = jv.neck + v2(-v.face * 0.10 + 0.02 * (time * 1.3).sin(), -0.66) * v.size - v2(drag.x * 1.5, drag.y * 1.2);
    s.put(6, (fall, 0.0, 0.0));

    match place {
        0 => {
            // A fighter dives to the city in the clouds; behind it, pursuers.
            let u = t / 9.6;
            let far = if wide { 2.2 } else { 1.0 };
            s.put(7, (lerp(-1.05 * far, 0.26, ss(-0.18, 0.95, u)), 0.20 - 0.17 * ss(0.3, 1.0, u) + 0.05 * (t * 1.9).sin(), lerp(0.30, 0.055, ss(0.30, 1.0, u)), 0.45 * (t * 1.1).sin()));
            s.put(8, (lerp(-1.5 * far, 0.06, ss(0.0, 1.15, u)), 0.22 - 0.10 * u + 0.05 * (t * 1.4 + 2.0).sin(), lerp(0.20, 0.06, u), frac(t * 1.7)));
        }
        1 => s.put(7, (ss(10.0, 13.0, t), during(t, 35.5, 40.0, 0.5), ss(33.5, 35.0, t) * (1.0 - ss(38.0, 40.0, t)), on(t > 45.8))),
        // Whatever is not screwed down flies at him; then the window gives way.
        2 => s.put(7, (ss(58.3, 58.5, t), ss(58.4, 61.0, t), 0.0, 0.0)),
        3 => s.put(7, (ss(68.4, 68.5, t) * (1.0 - ss(68.6, 70.0, t)), ss(72.5, 73.5, t) * (1.0 - ss(79.5, 80.5, t)), 0.0, 0.0)),
        4 => s.put(7, (t - 82.6, ss(86.4, 87.0, t), lerp(1.9, 0.36, ss(87.0, 90.2, t)), 0.16 - 0.32 * ss(87.0, 90.2, t))),
        // The old man on the throne, his lightning, and how he falls.
        5 => {
            let gone = ss(128.8, 130.0, t);
            s.put(7, (lerp(if t > 125.4 { 0.60 } else { 0.66 }, 0.95, gone), G + 0.10 + 0.42 * ss(125.6, 126.4, t) * on(t > 125.0) - 1.3 * gone * gone, during(t, 120.0, 128.9, 0.15), on(t < 130.0)));
            s.put(8, (during(t, 125.8, 128.9, 0.2), ss(129.4, 129.7, t) * (1.0 - ss(129.8, 132.5, t)), (t - 91.6) / 44.0, 0.0));
        }
        _ => s.put(7, (ss(135.6, 138.0, t), during(t, 141.0, 149.0, 1.2), 0.0, 0.0)),
    }
    // Things in the air.
    let mut bits = vec![];
    if (50.4..59.0).contains(&t) {
        for i in 0..13 {
            let n = i as f32;
            let u = (t - 50.5 - n * 0.62) / 0.75;
            if !(0.0..1.9).contains(&u) {
                continue;
            }
            let from = v2(lerp(0.1, 0.9, h11(n + 2.0)), 0.40 * h11(n + 5.0) + 0.1);
            let hit = v2(-0.28, -0.05 + 0.20 * h11(n + 8.0));
            let o = if u < 1.0 { lerp(from, hit, u * u) } else { hit + v2(-0.5 - 0.3 * h11(n), 0.25) * (u - 1.0) + v2(0.0, -0.9 * sq(u - 1.0)) };
            bits.push((o, 0.09, (o, 0.030 + 0.030 * h11(n + 3.0), n).into()));
        }
    }
    if (58.4..62.5).contains(&t) {
        for i in 0..34 {
            let n = i as f32;
            let r = h22(v2(n, 58.0));
            let u = t - 58.4 - 0.25 * r.x;
            if u < 0.0 {
                continue;
            }
            let o = v2(-0.30, 0.05) + v2((r.x - 0.5) * 0.7, (r.y - 0.5) * 0.7) + v2(-0.9 - 1.2 * r.y, 0.35 * (r.x - 0.3)) * u;
            bits.push((o, 0.05, (o, 0.010 + 0.018 * h11(n + 3.0), 30.0 + n * 0.3).into()));
        }
    }
    if place == 6 {
        // Sparks over the fire, and fireflies under the trees.
        for i in 0..26 {
            let n = i as f32;
            let q = t * (0.22 + 0.2 * h11(n)) + h11(n * 3.1);
            let (l, id) = (frac(q), q.floor() * 30.0 + n);
            let o = v2(0.0 + (h11(id) - 0.5) * 0.24 + 0.10 * (l * 7.0 + n).sin() * l, -0.28 + 0.75 * l);
            bits.push((o, 0.04, (o, 0.006 * (1.0 - l), 60.0).into()));
        }
    }
    s.sort(40, 60, 150, &bits);
}
