//! A steam train: how far it has come, the time of day, and where the camera looks.
#![allow(non_snake_case, unused_mut, unused_assignments)]

use super::*;

const VIEW: [V4; 11] = [v4(0.0, 0.0, 0.0, 0.0), v4(1.5, 0.0, 0.0, 0.0), v4(6.0, 0.34, 0.0, 1.0), v4(11.0, 0.2, -0.02, 0.9), v4(16.0, 0.0, 0.0, 0.0), v4(84.0, 0.0, 0.0, 0.0), v4(89.0, 0.05, -0.16, 0.85), v4(94.0, 0.34, -0.06, 0.95), v4(99.0, 0.0, 0.0, 0.0), v4(120.0, 0.0, 0.0, 0.0), v4(170.0, 0.0, 0.0, 0.0)];

pub fn cast(s: &mut Stage) {
    let way = s.t * 0.62;
    let lap = way % 104.0;
    let dawn = ss(39.0, 51.0, lap) * (1.0 - ss(59.0, 65.0, lap));
    let day = ss(59.0, 65.0, lap) * (1.0 - ss(74.0, 80.0, lap));
    let eve = ss(74.0, 80.0, lap) * (1.0 - ss(86.0, 91.0, lap));
    let night = sat(1.0 - dawn - day - eve);
    let blend = |n: V3, a: V3, d: V3, e: V3| n * night + a * dawn + d * day + e * eve;
    s.put(0, (way, dawn, day, eve));
    let pan = during(lap, 27.0, 38.0, 3.5) + during(lap, 45.5, 54.0, 3.0) + during(lap, 68.0, 75.5, 2.6) + during(lap, 91.5, 98.0, 2.4);
    s.put(1, (lap, night, 0.75 + 0.35 * n1(s.t * 8.1) + 0.2 * (n1(s.t * 19.0) - 0.5), 1.45 * pan));
    s.put(2, blend(v3(0.44, 0.58, 0.88), v3(1.05, 0.55, 0.29), v3(1.02, 0.88, 0.62), v3(1.15, 0.40, 0.13)));
    s.put(3, blend(v3(0.034, 0.054, 0.110), v3(0.16, 0.125, 0.19), v3(0.155, 0.19, 0.25), v3(0.135, 0.070, 0.125)));
    s.put(4, blend(v3(-0.55, 0.7, 0.45), v3(0.75, 0.35, 0.55), v3(0.25, 0.85, 0.45), v3(-0.80, 0.30, 0.50)).unit());
    let (at, near, _) = shot(&VIEW, lap / 0.62).held(s.t);
    s.put(5, (at, near, 0.0));
    let sun = v2(lerp(0.52, -0.55, ss(64.0, 78.0, lap)), lerp(-0.25, 0.06, dawn) + 0.24 * day + eve * lerp(0.30, 0.0, ss(76.0, 90.0, lap)));
    s.put(6, (sun, 1.0 - ss(18.0, 26.0, lap) + ss(99.0, 103.0, lap), 0.0));
}
