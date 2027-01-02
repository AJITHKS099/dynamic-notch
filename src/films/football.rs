//! Ronaldo against Messi: one night in a full stadium, from the tunnel to the last whistle, and a game of chess after it.

use super::figures::*;
use super::*;
use std::f32::consts::{PI, TAU};

const VIEW: [V4; 43] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(7.0, 0.0, 0.0, 0.0),
    v4(8.0, 0.0, -0.02, 0.10),
    v4(11.0, 0.0, -0.06, 0.80),
    v4(14.0, 0.0, -0.04, 0.35),
    v4(20.0, 0.0, -0.06, 0.45),
    v4(27.0, 0.05, -0.08, 0.60),
    v4(31.0, 0.20, -0.05, 0.30),
    v4(33.5, 0.0, -0.04, 0.40),
    v4(36.0, 0.10, -0.02, 0.55),
    v4(39.5, -0.05, -0.05, 0.35),
    v4(45.0, 0.0, -0.05, 0.45),
    v4(49.0, 0.10, 0.06, 0.55),
    v4(51.0, 0.05, 0.0, 0.25),
    v4(53.4, 0.0, 0.04, 0.35),
    v4(54.3, 0.02, -0.07, 0.55),
    v4(57.0, 0.02, -0.06, 0.85),
    v4(58.2, -0.10, -0.05, 0.45),
    v4(61.0, -0.15, -0.04, 0.55),
    v4(64.0, -0.25, -0.05, 0.85),
    v4(68.0, 0.10, 0.0, 0.15),
    v4(73.0, 0.0, -0.04, 0.45),
    v4(77.0, -0.25, -0.05, 0.85),
    v4(81.0, 0.10, 0.0, 0.15),
    v4(86.0, 0.0, -0.04, 0.40),
    v4(89.4, 0.05, 0.06, 0.55),
    v4(91.0, 0.05, 0.08, 1.10),
    v4(94.0, 0.10, 0.04, 0.80),
    v4(97.0, 0.0, -0.02, 0.20),
    v4(104.0, -0.15, -0.05, 0.50),
    v4(108.0, 0.20, -0.02, 0.35),
    v4(114.0, -0.15, -0.05, 0.50),
    v4(118.5, 0.20, -0.02, 0.35),
    v4(123.0, 0.0, -0.04, 0.30),
    v4(127.0, 0.0, -0.04, 0.75),
    v4(131.0, 0.0, 0.0, 0.05),
    v4(134.9, 0.0, 0.0, 0.0),
    v4(135.0, 0.0, -0.06, 0.55),
    v4(139.0, 0.0, -0.10, 1.10),
    v4(144.0, 0.0, -0.08, 0.80),
    v4(148.0, 0.0, 0.0, 0.10),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];
const G: f32 = -0.37;
const S7: f32 = 0.58;
const S10: f32 = 0.52;

const SEVEN: &[Key] = &[
    (0.0, stand, -0.20, G, 1.0, 0.0),
    (8.0, walk, -0.16, G, 1.0, 0.0),
    (11.0, stand, -0.16, G, 1.0, 0.4),
    (12.4, fist_bump, -0.19, G, 1.0, 0.4),
    (14.0, stand, -1.9, G, 1.0, 0.0),
    (33.0, run, -1.5, G, 1.0, 0.0),
    (33.1, run, -0.35, G, 1.0, 2.3),
    (35.4, shuffle, -0.35, G, 1.0, 0.2),
    (35.6, shuffle, 0.10, G, 1.0, 3.2),
    (38.9, run, 0.10, G, 1.0, 0.15),
    (39.0, run, 0.30, G, 1.0, 3.2),
    (42.3, run, 2.3, G, 1.0, 1.3),
    (44.0, run, -1.3, G, 1.0, 0.0),
    (44.1, run, 0.02, G, 1.0, 3.6),
    (47.7, crouch, 0.04, G, 1.0, 0.2),
    (48.0, rise, 0.12, G + 0.26, 1.0, 0.45),
    (49.3, header, 0.14, G + 0.27, 1.0, 0.14),
    (50.0, tuck, 0.20, G, 1.0, 0.5),
    (51.0, run, -0.6, G, 1.0, 0.0),
    (51.1, run, -0.05, G, 1.0, 1.6),
    (52.9, jump, 0.0, G + 0.20, 1.0, 0.35),
    (53.5, jump, 0.02, G + 0.20, -1.0, 0.3),
    (54.0, siu, 0.02, G, -1.0, 0.18),
    (58.0, stand, -2.5, G, 1.0, 0.0),
    (72.0, hips, -0.46, G, 1.0, 0.0),
    (72.4, free_kick, -0.46, G, 1.0, 0.5),
    (77.4, run, -0.30, G, 1.0, 1.0),
    (78.4, kick, -0.28, G, 1.0, 0.12),
    (79.4, stand, -0.26, G, 1.0, 0.5),
    (82.4, cheer, -0.24, G, 1.0, 0.3),
    (84.5, run, -0.75, G, 1.0, 0.0),
    (84.6, run, -0.05, G, 1.0, 4.0),
    (88.7, crouch, 0.0, G, -1.0, 0.25),
    (89.2, bicycle, 0.05, G + 0.26, -1.0, 0.45),
    (92.2, flung, 0.05, G + 0.10, -1.0, 0.5),
    (92.9, lie, 0.05, G, -1.0, 0.3),
    (94.4, kneel, 0.05, G, 1.0, 0.5),
    (95.3, cheer, 0.0, G, 1.0, 0.4),
    (100.0, stand, -2.5, G, 1.0, 0.0),
    (111.5, free_kick, -0.52, G, 1.0, 0.0),
    (114.6, run, -0.28, G, 1.0, 1.1),
    (115.7, kick, -0.24, G, 1.0, 0.12),
    (116.8, stand, -0.22, G, 1.0, 0.4),
    (118.0, cheer, -0.20, G, 1.0, 0.3),
    (122.4, walk, -0.9, G, 1.0, 0.0),
    (122.5, walk, -0.16, G, 1.0, 3.0),
    (125.6, stand, -0.16, G, 1.0, 0.3),
    (126.4, hug, -0.10, G, 1.0, 0.4),
    (129.6, raise, -0.20, G, 1.0, 0.6),
    (135.0, think, -0.27, G + 0.02, 1.0, 0.0),
    (139.4, reach, -0.27, G + 0.02, 1.0, 0.5),
    (141.4, think, -0.27, G + 0.02, 1.0, 0.5),
    (146.4, reach, -0.27, G + 0.02, 1.0, 0.5),
];
const TEN: &[Key] = &[
    (0.0, stand, 0.20, G, -1.0, 0.0),
    (8.0, walk, 0.16, G, -1.0, 0.0),
    (11.0, stand, 0.16, G, -1.0, 0.4),
    (12.4, fist_bump, 0.17, G, -1.0, 0.4),
    (14.0, run, -1.4, G, 1.0, 0.0),
    (14.1, run, -0.45, G, 1.0, 2.4),
    (16.6, shuffle, -0.28, G, 1.0, 0.8),
    (17.6, run, 0.0, G, 1.0, 1.0),
    (18.8, spin_, 0.10, G, 1.0, 0.2),
    (19.6, run, 0.16, G, 1.0, 0.3),
    (20.0, run, 0.0, G, 1.0, 1.6),
    (22.6, shuffle, 0.06, G, 1.0, 0.3),
    (23.6, jump, 0.08, G + 0.14, 1.0, 0.25),
    (24.3, run, 0.10, G, 1.0, 0.3),
    (27.6, chip, 0.10, G, 1.0, 0.18),
    (29.0, stand, 0.14, G, 1.0, 0.4),
    (30.0, sky, 0.10, G, 1.0, 0.5),
    (33.0, stand, 2.5, G, -1.0, 0.0),
    (58.0, hips, -0.46, G, 1.0, 0.0),
    (59.0, free_kick, -0.46, G, 1.0, 0.5),
    (64.4, run, -0.31, G, 1.0, 1.0),
    (65.4, kick, -0.29, G, 1.0, 0.12),
    (66.4, stand, -0.27, G, 1.0, 0.5),
    (69.0, sky, -0.24, G, 1.0, 0.4),
    (72.0, stand, 2.5, G, 1.0, 0.0),
    (101.5, free_kick, -0.52, G, 1.0, 0.0),
    (104.6, run, -0.28, G, 1.0, 1.1),
    (105.7, kick, -0.25, G, 1.0, 0.12),
    (106.8, stand, -0.22, G, 1.0, 0.4),
    (108.0, sky, -0.20, G, 1.0, 0.4),
    (112.0, stand, 2.5, G, 1.0, 0.0),
    (122.4, walk, 0.9, G, -1.0, 0.0),
    (122.5, walk, 0.16, G, -1.0, 3.0),
    (125.6, stand, 0.16, G, -1.0, 0.3),
    (126.4, hug, 0.10, G, -1.0, 0.4),
    (129.6, raise, 0.20, G, -1.0, 0.6),
    (135.0, think, 0.27, G + 0.02, -1.0, 0.0),
    (136.4, reach, 0.27, G + 0.02, -1.0, 0.5),
    (138.2, think, 0.27, G + 0.02, -1.0, 0.5),
    (143.0, reach, 0.27, G + 0.02, -1.0, 0.5),
    (144.8, think, 0.27, G + 0.02, -1.0, 0.5),
];
const fn p(hip: f32, lean: f32, nod: f32, h: [f32; 4], f: [f32; 4]) -> Pose {
    Pose { hip, lean, nod, hands: [v2(h[0], h[1]), v2(h[2], h[3])], feet: [v2(f[0], f[1]), v2(f[2], f[3])] }
}
/// Small quick steps over the ball.
fn shuffle(t: f32) -> Pose {
    let a = t * 11.0;
    p(0.395 + 0.01 * (a * 2.0).cos(), 0.22, 0.25, [0.12 * a.sin(), -0.20, -0.12 * a.sin(), -0.18], [0.10 + 0.13 * a.sin(), -0.385 + 0.09 * a.cos().max(0.0), 0.02 - 0.12 * a.sin(), -0.385 + 0.07 * (-a.cos()).max(0.0)])
}
fn spin_(t: f32) -> Pose {
    p(0.40, 0.10, 0.2, [0.16, -0.12, -0.16, -0.10], [0.10 + 0.05 * (t * 9.0).sin(), -0.37, -0.08, -0.40])
}
fn chip(_: f32) -> Pose {
    p(0.40, -0.10, 0.25, [-0.12, -0.14, 0.17, -0.10], [0.26, -0.27, -0.09, -0.40])
}
/// Two fingers to the sky.
fn sky(_: f32) -> Pose {
    p(0.435, -0.05, -0.35, [0.05, 0.28, -0.05, 0.28], [0.07, -0.435, -0.07, -0.435])
}
/// Legs apart, arms out, a deep breath.
fn free_kick(t: f32) -> Pose {
    p(0.405 + 0.005 * (t * 2.6).sin(), 0.02, 0.0, [0.10, -0.26, -0.10, -0.26], [0.17, -0.40, -0.17, -0.40])
}
fn rise(_: f32) -> Pose {
    p(0.44, -0.30, -0.2, [0.16, 0.08, -0.17, 0.05], [0.02, -0.36, -0.18, -0.33])
}
fn header(_: f32) -> Pose {
    p(0.44, 0.34, 0.35, [-0.14, -0.05, -0.17, 0.0], [0.05, -0.37, -0.14, -0.35])
}
/// Landing with legs apart and both arms thrown down and back.
fn siu(_: f32) -> Pose {
    p(0.385, -0.14, -0.30, [0.20, -0.22, -0.20, -0.22], [0.20, -0.385, -0.20, -0.385])
}
fn bicycle(t: f32) -> Pose {
    // Lying in the air, one leg follows the other over his head.
    let k = ss(90.0, 90.7, t);
    p(0.36, -1.42, -0.1, [-0.12, 0.10, -0.20, -0.06], [lerp(0.25, -0.02, k), lerp(0.10, 0.41, k), lerp(0.02, 0.30, k), lerp(0.40, 0.14, k)])
}
fn hug(t: f32) -> Pose {
    p(0.43 + 0.004 * (t * 2.0).sin(), 0.08, 0.1, [0.20, 0.0, 0.19, -0.07], [0.06, -0.43, -0.08, -0.43])
}
fn think(t: f32) -> Pose {
    p(0.165 + 0.004 * (t * 2.0).sin(), 0.30, 0.22, [0.12, 0.05, 0.16, -0.17], [0.23, -0.17, 0.17, -0.17])
}
fn reach(_: f32) -> Pose {
    p(0.165, 0.42, 0.25, [0.27, -0.06, 0.14, -0.17], [0.23, -0.17, 0.17, -0.17])
}

/// Where the ball is: (from, to, x0, y0, x1, y1, how high it flies, how it bends).
const BALL: [(f32, f32, V2, V2, f32, f32); 17] = [
    (27.68, 30.0, v2(0.20, 0.02), v2(0.98, 0.14), 0.34, 0.0),
    (42.3, 43.2, v2(0.44, 0.02), v2(2.4, 0.02), 0.0, 0.0),
    (47.2, 49.36, v2(-1.5, 0.30), v2(0.25, 0.72), 0.16, 0.0),
    (49.36, 50.6, v2(0.25, 0.72), v2(1.25, 0.18), 0.0, 0.0),
    (65.48, 67.2, v2(-0.20, 0.02), v2(0.72, 0.30), 0.30, 1.0),
    (67.2, 72.0, v2(0.72, 0.30), v2(0.76, 0.02), 0.0, 0.0),
    (78.48, 79.9, v2(-0.20, 0.02), v2(0.74, 0.22), 0.18, 2.0),
    (79.9, 84.0, v2(0.74, 0.22), v2(0.78, 0.02), 0.0, 0.0),
    (88.2, 90.55, v2(-1.5, 0.55), v2(0.02, 0.62), 0.18, 0.0),
    (90.55, 92.4, v2(0.02, 0.62), v2(1.5, 0.26), 0.10, 0.0),
    (105.78, 106.7, v2(-0.16, 0.02), v2(0.72, 0.30), 0.03, 0.0),
    (106.7, 111.0, v2(0.72, 0.30), v2(0.74, 0.02), 0.0, 0.0),
    (115.78, 116.6, v2(-0.15, 0.02), v2(0.72, 0.12), 0.03, 0.0),
    (116.6, 121.5, v2(0.72, 0.12), v2(0.75, 0.02), 0.0, 0.0),
    (58.0, 65.48, v2(-0.20, 0.02), v2(-0.20, 0.02), 0.0, 0.0),
    (72.0, 78.48, v2(-0.20, 0.02), v2(-0.20, 0.02), 0.0, 0.0),
    (102.0, 105.78, v2(-0.16, 0.02), v2(-0.16, 0.02), 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 over the roof of the stadium, 1 on the pitch, 2 the chess board.
    let place = if t < 7.6 { 0.0 } else if t < 134.5 { 1.0 } else { 2.0 };
    let cuts = [7.6, 14.0, 32.6, 43.4, 50.9, 57.7, 71.8, 84.6, 101.8, 111.8, 122.2, 134.5].iter().map(|c| during(t, c - 0.35, c + 0.35, 0.34)).fold(0.0, f32::max);
    // Ten runs in front of the goal, and the whole stadium jumps.
    let roar = [29.6, 50.6, 54.2, 67.3, 80.0, 92.0, 106.8, 116.8, 130.0].iter().map(|g| ss(*g, g + 0.3, t) * (1.0 - ss(g + 2.5, g + 4.5, t))).fold(0.0, f32::max);
    let rain = ss(84.8, 85.4, t) * (1.0 - ss(99.0, 101.5, t));
    let slow = during(t, 89.2, 92.0, 0.3);
    s.put(0, (t, place, roar, rain));
    let goal = if (26.0..32.6).contains(&t) { 1.12 } else if (49.0..50.9).contains(&t) || (88.0..101.8).contains(&t) { 1.55 } else if (57.7..84.6).contains(&t) { 0.95 } else if (101.8..122.2).contains(&t) { 0.92 } else { 99.0 };
    // How far the camera has run along the pitch.
    let along = if (14.0..32.6).contains(&t) { 0.42 * (t - 14.0) - 0.4 * ss(25.0, 32.0, t) } else if (32.6..43.4).contains(&t) { 0.35 * (t - 32.0) + 0.9 * ss(38.6, 43.0, t) } else { 0.13 * t.floor() * 0.0 };
    let (at, near, _) = shot(&VIEW, t).held(time);
    let quake = v2(n1(time * 31.0) - 0.5, n1(time * 27.0 + 9.0) - 0.5) * (0.006 * roar);
    s.put(1, (at + quake, near, 1.0 - ss(0.0, 1.0, t) + ss(148.9, 149.95, t) + cuts));
    s.put(2, (goal + if wide && goal < 50.0 { 0.25 } else { 0.0 }, along, slow, on(t > 122.0)));

    let (mut a, mut b) = (play(SEVEN, t, S7), play(TEN, t, S10));
    if (53.0..54.0).contains(&t) {
        // He turns in the air.
        a.face = (PI * ss(53.0, 53.9, t)).cos();
    }
    if (18.8..19.6).contains(&t) {
        b.face = (TAU * ss(18.8, 19.6, t)).cos();
    }
    let (ja, jb) = (a.put(s, 14, 1.0, 0.0), b.put(s, 25, 1.0, 0.0));
    // The others: defenders he leaves behind, a wall, a keeper.
    let mut others: [(Body, f32, f32); 3] = [(play(&[(0.0, stand, 99.0, G, 1.0, 0.0)], t, S10), 0.0, 0.0); 3];
    let mut set = |i: usize, act: Act, x: f32, y: f32, face: f32, spin: f32, kit: f32| {
        others[i] = (Body { pose: act(t), at: v2(x, G + y), face, size: 0.53, spin }, 1.0, kit);
    };
    if (14.0..26.5).contains(&t) {
        for (i, meet) in [17.2, 20.6, 23.7].into_iter().enumerate() {
            // Each comes running, slides or stumbles, and is gone to the left.
            let x = (meet - t) * 0.55 + 0.16;
            let late = t > meet - 0.15;
            let act: Act = if late { [low_kick, doubled, lie][i] } else { run };
            set(i, act, x, 0.0, -1.0, 0.0, 1.0);
        }
    }
    if (26.5..32.6).contains(&t) {
        let out = ss(26.5, 28.0, t);
        set(0, if t < 28.0 { crouch } else if t < 29.0 { raise } else { kneel }, 0.86 - 0.28 * out, 0.06 * during(t, 28.0, 29.0, 0.4), -1.0, 0.0, 2.0);
    }
    if (32.6..41.0).contains(&t) {
        set(0, if t < 38.8 { guard } else { stagger }, 0.44 + 0.24 * ss(35.6, 38.8, t) - 2.0 * ss(38.9, 41.0, t), 0.0, -1.0, 0.0, 3.0);
    }
    if (43.4..50.9).contains(&t) {
        set(0, if t < 48.3 { run } else { jump }, 0.34 + 0.10 * (t * 1.3).sin(), 0.12 * during(t, 48.3, 50.0, 0.5), -1.0, 0.0, 3.0);
    }
    if (57.7..84.6).contains(&t) {
        // The wall jumps, the keeper flies, and neither reaches it.
        let (shot_, mine) = if t < 71.8 { (65.5, 1.0) } else { (78.5, 3.0) };
        let up = during(t, shot_, shot_ + 0.9, 0.3);
        for i in 0..2 {
            set(i, if up > 0.1 { jump } else { block }, 0.16 + 0.115 * i as f32, 0.10 * up, -1.0, 0.0, mine);
        }
        let dive = ss(shot_ + 0.45, shot_ + 1.3, t);
        set(2, if dive > 0.0 { fly } else { crouch }, 0.92 - 0.20 * dive, 0.24 * dive * (1.0 - ss(shot_ + 1.5, shot_ + 2.1, t)), -1.0, 0.0, 2.0);
    }
    if (101.8..122.2).contains(&t) {
        let (shot_, right) = if t < 111.8 { (105.8, true) } else { (115.8, false) };
        let dive = ss(shot_ + 0.1, shot_ + 0.8, t);
        let down = ss(shot_ + 1.1, shot_ + 1.7, t);
        set(2, if dive > 0.0 { if down > 0.9 { kneel } else { fly } } else { guard }, 0.84 + 0.02 * (t * 3.0).sin() - 0.10 * dive, if right { 0.02 } else { 0.30 } * dive * (1.0 - down), -1.0, 0.0, 2.0);
    }
    for (i, (b, seen, kit)) in others.iter().enumerate() {
        b.put(s, 36 + i * 11, *seen, *kit);
    }

    // The ball: at somebody's feet, or on its way.
    let mut ball = v2(99.0, 0.0);
    let feet = |j: &Joints, size: f32, a: f32| v2(j.feet[0].x.max(j.feet[1].x) + 0.07 * size + 0.03 * (a * 7.0).sin(), G + 0.026 + 0.012 * (a * 7.0).sin().abs());
    if (14.0..27.68).contains(&t) {
        ball = feet(&jb, S10, t) + if (23.5..24.3).contains(&t) { v2(0.02, 0.17 * during(t, 23.5, 24.3, 0.4)) } else { V2::default() };
    } else if (33.0..42.3).contains(&t) {
        ball = feet(&ja, S7, t * if t > 35.4 { 0.3 } else { 1.0 });
    } else if (7.6..14.0).contains(&t) {
        ball = v2(0.0, G + 0.026);
    }
    let mut trail = 0.0;
    for (from, to, a, b, high, kind) in BALL {
        if t >= from && t < to {
            // The overhead kick is seen in slow motion.
            let u = (t - from) / (to - from);
            let u = if kind == 0.0 && high == 0.0 && (b.x - a.x).abs() < 0.1 { sat(u * 6.0) } else { u };
            ball = lerp(a, b, u) + v2(0.0, G + high * 4.0 * u * (1.0 - u));
            if kind == 1.0 {
                ball.y += 0.05 * (u * PI).sin();
            }
            if kind == 2.0 {
                // The knuckle ball trembles, and nobody knows where to.
                ball += v2(0.0, 0.035 * (u * 21.0).sin() * u * (1.0 - u) * 4.0);
            }
            trail = if (b.x - a.x).abs() > 0.4 { 1.0 } else { 0.0 };
            s.put(3, (ball - (b - a) * 0.14 - v2(0.0, high * 0.5 * (1.0 - 2.0 * u)), trail, 0.0));
        }
    }
    s.put(4, (ball, t * 9.0 * on(!(57.0..65.0).contains(&t)), trail));
    if trail == 0.0 {
        s.put(3, (ball, 0.0, 0.0));
    }
    // Two columns of golden balls, and the cup each of them lifts.
    s.put(5, (during(t, 128.6, 134.4, 0.5), (ja.hands[0].x + ja.hands[1].x) * 0.5, (ja.hands[0].y + ja.hands[1].y) * 0.5, 0.0));
    s.put(6, ((jb.hands[0] + jb.hands[1]) * 0.5, floor((t - 134.5) / 3.3), on(!(127.0..135.0).contains(&t))));
    // The goals so far.
    let sum = |at: &[f32]| at.iter().filter(|g| t >= **g).count() as f32;
    s.put(7, (sum(&[50.5, 79.9, 91.8, 116.6]), 1.0 + sum(&[29.8, 67.2, 106.7]), 0.0, 0.0));

    let mut bits = vec![];
    if t > 128.0 && t < 134.6 || roar > 0.0 && t < 122.0 {
        for i in 0..if wide { 70 } else { 34 } {
            let n = i as f32;
            let q = t * (0.17 + 0.08 * h11(n)) + h11(n * 2.1);
            let (l, id) = (frac(q), q.floor() * 71.0 + n);
            let far = if wide { 3.3 } else { 1.05 };
            let o = v2(lerp(-far, far, h11(id)) + 0.05 * (l * 17.0 + n).sin(), 0.55 - 1.05 * l);
            bits.push((o, 0.03, (o, 0.0115 * if t > 128.0 { 1.0 } else { roar }, n + 0.5).into()));
        }
    }
    s.sort(69, 85, 170, &bits);
}
