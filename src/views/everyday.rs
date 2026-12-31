//! Scenes that belong to no day or country. Like the festive ones, each is a pure function of time.

use super::festive::oval;
use super::season::{edge, halo, rnd, spread};
use super::*;
use crate::anim::smooth;
use std::f32::consts::{PI, TAU};

/// A wheel with spokes, turned by `a`.
fn wheel(g: &Gfx, (x, y): (f32, f32), rad: f32, a: f32, rim: Col) {
    g.circle(x, y, rad, hex(0x1B1B1E));
    g.ring(x, y, rad - 0.5, 1.0, hex(0x55555C));
    g.circle(x, y, rad * 0.58, rim);
    for i in 0..3 {
        let (s, c) = (a + i as f32 * TAU / 3.0).sin_cos();
        g.line(&[(x, y), (x + c * rad * 0.56, y + s * rad * 0.56)], rad * 0.17, hex(0x2A2A2E));
    }
}
/// The road or ground rushing by, and streaks of air.
fn rush(g: &Gfx, b: R, t: f32, base: f32, speed: f32) {
    g.line(&[(b.x + 4.0, base), (b.x + b.w - 4.0, base)], 1.0, FG.a(0.22));
    for i in 0..7 {
        let q = 1.0 - (spread(i) + t * speed).fract();
        let x = b.x - 14.0 + q * (b.w + 28.0);
        g.line(&[(x - 5.0, base + 4.5), (x + 5.0, base + 4.5)], 1.6, FG.a(0.42 * edge(b, x)));
    }
    for i in 0..8 {
        let q = 1.0 - (spread(i * 3 + 1) + t * speed * (0.9 + 0.6 * rnd(i, 1))).fract();
        let (x, y) = (b.x - 14.0 + q * (b.w + 28.0), b.y + 7.0 + (base - b.y - 16.0) * rnd(i, 2));
        g.line(&[(x - 7.0, y), (x + 7.0, y)], 0.9, FG.a((0.10 + 0.2 * rnd(i, 3)) * edge(b, x)));
    }
}

/// A racing car at full speed, now and then a little ahead or behind.
pub fn race(g: &Gfx, b: R, t: f32) {
    let base = b.y + b.h - 15.0;
    rush(g, b, t, base, 1.9);
    let x = b.cx() + (t * 0.8).sin() * b.w * 0.09 + (t * 2.3).sin() * 1.2;
    let y = base + (t * 23.0).sin() * 0.35;
    let (red, dark) = (hex(0xF03A30), hex(0x8E1712));
    let at = |l: &[(f32, f32)]| -> Vec<(f32, f32)> { l.iter().map(|p| (x + p.0, y + p.1)).collect() };
    // Its shadow, the wing at the back and the one in front.
    oval(g, (x, base + 0.8), (31.0, 1.7), 0.0, 0.0, hex(0).a(0.5));
    g.fill_poly(&at(&[(-31.0, -18.0), (-21.0, -18.0), (-21.0, -15.4), (-31.0, -15.4)]), red);
    g.fill_poly(&at(&[(-28.0, -16.0), (-25.0, -16.0), (-22.0, -8.0), (-26.0, -8.0)]), dark);
    g.fill_poly(&at(&[(23.0, -3.8), (33.5, -2.6), (33.5, -1.0), (23.0, -1.0)]), hex(0xF4F4F6));
    g.fill_poly(&at(&[(-28.0, -9.0), (-16.0, -11.0), (-9.0, -15.5), (-3.0, -16.0), (0.0, -11.0), (9.0, -10.0), (31.0, -4.6), (31.0, -2.2), (-28.0, -2.2)]), red);
    g.fill_poly(&at(&[(-24.0, -5.6), (12.0, -5.6), (22.0, -3.6), (-24.0, -3.6)]), hex(0xF4F4F6));
    // The driver.
    g.circle(x + 3.0, y - 12.6, 3.6, hex(0xFFD23F));
    g.fill_poly(&at(&[(3.4, -14.2), (6.6, -13.4), (6.4, -11.4), (3.4, -11.6)]), hex(0x16161A));
    let a = t * 26.0;
    wheel(g, (x - 19.0, base - 6.2), 6.4, a, hex(0xC9CBD1));
    wheel(g, (x + 18.0, base - 5.4), 5.6, a + 1.0, hex(0xC9CBD1));
    // Sparks from under the floor.
    for i in 0..6 {
        let p = (t * 3.4 + spread(i)).fract();
        let sx = x - 24.0 - p * 22.0;
        g.circle(sx, base - 1.0 - (p * PI).sin() * (3.0 + 5.0 * rnd(i, (t * 3.4 + spread(i)) as i32)), 0.9, hex(0xFFC04A).a((1.0 - p) * edge(b, sx)));
    }
}

/// A tire spinning on the spot, with its smoke.
pub fn tire(g: &Gfx, b: R, t: f32) {
    let base = b.y + b.h - 12.0;
    let x = b.cx() + 4.0 + (t * 31.0).sin() * 0.3;
    // Grips now and then: slower, and less smoke.
    let hot = 0.72 + 0.28 * (t * 0.9).sin();
    g.line(&[(b.x + 4.0, base), (b.x + b.w - 4.0, base)], 1.0, FG.a(0.22));
    for i in 0..16 {
        let p = (t * 0.75 + spread(i)).fract();
        let n = (t * 0.75 + spread(i)) as i32;
        let sx = x - 8.0 - p * (24.0 + 16.0 * rnd(i, n));
        let sy = base - 3.0 - p * (8.0 + 22.0 * rnd(i, n + 7));
        let a = 0.30 * hot * (1.0 - p) * smooth(0.0, 0.1, p) * edge(b, sx);
        g.circle(sx, sy, 3.0 + 8.0 * p, hex(0xC8CCD4).a(a));
        g.circle(sx, sy, 1.6 + 5.0 * p, hex(0xE8EBF0).a(a * 0.8));
    }
    let (y, rad) = (base - 20.0, 20.0);
    // Integrated by hand, so that it slows down and never jumps.
    let a = t * 15.0 - 5.0 * (t * 0.9).cos();
    g.circle(x, y, rad, hex(0x19191C));
    for i in 0..20 {
        let (s, c) = (a + i as f32 * TAU / 20.0).sin_cos();
        g.line(&[(x + c * (rad - 3.2), y + s * (rad - 3.2)), (x + c * (rad + 0.4), y + s * (rad + 0.4))], 1.7, hex(0x4C4C53));
    }
    g.ring(x, y, rad - 4.6, 0.9, hex(0x3A3A40));
    g.circle(x, y, 12.0, hex(0x8D919B));
    g.circle(x, y, 10.6, hex(0x26262B));
    for i in 0..5 {
        let m = a + i as f32 * TAU / 5.0;
        let at = |d: f32, w: f32| (x + (m + w).cos() * d, y + (m + w).sin() * d);
        g.fill_poly(&[at(2.0, -0.9), at(11.0, -0.20), at(11.0, 0.20), at(2.0, 0.9)], hex(0xD5D8DF));
    }
    g.circle(x, y, 3.0, hex(0xF03A30));
    // Hot stones thrown back.
    for i in 0..7 {
        let q = t * 2.1 + spread(i * 5);
        let (p, n) = (q.fract(), q as i32);
        let sx = x - 6.0 - p * (20.0 + 18.0 * rnd(i, n));
        g.circle(sx, base - 1.5 - (p * PI).sin() * 12.0 * rnd(i, n + 3), 0.9, hex(0xFFB03A).a((1.0 - p) * hot * edge(b, sx)));
    }
}

/// A rocket climbing among the stars.
pub fn rocket(g: &Gfx, b: R, t: f32) {
    for i in 0..18 {
        let q = (spread(i * 7) + t * (0.12 + 0.22 * rnd(i, 1))).fract();
        let (x, y) = (b.x + b.w * spread(i * 3 + 1), b.y - 3.0 + q * (b.h + 6.0));
        let long = 1.0 + 5.0 * rnd(i, 1);
        g.line(&[(x, y - long), (x, y)], 0.9, FG.a((0.25 + 0.45 * rnd(i, 2)) * edge(b, x)));
    }
    let (x, y) = (b.cx() + (t * 1.1).sin() * 3.0, b.cy() - 4.0 + (t * 0.7).sin() * 2.0);
    let turn = (t * 1.1).cos() * 0.06;
    let (s, c) = turn.sin_cos();
    let at = |u: f32, v: f32| (x + u * c - v * s, y + u * s + v * c);
    let flick = 1.0 + 0.16 * (t * 31.0).sin() + 0.10 * (t * 47.0).sin();
    let foot = at(0.0, 15.0);
    halo(g, foot.0, foot.1, 17.0, hex(0xFF8A2A).a(0.5));
    for (w, h, col) in [(5.4, 19.0, hex(0xFF7A1F)), (3.6, 13.0, hex(0xFFC23D)), (1.9, 7.5, hex(0xFFF4C8))] {
        g.fill_poly(&[at(-w, 11.0), at(-w * 0.8, 11.0 + h * 0.4), at(0.0, 11.0 + h * flick), at(w * 0.8, 11.0 + h * 0.4), at(w, 11.0)], col);
    }
    for m in [-1.0, 1.0] {
        g.fill_poly(&[at(6.0 * m, 2.0), at(11.5 * m, 10.0), at(11.0 * m, 14.0), at(5.0 * m, 10.5)], hex(0xE5392F));
    }
    // Nose to tail along one side, and back along the other.
    let side = |p: f32| 7.4 * (p * 1.75).min(1.0).powf(0.6) * (1.0 - 0.36 * smooth(0.55, 1.0, p));
    let half = |m: f32| (0..=14).map(move |i| i as f32 / 14.0).map(move |p| (m * side(p), -19.0 + 30.5 * p));
    let hull: Vec<_> = half(1.0).chain(half(-1.0).rev()).map(|p| at(p.0, p.1)).collect();
    g.fill_poly(&hull, hex(0xF2F4F8));
    let nose: Vec<_> = half(1.0).take(5).chain(half(-1.0).take(5).collect::<Vec<_>>().into_iter().rev()).map(|p| at(p.0, p.1)).collect();
    g.fill_poly(&nose, hex(0xE5392F));
    let w = at(0.0, -3.0);
    g.circle(w.0, w.1, 3.7, hex(0x8D97A8));
    g.circle(w.0, w.1, 2.6, hex(0x4FB4F0));
}

/// A little steam train.
pub fn train(g: &Gfx, b: R, t: f32) {
    let base = b.y + b.h - 13.0;
    // Hills far away.
    for (k, (speed, high, col)) in [(3.0, 15.0, hex(0x23404A)), (7.0, 9.0, hex(0x2C5B4B))].into_iter().enumerate() {
        let mut p: Vec<_> = (0..=30).map(|i| b.x + b.w * i as f32 / 30.0).map(|x| {
            let u = (x - b.x + t * speed) * 0.075 + k as f32 * 2.0;
            (x, base - (high * (0.62 + 0.38 * u.sin()) + 2.0 * (u * 2.3).sin()) * edge(b, x))
        }).collect();
        p.extend([(b.x + b.w, base), (b.x, base)]);
        g.fill_poly(&p, col);
    }
    g.line(&[(b.x + 4.0, base), (b.x + b.w - 4.0, base)], 1.3, hex(0x9AA0AA));
    for i in 0..10 {
        let x = b.x + ((i as f32 / 10.0 - t * 0.35).rem_euclid(1.0)) * b.w;
        g.line(&[(x, base + 1.0), (x, base + 4.0)], 2.2, hex(0x7A5236).a(edge(b, x)));
    }
    let x = b.cx() + 7.0;
    let y = base - 3.0 + (t * 11.0).sin().abs() * -0.5;
    for i in 0..7 {
        let q = t * 0.6 + i as f32 / 7.0;
        let p = q.fract();
        let sx = x + 15.0 - p * 44.0;
        g.circle(sx, y - 23.0 - p * 12.0 + (q * 3.0).sin(), 1.8 + 4.2 * p, hex(0xDDE1E8).a(0.55 * (1.0 - p) * edge(b, sx)));
    }
    let bx = |l: f32, u: f32, w: f32, h: f32, c: Col| g.rect(r(x + l, y - u, w, h), 1.6, c);
    // Two waggons.
    for (k, c) in [hex(0xF2A93B), hex(0x3E9BE0)].into_iter().enumerate() {
        let l = -29.0 - 21.0 * k as f32;
        g.line(&[(x + l + 17.0, y - 2.0), (x + l + 22.0, y - 2.0)], 1.2, hex(0x9AA0AA));
        bx(l, 13.0, 18.0, 12.0, c);
        for j in 0..2 {
            bx(l + 3.0 + 7.0 * j as f32, 10.5, 5.0, 4.6, hex(0xFFF1C2));
        }
    }
    bx(-8.0, 19.0, 12.0, 18.0, hex(0xD9342B));
    bx(-9.5, 21.0, 15.0, 2.8, hex(0x7E1914));
    bx(-5.0, 15.6, 6.0, 5.6, hex(0xFFF1C2));
    bx(3.0, 13.0, 18.0, 12.0, hex(0xD9342B));
    bx(13.0, 20.0, 4.6, 8.0, hex(0x2A2A2E));
    bx(11.8, 21.6, 7.0, 2.6, hex(0x2A2A2E));
    bx(7.0, 14.6, 3.6, 2.0, hex(0xFFC74A));
    g.fill_poly(&[(x + 21.0, y - 5.0), (x + 27.0, y + 1.6), (x + 21.0, y + 1.6)], hex(0x4A4A50));
    halo(g, x + 23.0, y - 9.5, 7.0, hex(0xFFE9A0).a(0.5));
    let a = t * 9.0;
    for (l, rad) in [(-46.0, 2.6), (-37.0, 2.6), (-25.0, 2.6), (-15.0, 2.6), (-3.0, 4.0), (8.0, 4.0), (17.0, 3.0)] {
        if x + l > b.x {
            wheel(g, (x + l, base - rad), rad, a, hex(0xC9CBD1));
        }
    }
    // The rod between the big wheels.
    let (s, c) = a.sin_cos();
    g.line(&[(x - 3.0 + c * 2.0, base - 4.0 + s * 2.0), (x + 8.0 + c * 2.0, base - 4.0 + s * 2.0)], 1.3, hex(0xF4F4F6));
}

/// A paper plane looping through the clouds.
pub fn plane(g: &Gfx, b: R, t: f32) {
    for i in 0..4 {
        let q = 1.0 - (spread(i * 2) + t * (0.05 + 0.03 * i as f32)).fract();
        let (x, y) = (b.x - 16.0 + q * (b.w + 32.0), b.y + 13.0 + (b.h - 26.0) * spread(i * 3 + 1));
        for (dx, dy, rad) in [(-6.5, 1.2, 3.6), (0.0, -1.0, 5.0), (6.0, 1.4, 3.4)] {
            g.circle(x + dx, y + dy, rad, hex(0xBFD4EA).a(0.17 * edge(b, x)));
        }
    }
    let path = |t: f32| (b.cx() + (t * 0.9).sin() * b.w * 0.33, b.cy() + (t * 1.8).sin() * b.h * 0.21);
    let trail: Vec<_> = (0..30).map(|i| path(t - 0.22 - i as f32 * 0.045)).collect();
    for (i, w) in trail.windows(2).enumerate().filter(|(i, _)| i % 3 != 2) {
        g.line(w, 1.1, FG.a(0.45 * (1.0 - i as f32 / 29.0)));
    }
    let ((x, y), (px, py)) = (path(t), path(t - 0.02));
    let (dx, dy) = (x - px, y - py);
    let n = (dx * dx + dy * dy).sqrt().max(0.001);
    let (c, s) = (dx / n, dy / n);
    // Its keel always hangs down.
    let m = if c < 0.0 { -1.0 } else { 1.0 };
    let lean = (c.abs() * 2.5).min(1.0);
    let at = |u: f32, v: f32| {
        let v = v * m * (0.35 + 0.65 * lean);
        (x + u * c - v * s, y + u * s + v * c)
    };
    g.fill_poly(&[at(13.0, 0.0), at(-10.0, -8.0), at(-6.0, -0.5)], hex(0xFFFFFF));
    g.fill_poly(&[at(13.0, 0.0), at(-6.0, -0.5), at(-8.0, 5.5)], hex(0xB9C6DA));
    g.fill_poly(&[at(13.0, 0.0), at(-6.0, -0.5), at(-4.0, 2.6)], hex(0x8FA0BC));
}

/// A basketball: three bounces, then into the hoop.
pub fn ball(g: &Gfx, b: R, t: f32) {
    let base = b.y + b.h - 10.0;
    let rad = 7.6;
    g.line(&[(b.x + 4.0, base), (b.x + b.w - 4.0, base)], 1.0, FG.a(0.25));
    let (hx, hy) = (b.x + b.w - 19.0, b.y + 23.0);
    let p = (t / 3.6).fract() * 3.6;
    let from = b.x + 13.0;
    // Where it is, how flat it is pressed, and whether it falls through the net.
    let low = base - rad;
    let (x, y, flat, net) = if p < 1.95 {
        let q = p / 0.65;
        let f = q.fract();
        let h = 4.0 * f * (1.0 - f);
        (from + (hx - 40.0 - from) * p / 1.95, low - h * 25.0, 1.0 - smooth(0.0, 0.12, f.min(1.0 - f)), 0.0)
    } else if p < 2.75 {
        let q = (p - 1.95) / 0.8;
        let x0 = hx - 40.0;
        (x0 + 40.0 * q, low + (hy - 7.0 - low) * q - 4.0 * q * (1.0 - q) * 17.0, 0.0, 0.0)
    } else {
        let q = (p - 2.75) / 0.85;
        (hx, (hy - 7.0 + q * q * 52.0).min(low + q * 4.0), 0.0, smooth(0.0, 0.25, q) * (1.0 - smooth(0.5, 1.0, q)))
    };
    let a = 1.0 - smooth(3.3, 3.6, p) * 1.0;
    let a = a * smooth(0.0, 0.15, p);
    g.rect(r(hx + 11.0, hy - 17.0, 2.6, 21.0), 1.0, FG.a(0.75));
    g.line(&[(hx + 12.0, hy + 4.0), (hx + 12.0, base)], 1.6, FG.a(0.35));
    oval(g, (x, base), (rad * (0.6 + 0.4 * (y - b.y) / (base - b.y)), 1.3), 0.0, 0.0, hex(0).a(0.45 * a));
    // The back of the ring, the ball, then the net and the front of the ring.
    g.line(&[(hx - 9.5, hy), (hx + 11.0, hy)], 1.4, hex(0xB23A1E));
    let (sx, sy) = (1.0 + 0.16 * flat, 1.0 - 0.16 * flat);
    let y = y + rad * 0.16 * flat;
    let spin = t * 3.0;
    oval(g, (x, y), (rad * sx, rad * sy), 0.0, 0.0, hex(0xF0832B).a(a));
    let seam = |f: &dyn Fn(f32) -> (f32, f32)| {
        let l: Vec<_> = (0..=10).map(|i| f(i as f32 / 5.0 - 1.0)).map(|(u, v)| {
            let (s, c) = spin.sin_cos();
            (x + (u * c - v * s) * rad * sx, y + (u * s + v * c) * rad * sy)
        }).collect();
        g.line(&l, 0.9, hex(0x4A230C).a(a));
    };
    seam(&|k| (k, 0.0));
    seam(&|k| (0.0, k));
    for m in [-1.0f32, 1.0] {
        seam(&|k| (m * (0.45 + 0.30 * k * k), k * 0.66));
    }
    let deep = 12.0 + 4.0 * net;
    for i in 0..5 {
        let u = i as f32 / 2.0 - 1.0;
        for d in [-0.5, 0.5] {
            let v = (u + d).clamp(-1.0, 1.0);
            g.line(&[(hx + u * 9.0, hy), (hx + v * (5.6 + 1.5 * net), hy + deep)], 0.7, FG.a(0.55));
        }
    }
    g.line(&[(hx - 9.5, hy + 0.8), (hx + 9.5, hy + 0.8)], 2.0, hex(0xF0532B));
}

/// Fish among the weeds.
pub fn fish(g: &Gfx, b: R, t: f32) {
    for i in 0..7 {
        let x = b.x + b.w * (i as f32 + 0.5) / 7.0 + 4.0 * rnd(i, 1);
        let h = 11.0 + 13.0 * rnd(i, 2);
        let l: Vec<_> = (0..=8).map(|k| k as f32 / 8.0).map(|p| (x + (t * 1.2 + i as f32 + p * 2.6).sin() * 3.4 * p, b.y + b.h - 2.0 - h * p)).collect();
        g.line(&l, 2.2, hex(0x1F8A5B).mix(hex(0x55C98A), rnd(i, 3)).a(0.8 * edge(b, x)));
    }
    for i in 0..8 {
        let q = (spread(i * 3) + t * (0.12 + 0.08 * rnd(i, 1))).fract();
        let x = b.x + b.w * spread(i * 5 + 1) + (t * 2.0 + i as f32).sin() * 1.6;
        g.ring(x, b.y + b.h - q * b.h, 1.0 + 1.1 * rnd(i, 2), 0.7, hex(0x9BD8FF).a(0.6 * edge(b, x) * (1.0 - q)));
    }
    for (i, (speed, py, z, c, c2)) in [(0.085, 0.33, 1.0, hex(0xFF8A2B), hex(0xFFFFFF)), (-0.066, 0.60, 0.78, hex(0x3FA9F5), hex(0xFFE066)), (0.052, 0.72, 0.6, hex(0xF7D038), hex(0xFFF6CE))].into_iter().enumerate() {
        let q = (spread(i as i32 + 1) + t * speed).rem_euclid(1.0);
        let m = if speed > 0.0 { 1.0 } else { -1.0 };
        let k = i as f32 * 2.0;
        let (x, y) = (b.x - 18.0 + q * (b.w + 36.0), b.y + b.h * py + (t * 1.3 + k).sin() * 2.6);
        let a = edge(b, x).max(0.0);
        // The body bends toward the tail.
        let at = |u: f32, v: f32| (x + u * z * m, y + (v + (t * 8.0 + k + u * 0.16).sin() * (6.0 - u).max(0.0) * 0.13) * z);
        g.fill_poly(&[at(-8.0, 0.0), at(-16.0, -6.0), at(-13.5, 0.0), at(-16.0, 6.0)], c.mix(hex(0), 0.15).a(a));
        g.fill_poly(&[at(-3.0, -5.0), at(1.0, -9.5), at(5.0, -4.6)], c.mix(hex(0), 0.15).a(a));
        let up = (0..=12).map(|i| i as f32 / 12.0).map(|p| (11.0 - 21.0 * p, -6.4 * (p.powf(0.62) * PI).sin()));
        let down = (0..=12).rev().map(|i| i as f32 / 12.0).map(|p| (11.0 - 21.0 * p, 6.4 * (p.powf(0.62) * PI).sin()));
        let body: Vec<_> = up.chain(down).map(|p| at(p.0, p.1)).collect();
        g.fill_poly(&body, c.a(a));
        for u in [3.0, -3.4] {
            g.line(&[at(u, -4.6), at(u - 0.8, 0.0), at(u, 4.6)], 1.9 * z, c2.a(0.85 * a));
        }
        let e = at(7.0, -1.4);
        g.circle(e.0, e.1, 1.5 * z, hex(0xFFFFFF).a(a));
        g.circle(e.0 + 0.4 * m, e.1, 0.85 * z, hex(0x101014).a(a));
    }
}

/// A campfire under the stars.
pub fn campfire(g: &Gfx, b: R, t: f32) {
    let (x, base) = (b.cx(), b.y + b.h - 11.0);
    for i in 0..10 {
        let (sx, sy) = (b.x + b.w * spread(i * 5 + 2), b.y + 6.0 + 24.0 * rnd(i, 1));
        g.circle(sx, sy, 0.8, FG.a((0.3 + 0.3 * (t * (0.8 + rnd(i, 2)) + i as f32).sin()) * edge(b, sx)));
    }
    let glow = 0.42 + 0.05 * (t * 6.1).sin() + 0.04 * (t * 9.7).sin();
    halo(g, x, base - 10.0, 33.0, hex(0xFF7A1F).a(glow));
    for (tx, z) in [(-0.40, 1.0), (0.41, 0.85)] {
        let px = x + b.w * tx;
        for k in 0..3 {
            let (w, y, h) = ([8.0, 6.4, 4.4][k] * z, base - [2.0, 8.5, 14.5][k] * z, 10.0 * z);
            g.fill_poly(&[(px - w, y), (px, y - h), (px + w, y)], hex(0x1C5136).mix(hex(0x2F7A4D), k as f32 / 2.0));
        }
    }
    g.line(&[(b.x + 6.0, base + 0.8), (b.x + b.w - 6.0, base + 0.8)], 1.6, hex(0x3B5A3A));
    for i in 0..9 {
        let q = t * (0.5 + 0.35 * rnd(i, 1)) + spread(i);
        let (p, n) = (q.fract(), q as i32);
        let sx = x + (rnd(i, n) - 0.5) * 16.0 + (t * 3.0 + i as f32 * 2.0).sin() * 3.0 * p;
        g.circle(sx, base - 10.0 - p * 38.0, 0.9, hex(0xFFB03A).a((1.0 - p) * 0.9));
    }
    for (w, h, k, c) in [(10.0, 29.0, 0.0, hex(0xF2541B)), (7.4, 21.0, 1.7, hex(0xFF9A2B)), (4.4, 12.5, 3.1, hex(0xFFE27A))] {
        let high = h * (1.0 + 0.10 * (t * 7.3 + k).sin() + 0.06 * (t * 12.1 + k * 2.0).sin());
        let shape = |m: f32| (0..=12).map(move |i| i as f32 / 12.0).map(move |p| {
            // Round at the foot, licking to a point.
            let half = w * (p.powf(0.45) * PI).sin().max(0.0).powf(0.8) * if p < 0.05 { 0.7 } else { 1.0 };
            let half = if p == 0.0 { w * 0.35 } else { half };
            (x + m * half + (t * 5.0 + k - p * 3.4).sin() * 3.0 * p, base - 3.0 - high * p)
        });
        let l: Vec<_> = shape(-1.0).chain(shape(1.0).rev()).collect();
        g.fill_poly(&l, c);
    }
    for (a, c) in [(0.24f32, hex(0x7A4A2A)), (-0.24, hex(0x93592F))] {
        let (s, k) = a.sin_cos();
        g.line(&[(x - 13.0 * k, base - 2.2 - 13.0 * s), (x + 13.0 * k, base - 2.2 + 13.0 * s)], 4.4, c);
        g.circle(x + 13.0 * k, base - 2.2 + 13.0 * s, 1.5, hex(0xD9A066));
    }
}

/// A heartbeat on a monitor, with the heart that makes it.
pub fn heartbeat(g: &Gfx, b: R, t: f32) {
    const BEAT: f32 = 1.05;
    let col = hex(0xFF4D67);
    // One beat: a small wave, the peak, and a slow wave after it.
    let wave = |p: f32| {
        let bump = |at: f32, w: f32, h: f32| h * (-((p - at) / w).powi(2)).exp();
        bump(0.16, 0.035, 2.8) - bump(0.265, 0.014, 4.2) + bump(0.30, 0.016, 21.0) - bump(0.34, 0.016, 8.0) + bump(0.56, 0.06, 4.4)
    };
    let (from, w, mid) = (b.x + 4.0, b.w - 30.0, b.cy() + 3.0);
    // The pen runs to the right and writes over what it left behind.
    const SWEEP: f32 = BEAT * 2.0;
    let pen = (t / SWEEP).fract();
    let n = 96;
    let pt = |i: usize| {
        let p = i as f32 / n as f32;
        (from + w * p, mid - wave((p * SWEEP / BEAT).fract()))
    };
    for i in 0..n {
        let age = (pen - i as f32 / n as f32).rem_euclid(1.0);
        let a = (1.0 - smooth(0.25, 0.92, age)) * edge(b, pt(i).0).max(0.25);
        if a > 0.01 {
            let l = [pt(i), pt(i + 1)];
            g.line(&l, 4.4, col.a(0.13 * a));
            g.line(&l, 1.7, col.a(a));
        }
    }
    let i = pen * n as f32;
    let (p, q, f) = (pt(i as usize), pt(i as usize + 1), i.fract());
    let tip = (p.0 + (q.0 - p.0) * f, p.1 + (q.1 - p.1) * f);
    halo(g, tip.0, tip.1, 7.0, col.a(0.8));
    g.circle(tip.0, tip.1, 1.8, hex(0xFFE3E7));
    // It jumps with the peak.
    let since = ((t / BEAT).fract() - 0.30).rem_euclid(1.0);
    let z = 0.56 * (1.0 + 0.26 * (-since * 9.0).exp());
    let (hx, hy) = (b.x + b.w - 13.0, b.cy());
    halo(g, hx, hy, 17.0, col.a(0.12 + 0.3 * (-since * 5.0).exp()));
    let l: Vec<_> = (0..40).map(|i| i as f32 / 40.0 * TAU).map(|a| {
        let u = 16.0 * a.sin().powi(3);
        let v = 13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos();
        (hx + u * z, hy - v * z)
    }).collect();
    g.fill_poly(&l, col);
}
