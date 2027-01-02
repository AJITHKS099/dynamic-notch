//! The butterfly: everything it does from egg to egg, and who else comes by.
#![allow(non_snake_case, unused_mut, unused_assignments)]

use super::*;
use std::f32::consts::PI;

const NEST: [V4; 15] = [v4(0.0, -0.262, -0.098, 2.75), v4(7.0, -0.262, -0.100, 2.45), v4(11.0, -0.31, -0.105, 1.70), v4(14.5, -0.44, -0.10, 1.50), v4(24.5, -0.02, -0.125, 1.30), v4(27.5, 0.08, -0.07, 1.15), v4(31.0, 0.03, 0.22, 1.20), v4(34.0, -0.10, 0.22, 1.30), v4(39.0, -0.14, 0.195, 1.65), v4(44.0, -0.02, 0.03, 0.18), v4(57.0, -0.02, 0.03, 0.10), v4(61.5, -0.15, 0.195, 2.0), v4(66.5, -0.15, 0.15, 1.75), v4(75.0, -0.20, 0.075, 1.05), v4(81.1, 0.02, 0.14, 0.60)];
const FIELD: [V4; 16] = [v4(81.0, -0.52, 0.22, 0.55), v4(83.2, -0.26, 0.22, 0.60), v4(86.0, -0.28, 0.14, 0.60), v4(89.2, 0.08, 0.14, 0.95), v4(92.0, 0.10, 0.135, 1.35), v4(98.3, 0.13, 0.125, 1.55), v4(102.5, -0.10, 0.06, 0.45), v4(106.0, -0.58, 0.00, 1.35), v4(114.0, -0.60, 0.00, 1.20), v4(119.0, 0.04, 0.0, 0.0), v4(124.0, 0.10, 0.05, 0.30), v4(130.0, 0.28, 0.03, 0.70), v4(137.0, 0.02, 0.07, 0.25), v4(143.0, -0.52, 0.16, 0.95), v4(147.0, -0.60, 0.215, 2.2), v4(150.1, -0.605, 0.220, 2.75)];

fn stem(y: f32) -> V2 {
    v2(0.10 + 0.16 * (y + 0.1) * (y + 0.1) - 0.045 * (y * 3.0).sin(), y)
}

/// Lights out of focus, as far away as each is: where they are seen on the picture.
fn discs(s: &mut Stage, cam: V2, near: f32, room: usize, all: impl Iterator<Item = (V2, f32, f32, f32, f32)>) {
    let mut v = vec![];
    for (o, size, far, hue, light) in all {
        let zoom = lerp(1.0, near, 1.0 / far);
        let (at, z) = ((o - cam / far) * zoom, size * zoom);
        v.push((at, z + 0.02, (at, z, hue + light.clamp(0.0, 0.99)).into()));
    }
    s.sort(20, 36, room, &v);
}

/// Close to the stem: egg, caterpillar, chrysalis, and the first minutes with wings.
fn nursery(s: &mut Stage, t: f32) {
    let (time, wide) = (s.t, s.wide());
    let (cam, near, _) = shot(&NEST, t).held(time);
    s.put(1, (cam, near, 0.0));
    let wind = 0.5 * (time * 0.8).sin() + 0.3 * (time * 1.9 + 1.0).sin();
    // A day, a night, a day.
    let night = during(t, 47.0, 59.0, 3.0);
    let dusk = during(t, 42.0, 49.0, 2.5) + 0.7 * during(t, 57.0, 63.0, 2.5);
    s.put(2, (night, dusk, during(t, 41.5, 62.0, 3.0), 1.0 - ss(8.0, 12.0, t) + ss(56.0, 61.0, t) * (1.0 - ss(70.0, 75.0, t))));
    // A firefly looks at the sleeper, and lights whatever it passes.
    let fly = during(t, 48.5, 58.0, 1.0);
    let light = lerp(lerp(v3(1.0, 1.0, 1.0), v3(0.13, 0.19, 0.36), night), v3(1.2, 0.70, 0.42), dusk * 0.7);
    s.put(3, (light, fly * (0.55 + 0.45 * (t * 4.0).sin())));
    let m = (t - 46.0) / 14.0;
    let room = if wide { 2.7 } else { 1.15 };
    s.put(4, (v2(-0.155 + 0.17 * (t * 1.3).sin() - 0.9 * (1.0 - fly), 0.20 + 0.12 * (t * 2.1 + 1.0).sin() + 0.1 * (1.0 - fly)), v2(lerp(-room, room, m), -0.12 + 0.46 * (sat(m) * PI).sin())));
    let (a0, a1) = (stem(-0.20), stem(0.16));
    s.put(5, (a0, a1));
    s.put(6, (V2::at(0.10 + 0.010 * wind), V2::at(0.55 + 0.012 * wind)));
    let eaten = lerp(0.0, 0.87, ss(11.8, 25.0, t));
    // An ant finds the egg, feels it, and goes around it.
    let x = -0.62 + 0.30 * ss(0.3, 2.6, t) + 0.40 * ss(4.0, 8.5, t);
    s.put(7, (eaten, if t < 2.7 || t > 4.0 { t } else { 2.7 } * 15.0, 0.0, 0.0));
    s.put(8, (a0 + v2(x, 0.094 + 0.022 * ((x + 0.62) * 7.0).sin() + 0.020 * during(t, 4.3, 6.8, 1.0)), 0.10 * (x * 7.0).cos(), on(t < 9.0)));
    s.put(9, (a0 + v2(-0.40, 0.088 + 0.004 * wind), ss(7.2, 8.2, t), 0.0));
    // The chrysalis sways when it is touched, and when something stirs in it.
    let sway = 0.02 * (t * 1.1).sin() + 0.16 * (t * 13.0).sin() * during(t, 37.8, 40.5, 0.8) + 0.09 * (t * 15.0).sin() * (-sq((t - 61.5) * 1.4)).exp() + 0.05 * (t * 19.0).sin() * during(t, 63.6, 66.0, 0.5);
    s.put(10, (v2(-0.155 + 0.020 * (1.0 - ss(36.6, 38.2, t)), 0.305), V2::at(sway)));
    s.put(11, (on(t >= 35.7) * (1.0 - ss(69.5, 71.5, t) * 0.55), ss(58.0, 65.0, t), ss(64.0, 66.5, t), lerp(0.34, 1.0, ss(35.8, 38.2, t))));

    // It hatches, eats, grows, and climbs.
    let grown = ss(7.6, 24.0, t);
    let (size, long) = (lerp(0.010, 0.030, grown) * 0.82, lerp(0.034, 0.215, grown));
    let side = v2(-0.018, 0.0);
    let (mut tail, mut head, mut lift) = (V2::default(), V2::default(), 0.0);
    if t < 25.0 {
        let (go, out, bite) = (ss(9.3, 12.3, t), ss(7.4, 9.0, t), ss(11.8, 12.6, t));
        let front = 0.665 - 0.52 * eaten;
        let h = v2(lerp(0.385, front - 0.035, go), lerp(0.088, 0.052, go)) + v2(0.016 * (t * 3.4).sin(), 0.052 * (t * 3.4).cos()) * bite;
        let b = v2((h.x - long * lerp(0.2, 1.0, out)).max(0.005), lerp(0.088, 0.030, go) + 0.012 * (t * 0.7).sin() * go);
        head = a0 + v2(-h.x, h.y).turn(-0.10) + v2(0.010, 0.010) * (1.0 - out);
        tail = a0 + v2(-b.x, b.y).turn(-0.10);
        lift = 0.15;
    } else if t < 27.5 {
        let a = lerp(PI - 0.22, PI * 0.5, ss(25.0, 27.5, t));
        tail = stem(-0.20) + v2(-0.008, 0.022 * (1.0 - ss(25.0, 27.5, t)));
        head = tail + V2::at(a) * lerp(0.160, 0.215, ss(25.0, 27.0, t));
    } else if t < 31.2 {
        let u = ss(27.5, 31.2, t);
        tail = stem(lerp(-0.20, 0.125, u)) + side;
        head = stem(lerp(0.015, 0.335, u)) + side;
    } else {
        let (u, hang, twig) = (ss(31.2, 33.6, t), ss(33.8, 35.6, t), v2(-0.155, 0.300));
        tail = lerp(lerp(stem(0.125) + side, twig + v2(0.03, 0.01), u), twig, hang);
        head = lerp(stem(0.335) + side, twig + v2(-0.16, 0.022), ss(0.0, 0.75, u));
        if hang >= 0.001 {
            head = twig + V2::at(lerp(PI, PI * 1.5, hang)) * 0.165 + v2(0.02 * (t * 3.0).sin(), 0.0);
        }
        head = lerp(head, twig + v2(0.0, -0.012), ss(36.0, 37.7, t));
    }
    s.put(12, (tail, head));
    s.put(13, (lerp(size, 0.0225, ss(30.0, 34.0, t)), t * 5.0, lift, ss(7.3, 7.9, t) * (1.0 - ss(37.6, 38.4, t))));
    // A ladybird comes along the leaf, meets it, opens up and is gone.
    let (u, up) = (ss(14.5, 19.0, t), (t - 20.6).max(0.0));
    s.put(14, (a0 + lerp(v2(0.02, 0.055), v2(-0.155, 0.118), u) + v2(-0.10, 0.16) * (up * up), if t > 14.5 && t < 24.5 { ss(20.0, 20.5, t) } else { -1.0 }, t * 11.0 * on(t <= 19.0)));
    // A bee looks in while it climbs.
    let u = (t - 26.5) / 6.5;
    s.put(15, (v2(lerp(0.62, -0.72, u) + 0.10 * (u * 9.0).sin(), 0.10 + 0.15 * u + 0.05 * (u * 12.0).sin()), -1.0, on(t > 26.5 && t < 33.0)));
    // By night a snail goes up the other leaf: hours, so it seems to run.
    s.put(16, (a1 + v2(lerp(0.60, 0.02, (t - 45.0) / 17.0), 0.012).turn(-0.55 - 0.012 * wind), on(t > 45.0 && t < 62.0), 0.0));
    // Out: first crumpled wings, then they fill, and it tries them.
    let (out, fill, go, tries) = (ss(65.0, 68.0, t), ss(67.0, 75.5, t), ss(78.8, 81.0, t), ss(76.0, 78.0, t));
    let at = v2(-0.150, 0.140 - 0.035 * out) + v2(0.5, 0.42) * go + v2(0.0, -0.35) * (go * (1.0 - go));
    s.put(17, (at, lerp(0.22, 0.80, fill) * lerp(0.5, 1.0, out), 1.15));
    let beat = lerp(1.5, 0.75 + 0.55 * (t * 1.3).sin() * (1.0 - tries) + tries * (0.3 + (t * 13.0).sin()), ss(73.0, 76.0, t));
    s.put(18, (1.10 - 0.25 * fill, 0.2, beat, out));
    let spread = if wide { 5.6 } else { 2.4 };
    let all = (0..if wide { 30 } else { 15 }).map(|i| {
        let n = i as f32;
        let r = h22(v2(n, 8.1));
        (v2((r.x - 0.5) * spread, r.y * 1.3 - 0.65), 0.05 + 0.085 * h11(n + 2.0), 2.2 + 2.0 * h11(n + 4.0), on(h11(n + 9.0) >= 0.6), (0.030 + 0.040 * h11(n + 5.0)) * (1.0 - 0.85 * night))
    });
    discs(s, cam, near, 160, all);
}

/// The meadow: flowers and friends, rain, a dance at sunset, an egg.
fn meadow(s: &mut Stage, t: f32) {
    let (time, wide) = (s.t, s.wide());
    let (cam, near, _) = shot(&FIELD, t).held(time);
    s.put(1, (cam, near, 0.0));
    let wet = during(t, 103.5, 116.0, 2.0);
    let (eve, late) = (ss(119.0, 127.0, t), ss(136.0, 148.0, t));
    let wind = (0.5 * (time * 0.8).sin() + 0.3 * (time * 1.9 + 1.0).sin()) * (1.0 + wet * 0.8);
    s.put(0, (t, 0.0, wind, 1.0));
    s.put(2, (wet, ss(114.0, 117.0, t) * (1.0 - ss(124.0, 128.0, t)), eve, late));
    s.put(3, (-0.46, lerp(0.24, -0.02, eve) - 0.5 * late, 0.0, 0.0));
    let (daisy, seat) = (v2(-0.38 + 0.014 * wind, -0.115), v2(0.155 + 0.014 * wind, 0.010));
    s.put(4, (daisy, seat));
    let u = t - 81.0;
    // A bee at work on the daisy until the rain comes.
    let (come, go) = (ss(2.0, 5.5, u), ss(20.0, 24.0, u));
    let bee = daisy + v2(0.02 * (u * 1.1).sin() + 0.01 * (u * 7.0).sin(), 0.062 + 0.006 * (u * 9.0).sin()) + v2(0.9, 0.45) * (1.0 - come) * if wide { 2.6 } else { 1.0 } + v2(-1.0, 0.5) * go * if wide { 2.4 } else { 1.0 };
    s.put(15, (bee, if (u * 1.1 + 1.0).sin() > 0.0 { 1.0 } else { -1.0 }, on(u > 2.0 && u < 24.0)));

    // The blue one. Comes in circling, sits from 90 to 99, flees from the rain under the leaf, dances, lays its egg.
    let come = 1.0 - ss(0.0, 1.0, sat(u / 8.5));
    let sit = ss(7.8, 8.8, u) * (1.0 - ss(18.4, 19.0, u));
    let hide = ss(19.0, 22.5, u) * (1.0 - ss(35.5, 38.0, u));
    let mut at = lerp(seat + v2(0.015, 0.088) + v2(-0.95 + 0.55 * (u * 0.9).sin(), 0.10 + 0.16 * (u * 1.5).sin()) * come, v2(-0.60, -0.055 - 0.010 * wind), hide);
    let mut still = sit.max(ss(22.3, 22.8, u) * (1.0 - ss(35.0, 35.5, u)));
    // The dance: two around one another, rising.
    let (dance, a, r) = (ss(37.0, 40.0, u) * (1.0 - ss(57.5, 61.0, u)), u * 2.1, 0.21 + 0.05 * (u * 0.7).sin());
    let round = v2(a.cos(), 0.62 * a.sin()) * r;
    let mid = v2(0.05 + 0.30 * (u * 0.33 - 2.0).sin(), 0.10 + 0.13 * (u * 0.41 - 1.1).sin());
    at = lerp(at, mid + round, dance);
    let egg = v2(-0.62, 0.225 - 0.010 * wind);
    let lay = ss(58.5, 62.0, u);
    at = lerp(at, egg + v2(0.045, 0.085), lay);
    still = still.max(ss(61.8, 62.3, u) * (1.0 - ss(66.2, 66.6, u)));
    at += v2(1.0, 0.7) * sq(sat((u - 66.4) / 2.6)) + v2(0.016 * (time * 5.1).sin(), 0.034 * (time * 6.7).sin()) * (1.0 - still);
    let closed = ss(22.5, 23.2, u) * (1.0 - ss(34.6, 35.3, u));
    let rest = lerp(0.70 + 0.66 * (time * 1.25).sin(), 1.45 - 0.25 * sq(sq((time * 1.9).sin())), closed);
    let beat = lerp(0.35 + 1.05 * (time * 15.5).sin(), rest, still);
    let way = if u < 9.0 { 0.45 + 0.5 * (u * 0.9).sin() } else if dance > 0.5 { 0.5 + 0.6 * a.sin() } else { 2.5 };
    let yaw = match (lay > 0.5, hide > 0.5) {
        (true, _) => 0.55,
        (_, true) => 2.6,
        _ => lerp(way, 0.52 + 0.45 * (time * 0.35).sin(), sit),
    };
    s.put(17, (at, lerp(0.74, 0.58, hide), yaw));
    s.put(18, (lerp(0.42, 0.30, still), 0.15 * (time * 0.7).sin(), beat, 1.0));
    // Two others, farther away; they too are gone while it rains.
    let (u1, u2, gone) = (t * 0.23, t * 0.31 + 2.0, ss(103.0, 106.0, t) * (1.0 - ss(115.0, 119.0, t)));
    let far = if wide { 2.2 } else { 1.0 };
    let second = v2(0.60 * far + 0.34 * far * u2.sin(), 0.27 + 0.09 * (u2 * 1.9).sin() + 0.018 * (time * 7.3).sin()) + v2(1.2 * far, 0.5) * gone;
    let third = v2(-0.52 * far + 0.42 * far * u1.sin(), 0.16 + 0.13 * (u1 * 2.3).sin() + 0.025 * (time * 6.1).sin()) + v2(1.9 * far, 0.4) * gone;
    s.put(9, (second, if u2.cos() > 0.0 { 0.5 } else { 2.6 }, 0.35 + (time * 17.0).sin()));
    s.put(10, (third, if u1.cos() > 0.0 { 0.45 } else { 2.7 }, 0.35 + 1.02 * (time * 13.5 + 1.0).sin()));
    // Its partner in the dance.
    let away = if u < 50.0 { v2(1.6, 0.3) } else { v2(1.5, 0.6) } * if wide { 1.9 } else { 1.0 };
    let mate = mid - round + away * (1.0 - dance) + v2(0.014 * (time * 5.7).sin(), 0.030 * (time * 6.1 + 1.0).sin());
    s.put(11, (mate, 0.5 - 0.6 * a.sin(), 0.35 + 1.05 * (time * 14.3 + 2.0).sin()));
    s.put(12, (on(u > 35.0 && u < 64.0), on(a.sin() < 0.0), 0.12 * time.sin(), 0.0));
    // A dandelion. In the last sun the wind takes it apart.
    let puff = v2(0.615 + 0.016 * wind, 0.005);
    s.put(5, (puff, hide, ss(64.2, 65.0, u)));
    s.put(6, (egg, 0.0, 0.0));
    for i in 0..34 {
        let n = i as f32;
        let dir = V2::at(n * 2.39996);
        let since = (t - 126.0 - 7.5 * h11(n * 1.7 + 3.0)).max(0.0);
        let way = v2(-0.085 * since - 0.016 * since * since * (0.6 + h11(n)), 0.050 * since + 0.035 * (since * 1.3 + n).sin() - 0.035 * n.sin());
        let loose = since > 0.0;
        let o = puff + dir * (0.078 * ((n + 2.0) / 36.0).sqrt()) + if loose { way } else { V2::default() };
        s.put(206 + i, (o, if loose { v2(0.35 * (since * 1.7 + n).sin(), 1.0).unit() } else { dir }));
    }
    // Drops that run along the leaf's edge and fall.
    let after = ss(114.0, 117.0, t) * (1.0 - ss(124.0, 128.0, t));
    for i in 0..5 {
        let n = i as f32;
        let l = frac(t * (0.35 + 0.07 * n) + n * 0.27);
        let y = 0.035 - 0.020 * (n - 2.0).abs() - 0.010 * wind - if l > 0.7 { sq(l - 0.7) * 9.0 } else { 0.0 };
        s.put(200 + i, (-0.90 + 0.13 * n, y, 0.0145 * ss(0.0, 0.6, l) * wet.max(after), 0.0));
    }
    // Pollen in the light; fireflies as it gets dark.
    let (many, room) = if wide { (28, 6.0) } else { (15, 2.3) };
    let mut dust = vec![];
    for i in 0..many {
        let n = i as f32;
        let o = v2((frac(h11(n) + time * 0.008 * (1.0 + h11(n + 3.0)) * 2.3 / room) - 0.5) * room, -0.35 + 0.8 * h11(n + 6.0) + 0.05 * (time * 0.5 + n * 2.0).sin());
        dust.push((o, 0.07, (o, (0.5 + 0.5 * (time * 1.3 + n * 4.0).sin()) * 0.9, 0.0).into()));
    }
    s.sort(126, 142, 58, &dust);
    let spread = if wide { 5.8 } else { 2.2 };
    let all = (0..if wide { 30 } else { 15 }).map(|i| {
        let n = i as f32;
        let (r, h) = (h22(v2(n, 6.1)), h11(n + 9.0));
        let hue = if h < 0.5 { 2.0 } else if h < 0.75 { 3.0 } else { 4.0 };
        let light = (0.040 + 0.050 * h11(n + 5.0)) * (0.8 + 0.2 * (time * 0.4 + n).sin()) * (1.0 - wet * 0.6) * (1.0 - late * 0.7);
        (v2((r.x - 0.5) * spread + 0.015 * wind, 0.46 - 0.75 * r.y), 0.035 + 0.055 * h11(n + 2.0), 2.5 + 2.0 * h11(n), hue, light)
    });
    discs(s, cam, near, 90, all);
}

pub fn cast(s: &mut Stage) {
    let t = s.t % 150.0;
    if t < 81.0 {
        nursery(s, t);
        s.put(0, (t, 0.0, 0.5 * (s.t * 0.8).sin() + 0.3 * (s.t * 1.9 + 1.0).sin(), 0.0));
    } else {
        meadow(s, t);
    }
    s.k[0][1] = ss(0.0, 0.8, t) * ss(0.05, 0.7, (t - 81.0).abs()) * (1.0 - ss(149.2, 150.0, t));
}
