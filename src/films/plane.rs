//! The paper plane: where it flies, what it leaves behind, and the clouds it loops through.

use super::*;
use std::f32::consts::TAU;

/// Even spacing for a handful of things, without an obvious pattern.
fn spread(i: i32) -> f32 {
    frac(i as f32 * 0.618_034)
}

pub fn cast(s: &mut Stage) {
    let (t, wide) = (s.t, s.wide());
    // All sizes are in 66ths of the notch's height; the small strip is a little lower than the notch.
    let unit = if wide { 1.0 / 66.0 } else { 1.0 / 61.6 };
    let w = 2.0 * s.half / unit - if wide { 0.0 } else { 8.0 };
    let clouds = if wide { 11 } else { 4 };
    s.put(0, (unit, clouds as f32, 0.0, 0.0));
    for i in 0..clouds {
        let n = i as i32;
        let q = 1.0 - frac(spread(n * 2) + t * (0.05 + 0.03 * (n % 4) as f32) * 147.0 / (w + 32.0));
        let x = -16.0 + q * (w + 32.0);
        s.put(8 + i, (v2(x - w / 2.0, 20.0 - 40.0 * spread(n * 3 + 1)) * unit, ss(0.0, 14.0, x) * ss(0.0, 14.0, w - x), 0.0));
    }
    // On the small strip it flies an eight. With more room it goes from end to end, and each time it comes through the
    // middle it makes a loop.
    let path = |t: f32| {
        if !wide {
            return v2((t * 0.9).sin() * w * 0.33, -(t * 1.8).sin() * 66.0 * 0.21) * unit;
        }
        let (pace, far) = (0.285, 122.0);
        let nth = (t * pace / TAU * 2.0).round();
        let (way, off) = (if nth % 2.0 == 0.0 { 1.0 } else { -1.0 }, t - nth * TAU / 2.0 / pace);
        let (near, a) = (during(off, -1.9, 1.9, 0.9), TAU * ss(-1.0, 1.0, off));
        let high = lerp(9.0 * (t * 1.31 + 0.6).sin() + 4.0 * (t * 0.47).sin(), -12.5, near) + 12.5 * (1.0 - a.cos());
        v2((t * pace).sin() * far + way * 12.5 * a.sin(), high) * unit
    };
    for n in 0..20 {
        let i = (n + n / 2) as f32;
        s.put(32 + n, (path(t - 0.22 - i * 0.045), path(t - 0.22 - (i + 1.0) * 0.045)));
    }
    let (o, d) = (path(t), (path(t) - path(t - 0.02)).unit());
    // Its keel always hangs down.
    let down = if d.x < 0.0 { 1.0 } else { -1.0 } * (0.35 + 0.65 * (d.x.abs() * 2.5).min(1.0));
    let at = |u: f32, v: f32| o + (d * u + d.left() * (v * down)) * unit;
    s.put(1, (at(13.0, 0.0), at(-10.0, -8.0)));
    s.put(2, (at(-6.0, -0.5), at(-8.0, 5.5)));
    s.put(3, (at(-4.0, 2.6), 0.0, 0.0));
}
