//! Goku against Saitama: who does what, from the desert up to the Moon and down to the noodle stall.

use super::figures::*;
use super::*;
use std::f32::consts::{PI, TAU};

const VIEW: [V4; 40] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(1.2, -0.20, -0.06, 0.45),
    v4(4.5, 0.10, -0.06, 0.55),
    v4(7.2, 0.42, -0.02, 1.25),
    v4(9.6, 0.0, -0.05, 0.60),
    v4(10.6, 0.05, -0.08, 0.85),
    v4(17.5, 0.18, -0.06, 0.95),
    v4(19.4, 0.0, -0.05, 0.55),
    v4(22.4, 0.14, -0.04, 0.75),
    v4(24.6, -0.22, 0.0, 0.85),
    v4(29.0, -0.30, 0.02, 1.25),
    v4(32.0, 0.0, 0.0, 0.0),
    v4(36.6, 0.0, 0.0, 0.05),
    v4(39.5, -0.02, 0.0, 0.10),
    v4(43.4, 0.02, -0.03, 0.40),
    v4(45.6, 0.20, -0.04, 1.05),
    v4(47.0, 0.0, 0.0, 0.30),
    v4(51.0, 0.0, -0.05, 0.65),
    v4(54.0, 0.0, 0.0, 0.95),
    v4(58.5, 0.0, 0.0, 0.25),
    v4(62.0, 0.0, 0.0, 0.0),
    v4(70.0, 0.0, 0.0, 0.05),
    v4(72.0, -0.15, 0.0, 0.50),
    v4(76.0, 0.0, 0.0, 0.15),
    v4(83.0, 0.0, 0.0, 0.0),
    v4(87.5, 0.02, -0.10, 0.85),
    v4(93.0, 0.05, -0.08, 1.05),
    v4(97.0, 0.05, -0.02, 0.30),
    v4(101.5, 0.0, 0.0, 0.0),
    v4(104.0, 0.0, -0.02, 0.20),
    v4(109.0, 0.0, 0.04, 0.25),
    v4(113.0, 0.0, 0.0, 0.0),
    v4(119.0, 0.0, -0.08, 0.40),
    v4(124.5, 0.0, -0.05, 0.80),
    v4(127.0, 0.0, -0.04, 1.10),
    v4(129.5, 0.0, 0.0, 0.0),
    v4(133.0, 0.0, -0.02, 0.0),
    v4(137.0, 0.02, -0.06, 0.65),
    v4(144.0, 0.0, -0.05, 0.45),
    v4(151.0, 0.0, 0.0, 0.0),
];

// Where the ground is for somebody standing on it.
const G: f32 = -0.40;
const SIZE: f32 = 0.60;

const GOKU: &[Key] = &[
    (0.0, stand, -0.42, G, 1.0, 0.0),
    (3.6, hips, -0.42, G, 1.0, 0.5),
    (6.0, guard, -0.42, G, 1.0, 0.35),
    (8.4, crouch, -0.42, G, 1.0, 0.35),
    (10.0, dash, 0.02, G, 1.0, 0.22),
    (10.3, flurry, 0.06, G, 1.0, 0.16),
    (12.6, kick, 0.06, G, 1.0, 0.14),
    (13.1, straight, 0.10, G, 1.0, 0.14),
    (13.5, flurry, 0.12, G, 1.0, 0.16),
    (15.2, low_kick, 0.14, G, 1.0, 0.16),
    (15.8, uppercut, 0.18, G, 1.0, 0.16),
    (16.5, jump, 0.20, G + 0.34, 1.0, 0.35),
    (17.1, axe, 0.26, G + 0.20, 1.0, 0.16),
    (17.5, guard, 0.24, G, 1.0, 0.18),
    (18.3, windup, 0.22, G, 1.0, 0.25),
    (18.9, straight, 0.30, G, 1.0, 0.10),
    (20.2, stand, 0.26, G, 1.0, 0.4),
    (21.6, stand, 0.20, G, -1.0, 0.3),
    (22.9, guard, -0.10, G, 1.0, 0.30),
    (24.6, gather, -0.30, G, 1.0, 0.35),
    (31.2, guard, -0.30, G, 1.0, 0.25),
    (32.0, dash, 0.0, G, 1.0, 0.15),
    (36.6, hover, -0.50, G + 0.20, 1.0, 0.30),
    (37.4, flurry, -0.50, G + 0.20, 1.0, 0.25),
    (42.6, hover, -0.46, G + 0.18, 1.0, 0.40),
    (44.0, dash, 0.02, G, 1.0, 0.30),
    (44.4, straight, 0.10, G, 1.0, 0.14),
    (45.9, struck, 0.06, G, 1.0, 0.10),
    (46.35, flung, -0.20, G + 0.16, 1.0, 0.10),
    (50.0, lie, -0.10, G, 1.0, 0.0),
    (52.0, kneel, -0.08, G, 1.0, 0.7),
    (53.6, gather, -0.06, G, 1.0, 0.45),
    (58.2, crouch, -0.06, G, 1.0, 0.30),
    (59.0, fly, -0.10, G + 0.50, 1.0, 0.45),
    (62.0, hover, -0.55, -0.26, 1.0, 0.6),
    (70.6, hover, -0.72, -0.24, 1.0, 0.4),
    (71.2, cup, -0.72, -0.24, 1.0, 0.45),
    (75.0, push, -0.66, -0.24, 1.0, 0.10),
    (82.0, hover, -0.60, -0.24, 1.0, 0.5),
    (103.0, stand, 0.0, G, 1.0, 0.0),
    (104.2, raise, 0.0, G, 1.0, 0.6),
    (112.0, push, 0.0, G, 1.0, 0.25),
    (114.6, block, -0.16, G, 1.0, 0.25),
    (117.0, kneel, -0.34, G, 1.0, 0.0),
    (120.4, stand, -0.36, G, 1.0, 0.8),
    (122.2, guard, -0.34, G, 1.0, 0.5),
    (124.6, windup, -0.32, G, 1.0, 0.6),
    (126.6, straight, -0.285, G, 1.0, 0.16),
    (131.0, stand, -0.20, G, 1.0, 1.0),
    (133.5, sitting, -0.20, G + 0.095, 1.0, 0.0),
    (143.4, stand, -0.24, G, 1.0, 0.7),
    (144.6, fist_bump, -0.185, G, 1.0, 0.35),
    (146.4, raise, -0.24, G, 1.0, 0.4),
    (147.3, fly, -0.24, G + 1.6, 1.0, 0.7),
];
const SAITAMA: &[Key] = &[
    (0.0, walk, 1.40, G, -1.0, 0.0),
    (0.1, walk, 0.44, G, -1.0, 4.2),
    (4.3, stand, 0.44, G, -1.0, 0.3),
    (7.0, yawn, 0.44, G, -1.0, 0.5),
    (9.0, scratch, 0.44, G, -1.0, 0.4),
    (10.3, hips, 0.40, G, -1.0, 0.2),
    (11.6, scratch, 0.42, G, -1.0, 0.25),
    (13.2, stand, 0.45, G, -1.0, 0.18),
    (14.8, yawn, 0.48, G, -1.0, 0.25),
    (15.8, folded, 0.50, G, -1.0, 0.22),
    (17.1, stand, 0.56, G, -1.0, 0.16),
    (18.94, stand, -0.10, G, 1.0, 0.0),
    (20.6, point, -0.10, G, 1.0, 0.35),
    (22.0, shrug, 0.10, G, -1.0, 0.0),
    (22.6, stand, 0.30, G, -1.0, 0.6),
    (25.2, folded, 0.40, G, -1.0, 0.4),
    (30.0, hips, 0.40, G, -1.0, 0.4),
    (32.0, guard, 0.30, G, -1.0, 0.2),
    (36.6, stand, 0.42, G, -1.0, 0.3),
    (37.6, flurry, 0.42, G, -1.0, 0.25),
    (42.8, stand, 0.42, G, -1.0, 0.4),
    (45.2, windup, 0.40, G, -1.0, 0.35),
    (45.85, straight, 0.36, G, -1.0, 0.08),
    (47.6, stand, 0.40, G, -1.0, 0.5),
    (51.0, wave, 0.62, G, -1.0, 0.4),
    (53.8, folded, 0.62, G, -1.0, 0.4),
    (58.9, crouch, 0.55, G, -1.0, 0.3),
    (59.6, jump, 0.50, G + 0.55, -1.0, 0.5),
    (62.0, hover, 0.55, -0.26, -1.0, 0.6),
    (70.6, hover, 0.66, -0.24, -1.0, 0.5),
    (75.2, block, 0.56, -0.24, -1.0, 0.15),
    (79.0, flung, 0.80, -0.14, -1.0, 0.4),
    (80.0, flung, 1.30, 0.70, -1.0, 2.4),
    (84.0, tuck, 0.0, 0.70, 1.0, 0.0),
    (84.1, tuck, 0.0, G, 1.0, 1.5),
    (85.6, crouch, 0.0, G, 1.0, 0.10),
    (87.4, stand, 0.0, G, 1.0, 0.7),
    (89.4, scratch, 0.0, G, -1.0, 0.4),
    (92.0, point, 0.0, G, 1.0, 0.5),
    (95.0, crouch, 0.0, G, 1.0, 0.5),
    (97.0, jump, 0.0, G + 0.20, 1.0, 0.18),
    (97.3, fly, 0.25, 1.4, 1.0, 1.4),
    (103.0, fly, 1.6, 1.5, -1.0, 0.0),
    (117.0, stand, 0.34, G, -1.0, 0.0),
    (118.6, shrug, 0.34, G, -1.0, 0.5),
    (120.8, stand, 0.34, G, -1.0, 0.5),
    (123.0, guard, 0.33, G, -1.0, 0.5),
    (124.8, windup, 0.32, G, -1.0, 0.6),
    (126.6, straight, 0.285, G, -1.0, 0.16),
    (131.0, stand, 0.20, G, -1.0, 1.0),
    (133.5, sitting, 0.22, G + 0.095, -1.0, 0.0),
    (143.2, stand, 0.24, G, -1.0, 0.7),
    (144.6, fist_bump, 0.185, G, -1.0, 0.35),
    (146.6, wave, 0.24, G, -1.0, 0.4),
    (148.2, walk, 0.24, G, 1.0, 0.3),
    (148.5, walk, 0.80, G, 1.0, 2.6),
];
/// Blows that land, and how hard: they flash, and the picture shakes.
const BLOWS: &[(f32, f32, f32, f32)] = &[
    (12.72, 0.34, 0.0, 0.006),
    (13.2, 0.36, -0.02, 0.006),
    (15.95, 0.30, 0.02, 0.006),
    (17.2, 0.46, -0.20, 0.012),
    (44.5, 0.32, -0.02, 0.012),
    (45.92, 0.14, 0.02, 0.045),
    (114.5, 0.05, 0.10, 0.06),
    (126.72, 0.0, 0.0, 0.07),
];

/// Where the n-th of the blows lands that nobody sees coming.
fn spot(n: f32, wide: bool) -> V2 {
    v2((h11(n + 3.0) * 2.0 - 1.0) * if wide { 1.7 } else { 0.50 }, -0.10 + 0.34 * h11(n + 11.0))
}

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // Which place: 0 the desert and the air above it, 1 the Moon, 2 the noodle stall at night.
    let place = if t < 83.0 { 0.0 } else if t < 103.0 { 1.0 } else if t < 133.5 { 0.0 } else { 2.0 };
    let high = ss(58.9, 62.0, t) * (1.0 - ss(102.9, 103.0, t)) + 1.9 * sq(sat((t - 79.5) / 3.5)) * on(t < 83.0);
    let (dusk, night) = (ss(103.0, 103.1, t) + ss(60.0, 80.0, t) * 0.4 * on(t < 83.0), ss(126.7, 129.0, t));
    let white = (ss(114.3, 114.42, t) * (1.0 - ss(114.45, 114.9, t))).max(ss(126.64, 126.72, t) * (1.0 - ss(126.74, 127.1, t)));
    let dark = ss(131.9, 133.4, t) * (1.0 - ss(133.5, 134.6, t)) + ss(102.5, 103.0, t) * (1.0 - ss(103.0, 103.6, t)) + 1.0 - ss(0.0, 0.9, t) + ss(149.0, 149.95, t);
    s.put(0, (t, place, high, white));

    // While he is flung through the rocks, the land races past.
    let race = ss(46.3, 46.6, t) * (1.0 - ss(48.4, 49.9, t));
    let gone = 7.5 * (sat((t - 46.3) / 3.6) - 0.5 * sq(sat((t - 46.3) / 3.6))) + if t > 103.0 { 2.6 } else { 0.0 };
    let quake = shake(BLOWS.iter().map(|b| (b.0, b.3)), t) + v2(n1(time * 31.0) - 0.5, n1(time * 27.0 + 9.0) - 0.5) * (0.010 * during(t, 25.5, 31.0, 1.0) + 0.010 * during(t, 54.0, 58.0, 0.6) + 0.014 * during(t, 75.0, 80.0, 0.3) + 0.014 * during(t, 108.0, 114.0, 1.0));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at + quake, near, dark));
    s.put(2, (dusk, night, gone, race));

    // Goku, and what strength does to him: golden, blue, silver.
    let mut g = play(GOKU, t, SIZE);
    let mut h = play(SAITAMA, t, SIZE);
    // For a few seconds they are too quick to be seen: only the blows are.
    let unseen = during(t, 32.3, 36.5, 0.12);
    if t > 59.0 && t < 82.0 {
        // They cross in the air again and again.
        let over = |from: f32, side: f32| side * (PI * sat((t - from) / 1.05)).cos();
        if (62.6..70.4).contains(&t) {
            let n = ((t - 62.6) / 1.3).floor();
            let side = if n as i32 % 2 == 0 { 1.0 } else { -1.0 };
            let x = over(62.6 + n * 1.3, side) * if wide { 1.25 } else { 0.72 };
            let y = 0.16 * (n * 2.3 + t * 0.7).sin();
            let on_way = during((t - 62.6) % 1.3, 0.0, 1.05, 0.2);
            g.at = v2(-x, -0.25 + y);
            h.at = v2(x, -0.25 - y * 0.4);
            g.pose = hover(t).mix(fly(t), on_way);
            h.pose = hover(t).mix(fly(t), on_way);
            (g.face, h.face) = (side, -side);
        }
    }
    if (46.35..50.0).contains(&t) {
        g.spin = -(t - 46.35) * 9.0 * (1.0 - ss(48.6, 49.9, t));
        g.at.y = G + 0.16 + 0.10 * ((t - 46.35) * 1.1).sin() - 0.20 * ss(48.9, 49.9, t);
        h.at.x += 2.0 * gone;
    }
    let mut flash = 1.0 - unseen;
    if (32.35..36.5).contains(&t) {
        // Only where a blow lands both can be seen, for as long as it takes to blink.
        let (n, u) = (((t - 32.35) / 0.26).floor(), (t - 32.35) % 0.26);
        let side = if h11(n + 21.0) > 0.5 { 1.0 } else { -1.0 };
        let o = spot(n, wide);
        g.at = o - v2(0.24 * side, 0.34);
        h.at = o + v2(0.22 * side, -0.34);
        (g.face, h.face) = (side, -side);
        g.pose = [punch, kick, uppercut, knee, straight, axe][(h11(n + 31.0) * 5.99) as usize](t);
        h.pose = [block, straight, block, kick, punch, block][(h11(n + 41.0) * 5.99) as usize](t);
        flash = 1.0 - ss(0.07, 0.15, u);
    }
    if (80.0..83.0).contains(&t) {
        h.spin = (t - 80.0) * 5.0;
    }
    if (84.1..85.6).contains(&t) {
        h.spin = (85.6 - t) * 6.0;
    }
    if (112.0..114.5).contains(&t) {
        // Head first out of the sky, through the ball of light.
        h.pose = fly(t);
        h.at = lerp(v2(0.75, 1.0), v2(0.05, 0.02), ((t - 112.6) / 1.9).max(0.0));
        (h.face, h.spin) = (-1.0, 1.15);
    }
    let form = ss(27.6, 28.3, t) * on(t < 50.0) + ss(55.0, 55.5, t) * on(t < 103.0);
    let hue = if t < 50.0 { 1.0 } else if t < 103.0 { 2.0 } else { 3.0 };
    let silver = ss(122.6, 123.6, t) * (1.0 - ss(128.6, 130.0, t));
    let power = form.max(silver) * if t < 50.0 { 1.0 - ss(48.0, 50.0, t) } else { 1.0 };
    let burn = (0.35 * ss(25.0, 27.0, t) * (1.0 - ss(27.6, 27.7, t)) + 0.65 * ss(27.6, 27.9, t) * (1.0 - ss(32.0, 33.0, t)) + 0.28 * during(t, 36.6, 46.0, 0.5)) + 0.75 * during(t, 54.8, 60.5, 0.6) + 0.30 * during(t, 60.0, 82.5, 0.6) + 0.45 * silver;
    s.put(3, (power, hue, burn, 0.0));
    let there = if place == 1.0 { 0.0 } else { flash };
    g.put(s, 14, there * on(!(18.9..19.05).contains(&t)), 0.0);
    h.put(s, 25, on(!(103.1..112.0).contains(&t)) * flash, 0.0);
    // His cape follows him.
    let (b, back) = (play(SAITAMA, t - 0.16, SIZE), h.joints());
    let drag = (h.at - b.at) * 1.6;
    let wind = v2(-0.05 * h.face - 0.06 * (1.0 + 0.5 * (time * 1.3).sin()) * on(place == 0.0), 0.0);
    let falls = back.neck + (v2(-h.face * 0.06, -0.30) + wind + v2(0.02 * (time * 2.9).sin(), 0.01 * (time * 3.7).sin())) * SIZE - v2(drag.x.clamp(-0.3, 0.3), drag.y.clamp(-0.3, 0.3)) * SIZE * 1.4;
    let serious = ss(74.8, 75.2, t) * (1.0 - ss(86.0, 87.0, t)) + ss(122.8, 123.4, t) * (1.0 - ss(129.0, 130.0, t)) + during(t, 112.0, 115.0, 0.1) + during(t, 45.4, 47.0, 0.1);
    s.put(4, (falls, serious, on(t < 5.6) + on((5.6..8.0).contains(&t)) * (1.0 - ss(5.6, 6.2, t)) + ss(147.0, 147.4, t)));

    // The great wave: it is gathered, thrown, and split by one who does not step aside.
    let gather_ = during(t, 72.0, 75.0, 0.4);
    let hand = (g.joints().hands[0] + g.joints().hands[1]) * 0.5;
    let wave = ss(75.02, 75.5, t) * (1.0 - ss(81.2, 82.0, t));
    let tip = lerp(hand, h.at + v2(-0.02, 0.27), ss(75.0, 75.45, t)) + v2(1.2, 0.9) * ss(79.0, 81.5, t);
    s.put(5, (hand + v2(0.02, 0.0), tip));
    s.put(6, (wave, gather_, 0.030 + 0.030 * ss(77.5, 79.5, t), 0.0));
    // A ball of everyone's strength.
    let ball = ss(104.6, 111.5, t) * (1.0 - ss(114.4, 114.6, t));
    s.put(7, (lerp(v2(0.0, 0.36), v2(0.12, 0.14), ss(112.0, 114.4, t)), 0.02 + 0.24 * ball, ball));

    // Blows: those of the story, and many that come from nowhere.
    let mut blows: Vec<V4> = BLOWS.iter().filter(|b| t >= b.0 && t < b.0 + 0.55).map(|b| v4(b.1, b.2, t - b.0, 0.10 + 2.4 * b.3)).collect();
    for i in 0..26 {
        let n = i as f32;
        let from = if i < 16 { 32.35 + n * 0.26 } else { 62.6 + 0.525 + (n - 16.0) * 1.3 };
        if t < from || t > from + 0.55 || from > 70.0 {
            continue;
        }
        let o = if i < 16 { spot(n, wide) } else { v2(0.0, 0.02 + 0.10 * (n * 2.3).sin()) };
        blows.push(v4(o.x, o.y, t - from, if i < 16 { 0.13 + 0.10 * h11(n) } else { 0.28 }));
    }
    for i in 0..6 {
        s.put(8 + i, blows.get(i).copied().unwrap_or(v4(0.0, 0.0, 9.0, 1.0)));
    }

    // Dust where feet and bodies come down; small rocks that rise when strength gathers; balls of light, slapped away.
    let mut dust = vec![];
    let puffs: &[(f32, f32, f32)] = &[(1.0, -0.42, 0.8), (10.15, -0.20, 1.0), (17.45, 0.24, 0.9), (27.7, -0.30, 1.9), (32.1, -0.2, 1.0), (45.95, 0.30, 1.2), (49.9, -0.15, 2.2), (55.1, -0.06, 2.0), (59.1, 0.2, 1.8), (85.62, 0.0, 1.5), (97.0, 0.0, 2.0), (114.7, 0.0, 3.0), (126.75, 0.0, 2.4)];
    for (at, x, much) in puffs {
        let u = t - at;
        if !(0.0..4.5).contains(&u) {
            continue;
        }
        let n = (6.0 + 4.0 * much) as i32;
        for i in 0..n {
            let r = h22(v2(i as f32, at * 3.1));
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let out = 1.0 - (-u * 2.2).exp();
            let o = v2(x + side * (0.03 + 0.34 * r.x * much) * out, G + 0.01 + (0.02 + 0.13 * r.y * much) * out - 0.02 * u);
            let size = (0.035 + 0.055 * r.y) * (0.4 + out) * (0.7 + 0.3 * much);
            dust.push((o, size, (o, size, i as f32 + 0.5 * ss(4.2, 1.2, u) * ss(0.0, 0.05, u)).into()));
        }
    }
    s.sort(50, 90, 76, &dust);
    let mut bits = vec![];
    for (from, to, x) in [(25.4, 31.6, -0.30), (54.0, 58.6, -0.06), (105.0, 113.5, 0.0), (123.0, 126.6, 0.0)] {
        if t < from || t > to + 0.8 {
            continue;
        }
        for i in 0..16 {
            let r = h22(v2(i as f32 + from, 7.7));
            let u = t - from - 1.6 * r.x;
            if u < 0.0 {
                continue;
            }
            let fall = (t - to).max(0.0);
            let far = if wide { 1.9 } else { 0.75 };
            let o = v2(x + (r.y * 2.0 - 1.0) * far, G + 0.02 + (0.05 + 0.05 * r.x) * u + 0.006 * (time * 9.0 + i as f32).sin() - 2.2 * fall * fall);
            bits.push((o, 0.03, (o, 0.007 + 0.013 * h11(i as f32 + 2.0), i as f32 + 0.25).into()));
        }
    }
    if (37.3..43.4).contains(&t) {
        // One after the other; each is struck off to somewhere else.
        for i in 0..30 {
            let n = i as f32;
            let u = (t - 37.5 - n * 0.17) / 0.52;
            if !(0.0..2.6).contains(&u) {
                continue;
            }
            let (from, hit) = (g.at + v2(0.17, 0.33), h.at + v2(-0.16, 0.30 + 0.10 * (n * 2.1).sin()));
            let off = V2::at(PI * (0.15 + 0.75 * h11(n + 4.0)));
            let o = if u < 1.0 { lerp(from, hit, u) + v2(0.0, 0.05 * (u * PI).sin() * (n * 1.7).sin()) } else { hit + off * ((u - 1.0) * 0.9) };
            bits.push((o, 0.09, (o, 0.020 * ss(0.0, 0.2, u) * ss(2.6, 2.2, u), 40.0 + 0.75).into()));
        }
    }
    if (105.0..112.0).contains(&t) {
        // From everywhere light comes to the ball.
        for i in 0..22 {
            let n = i as f32;
            let u = frac((t - 105.0) * (0.34 + 0.12 * h11(n)) + h11(n * 1.9));
            let a = TAU * h11(n + 6.0);
            let o = v2(0.0, 0.36) + v2(a.cos() * if wide { 2.3 } else { 1.0 }, a.sin() * 0.55) * sq(1.0 - u);
            bits.push((o, 0.07, (o, 0.010 * ss(0.0, 0.2, u), 40.0 + 0.5).into()));
        }
    }
    s.sort(66, 166, 90, &bits);
}
