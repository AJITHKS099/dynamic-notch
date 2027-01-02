//! The campfire: its light, the sky above it, and who comes by.
#![allow(non_snake_case, unused_mut, unused_assignments)]

use super::*;

const VIEW: [V4; 24] = [v4(0.0, 0.0, 0.0, 0.0), v4(5.0, -0.05, -0.03, 0.15), v4(8.5, -0.22, -0.25, 1.15), v4(13.0, -0.20, -0.23, 1.10), v4(18.0, -0.12, -0.10, 0.60), v4(23.0, 0.0, 0.0, 0.05), v4(28.0, -0.36, -0.17, 1.25), v4(36.0, -0.33, -0.15, 1.15), v4(41.0, -0.12, 0.06, 0.55), v4(46.0, 0.05, 0.16, 0.60), v4(51.5, 0.50, -0.14, 0.85), v4(58.0, 0.10, -0.03, 0.15), v4(65.0, 0.33, -0.17, 1.10), v4(79.5, 0.29, -0.17, 1.20), v4(82.5, 0.42, -0.08, 0.65), v4(87.0, 0.12, 0.14, 0.70), v4(95.0, 0.12, 0.12, 0.60), v4(100.0, 0.0, 0.0, 0.05), v4(106.0, 0.34, -0.18, 1.00), v4(113.0, 0.46, -0.20, 1.20), v4(119.0, -0.10, -0.27, 1.50), v4(125.0, -0.10, -0.18, 1.10), v4(131.0, 0.10, 0.03, 0.20), v4(150.0, 0.0, 0.0, 0.0)];
const MORNING: [V4; 4] = [v4(131.0, 0.10, 0.03, 0.20), v4(135.0, 0.13, -0.22, 1.25), v4(141.0, 0.17, -0.21, 1.15), v4(147.0, 0.0, 0.0, 0.0)];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let (at, near, _) = if t < 131.0 { shot(&VIEW, t) } else { shot(&MORNING, t.min(146.9)) }.held(time);
    s.put(3, (at, near, 0.0));
    let dusk = 1.0 - ss(0.0, 21.0, t) + ss(145.0, 150.0, t);
    let dawn = ss(119.0, 138.0, t) * (1.0 - ss(143.5, 149.0, t));
    let fire = (ss(8.5, 11.0, t) * 0.35 + ss(13.0, 22.0, t) * 0.65 - 0.78 * ss(97.0, 119.0, t) - 0.22 * ss(126.0, 138.0, t)).max(0.0);
    s.put(0, (t, dusk, dawn, fire));
    // The logs settle now and then: the fire flares up and throws sparks.
    let cracks = [27.5, 46.0, 62.0, 80.6, 93.0, 112.0];
    let (nth, crack) = cracks.iter().enumerate().filter(|c| t > *c.1).next_back().map_or((0, 99.0), |(i, c)| (i, t - c));
    let flare = ss(0.0, 0.10, crack) * (-crack * 1.5).exp() * ss(0.1, 0.4, fire);
    let light = (0.80 + 0.22 * n1(time * 7.3) + 0.16 * (n1(time * 17.1) - 0.5) + 0.45 * flare) * ss(0.0, 0.55, fire);
    let moon = ss(66.0, 92.0, t) * (1.0 - ss(120.0, 134.0, t));
    s.put(1, (light, flare, moon, light.max(ss(100.0, 115.0, t) * (1.0 - ss(132.0, 142.0, t)) * (0.65 + 0.2 * n1(time * 2.0)))));
    s.put(2, (v3(0.085, 0.050, 0.070) * dusk + v3(0.34, 0.215, 0.165) * dawn + v3(0.012, 0.018, 0.030) * moon, crack));

    // Falling stars: single ones, and a whole shower after eighty-two seconds.
    let (many, night) = (ss(82.0, 85.0, t) * (1.0 - ss(96.0, 99.0, t)), (1.0 - dusk) * (1.0 - dawn));
    let sky = if wide { 2.4 } else { 0.75 };
    for i in 0..5 {
        let n = i as f32;
        let per = if i > 0 { 1.9 + 0.37 * n } else { 11.3 };
        let q = (t + n * 3.1) / per;
        let (l, id) = (frac(q) * per, q.floor() + n * 31.0);
        let from = v2(lerp(-sky, sky, h11(id + 3.0)), 0.20 + 0.30 * h11(id + 8.0));
        let dir = if i > 0 { v2(-0.80, -0.42) } else { v2(if h11(id) > 0.5 { 0.8 } else { -0.8 }, -0.38) }.unit();
        s.put(4 + i, (from + dir * (l * 1.1 - 0.28).max(0.0), from + dir * (l * 1.1)));
        let seen = l <= 0.8 && (i == 0 || many >= 0.5) && night >= 0.5;
        s.put(9 + i, (if seen { ss(0.75, 0.1, l) } else { 0.0 }, 0.0, 0.0, 0.0));
    }
    // The moon comes up behind the wood; an owl crosses it.
    let o = (t - 87.0) / 6.5;
    let side = if wide { 2.9 } else { 1.15 };
    let owl = if o > 0.0 && o < 1.0 { v2(lerp(side, -side, o), 0.20 + 0.05 * (o * 7.0).sin()) } else { v2(99.0, 0.0) };
    s.put(14, (v2(0.27 + 0.0016 * (t - 66.0), lerp(-0.25, 0.29, ss(64.0, 100.0, t))), owl));
    for b in 0..4 {
        let n = b as f32;
        let (from, speed) = if wide { (-3.0, 0.42) } else { (-1.3, 0.19) };
        s.put(17 + b, (from + (t - 130.0) * speed - 0.045 * n, 0.22 + 0.020 * (t + n).sin() - 0.028 * (n - 1.5).abs(), (t * 9.0).sin() * 0.022 * ss(0.1, 0.3, frac(o * 3.0)), 0.0));
    }
    // A deer steps out between the trees, grazes, and bolts when the logs crack.
    let (come, flee) = (ss(62.0, 69.0, t), (t - 80.8).max(0.0));
    let graze = ss(70.0, 71.2, t) * (1.0 - ss(74.5, 75.3, t)) + ss(77.0, 78.0, t) * (1.0 - ss(80.5, 80.8, t));
    let hop = if flee >= 0.01 { 0.075 * (flee * 5.5).sin().abs() } else { 0.0 };
    let run = if flee > 0.0 { flee * 1.4 } else if come < 1.0 { come * 2.2 } else { 0.0 };
    s.put(15, (lerp(0.44, 0.215, come) + 0.55 * flee + 0.5 * flee * flee, -0.276 + hop, graze, run));
    let flies = if wide { 26 } else { 11 };
    let glow = during(t, 22.0, 58.0, 5.0);
    let there = if t > 61.0 && t < 84.0 { ss(61.0, 62.5, t) * if wide { 1.0 - ss(83.2, 84.0, t) } else { 1.0 - ss(82.2, 83.5, t) } } else { 0.0 };
    s.put(16, (there, if flee > 0.0 { 1.0 } else { -1.0 }, if glow > 0.0 { flies as f32 } else { 0.0 }, 0.0));

    // Sparks, carried up and winking out; fireflies under the trees; what flies when a log cracks.
    let hearth = v2(-0.12, -0.335);
    for i in 0..11 {
        let n = i as f32;
        let q = time * (0.27 + 0.25 * h11(n + 5.5)) + h11(n * 3.7);
        let (l, id) = (frac(q), q.floor() * 11.0 + n);
        let o = hearth + v2((h11(id) - 0.5) * 0.16 + ((l * 7.0 + id).sin() * 0.05 + (h11(id + 2.0) - 0.5) * 0.38) * l, 0.10 + l * (0.45 + 0.32 * h11(id + 1.0)) * (0.4 + 0.6 * fire));
        let lit = (1.0 - l) * (0.55 + 0.45 * (time * 23.0 + id).sin()) * on(h11(id + 5.0) <= fire * 1.1 - 0.05);
        s.put(21 + i, (o, lit, 0.0));
    }
    for i in 0..flies {
        let n = i as f32;
        let far = if i < 11 { 0.45 + 0.5 * h11(n + 1.0) } else { 0.9 + 2.0 * h11(n + 1.0) };
        let o = v2(if h11(n + 3.0) > 0.5 { far } else { -far } + 0.07 * (time * 0.6 + n).sin(), -0.20 + 0.18 * h11(n + 9.0) + 0.04 * (time * 0.9 + n * 2.0).sin());
        s.put(48 + i, (o, glow * ss(0.35, 0.9, (time * (1.0 + 0.4 * h11(n)) + n * 4.0).sin()), 0.0));
    }
    if crack < 2.2 {
        for i in 0..16 {
            let id = (nth * 16 + i) as f32;
            let (a, v, u) = ((h11(id) - 0.5) * 2.3, 0.28 + 0.42 * h11(id + 3.3), crack * (0.75 + 0.5 * h11(id + 7.1)));
            let o = hearth + v2(a.sin() * v * (1.0 - (-1.6 * u).exp()) * 0.9, 0.08 + a.cos() * v * (1.0 - (-1.9 * u).exp()) - 0.05 * u * u + 0.03 * (u * 9.0 + id).sin());
            s.put(32 + i, (o, sat(1.25 - u * 0.8), 0.0));
        }
    }
    // The wood, from the farthest tree to the nearest. To both sides it goes on.
    let mut wood = vec![];
    for i in 0..if wide { 14 * 3 } else { 14 } {
        let (n, block) = ((i / if wide { 3 } else { 1 }) as f32, if wide { i % 3 } else { 1 });
        let id = n + (block as f32 - 1.0) * 37.0;
        let (r, far) = (h11(id + 1.3), 1.0 - n / 14.0);
        let x = -1.12 + 2.3 * frac(n * 0.618 + 0.1 + (block as f32 - 1.0) * 0.27);
        let open = if block != 1 { 1.0 } else if (x + 0.07).abs() < 0.36 { 0.60 } else if (x - 0.52).abs() < 0.2 { 0.7 } else { 1.0 };
        let h = (0.32 + 0.36 * r) * (1.0 - 0.35 * far) * open;
        let x = x + (block as f32 - 1.0) * 2.3;
        wood.push((v2(x, 0.0), 0.28 * h, (x, h, far, id).into()));
    }
    s.sort(76, 92, 160, &wood);
}
