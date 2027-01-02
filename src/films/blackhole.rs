//! The black hole: where the eye is on its way there, and what it meets.

use super::*;

const VIEW: [V4; 9] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(18.0, 0.0, 0.0, 0.0),
    v4(23.5, -0.26, 0.04, 0.85),
    v4(28.0, 0.16, 0.16, 0.95),
    v4(33.0, 0.0, 0.0, 0.0),
    v4(87.0, 0.0, 0.0, 0.0),
    v4(92.0, 0.52, -0.24, 0.85),
    v4(97.5, 0.22, -0.1, 1.0),
    v4(102.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let cam = if t < 102.0 { shot(&VIEW, t) } else { Cam { at: V2::default(), near: 0.0 } };
    s.put(2, cam.held(time));
    // It drifts: nearly level with the disk, then higher, and it leans over. Then the fall: slowly at first.
    let tilt = 0.16 - 0.09 * ss(8.0, 30.0, t) + 0.36 * ss(34.0, 52.0, t) - 0.31 * ss(58.0, 72.0, t) + 0.14 * ss(84.0, 96.0, t) - 0.13 * ss(100.0, 112.0, t);
    let roll = -0.10 + 0.22 * ss(20.0, 60.0, t) - 0.30 * ss(62.0, 92.0, t) + 0.5 * ss(106.0, 117.0, t);
    let far = lerp(95.0, 17.5, 1.0 - (1.0 - sat(t / 27.0)).powf(2.6)) - 2.0 * (t * 0.05).sin() * ss(27.0, 40.0, t);
    let far = lerp(far, 2.35, sat((t - 100.0) / 17.0).powf(2.2));
    s.put(0, (t, ss(70.0, 77.0, t) * (1.0 - ss(96.0, 112.0, t)), far, ss(76.0, 82.0, t) * (1.0 - ss(97.0, 104.0, t))));
    s.put(1, (-t * 0.62, lerp(6.5, 3.4, ss(72.0, 90.0, t)), ss(36.0, 40.0, t) * (1.0 - ss(52.0, 60.0, t)) * 1.2 + 1.9 * ss(69.0, 73.0, t) * (1.0 - ss(84.0, 92.0, t)), 0.0));
    let round = |v: V3| {
        let q = v2(v.x, v.z).turn(t * 0.030);
        v3(q.x, v.y, q.y)
    };
    let eye = v3(0.0, tilt.sin(), -tilt.cos()) * far;
    let ahead = (-eye).unit();
    let right = cross(v3(0.0, 1.0, 0.0), ahead).unit();
    s.put(3, round(eye));
    s.put(4, round(ahead * 1.05));
    s.put(5, round(right * 0.86));
    s.put(6, round(cross(ahead, right) * 0.86));
    // The star: blue and whole, then drawn out into a thread that winds itself round the hole.
    let u = (t - 58.0) / 22.0;
    let torn = ss(0.30, 0.62, u);
    let (a0, r0) = (0.55 - 3.6 * u * u, lerp(if wide { 3.1 } else { 1.25 }, 0.36, ss(0.0, 0.7, u)));
    s.put(7, (V2::at(roll), v2(a0.cos() * r0, a0.sin() * r0 * 0.30 + 0.05)));
    let left = torn * (1.0 - ss(0.80, 1.0, u));
    s.put(8, (torn, 1.0 - ss(0.55, 0.80, u), if torn < 0.02 { 0.0 } else { left }, 0.0));
    for i in 0..26 {
        let n = i as f32 / 26.0;
        let (a, r) = (a0 - n * 2.9 * torn, lerp(r0, 0.235, n.powf(0.7)));
        let o = v2(a.cos() * r, a.sin() * r * 0.30 + 0.05 * (1.0 - n));
        let hid = a.sin() > 0.0 && o.len() < 0.17;
        s.put(10 + i, (o, lerp(900.0, 2600.0, n), if hid { 0.0 } else { left }));
    }
    // A probe on its way, small against all that.
    let u = (t - 86.0) / 17.0;
    s.put(9, (lerp(if wide { 2.9 } else { 1.15 }, -0.16, ss(0.0, 1.0, u)), lerp(-0.36, -0.10, u * u), 0.0, 0.0));
}
