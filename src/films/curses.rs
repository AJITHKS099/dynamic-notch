//! Sukuna against Gojo: a snowy night in the city, two worlds unfolded against each other, and what is left at dawn.

use super::figures::*;
use super::*;
use std::f32::consts::{PI, TAU};

const VIEW: [V4; 34] = [
    v4(0.0, 0.0, 0.10, 0.0),
    v4(3.0, 0.0, 0.0, 0.05),
    v4(7.0, -0.42, 0.05, 1.10),
    v4(9.5, -0.40, 0.12, 2.0),
    v4(14.0, 0.42, 0.02, 1.30),
    v4(17.5, 0.0, -0.02, 0.35),
    v4(23.5, 0.0, -0.02, 0.60),
    v4(28.0, -0.12, 0.0, 0.40),
    v4(33.0, 0.0, 0.0, 0.0),
    v4(36.0, -0.34, 0.08, 0.95),
    v4(39.4, -0.34, 0.12, 1.25),
    v4(40.0, 0.0, 0.0, 0.0),
    v4(48.0, 0.0, 0.0, 0.15),
    v4(49.6, 0.36, -0.06, 1.2),
    v4(51.4, 0.36, -0.06, 1.3),
    v4(52.0, 0.0, 0.0, 0.0),
    v4(60.0, 0.05, 0.0, 0.15),
    v4(64.0, 0.0, 0.0, 0.0),
    v4(72.0, 0.0, -0.05, 0.55),
    v4(80.0, 0.0, -0.05, 0.75),
    v4(84.0, 0.12, 0.05, 0.10),
    v4(92.0, 0.05, 0.05, 0.20),
    v4(96.0, -0.16, 0.13, 0.50),
    v4(100.6, -0.10, 0.10, 0.30),
    v4(106.0, 0.0, 0.0, 0.0),
    v4(112.0, 0.0, 0.0, 0.0),
    v4(116.0, 0.34, -0.06, 0.95),
    v4(119.4, 0.34, -0.05, 1.10),
    v4(120.4, 0.0, 0.0, 0.0),
    v4(127.0, 0.0, 0.0, 0.0),
    v4(133.0, -0.02, -0.06, 0.30),
    v4(140.0, 0.05, -0.05, 0.20),
    v4(146.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];
const G: f32 = -0.37;
const SIZE: f32 = 0.56;

const GOJO: &[Key] = &[
    (0.0, stand, -0.42, G, 1.0, 0.0),
    (8.0, scratch, -0.42, G, 1.0, 0.6),
    (10.6, stand, -0.42, G, 1.0, 0.6),
    (15.6, crouch, -0.42, G, 1.0, 0.35),
    (16.2, fly, 0.0, G + 0.22, 1.0, 0.45),
    (16.9, punch, -0.15, G + 0.16, 1.0, 0.14),
    (17.6, kick, -0.16, G + 0.10, 1.0, 0.16),
    (18.3, straight, -0.14, G, 1.0, 0.18),
    (18.9, block, -0.16, G, 1.0, 0.14),
    (19.6, flurry, -0.16, G, 1.0, 0.16),
    (21.4, axe, -0.13, G + 0.04, 1.0, 0.16),
    (22.3, palm, -0.22, G, 1.0, 0.25),
    (27.8, windup, -0.34, G, 1.0, 0.5),
    (29.6, palm, -0.32, G, 1.0, 0.10),
    (33.4, hover, -0.40, G + 0.10, 1.0, 0.6),
    (36.0, point, -0.36, G, 1.0, 0.5),
    (40.0, hover, -0.30, -0.28, 1.0, 0.3),
    (52.0, hover, -0.44, -0.26, 1.0, 0.3),
    (56.0, block, -0.44, G, 1.0, 0.3),
    (60.0, hover, -0.46, -0.28, 1.0, 0.4),
    (68.2, guard, -0.36, G, 1.0, 0.3),
    (69.4, dash, -0.18, G, 1.0, 0.20),
    (69.7, straight, -0.18, G, 1.0, 0.12),
    (70.5, doubled, -0.24, G, 1.0, 0.12),
    (71.2, uppercut, -0.17, G, 1.0, 0.16),
    (72.2, flurry, -0.18, G, 1.0, 0.16),
    (73.9, windup, -0.24, G, 1.0, 0.25),
    (74.6, straight, -0.185, G, 1.0, 0.09),
    (76.0, guard, -0.22, G, 1.0, 0.25),
    (76.8, windup, -0.24, G, 1.0, 0.2),
    (77.4, punch, -0.185, G, 1.0, 0.09),
    (79.4, stand, -0.30, G, 1.0, 0.4),
    (84.0, guard, -0.46, G, 1.0, 0.3),
    (86.2, jump, -0.30, G + 0.30, 1.0, 0.30),
    (87.4, kick, -0.16, G + 0.34, 1.0, 0.20),
    (88.4, struck, -0.40, G + 0.20, 1.0, 0.15),
    (89.2, guard, -0.50, G, 1.0, 0.35),
    (92.6, hover, -0.42, G + 0.05, 1.0, 0.8),
    (95.0, raise, -0.32, G + 0.06, 1.0, 0.9),
    (100.4, windup, -0.32, G + 0.06, 1.0, 0.4),
    (102.2, push, -0.30, G + 0.06, 1.0, 0.12),
    (110.6, stand, -0.36, G, 1.0, 0.9),
    (115.0, hips, -0.36, G, 1.0, 0.5),
    (120.3, stand, -0.36, G, 1.0, 0.3),
    (124.0, raise, -0.36, G, 1.0, 0.8),
    (129.0, sitting, -0.34, G + 0.03, 1.0, 1.0),
    (139.0, stand, -0.34, G, 1.0, 0.8),
    (141.0, walk, -0.34, G, -1.0, 0.4),
    (141.4, walk, -1.30, G, -1.0, 7.5),
];
const SUKUNA: &[Key] = &[
    (0.0, folded, 0.42, G, -1.0, 0.0),
    (13.0, hips, 0.42, G, -1.0, 0.4),
    (15.6, crouch, 0.42, G, -1.0, 0.35),
    (16.2, fly, 0.10, G + 0.22, -1.0, 0.45),
    (16.9, block, 0.12, G + 0.16, -1.0, 0.14),
    (17.6, punch, 0.14, G + 0.10, -1.0, 0.16),
    (18.3, block, 0.15, G, -1.0, 0.14),
    (18.9, straight, 0.14, G, -1.0, 0.14),
    (19.6, flurry, 0.15, G, -1.0, 0.16),
    (21.4, block, 0.16, G, -1.0, 0.16),
    (22.4, guard, 0.24, G, -1.0, 0.25),
    (24.4, doubled, 0.06, G + 0.10, -1.0, 0.9),
    (27.8, guard, 0.34, G, -1.0, 0.3),
    (29.7, flung, 0.50, G + 0.18, -1.0, 0.12),
    (30.0, flung, 1.40, G + 0.10, -1.0, 1.2),
    (33.0, guard, 1.30, G, -1.0, 0.0),
    (33.4, hips, 0.40, G, -1.0, 1.0),
    (48.6, raise, 0.36, G, -1.0, 0.6),
    (49.8, fist_bump, 0.36, G, -1.0, 0.4),
    (52.0, folded, 0.34, G + 0.10, -1.0, 0.3),
    (55.6, point, 0.34, G + 0.10, -1.0, 0.2),
    (59.4, folded, 0.40, G + 0.10, -1.0, 0.4),
    (68.2, guard, 0.36, G, -1.0, 0.3),
    (69.7, block, 0.16, G, -1.0, 0.2),
    (70.4, uppercut, 0.10, G, -1.0, 0.10),
    (71.25, struck, 0.20, G, -1.0, 0.12),
    (72.2, flurry, 0.17, G, -1.0, 0.16),
    (74.62, struck, 0.24, G, -1.0, 0.08),
    (76.0, straight, 0.10, G, -1.0, 0.16),
    (77.42, struck, 0.26, G, -1.0, 0.08),
    (79.4, hips, 0.38, G, -1.0, 0.4),
    (82.0, palm, 0.44, G, -1.0, 0.4),
    (84.2, jump, 0.52, G + 0.40, -1.0, 0.5),
    (84.9, sitting, 0.60, G + 0.35, -1.0, 0.4),
    (95.0, guard, 0.40, G, -1.0, 0.6),
    (102.4, block, 0.52, G, -1.0, 0.15),
    (104.0, flung, 0.80, G + 0.06, -1.0, 0.4),
    (110.0, kneel, 0.38, G, -1.0, 0.0),
    (113.4, stand, 0.36, G, -1.0, 0.8),
    (116.0, point, 0.36, G, -1.0, 0.6),
    (121.0, folded, 0.36, G, -1.0, 0.5),
    (128.0, sitting, 0.36, G + 0.14, -1.0, 1.0),
];
/// (second, x, y, shake, kind): blows, and the black ones that bend space.
const BLOWS: [(f32, f32, f32, f32, f32); 12] = [
    (16.95, 0.0, 0.10, 0.012, 0.0),
    (17.7, 0.02, 0.0, 0.010, 0.0),
    (18.4, 0.02, 0.02, 0.008, 0.0),
    (18.98, -0.06, 0.0, 0.008, 0.0),
    (21.5, 0.06, 0.06, 0.014, 0.0),
    (69.8, 0.0, 0.0, 0.010, 0.0),
    (70.5, -0.12, -0.04, 0.014, 0.0),
    (71.3, 0.06, 0.08, 0.010, 0.0),
    (74.66, 0.06, 0.02, 0.035, 1.0),
    (76.1, -0.10, 0.02, 0.012, 0.0),
    (77.46, 0.06, 0.02, 0.040, 1.0),
    (87.5, 0.10, 0.18, 0.020, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // Where: 0 the city, 1 the endless space of one of them, 2 the shrine of the other, 3 both, side by side.
    let place = if (40.0..52.0).contains(&t) { 1.0 } else if (52.0..60.0).contains(&t) { 2.0 } else if (60.0..68.0).contains(&t) { 3.0 } else { 0.0 };
    // How much of the city still stands, and the dawn.
    let ruin = 0.45 * ss(30.0, 31.5, t) + 0.55 * ss(103.0, 105.0, t);
    let dawn = ss(121.0, 136.0, t);
    let dark = 1.0 - ss(0.0, 1.0, t) + ss(148.8, 149.95, t) + during(t, 39.7, 40.35, 0.3) + during(t, 51.7, 52.35, 0.3) + during(t, 59.8, 60.2, 0.18);
    s.put(0, (t, place, ruin, dawn));
    let shaking = shake(BLOWS.iter().map(|b| (b.0, b.3)), t) + v2(n1(time * 31.0) - 0.5, n1(time * 27.0 + 9.0) - 0.5) * (0.010 * during(t, 24.0, 27.5, 0.6) + 0.030 * during(t, 29.6, 31.4, 0.3) + 0.014 * during(t, 65.5, 68.0, 0.5) + 0.010 * during(t, 97.0, 102.0, 1.0) + 0.030 * during(t, 102.2, 106.0, 0.5));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at + shaking, near, dark));
    let (mut g, mut h) = (play(GOJO, t, SIZE), play(SUKUNA, t, SIZE));
    if (29.7..32.0).contains(&t) {
        h.spin = (t - 29.7) * 6.0;
    }
    if (104.0..107.0).contains(&t) {
        h.spin = (t - 104.0) * 3.0;
    }
    if wide && t > 141.4 {
        g.at.x -= 1.6 * ss(141.4, 148.9, t);
    }
    g.put(s, 14, 1.0, ss(9.0, 10.2, t) * (1.0 - ss(138.0, 139.0, t)));
    h.put(s, 25, on(!(107.0..109.6).contains(&t)), 0.0);

    // Blue draws everything in, Red throws it off, and both together leave nothing.
    let (gj, hand) = (g.joints(), 0.0 * time);
    let palm_ = gj.hands[0] + v2(0.06, 0.02 + hand);
    let blue = during(t, 22.5, 27.4, 0.5);
    let red = during(t, 28.2, 29.7, 0.3);
    let (bp, rp) = if t > 94.0 {
        // They circle each other over his head, closer and closer.
        let (a, far) = ((t - 95.0) * (1.6 + 0.5 * (t - 95.0)), 0.24 * (1.0 - ss(97.0, 101.0, t)) + 0.01);
        let mid = lerp(gj.head + v2(0.0, 0.21), palm_ + v2(0.03, 0.0), ss(100.4, 102.2, t));
        (mid + V2::at(a) * far, mid - V2::at(a) * far)
    } else {
        (lerp(palm_, v2(0.05, 0.10), ss(23.0, 24.2, t)), lerp(palm_, v2(1.5, 0.0), ss(29.62, 30.3, t)))
    };
    let both = during(t, 95.2, 101.4, 0.6);
    s.put(2, (bp, 0.030 + 0.055 * ss(23.0, 24.5, t) * on(t < 40.0) + 0.02 * ss(95.0, 98.0, t), blue.max(both)));
    s.put(3, (rp, 0.030 + 0.20 * ss(29.6, 30.6, t) * on(t < 40.0) + 0.02 * ss(95.0, 98.0, t), red.max(during(t, 29.5, 31.6, 0.3)).max(both)));
    let purple = ss(100.6, 102.0, t) * (1.0 - ss(106.0, 107.5, t));
    let along = ss(102.25, 106.6, t);
    let end = if wide { 4.6 } else { 2.2 };
    s.put(4, (lerp(palm_ + v2(0.04, 0.0), v2(end, -0.02), along * along), 0.05 + 0.40 * ss(102.2, 104.0, t), purple));
    // The cut: a line through the whole picture, and the picture slips along it.
    let cut = ss(119.9, 120.05, t);
    s.put(5, (cut * (1.0 - ss(122.0, 124.5, t)), ss(120.0, 120.25, t) * (1.0 - ss(122.5, 125.0, t)), ss(120.0, 121.0, t) * (1.0 - ss(124.0, 130.0, t)), 0.0));
    // The wheel over the giant's head turns, notch by notch, as it learns.
    let giant = during(t, 82.4, 103.2, 1.0);
    let turns = ss(85.6, 86.1, t) + ss(88.8, 89.3, t) + ss(91.8, 92.3, t) + ss(99.0, 99.5, t);
    s.put(6, (if wide { 0.95 } else { 0.50 }, giant, turns * PI / 4.0, ss(88.0, 88.3, t) * (1.0 - ss(88.5, 89.2, t))));
    // The shrine's slashes; the two worlds against each other.
    let push = 0.10 * (t * 1.7).sin() * ss(61.0, 64.0, t) + 0.05 * (t * 4.1).sin();
    s.put(7, (push, ss(65.6, 67.8, t), ss(55.6, 56.0, t) * (1.0 - ss(59.2, 59.9, t)), 0.0));
    let now: Vec<_> = BLOWS.iter().filter(|b| t >= b.0 && t < b.0 + 0.55).collect();
    for i in 0..4 {
        s.put(8 + i, now.get(i).map_or(v4(0.0, 0.0, 9.0, 0.0), |b| v4(b.1, b.2, t - b.0, b.4)));
    }
    // Debris: drawn in by Blue, and hurled by everything else.
    let mut bits = vec![];
    if (22.8..28.5).contains(&t) {
        for i in 0..26 {
            let n = i as f32;
            let u = frac((t - 22.8) * (0.30 + 0.2 * h11(n)) + h11(n * 2.3));
            let a = TAU * h11(n + 4.0) + u * 3.5;
            let far = (1.0 - u * u) * if wide { 1.7 } else { 0.9 };
            let o = bp + v2(a.cos() * far, a.sin() * far * 0.55);
            bits.push((o, 0.04, (o, (0.008 + 0.020 * h11(n + 9.0)) * blue * ss(0.0, 0.15, u) * ss(1.0, 0.9, u), n).into()));
        }
    }
    for (from, x, y) in [(30.1, 0.75, -0.05), (103.2, 0.30, -0.10), (74.7, 0.10, -0.30), (77.5, 0.10, -0.30)] {
        let u = t - from;
        if !(0.0..3.0).contains(&u) {
            continue;
        }
        for i in 0..22 {
            let n = i as f32;
            let r = h22(v2(n, from));
            let v = v2((r.x - 0.35) * 1.5, 0.3 + 1.1 * r.y);
            let o = v2(x, y) + v * u + v2(0.0, -0.85 * u * u);
            if o.y > G - 0.15 {
                bits.push((o, 0.04, (o, 0.006 + 0.018 * h11(n + 3.0), n).into()));
            }
        }
    }
    s.sort(50, 66, 90, &bits);
}
