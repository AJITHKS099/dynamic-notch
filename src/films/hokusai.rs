//! Hokusai's prints: what moves on each of them.
#![allow(non_snake_case, unused_mut, unused_assignments)]

use super::*;
use std::f32::consts::PI;

const GREAT: [V4; 9] = [v4(-9.0, 0.42, -0.16, 1.15), v4(1.0, 0.42, -0.16, 1.10), v4(7.0, 0.24, -0.08, 0.55), v4(12.0, 0.30, -0.17, 1.15), v4(16.5, 0.08, -0.08, 0.40), v4(20.5, 0.10, 0.17, 1.20), v4(23.0, 0.16, 0.16, 1.10), v4(27.0, 0.0, 0.0, 0.0), v4(40.0, 0.0, 0.0, 0.0)];
const RED: [V4; 7] = [v4(0.0, -0.22, -0.20, 0.95), v4(5.0, -0.10, -0.12, 0.80), v4(10.5, 0.24, 0.20, 1.15), v4(13.5, 0.26, 0.24, 1.20), v4(18.5, 0.02, 0.06, 0.25), v4(21.5, 0.0, 0.0, 0.0), v4(30.0, 0.0, 0.0, 0.0)];
const STORM: [V4; 8] = [v4(0.0, -0.10, 0.25, 1.25), v4(4.2, -0.10, 0.22, 1.05), v4(8.0, 0.02, -0.17, 0.80), v4(11.5, 0.36, -0.29, 1.30), v4(15.5, 0.44, -0.29, 1.25), v4(19.0, 0.02, -0.02, 0.15), v4(21.5, 0.0, 0.0, 0.0), v4(30.0, 0.0, 0.0, 0.0)];
const GUST: [V4; 9] = [v4(0.0, 0.02, -0.27, 1.10), v4(4.6, 0.03, -0.26, 1.00), v4(7.5, 0.16, -0.17, 0.80), v4(11.0, 0.44, 0.05, 0.65), v4(14.0, -0.50, 0.06, 0.60), v4(17.0, -0.42, 0.0, 0.55), v4(21.0, 0.0, -0.14, 0.45), v4(23.5, 0.0, 0.0, 0.0), v4(30.0, 0.0, 0.0, 0.0)];
const BRIDGE: [V4; 9] = [v4(0.0, 0.12, 0.00, 0.45), v4(4.5, -0.55, -0.20, 0.80), v4(8.5, -0.45, -0.24, 1.05), v4(13.0, 0.02, -0.24, 1.00), v4(16.5, 0.30, 0.10, 1.00), v4(19.0, 0.38, 0.14, 0.90), v4(22.0, 0.0, 0.0, 0.0), v4(23.0, 0.0, 0.0, 0.0), v4(30.0, 0.0, 0.0, 0.0)];
const SNOW: [V4; 8] = [v4(0.0, -0.54, -0.25, 1.35), v4(4.5, -0.46, -0.24, 1.20), v4(8.5, 0.18, 0.06, 0.55), v4(11.5, 0.34, 0.06, 0.70), v4(15.5, 0.10, -0.27, 1.05), v4(18.5, -0.24, -0.24, 0.95), v4(21.5, 0.0, 0.0, 0.0), v4(30.0, 0.0, 0.0, 0.0)];

/// When each sheet begins.
const PAGE: [f32; 7] = [0.0, 33.0, 56.0, 79.0, 104.0, 128.0, 150.0];
const SEA0: f32 = -0.300;

/// A swell on its way: its middle, height, lean and curl.
fn swell(q: f32, big: f32) -> [f32; 4] {
    let up = ss(0.04, 0.46, q) * (1.0 - ss(0.60, 0.92, q));
    [lerp(-1.50, 0.88, q), 0.055 + 0.60 * up * big, 0.24 * ss(0.18, 0.50, q) * (1.0 - 0.4 * ss(0.62, 0.9, q)), ss(0.26, 0.50, q) * (1.0 - ss(0.60, 0.78, q)) * ss(0.45, 0.95, big)]
}
/// The water's height under a swell, without its curl: long behind, steep in front.
fn bell(x: f32, s: &[f32; 4]) -> f32 {
    let x = x - s[0];
    s[1] * if x < 0.0 { -sq(x / 0.50) } else { -sq(x / (0.235 + 0.10 * (1.0 - s[3]))) }.exp()
}

/// What moves on sheet `n`, `u` seconds after it began.
fn sheet(s: &mut Stage, n: usize, u: f32, k: usize) {
    let (time, wide) = (s.t, s.wide());
    let keys: [&[V4]; 6] = [&GREAT, &RED, &STORM, &GUST, &BRIDGE, &SNOW];
    let (at, near, _) = shot(keys[n], u).held(time);
    s.put(k, (at, near, u));
    match n {
        0 => {
            // First a swell that only lifts the boats; then the great one, which comes up slowly, hangs, and breaks.
            let e = sat((u - 8.0) / 14.0);
            let great = swell(0.48 * e * (2.0 - e) + 0.10 * sat((u - 16.0) / 14.0) + 0.30 * sq(sat((u - 29.5) / 4.0)), 1.04);
            let waves = [swell(sat((u + 1.0) / 17.0), 0.66), great];
            for (i, w) in waves.iter().enumerate() {
                s.put(k + 1 + i, (w[0], w[1], w[2], w[3]));
                let r = 0.225 * w[3] * sat(w[1] / 0.55) + 0.001;
                let c = v2(w[0] + w[2] + 0.150 + 0.035 * w[3], SEA0 + w[1] - r * 1.18);
                let seed = if i == 0 { 1.7 } else { 4.1 };
                // Spray: dots flung from the crest, falling in an arc.
                for j in 0..26 {
                    let h = h22(v2(j as f32, 3.0 + seed));
                    let q = time * (0.20 + 0.13 * h.x) + h.y;
                    let (life, id) = (frac(q), q.floor() + j as f32 * 9.1);
                    let from = c + V2::at(PI * lerp(0.62, 0.10, h11(id))) * (r + 0.06);
                    let o = from + v2((0.06 + 0.34 * h11(id + 4.0)) * life, (0.06 + 0.16 * h11(id + 6.0)) * life - 0.40 * life * life);
                    s.put(k + 6 + i * 26 + j, (o, (0.0060 + 0.0070 * h11(id + 8.0)) * w[3], ss(0.0, 0.08, life) * ss(1.0, 0.8, life)));
                }
            }
            // Boats ride low in the trough; the great ones roll over them, and they come up again behind.
            let level = |x: f32| SEA0 + bell(x, &waves[0]) + bell(x, &waves[1]) + 0.018 * (x * 7.0 - time * 1.1).sin() + 0.010 * (x * 15.0 + time * 1.6).sin();
            for (i, (x, up)) in [(0.66 + 0.03 * (time * 0.3).sin(), 0.044), (0.08 + 0.05 * (time * 0.23).sin(), 0.030)].into_iter().enumerate() {
                let tilt = ((level(x + 0.07) - level(x - 0.07)) / 0.14).clamp(-0.42, 0.42);
                s.put(k + 4 + i, (v2(x, level(x).min(-0.150) + up), V2::at(tilt)));
            }
        }
        1 => {
            // Cranes pass over in the early light.
            let (from, speed) = if wide { (-2.9, 0.33) } else { (-1.35, 0.175) };
            for i in 0..6 {
                let m = i as f32;
                s.put(k + 1 + i, (from + (u - 7.0) * speed - 0.105 * m, 0.17 + 0.060 * (m * 2.1).sin() + 0.02 * (u + m).sin(), (u * 4.2 + m * 0.9).sin(), 0.0));
            }
        }
        2 => {
            // Lightning, cut like a crack into the dark foot of the mountain.
            let (b, id) = (frac(u / 3.3) * 3.3, (u / 3.3).floor());
            let flash = if u >= 0.5 { (-b * 3.2).exp() + if b >= 0.396 { 0.7 * (-(b - 0.396) * 5.0).exp() } else { 0.0 } } else { 0.0 };
            s.put(k + 1, (flash, lerp(-0.10, 0.66, sat((u - 8.5) / 8.0)), 0.0, 0.0));
            let (mut a, mut fork) = (v2(-0.10 + (frac(id * 0.382 + 0.12) - 0.5) * 0.66, -0.02), 8);
            for i in 0..8 {
                let (m, side) = (i as f32, if i % 2 == 1 { 1.0 } else { -1.0 });
                let e = a + v2(side * (0.045 + 0.10 * h11(id * 7.0 + m)) + 0.030, -0.045 - 0.030 * h11(id * 3.0 + m));
                s.put(k + 2 + i, (a, e));
                s.put(k + 16 + i, (0.0052 * (1.0 - m / 9.0), 0.0, 0.0, 0.0));
                if matches!(i, 2 | 4 | 5) {
                    let g = e + v2(-side * 0.15, -0.055);
                    for (p, q) in [(e, g), (g, g + v2(side * 0.06, -0.05))] {
                        s.put(k + 2 + fork, (p, q));
                        s.put(k + 16 + fork, (0.0026, 0.0, 0.0, 0.0));
                        fork += 1;
                    }
                }
                a = e;
            }
        }
        3 => {
            // Papers out of her robe, a hat, leaves.
            let g = 0.25 + 0.75 * ss(4.5, 6.0, u);
            let gone = (u - 5.4).max(0.0);
            s.put(k + 1, (v2(0.28 + 0.20 * gone, -0.145 + 0.17 * gone - 0.016 * gone * gone), -gone * 2.6, on(gone > 0.0)));
            for i in 0..24 {
                let m = i as f32;
                let since = u - 5.2 - 0.16 * m;
                let (t, h) = (since % 7.5, h22(v2(m, 1.9 + (since / 7.5).floor())));
                let o = v2(-0.18 + 0.16 * t + 0.12 * t * h.x + 0.05 * (t * 4.0 + m).sin(), -0.27 + 0.16 * t * (0.35 + h.y) - 0.012 * t * t + 0.06 * (t * 2.3 + m).sin());
                let a = t * (3.0 + 4.0 * h.x) + m;
                s.put(k + 20 + i, (if since < 0.0 { v2(99.0, 0.0) } else { o }, a, (a * 0.8).cos().abs()));
            }
            for i in 0..14 {
                let m = i as f32;
                let l = frac(u * 0.22 + h11(m));
                let (from, far) = if wide { (-2.4, 5.4) } else { (-0.6, 1.9) };
                let x = if g < 0.3 { 99.0 } else { from + far * l };
                s.put(k + 2 + i, (x, 0.22 * h11(m + 3.0) - 0.02 + 0.10 * (l * 9.0 + m).sin(), u * 5.0 + m, 0.0));
            }
        }
        4 => {
            // Who crosses the bridge, and the boat under it.
            for i in 0..7 {
                let m = i as f32;
                let dir = if i % 2 == 1 { 1.0 } else { -1.0 };
                let x = (frac(u * (0.030 + 0.006 * h11(m)) + h11(m * 2.3)) * 2.6 - 1.3) * dir;
                s.put(k + 1 + i, (x, 0.175 - 0.235 * x * x, dir, (u * 5.0 + m).sin()));
            }
            let far = if wide { 2.8 } else { 1.3 };
            s.put(k + 8, (lerp(-far, far, sat((u - 3.0) / 20.0)), -0.335 + 0.006 * (u * 1.3).sin(), 0.0, 0.0));
        }
        _ => {
            // A boatman poles his boat home; two ravens in the white.
            let from = if wide { 2.6 } else { 1.25 };
            s.put(k + 1, (lerp(from, -0.32, sat((u - 7.0) / 14.0)), -0.392 + 0.005 * (u * 1.4).sin(), 0.0, 0.0));
            for i in 0..2 {
                let m = i as f32;
                let a = u * 0.55 + m * 2.6;
                s.put(k + 2 + i, (0.30 + 0.42 * a.sin() + 0.1 * m, 0.22 + 0.08 * (a * 2.0).sin(), (u * 5.0 + m).sin(), 0.0));
            }
        }
    }
}

pub fn cast(s: &mut Stage) {
    let t = s.t % 150.0;
    let n = PAGE[1..6].iter().filter(|p| t >= **p).count();
    let (left, next) = (PAGE[n + 1] - t, (n + 1) % 6);
    // A broad wet brush wipes from one sheet to the next.
    let edge = s.half + 0.40;
    let brush = if left < 1.5 { lerp(-edge, edge, 1.0 - left / 1.5) } else { -9.0 };
    s.put(0, (n as f32, next as f32, brush, 0.0));
    // The great wave has already begun to rise when its sheet appears.
    sheet(s, n, t - PAGE[n], 4);
    if left < 1.5 {
        sheet(s, next, if next == 0 { -left } else { 0.0 }, 124);
    }
}
