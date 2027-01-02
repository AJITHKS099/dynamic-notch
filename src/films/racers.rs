//! Senna against Prost: one race as a film, from the red lights to the top step of the podium.

use super::figures::*;
use super::*;

const VIEW: [V4; 32] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(4.0, 0.0, 0.0, 0.10),
    v4(8.0, 0.0, 0.0, 0.0),
    v4(15.0, 0.0, 0.0, 0.15),
    v4(22.0, 0.0, -0.05, 0.45),
    v4(27.0, 0.0, 0.0, 0.0),
    v4(30.0, 0.0, 0.0, 0.0),
    v4(36.0, 0.0, -0.05, 0.30),
    v4(43.0, 0.0, 0.0, 0.0),
    v4(48.0, 0.0, -0.05, 0.45),
    v4(53.0, 0.0, 0.0, 0.0),
    v4(58.0, 0.05, -0.05, 0.40),
    v4(64.0, 0.0, 0.0, 0.15),
    v4(70.0, 0.0, 0.0, 0.0),
    v4(76.0, 0.0, 0.0, 0.10),
    v4(82.0, 0.0, 0.0, 0.0),
    v4(87.0, 0.0, -0.05, 0.30),
    v4(91.0, 0.05, -0.05, 0.55),
    v4(95.0, 0.0, -0.04, 0.25),
    v4(99.0, 0.0, 0.0, 0.0),
    v4(104.0, 0.0, -0.05, 0.35),
    v4(108.0, 0.0, -0.05, 0.55),
    v4(112.0, 0.0, 0.0, 0.0),
    v4(119.0, 0.0, -0.05, 0.40),
    v4(125.0, 0.0, 0.0, 0.10),
    v4(131.0, 0.0, 0.0, 0.0),
    v4(134.0, 0.0, 0.0, 0.10),
    v4(138.0, 0.0, 0.05, 0.60),
    v4(142.0, 0.0, 0.04, 0.80),
    v4(146.0, 0.0, 0.0, 0.10),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];
const G: f32 = -0.33;

const SENNA: &[Key] = &[
    (0.0, stand, 0.0, G + 0.22, 1.0, 0.0),
    (131.0, wave, -0.02, G + 0.22, 1.0, 0.0),
    (134.6, point, -0.02, G + 0.22, -1.0, 0.5),
    (137.0, palm, -0.03, G + 0.22, -1.0, 0.5),
    (139.0, hips, 0.05, G + 0.22, -1.0, 0.6),
    (140.4, raise, 0.07, G + 0.22, -1.0, 0.5),
    (143.0, cheer, 0.07, G + 0.22, 1.0, 0.5),
    (146.4, raise, 0.07, G + 0.22, 1.0, 0.5),
];
const PROST: &[Key] = &[
    (0.0, stand, -0.33, G + 0.12, 1.0, 0.0),
    (131.0, folded, -0.33, G + 0.12, 1.0, 0.0),
    (136.0, shrug, -0.33, G + 0.12, 1.0, 0.4),
    (137.4, palm, -0.30, G + 0.12, 1.0, 0.5),
    (138.4, walk, -0.14, G + 0.22, 1.0, 0.8),
    (139.6, stand, -0.11, G + 0.22, 1.0, 0.3),
    (140.4, raise, -0.11, G + 0.22, 1.0, 0.5),
    (143.0, cheer, -0.11, G + 0.22, 1.0, 0.5),
    (146.4, raise, -0.11, G + 0.22, 1.0, 0.5),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // Each leg of the race is a place of its own: 0 the grid, 1 the harbour, 2 the tunnel, 3 rain, 4 inside the helmet,
    // 5 the chicane, 6 the pits, 7 the last lap at dusk, 8 the podium.
    const LEGS: [f32; 8] = [28.0, 42.6, 52.6, 69.6, 81.6, 98.6, 111.6, 130.6];
    let place = LEGS.iter().filter(|x| t >= **x).count();
    let from = if place == 0 { 0.0 } else { LEGS[place - 1] };
    let cuts = LEGS.iter().map(|c| during(t, c - 0.35, c + 0.35, 0.34)).fold(0.0, f32::max);
    let u = t - from;
    s.put(0, (t, place as f32, u, 1.0 - ss(0.0, 1.0, t) + ss(148.9, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    let speed = match place {
        0 => 5.2 * ss(8.2, 13.0, t),
        1 => 4.2 + 0.8 * (u * 0.9).sin(),
        2 => 6.4,
        3 => 4.6 + 0.6 * (u * 0.7).sin(),
        5 => 4.8 * (1.0 - ss(6.4, 9.2, u)) + 1.4 * ss(13.2, 15.8, u),
        6 => 1.6 * (1.0 - ss(1.2, 3.2, u)) + 4.4 * ss(8.6, 12.0, u),
        7 => 5.4,
        _ => 0.0,
    };
    let rumble = v2(n1(time * 37.0) - 0.5, n1(time * 33.0 + 9.0) - 0.5) * (0.0022 * speed);
    s.put(1, (at + rumble, near, speed));
    // How far they have come, leg by leg, by adding up what the speed was.
    let way = match place {
        0 => 5.2 * (ss(8.2, 13.0, t) * (t - 10.6).max(0.0) + 0.5 * ss(8.2, 10.6, t)),
        1 => 4.2 * u - 0.89 * (u * 0.9).cos(),
        2 => 6.4 * u,
        3 => 4.6 * u - 0.86 * (u * 0.7).cos(),
        5 => 4.8 * u.min(7.8) + 1.4 * (u - 14.5).max(0.0),
        6 => 1.6 * u.min(2.2) + 4.4 * (u - 10.3).max(0.0),
        7 => 5.4 * u,
        _ => 0.0,
    };

    // The cars: where, how large, how they turn, and whose. First those far behind.
    let wob = |k: f32| 0.012 * (time * 2.1 + k).sin() + 0.006 * (time * 5.3 + k * 2.0).sin();
    let (mut red, mut white) = (v4(99.0, 0.0, 1.0, 0.0), v4(99.0, 0.0, 1.0, 0.0));
    let (far_, near_) = (G + 0.095, G - 0.035);
    match place {
        0 => {
            // Side by side on the grid; one gets away better, the other comes back before the first corner.
            let go = ss(8.2, 12.0, t);
            white = v4(0.02 + 0.28 * go - 0.36 * ss(15.0, 21.0, t) + 0.30 * ss(22.5, 27.0, t) + wob(1.0) * go, near_, 0.40, 0.0);
            red = v4(-0.16 - 0.16 * go + 0.50 * ss(13.5, 20.0, t) - 0.28 * ss(22.0, 27.0, t) + wob(4.0) * go, far_, 0.37, 0.0);
        }
        1 => {
            white = v4(0.18 + 0.10 * (u * 0.6).sin() + wob(1.0), near_, 0.38, 0.0);
            red = v4(-0.34 + 0.20 * ss(3.0, 9.0, u) - 0.10 * ss(10.0, 14.0, u) + wob(4.0), far_, 0.35, 0.0);
        }
        2 => {
            red = v4(0.20 - 0.06 * u / 10.0 + wob(4.0), far_, 0.36, 0.0);
            white = v4(-0.30 + 0.62 * ss(2.0, 8.5, u) + wob(1.0), near_, 0.39, 0.0);
        }
        3 => {
            // In the rain he overtakes one after the other.
            white = v4(-0.12 + 0.12 * (u * 0.5).sin() + wob(1.0), near_, 0.40, 0.0);
            red = v4(1.5 - 1.55 * ss(10.5, 15.8, u) + wob(4.0), far_, 0.36, 0.0);
        }
        5 => {
            // Neither gives way, and both slide off together.
            let (bang, push) = (ss(6.2, 6.5, u), ss(12.6, 16.6, u));
            let slide = 0.16 * (1.0 - (-(u - 6.2).max(0.0) * 1.3).exp());
            red = v4(0.20 - 0.10 * ss(0.0, 6.0, u) + slide + wob(4.0) * (1.0 - bang), far_ - 0.030 * bang, 0.37, -0.10 * bang);
            white = v4(-0.52 + 0.50 * ss(0.5, 6.2, u) + slide + wob(1.0) * (1.0 - bang) + 1.9 * push * push, near_ + 0.012 * bang * (1.0 - push), 0.39, 0.13 * bang * (1.0 - ss(11.6, 12.8, u)));
        }
        6 => {
            white = v4(-1.5 + 1.5 * ss(0.0, 3.2, u) + 2.9 * sq(ss(8.6, 11.4, u)), near_, 0.44, 0.0);
            red = v4(-1.7 + 3.6 * way_(u, 9.6, 12.8), far_ + 0.05, 0.31, 0.0);
        }
        7 => {
            white = v4(0.10 + 0.14 * ss(5.0, 13.0, u) + wob(1.0), near_, 0.39, 0.0);
            red = v4(0.16 - 0.10 * (u * 0.8).sin() - 0.16 * ss(6.0, 15.0, u) + wob(4.0), far_, 0.36, 0.0);
        }
        _ => {}
    }
    if wide && place < 8 {
        // More road, more room between them.
        red.x *= 1.25;
        white.x *= if place == 6 { 1.9 } else { 1.25 };
    }
    s.put(2, white);
    s.put(3, red);
    s.put(4, (way, way * 2.9 / 0.4, ss(6.3, 6.6, u) * on(place == 5) * (1.0 - ss(12.4, 13.2, u)), on(place == 3 || place == 4)));
    // The others, only there to be overtaken: blue, green, yellow.
    for i in 0..3 {
        let n = i as f32;
        let car = match place {
            0 => v4(-0.86 - 0.60 * n - 0.10 * ss(9.0, 14.0, t) * (n + 1.0), if i % 2 == 0 { near_ } else { far_ }, 0.36, 0.0),
            1 => v4(-1.5 - 0.9 * n + 0.10 * (u + n).sin(), if i % 2 == 0 { far_ } else { near_ }, 0.35, 0.0),
            3 => v4(1.5 - 0.56 * (u - 0.3 - 3.0 * n), far_ + 0.012 * (i % 2) as f32, 0.36, 0.0),
            7 => v4(-1.5 - 0.9 * n + wob(n), far_, 0.34, 0.0),
            _ => v4(99.0, 0.0, 1.0, 0.0),
        };
        s.put(5 + i, car);
    }
    // The red lights go on one by one, and out all at once. Sparks from the floor of the car.
    s.put(8, (if t < 8.2 { ((t - 2.2) / 1.1).clamp(0.0, 5.0).floor() } else { 0.0 }, on(t > 8.2), 0.0, 0.0));
    let (a, b) = (play(SENNA, t, 0.46), play(PROST, t, 0.44));
    let seen = on(place == 8);
    let (ja, jb) = (a.put(s, 14, seen, 0.0), b.put(s, 25, seen, 1.0));
    let _ = jb;
    // Who stands on the third step, and the mechanics in the pits.
    let mate = Body { pose: cheer(t + 0.4), at: v2(0.34, G + 0.07), face: -1.0, size: 0.42, spin: 0.0 };
    mate.put(s, 36, seen, 2.0);
    for i in 0..2 {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let (pits, push) = (place == 6, place == 5);
        let busy = during(u, 3.0, 8.4, 0.6);
        let b = if pits {
            Body { pose: stand(t).mix(kneel(t), busy), at: v2(0.02 + side * lerp(0.74, 0.56, busy), G), face: -side, size: 0.40, spin: 0.0 }
        } else {
            // They push him, and he starts again.
            let k = ss(9.6, 11.6, u);
            Body { pose: if k < 1.0 { run(t + i as f32) } else { push_(t + i as f32 * 0.3) }, at: v2(lerp(-1.3, white.x - 0.52 - 0.13 * i as f32, k).min(0.35), G), face: 1.0, size: 0.38, spin: 0.0 }
        };
        b.put(s, 47 + i * 11, on(pits || push && u > 8.5 && u < 15.0), 3.0);
    }
    let mut bits = vec![];
    if speed > 2.5 && !matches!(place, 3 | 4) {
        // Titanium on tarmac: whole fans of sparks, now from one, now from the other.
        for i in 0..40 {
            let n = i as f32;
            let q = t * 2.6 + h11(n * 3.1);
            let (l, id) = (frac(q), q.floor() * 41.0 + n);
            let (car, lit) = if i % 2 == 0 { (white, ss(0.35, 0.6, n1(t * 1.3 + 3.0))) } else { (red, ss(0.35, 0.6, n1(t * 1.1 + 40.0))) };
            if lit < 0.05 {
                continue;
            }
            let o = v2(car.x - 0.90 * car.z, car.y + 0.012) + v2(-(0.35 + 0.75 * h11(id)) * l * speed * 0.16, 0.11 * h11(id + 3.0) * l - 0.10 * l * l);
            bits.push((o, 0.03, (o, 0.0050 * (1.0 - l) * lit, 1.5).into()));
        }
    }
    if place == 5 && (6.2..9.5).contains(&u) {
        for i in 0..30 {
            let n = i as f32;
            let r = h22(v2(n, 6.2));
            let v = u - 6.2;
            let o = v2(red.x - 0.1, G + 0.05) + v2((r.x - 0.4) * 1.1, 0.2 + 0.75 * r.y) * v + v2(0.0, -0.85 * v * v);
            if o.y > G - 0.02 {
                bits.push((o, 0.03, (o, 0.006 + 0.010 * h11(n), n * 0.02).into()));
            }
        }
    }
    if place == 8 {
        // Champagne, and paper from above.
        let spray = during(t, 140.6, 147.8, 0.5);
        for i in 0..if wide { 84 } else { 52 } {
            let n = i as f32;
            if i < 26 {
                let q = t * 1.5 + h11(n * 2.9);
                let (l, id) = (frac(q), q.floor() * 27.0 + n);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let o = ja.head + v2(-0.09 + 0.20 * side * 0.4, 0.20) + v2(side * (0.15 + 0.45 * h11(id)) * l, 0.30 * l * h11(id + 1.0) - 0.42 * l * l);
                bits.push((o, 0.03, (o, 0.0085 * spray * (1.0 - 0.5 * l), 2.5).into()));
            } else {
                let q = t * (0.15 + 0.08 * h11(n)) + h11(n * 2.1);
                let (l, id) = (frac(q), q.floor() * 90.0 + n);
                let far = if wide { 3.3 } else { 1.0 };
                let o = v2(lerp(-far, far, h11(id)) + 0.05 * (l * 17.0 + n).sin(), 0.55 - 1.05 * l);
                bits.push((o, 0.03, (o, 0.011, 3.0 + 0.019 * n).into()));
            }
        }
    }
    s.sort(70, 86, 168, &bits);
}
fn way_(x: f32, a: f32, b: f32) -> f32 {
    way(a, b, x)
}
fn push_(t: f32) -> Pose {
    let a = t * 7.0;
    Pose { hip: 0.38, lean: 0.75, nod: -0.3, hands: [v2(0.27, 0.02), v2(0.26, -0.02)], feet: [v2(0.16 * a.sin() - 0.10, -0.37 + 0.05 * a.cos().max(0.0)), v2(-0.16 * a.sin() - 0.10, -0.37 + 0.05 * (-a.cos()).max(0.0))] }
}
