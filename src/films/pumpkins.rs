//! Halloween: a hill with a house nobody lives in, and everybody who comes out tonight.

use super::*;


const VIEW: [V4; 17] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(12.0, 0.0, -0.08, 0.50),
    v4(24.0, 0.0, 0.0, 0.0),
    v4(36.0, 0.0, 0.05, 0.10),
    v4(44.0, 0.0, 0.0, 0.0),
    v4(50.0, 0.0, 0.0, 0.0),
    v4(62.0, 0.0, -0.05, 0.30),
    v4(76.0, 0.0, 0.0, 0.0),
    v4(82.0, 0.0, 0.0, 0.0),
    v4(94.0, 0.0, -0.04, 0.35),
    v4(104.0, 0.0, 0.0, 0.10),
    v4(112.0, 0.0, 0.0, 0.0),
    v4(122.0, 0.0, -0.06, 0.30),
    v4(136.0, 0.0, 0.0, 0.0),
    v4(147.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the hill and the house, 1 the graveyard, 2 the witch's kitchen, 0 again for the children and the dawn.
    const SETS: [f32; 3] = [49.0, 81.0, 113.0];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let place = [0.0, 1.0, 2.0, 0.0][n];
    let cuts = SETS.iter().map(|c| during(t, c - 0.6, c + 0.6, 0.59)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, place, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    let bolt = t / 9.7;
    let flash = on(n < 2 && h11(bolt.floor() + 3.0) > 0.35) * ((-frac(bolt) * 9.7 * 7.0).exp() + 0.7 * on(frac(bolt) * 9.7 > 0.22) * (-(frac(bolt) * 9.7 - 0.22).max(0.0) * 9.0).exp());
    s.put(1, (at, near, flash));
    let side = if wide { 2.4 } else { 1.0 };
    // One pumpkin after the other opens its eyes.
    s.put(2, (ss(4.0, 20.0, t) + on(n == 3), ss(138.0, 148.0, t), on(n == 3), 0.0));
    // The witch: twice across the sky, once round the moon.
    let w = if t < 49.0 { (t - 24.0) / 17.0 } else { (t - 128.0) / 15.0 };
    let o = v2(lerp(-1.5, 1.6, w) * side, 0.14 + 0.13 * (w * 6.5).sin());
    s.put(3, (o, (0.13 * 6.5 * (w * 6.5).cos() / (3.1 * side)).atan(), on((-0.05..1.05).contains(&w))));
    // Ghosts that come through the walls, and go again.
    for i in 0..3 {
        let k = i as f32;
        let a = t * (0.33 + 0.07 * k) + k * 2.1;
        s.put(4 + i, (v2((0.55 * (a * 0.7).sin() + (k - 1.0) * 0.35) * side.sqrt(), 0.02 + 0.14 * (a * 1.3).sin()), 0.10 + 0.03 * h11(k), during(t, 30.0 + 4.0 * k, 49.0, 2.0).max(during(u, 14.0 + 3.0 * k, 31.0, 2.0) * on(n == 1))));
    }
    // Skeletons: they rise, bow, and dance.
    for i in 0..if wide { 7 } else { 4 } {
        let k = i as f32;
        let x = [-0.52, -0.17, 0.18, 0.53, -1.25, 1.25, 2.1][i];
        s.put(7 + i, (x + 0.04 * (u * 1.5 + k).sin(), ss(2.0 + 1.4 * k, 4.5 + 1.4 * k, u), t * 6.2 + k * if i % 2 == 0 { 0.0 } else { std::f32::consts::PI }, k));
    }
    s.put(14, (if wide { 7.0 } else { 4.0 }, ss(3.0, 24.0, u), ss(22.0, 23.0, u) * (1.0 - ss(26.0, 30.0, u)), (u / 4.6).floor()));
    // Who rings at the door tonight.
    for i in 0..4 {
        let k = i as f32;
        let x = lerp((-1.3 - 0.24 * k) * side, 0.34 - 0.21 * k, ss(1.0, 12.5, u)) + 2.0 * side * ss(18.5 + 0.6 * k, 27.0 + 0.6 * k, u);
        s.put(15 + i, (x, 1.0 - ss(11.0, 13.0, u) + ss(18.5 + 0.6 * k, 19.0 + 0.6 * k, u), t * 9.0 + k * 1.9, k));
    }
    let mut bits = vec![];
    if n != 2 {
        for i in 0..if wide { 40 } else { 18 } {
            let k = i as f32;
            let out = if n == 0 { 21.0 } else if n == 1 { 50.0 } else { 114.0 } + 2.5 * h11(k * 1.3);
            let v = t - out;
            if v < 0.0 {
                continue;
            }
            // Bats burst out of the tower, and then circle.
            let a = v * (0.9 + 0.5 * h11(k)) + k * 2.4;
            let r = 0.30 + 0.60 * h11(k + 4.0);
            let o = lerp(v2(0.34, 0.20), v2(r * a.cos() * side.sqrt() * 1.4, 0.16 + 0.24 * r * (a * 1.3).sin()), ss(0.0, 2.2, v)) + v2(0.0, 0.02 * (v * 7.0).sin());
            bits.push((o, 0.07, (o, (0.026 + 0.022 * h11(k + 9.0)) * if n == 3 { 1.0 - ss(138.0, 145.0, t) } else { 1.0 }, t * (13.0 + 4.0 * h11(k)) + k).into()));
        }
    } else {
        for i in 0..40 {
            let k = i as f32;
            let q = t * (0.35 + 0.3 * h11(k)) + h11(k * 1.9);
            let (l, id) = (frac(q), q.floor() * 41.0 + k);
            let o = v2((h11(id) - 0.5) * 0.44 + 0.05 * (l * 9.0 + k).sin(), -0.10 + 0.52 * l);
            bits.push((o, 0.04, (o, (0.006 + 0.016 * h11(id + 3.0)) * (1.0 - l * 0.6), 2000.0 + l).into()));
        }
    }
    s.sort(20, 38, 210, &bits);

}
