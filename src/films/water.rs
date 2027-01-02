//! The water festival: a temple at sunrise, a street where nobody stays dry, elephants in the river, and dancing fountains.

use super::figures::*;
use super::*;

const VIEW: [V4; 17] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(12.0, 0.0, 0.05, 0.25),
    v4(26.0, 0.0, -0.05, 0.25),
    v4(36.0, 0.0, 0.0, 0.0),
    v4(38.0, 0.0, 0.0, 0.0),
    v4(50.0, 0.0, -0.05, 0.25),
    v4(64.0, 0.0, 0.0, 0.0),
    v4(77.0, 0.0, 0.0, 0.0),
    v4(79.0, 0.0, 0.0, 0.0),
    v4(92.0, 0.0, 0.02, 0.15),
    v4(104.0, 0.0, 0.0, 0.0),
    v4(111.0, 0.0, 0.0, 0.0),
    v4(113.0, 0.0, 0.0, 0.0),
    v4(132.0, 0.0, 0.03, 0.10),
    v4(146.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];
const G: f32 = -0.395;

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the temple, 1 the street, 2 the river, 3 the fountains at night.
    const SETS: [f32; 3] = [37.0, 78.0, 112.0];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().map(|c| during(t, c - 0.6, c + 0.6, 0.59)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, n as f32, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let side = if wide { 2.3 } else { 1.0 };
    let mut bits = vec![];
    let mut drop = |o: V2, r: f32, h: f32| bits.push((o, r + 0.01, (o, r, h).into()));
    // A jet of water: from where, how fast, for how long it flies, and how strong it is now.
    let jets: [(V2, V2, f32, f32); 4] = match n {
        1 => {
            let fire = |a: f32, b: f32| during(frac(u / 7.3) * 7.3, a, b, 0.35);
            let x = if wide { 1.18 } else { 0.0 };
            [
                (v2(-0.47, -0.235), v2(0.86, 0.36), 0.95, fire(0.3, 3.4)),
                if u > 30.0 { (v2(0.50 - 1.13 * 0.50, G + 1.36 * 0.50), v2(-0.62, 0.26), 1.25, during(u, 31.0, 40.5, 0.6)) } else { (v2(0.48, -0.235), v2(-0.84, 0.40), 0.95, fire(3.6, 6.9)) },
                (v2(-x - 0.35, -0.235), v2(0.80, 0.52), 1.1, fire(1.6, 4.8) * on(wide)),
                (v2(x + 0.30, -0.235), v2(-0.78, 0.50), 1.1, fire(0.0, 2.6) * on(wide)),
            ]
        }
        2 => {
            let jumbo = during(u, 5.0, 11.0, 0.8) + during(u, 17.0, 22.5, 0.8) + during(u, 28.0, 33.0, 0.8);
            let calf = during(u, 11.5, 16.5, 0.6) + during(u, 23.0, 27.5, 0.6);
            [(v2(-0.30 + 1.13 * 0.60, 0.415), v2(0.34, 0.42), 1.5, jumbo), (v2(0.50 - 1.13 * 0.31, 0.02), v2(-0.42, 0.62), 1.3, calf), (v2(0.0, 0.0), v2(1.0, 1.0), 0.0, 0.0), (v2(0.0, 0.0), v2(1.0, 1.0), 0.0, 0.0)]
        }
        _ => [(v2(0.0, 0.0), v2(1.0, 1.0), 0.0, 0.0); 4],
    };
    for (i, j) in jets.iter().enumerate() {
        s.put(5 + 2 * i, (j.0, j.1));
        s.put(6 + 2 * i, (j.2, j.3, 0.0, 0.0));
        // Where it comes down it splashes.
        if j.3 > 0.05 && j.2 > 0.0 {
            for k in 0..12 {
                let m = k as f32;
                let q = t * 2.3 + h11(m * 1.9 + i as f32 * 7.0);
                let (l, id) = (frac(q), q.floor() * 13.0 + m);
                let g = h22(v2(id, i as f32));
                let end = j.0 + j.1 * (j.2 * 0.86) - v2(0.0, 0.5 * sq(j.2 * 0.86));
                drop(end + v2((g.x - 0.5) * 0.55 * l + 0.05 * (g.x - 0.5), (0.25 + 0.35 * g.y) * l - 0.75 * l * l), (0.008 + 0.014 * g.y) * (1.0 - 0.6 * l) * j.3, g.x);
            }
        }
    }
    match n {
        0 => {
            // Elephants come along the pond, one behind the other.
            s.put(2, (lerp(-1.25, 1.35, ss(9.0, 40.0, u) * 1.05) * side, u * 3.3, if wide { 4.0 } else { 3.0 }, ss(0.0, 26.0, u)));
            s.put(3, (lerp(1.3, -1.4, u / 26.0) * side, u * 5.0, 0.0, 0.0));
        }
        1 => {
            // Who plays: two with water guns, two with buckets, a child in between; more of them where there is room.
            let wind = |u: f32, a: f32| -> Body {
                // A bucket: it is swung back, and emptied.
                let q = frac((u - a) / 5.2) * 5.2;
                let low = pose(0.40, 0.25, 0.0, [-0.16, -0.20, -0.06, -0.22], [0.16, -0.40, -0.16, -0.40]);
                let high = pose(0.42, 0.10, -0.1, [0.26, 0.10, 0.22, 0.12], [0.17, -0.42, -0.19, -0.42]);
                let rest = walk(u);
                let p = rest.mix(low, during(q, 0.2, 1.5, 0.5)).mix(high, ss(1.2, 1.5, q) * (1.0 - ss(2.1, 2.9, q)));
                Body { pose: p, at: v2(0.0, 0.0), face: 1.0, size: 0.40, spin: 0.0 }
            };
            let aim = |u: f32, k: f32| pose(0.40 + 0.01 * (u * 5.0 + k).sin(), 0.10, 0.0, [0.24, -0.02 + 0.02 * (u * 2.0 + k).sin(), 0.19, 0.0], [0.17, -0.40, -0.16, -0.40]);
            let all: [(f32, f32, f32); 7] = [(-0.66, 1.0, 0.41), (0.68, -1.0, 0.41), (-0.31, 1.0, 0.39), (0.32, -1.0, 0.38), (0.01, 1.0, 0.30), (-1.72, 1.0, 0.41), (1.70, -1.0, 0.40)];
            for (i, (x, face, size)) in all.into_iter().enumerate().take(if wide { 7 } else { 5 }) {
                let k = i as f32;
                let mut b = match i {
                    2 => wind(u, 0.0),
                    3 => wind(u, 2.6),
                    4 => Body { pose: if frac(u / 9.0) < 0.55 { cheer(u) } else { jump(u).mix(tuck(u), 0.5 + 0.5 * (u * 7.0).sin()) }, at: v2(0.0, 0.0), face: 1.0, size, spin: 0.0 },
                    _ => Body { pose: aim(u, k), at: v2(0.0, 0.0), face: 1.0, size, spin: 0.0 },
                };
                // Whoever is hit, jumps.
                let hop = match i {
                    1 => during(frac(u / 7.3) * 7.3, 1.2, 3.6, 0.4),
                    0 => during(frac(u / 7.3) * 7.3, 4.5, 7.1, 0.4).max(during(u, 32.0, 40.5, 0.5)),
                    _ => 0.0,
                };
                if i < 2 {
                    b.pose = b.pose.mix(struck(u), 0.45 * hop);
                }
                b.at = v2(x + if i == 4 { 0.10 * (u * 0.9).sin() } else { 0.02 * (u * 0.8 + k).sin() }, G + 0.03 * (u * 6.0 + k).sin().abs() * hop.max(on(i == 4)));
                b.face = if i == 4 { if (u * 0.9).cos() > 0.0 { 1.0 } else { -1.0 } } else { face };
                b.size = size;
                b.put(s, 30 + 11 * i, 1.0, k);
            }
            s.put(2, (if wide { 7.0 } else { 5.0 }, 0.0, 0.0, 0.0));
            // The tuk-tuk comes by twice.
            let (a, way, paint) = if u < 16.0 { ((u - 5.0) / 7.5, 1.0, 0.0) } else { ((u - 18.0) / 7.5, -1.0, 1.0) };
            s.put(4, (lerp(-1.45, 1.5, a) * side * way, way, paint, on((0.0..1.0).contains(&a))));
            // And then somebody comes who needs no bucket.
            let x = lerp(1.6 * side.sqrt(), 0.50, ss(25.5, 30.5, u));
            s.put(3, (x, u * 4.4 * (1.0 - ss(29.5, 30.5, u)), ss(30.0, 31.2, u), on(u > 25.0)));
            // Buckets full, thrown at whoever is near.
            for b in 0..2 {
                let (x, way, off) = if b == 0 { (-0.31, 1.0, 0.0) } else { (0.32, -1.0, 2.6) };
                let q = (u - off) / 5.2;
                let (age, id) = (frac(q) * 5.2 - 1.32, q.floor());
                if (0.0..1.15).contains(&age) {
                    for k in 0..34 {
                        let m = k as f32;
                        let g = h22(v2(m * 1.3 + b as f32 * 40.0, id));
                        let v = v2(way * (0.42 + 0.62 * g.x), 0.30 + 0.62 * g.y);
                        drop(v2(x + way * 0.10, G + 0.20) + v * age - v2(0.0, 0.75 * age * age), (0.014 + 0.022 * h11(m + id)) * (1.0 - 0.35 * age), g.y);
                    }
                }
            }
        }
        2 => {
            s.put(2, (-0.30, u * 1.2, (during(u, 3.5, 11.5, 1.2) + during(u, 16.0, 23.0, 1.2) + during(u, 27.0, 33.6, 1.2)).min(1.0), 0.60));
            s.put(3, (0.50, u * 2.0, (during(u, 10.7, 17.0, 0.8) + during(u, 22.3, 28.0, 0.8)).min(1.0), 0.31));
        }
        _ => {
            // The fountains dance: waves, arrows, a curtain, all at once.
            let many = if wide { 17 } else { 9 };
            for i in 0..many {
                let k = i as f32 - (many - 1) as f32 * 0.5;
                let c = if wide { k + 3.2 } else { k };
                let wave = 0.22 + 0.15 * (u * 2.1 + c * 0.75).sin();
                let arrow = 0.42 - 0.055 * (c.abs() - 4.0 * (0.5 - 0.5 * (u * 0.8).cos())).abs();
                let curtain = 0.30 + 0.05 * (u * 5.0 + c * 2.3).sin();
                let steps = 0.44 * ((frac(u * 0.9 + 0.11 * c) * 1.25).min(1.0) * std::f32::consts::PI).sin().max(0.0);
                let (a, b, d) = (ss(9.0, 11.0, u), ss(18.0, 20.0, u), ss(27.0, 28.5, u));
                let h = lerp(lerp(lerp(wave, arrow, a), curtain, b), steps, d) * ss(1.0, 3.0, u) * (1.0 - ss(35.6, 37.4, u) * 0.7);
                let bend = lerp(0.16 * (u * 1.3 + c * 0.3).sin(), if c > 0.0 { -0.20 } else { 0.20 } * (u * 0.7).sin(), b * (1.0 - d));
                s.put(13 + i, (k * 0.205 + if wide { 0.66 } else { 0.0 }, h.max(0.015), bend, frac(u * 0.045 + c * lerp(0.035, 0.11, a * (1.0 - d)))));
            }
            s.put(2, (many as f32, 0.0, 0.0, 0.0));
        }
    }
    s.sort(107, 123, 133, &bits);
}
