//! The sky whale and her calf: how they swim, and everything they meet.

use super::*;
use std::f32::consts::{PI, TAU};

/// What one of them needs while it swims: its beat, its tail fin, its side fin.
fn swim(s: &mut Stage, who: usize, t: f32, seed: f32) {
    let slope = (0.170 * (t - 2.5).sin() - 0.097 * 2.5 * (t - 2.5).cos()) * 0.8;
    s.put(3 + who, (t, slope.atan(), 0.36 + 0.34 * (t - 2.9).sin().abs(), 0.0));
    let row = (t * 0.5 + 1.2 + seed).sin();
    s.put(5 + who, (v2(0.185, -0.060 + 0.012 * (t - 0.8).sin()), v2(-0.74 + 0.10 * row, -0.52 - 0.34 * row).unit()));
}

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let dusk = 1.0 - ss(14.0, 34.0, t) + ss(145.0, 150.0, t);
    let dawn = ss(126.0, 138.0, t) * (1.0 - ss(144.5, 149.5, t));
    s.put(0, (t, dusk, dawn, (1.0 - dusk) * (1.0 - dawn)));

    // It swims in long waves; once a round it rises steeply and breathes out.
    let rise = ss(20.0, 24.0, t) * (1.0 - ss(26.0, 31.0, t));
    let dive = ss(98.0, 103.5, t) * (1.0 - ss(108.5, 111.6, t));
    let leap = during(t, 109.5, 114.5, 2.2);
    let w = t * TAU / 25.0;
    let up = ss(19.0, 22.0, t) * (1.0 - ss(23.0, 26.0, t)) - ss(25.0, 28.0, t) * (1.0 - ss(29.0, 33.0, t));
    let pitch = 0.19 * w.cos() + 0.26 * up - 0.55 * during(t, 97.5, 103.0, 1.5) + 0.95 * during(t, 107.5, 112.0, 1.4) - 0.55 * during(t, 112.5, 117.0, 1.6);
    let at = v2(0.02 + 0.10 * (w * 0.5 + 1.0).sin() + 0.18 * during(t, 40.0, 60.0, 6.0), 0.055 + 0.085 * w.sin() + 0.065 * rise - 0.62 * dive + 0.17 * leap);
    let beat = time * 1.55;
    s.put(2, (at, V2::at(pitch)));
    swim(s, 0, beat, 0.0);
    // The calf keeps close below. It plays: once round its mother.
    let (play, a) = (during(t, 62.0, 73.0, 2.5), t * 0.62 + 3.6);
    let near = v2(-0.46 + 0.16 * (t * 0.19).sin(), -0.085 + 0.065 * (w - 0.9).sin() + 0.03 * (t * 0.5).sin());
    let calf = lerp(near, at + v2(0.62 * a.cos(), 0.27 * a.sin()), play) - v2(0.0, 0.50 * ss(99.5, 104.5, t) * (1.0 - ss(109.5, 113.5, t)));
    s.put(7, (calf, V2::at(lerp(0.24 * (w - 0.9).cos(), 0.5 * a.cos(), play))));
    swim(s, 1, t * 2.3 + 1.0, 7.0);
    let turned = on(play > 0.5 && a.sin() > 0.0);

    s.put(8, (v2(0.66 - 0.0030 * t, 0.285 + 0.05 * (t * 0.02).sin()), v2(0.40, lerp(-0.36, -0.045, ss(128.0, 143.0, t)))));
    // Geese on their way, in a wedge.
    for g in 0..9 {
        let k = g as f32 - 4.0;
        let (from, speed) = if wide { (-3.0, 0.32) } else { (-1.5, 0.17) };
        s.put(9 + g, (from + (t - 5.0) * speed - 0.062 * k.abs(), 0.29 - 0.014 * k + 0.03 * (t * 0.4).sin(), (t * 6.0 + g as f32).sin(), on(t > 5.0 && t < 24.0)));
    }
    // A ship with lit windows sails past on the clouds.
    let (from, to) = if wide { (3.3, -3.2) } else { (1.55, -1.75) };
    s.put(18, (lerp(from, to, (t - 38.0) / 28.0), -0.155 + 0.016 * (t * 0.8).sin(), 0.035 * (t * 0.8 + 1.0).sin(), 0.0));
    let blow = t - 23.6;
    s.put(19, (on(t > 38.0 && t < 66.0), during(t, 112.0, 134.0, 4.0), blow, 0.0));

    // Star dust from its tail, and the breath of stars.
    let tail = at + (v2(-0.56, 0.097 * (beat - 2.5).sin()) * 1.24).turn(pitch);
    for n in 0..16 {
        let i = n as f32;
        let q = time * 0.17 + h11(i * 1.3);
        let (life, id) = (frac(q), q.floor() * 16.0 + i);
        let o = tail + v2(-0.75 * life, (h11(id) - 0.5) * 0.14 + 0.10 * (h11(id + 4.0) - 0.5) * life + 0.03 * (time + i).sin());
        s.put(21 + n, (o, (life * PI).sin() * (1.1 + 0.9 * (time * 5.0 + i * 3.0).sin()), 0.0));
    }
    let hole = at + (v2(0.285, 0.085) * 1.24).turn(pitch);
    s.put(20, (hole, 0.0, 0.0));
    if blow > 0.0 && blow < 4.5 {
        for j in 0..30 {
            let i = j as f32;
            let a = blow - h11(i + 0.7) * 1.1;
            let way = V2::at(PI / 2.0 + 0.25 + (h11(i * 2.1) - 0.5) * 0.95) * (0.26 + 0.20 * h11(i * 3.3));
            let o = hole + way * ((1.0 - (-a * 1.9).exp()) * 1.05) - v2(0.05 * a, 0.030 * a * a);
            let light = if a < 0.0 { 0.0 } else { ss(3.2, 0.8, a) * ss(0.0, 0.1, a) * (1.3 + 0.9 * (time * 7.0 + i).sin()) };
            s.put(37 + j, (o, light, h11(i + 9.0)));
        }
    }
    // Lanterns rise from a city under the clouds.
    for l in 0..40 {
        let i = l as f32;
        let h = h22(v2(i, 2.9));
        let z = 0.5 + 0.6 * h.y;
        let high = frac((t - 110.0) * (0.030 + 0.022 * h.y) + h.x * 0.55);
        s.put(67 + l, ((h.x - 0.5) * if wide { 6.2 } else { 2.3 } + 0.05 * (t * 0.5 + i).sin(), -0.55 + 1.15 * high, z, 0.8 + 0.2 * n1(t * 4.0 + i * 7.0)));
    }
    // Falling stars, more and more.
    let many = during(t, 60.0, 76.0, 3.0) >= 0.5;
    for n in 0..6 {
        let i = n as f32;
        let per = 1.5 + 0.33 * i;
        let q = (t + i * 2.3) / per;
        let (l, id) = (frac(q) * per, q.floor() + i * 37.0);
        let x = if wide { lerp(-2.2, 3.2, h11(id + 3.0)) } else { lerp(-0.7, 1.1, h11(id + 3.0)) };
        let (from, dir) = (v2(x, 0.18 + 0.34 * h11(id + 8.0)), v2(-0.82, -0.36).unit());
        s.put(107 + n, (from + dir * (l * 1.2 - 0.30).max(0.0), from + dir * (l * 1.2)));
        s.put(113 + n, (if n == 0 { turned } else { 0.0 }, if many && l <= 0.8 { ss(0.75, 0.1, l) } else { 0.0 }, 0.0, 0.0));
    }
    // Where it breaks through the clouds, they fly up like water.
    let since = if t > 109.6 { t - 109.6 } else { (t - 101.2).max(0.0) };
    let burst = if t >= 109.6 { (-(t - 109.6) * 1.1).exp() } else { 0.0 } + if t >= 101.2 { 0.7 * (-(t - 101.2) * 1.3).exp() } else { 0.0 };
    let o = v2(at.x + if t > 105.0 { 0.05 } else { 0.28 }, -0.27);
    s.put(1, (during(t, 72.0, 96.0, 5.0), burst, since, o.x));
    for f in 0..22 {
        let h = h22(v2(f as f32, 7.7));
        let way = V2::at(PI * (0.15 + 0.7 * h.x)) * (0.25 + 0.45 * h.y);
        s.put(119 + f, (o + way * (1.0 - (-since * 2.2).exp()) - v2(0.0, 0.10 * since * since), 0.020 + 0.034 * h.x, 0.0));
    }
}
