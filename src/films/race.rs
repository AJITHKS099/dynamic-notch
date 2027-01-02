//! The race: how far it has come, the light, the camera, and what flies.
#![allow(non_snake_case, unused_mut, unused_assignments)]

use super::*;
use std::f32::consts::TAU;

#[allow(non_snake_case)]
struct G {
    T: f32,
    Now: f32,
    Night: f32,
    Rain: f32,
    Brake: f32,
    Roll: f32,
    Dist: f32,
    Pit: f32,
    t: f32,
    Gap: f32,
    Wide: f32,
    Sun: V3,
    SunCol: V3,
    Low: V3,
    High: V3,
    Eye: V3,
    Dir: V3,
    Rx: V3,
    Ry: V3,
}
impl G {
    fn new(s: &Stage) -> G {
        G {
            T: s.t,
            Now: 0.0,
            Night: 0.0,
            Rain: 0.0,
            Brake: 0.0,
            Roll: 0.0,
            Dist: 0.0,
            Pit: 0.0,
            t: 0.0,
            Gap: 0.0,
            Wide: 0.0,
            Sun: V3::default(),
            SunCol: V3::default(),
            Low: V3::default(),
            High: V3::default(),
            Eye: V3::default(),
            Dir: V3::default(),
            Rx: V3::default(),
            Ry: V3::default(),
        }
    }
}
const SPEED: f32 = 21.0;
fn plan(g: &mut G, k: f32) {
    g.Now = g.T + (k - 0.5) * 0.016; // a shutter: fast things smear
    g.t = fmod(max(g.Now, 0.0), 150.0);
    // Sunset, night from 28 to 118 seconds, rain in its middle, then sunrise. At the very end the day runs off.
    g.Night = ss(20.0, 32.0, g.t) * (1.0 - ss(112.0, 122.0, g.t));
    g.Rain = ss(60.0, 67.0, g.t) * (1.0 - ss(84.0, 91.0, g.t));
    let up = on(g.t > 75.0);
    let low = max(1.0 - ss(16.0, 29.0, g.t), ss(114.0, 130.0, g.t));
    // It rolls into the pits at 93 and is away again at 107. The distance is the sum of its speed.
    let a3 = v3((g.t - 92.0) / 3.2, (g.t - 106.0 + 0.0) / 3.0, 0.0);
    let run = v2(if a3.x < 0.0 { 0.0 } else { if a3.x < 1.0 { a3.x * a3.x * a3.x - 0.5 * sq(a3.x * a3.x) } else { a3.x - 0.5 } }, if a3.y < 0.0 { 0.0 } else { if a3.y < 1.0 { a3.y * a3.y * a3.y - 0.5 * sq(a3.y * a3.y) } else { a3.y - 0.5 } });
    g.Dist = (g.Now - run.x * 3.2 + run.y * 3.0) * SPEED;
    g.Pit = ss(90.0, 93.5, g.t) * (1.0 - ss(107.0, 110.0, g.t));
    let still = ss(95.0, 95.3, g.t) * (1.0 - ss(106.0, 106.2, g.t));
    g.Sun = (if up > 0.5 { v3(0.55, lerp(-0.05, 0.20, ss(116.0, 134.0, g.t)), -0.75) } else { v3(-0.62, lerp(0.17, -0.06, ss(0.0, 30.0, g.t)), -0.70) }).unit();
    g.SunCol = (if up > 0.5 { v3(1.9, 1.05, 0.50) } else { v3(2.1, 0.78, 0.24) }) * low;
    g.Low = lerp(if up > 0.5 { v3(0.52, 0.27, 0.17) } else { v3(0.60, 0.195, 0.078) }, v3(0.016, 0.018, 0.036), 1.0 - low) + g.Rain * v3(0.010, 0.013, 0.020);
    g.High = lerp(if up > 0.5 { v3(0.085, 0.125, 0.26) } else { v3(0.070, 0.046, 0.125) }, v3(0.0035, 0.005, 0.014), 1.0 - low) + g.Rain * v3(0.006, 0.008, 0.012);
    let turnNow = ss(145.0, 150.0, g.t);
    g.Low = lerp(g.Low, v3(0.60, 0.195, 0.078), turnNow);
    g.High = lerp(g.High, v3(0.070, 0.046, 0.125), turnNow);
    // It brakes for a corner now and then, and for the pits.
    let turn_ = frac(g.t / 17.3);
    g.Brake = ss(0.62, 0.64, turn_) * (1.0 - ss(0.74, 0.80, turn_)) * (1.0 - g.Pit) + ss(91.6, 92.0, g.t) * (1.0 - ss(95.2, 96.5, g.t));
    g.Roll = g.Dist / 0.345;
    // The camera's way round: side, front, side, behind.
    let s = g.t / 12.5;
    let i = floor(s);
    let f = ss(0.62, 1.0, s - i);
    let view = [v4(-0.16, 0.10, 6.2, 0.0), v4(0.72, 0.30, 6.0, 0.10), v4(0.10, 0.22, 6.6, -0.10), v4(-0.84, 0.30, 5.0, -0.35), v4(0.22, 0.07, 4.3, 0.85), v4(0.95, 0.26, 5.0, 0.20), v4(-0.46, 0.12, 4.8, -0.55), v4(0.12, 0.30, 6.3, 0.0), v4(0.34, 0.24, 5.4, 0.30), v4(1.08, 0.16, 4.7, 0.35), v4(-0.30, 0.09, 5.0, -0.30), v4(0.52, 0.20, 5.8, 0.10)];
    let mut v = lerp(view[((i as i32) % 12) as usize], view[(((i as i32) + 1) % 12) as usize], f);
    v.x += 0.13 * sin(g.t * 0.23);
    v.x = lerp(v.x, 0.30 + 0.10 * sin(g.t * 0.3), g.Pit);
    // The rival in the next lane: ahead at first, then side by side, then behind. The eye swings round both of them.
    let gap = lerp(6.0, -8.5, ss(17.0, 43.0, g.t)) + 0.6 * sin(g.t * 0.55) + 7.0 * (1.0 - ss(8.0, 15.0, g.t));
    let duel = during(g.t, 9.0, 46.0, 4.0);
    v = lerp(v, v4(lerp(-0.62, 1.02, ss(17.0, 37.0, g.t)), 0.62, lerp(7.9, 6.6, ss(20.0, 32.0, g.t)), max(min(gap * 0.46, 2.6), -2.6)), duel);
    let mut to = v3(v.w + 0.16 * sin(g.t * 0.37), 0.78, 0.0);
    let shake = (n1(g.T * 19.0) - 0.5) * 0.020 * (1.0 - still);
    to.y += shake;
    let mut dir = v3(sin(v.x), v.y / 9.0, cos(v.x));
    dir = dir.unit();
    let o = to + dir * 15.0;
    let rx = cross(v3(0.0, 1.0, 0.0), dir).unit();
    let ry = cross(dir, rx);
    g.Gap = gap;
    g.Wide = v.z;
    g.Eye = o;
    g.Dir = dir;
    g.Rx = rx;
    g.Ry = ry;
}

/// Where a place in the world is on the picture.
fn seen(g: &G, a: V3) -> V2 {
    let q = a - g.Eye;
    v2(q.dot(g.Rx), q.dot(g.Ry)) * 15.0 / -q.dot(g.Dir)
}
pub fn cast(s: &mut Stage) {
    let (mut a, mut g) = (G::new(s), G::new(s));
    plan(&mut a, 0.0);
    let from = a.Dist;
    plan(&mut g, 1.0);
    // Counted from the last whole turn of everything that repeats along the way, so that the numbers stay exact.
    let far = (from / 4290.0).floor() * 4290.0;
    let t = g.t;
    s.put(0, (t, g.Night, g.Rain, g.Brake));
    s.put(1, (from - far, g.Dist - far, g.Pit, g.Gap));
    s.put(2, g.Sun);
    s.put(3, g.SunCol);
    s.put(4, g.Low);
    s.put(5, g.High);
    s.put(6, (g.Eye, g.Wide));
    s.put(7, g.Dir);
    s.put(8, g.Rx);
    s.put(9, g.Ry);
    for j in 0..2 {
        let z = if j == 1 { 0.66 } else { -0.66 };
        let lamp = v3(2.22, 0.47, z);
        let at = seen(&g, lamp);
        s.put(10 + j, (at, seen(&g, lamp + v3(4.5, -0.30, 0.0)) - at));
        s.put(12 + j, (seen(&g, v3(-2.4, 0.46, z)), 0.0, 0.0));
    }
    // Sparks when the floor touches down.
    let down = frac(t / 5.3);
    for n in 0..12 {
        let (id, life) = ((t / 5.3).floor() * 12.0 + n as f32, down * 5.3 - 0.035 * n as f32);
        let on = life > 0.0 && life < 0.5;
        let o = v3(-1.6 - life * (5.0 + 5.0 * h11(id)), 0.05 + life * (1.5 + 2.0 * h11(id + 3.0)) - 3.4 * life * life, (h11(id + 6.0) - 0.5) * (1.0 + 3.0 * life));
        s.put(14 + n, (seen(&g, o), seen(&g, o + v3(0.30, -0.02, 0.0))));
        s.put(26 + n, (if on { 1.0 - life * 2.0 } else { 0.0 }, 0.0, 0.0, 0.0));
    }
    // Paper in the air at the finish.
    if t > 134.0 && t < 149.5 {
        let (many, room) = if s.wide() { (90, 3.1) } else { (26, 1.1) };
        let mut all = vec![];
        for i in 0..many {
            let n = i as f32;
            let l = (t - 137.0) * (0.16 + 0.10 * h11(n + 2.0)) - 0.5 * h11(n * 1.9);
            if (0.0..1.0).contains(&l) {
                let o = v2((h11(n * 3.3) * 2.0 - 1.0) * room + 0.07 * (t * 2.0 + n).sin() - 0.25 * l, 0.56 - 1.15 * l);
                all.push((o, 0.025, (o, (t * (4.0 + 3.0 * h11(n)) + n) % TAU, (i % 4) as f32).into()));
            }
        }
        s.sort(40, 56, 190, &all);
    }
}
