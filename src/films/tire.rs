//! The wheel: what the car does in each place.
#![allow(non_snake_case, unused_mut, unused_assignments)]

use super::*;
use std::f32::consts::{PI, TAU};

#[allow(non_snake_case)]
struct G {
    T: f32,
    Where: i32,
    // place of the car, angle and speed of the wheel, ...
    t: f32,
    u: f32,
    Place: f32,
    Lift: f32,
    Spin: f32,
    Rate: f32,
    Heat: f32,
    Smoke: f32,
    Gas: f32,
    Stop: f32,
    Steer: f32,
    // the wheel while it is changed: how far off, the nut, and which one it is
    Off: f32,
    Nut: f32,
    Gold: f32,
    // the lights of the place
    PINK: V3,
    BLUE: V3,
    WARM: V3,
}
impl G {
    fn new(s: &Stage) -> G {
        G {
            T: s.t,
            Where: 0,
            t: 0.0,
            u: 0.0,
            Place: 0.0,
            Lift: 0.0,
            Spin: 0.0,
            Rate: 0.0,
            Heat: 0.0,
            Smoke: 0.0,
            Gas: 0.0,
            Stop: 0.0,
            Steer: 0.0,
            Off: 0.0,
            Nut: 0.0,
            Gold: 0.0,
            PINK: V3::default(),
            BLUE: V3::default(),
            WARM: V3::default(),
        }
    }
}
const LAP: f32 = 150.0;
// The places: 0 garage, 1 street in the rain, 2 workshop, 3 gravel, 4 ice. When each begins.
const FROM: [f32; 7] = [0.0, 31.0, 62.0, 88.0, 117.0, 143.0, 150.0];
fn plan(g: &mut G, k: f32) {
    g.t = fmod(g.T, LAP) + (k - 0.5) * 0.014;
    g.Where = ((if g.t < 31.0 { 0.0 } else { if g.t < 62.0 { 1.0 } else { if g.t < 88.0 { 2.0 } else { if g.t < 117.0 { 3.0 } else { if g.t < 143.0 { 4.0 } else { 0.0 } } } } })) as i32;
    g.Lift = 0.0;
    g.Off = 0.0;
    g.Nut = 0.0;
    g.Steer = 0.0;
    g.Heat = 0.0;
    g.Gas = 0.0;
    g.Stop = 0.0;
    g.Smoke = 0.0;
    g.Rate = 0.0;
    g.Place = 0.0;
    g.Gold = if g.t > 74.0 { 1.0 } else { 0.0 };
    g.PINK = v3(1.0, 0.10, 0.42);
    g.BLUE = v3(0.06, 0.50, 1.0);
    g.WARM = v3(1.0, 0.62, 0.30);
    if g.Where == 0 {
        // Burning from 6 to 16, away at 17, back from 21 to 24.5. Place the very end it only stands there, ticking as it cools.
        g.u = if g.t > 142.0 { g.t - 150.0 + 5.6 } else { g.t };
        let spool = ss(5.6, 8.2, g.u) * (1.0 - ss(17.5, 18.0, g.u));
        g.Gas = max(ss(5.0, 5.4, g.u) * (1.0 - ss(17.0, 17.6, g.u)), max(during(g.u, 3.2, 3.9, 0.25), during(g.u, 4.2, 4.8, 0.2)));
        let go = max(g.u - 16.2, 0.0);
        let come = sat((24.6 - g.u) / 3.6);
        g.Place = if g.u < 20.0 { -1.6 * go * go } else { 2.9 * come * come };
        if g.t > 142.0 {
            let in_ = sat((145.6 - g.t) / 2.6);
            g.Place = 2.7 * in_ * in_;
        }
        g.Place += spool * (n1(g.u * 31.0) - 0.5) * 0.008 + g.Gas * (n1(g.u * 43.0) - 0.5) * 0.003;
        g.Rate = spool * 46.0 + (if g.u < 20.0 { 9.6 * go } else { 0.0 });
        // The angle is the sum of its speed, worked out by hand so that it never jumps.
        let w = max(min(g.u, 17.5), 5.6) - 5.6;
        let r = min(w, 2.6);
        g.Spin = -(46.0 * (r * r * r / (2.6 * 2.6) - r * r * r * r / (2.0 * 2.6 * 2.6 * 2.6)) + 46.0 * max(w - 2.6, 0.0));
        if g.u > 20.0 || g.t > 142.0 {
            g.Spin = g.Place / 0.33;
            g.Rate = 0.0;
        }
        g.Stop = if g.t > 142.0 { 1.0 - ss(146.0, 148.0, g.t) } else { ss(20.8, 21.2, g.u) * (1.0 - ss(28.0, 30.0, g.u)) + (1.0 - ss(1.0, 4.6, g.u)) };
        g.Heat = if g.t > 142.0 { 0.0 } else { ss(21.0, 23.6, g.u) * (1.0 - ss(24.6, 30.5, g.u)) };
        g.Smoke = if g.t > 142.0 { 0.0 } else { ss(6.3, 10.5, g.u) * (1.0 - ss(18.5, 24.0, g.u)) + 0.45 * ss(21.2, 22.6, g.u) * (1.0 - ss(24.4, 28.5, g.u)) };
    } else if g.Where == 1 {
        // Place speed through the wet city: one long slide, then hard on the brakes.
        g.u = g.t - 31.0;
        let slide = during(g.u, 9.0, 20.0, 2.2);
        let brake = during(g.u, 23.0, 29.5, 1.0);
        g.Place = 0.10 * sin(g.u * 0.7) - 0.16 * slide + 1.9 * (1.0 - ss(0.0, 2.2, g.u)) - 2.6 * ss(29.3, 31.0, g.u);
        g.Rate = lerp(30.0, 9.0, brake);
        g.Spin = -g.u * 30.0;
        g.Steer = slide * 0.30;
        g.Place += (n1(g.u * 27.0) - 0.5) * 0.007;
        g.Stop = brake;
        g.Heat = ss(23.4, 26.5, g.u);
        g.Smoke = 0.55 * slide;
        g.Gas = during(g.u, 20.5, 21.3, 0.2);
        g.PINK = v3(1.0, 0.26, 0.10);
        g.BLUE = v3(0.10, 0.36, 1.0);
        g.WARM = v3(1.0, 0.80, 0.55);
    } else if g.Where == 2 {
        // In the workshop: up, nut off, wheel off, a golden one on, nut on, down.
        g.u = g.t - 62.0;
        g.Lift = ss(2.0, 4.2, g.u) * (1.0 - ss(21.4, 23.2, g.u)) * 0.060;
        g.Nut = ss(5.2, 7.4, g.u) * (1.0 - ss(17.0, 19.2, g.u));
        g.Off = if g.u < 12.0 { ss(7.8, 11.2, g.u) } else { 1.0 - ss(12.8, 16.4, g.u) };
        g.Spin = (if g.u < 12.0 { 0.0 } else { 1.1 }) + 0.30 * sin(g.u * 1.1) * ss(4.0, 5.0, g.u) * (1.0 - ss(20.0, 22.0, g.u)) * (1.0 - g.Off);
        g.Place = 2.3 * sq(1.0 - ss(0.0, 1.8, g.u)) - 2.6 * ss(24.6, 26.0, g.u);
        g.PINK = v3(1.0, 0.86, 0.66);
        g.BLUE = v3(0.62, 0.80, 1.0);
        g.WARM = v3(1.0, 0.95, 0.86);
    } else if g.Where == 3 {
        // A track of gravel in the evening sun: sliding, leaping over a crest, landing in its own dust.
        g.u = g.t - 88.0;
        let jump = max(sin(sat((g.u - 12.5) / 1.7) * PI), sin(sat((g.u - 21.4) / 1.5) * PI) * 0.8);
        let slide = during(g.u, 3.5, 11.0, 1.6) + during(g.u, 15.5, 20.5, 1.4);
        g.Place = 0.12 * sin(g.u * 0.9) - 0.12 * slide + 2.1 * sq(1.0 - ss(0.0, 1.8, g.u)) - 2.7 * ss(27.4, 29.0, g.u);
        g.Lift = 0.135 * jump + 0.012 * abs(sin(g.u * 17.0)) * (1.0 - jump) - 0.020 * during(g.u, 14.1, 15.0, 0.25);
        g.Rate = 24.0;
        g.Spin = -g.u * 24.0;
        g.Steer = slide * 0.34 * (if g.u > 13.0 { -1.0 } else { 1.0 });
        g.Smoke = (0.35 + 0.65 * slide) * (1.0 - jump);
        g.Gas = during(g.u, 20.8, 21.5, 0.15) + during(g.u, 11.9, 12.4, 0.15);
        g.PINK = v3(1.0, 0.42, 0.12);
        g.BLUE = v3(0.42, 0.46, 0.80);
        g.WARM = v3(1.0, 0.70, 0.36);
    } else {
        // Ice under the northern lights: it spins helplessly, then grips, and glides away.
        g.u = g.t - 117.0;
        let grip = ss(9.5, 11.0, g.u);
        g.Place = 0.05 * sin(g.u * 0.6) + 2.3 * sq(1.0 - ss(0.0, 2.4, g.u)) + 0.24 * sin(sat((g.u - 11.0) / 9.0) * TAU) - 2.6 * ss(23.6, 26.0, g.u);
        g.Rate = lerp(4.0 + 34.0 * during(g.u, 4.0, 9.8, 1.2), 13.0, grip);
        g.Spin = -(if g.u < 4.0 { g.u * 4.0 } else { 16.0 + (g.u - 4.0) * 26.0 });
        g.Steer = 0.24 * sin(g.u * 0.8) * grip;
        g.Smoke = 0.75 * during(g.u, 4.0, 10.5, 1.3) + 0.40 * grip;
        g.PINK = v3(0.55, 0.22, 1.0);
        g.BLUE = v3(0.06, 0.95, 0.55);
        g.WARM = v3(0.62, 0.80, 1.0);
        g.Stop = during(g.u, 20.5, 23.0, 0.5);
    }
}

pub fn cast(s: &mut Stage) {
    // As the shutter opens, and as it closes.
    let (mut a, mut g) = (G::new(s), G::new(s));
    plan(&mut a, 0.0);
    plan(&mut g, 1.0);
    let (time, t) = (s.t, s.t % 150.0);
    if g.Where != a.Where || (g.Place - a.Place).abs() > 0.5 {
        (a.Spin, a.Place) = (g.Spin, g.Place);
    }
    let wraps = (g.Spin / TAU).trunc() * TAU;
    // From one place to the next through a moment of dark.
    let dark = FROM[1..6].iter().map(|f| ss(0.10, 0.75, (t - f).abs())).fold(1.0, f32::min);
    s.put(0, (g.Where as f32, t, g.u, dark));
    s.put(1, (a.Spin - wraps, g.Spin - wraps, a.Place, g.Place));
    s.put(2, (g.Lift, g.Rate, g.Heat, g.Smoke));
    // Bits of rubber and sparks off the floor; stones; chips of ice; drops.
    let hot = match g.Where {
        0 if t > 142.0 => 0.0,
        0 => on(g.Rate >= 14.0) * (1.0 - ss(16.5, 17.0, t)) + 0.8 * g.Heat * on(t >= 21.2) * (1.0 - ss(23.8, 24.2, t)),
        1 => g.Smoke + 0.4,
        2 => 0.0,
        _ => g.Smoke,
    };
    s.put(3, (g.Gas, g.Stop, g.Steer, hot));
    s.put(4, (g.Off, g.Nut, g.Gold, g.Gas * ss(0.55, 0.8, n1(time * 13.0))));
    s.put(5, (g.PINK, if n1(time * 9.0) >= 0.2 { 1.0 } else { 0.3 }));
    s.put(6, g.BLUE);
    s.put(7, g.WARM);
    // The gun brings the nut, or takes it along.
    let u = g.u;
    let here = ss(3.9, 5.1, u) * (1.0 - ss(7.5, 8.6, u)) + ss(15.6, 17.0, u) * (1.0 - ss(19.3, 20.4, u));
    let work = during(u, 5.2, 7.5, 0.2) + during(u, 17.0, 19.3, 0.2);
    let tip = v2(g.Place - 0.05, -0.072 + g.Lift) + v2(0.95, -0.25) * (1.0 - here) + v2((time * 71.0).sin(), (time * 83.0).cos()) * (0.005 * work);
    s.put(8, (tip, if g.Where == 2 { here } else { 0.0 }, work));
    for j in 0..14 {
        let n = j as f32;
        let life = time * if g.Where == 3 { 1.5 } else { 2.1 } + h11(n * 3.1);
        let (id, l) = (life.floor() * 14.0 + n, frac(life));
        let v = v2(0.55 + 0.9 * h11(id), 0.25 + if g.Where == 3 { 1.15 } else { 0.75 } * h11(id + 5.0));
        let o = v2(-0.04 + g.Place + v.x * l, -0.392 + v.y * l - 1.5 * l * l);
        s.put(9 + j, (o, l, id % 4096.0));
        s.put(23 + j, (o - v2(v.x, v.y - 3.0 * l) * 0.020, 0.0, 0.0));
    }
}
