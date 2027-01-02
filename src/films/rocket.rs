//! The rocket: how far it has come, and where everything is that it meets.

use super::*;
use std::f32::consts::PI;

/// (second, how far along): 0 on the pad, 44 on the Moon.
const WAY: [V2; 10] = [v2(6.0, 0.0), v2(16.0, 10.0), v2(26.0, 20.0), v2(45.0, 24.0), v2(62.0, 33.0), v2(73.0, 44.0), v2(99.0, 44.0), v2(111.0, 33.0), v2(123.0, 19.0), v2(134.0, 0.0)];
/// It lands on the Moon, lifts off again, and is back.
const LAND: f32 = 73.0;
const LIFT: f32 = 99.0;
const BACK: f32 = 134.0;
const VIEW: [V4; 21] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(1.0, 0.0, 0.0, 0.0),
    v4(5.0, -0.05, 0.05, 0.35),
    v4(8.5, 0.0, 0.0, 0.0),
    v4(29.0, 0.0, 0.0, 0.0),
    v4(34.0, 0.28, 0.14, 0.55),
    v4(40.0, 0.3, 0.12, 0.6),
    v4(44.0, 0.0, 0.0, 0.0),
    v4(70.0, 0.0, 0.0, 0.0),
    v4(75.0, 0.22, -0.2, 1.25),
    v4(79.5, 0.46, -0.19, 1.45),
    v4(83.0, 0.26, -0.18, 1.1),
    v4(87.0, -0.3, -0.17, 0.95),
    v4(92.0, -0.6, -0.24, 1.35),
    v4(96.5, -0.1, -0.14, 0.7),
    v4(100.0, 0.0, 0.0, 0.0),
    v4(135.0, 0.0, 0.0, 0.0),
    v4(139.5, 0.2, -0.2, 1.15),
    v4(144.5, 0.22, -0.2, 1.3),
    v4(148.5, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

/// It starts slowly, coasts, and comes to rest softly.
fn along(t: f32) -> f32 {
    let Some(i) = WAY[..9].iter().rposition(|w| t >= w.x).filter(|_| t < WAY[9].x) else { return 0.0 };
    let (a, b) = (WAY[i], WAY[i + 1]);
    let rise = |a: V2, b: V2| (b.y - a.y) / (b.x - a.x);
    let from = match i {
        0 => 1.0,
        5 | 6 => 0.0,
        _ => rise(WAY[i - 1], b),
    };
    let to = match i {
        4 | 5 | 8 => 0.0,
        _ => rise(a, WAY[i + 2]),
    };
    let w = b.x - a.x;
    let u = (t - a.x) / w;
    lerp(a.y, b.y, u * u * (3.0 - 2.0 * u)) + w * (from * u * sq(1.0 - u) - to * u * u * (1.0 - u))
}

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let (way, home) = (along(t), on(t >= LIFT - 6.0));
    let out = ss(4.3, 5.4, t) * (1.0 - ss(24.0, 26.0, t)) + 0.55 * during(t, 41.5, 46.5, 1.0) + ss(63.5, 65.0, t) * (1.0 - ss(LAND - 0.4, LAND + 0.1, t));
    let back = ss(LIFT - 1.1, LIFT - 0.2, t) * (1.0 - ss(LIFT + 7.0, LIFT + 9.0, t)) + ss(BACK - 7.2, BACK - 6.2, t) * (1.0 - ss(BACK - 0.4, BACK + 0.1, t));
    let thrust = out + back;
    let tilt = if home > 0.5 { -1.25 * ss(LIFT + 3.0, LIFT + 8.0, t) * (1.0 - ss(BACK - 13.0, BACK - 8.0, t)) } else { 1.25 * ss(13.0, 23.0, t) * (1.0 - ss(61.0, 66.0, t)) };
    s.put(0, (t, way, home, thrust));
    s.put(1, (tilt, t - LAND, 0.0, 0.0));

    // Heights over the Earth and over the Moon, and the air there is.
    let (e, m) = (0.14 * way * way, 0.006 * sq(44.0 - way));
    let air = (-e * 0.11).exp() * on(way <= 30.0);
    let cam = shot(&VIEW, t).held(time);
    s.put(2, (cam.0, cam.1, air));
    let z = lerp(0.585, 0.47, ss(1.0, 14.0, way) * (1.0 - ss(36.0, 42.0, way)));
    let (belt, dock) = (during(t, 47.0, 63.0, 2.5), 1.0 - during(t, 29.0, 42.0, 3.0));
    let far = 1.0 - ss(36.0, 43.0, way);
    let mut at = v2(
        0.03 + 0.05 * (time * 0.31).sin() * ss(4.0, 14.0, way) * far * dock + belt * 0.10 * (t * 0.8).sin(),
        lerp(if way >= 22.0 { 0.012 } else { 0.010 }, 0.085, ss(0.0, 5.0, way) * (1.0 - ss(38.0, 43.5, way))) - 0.075 * ss(10.0, 18.0, way) * (1.0 - ss(36.0, 41.0, way)),
    );
    at.y += (0.012 * (time * 0.9).sin() * dock + belt * 0.085 * (t * 1.13).sin()) * ss(6.0, 14.0, way) * (1.0 - ss(36.0, 42.0, way));
    at += v2(n1(time * 31.0) - 0.5, n1(time * 29.0 + 7.0) - 0.5) * 0.010 * thrust * (0.35 + 0.65 * air);
    let foot = at.y - 0.5 * z - 0.072 * z;
    s.put(3, (at, z, foot));
    let (fire, flood) = (thrust * (0.9 + 0.2 * n1(time * 23.0)), 1.0 - ss(4.0, 6.0, t) + ss(BACK + 1.0, BACK + 3.0, t));
    // In a wide picture the Moon is larger, so that there is ground everywhere.
    let round = if wide { 15.0 } else { 3.0 };
    s.put(4, (fire, flood, round, 0.0));

    // The Earth falls behind: first its edge below, then a blue ball.
    let u = sat((way - 15.0) / 21.0);
    let a = lerp(-PI / 2.0, -PI * 0.93, ss(0.22, 1.0, u));
    let r = lerp((if wide { 7.0f32 } else { 3.2 }).ln(), 0.105f32.ln(), ss(0.16, 1.0, u)).exp();
    let gap = lerp(lerp(1.3, 0.36, ss(0.0, 0.26, u)), 0.86, ss(0.3, 1.0, u));
    let o = lerp(V2::at(a) * (r + gap), v2(-0.50, 0.24), ss(36.0, 43.0, way));
    let night = ss(LIFT + 1.0, LIFT + 13.0, t);
    s.put(5, (o, r, night));
    // Home again: fireworks over the tower, and along the whole coast.
    let bursts = if t > BACK + 2.5 { if wide { 16 } else { 7 } } else { 0 };
    s.put(6, (lerp(v3(0.55, 0.62, 0.45), v3(-0.80, 0.10, -0.42), night).unit(), bursts as f32));
    for i in 0..bursts {
        let n = i as f32;
        let u = t - BACK - 2.6 - if wide { n * 0.80 } else { n * 1.75 };
        let x = if wide { lerp(-1.9, 3.0, frac(n * 0.618 + 0.35)) } else { lerp(-0.80, 0.85, h11(n * 3.7 + 1.0)) };
        s.put(14 + i, (if (0.0..=3.2).contains(&u) { v2(x, 0.10 + 0.24 * h11(n + 4.0)) } else { v2(99.0, 0.0) }, u, 0.0));
    }
    // The Moon: a bright dot, a ball, and then the ground.
    let u = sat((way - 18.0) / 20.0);
    let a = lerp(0.30, -PI / 2.0, ss(0.2, 0.95, u));
    let r = lerp(0.024f32.ln(), round.ln(), u.powf(1.25)).exp();
    let gap = lerp(lerp(0.80, 0.46, ss(0.05, 0.5, u)), m.min(0.4) - foot, ss(0.55, 0.95, u));
    s.put(7, (V2::at(a) * (r + gap), r, u));

    // The light on the rocket: of the sun, of the evening sky at home, of the floodlights, of the Moon's ground.
    let near = on(way <= 22.0);
    let from = v3(0.72, 0.42, 0.50).unit();
    let l = v2(from.x, from.y).turn(tilt);
    s.put(8, v3(l.x, l.y, from.z));
    s.put(9, lerp(v3(1.55, 1.45, 1.30), v3(0.62, 0.36, 0.36), near * (-e * 0.07).exp()));
    let all = lerp(v3(0.030, 0.038, 0.060), v3(0.055, 0.050, 0.095), near * (-e * 0.09).exp());
    let heat = home * ss(17.0, 12.0, way) * ss(5.5, 9.0, way);
    s.put(10, (all + v3(0.58, 0.54, 0.50) * (flood * 0.55) + v3(0.07, 0.068, 0.062) * (ss(0.5, 0.0, m) * on(way >= 22.0)), heat));
    // The station: they meet nose to port, rest a while, and part.
    let (sin, cos) = tilt.sin_cos();
    let port = v2(0.55 * sq(sat((t - 40.5) / 5.0)), 1.006 + 2.6 * (1.0 - ss(27.0, 34.5, t)) + 3.4 * sq(sat((t - 40.0) / 6.5)));
    s.put(11, (v2(cos, sin), port));

    // The smoke of the start rolls away to both sides.
    let back = home > 0.5;
    let since = if back { 4.0 - way * 0.9 + (t - BACK).max(0.0) } else { t - 4.6 };
    let fumes = if since > 0.0 && way < 7.0 { if back { 1.0 - ss(BACK + 1.5, BACK + 6.0, t) } else { ss(13.0, 8.0, t) } } else { 0.0 };
    let rocks = if wide { 24 } else { 9 };
    s.put(12, (since, fumes, 1.0 - ss(4.5, 6.0, t) + ss(BACK + 2.0, BACK + 6.0, t), rocks as f32));
    for i in 0..18 {
        let n = i as f32;
        let r = h22(v2(n, 4.3));
        let age = since - n * 0.17 * if back { 0.7 } else { 1.0 };
        let (side, far) = (if i % 2 == 1 { 1.0 } else { -1.0 }, 1.0 - (-age * 1.25).exp());
        let roll = if wide { 1.7 } else { 1.0 };
        let o = v2(at.x + side * (0.04 + (0.16 + 0.74 * r.x) * far * roll), foot - e + 0.010 + (0.030 + 0.15 * r.y * (1.0 - 0.7 * r.x)) * far + 0.012 * age);
        s.put(32 + i, (o, (0.040 + 0.105 * (1.0 - (-age * 1.1).exp())) * (0.65 + 0.6 * r.y) * if wide { 1.25 } else { 1.0 }, age));
    }
    // A comet far behind, and rocks that tumble past on both sides.
    let u = (t - 50.0) / 11.0;
    let (from, to) = if wide { (3.5, -2.3) } else { (1.3, -1.25) };
    s.put(13, (lerp(from, to, u), lerp(0.42, 0.12, u), 0.0, on(u > 0.0 && u < 1.0)));
    for i in 0..rocks {
        let n = i as f32;
        let speed = 0.20 + 0.34 * h11(n + 2.0);
        let u = (t - 46.0) * speed - 0.55 * h11(n * 3.1) - 0.25 - if i < 9 { 0.0 } else { (i - 9) as f32 * 0.11 };
        let size = (0.022 + 0.075 * h11(n + 5.0) * h11(n + 8.0)) * (0.6 + speed);
        let (from, pace) = if wide { (3.6, 2.9) } else { (1.35, 1.25) };
        let y = if i % 2 == 1 { 1.0 } else { -1.0 } * (0.16 + 0.30 * h11(n * 1.7)) + 0.05 * (n + t * 0.2).sin();
        s.put(52 + i * 2, (if u < 0.0 { v2(99.0, 0.0) } else { v2(from - u * pace, y) }, size, n));
        s.put(53 + i * 2, (V2::at(t * (h11(n) - 0.5) * 1.8), 0.0, 0.0));
    }
}
