//! The balloons: when each one fills, rises and comes down again, and how its flame burns.

use super::*;

/// Where each one hangs in the sky, how large it is and which one it is; the far ones first. The last seven are those of
/// the small strip.
const WHERE: [V4; 16] = [
    v4(-1.32, 0.285, 0.085, 1.0),
    v4(2.02, 0.300, 0.090, 3.0),
    v4(3.05, 0.265, 0.105, 2.0),
    v4(1.34, 0.265, 0.110, 0.0),
    v4(-1.86, 0.190, 0.140, 0.0),
    v4(2.48, 0.120, 0.170, 1.0),
    v4(-1.30, 0.060, 0.215, 2.0),
    v4(1.72, 0.020, 0.265, 3.0),
    v4(3.20, -0.015, 0.300, 0.0),
    v4(-0.70, 0.235, 0.105, 3.0),
    v4(0.24, 0.275, 0.095, 2.0),
    v4(0.86, 0.165, 0.120, 1.0),
    v4(-0.28, 0.115, 0.150, 1.0),
    v4(0.50, 0.050, 0.215, 2.0),
    v4(-0.72, -0.055, 0.290, 3.0),
    v4(-0.02, -0.020, 0.400, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let morning = ss(20.0, 46.0, t) * (1.0 - ss(106.0, 120.0, t));
    let rise = ss(22.0, 70.0, t) * (1.0 - ss(90.0, 116.0, t));
    // How high above the land: up through the clouds and down again; then a river.
    let high = ss(50.0, 62.0, t) * (1.0 - ss(80.0, 91.0, t));
    let river = ss(88.0, 94.0, t) * (1.0 - ss(114.0, 120.0, t));
    s.put(0, (t, morning, high, river));
    let bursts = if t > 129.0 && t < 149.0 { if wide { 18 } else { 9 } } else { 0 };
    let first = if wide { 0 } else { 9 };
    s.put(1, (lerp(v3(0.050, 0.045, 0.090), v3(1.35, 0.72, 0.34), morning), lerp(-0.34, 0.055, rise)));
    s.put(2, (lerp(v3(0.022, 0.026, 0.066), v3(0.135, 0.110, 0.165), morning), bursts as f32));
    s.put(3, (lerp(v3(0.105, 0.045, 0.095), v3(0.40, 0.150, 0.068), morning), (16 - first) as f32));
    for (i, w) in WHERE[first..].iter().enumerate() {
        // Those of the strip keep their own numbers, whoever is there besides.
        let b = (i + first) as f32 - 9.0;
        let nth = if b < 0.0 { b + 16.0 } else { b };
        let z = w.z;
        // One after the other they fill, stand up, and leave the ground; towards the end they come down again, to glow.
        let st = if b < 0.0 { 2.0 + 1.9 * (-b - 1.0) } else { 3.0 + 2.6 * (6.0 - b) };
        let (fill, up, down) = (ss(0.0, 5.2, t - st + 3.0), ss(st + 4.2, st + 15.0, t), ss(117.0, 125.0, t));
        let ground = -0.265 + 0.36 * z + 0.03 * (nth % 3.0) + if z < 0.13 { 0.05 } else { 0.0 };
        let mut at = v2(w.x, w.y) + v2(0.075 * (time * 0.052 * (1.0 + nth * 0.13) + nth * 2.3).sin() + 0.03 * (time * 0.13 + nth).sin(), 0.050 * (time * 0.083 * (1.0 + nth * 0.09) + nth * 1.7).sin()) * (0.75 + z);
        at.y += 0.05 * high * (t * 0.1 + nth).sin() - 0.045 * river;
        at.x += 0.55 * (nth * 2.4).sin() * high * ss(60.0, 80.0, t) * 0.4;
        let at = lerp(v2(w.x * if wide { 1.02 } else { 1.08 }, ground), at, up * (1.0 - down));
        let flat = if t > 110.0 { 0.0 } else { 1.0 - fill };
        // Every balloon fires in its own rhythm; at night they answer one another.
        let q = time * (0.33 + 0.05 * h11(nth + 3.0)) + nth * 0.37;
        let mut burn = ss(0.0, 0.05, frac(q)) * ss(0.34, 0.24, frac(q));
        if t < st + 6.0 {
            burn = ss(0.15, 0.3, fill) * (0.55 + 0.45 * on(frac(t * 0.9 + nth * 0.3) >= 0.35));
        }
        // The glow: in rows, in waves, all at once.
        let (glow, m) = (ss(122.0, 125.0, t) * (1.0 - ss(146.0, 149.0, t)), t - 122.0);
        let wave = if m < 8.0 {
            ss(0.35, 0.5, 0.5 + 0.5 * (m * 3.1 - w.x * 4.0).sin())
        } else if m < 15.0 {
            on(frac(m * 0.9 + 0.5 * (nth % 2.0)) >= 0.5)
        } else if m < 20.0 {
            ss(0.2, 0.9, h11((m * 2.2).floor() * 7.0 + nth))
        } else {
            0.5 + 0.5 * (m * 6.3).sin()
        };
        let burn = lerp(burn, wave, glow);
        let fire = (burn * (0.85 + 0.25 * n1(time * 23.0 + nth * 9.0)) + 0.035) * lerp(1.0, 0.42, morning);
        let lean = V2::at(0.045 * (time * 0.31 + nth).sin() + 1.35 * flat * if nth % 2.0 > 0.5 { 1.0 } else { -1.0 });
        let there = t >= st - 3.0;
        s.put(8 + i * 3, (if there { at } else { v2(99.0, 0.0) }, z, w.w));
        s.put(9 + i * 3, (lean, flat, burn));
        s.put(10 + i * 3, (fire, 0.0, 0.0, 0.0));
    }
    // Birds in the morning; fireworks over the glow.
    for i in 0..10 {
        let (n, flock) = ((i % 5) as f32, (i / 5) as f32);
        let way = frac(time * 0.021 + 0.03 * n + 0.3 + flock * 0.47);
        let x = if wide { way * 6.4 - 2.6 } else { way * 2.8 - 1.4 } - 0.03 * (n - 2.0).abs();
        s.put(62 + i, (x, 0.16 + 0.10 * flock + 0.05 * (time * 0.2 + flock * 2.0).sin() - 0.020 * (n - 2.0).abs() + 0.006 * (time + n).sin(), 0.0, 0.0));
    }
    for i in 0..bursts {
        let n = i as f32;
        let u = t - 129.5 - if wide { 0.95 } else { 1.95 } * n;
        let x = if wide { lerp(-1.9, 3.1, frac(n * 0.618 + 0.3)) } else { lerp(-0.85, 0.85, h11(n * 3.7 + 2.0)) };
        s.put(72 + i, (if (0.0..=3.2).contains(&u) { v2(x, 0.14 + 0.24 * h11(n + 4.0)) } else { v2(99.0, 0.0) }, u, 0.0));
    }
}
