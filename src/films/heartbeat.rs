//! The heart: when it beats, what it is, and the dust around it.
#![allow(non_snake_case, unused_mut, unused_assignments)]

use super::*;
use std::f32::consts::TAU;

#[allow(non_snake_case)]
struct G {
    T: f32,
    t: f32,
    Lub: f32,
    Since: f32,
    Squeeze: f32,
    Glow: f32,
    First: f32,
}
impl G {
    fn new(s: &Stage) -> G {
        G {
            T: s.t,
            t: 0.0,
            Lub: 0.0,
            Since: 0.0,
            Squeeze: 0.0,
            Glow: 0.0,
            First: 0.0,
        }
    }
}
// how quickly the pulse runs, in strip heights a second
const LAP: f32 = 150.0;
const FAST: f32 = 1.30;
// When how many beats are over: calm, quicker for the other one, racing in the fire, slower and slower in the ice.
const BEATS: [V2; 13] = [v2(-10.0, -9.5), v2(20.0, 19.0), v2(30.0, 32.0), v2(44.0, 50.0), v2(50.0, 61.0), v2(63.0, 86.0), v2(67.0, 91.0), v2(72.5, 95.0), v2(81.0, 96.0), v2(88.0, 105.0), v2(110.0, 124.0), v2(130.0, 145.0), v2(160.0, 175.0)];
fn when(n: f32) -> f32 {
    let mut r = 0.0;
    for i in 0..12 {
        if n >= BEATS[(i) as usize].y && n < BEATS[(i + 1) as usize].y {
            r = lerp(BEATS[(i) as usize].x, BEATS[(i + 1) as usize].x, (n - BEATS[(i) as usize].y) / (BEATS[(i + 1) as usize].y - BEATS[(i) as usize].y));
        }
    }
    return r;
}
fn beat(g: &mut G) {
    g.t = fmod(g.T, LAP);
    let mut b = 0.0;
    for i in 0..12 {
        if g.t >= BEATS[(i) as usize].x && g.t < BEATS[(i + 1) as usize].x {
            b = lerp(BEATS[(i) as usize].y, BEATS[(i + 1) as usize].y, (g.t - BEATS[(i) as usize].x) / (BEATS[(i + 1) as usize].x - BEATS[(i) as usize].x));
        }
    }
    b = floor(b);
    g.First = b;
    g.Since = g.t - when(b);
    // Lub, dub.
    g.Lub = exp(-g.Since * 7.5) * ss(0.0, 0.035, g.Since);
    let dub = exp(-max(g.Since - 0.24, 0.0) * 9.0) * ss(0.20, 0.26, g.Since);
    g.Squeeze = 0.30 * g.Lub + 0.16 * dub - 0.017 * sin(g.T * 0.9);
    g.Glow = 0.26 + 1.05 * g.Lub + 0.55 * dub;
}

pub fn cast(s: &mut Stage) {
    let mut g = G::new(s);
    beat(&mut g);
    let (time, t, wide) = (s.t, g.t, s.wide());
    s.put(0, (t, g.Lub, g.Since, g.Squeeze));
    // Chapters. It meets another one, burns, freezes, travels, blossoms, and turns to stars.
    let love = ss(19.0, 22.0, t) * (1.0 - ss(41.0, 43.0, t));
    let fire = ss(44.5, 49.0, t) * (1.0 - ss(63.0, 66.5, t));
    let ice = ss(65.0, 73.0, t) * (1.0 - ss(81.0, 82.5, t));
    let trip = ss(87.0, 90.0, t) * (1.0 - ss(108.5, 111.5, t));
    let bloom = ss(111.0, 118.0, t) * (1.0 - ss(129.0, 132.0, t));
    let space = ss(130.0, 135.0, t) * (1.0 - ss(145.5, 149.0, t));
    s.put(1, (g.Glow, love, fire, ice));
    s.put(2, (trip, bloom, space, (t - 88.0) * 0.74));
    let hue = lerp(lerp(v3(1.0, 0.10, 0.20), v3(1.0, 0.36, 0.05), fire), v3(0.25, 0.70, 1.0), ice);
    s.put(3, lerp(lerp(hue, v3(1.0, 0.30, 0.50), bloom), v3(0.50, 0.42, 1.0), space));
    let mid = lerp(v2(0.0, 0.010), v2(-0.42, 0.16 + 0.035 * (t * 1.3).sin()), trip);
    // Every pulse that is on the picture. Each reaches the heart at the moment of its beat.
    let mut n = 0;
    for i in -2..12 {
        let x = mid.x * (1.0 - trip) + FAST * (t - when(g.First + i as f32));
        if x > -s.half - 0.5 && x < s.half + 0.6 && n < 12 {
            s.put(8 + n, (x, 0.0, 0.0, 0.0));
            n += 1;
        }
    }
    s.put(4, (mid, n as f32, when(g.First) - when(g.First - 1.0)));

    // The heart, turning a little from side to side; for a while there are two. They come closer, lean on each other, and
    // become one.
    let near = ss(20.0, 31.0, t);
    let one = ss(39.5, 42.5, t);
    let lean = 0.13 * ss(31.0, 34.0, t);
    let apart = 0.36 - lean - 0.23 * one;
    let sway = v2((t * 1.9).sin(), (t * 1.7).cos()) * 0.008 * love;
    let size = lerp(1.0, 0.78, love * (1.0 - one)) * lerp(1.0, 0.36, trip) * (1.0 + 0.10 * (-sq((t - 42.6) * 3.0)).exp());
    s.put(5, (mid + v2(-apart * love, 0.0) + sway, size, lerp(0.42 * (time * 0.43).sin(), 0.30, love)));
    // 0 ruby, 2 fire, 3 ice, 4 a rose, 5 stars.
    let (from, to, grow) = match t {
        t if t < 44.2 => (0, 0, 0.0),
        t if t < 64.0 => (0, 2, ss(44.2, 47.5, t)),
        t if t < 81.2 => (2, 3, ss(65.0, 70.5, t)),
        t if t < 111.0 => (0, 0, 0.0),
        t if t < 130.0 => (0, 4, ss(111.5, 115.5, t)),
        t if t < 145.0 => (4, 5, ss(130.0, 134.0, t)),
        _ => (5, 0, ss(145.3, 148.5, t)),
    };
    s.put(6, (from as f32, to as f32, grow * 0.5, (-sq((t - 42.4) * 2.6)).exp()));
    let start = if wide { 2.9 } else { 1.35 };
    let other = v2(lerp(start, 0.36, near) - lean - 0.23 * one, 0.010) - v2((t * 1.9 + 1.0).sin(), (t * 1.7 + 1.0).cos()) * 0.008;
    let there = if love > 0.01 && one < 0.97 { 1.0 - ss(0.7, 0.97, one) } else { 0.0 };
    s.put(7, (other, -0.30 - 0.2 * (t * 0.5).sin() * (1.0 - near), there));

    // Dust that each beat pushes outward: specks, sparks in the fire, snow in the cold, petals in spring.
    let (many, room, wind) = if wide { (78, v2(2.9, 0.62), 2.7) } else { (34, v2(1.18, 0.62), 1.0) };
    let mut dust = vec![];
    for i in 0..many {
        let n = i as f32;
        let h = h22(v2(n, 3.1));
        let (a, z, d) = (h.x * TAU + time * 0.05 * (h.y - 0.5), 0.35 + 0.65 * h11(n + 8.8), 0.32 + 0.85 * h.y);
        let kick = 0.10 * (-sq((d - 0.25 - g.Since * 0.95) * 4.0)).exp() * (-g.Since * 1.2).exp();
        let float = v2(a.cos(), a.sin()) * room * (d + kick) + v2((time * 0.6 * z + n).sin(), (time * 0.6 * z + n * 2.0).sin()) * 0.018;
        let fly = frac(t * (0.10 + 0.10 * z) + h.y);
        let spark = v2((h.x - 0.5) * 1.1 + 0.06 * (fly * 9.0 + n).sin(), -0.45 + 1.05 * fly);
        let flake = v2((h.x - 0.5) * 2.2 * wind + 0.05 * (t * 0.8 + n).sin(), 0.55 - 1.1 * frac(t * (0.05 + 0.04 * z) + h.y));
        let o = lerp(lerp(float, spark, fire), flake, ice.max(bloom * 0.9));
        let size = (0.0075 + 0.0105 * z * z) * (1.0 + 0.35 * bloom);
        let lit = 0.22 + 2.6 * kick * 9.0 + 0.20 * (time * 1.3 + n).sin() + fire * 1.3 * (1.0 - fly) + ice * 0.8 + bloom * 0.6;
        let light = (lit * z * 0.55 * (1.0 - trip * 0.8) * 100.0).max(0.0).floor();
        let angle = frac((t * (1.0 + h.x) + n) / TAU).min(0.999);
        dust.push((o, size, (o, (size * 1e4).floor() + angle, light + h11(n + 1.0) * 0.99).into()));
    }
    s.sort(20, 36, 112, &dust);
    // The ice bursts.
    let b = t - 81.1;
    if b > 0.0 && b < 3.5 {
        for i in 0..26 {
            let n = i as f32;
            let h = h22(v2(n, 9.2));
            let far = 0.14 + (0.30 + 0.75 * h.y) * (1.0 - (-b * 1.5).exp()) * 0.85;
            let o = V2::at(h.x * TAU) * far * v2(if wide { 2.0 } else { 1.0 }, 1.0) - v2(0.0, 0.16 * b * b);
            s.put(150 + i, (o, b * (3.0 + 5.0 * h.x) + n, 0.014 + 0.024 * h11(n + 3.0)));
        }
    }
}
