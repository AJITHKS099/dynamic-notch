//! Four rivalries from sport, told as scripts of short moves. They all end level, with a handshake.

use super::festive::oval;
use super::legends::*;
use super::rivals::{M::*, *};
use super::season::{edge, halo, rnd, spread};
use super::*;
use crate::anim::smooth;
use std::f32::consts::{PI, TAU};

fn now(t: f32, l: &[Beat]) -> f32 {
    (t % ROUND) * length(l) / ROUND
}
fn past(s: &Moment, l: &[Beat], n: u8) -> bool {
    l.iter().position(|b| b.2 == Own(n)).is_some_and(|k| s.i > k)
}
/// A gold cup with two handles, standing on `y`.
fn cup(g: &Gfx, x: f32, y: f32, z: f32) {
    let gold = hex(0xF2C14A);
    for m in [-1.0, 1.0] {
        g.ring(x + m * 5.0 * z, y - 11.0 * z, 2.8 * z, 1.2, gold);
    }
    g.fill_poly(&[(x - 5.0 * z, y - 15.0 * z), (x + 5.0 * z, y - 15.0 * z), (x + 3.4 * z, y - 7.0 * z), (x + 1.0 * z, y - 5.0 * z), (x + 1.0 * z, y - 2.0 * z), (x + 3.4 * z, y), (x - 3.4 * z, y), (x - 1.0 * z, y - 2.0 * z), (x - 1.0 * z, y - 5.0 * z), (x - 3.4 * z, y - 7.0 * z)], gold);
    g.line(&[(x - 2.6 * z, y - 13.6 * z), (x - 1.8 * z, y - 8.4 * z)], 1.0, hex(0xFFF2C0));
}
/// Heads along the back that bob, and now and then a flash.
fn crowd(g: &Gfx, b: R, t: f32, y: f32, wild: f32) {
    for i in 0..26 {
        let x = b.x + 3.0 + (b.w - 6.0) * i as f32 / 25.0;
        let up = (t * (3.0 + 3.0 * wild) + rnd(i, 1) * 6.0).sin().max(0.0) * (0.8 + 3.0 * wild);
        let c = [hex(0x3C4358), hex(0x4A3F52), hex(0x35485A)][i as usize % 3];
        g.circle(x, y - up, 2.3, c.a(edge(b, x).max(0.4)));
        if rnd(i, (t * 3.0) as i32) > 0.975 - 0.05 * wild {
            halo(g, x, y - 2.0, 4.0, hex(0xFFFFFF).a(0.8));
        }
    }
}

// Ronaldo is 0 and plays to the right, Messi is 1 and plays to the left.
pub const FOOTBALL: &[Beat] = &[
    (2.4, 2, Enter), (2.8, 2, Own(1)), (1.2, 2, Own(2)), (2.4, 0, Own(3)), (1.8, 0, Own(4)), (2.4, 0, Own(5)), (1.8, 0, Own(6)), (2.2, 1, Own(7)), (2.0, 1, Own(8)), (2.2, 1, Own(9)), (1.6, 1, Own(6)),
    (2.4, 0, Own(10)), (1.9, 0, Own(11)), (1.4, 0, Own(12)), (1.9, 0, Own(13)), (3.4, 0, Own(20)), (1.5, 2, Own(2)),
    (2.2, 1, Own(26)), (1.8, 1, Own(27)), (1.4, 1, Own(12)), (2.0, 1, Own(14)), (2.6, 1, Own(21)), (1.5, 2, Own(2)),
    (2.0, 2, Own(22)), (2.0, 2, Own(22)), (3.2, 0, Own(19)), (1.6, 2, Own(2)), (2.0, 1, Own(29)), (1.8, 1, Own(30)), (2.6, 0, Own(24)), (2.2, 0, Own(25)), (1.6, 2, Own(2)),
    (1.8, 1, Own(28)), (1.4, 1, Own(12)), (2.1, 1, Own(15)), (2.4, 1, Own(42)), (1.5, 2, Own(2)),
    (5.4, 2, Own(31)), (2.6, 2, Own(32)), (2.2, 2, Own(33)), (3.0, 2, Own(40)), (1.4, 2, Own(2)), (2.8, 0, Own(16)), (2.0, 0, Own(43)), (1.4, 2, Own(2)), (2.8, 1, Own(17)), (1.9, 1, Own(44)), (1.4, 2, Own(2)),
    (2.2, 0, Own(18)), (1.4, 2, Own(2)), (2.2, 1, Own(18)), (2.0, 0, Own(41)), (2.0, 2, Own(34)), (2.8, 2, Own(35)), (2.6, 2, Own(36)), (3.4, 2, Own(37)), (2.6, 2, Own(38)), (2.4, 2, Own(39)), (3.2, 2, Own(45)),
];
/// Shots that end in the net.
const GOALS: [u8; 6] = [13, 14, 15, 16, 17, 24];
fn footy(w: &mut World, n: u8, who: usize, q: f32) {
    let (t, base, cx, homes, b) = (w.t, w.base, w.cx(), w.homes(), w.b);
    let h = |a: f32, b: f32, c: f32, d: f32| hill(q, a, b, c, d);
    let f = |a: f32, b: f32| done(q, a, b);
    let mut fx = std::mem::take(&mut w.fx);
    let mut ball = w.ball;
    let was = ball;
    let i = who % 2;
    // The way he attacks, and the goal there.
    let dir = if i == 0 { 1.0 } else { -1.0 };
    let goal = if i == 0 { b.x + b.w - 9.0 } else { b.x + 9.0 };
    let ground = base - 3.0;
    let (a, o) = w.two(i);
    let (xa, xo) = (a.at.0, o.at.0);
    let down = [(6.0, -19.0), (-6.0, -18.0)];
    let wide = [(10.0, -30.0), (-11.0, -29.0)];
    a.pose(down, 1.0);
    o.pose(down, 1.0);
    let foot = |x: f32| (x + dir * 8.0, ground);
    if who < 2 {
        a.way = dir;
        o.way = -dir;
    }
    match n {
        1 => {
            // Hands shaken, a coin in the air.
            for s in [&mut *a, &mut *o] {
                let side = s.way;
                s.go(q * 2.8, 0.0, 0.9, cx - side * 14.0);
                s.pose([(14.0, -25.0), (-5.0, -17.0)], h(0.32, 0.42, 0.56, 0.66));
                s.lean -= 0.12 * h(0.66, 0.74, 0.9, 1.0);
            }
            ball = (cx, ground);
        }
        2 => {
            // Back to the middle.
            for (s, x) in [(&mut *a, homes[i]), (&mut *o, homes[1 - i])] {
                s.way = if (x - s.at.0).abs() < 3.0 { s.way } else { (x - s.at.0).signum() };
                s.go(q * 1.5, 0.0, 1.3, x);
            }
            ball = arc(was, (cx, ground), 12.0 * smooth(4.0, 30.0, (was.0 - cx).abs()), f(0.1, 0.8));
        }
        3 | 7 => {
            // Kept in the air, foot after foot; or with tiny quick touches.
            let n = if n == 3 { 4.0 } else { 7.0 };
            a.go(q * 2.4, 0.0, 0.5, cx - dir * 30.0);
            let v = (f(0.14, 0.98) * n).min(n - 0.001);
            let z = v.fract();
            let high = if n < 5.0 { 26.0 } else { 9.0 };
            let up = foot(a.at.0);
            ball = if q < 0.14 { mid(was, (up.0, ground - 4.0), f(0.0, 0.14)) } else { (up.0 + (v * 2.0).sin(), ground - 4.0 - 4.0 * high * z * (1.0 - z)) };
            let k = (1.0 - (z * (1.0 - z) * 4.0)).powi(3) * smooth(0.12, 0.16, q);
            if v as i32 % 2 == 0 { a.kick = 0.32 * k } else { a.at.1 -= 2.0 * k; a.legs += 2.0 * k }
            a.pose(wide, 0.7 * h(0.1, 0.2, 0.9, 1.0));
        }
        4 => {
            // Rolled up his heel, and over his own head.
            let (back, front) = ((xa - dir * 8.0, ground), foot(xa));
            ball = if q < 0.25 { mid(was, back, f(0.0, 0.25)) } else { arc(back, front, 47.0, f(0.25, 0.85)) };
            a.lean += 0.45 * h(0.2, 0.32, 0.5, 0.75);
            a.legs += 4.0 * h(0.1, 0.24, 0.34, 0.5);
            a.pose(wide, h(0.1, 0.3, 0.7, 0.9));
        }
        5 => {
            // On the head, three times.
            let v = f(0.2, 0.8) * 3.0;
            let z = v.fract();
            let top = (xa + dir * 2.0, base - 46.0);
            ball = if q < 0.2 { mid(was, top, smooth(0.0, 0.2, q)) } else if q < 0.8 { (top.0 + (v * 2.4).sin(), top.1 - 36.0 * z * (1.0 - z)) } else { arc(top, foot(xa), 2.0, f(0.8, 1.0)) };
            a.lean -= 0.14 * h(0.1, 0.2, 0.8, 0.95);
            a.at.1 += 2.4 * (1.0 - z * (1.0 - z) * 4.0).powi(3) * h(0.15, 0.2, 0.78, 0.82);
            a.pose(wide, h(0.05, 0.2, 0.8, 0.95));
        }
        6 | 41 => {
            // A long ball, taken on the chest. Or struck from behind the standing leg.
            let chest = (xo - dir * 7.0, base - 28.0);
            let c = 0.28;
            a.kick = 0.9 * h(c - 0.08, c, c + 0.08, c + 0.25);
            if n == 41 {
                a.kick = 0.0;
                a.legs = 5.0 - 10.0 * h(0.12, c, c + 0.1, 0.6);
                a.lean += 0.35 * h(0.12, c, c + 0.1, 0.6);
            }
            a.lean -= 0.2 * h(c - 0.08, c, c + 0.08, c + 0.25);
            ball = if q < c { mid(was, foot(xa), f(0.0, c * 0.8)) } else if q < 0.7 { arc(foot(xa), chest, 17.0, f(c, 0.7)) } else { arc(chest, (xo - dir * 8.0, ground), 3.0, f(0.7, 0.95)) };
            o.lean -= 0.3 * h(0.55, 0.68, 0.76, 0.95);
            o.pose(wide, h(0.5, 0.65, 0.8, 0.95));
        }
        8 => {
            // Around the world: the foot circles the ball while it hangs.
            let v = f(0.08, 0.95) * 2.0;
            let z = v.fract();
            ball = (foot(xa).0, ground - 6.0 - 88.0 * z * (1.0 - z));
            a.kick = 0.3 + 0.5 * (z * TAU).sin().abs();
            a.kick *= h(0.05, 0.12, 0.88, 0.96);
            a.legs = 5.0 + 4.0 * (z * TAU).cos();
            a.pose(wide, h(0.05, 0.15, 0.85, 0.95));
        }
        9 => {
            // Caught on the neck, held, and let down again.
            let k = h(0.16, 0.34, 0.68, 0.84);
            a.lean += 0.85 * k;
            a.at.1 += 5.0 * k;
            a.pose([(9.0, -24.0), (-12.0, -26.0)], k);
            let neck = a.pt(-5.0, -34.0);
            ball = if q < 0.34 { arc(was, neck, 22.0, f(0.05, 0.34)) } else if q < 0.7 { neck } else { arc(neck, foot(xa), 5.0, f(0.7, 0.95)) };
        }
        10 => {
            // Step-overs: the feet fly, the ball stays.
            a.go(q * 2.4, 0.0, 0.6, cx - dir * 21.0);
            o.go(q * 2.4, 0.0, 0.6, cx + dir * 17.0);
            let k = h(0.24, 0.3, 0.86, 0.95);
            let s = (t * 13.0).sin();
            a.legs = 4.0 + (4.5 + 6.0 * s - 4.0) * k;
            a.kick = 0.18 * k * s.max(0.0);
            a.lean += 0.22 * k * (t * 6.5).sin();
            o.lean += 0.2 * k * (t * 6.5 - 0.8).sin();
            o.legs += 3.0 * k;
            o.at.0 += 3.0 * k * (t * 6.5 - 0.8).sin();
            ball = mid(was, foot(cx - dir * 21.0), f(0.0, 0.24));
        }
        11 => {
            // A tackle comes sliding in, and he hops over it with the ball.
            let k = h(0.14, 0.26, 0.66, 0.85);
            o.at.0 += (xa - dir * 20.0 - xo) * smooth(0.12, 0.7, q);
            o.turn = -1.25 * k;
            o.at.1 += 14.0 * k;
            let up = (f(0.24, 0.62) * PI).sin();
            a.at.1 -= 12.0 * up;
            a.legs += 4.0 * up;
            a.at.0 += dir * 14.0 * smooth(0.2, 0.75, q);
            ball = arc(was, foot(xa + dir * 14.0), 13.0, f(0.22, 0.72));
            fx.push(Fx::Dust(o.at.0, (q - 0.2) / 0.6));
        }
        12 => {
            // A sprint, with someone at his heels.
            let to = goal - dir * 50.0;
            a.at.0 += (to - xa) * smooth(0.0, 0.9, q);
            o.at.0 += (to - dir * 24.0 - xo) * smooth(0.12, 1.0, q);
            o.way = dir;
            for (s, k) in [(&mut *a, 0.0), (&mut *o, 1.4)] {
                let run = h(0.0, 0.1, 0.85, 1.0);
                s.legs = 4.0 + ((t * 19.0 + k).sin() * 8.0 - 4.0) * run;
                s.lean += 0.24 * run;
                s.pose([(8.0 * (t * 19.0 + k).cos(), -24.0), (-8.0 * (t * 19.0 + k).cos(), -23.0)], run);
            }
            ball = (a.at.0 + dir * (9.0 + 5.0 * (t * 9.5).sin().abs()), ground);
            if q > 0.97 {
                ball = foot(a.at.0);
            }
        }
        13..=19 | 24 => {
            let near = goal - dir * 50.0;
            let set = if matches!(n, 16 | 17) { goal - dir * 52.0 } else if n == 24 { goal - dir * 42.0 } else { near };
            // When it is struck, when it arrives.
            let (hit, there) = match n {
                16 => (0.5, 0.62),
                17 => (0.48, 0.74),
                19 => (0.5, 0.68),
                24 => (0.42, 0.56),
                18 => (0.4, 0.55),
                _ => (0.34, 0.56),
            };
            let back = match n {
                16 | 17 | 19 => 24.0,
                18 => 14.0,
                _ => 9.0,
            };
            if n != 24 {
                let run = smooth(0.0, 0.16, q);
                a.at.0 += (set - dir * back - xa) * run;
                a.at.0 += dir * (back - 8.0) * if n == 16 {
                    // He stops on the way, and goes on.
                    0.5 * smooth(0.24, 0.32, q) + 0.5 * smooth(0.42, 0.5, q)
                } else {
                    smooth(hit - 0.16, hit, q)
                };
                a.legs = 4.6 + ((t * 15.0).sin() * 6.0 - 4.6) * h(0.0, 0.05, hit - 0.03, hit);
                if n == 19 {
                    // Legs apart, a deep breath.
                    a.legs += 5.0 * h(0.16, 0.2, 0.32, 0.36);
                    a.pose([(8.0, -14.0), (-8.0, -14.0)], h(0.16, 0.2, 0.32, 0.36));
                }
                a.kick = h(hit - 0.07, hit, hit + 0.08, hit + 0.24);
                a.lean -= 0.3 * a.kick;
                a.pose(wide, h(hit - 0.1, hit, hit + 0.1, hit + 0.3));
                o.go(q * 2.0, 0.0, 0.7, goal - dir * 12.0);
                o.way = -dir;
            } else {
                // Upside down in the air.
                a.at.0 += (set - xa) * smooth(0.0, 0.22, q);
                let k = f(0.24, 0.66);
                a.at.1 -= 13.0 * (k * PI).sin();
                a.turn = -TAU * k;
                a.kick = h(0.34, 0.41, 0.46, 0.58);
                o.go(q * 2.0, 0.0, 0.7, goal - dir * 14.0);
                fx.push(Fx::Dust(set, (q - 0.68) / 0.3));
            }
            let from = if n == 24 { (set + dir * 2.0, base - 44.0) } else { (set, ground) };
            let (to, high) = match n {
                13 => ((goal + dir * 5.0, base - 25.0), 1.0),
                14 => ((goal + dir * 5.0, base - 12.0), 24.0),
                15 => ((goal + dir * 5.0, base - 23.0), 9.0),
                16 => ((goal + dir * 5.0, base - 7.0), 1.0),
                17 => ((goal + dir * 5.0, base - 15.0), 15.0),
                18 | 19 => ((goal, base - 29.0), 3.0),
                _ => ((goal + dir * 5.0, base - 15.0), 0.0),
            };
            let z = f(hit, there);
            ball = if q < hit {
                if n == 24 { arc(was, from, 5.0, f(0.05, hit)) } else { mid(was, from, f(0.0, 0.14)) }
            } else {
                let mut p = arc(from, to, high, z);
                if n == 19 {
                    p.1 += 3.5 * (z * 17.0).sin() * (1.0 - z);
                }
                p
            };
            if q > there {
                let z = f(there, there + 0.3);
                ball = if matches!(n, 18 | 19) { arc(to, (goal - dir * 40.0, ground), 6.0, f(there, 0.98)) } else { (to.0, to.1 + (ground - to.1) * z * z) };
            }
            // The one in goal throws himself the right way, or the wrong one.
            let k = h(hit, there, there + 0.12, 0.97);
            match n {
                17 => {
                    o.at.0 += dir * 4.0 * k;
                    o.at.1 += 13.0 * k;
                    o.turn = 1.2 * k;
                }
                13 | 15 | 18 | 19 => {
                    o.at.1 -= 7.0 * k;
                    o.pose([(6.0, -45.0), (2.0, -45.0)], k);
                }
                _ => {
                    o.lean -= 0.5 * k;
                    o.pose([(10.0, -38.0), (-8.0, -36.0)], k);
                }
            }
            fx.push(Fx::Burst(from, (q - hit) / 0.12, 1.1));
            if matches!(n, 18 | 19) {
                fx.push(Fx::Burst(to, (q - there) / 0.12, 1.4));
            }
        }
        20 => {
            // He runs, points at himself, leaps, turns, and lands with his arms flung down.
            a.way = -dir;
            a.go(q * 3.4, 0.0, 1.0, cx);
            a.pose([(3.0, -25.0), (-3.0, -25.0)], h(0.14, 0.2, 0.28, 0.34));
            let k = f(0.34, 0.56);
            a.at.1 -= 12.0 * (k * PI).sin();
            a.thin = if k > 0.0 && k < 1.0 { (k * PI).cos() } else { 1.0 };
            if k >= 1.0 {
                a.way = dir;
            }
            a.pose([(6.0, -45.0), (-6.0, -45.0)], h(0.34, 0.4, 0.46, 0.54));
            a.pose([(12.0, -11.0), (-12.0, -11.0)], h(0.54, 0.57, 0.88, 1.0));
            a.legs += 6.0 * h(0.54, 0.57, 0.88, 1.0);
            o.lean += 0.15 * h(0.4, 0.5, 0.8, 0.95);
            o.pose([(3.0, -15.0), (-3.0, -15.0)], h(0.4, 0.5, 0.8, 0.95));
            fx.push(Fx::Dust(cx, (q - 0.56) / 0.3));
        }
        21 => {
            // Both fingers to the sky.
            a.way = -dir;
            a.go(q * 2.6, 0.0, 0.8, cx + dir * 4.0);
            let k = h(0.3, 0.42, 0.85, 1.0);
            a.pose([(5.0, -48.0), (-4.0, -48.0)], k);
            a.lean -= 0.16 * k;
            o.lean += 0.2 * h(0.3, 0.45, 0.8, 0.95);
        }
        22 => {
            // Both go up for it.
            for s in [&mut *a, &mut *o] {
                let side = s.way;
                s.go(q * 2.0, 0.0, 0.6, cx - side * 11.0);
                s.at.1 += 3.0 * h(0.28, 0.34, 0.36, 0.4) - 9.0 * (f(0.36, 0.72) * PI).sin();
                s.lean += 0.25 * h(0.44, 0.52, 0.56, 0.66);
                s.pose(wide, h(0.34, 0.44, 0.6, 0.75));
            }
            let c = (cx, base - 50.0);
            ball = if q < 0.2 { mid(was, (was.0, b.y - 14.0), f(0.0, 0.18)) } else if q < 0.52 { mid((cx, b.y - 14.0), c, f(0.3, 0.52)) } else { arc(c, (cx + 26.0 * if (t * 0.2).sin() > 0.0 { 1.0 } else { -1.0 }, ground), 6.0, f(0.52, 0.92)) };
            fx.push(Fx::Burst(c, (q - 0.52) / 0.14, 1.2));
        }
        25 => {
            // On his knees through half the pitch.
            a.way = -dir;
            let k = h(0.16, 0.26, 0.86, 1.0);
            a.at.0 += (cx - dir * 8.0 - xa) * smooth(0.05, 0.7, q);
            a.at.1 += 9.0 * k;
            a.legs += 6.0 * k;
            a.lean -= 0.3 * k;
            a.pose([(10.0, -40.0), (-10.0, -40.0)], k);
            fx.push(Fx::Dust(a.at.0 + dir * 8.0, (q - 0.2) / 0.6));
        }
        26 => {
            // A full turn over the ball, past the other.
            o.go(q * 2.2, 0.0, 0.6, cx - dir * 4.0);
            a.at.0 += (cx + dir * 14.0 - xa) * smooth(0.2, 0.9, q);
            a.thin = (f(0.36, 0.76) * TAU).cos();
            a.legs = 4.0 + 5.0 * (t * 12.0).sin() * h(0.0, 0.1, 0.9, 1.0);
            let k = h(0.5, 0.62, 0.8, 0.95);
            o.lean += 0.4 * k;
            o.at.0 -= dir * 11.0 * k;
            ball = (a.at.0 + dir * 8.0 * a.thin.max(-0.6), ground);
            if q < 0.2 {
                ball = mid(was, foot(xa), f(0.0, 0.2));
            }
        }
        27 | 28 | 29 => {
            // Quick from one foot to the other; a feint that sends him the wrong way; the ball that snaps back.
            a.go(q * 1.9, 0.0, 0.5, cx - dir * 16.0);
            o.go(q * 1.9, 0.0, 0.5, cx + dir * 13.0);
            let x0 = cx - dir * 8.0;
            let k = h(0.26, 0.32, 0.66, 0.74);
            let side = match n {
                27 => (q * 34.0).sin() * 5.0 * k,
                28 => 0.0,
                _ => -dir * 9.0 * h(0.36, 0.46, 0.5, 0.56) + dir * 7.0 * h(0.5, 0.58, 0.8, 0.95),
            };
            ball = mid(was, (x0 + side, ground), f(0.0, 0.26));
            a.legs = 4.5 + side * 0.6;
            a.lean += match n {
                28 => 0.5 * h(0.3, 0.42, 0.46, 0.56) - 0.35 * h(0.5, 0.6, 0.7, 0.85),
                _ => 0.12 * (q * 30.0).sin() * k,
            };
            // And there he goes, down.
            let z = if n == 27 { h(0.6, 0.72, 0.8, 0.98) } else { h(0.44, 0.6, 0.78, 0.98) };
            o.turn = 1.1 * z * if n == 28 { -1.0 } else { 1.0 };
            o.at.1 += 11.0 * z;
            o.pose(wide, z);
            fx.push(Fx::Dust(o.at.0, (q - 0.6) / 0.35));
        }
        30 => {
            // Between his legs.
            a.go(q * 1.8, 0.0, 0.5, cx - dir * 20.0);
            o.go(q * 1.8, 0.0, 0.5, cx + dir * 2.0);
            o.legs += 6.0 * h(0.3, 0.42, 0.7, 0.85);
            o.lean += 0.35 * h(0.5, 0.62, 0.78, 0.95);
            o.pose([(5.0, -9.0), (-5.0, -10.0)], h(0.5, 0.62, 0.78, 0.95));
            a.kick = 0.4 * h(0.36, 0.42, 0.48, 0.6);
            a.at.0 += dir * 44.0 * smooth(0.5, 0.95, q);
            ball = if q < 0.36 { mid(was, foot(cx - dir * 20.0), f(0.0, 0.26)) } else { mid(foot(cx - dir * 20.0), (cx + dir * 32.0, ground), smooth(0.4, 0.9, q)) };
        }
        31 => {
            // Eight touches without letting it fall, each with something else, each quicker.
            for (s, x) in [(&mut *a, homes[i]), (&mut *o, homes[1 - i])] {
                s.go(q * 5.4, 0.0, 0.7, x + s.way * 8.0);
            }
            let at = |k: i32| 0.08 + 0.9 * (1.0 - (1.0 - k as f32 / 9.0).powf(1.25));
            let k = (0..9).rev().find(|k| q >= at(*k)).unwrap_or(0);
            let (from, to) = (at(k), at(k + 1));
            let spot = |k: i32| {
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let x = cx - side * -1.0 * (cx - homes[0] - 17.0);
                (x, [base - 24.0, base - 47.0, base - 8.0, base - 28.0, base - 47.0, base - 22.0, base - 10.0, base - 47.0, base - 24.0, base - 30.0][k as usize % 10])
            };
            ball = if q < at(0) { mid(was, spot(0), f(0.0, 0.08)) } else { arc(spot(k), spot(k + 1), [13.0, 3.0, 11.0, 9.0, 2.0, 12.0, 14.0, 2.0, 8.0][k as usize % 9], done(q, from, to)) };
            for n in 0..9 {
                let c = at(n);
                let e = h(c - 0.035, c, c + 0.012, c + 0.05);
                let s = if n % 2 == 0 { &mut *a } else { &mut *o };
                match n {
                    1 | 4 | 7 => {
                        s.lean += 0.3 * e;
                        s.at.1 -= 3.0 * e;
                    }
                    3 => s.lean -= 0.4 * e,
                    6 => {
                        // Off the heel, looking away.
                        s.legs -= 9.0 * e;
                        s.lean += 0.4 * e;
                    }
                    _ => s.kick = s.kick.max(e),
                }
                s.pose(wide, e);
            }
        }
        32 => {
            // One of them hits it straight up, and it does not come back.
            a.go(q * 2.6, 0.0, 0.5, cx - a.way * 13.0);
            o.go(q * 2.6, 0.0, 0.5, cx - o.way * 13.0);
            a.kick = h(0.2, 0.27, 0.34, 0.48);
            ball = if q < 0.26 { mid(was, (cx, ground - 5.0), f(0.0, 0.24)) } else { (cx, ground - 5.0 - 110.0 * f(0.26, 0.4)) };
            for (s, d) in [(&mut *a, 0.0), (&mut *o, 0.08)] {
                let k = h(0.42 + d, 0.52 + d, 0.92, 1.0);
                s.lean -= 0.2 * k;
                s.pose([(6.0, -40.0), (-5.0, -17.0)], k);
            }
            fx.push(Fx::Burst((cx, ground - 5.0), (q - 0.26) / 0.12, 1.4));
        }
        33 => {
            // It does: on one head, on the other, and to the ground.
            let (p1, p2) = ((xa + a.way * 1.0, base - 45.0), (xo + o.way * 1.0, base - 45.0));
            ball = if q < 0.3 { mid((p1.0, b.y - 20.0), p1, f(0.12, 0.3)) } else if q < 0.52 { arc(p1, p2, 3.5, f(0.3, 0.52)) } else { arc(p2, (cx, ground), 3.0, f(0.52, 0.74)) };
            for (s, c) in [(&mut *a, 0.3), (&mut *o, 0.52)] {
                s.at.1 += 4.0 * h(c, c + 0.03, c + 0.06, c + 0.16);
                s.pose([(5.0, -41.0), (-4.0, -40.0)], h(c + 0.04, c + 0.12, 0.8, 0.95));
            }
            fx.push(Fx::Burst(p1, (q - 0.3) / 0.12, 0.9));
            fx.push(Fx::Burst(p2, (q - 0.52) / 0.12, 0.9));
        }
        34 => {
            for (s, d) in [(&mut *a, 0.0), (&mut *o, 1.0)] {
                let k = h(0.05, 0.2, 0.8, 1.0);
                s.lean += k * (0.32 + 0.06 * (t * 7.0 + d).sin());
                s.pose([(6.0, -14.0), (1.0, -14.0)], k);
            }
        }
        35 => {
            // Shirts off and across.
            for s in [&mut *a, &mut *o] {
                let side = s.way;
                s.go(q * 2.8, 0.0, 0.7, cx - side * 15.0);
                s.pose([(3.0, -45.0), (-3.0, -45.0)], h(0.24, 0.32, 0.38, 0.46).max(h(0.62, 0.68, 0.74, 0.86)));
                s.pose([(13.0, -27.0), (8.0, -25.0)], h(0.42, 0.48, 0.58, 0.64));
            }
        }
        36 | 37 => {
            // The cup comes down to both of them.
            for s in [&mut *a, &mut *o] {
                let side = s.way;
                s.go(q * 2.6, 0.0, 0.6, cx - side * 14.0);
                if n == 36 {
                    s.pose([(10.0, -40.0), (-5.0, -17.0)], h(0.1, 0.3, 0.6, 0.75));
                    s.pose([(11.0, -25.0), (8.0, -22.0)], smooth(0.62, 0.8, q));
                } else {
                    let k = smooth(0.1, 0.26, q) * (1.0 - smooth(0.88, 1.0, q));
                    s.pose([(11.0, -25.0), (8.0, -22.0)], 1.0 - smooth(0.9, 1.0, q));
                    s.pose([(10.0, -45.0), (6.0, -43.0)], k);
                    s.at.1 -= 3.0 * k * (t * 8.0).sin().abs();
                }
            }
        }
        38 => {
            // A picture together.
            a.go(q * 2.6, 0.0, 0.7, cx - 6.0);
            o.go(q * 2.6, 0.0, 0.7, cx + 7.0);
            if q > 0.24 {
                a.way = 1.0;
                o.way = 1.0;
            }
            o.pose([(15.0, -37.0), (-6.0, -30.0)], h(0.26, 0.38, 0.86, 0.98));
            a.pose([(8.0, -39.0), (-6.0, -18.0)], h(0.3, 0.42, 0.86, 0.98));
            o.lean -= 0.1 * h(0.3, 0.4, 0.86, 0.98);
        }
        39 => {
            for s in [&mut *a, &mut *o] {
                let side = s.way;
                s.go(q * 2.4, 0.0, 0.7, cx - side * 6.5);
                let k = h(0.24, 0.38, 0.8, 0.95);
                s.pose([(11.0, -29.0), (10.0, -22.0)], k);
                s.lean += 0.06 * k;
            }
        }
        40 => {
            // Who is faster? Neither.
            let run = h(0.14, 0.2, 0.86, 0.95);
            a.way = 1.0;
            o.way = 1.0;
            let x0 = b.x + 16.0;
            for (s, k) in [(&mut *a, 0.0), (&mut *o, 1.3)] {
                s.at.0 += (x0 + 7.0 * k - s.at.0) * smooth(0.0, 0.13, q);
                s.at.0 += (b.w - 40.0) * smooth(0.18, 0.9, q) + 5.0 * run * (q * 12.0 + k * 2.4).sin();
                s.lean += 0.3 * run + 0.3 * h(0.08, 0.13, 0.17, 0.2);
                s.legs = 4.0 + ((t * 21.0 + k).sin() * 9.0 - 4.0) * run;
                s.pose([(9.0 * (t * 21.0 + k).cos(), -25.0), (-9.0 * (t * 21.0 + k).cos(), -24.0)], run);
            }
        }
        42 => {
            // He holds his shirt up to the stands.
            a.way = -dir;
            a.go(q * 2.4, 0.0, 0.8, cx + dir * 2.0);
            a.pose([(10.0, -46.0), (1.0, -46.0)], h(0.32, 0.44, 0.86, 1.0));
            o.pose([(4.0, -15.0), (-4.0, -15.0)], 1.0);
        }
        43 => {
            // Arms folded, chin up.
            a.way = -dir;
            a.go(q * 2.0, 0.0, 0.7, goal - dir * 42.0);
            let k = h(0.32, 0.44, 0.85, 1.0);
            a.pose([(3.0, -24.0), (4.0, -26.0)], k);
            a.lean -= 0.14 * k;
        }
        44 => {
            // A small shrug and a thumb.
            a.way = -dir;
            a.go(q * 1.9, 0.0, 0.7, goal - dir * 42.0);
            a.pose([(10.0, -26.0), (-10.0, -26.0)], h(0.34, 0.42, 0.52, 0.6));
            a.pose([(11.0, -33.0), (-5.0, -17.0)], h(0.6, 0.68, 0.86, 1.0));
        }
        _ => {
            // Off they go, waving.
            for (s, side) in [(&mut *a, -1.0), (&mut *o, 1.0)] {
                s.way = side;
                s.at.0 += side * 105.0 * done(q, 0.1, 1.0);
                s.legs = (t * 9.0).sin() * 5.0;
                s.pose([(6.0, -42.0 + 2.0 * (t * 12.0).sin()), (-5.0, -17.0)], h(0.1, 0.2, 0.9, 1.0));
            }
        }
    }
    w.ball = ball;
    w.fx = fx;
}

/// Ronaldo against Messi.
pub fn football(g: &Gfx, b: R, t: f32) {
    let s = play(b, now(t, FOOTBALL), t, 25.0, None, false, FOOTBALL, footy);
    let (w, q) = (&s.w, s.q);
    let base = w.base;
    let cx = b.cx();
    let n = if let Own(n) = s.m { n } else { 0 };
    let party = if matches!(n, 20 | 21 | 25 | 36..=38 | 42 | 43 | 44) { 1.0 } else { 0.15 };
    crowd(g, b, t, b.y + 15.0, party);
    // Stripes of mown grass.
    for i in 0..8 {
        let x = b.x + b.w * i as f32 / 8.0;
        g.rect(r(x, base - 1.0, b.w / 8.0 + 0.5, 9.0), 0.0, if i % 2 == 0 { hex(0x2C7A3E) } else { hex(0x34904A) });
    }
    g.line(&[(b.x, base - 1.0), (b.x + b.w, base - 1.0)], 1.0, hex(0xE6F2E8).a(0.6));
    // Both goals; the net bulges where the ball went in.
    let scored = |n: u8| GOALS.contains(&n);
    for (side, x) in [(-1.0, b.x + 9.0), (1.0, b.x + b.w - 9.0)] {
        let hit = scored(n) && (s.who == 0) == (side > 0.0);
        let bulge = if hit { 5.0 * hill(q, 0.56, 0.62, 0.66, 0.85) } else { 0.0 };
        let ring = if matches!(n, 18 | 19) && (s.who == 0) == (side > 0.0) { 1.2 * (q * 150.0).sin() * hill(q, 0.54, 0.56, 0.6, 0.85) } else { 0.0 };
        for k in 0..5 {
            let y = base - 28.0 + 7.0 * k as f32;
            g.line(&[(x, y), (x + side * (4.0 + bulge), y + 1.0), (x + side * 9.0, y + 2.0)], 0.5, FG.a(0.35));
        }
        for k in 1..4 {
            let u = side * 3.0 * k as f32;
            g.line(&[(x + u, base - 28.0 + k as f32), (x + u + side * bulge * 0.5, base - 14.0), (x + u, base)], 0.5, FG.a(0.35));
        }
        g.line(&[(x, base), (x, base - 29.0 + ring), (x + side * 9.0, base - 27.0 + ring)], 1.8, hex(0xF4F6FA));
    }
    // The score so far, counted from the script.
    let mut score = [0, 0];
    for (i, b) in FOOTBALL.iter().enumerate().take(s.i + 1) {
        if let Own(n) = b.2 {
            if scored(n) && (i < s.i || q > 0.62) {
                score[b.1] += 1;
            }
        }
    }
    if n != 45 && s.i > 1 && !matches!(n, 5 | 22 | 32 | 33 | 36 | 37) {
        dots(g, &format!("{}-{}", score[0], score[1]), cx, b.y + 4.0, 1.3, FG.a(0.75));
    }

    let mut ro = Kit::new(TAN, hex(0xD6202E), hex(0x1F8A4C), hex(0xF2D23C), hex(0x2A2220), Hair::Short);
    (ro.shin, ro.belt) = (hex(0xC21B28), hex(0x1F8A4C));
    let mut me = Kit::new(LIGHT, hex(0x7CC4F2), hex(0x2B2E38), hex(0xF07AB0), hex(0x7A4A2C), Hair::Short);
    (me.shin, me.belt, me.beard) = (hex(0xF2F5FA), hex(0x3A3E4A), true);
    // They swap shirts near the end, and keep them.
    let swapped = past(&s, FOOTBALL, 35) || s.own(35).is_some_and(|q| q > 0.68);
    let bare = s.own(35).is_some_and(|q| (0.38..0.68).contains(&q));
    let (red, blue) = (ro.top, me.top);
    if swapped {
        (ro.top, ro.sleeve, me.top, me.sleeve) = (blue, blue, red, red);
    }
    if bare {
        (ro.top, ro.sleeve, me.top, me.sleeve) = (ro.skin, ro.skin, me.skin, me.skin);
    }
    let shirt = |p: P, c: Col, striped: bool| {
        g.fill_poly(&[(p.0 - 4.0, p.1 - 5.0), (p.0 + 4.0, p.1 - 5.0), (p.0 + 7.0, p.1 - 2.0), (p.0 + 4.4, p.1), (p.0 + 4.0, p.1 + 6.0), (p.0 - 4.0, p.1 + 6.0), (p.0 - 4.4, p.1), (p.0 - 7.0, p.1 - 2.0)], c);
        if striped {
            for u in [-2.0, 2.0] {
                g.line(&[(p.0 + u, p.1 - 4.4), (p.0 + u, p.1 + 5.4)], 1.5, hex(0xF6F9FD));
            }
        }
    };
    for (p, k) in [(&w.s[0], &ro), (&w.s[1], &me)] {
        person(g, p, k);
        if k.top == blue && p.thin.abs() > 0.3 {
            // The white stripes, and the arm over them again.
            for u in [-2.4, 1.6] {
                g.line(&[p.pt(u, -28.8), p.pt(u * 0.8, -18.2)], 1.6, hex(0xF6F9FD));
            }
            p.arm(g, 0, k.sleeve, k.hand.0, k.hand.1);
        }
    }
    if let Some(q) = s.own(35).filter(|q| (0.36..0.7).contains(q)) {
        let (l, r) = (w.s[0].pt(12.0, -29.0), w.s[1].pt(12.0, -29.0));
        let f = smooth(0.46, 0.58, q);
        shirt(arc(l, r, 4.0, f), red, false);
        shirt(arc(r, l, -3.0, f), blue, true);
    }
    if let Some(q) = s.own(42) {
        let p = w.s[1].pt(5.0, -47.0);
        if q > 0.34 {
            shirt((p.0, p.1 + 3.0), blue, true);
            dots(g, "10", p.0, p.1 + 1.5, 1.0, hex(0x14161C));
        }
    }

    effects(g, w, hex(0xFFFFFF));
    if s.i > 0 && !matches!(n, 36..=39 | 45) {
        let (x, y) = w.ball;
        let a = x * 0.33;
        oval(g, (x, base - 0.5), (3.6, 0.9), 0.0, 0.0, hex(0).a(0.35));
        g.circle(x, y, 3.6, hex(0xF6F8FC));
        g.circle(x, y, 1.2, hex(0x1A1C22));
        for i in 0..3 {
            let a = a + i as f32 * TAU / 3.0;
            g.circle(x + a.cos() * 2.7, y + a.sin() * 2.7, 0.8, hex(0x1A1C22));
        }
    }
    match s.m {
        Own(1) => {
            let f = done(q, 0.64, 0.92);
            if f > 0.0 && f < 1.0 {
                let y = base - 26.0 - 84.0 * f * (1.0 - f);
                oval(g, (cx, y), (2.6, 2.6 * (q * 70.0).sin().abs().max(0.2)), 0.0, 0.0, hex(0xF2C14A));
            }
        }
        Own(12) | Own(40) => {
            let side = if s.own(40).is_some() || s.who == 0 { 1.0 } else { -1.0 };
            for i in 0..7 {
                let f = (t * 2.4 + spread(i)).fract();
                let x = cx + side * (0.5 - f) * b.w;
                g.line(&[(x - 7.0, base - 8.0 - 32.0 * rnd(i, 1)), (x + 7.0, base - 8.0 - 32.0 * rnd(i, 1))], 0.9, FG.a(0.3 * hill(q, 0.1, 0.2, 0.8, 0.95) * edge(b, x)));
            }
            if s.own(40).is_some() {
                let x = b.x + b.w - 20.0;
                g.line(&[(x, base), (x, base - 36.0)], 1.2, FG.a(0.8));
                g.line(&[(x - 6.0, base - 34.0), (x, base - 34.0)], 5.0, hex(0xFFD23F));
            }
        }
        Own(20) => {
            let k = hill(q, 0.55, 0.58, 0.88, 0.98);
            dots(g, "SIUUU!", cx, base - 58.0 + 2.0 * (1.0 - k), 2.2, hex(0xFFD23F).a(k));
        }
        Own(33) => {
            for i in 0..4 {
                let a = t * 5.0 + i as f32 * TAU / 4.0;
                let k = hill(q, 0.36, 0.42, 0.8, 0.95);
                let h = w.s[0].pt(0.0, -45.0);
                g.circle(h.0 + a.cos() * 8.0, h.1 + a.sin() * 2.4, 1.2, hex(0xFFD23F).a(k));
            }
        }
        Own(34) => {
            for i in 0..8 {
                let f = (t * 1.5 + spread(i)).fract();
                let p = &w.s[i as usize % 2];
                let h = p.pt(3.0, -36.0);
                g.circle(h.0 + p.way * 5.0 * f, h.1 + 24.0 * f, 1.0, hex(0x9FD8FF).a(0.9 * (1.0 - f)));
            }
        }
        Own(36) => {
            let y = b.y - 14.0 + (base - 14.0 - b.y + 14.0) * smooth(0.1, 0.72, q);
            halo(g, cx, y - 8.0, 24.0, hex(0xFFD98A).a(0.6));
            cup(g, cx, y, 1.2);
        }
        Own(37) => {
            let y = base - 14.0 - 21.0 * smooth(0.1, 0.26, q) * (1.0 - smooth(0.88, 1.0, q)) - 3.0 * (t * 8.0).sin().abs() * hill(q, 0.2, 0.26, 0.86, 0.9);
            halo(g, cx, y - 8.0, 26.0, hex(0xFFD98A).a(0.6));
            cup(g, cx, y, 1.2);
            confetti(g, b, t, hill(q, 0.1, 0.25, 0.9, 1.0));
        }
        Own(38) => {
            let p = w.s[1].pt(18.0, -39.0);
            g.rect(r(p.0 - 1.4, p.1 - 4.0, 2.8, 7.0), 0.8, hex(0xC9D0DC).a(hill(q, 0.3, 0.38, 0.86, 0.95)));
            for c in [0.52, 0.72] {
                let k = hill(q, c, c + 0.02, c + 0.03, c + 0.12);
                halo(g, p.0 - 2.0, p.1, 34.0, hex(0xFFFFFF).a(0.9 * k));
            }
        }
        _ => {}
    }
}

/// How far the cars have come: they start, stop for tyres, and stop at the end.
fn distance(p: f32) -> f32 {
    let r = |x: f32| if x <= 0.0 { 0.0 } else if x < 2.0 { x * x * 0.25 } else { x - 1.0 };
    1.8 * (r(p - 10.0) - r(p - 98.0) + r(p - 106.5) - r(p - 126.5))
}
struct Car {
    body: Col,
    nose: Col,
    line: Col,
    helmet: Col,
    band: Col,
}
/// A racing car of the nineties, nose to the right. `base` is the road, `z` the size, `a` how far the wheels have turned.
#[allow(clippy::too_many_arguments)]
fn car(g: &Gfx, (x, base): P, z: f32, a: f32, tilt: f32, flip: f32, c: &Car, wave: f32) {
    let at = |u: f32, v: f32| (x + (u * flip + v * tilt) * z, base + (v + u * tilt * 0.6) * z);
    let poly = |l: &[P], c: Col| g.fill_poly(&l.iter().map(|p| at(p.0, p.1)).collect::<Vec<_>>(), c);
    oval(g, (x, base + 0.5), (32.0 * z * flip.abs().max(0.3), 1.7), 0.0, 0.0, hex(0).a(0.5));
    poly(&[(-31.0, -19.0), (-21.0, -19.0), (-21.0, -15.6), (-31.0, -15.6)], c.nose);
    poly(&[(-28.0, -16.0), (-25.0, -16.0), (-22.0, -8.0), (-26.0, -8.0)], c.line);
    poly(&[(23.0, -4.0), (34.0, -2.8), (34.0, -1.0), (23.0, -1.0)], c.line);
    poly(&[(-28.0, -9.0), (-16.0, -11.0), (-9.0, -16.5), (-3.0, -16.0), (0.0, -11.0), (9.0, -10.0), (31.0, -4.6), (31.0, -2.2), (-28.0, -2.2)], c.body);
    poly(&[(9.0, -10.0), (31.0, -4.6), (31.0, -2.2), (12.0, -2.2)], c.nose);
    g.line(&[at(-25.0, -6.0), at(10.0, -6.0)], 1.7 * z, c.line);
    let h = at(3.0, -13.0);
    if wave > 0.01 {
        // An arm out of the cockpit.
        g.line(&[at(1.0, -11.0), at(-2.0, -18.0 - 6.0 * wave)], 2.2 * z, c.body);
    }
    g.circle(h.0, h.1, 4.0 * z, c.helmet);
    g.line(&[at(-0.4, -14.6), at(5.4, -14.8)], 1.4 * z, c.band);
    g.line(&[at(4.0, -12.8), at(6.6, -12.4)], 2.0 * z, hex(0x14161C));
    for (u, rad) in [(-19.0, 6.6), (18.0, 5.7)] {
        let (wx, wy) = (x + u * flip * z, base - rad * z + u * tilt * 0.6 * z);
        g.circle(wx, wy, rad * z, hex(0x1B1B1E));
        g.ring(wx, wy, (rad - 0.5) * z, 1.0, hex(0x5E5E66));
        g.circle(wx, wy, rad * 0.55 * z, hex(0xC9CBD1));
        for i in 0..3 {
            let (s, k) = (a + i as f32 * TAU / 3.0).sin_cos();
            g.line(&[(wx, wy), (wx + k * rad * 0.5 * z, wy + s * rad * 0.5 * z)], 1.0, hex(0x2A2A2E));
        }
    }
}

/// Senna against Prost: one race through sun, town, rain and night. The moments are in seconds.
#[cfg(test)]
pub const RACE: [f32; 45] = [
    0.0, 3.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 12.5, 15.0, 18.0, 21.0, 24.0, 27.0, 30.0, 33.0, 36.0, 39.0, 42.0, 45.0, 48.0, 51.0, 54.0, 57.0, 60.0, 63.0, 66.5, 70.0, 73.0, 76.0, 79.0, 82.0, 85.0, 88.0, 91.0, 94.0, 98.0, 102.0, 106.5, 110.0, 114.0, 118.0, 122.0, 127.0, 131.0,
];
pub fn racers(g: &Gfx, b: R, t: f32) {
    let p = t % ROUND;
    let base = b.y + b.h - 11.0;
    let cx = b.cx();
    let d = distance(p);
    let moving = ((distance(p + 0.1) - distance(p)) / 0.18).clamp(0.0, 1.0);
    let h = |a: f32, b: f32, c: f32, e: f32| hill(p, a, b, c, e);
    let f = |a: f32, b: f32| done(p, a, b);
    let senna = Car { body: hex(0xE8322B), nose: hex(0xF6F7FA), line: hex(0xF6F7FA), helmet: hex(0xFFD91F), band: hex(0x1F8A4C) };
    let prost = Car { body: hex(0x2A56C8), nose: hex(0xFFD23F), line: hex(0xF6F7FA), helmet: hex(0xF2F5FA), band: hex(0x2A56C8) };
    let podium = smooth(127.6, 128.6, p);

    // What passes by. Every stretch of the track has its own.
    let sweep = |i: i32, n: i32, speed: f32, wide: f32| b.x - wide + ((i as f32 / n as f32 - d * speed).rem_euclid(1.0)) * (b.w + 2.0 * wide);
    let night = h(84.0, 87.0, 140.0, 142.0) * (1.0 - podium);
    let town = h(26.0, 27.5, 47.0, 48.5);
    let tunnel = h(33.0, 34.0, 38.0, 39.0);
    let rain = h(50.0, 52.0, 70.0, 73.0);
    let hills = h(9.0, 12.0, 25.0, 27.0).max(h(47.0, 49.0, 84.0, 87.0));
    if hills > 0.01 {
        for (k, (speed, high, c)) in [(4.0, 17.0, hex(0x24424C)), (9.0, 10.0, hex(0x2F6048))].into_iter().enumerate() {
            let mut l: Vec<_> = (0..=26).map(|i| b.x + b.w * i as f32 / 26.0).map(|x| {
                let u = (x - b.x + d * speed) * 0.07 + k as f32 * 2.0;
                (x, base - (high * (0.62 + 0.38 * u.sin()) + 2.0 * (u * 2.3).sin()) * edge(b, x))
            }).collect();
            l.extend([(b.x + b.w, base), (b.x, base)]);
            g.fill_poly(&l, c.a(hills));
        }
        // The sun, until the clouds come.
        g.circle(b.x + b.w * 0.78, b.y + 13.0, 5.0, hex(0xFFD98A).a(hills * (1.0 - rain) * 0.9));
    }
    let stands = h(-1.0, 0.0, 15.0, 18.0).max(h(116.0, 119.0, 127.0, 128.0));
    if stands > 0.01 {
        g.rect(r(b.x, b.y + 10.0, b.w, 17.0), 1.0, hex(0x20242E).a(stands));
        for i in 0..30 {
            let x = sweep(i, 30, 0.5, 4.0);
            let up = (t * 8.0 + rnd(i, 1) * 6.0).sin().max(0.0) * 1.6;
            g.circle(x, b.y + 15.0 + 7.0 * (i % 2) as f32 - up, 1.9, [hex(0xD8B04A), hex(0x5C8CFF), hex(0xE05C5C), hex(0xB9C2D2)][i as usize % 4].a(0.75 * stands * edge(b, x)));
        }
    }
    if town > 0.01 {
        // Houses above the harbour, masts, and the barrier.
        for i in 0..10 {
            let x = sweep(i, 10, 0.22, 12.0);
            let high = 14.0 + 19.0 * rnd(i, 1);
            g.rect(r(x - 7.0, base - high - 3.0, 14.0, high), 0.5, [hex(0x6A5A4C), hex(0x5C4A48), hex(0x57606E)][i as usize % 3].a(town));
            for k in 0..4 {
                g.rect(r(x - 4.4 + 5.6 * (k % 2) as f32, base - high + 1.0 + 6.0 * (k / 2) as f32, 2.6, 3.0), 0.3, hex(0xFFE1A0).a(0.7 * town));
            }
        }
        for i in 0..4 {
            let x = sweep(i, 4, 0.34, 14.0);
            g.line(&[(x, base - 6.0), (x, base - 30.0)], 0.8, FG.a(0.6 * town));
            g.fill_poly(&[(x + 1.0, base - 29.0), (x + 9.0, base - 10.0), (x + 1.0, base - 10.0)], FG.a(0.55 * town));
        }
        for i in 0..12 {
            let x = sweep(i, 12, 1.0, 8.0);
            g.rect(r(x, base - 7.0, 9.0, 4.0), 0.4, if i % 2 == 0 { hex(0xE04A42) } else { hex(0xF2F5FA) }.a(0.8 * town * edge(b, x + 4.0)));
        }
    }
    if tunnel > 0.01 {
        g.rect(r(b.x - 4.0, b.y, b.w + 8.0, base - b.y), 0.0, hex(0x15110C).a(0.9 * tunnel));
        for i in 0..6 {
            let x = sweep(i, 6, 0.9, 10.0);
            g.line(&[(x - 5.0, b.y + 8.0), (x + 5.0, b.y + 8.0)], 2.4, hex(0xFFC46A).a(tunnel * edge(b, x)));
            g.fill_poly(&[(x - 5.0, b.y + 9.0), (x + 5.0, b.y + 9.0), (x + 11.0, base), (x - 11.0, base)], hex(0xFFC46A).a(0.10 * tunnel * edge(b, x)));
        }
    }
    if night > 0.01 {
        for i in 0..14 {
            g.circle(b.x + b.w * spread(i), b.y + 5.0 + 22.0 * rnd(i, 1), 0.6, FG.a(0.6 * night * edge(b, b.x + b.w * spread(i))));
        }
        for i in 0..4 {
            let x = sweep(i, 4, 0.55, 12.0);
            g.line(&[(x, base), (x, b.y + 9.0), (x + 6.0, b.y + 9.0)], 1.2, hex(0x5A6070).a(night * edge(b, x)));
            halo(g, x + 7.0, b.y + 10.0, 11.0, hex(0xFFF2C0).a(0.7 * night * edge(b, x)));
        }
    }
    // The road.
    if podium < 0.99 {
        let a = 1.0 - podium;
        g.rect(r(b.x, base - 4.0, b.w, 14.0), 0.0, hex(0x26282E).a(a));
        g.line(&[(b.x, base - 4.0), (b.x + b.w, base - 4.0)], 1.0, FG.a(0.35 * a));
        for i in 0..7 {
            let x = sweep(i, 7, 1.0, 8.0);
            g.line(&[(x - 6.0, base + 5.0), (x + 6.0, base + 5.0)], 1.6, FG.a(0.5 * a * edge(b, x)));
        }
        for i in 0..9 {
            let v = (spread(i * 3 + 1) + d * (0.9 + 0.6 * rnd(i, 1))).fract();
            let x = b.x - 14.0 + (1.0 - v) * (b.w + 28.0);
            let y = b.y + 8.0 + 36.0 * rnd(i, 2);
            g.line(&[(x - 8.0, y), (x + 8.0, y)], 0.8, FG.a(0.22 * a * moving * edge(b, x)));
        }
    }

    // Where the two are: along the road, and how far back in it.
    let sx = cx + keys(p, &[(0.0, -120.0), (3.0, -20.0), (10.0, -20.0), (12.5, 20.0), (15.0, 24.0), (18.0, 2.0), (21.0, -24.0), (24.0, -18.0), (27.0, 24.0), (30.0, 28.0), (39.0, 26.0), (42.0, 16.0), (45.0, -8.0), (48.0, -26.0), (54.0, -28.0), (57.0, 6.0), (60.0, 26.0), (66.5, 28.0), (70.0, 24.0), (73.0, 6.0), (76.0, -22.0), (79.0, -26.0), (82.0, 4.0), (85.0, 22.0), (88.0, -4.0), (91.0, 20.0), (94.0, 6.0), (98.0, -4.0), (102.0, -26.0), (106.5, -26.0), (110.0, 22.0), (114.0, -14.0), (118.0, 12.0), (121.0, -3.0), (123.5, 2.0), (126.0, 4.0), (128.0, 150.0)]);
    let px = cx + keys(p, &[(0.0, -190.0), (4.4, 26.0), (10.0, 26.0), (12.5, -18.0), (15.0, -26.0), (18.0, -2.0), (21.0, 24.0), (24.0, 20.0), (27.0, -24.0), (33.0, -26.0), (36.0, -14.0), (39.0, -22.0), (42.0, -14.0), (45.0, 12.0), (48.0, 26.0), (54.0, 24.0), (57.0, -6.0), (60.0, -26.0), (66.5, -30.0), (70.0, -20.0), (73.0, -4.0), (76.0, 24.0), (79.0, 26.0), (82.0, -2.0), (85.0, -24.0), (88.0, 6.0), (91.0, -20.0), (94.0, -6.0), (98.0, 10.0), (102.0, 26.0), (106.5, 26.0), (110.0, -22.0), (114.0, 16.0), (118.0, -10.0), (121.0, 3.0), (123.5, -2.0), (126.0, -4.0), (128.0, 140.0)]);
    // Weaving through the bends.
    let weave = h(73.0, 74.0, 81.0, 82.0) * (p * 3.0).sin() * 2.2;
    let (sy, py) = (base + 5.0 + weave, base - 1.0 - weave * 0.6);
    let a = d * 15.0;
    let shake = (t * 23.0).sin() * 0.35 * moving;
    // He loses the back of the car in the wet, all the way round, and goes on.
    let spin = (f(62.6, 66.0) * TAU).cos();
    let nose_up = |a: f32| 0.07 * h(a, a + 0.3, a + 1.0, a + 1.8);
    let kerb = |c: f32| (f(c, c + 0.5) * PI).sin() * 4.0;
    let bow = -0.05 * h(20.4, 20.8, 21.6, 22.0) - 0.05 * h(87.0, 87.4, 88.0, 88.6);
    let hello = h(124.0, 124.6, 126.6, 127.2) * (0.8 + 0.2 * (t * 9.0).sin());
    let spray = |x: f32, y: f32, k: f32| {
        for i in 0..11 {
            let q = (t * 2.6 + spread(i)).fract();
            let x = x - 20.0 - 32.0 * q;
            g.circle(x, y - 3.0 - 17.0 * q * rnd(i, 1), 1.6 + 5.0 * q, hex(0xBFD3E6).a(0.38 * k * (1.0 - q) * edge(b, x)));
        }
    };
    if podium < 0.99 {
        spray(px, py, rain);
        car(g, (px, py - kerb(76.6) - kerb(78.4) + shake), 0.72, a, nose_up(10.2) + bow, 1.0, &prost, h(125.0, 125.4, 126.6, 127.0));
        spray(sx, sy, rain);
        car(g, (sx, sy - kerb(76.2) - kerb(78.0) - shake), 0.78, a, nose_up(10.2) - bow * 0.5, if (62.6..66.0).contains(&p) { spin } else { 1.0 }, &senna, hello);
        if hello > 0.02 {
            // A flag from the crowd, held out of the cockpit on the last lap home.
            let (x, y) = (sx - 3.0, sy - 27.0);
            g.line(&[(x, y + 9.0), (x, y - 9.0)], 1.0, FG.a(hello));
            let w = |u: f32| (t * 11.0 - u * 0.5).sin() * 1.5;
            g.fill_poly(&[(x, y - 9.0), (x - 9.0, y - 9.0 + w(9.0)), (x - 18.0, y - 9.0 + w(18.0)), (x - 18.0, y + 2.0 + w(18.0)), (x - 9.0, y + 2.0 + w(9.0)), (x, y + 2.0)], hex(0x1F9A50).a(hello));
            g.fill_poly(&[(x - 9.0, y - 7.6 + w(9.0)), (x - 16.0, y - 3.5 + w(14.0)), (x - 9.0, y + 0.8 + w(9.0)), (x - 2.0, y - 3.5 + w(3.0))], hex(0xFFD91F).a(hello));
            g.circle(x - 9.0, y - 3.4 + w(9.0), 2.2, hex(0x2A56C8).a(hello));
        }
    }
    let sparks = |x: f32, y: f32, k: f32| {
        for i in 0..9 {
            let v = t * 3.6 + spread(i);
            let q = v.fract();
            let x = x - 18.0 - 26.0 * q;
            g.circle(x, y - 1.0 - (q * PI).sin() * (3.0 + 7.0 * rnd(i, v as i32)), 1.0, hex(0xFFC04A).a(k * (1.0 - q) * edge(b, x)));
        }
    };
    let puff = |x: f32, y: f32, k: f32| {
        for i in 0..8 {
            let q = (t * 1.7 + spread(i)).fract();
            g.circle(x - 16.0 - 22.0 * q, y - 3.0 - 12.0 * q * rnd(i, 1), 2.0 + 5.0 * q, hex(0xDDE1E8).a(0.45 * k * (1.0 - q)));
        }
    };

    // Lights: five on, all off.
    if p < 12.0 {
        let k = h(4.0, 4.6, 10.8, 11.6);
        g.rect(r(cx - 24.0, b.y + 4.0, 48.0, 10.0), 2.0, hex(0x14161C).a(k));
        for i in 0..5 {
            let x = cx - 18.0 + 9.0 * i as f32;
            let on = p > 5.0 + i as f32 && p < 10.0;
            g.circle(x, b.y + 9.0, 3.0, if on { hex(0xFF3A30) } else { hex(0x3A2222) }.a(k));
            if on {
                halo(g, x, b.y + 9.0, 6.0, hex(0xFF3A30).a(0.6 * k));
            }
        }
        // Heat over the engines, then burning tyres.
        for (x, y) in [(sx, sy), (px, py)] {
            puff(x, y, 0.35 * h(4.0, 5.0, 9.6, 10.0) + h(9.9, 10.2, 11.4, 12.4));
        }
    }
    // Sparks from under the floor, locked wheels, a touch.
    sparks(sx, sy, h(14.0, 14.3, 16.6, 17.2).max(h(82.6, 83.0, 85.4, 86.0)).max(h(110.4, 110.8, 113.0, 113.6)));
    sparks(px, py, h(18.6, 19.0, 21.0, 21.6).max(h(91.4, 91.8, 93.6, 94.0)));
    puff(px + 30.0, py, h(23.0, 23.2, 24.2, 25.0).max(h(87.0, 87.2, 88.2, 89.0)));
    puff(sx + 30.0, sy, h(44.0, 44.2, 45.0, 46.0));
    burst(g, ((sx + px) * 0.5, base - 9.0), (p - 57.0) / 0.4, 1.6, hex(0xFFF2C0));
    burst(g, ((sx + px) * 0.5, base - 9.0), (p - 94.6) / 0.4, 1.6, hex(0xFFF2C0));
    // Slipstream: the air closes behind the one in front.
    for (a0, lead, y) in [(16.2, px, py), (41.0, sx, sy), (80.0, px, py), (112.0, sx, sy)] {
        let k = h(a0, a0 + 0.4, a0 + 1.6, a0 + 2.2);
        if k > 0.01 {
            for i in 0..5 {
                let l: Vec<_> = (0..9).map(|j| j as f32).map(|j| (lead - 24.0 - 5.5 * j, y - 4.0 - 3.6 * i as f32 + 1.4 * (j * 0.9 - t * 16.0 + i as f32).sin())).collect();
                g.line(&l, 0.9, hex(0xBFE0FF).a(0.5 * k));
            }
        }
    }
    // A backfire at each change down.
    for c in [20.6, 23.4, 44.2, 87.2, 88.6, 113.8] {
        burst(g, (px - 24.0, py - 8.0), (p - c) / 0.22, 1.0, hex(0xFF9A3C));
        burst(g, (sx - 25.0, sy - 8.0), (p - c - 0.35) / 0.22, 1.0, hex(0xFF9A3C));
    }
    // A bird that gets out of the way just in time.
    let q = f(29.6, 32.4);
    if q > 0.0 && q < 1.0 {
        let (x, y) = (sx + 34.0 - 60.0 * q, base - 8.0 - 38.0 * smooth(0.25, 0.9, q));
        let w = (t * 22.0).sin() * 4.0;
        g.line(&[(x - 6.0, y - w), (x, y), (x + 6.0, y - w)], 1.5, hex(0xF2F5FA));
    }
    if rain > 0.01 {
        for i in 0..5 {
            let x = b.x + b.w * (0.1 + 0.2 * i as f32) + 4.0 * (t * 0.4 + i as f32).sin();
            for (dx, z) in [(-7.0, 5.0), (0.0, 7.0), (7.0, 5.0)] {
                g.circle(x + dx, b.y + 7.0, z, hex(0x4A5262).a(0.75 * rain));
            }
        }
        for i in 0..30 {
            let v = (t * 2.4 + spread(i)).fract();
            let x = b.x + b.w * rnd(i, 3) + 10.0 - 14.0 * v;
            let y = b.y + 8.0 + (base - b.y) * v;
            g.line(&[(x, y), (x - 2.2, y + 6.0)], 0.8, hex(0xA9C8E8).a(0.6 * rain * edge(b, x)));
        }
        let k = h(59.0, 59.05, 59.15, 59.5).max(h(68.0, 68.05, 68.15, 68.5));
        g.rect(r(b.x - 4.0, b.y, b.w + 8.0, b.h), 0.0, hex(0xDCE8FF).a(0.4 * k));
        if k > 0.02 {
            bolt(g, (cx + 26.0, b.y), (cx + 12.0, base - 14.0), t, 3, 1.4, hex(0xDCE8FF).a(k));
        }
    }
    // Two looks into the cockpit.
    for (a0, c, name) in [(39.4, &prost, false), (70.6, &senna, true)] {
        let k = h(a0, a0 + 0.35, a0 + 2.0, a0 + 2.4);
        if k > 0.01 {
            let x = cx + (1.0 - smooth(a0, a0 + 0.35, p)) * 40.0;
            let y = b.y + 30.0 + (t * 25.0).sin() * 0.5;
            g.rect(r(b.x - 4.0, b.y, b.w + 8.0, b.h), 0.0, hex(0x0E1016).a(0.86 * k));
            for i in 0..9 {
                let v = (t * 2.2 + spread(i)).fract();
                let sx = b.x + b.w * (1.0 - v);
                g.line(&[(sx - 9.0, b.y + 6.0 + 52.0 * rnd(i, 1)), (sx + 9.0, b.y + 6.0 + 52.0 * rnd(i, 1))], 1.0, c.body.a(0.7 * k * edge(b, sx)));
            }
            g.circle(x, y, 23.0, c.helmet.a(k));
            g.line(&[(x - 21.0, y - 9.0), (x + 21.0, y - 9.0)], 4.6, c.band.a(k));
            if name {
                g.line(&[(x - 20.0, y + 12.0), (x + 20.0, y + 12.0)], 3.6, hex(0x2A56C8).a(k));
            }
            g.fill_poly(&[(x - 5.0, y - 6.0), (x + 22.0, y - 5.0), (x + 21.0, y + 7.0), (x - 2.0, y + 7.0)], hex(0x14161C).a(k));
            // The road runs over his visor, and his eyes look for the gap.
            let v = (t * 1.5).fract();
            g.line(&[(x + 20.0 - 22.0 * v, y - 4.0), (x + 17.0 - 22.0 * v, y + 5.0)], 1.6, hex(0xBFE0FF).a(0.7 * k));
            let e = 3.0 * (p * 5.0).sin();
            for m in [4.0, 12.0] {
                g.circle(x + m + e, y + 0.6, 1.5, hex(0xF6F0E6).a(k));
                g.circle(x + m + e + 0.5, y + 0.6, 0.7, hex(0x14161C).a(k));
            }
        }
    }
    // Tyres: both stop, four hands each.
    let pit = h(100.0, 101.0, 106.4, 107.4);
    if pit > 0.01 {
        for (x, y, at) in [(sx, sy, 101.8), (px, py, 102.6)] {
            for (m, k) in [(-1.0, 0.0), (1.0, 0.25)] {
                let run = smooth(at - 1.0 + k, at - 0.2 + k, p) * (1.0 - smooth(at + 2.6 + k, at + 3.3 + k, p));
                let mx = x + m * (15.0 + 24.0 * (1.0 - run));
                let kit = hex(0xF2A93B);
                g.line(&[(mx, y - 1.0), (mx, y - 9.0), (mx - m * 2.0, y - 15.0)], 3.4, kit.a(pit * run));
                g.circle(mx - m * 2.4, y - 18.5, 2.7, hex(0xF2F5FA).a(pit * run));
                // The old wheel goes, the new one comes.
                let z = done(p, at + 0.4 + k, at + 1.8 + k);
                let wx = mx - m * 5.0 + m * 14.0 * (z * PI).sin();
                g.circle(wx, y - 5.0 - 3.0 * (z * PI).sin(), 4.6, hex(0x1B1B1E).a(pit * run));
                g.ring(wx, y - 5.0 - 3.0 * (z * PI).sin(), 4.2, 1.0, if z > 0.5 { hex(0xFFD23F) } else { hex(0x6A6A72) }.a(pit * run));
                sparks(mx + 18.0, y, 0.5 * pit * run * hill(z, 0.05, 0.1, 0.3, 0.35));
            }
        }
        let left = (105.6 - p).max(0.0);
        dots(g, &format!("{}", left.ceil() as i32), cx, b.y + 7.0, 2.0, if left > 0.0 { hex(0xFF5C4A) } else { hex(0x4BE36A) }.a(pit));
    }
    // A helicopter with a camera.
    let q = f(90.4, 94.0);
    if q > 0.0 && q < 1.0 {
        let (x, y) = (b.x - 16.0 + (b.w + 32.0) * q, b.y + 15.0 + 2.0 * (t * 2.0).sin());
        oval(g, (x, y), (7.0, 3.8), 0.0, 0.0, hex(0x7C869C));
        g.line(&[(x - 6.0, y - 1.0), (x - 16.0, y - 3.0), (x - 16.0, y - 6.0)], 1.6, hex(0x7C869C));
        let w = (t * 60.0).cos() * 13.0;
        g.line(&[(x - w, y - 5.6), (x + w, y - 5.6)], 1.1, hex(0xDCE4F0));
        g.fill_poly(&[(x, y + 4.0), (x + 22.0, base - 4.0), (x - 6.0, base - 4.0)], hex(0xFFF2C0).a(0.13));
    }
    // The board from the pit wall, then the flag.
    let k = h(114.4, 114.8, 116.6, 117.2);
    if k > 0.01 {
        let x = b.x + b.w * (1.0 - f(114.4, 117.2)) + 6.0;
        g.rect(r(x - 13.0, base - 45.0, 26.0, 16.0), 1.5, hex(0x14161C).a(k));
        g.line(&[(x, base - 29.0), (x, base - 14.0)], 1.4, hex(0xC9CBD1).a(k));
        dots(g, "L1", x, base - 42.0, 2.1, hex(0xFFD23F).a(k));
    }
    let k = h(119.6, 120.2, 124.0, 124.6);
    if k > 0.01 {
        let x = b.x + b.w * 0.5 + 92.0 * (1.0 - smooth(119.6, 121.2, p)) - 90.0 * smooth(121.6, 124.6, p);
        for i in 0..12 {
            let (u, v) = (i % 2, i / 2);
            g.rect(r(x + 3.0 * u as f32, base - 4.0 + 2.2 * v as f32, 3.0, 2.2), 0.0, if (u + v) % 2 == 0 { hex(0xF4F6FA) } else { hex(0x14161C) }.a(k));
        }
        g.line(&[(x, base - 5.0), (x, b.y + 6.0)], 1.4, hex(0xC9CBD1).a(k));
        for i in 0..20 {
            let (u, v) = (i % 5, i / 5);
            let w = (t * 13.0 - u as f32 * 0.8).sin() * 1.4;
            g.rect(r(x + 4.4 * u as f32, b.y + 6.0 + 3.8 * v as f32 + w, 4.5, 3.9), 0.0, if (u + v) % 2 == 0 { hex(0xF4F6FA) } else { hex(0x1C1E24) }.a(k));
        }
        burst(g, (x, base - 20.0), (p - 121.9) / 0.4, 3.2, hex(0xFFFFFF));
    }

    // The podium. He reaches down, and pulls the other up beside him.
    if podium > 0.01 {
        let base = b.y + b.h - 6.0;
        let k = podium * (1.0 - smooth(142.6, 143.8, p));
        crowd(g, b, t, b.y + b.h - 4.0, 1.0);
        for (x, high, c, n) in [(cx - 31.0, 8.0, hex(0x59617A), "2"), (cx + 31.0, 6.0, hex(0x4C5368), "3"), (cx, 14.0, hex(0x6E7894), "1")] {
            g.rect(r(x - 15.5, base - high, 31.0, high), 1.0, c.a(k));
            dots(g, n, x, base - high + 1.6, 1.1, FG.a(0.9 * k));
        }
        let climb = smooth(132.4, 133.6, p);
        let mk = |x: f32, y: f32, way: f32| Stance { fade: k, ..Stance::new(x, y, way, 0.04, [(6.0, -17.0), (-5.0, -16.0)], 4.0) };
        let mut se = mk(cx - 8.0 * climb, base - 14.0, if p < 131.0 { 1.0 } else { -1.0 });
        let mut pr = mk(cx - 31.0 + (39.0) * climb, base - 8.0 - 6.0 * climb - 5.0 * (climb * PI).sin(), 1.0);
        if climb > 0.98 {
            (se.way, pr.way) = (1.0, -1.0);
        }
        se.pose([(6.0, -44.0), (-6.0, -43.0)], h(128.8, 129.4, 130.4, 130.9));
        se.pose([(14.0, -20.0), (-5.0, -17.0)], h(131.2, 131.7, 132.6, 133.4));
        se.lean += 0.25 * h(131.2, 131.7, 132.4, 133.2);
        pr.pose([(8.0, -30.0), (-5.0, -17.0)], h(129.6, 130.2, 130.8, 131.2));
        pr.pose([(13.0, -30.0), (-5.0, -17.0)], h(131.4, 131.9, 132.6, 133.4));
        for s in [&mut se, &mut pr] {
            s.pose([(9.0, -26.0), (-5.0, -17.0)], h(133.8, 134.2, 135.4, 135.8));
            // Champagne, shaken and let go.
            s.pose([(10.0 + (t * 30.0).sin(), -28.0 + 2.0 * (t * 30.0).sin()), (7.0, -23.0)], h(136.0, 136.4, 139.0, 139.4));
            s.pose([(5.0, -45.0), (-7.0, -24.0)], h(139.6, 140.0, 142.4, 143.0));
        }
        let mut ks = Kit::new(TAN, senna.body, senna.body, hex(0xF6F7FA), hex(0x3A2A1E), Hair::Short);
        ks.belt = hex(0xF6F7FA);
        let mut kp = Kit::new(LIGHT, hex(0x3A66D8), hex(0x3A66D8), hex(0xF6F7FA), hex(0x5A3E28), Hair::Long);
        kp.belt = hex(0xFFD23F);
        person(g, &pr, &kp);
        person(g, &se, &ks);
        let foam = h(136.9, 137.2, 138.8, 139.3);
        for (s, i) in [(&se, 0), (&pr, 40)] {
            let k = h(136.0, 136.4, 139.0, 139.4);
            let (l, u) = (s.pt(10.0, -27.0), s.pt(14.0, -36.0));
            g.line(&[l, u], 3.0, hex(0x2C7A3E).a(k));
            for j in 0..14 {
                let v = (t * 2.0 + spread(j)).fract();
                let x = u.0 + s.way * (4.0 + 30.0 * v) + 5.0 * (rnd(j, i) - 0.5);
                g.circle(x, u.1 - 34.0 * v * (1.0 - v) * (0.6 + rnd(j, i + 1)) + 16.0 * v * v, 1.3 + v, hex(0xF6F2DC).a(foam * (1.0 - v)));
            }
        }
        let y = se.pt(0.0, -46.0).1;
        if p > 139.4 {
            let c = (se.at.0 + pr.at.0) * 0.5;
            halo(g, c, y, 18.0, hex(0xFFD98A).a(0.6 * h(139.6, 140.2, 142.4, 143.0)));
            if p < 143.0 {
                cup(g, c, y + 13.0, 0.95);
            }
        }
        confetti(g, b, t, h(128.8, 129.6, 141.6, 143.4));
    }
}

/// One stroke in tennis: who plays it from where, and how it flies.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shot {
    Drive,
    Spin,
    Slice,
    Lob,
    Overhead,
    Drop,
    /// Between the legs, back to the net.
    Tweener,
    /// Diving full length.
    Dive,
    /// Clips the net and falls over it.
    Cord,
    Serve,
    /// Nobody reaches it.
    Ace,
    /// Something between the points; the number tells what.
    Rest(u8),
}
// Federer is 0, Nadal is 1.
use Shot::*;
pub const TENNIS: &[(f32, usize, Shot)] = &[
    (2.4, 2, Rest(0)), (2.2, 0, Rest(1)), (1.3, 0, Serve), (1.1, 1, Drive), (1.1, 0, Shot::Slice), (1.2, 1, Shot::Spin), (1.4, 0, Lob), (1.5, 1, Tweener), (1.3, 0, Drop), (1.2, 1, Dive), (1.2, 0, Ace), (1.8, 0, Rest(2)),
    (2.2, 1, Rest(1)), (1.3, 1, Serve), (1.0, 0, Drive), (1.0, 1, Drive), (0.9, 0, Drive), (0.9, 1, Drive), (1.4, 0, Cord), (1.2, 1, Dive), (1.4, 0, Lob), (1.4, 1, Overhead), (1.2, 0, Dive), (1.2, 1, Ace), (1.9, 1, Rest(3)), (3.2, 2, Rest(4)), (2.4, 2, Rest(5)),
    (2.0, 1, Rest(1)), (1.3, 1, Serve), (1.3, 0, Shot::Spin), (1.3, 1, Shot::Spin), (1.2, 0, Shot::Slice), (1.3, 1, Drop), (1.2, 0, Dive), (1.5, 1, Lob), (1.6, 0, Tweener), (1.2, 1, Shot::Spin), (1.2, 0, Drive), (1.2, 1, Ace), (2.0, 1, Rest(6)), (2.4, 0, Rest(7)),
    (2.0, 0, Rest(1)), (1.3, 0, Serve), (1.1, 1, Drive), (1.3, 0, Drop), (1.2, 1, Cord), (1.3, 0, Lob), (1.4, 1, Overhead), (1.4, 0, Lob), (1.4, 1, Overhead), (1.2, 0, Overhead), (1.2, 1, Dive), (1.1, 0, Ace), (2.0, 0, Rest(8)), (3.0, 2, Rest(9)), (2.4, 2, Rest(5)),
    (2.0, 1, Rest(1)), (1.3, 1, Serve), (1.0, 0, Drive), (0.9, 1, Drive), (0.8, 0, Drive), (0.8, 1, Drive), (0.7, 0, Drive), (0.7, 1, Drive), (0.65, 0, Drive), (0.65, 1, Drive), (0.6, 0, Drive), (0.6, 1, Drive), (1.3, 0, Lob), (1.4, 1, Tweener), (1.4, 0, Tweener), (1.4, 1, Lob), (1.3, 0, Overhead), (1.2, 1, Dive), (1.5, 0, Cord), (2.8, 2, Rest(10)),
    (2.2, 2, Rest(11)), (2.6, 2, Rest(12)), (3.0, 2, Rest(13)), (3.0, 2, Rest(14)), (3.0, 2, Rest(15)),
];
/// Federer against Nadal, on grass, clay and hard court.
pub fn tennis(g: &Gfx, b: R, t: f32) {
    let all: f32 = TENNIS.iter().map(|s| s.0).sum();
    let mut left = (t % ROUND) * all / ROUND;
    let base = b.y + b.h - 9.0;
    let (cx, half) = (b.cx(), b.w * 0.5);
    let mut i = 0;
    while i + 1 < TENNIS.len() && left >= TENNIS[i].0 {
        left -= TENNIS[i].0;
        i += 1;
    }
    let (d, who, shot) = TENNIS[i];
    let q = (left / d).min(1.0);
    let h = |a: f32, b: f32, c: f32, e: f32| hill(q, a, b, c, e);
    let f = |a: f32, b: f32| done(q, a, b);
    // Where the stroke of a moment is played, and how high above the ground.
    let spot = |k: usize| -> P {
        let (_, who, s) = TENNIS[k];
        let side = if who == 1 { 1.0 } else { -1.0 };
        let far = match s {
            Dive => 24.0 + 6.0 * rnd(k as i32, 1),
            Overhead => 28.0,
            Tweener => half - 27.0,
            Cord => 30.0,
            Serve | Rest(_) => half - 19.0,
            _ => half - 21.0 - 13.0 * rnd(k as i32, 1),
        };
        let high = match s {
            Overhead | Serve => 50.0,
            Dive => 8.0,
            Tweener => 9.0,
            Shot::Slice => 17.0,
            Shot::Spin => 30.0,
            _ => 22.0 + 6.0 * rnd(k as i32, 2),
        };
        (cx + side * far, base - high)
    };
    let rests = matches!(shot, Rest(_));
    let next = if i + 1 < TENNIS.len() { i + 1 } else { i };

    // Which court: it changes while they sit between the sets.
    let court = |k: usize| TENNIS.iter().take(k).filter(|s| s.2 == Rest(5)).count();
    let (c0, c1) = (court(i), if shot == Rest(5) { court(i) + 1 } else { court(i) });
    let ground = |n: usize| [hex(0x3E8E46), hex(0xC4623A), hex(0x2F6FC0)][n % 3];
    let floor = ground(c0).mix(ground(c1), smooth(0.2, 0.8, q));
    crowd(g, b, t, b.y + 13.0, if matches!(shot, Rest(2..=15)) { 0.8 } else { 0.05 });
    g.rect(r(b.x, b.y + 17.0, b.w, 7.0), 0.0, floor.mix(hex(0), 0.62));
    g.rect(r(b.x, base - 1.5, b.w, 10.0), 0.0, floor);
    for x in [cx - half + 9.0, cx + half - 9.0] {
        g.line(&[(x, base - 1.0), (x, base + 7.0)], 1.2, FG.a(0.8));
    }
    g.line(&[(b.x, base + 3.0), (b.x + b.w, base + 3.0)], 0.9, FG.a(0.55));

    let swing_of = |k: usize| matches!(TENNIS[k].2, Rest(_));
    let home = |w: usize| if w == 0 { cx - half + 21.0 } else { cx + half - 21.0 };
    // Everyone runs to where he will play next, from where he played last.
    let place = |w: usize| -> f32 {
        let last = (0..=i).rev().find(|k| TENNIS[*k].1 == w && !swing_of(*k));
        let to = (i + 1..TENNIS.len()).find(|k| TENNIS[*k].1 != 1 - w || swing_of(*k));
        let stand = |k: Option<usize>| match k {
            Some(k) if TENNIS[k].1 == w && !swing_of(k) => spot(k).0 - if w == 0 { 9.0 } else { -9.0 },
            _ => home(w),
        };
        if rests {
            return home(w);
        }
        if TENNIS[i].1 == w {
            // He has just played, and goes back a little.
            let from = stand(last);
            return from + (stand(to) - from) * 0.4 * smooth(0.35, 1.0, q);
        }
        let from = match last {
            Some(k) if !(k + 1..i).any(swing_of) => stand(Some(k)) + (stand(Some(i + 1).filter(|k| *k < TENNIS.len())) - stand(Some(k))) * 0.4,
            _ => home(w),
        };
        from + (stand(Some(next)) - from) * smooth(0.05, 0.92, q)
    };
    let mk = |w: usize| {
        let breath = (t * 2.4 + w as f32).sin() * 0.4;
        let mut s = Stance::new(place(w), base, if w == 0 { 1.0 } else { -1.0 }, 0.10, [(9.0, -21.0 + breath), (3.0, -21.0 + breath)], 5.6);
        if !rests && TENNIS[i].1 != w {
            s.legs = 5.0 + 5.0 * (t * 14.0).sin() * hill(q, 0.05, 0.15, 0.8, 0.92);
        }
        s
    };
    let mut p = [mk(0), mk(1)];
    // The racket's angle: up, back, or through the ball.
    let mut racket = [-0.9f32, -0.9];
    for w in 0..2 {
        // The stroke at the start of his own beat, and the wind-up at the end of the one before.
        let mine = TENNIS[i].1 == w && !rests;
        let coming = !rests && TENNIS[i].1 != w && next != i && TENNIS[next].1 == w && !swing_of(next) && shot != Ace;
        let (kind, k) = if mine { (shot, 0.5 + 0.5 * smooth(0.0, 0.3, q)) } else if coming { (TENNIS[next].2, 0.5 * smooth(0.45, 0.98, q)) } else { continue };
        let on = if mine { 1.0 - smooth(0.3, 0.6, q) } else { smooth(0.45, 0.7, q) };
        let s = &mut p[w];
        // k: 0 is far back, a half meets the ball, 1 is the end of the swing.
        let z = k * 2.0 - 1.0;
        match kind {
            Overhead | Serve => {
                s.pose([(6.0 + 8.0 * z, -42.0 + 13.0 * z.abs() * z.max(0.0)), (5.0 - 5.0 * k, -38.0 + 20.0 * k)], on);
                racket[w] += (-2.4 + 2.6 * k + 0.9 - 0.9) * on - 0.9 * (on - 1.0) * 0.0;
                racket[w] = -0.9 + (-2.6 + 2.8 * k + 0.9) * on;
                s.at.1 -= 7.0 * hill(k, 0.2, 0.45, 0.55, 0.9) * on;
                s.lean += 0.25 * z * on;
            }
            Dive => {
                s.pose([(12.0, -34.0), (5.0, -38.0)], on);
                s.turn = 1.25 * on;
                s.at.1 += 13.0 * on;
                racket[w] = -0.9 - 0.5 * on;
            }
            Tweener => {
                s.way = -s.way;
                s.legs += 5.0 * on;
                s.lean += 0.4 * on;
                s.pose([(-2.0, -9.0), (-6.0, -26.0)], on);
                racket[w] = -0.9 + 2.9 * on;
            }
            Lob | Shot::Spin => {
                s.pose([(9.0 + 3.0 * z, -20.0 - 18.0 * z), (-5.0, -24.0)], on);
                racket[w] = -0.9 + (1.5 - 2.6 * k) * on;
                s.lean -= 0.15 * z * on;
            }
            _ => {
                let back = w == 0 && kind == Shot::Slice;
                s.pose([(12.0 * z + 2.0, if back { -30.0 + 12.0 * k } else { -22.0 - 4.0 * k }), (-4.0 - 4.0 * z, -24.0)], on);
                racket[w] = -0.9 + (0.9 + 1.0 - 1.6 * k) * on;
                s.lean += 0.14 * z * on;
            }
        }
    }

    // What they do between the points.
    let mut ball: Option<P> = None;
    if let Rest(n) = shot {
        let a = who % 2;
        let dir = p[a].way;
        match n {
            0 => {
                for w in 0..2 {
                    let side = if w == 0 { -1.0 } else { 1.0 };
                    p[w].at.0 += side * 58.0 * (1.0 - smooth(0.0, 0.7, q));
                    p[w].legs = 5.0 + 4.0 * (t * 9.0).sin() * (1.0 - smooth(0.6, 0.72, q));
                    p[w].pose([(6.0, -42.0), (-5.0, -18.0)], hill(q, 0.72, 0.8, 0.9, 1.0));
                }
            }
            1 => {
                // Bounce, bounce, bounce, and the toss.
                let v = f(0.02, 0.66) * 3.0;
                let z = v.fract();
                let hand = (p[a].at.0 + dir * 11.0, base - 19.0);
                ball = Some(if q < 0.66 { (hand.0, hand.1 + 17.0 * (z * PI).sin()) } else { mid(hand, spot(next), f(0.72, 1.0)) });
                p[a].pose([(7.0, -24.0), (11.0, -19.0 + 4.0 * (z * PI).sin())], h(0.0, 0.05, 0.62, 0.7));
                p[a].pose([(-7.0, -37.0), (8.0, -41.0)], smooth(0.7, 0.9, q));
                racket[a] = -0.9 - 1.2 * smooth(0.7, 0.95, q);
                // One tugs at his shirt, both their little habits.
                p[1 - a].lean += 0.2 + 0.08 * (t * 5.0).sin();
                p[1 - a].at.0 += 3.0 * (t * 4.0).sin();
                p[1 - a].legs += 2.5;
            }
            2 | 8 => {
                p[a].pose([(9.0, -40.0), (-5.0, -18.0)], h(0.08, 0.2, 0.8, 0.95));
                p[a].at.1 -= 5.0 * (f(0.1, 0.4) * PI).sin();
                p[1 - a].lean += 0.2 * h(0.2, 0.35, 0.8, 0.95);
                racket[1 - a] = -0.9 + 2.0 * h(0.2, 0.35, 0.8, 0.95);
            }
            3 | 6 => {
                // Knee up, fist pulled back.
                let k = h(0.08, 0.18, 0.78, 0.95) * (0.7 + 0.3 * (t * 13.0).sin());
                p[a].kick = 0.5 * k;
                p[a].pose([(8.0, -30.0 + 6.0 * k), (-8.0, -24.0)], k);
                p[a].lean += 0.2 * k;
                p[1 - a].pose([(8.0, -22.0), (8.0, -24.0)], h(0.3, 0.4, 0.8, 0.95));
            }
            4 | 9 => {
                // On the bench: towels, a drink, and the bottles put just so.
                for w in 0..2 {
                    let k = h(0.05, 0.2, 0.85, 1.0);
                    p[w].at.1 += 7.0 * k;
                    p[w].legs += 3.0 * k;
                    p[w].kick = 0.35 * k;
                    let towel = if w == 0 { h(0.22, 0.32, 0.46, 0.54) } else { h(0.5, 0.58, 0.7, 0.8) };
                    p[w].pose([(4.0 + (t * 14.0).sin(), -35.0), (2.0, -33.0)], towel);
                    let drink = if w == 0 { h(0.58, 0.66, 0.76, 0.84) } else { h(0.22, 0.3, 0.38, 0.46) };
                    p[w].pose([(6.0, -36.0), (-4.0, -18.0)], drink);
                }
            }
            5 => {
                // They change over, and the ground changes under them.
                for (w, s) in p.iter_mut().enumerate() {
                    let v = smooth(0.05, 0.95, q);
                    let side = s.way;
                    s.at.0 += side * 26.0 * (v * PI).sin();
                    s.legs = 5.0 + 4.0 * (t * 9.0 + w as f32).sin() * h(0.05, 0.12, 0.86, 0.95);
                    if q > 0.5 && q < 0.96 {
                        s.way = -side;
                    }
                    s.pose([(10.0, -34.0), (-5.0, -18.0)], h(0.4, 0.47, 0.53, 0.6));
                }
            }
            7 => {
                // He asks whether it was in. It was, by a hair.
                p[0].pose([(9.0, -43.0), (-5.0, -18.0)], h(0.04, 0.12, 0.3, 0.4));
                p[1].pose([(6.0, -20.0), (4.0, -20.0)], 1.0);
            }
            10 => {
                // It lay on the net, and fell. Both laugh.
                for s in &mut p {
                    let side = s.way;
                    s.at.0 += side * 12.0 * smooth(0.0, 0.3, q);
                    s.lean -= (0.14 + 0.05 * (t * 21.0).sin()) * h(0.4, 0.5, 0.85, 1.0);
                }
                let z = f(0.05, 0.4);
                ball = Some((cx + 9.0 * f(0.36, 0.6), base - 17.0 - 1.5 * (z * 16.0).sin() * (1.0 - z) + 14.0 * f(0.36, 0.55).powi(2)));
            }
            11..=14 => {
                for (w, s) in p.iter_mut().enumerate() {
                    let side = s.way;
                    let gap = if n == 13 { 9.0 } else { 14.0 };
                    let from = if n == 11 { s.at.0 } else { cx - side * 14.0 };
                    s.at.0 = from + (cx - side * gap - from) * smooth(0.0, 0.3, q);
                    s.legs = if n == 11 { 5.0 + 4.0 * (t * 10.0).sin() * (1.0 - smooth(0.24, 0.32, q)) } else { 4.0 };
                    let hand = [(13.0, -25.0), (-5.0, -18.0)];
                    match n {
                        11 => s.pose(hand, smooth(0.3, 0.42, q)),
                        12 => {
                            s.pose(hand, 1.0 - smooth(0.2, 0.35, q));
                            s.pose([(12.0, -31.0), (9.0, -23.0)], h(0.3, 0.45, 0.85, 1.0));
                            s.at.0 += side * 7.0 * h(0.3, 0.45, 0.85, 1.0);
                        }
                        13 => {
                            // They sit down side by side, and cannot help the tears.
                            let k = h(0.05, 0.2, 0.88, 1.0);
                            s.at.1 += 7.0 * k;
                            s.kick = 0.35 * k;
                            s.at.0 -= side * 4.0 * k;
                            s.lean += (0.16 + 0.03 * (t * 9.0 + w as f32).sin()) * k;
                            s.pose([(4.0, -34.0), (3.0, -20.0)], if w == 0 { h(0.3, 0.4, 0.55, 0.65) } else { h(0.5, 0.6, 0.78, 0.86) });
                        }
                        _ => {
                            let k = h(0.1, 0.25, 0.88, 1.0);
                            s.pose([(11.0, -45.0), (7.0, -43.0)], k);
                            // One of them cannot resist, and bites it.
                            if w == 1 {
                                s.lean += 0.2 * h(0.5, 0.58, 0.7, 0.8);
                                s.at.0 += side * 3.0 * h(0.5, 0.58, 0.7, 0.8);
                            }
                        }
                    }
                }
            }
            _ => {
                for (w, s) in p.iter_mut().enumerate() {
                    let side = if w == 0 { -1.0 } else { 1.0 };
                    s.way = side;
                    s.at.0 = cx + side * 14.0 + side * (half + 14.0) * f(0.05, 1.0);
                    s.legs = (t * 9.0).sin() * 5.0;
                    s.pose([(6.0, -43.0 + 2.0 * (t * 11.0).sin()), (-5.0, -18.0)], h(0.05, 0.15, 0.9, 1.0));
                }
            }
        }
    } else {
        // The ball: over the net, down before the other, and up to his racket.
        let from = spot(i);
        let side = if who == 0 { 1.0 } else { -1.0 };
        let last = i + 1 >= TENNIS.len() || swing_of(next);
        let to = if last { (cx + side * (half + 14.0), base - 18.0) } else { spot(next) };
        ball = Some(if shot == Cord {
            // Up on the tape, a moment of doubt, and over.
            let net = (cx, base - 17.0);
            let down = (cx + side * 16.0, base - 2.0);
            if q < 0.3 { arc(from, net, 5.0, f(0.0, 0.3)) } else if q < 0.55 { arc(net, net, 6.0, f(0.3, 0.55)) } else if q < 0.8 { arc(net, down, 2.5, f(0.55, 0.8)) } else { arc(down, to, 1.0, f(0.8, 1.0)) }
        } else {
            let volley = TENNIS[next].2 == Overhead || TENNIS[next].2 == Dive;
            let high = match shot {
                Lob => 13.0,
                Drop => 12.0,
                Shot::Spin => 13.0,
                Tweener => 14.0,
                Dive => 13.0,
                Shot::Slice => 5.0,
                Drive => 4.0,
                _ => 0.0,
            };
            if volley && !last {
                arc(from, to, high + 3.0, q)
            } else {
                let land = (to.0 - side * if shot == Drop { 5.0 } else { 15.0 }, base - 2.0);
                let c = 0.7;
                if q < c { arc(from, land, high, q / c) } else { arc(land, to, 3.0, (q - c) / (1.0 - c)) }
            }
        });
    }

    // The net, and who sits high beside it.
    let bend = if shot == Cord { 1.6 * (q * 40.0).sin() * hill(q, 0.28, 0.3, 0.34, 0.6) } else { 0.0 };
    for k in 0..4 {
        g.line(&[(cx - 1.6 + k as f32, base - 14.0), (cx - 1.6 + k as f32 + bend * 0.4, base)], 0.5, FG.a(0.4));
    }
    g.line(&[(cx, base + 2.0), (cx, base - 15.0)], 1.4, hex(0xC9CBD1));
    g.line(&[(cx - 2.6, base - 15.0 + bend), (cx + 2.6, base - 15.0 - bend)], 2.0, hex(0xFFFFFF));

    if matches!(shot, Rest(4) | Rest(9) | Rest(13)) {
        let k = h(0.0, 0.1, 0.92, 1.0);
        for s in &p {
            g.line(&[(s.at.0 - 9.0, base - 9.0), (s.at.0 + 7.0, base - 9.0)], 2.4, hex(0x8A6A44).a(k));
            g.line(&[(s.at.0 - 7.0, base), (s.at.0 - 7.0, base - 9.0)], 1.4, hex(0x8A6A44).a(k));
        }
        if shot != Rest(13) {
            for m in [0.0, 5.0] {
                let slide = 2.0 * h(0.5, 0.56, 0.6, 0.66);
                g.rect(r(p[1].at.0 - 20.0 + m + if m > 0.0 { slide } else { 0.0 }, base - 7.0, 2.6, 7.0), 0.8, hex(0x6FD0E8).a(k));
            }
        }
    }
    let mut fe = Kit::new(LIGHT, hex(0xF4F6FA), hex(0xF4F6FA), hex(0xF4F6FA), hex(0x4A3224), Hair::Long);
    (fe.shin, fe.band, fe.belt) = (LIGHT, Some(hex(0xFFFFFF)), hex(0xC9D0DC));
    let mut na = Kit::new(TAN, hex(0x7ED957), hex(0xF2F5FA), hex(0xF2F5FA), hex(0x2A201C), Hair::Long);
    (na.shin, na.sleeve, na.band, na.belt) = (TAN, TAN, Some(hex(0xFF8A3C)), hex(0xC9D0DC));
    if c0 == 0 {
        na.top = hex(0xF4F6FA);
    } else if c0 == 1 {
        (fe.top, fe.sleeve) = (hex(0x5C8CFF), hex(0x5C8CFF));
    } else {
        (fe.top, fe.sleeve, na.top) = (hex(0x3A3F52), hex(0x3A3F52), hex(0xFF5C93));
    }
    for (w, k) in [(0, &fe), (1, &na)] {
        person(g, &p[w], k);
        // No rackets once they have shaken hands.
        if !matches!(shot, Rest(4) | Rest(9) | Rest(11..=15)) {
            let s = &p[w];
            let hand = s.pt(s.hands[0].0, s.hands[0].1);
            let a = racket[w] + s.turn;
            let (dx, dy) = (s.way * a.cos(), a.sin());
            let c = if w == 0 { hex(0xE04A42) } else { hex(0xFFD23F) };
            g.line(&[hand, (hand.0 + dx * 6.0, hand.1 + dy * 6.0)], 1.5, hex(0xDCE1EA));
            oval(g, (hand.0 + dx * 11.0, hand.1 + dy * 11.0), (5.8, 4.2), dy.atan2(dx), 0.0, c);
            oval(g, (hand.0 + dx * 11.0, hand.1 + dy * 11.0), (4.6, 3.1), dy.atan2(dx), 0.0, hex(0x2A2E38));
            g.line(&[(hand.0 + dx * 7.0, hand.1 + dy * 7.0), (hand.0 + dx * 15.0, hand.1 + dy * 15.0)], 0.5, FG.a(0.6));
            g.line(&[(hand.0 + dx * 11.0 - dy * 3.0, hand.1 + dy * 11.0 + dx * 3.0), (hand.0 + dx * 11.0 + dy * 3.0, hand.1 + dy * 11.0 - dx * 3.0)], 0.5, FG.a(0.6));
        }
    }
    if let Some((x, y)) = ball {
        // A trail, longer the harder it was hit.
        if !rests {
            let long = match shot {
                Overhead | Ace | Serve => 14.0,
                Drive => 9.0,
                _ => 4.0,
            };
            let side = if who == 0 { 1.0 } else { -1.0 };
            g.line(&[(x - side * long, y), (x, y)], 2.0, hex(0xE3F24A).a(0.35));
            burst(g, spot(i), q / 0.16 + 0.01, if matches!(shot, Overhead | Ace) { 1.5 } else { 0.8 }, hex(0xFFFFFF));
        }
        oval(g, (x, base - 0.8), (2.4, 0.7), 0.0, 0.0, hex(0).a(0.35));
        g.circle(x, y, 2.4, hex(0xE3F24A));
    }
    // Dust from the clay, blades from the grass.
    let runner = 1 - (who % 2);
    if !rests && q > 0.5 {
        let z = done(q, 0.6, 1.0);
        for k in 0..6 {
            let x = p[runner].at.0 - p[runner].way * (4.0 + 12.0 * z * rnd(k, 1));
            g.circle(x, base - 1.0 - 8.0 * z * rnd(k, 2), 1.0 + 2.0 * z, floor.mix(hex(0xFFFFFF), 0.3).a(0.55 * (1.0 - z)));
        }
    }
    match shot {
        Rest(7) => {
            // The replay: a line, a mark, a verdict.
            let k = h(0.34, 0.42, 0.92, 1.0);
            g.rect(r(cx - 26.0, b.y + 5.0, 52.0, 26.0), 3.0, hex(0x14202E).a(0.94 * k));
            g.line(&[(cx + 7.0, b.y + 8.0), (cx + 7.0, b.y + 28.0)], 2.4, FG.a(k));
            let z = f(0.44, 0.62);
            let y = b.y + 22.0;
            g.circle(cx - 20.0 + 25.0 * z, y - 11.0 * (1.0 - z), 2.2, hex(0xE3F24A).a(k));
            if z >= 1.0 {
                oval(g, (cx + 5.0, y), (4.6, 2.4), 0.0, 0.0, hex(0xE3F24A).a(0.6 * k));
                burst(g, (cx + 5.0, y), (q - 0.64) / 0.12, 1.3, hex(0x4BE36A));
            }
        }
        Rest(13) => {
            for w in 0..2 {
                let z = (t * 0.9 + 0.4 * w as f32).fract();
                let e = p[w].pt(3.0, -35.0);
                g.circle(e.0, e.1 + 13.0 * z, 0.9, hex(0x9FD8FF).a(1.0 - z));
            }
        }
        Rest(14) => {
            let k = h(0.05, 0.2, 0.9, 1.0);
            halo(g, cx, base - 45.0, 24.0, hex(0xFFD98A).a(0.6 * k));
            cup(g, cx, base - 14.0 - 22.0 * h(0.1, 0.25, 0.88, 1.0), 1.15);
            confetti(g, b, t, k);
        }
        Rest(15) => confetti(g, b, t, 1.0 - smooth(0.4, 0.8, q)),
        _ => {}
    }
    // Sets won so far: grass to one, clay to the other.
    if !matches!(shot, Rest(7) | Rest(11..=15)) && spot(i).1 > base - 40.0 {
        let after = |k: u8| TENNIS.iter().position(|s| s.2 == Rest(k)).is_some_and(|n| i > n);
        dots(g, &format!("{}-{}", (after(2) as u8) + (after(8) as u8), (after(3) as u8) + (after(6) as u8)), cx, b.y + 4.0, 1.2, FG.a(0.7));
    }
}

// Ali is 0, Frazier is 1.
pub const BOXING: &[Beat] = &[
    (2.6, 0, Enter), (2.4, 1, Enter), (2.2, 2, Own(1)), (2.2, 2, Own(2)), (1.4, 2, Own(3)), (2.4, 0, Own(4)), (2.0, 0, Jabs), (2.6, 0, Own(5)), (2.0, 0, Jabs), (1.9, 1, Duck), (2.2, 1, Own(6)), (1.6, 0, Taunt), (1.8, 0, Upper), (1.8, 2, Flurry), (1.4, 2, Own(3)), (3.8, 2, Own(9)),
    (1.4, 2, Own(3)), (1.2, 2, Close), (1.8, 1, Hammer), (1.8, 1, Jabs), (4.2, 1, Own(7)), (2.0, 0, Own(14)), (1.9, 0, Duck), (2.6, 2, Own(12)), (2.0, 1, Upper), (2.0, 0, Flurry), (1.8, 1, Catch), (1.2, 2, Part), (1.8, 0, Own(10)), (4.6, 1, Own(8)), (1.4, 2, Own(3)), (3.4, 2, Own(9)),
    (1.4, 2, Own(3)), (2.4, 0, Own(5)), (1.8, 0, Smash), (4.6, 0, Own(11)), (1.1, 2, Close), (1.8, 1, Jabs), (2.0, 0, Hammer), (2.4, 2, Own(13)), (2.0, 1, Own(6)), (2.0, 0, Own(4)), (1.9, 1, Smash), (1.2, 2, Close), (1.9, 1, Duck), (1.8, 0, Upper), (2.2, 2, Own(12)), (1.8, 1, Jabs), (2.0, 1, Own(14)), (1.8, 0, Smash), (1.2, 2, Close), (2.2, 2, Own(15)), (1.8, 0, Flurry), (1.8, 1, Flurry), (1.6, 2, Own(3)),
    (2.4, 2, Own(16)), (2.8, 2, Own(17)), (3.2, 2, Own(18)), (3.0, 2, Own(19)), (2.6, 2, Leave),
];
fn boxer(w: &mut World, n: u8, who: usize, q: f32) {
    let (t, base, reach, cx, homes, b) = (w.t, w.base, w.reach, w.cx(), w.homes(), w.b);
    let h = |a: f32, b: f32, c: f32, d: f32| hill(q, a, b, c, d);
    let f = |a: f32, b: f32| done(q, a, b);
    let mut fx = std::mem::take(&mut w.fx);
    let (a, o) = w.two(who % 2);
    let dir = a.way;
    let (xa, xo) = (a.at.0, o.at.0);
    let guard = [(8.0, -32.0), (6.0, -29.0)];
    match n {
        1 => {
            // Arms up for the crowd, one after the other.
            a.pose([(6.0, -45.0), (-6.0, -45.0)], h(0.05, 0.15, 0.4, 0.5));
            o.pose([(6.0, -45.0), (-6.0, -45.0)], h(0.5, 0.6, 0.85, 0.95));
        }
        2 => {
            for s in [a, o] {
                let side = s.way;
                s.at.0 += (cx - side * 14.5 - s.at.0) * h(0.02, 0.3, 0.66, 0.98);
                s.pose([(13.0, -27.0), (11.0, -25.0)], h(0.3, 0.42, 0.56, 0.68));
                s.legs = 4.8 + 3.0 * (q * 26.0).sin() * (h(0.02, 0.06, 0.24, 0.3) + h(0.68, 0.72, 0.9, 0.96));
            }
        }
        3 => {
            for s in [a, o] {
                s.pose(guard, h(0.2, 0.5, 0.9, 1.0));
                s.at.1 -= 2.4 * (q * 16.0).sin().abs();
            }
        }
        4 => {
            // The shuffle: feet too quick to count, hands low.
            let k = h(0.06, 0.14, 0.82, 0.94);
            a.legs = 4.8 + (9.0 * (t * 23.0).sin() - 4.8) * k;
            a.at.1 -= 2.5 * (t * 23.0).sin().abs() * k;
            a.pose([(5.0, -14.0), (-7.0, -15.0)], k);
            a.lean -= 0.1 * k;
            o.lean += 0.12 * k * (t * 7.0).sin();
            o.pose(guard, k);
        }
        5 => {
            // Around him, light as anything, with a jab from every side.
            let v = f(0.02, 0.98);
            let c = xo;
            // Closer while he is at it, and past him in a hop.
            let far = (xa - c).abs();
            let round = 27.0f32.min(far) + (far - 27.0).max(0.0) * (2.0 * v - 1.0).powi(4);
            a.at.0 = c + (xa - c).signum() * round * (v * TAU).cos();
            a.way = if a.at.0 < c { 1.0 } else { -1.0 };
            o.way = -a.way;
            a.at.1 -= 3.5 * (t * 9.0).sin().abs() - 4.0 * (v * TAU).sin();
            a.legs = 5.0 + 4.0 * (t * 18.0).sin();
            for k in 0..4 {
                let c = 0.2 + 0.2 * k as f32;
                let e = h(c - 0.05, c, c + 0.02, c + 0.07);
                a.pose([(17.0, -34.0), (4.0, -26.0)], e);
                o.lean -= 0.22 * e;
                fx.push(Fx::Burst((o.at.0 - a.way * 5.0, base - 36.0), (q - c) / 0.08, 0.8));
            }
            o.pose(guard, h(0.1, 0.2, 0.85, 0.95));
        }
        6 => {
            // In close, to the ribs, left and right.
            a.go(q * 2.2, 0.0, 0.5, xo - dir * (reach - 6.0));
            let k = h(0.2, 0.26, 0.84, 0.94);
            let s = (q * 5.0).fract();
            let hit = (s * PI).sin();
            a.lean += 0.34 * k;
            a.at.1 += 4.0 * k;
            a.pose(if (q * 5.0) as i32 % 2 == 0 { [(15.0, -21.0), (4.0, -24.0)] } else { [(5.0, -25.0), (15.0, -20.0)] }, k * hit);
            o.pose([(6.0, -23.0), (5.0, -20.0)], k);
            o.lean += 0.12 * k * hit;
            o.at.0 += dir * 5.0 * smooth(0.3, 0.9, q);
            fx.push(Fx::Burst((o.at.0 - dir * 5.0, base - 21.0), if k > 0.8 { (s - 0.4) / 0.5 } else { 0.0 }, 0.9));
        }
        7 => {
            // On the ropes: he leans back, covers up, and lets the other tire himself out.
            let rope = if dir > 0.0 { b.x + b.w - 17.0 } else { b.x + 17.0 };
            let come = smooth(0.0, 0.16, q);
            o.at.0 += (rope - xo) * come;
            a.at.0 += (rope - dir * reach - xa) * come;
            let k = h(0.12, 0.2, 0.72, 0.78);
            o.lean -= (0.36 + 0.06 * (t * 12.0).sin()) * k;
            o.pose([(7.0, -37.0), (5.0, -35.0)], k);
            trade(a, o, t * 0.8, 0.0, &mut Vec::new());
            let s = (q * 16.0).fract();
            // Slower and slower.
            let tired = smooth(0.4, 0.75, q);
            a.pose(if (q * 16.0) as i32 % 2 == 0 { [(16.0, -31.0 + 9.0 * tired), (4.0, -24.0)] } else { [(5.0, -26.0), (16.0, -26.0 + 7.0 * tired)] }, k * (s * PI).sin() * (1.0 - 0.45 * tired));
            a.lean += (0.16 + 0.2 * tired) * k;
            if k > 0.8 && tired < 0.8 {
                fx.push(Fx::Burst((o.at.0 - dir * 8.0, base - 32.0 + 8.0 * rnd((q * 16.0) as i32, 1)), (s - 0.4) / 0.5, 0.8));
            }
            // And then he comes off them.
            let z = h(0.8, 0.85, 0.9, 0.97);
            o.pose([(18.0, -34.0), (4.0, -25.0)], z);
            o.lean += 0.3 * z;
            a.lean -= 0.4 * h(0.84, 0.87, 0.92, 1.0);
            a.at.0 -= dir * 16.0 * smooth(0.84, 0.96, q);
            fx.push(Fx::Burst((rope - dir * (reach - 2.0), base - 34.0), (q - 0.84) / 0.08, 1.9));
        }
        8 | 11 => {
            // A knock-down. The count goes on, and he gets up.
            a.go(q * 4.6, 0.0, 0.6, xo - dir * reach);
            a.pose([(-9.0, -26.0), (6.0, -28.0)], h(0.06, 0.12, 0.14, 0.17));
            a.pose([(17.0, if n == 8 { -35.0 } else { -31.0 }), (3.0, -26.0)], h(0.15, 0.18, 0.24, 0.32));
            a.lean += 0.3 * h(0.15, 0.18, 0.24, 0.32);
            let down = smooth(0.18, 0.3, q);
            let up = smooth(0.76, 0.9, q);
            o.turn = -1.5 * down * (1.0 - up);
            o.at.1 += 17.0 * down * (1.0 - up);
            o.at.0 += dir * 9.0 * down * (1.0 - up);
            o.pose([(8.0, -28.0), (-10.0, -30.0)], down * (1.0 - up));
            // He lifts his head once, twice.
            o.lean += 0.35 * h(0.46, 0.52, 0.56, 0.62) + 0.45 * h(0.64, 0.7, 0.76, 0.86);
            a.at.0 += (if dir > 0.0 { homes[0] } else { homes[1] } - a.at.0) * smooth(0.34, 0.5, q);
            a.pose([(4.0, -44.0), (-5.0, -18.0)], if n == 11 { h(0.5, 0.56, 0.66, 0.74) } else { 0.0 });
            fx.push(Fx::Burst((xo - dir * 5.0, base - 35.0), (q - 0.18) / 0.07, 2.6));
            fx.push(Fx::Ring((xo - dir * 5.0, base - 35.0), (q - 0.18) / 0.14));
            fx.push(Fx::Dust(xo + dir * 20.0, (q - 0.29) / 0.16));
        }
        9 => {
            // A minute in the corner: stool, water, towel.
            for s in [a, o] {
                let side = s.way;
                let i = if side > 0.0 { 0 } else { 1 };
                let k = h(0.14, 0.24, 0.8, 0.92);
                s.at.0 += (homes[i] - side * 3.0 - s.at.0) * smooth(0.0, 0.16, q);
                s.way = side;
                s.at.1 += 7.0 * k;
                s.kick = 0.35 * k;
                s.pose([(5.0, -15.0), (-6.0, -16.0)], k);
                s.lean -= 0.12 * k + 0.05 * k * (t * 6.0 + i as f32).sin();
            }
        }
        10 => {
            // He talks, and the other shakes his head.
            a.pose([(11.0 + (t * 12.0).sin(), -34.0), (-5.0, -18.0)], h(0.08, 0.2, 0.8, 0.95));
            a.lean += 0.18 * h(0.08, 0.2, 0.8, 0.95);
            o.lean += 0.1 * (t * 15.0).sin() * h(0.3, 0.4, 0.8, 0.95);
        }
        12 => {
            // They hold on to each other until someone parts them.
            let c = (xa + xo) * 0.5;
            let k = h(0.02, 0.16, 0.6, 0.72);
            for s in [a, o] {
                let side = s.way;
                s.at.0 += (c - side * 8.0 - s.at.0) * k - side * 11.0 * smooth(0.66, 0.86, q);
                s.pose([(12.0, -29.0), (11.0, -23.0)], k);
                s.lean += (0.2 + 0.05 * (t * 5.0).sin()) * k;
            }
        }
        13 => {
            // Neither can lift his arms any more, for a moment.
            for (s, d) in [(a, 0.0), (o, 1.4)] {
                let k = h(0.05, 0.2, 0.8, 0.98);
                s.at.0 += 5.0 * (t * 2.6 + d).sin() * k;
                s.lean += (0.2 + 0.14 * (t * 2.6 + d).sin()) * k;
                s.pose([(6.0, -17.0), (3.0, -16.0)], k);
            }
        }
        14 => {
            // Eyes shut, chin out, three swings miss him.
            a.pose([(5.0, -15.0), (-6.0, -15.0)], h(0.05, 0.15, 0.85, 0.95));
            for k in 0..3 {
                let c = 0.24 + 0.24 * k as f32;
                let e = h(c - 0.08, c, c + 0.03, c + 0.12);
                a.lean += [-0.5, 0.55, -0.55][k] * e;
                a.at.1 += 3.0 * e;
                o.pose(if k % 2 == 0 { [(18.0, -36.0), (3.0, -26.0)] } else { [(4.0, -27.0), (18.0, -34.0)] }, e);
                o.lean += 0.22 * e;
                fx.push(Fx::Slash((xo - o.way * 2.0, base - 39.0), (xo + o.way * 24.0, base - 36.0), (q - c + 0.06) / 0.14));
            }
        }
        15 => {
            // Both at the very same time.
            let c = (xa + xo) * 0.5;
            for s in [a, o] {
                let side = s.way;
                s.at.0 += (c - side * 11.0 - s.at.0) * h(0.1, 0.3, 0.44, 0.7);
                s.pose([(-8.0, -28.0), (5.0, -26.0)], h(0.08, 0.22, 0.3, 0.34));
                s.pose([(19.0, -35.0), (0.0, -24.0)], h(0.32, 0.36, 0.48, 0.62));
                let hurt = h(0.36, 0.4, 0.56, 0.9);
                s.lean -= 0.38 * hurt;
                s.at.0 -= side * 15.0 * smooth(0.42, 0.7, q);
                s.legs += 3.0 * hurt * (t * 13.0).sin();
            }
            fx.push(Fx::Burst((c - 6.0, base - 36.0), (q - 0.36) / 0.16, 2.0));
            fx.push(Fx::Burst((c + 6.0, base - 36.0), (q - 0.36) / 0.16, 2.0));
            fx.push(Fx::Ring((c, base - 34.0), (q - 0.36) / 0.4));
        }
        16 => {
            for s in [a, o] {
                let side = s.way;
                s.go(q * 2.4, 0.0, 1.2, cx - side * 7.5);
                let k = h(0.5, 0.62, 0.88, 1.0);
                s.pose([(12.0, -30.0), (10.0, -23.0)], k);
                s.lean += 0.08 * k;
            }
        }
        17 | 18 => {
            // Both arms go up: nobody lost.
            for s in [a, o] {
                s.at.0 += (cx - s.way * 14.0 - s.at.0) * if n == 17 { smooth(0.0, 0.25, q) } else { 1.0 };
                let k = if n == 17 { smooth(0.15, 0.35, q) } else { 1.0 - smooth(0.85, 1.0, q) };
                s.pose([(8.0, -47.0), (-6.0, -18.0)], k);
                s.at.1 -= 3.0 * (t * 7.0).sin().abs() * if n == 18 { h(0.1, 0.2, 0.8, 0.9) } else { 0.0 };
            }
        }
        _ => {
            // One belt, held by both.
            for s in [a, o] {
                let side = s.way;
                s.go(q * 3.0, 0.0, 0.6, cx - side * 15.0);
                s.pose([(12.0, -24.0), (8.0, -21.0)], h(0.14, 0.26, 0.42, 0.5));
                s.pose([(12.0, -41.0), (9.0, -38.0)], h(0.42, 0.52, 0.86, 0.98));
            }
        }
    }
    let _ = xa;
    w.fx = fx;
}

/// Ali against Frazier.
pub fn boxing(g: &Gfx, b: R, t: f32) {
    let s = play(b, now(t, BOXING), t, 24.0, None, false, BOXING, boxer);
    let (w, q) = (&s.w, s.q);
    let base = w.base;
    let cx = b.cx();
    let n = if let Own(n) = s.m { n } else { 0 };
    crowd(g, b, t, b.y + 14.0, if matches!(n, 1 | 8 | 11 | 15..=19) { 1.0 } else { 0.2 });
    // Lamps over the ring.
    for i in 0..3 {
        let x = b.x + b.w * (0.25 + 0.25 * i as f32);
        g.fill_poly(&[(x - 7.0, b.y + 2.0), (x + 7.0, b.y + 2.0), (x + 27.0, base), (x - 27.0, base)], hex(0xFFF2C0).a(0.05));
    }
    g.rect(r(b.x + 3.0, base - 1.0, b.w - 6.0, 8.0), 1.0, hex(0xB9C4D6));
    g.rect(r(b.x + 3.0, base + 4.0, b.w - 6.0, 5.0), 1.0, hex(0x2A4FA0));
    let lean = |y: f32| {
        // The ropes give where someone leans on them.
        let k = s.own(7).map_or(0.0, |q| hill(q, 0.12, 0.2, 0.74, 0.8)) * 4.0;
        k * (1.0 - ((y - base + 26.0) / 14.0).abs())
    };
    let rope = |front: bool| {
        for (i, c) in [hex(0xE8474A), hex(0xF4F6FA), hex(0x4A7AE8)].into_iter().enumerate() {
            let y = base - 32.0 + 9.0 * i as f32 + if front { 3.0 } else { 0.0 };
            if front {
                continue;
            }
            g.line(&[(b.x + 6.0, y), (cx, y + 1.0 + (t * 3.0 + i as f32).sin() * 0.3), (b.x + b.w - 6.0, y)], 1.1, c.a(0.5));
        }
    };
    rope(false);
    for (x, c) in [(b.x + 6.0, hex(0xE8474A)), (b.x + b.w - 6.0, hex(0x4A7AE8))] {
        g.line(&[(x, base), (x, base - 35.0)], 3.0, hex(0x8A93A6));
        g.rect(r(x - 2.6, base - 34.0, 5.2, 22.0 + lean(base - 26.0)), 1.6, c);
    }

    let mut al = Kit::new(BROWN, BROWN, hex(0xF6F8FC), hex(0xF6F8FC), hex(0x2A201C), Hair::Round);
    (al.shin, al.belt, al.hand) = (BROWN, hex(0x2A2E38), (hex(0xE0322E), 3.7));
    let mut fr = Kit::new(hex(0x7E4C30), hex(0x7E4C30), hex(0x2C9A54), hex(0xF6F8FC), hex(0x221A18), Hair::Round);
    (fr.shin, fr.belt, fr.beard, fr.hand) = (fr.skin, hex(0xF2C14A), true, (hex(0xB9382C), 3.7));
    if n == 9 {
        // Someone with a sponge and a bucket on each side.
        let k = hill(q, 0.18, 0.28, 0.74, 0.84);
        for p in &w.s {
            let (m, c) = if p.at.0 < cx { (-1.0, hex(0xE8474A)) } else { (1.0, hex(0x4A7AE8)) };
            g.line(&[(p.at.0 - 6.0, base - 9.0), (p.at.0 + 6.0, base - 9.0)], 2.2, hex(0x8A6A44).a(k));
            g.line(&[(p.at.0 - m * 1.0, base), (p.at.0 - m * 1.0, base - 9.0)], 1.6, hex(0x8A6A44).a(k));
            let x = p.at.0 - m * 21.0;
            let mut helper = Stance { fade: k, ..Stance::new(x, base, m, 0.12, [(14.0, -29.0 + 2.5 * (t * 7.0).sin()), (3.0, -18.0)], 4.0) };
            // First the sponge, then a flapping towel.
            let towel = smooth(0.48, 0.54, q);
            helper.hands[0].0 -= 2.0 * towel;
            let mut kit = Kit::new(LIGHT, hex(0xF4F6FA), hex(0x3A3F52), hex(0x4A5068), hex(0x8A8F9C), Hair::Short);
            kit.belt = c;
            person(g, &helper, &kit);
            let h = helper.pt(helper.hands[0].0, helper.hands[0].1);
            if towel < 0.5 {
                g.circle(h.0 + m * 2.0, h.1 - 1.0, 2.6, hex(0xF2D23C).a(k));
                for i in 0..4 {
                    let f = (t * 1.6 + spread(i)).fract();
                    g.circle(h.0 + m * 3.0 + 2.0 * (rnd(i, 1) - 0.5), h.1 + 15.0 * f, 0.9, hex(0x9FD8FF).a(k * (1.0 - f)));
                }
            } else {
                let v = (t * 15.0).sin() * 6.0;
                g.fill_poly(&[h, (h.0 + m * 9.0, h.1 - 3.0 + v), (h.0 + m * 9.0, h.1 + 7.0 + v), (h.0, h.1 + 9.0)], hex(0xF4F6FA).a(k));
            }
        }
    }
    person(g, &w.s[1], &fr);
    person(g, &w.s[0], &al);
    effects(g, w, hex(0xFFF2C0));

    // The man in the middle.
    let striped = |x: f32, way: f32, hands: [P; 2], k: f32| {
        let s = Stance { fade: k, ..Stance::new(x, base, way, 0.06, hands, 4.2) };
        let mut kit = Kit::new(LIGHT, hex(0xDDE6F2), hex(0x2F3344), hex(0x4A5068), hex(0x6A5040), Hair::Short);
        kit.belt = hex(0x14161C);
        person(g, &s, &kit);
        g.fill_poly(&[s.pt(1.0, -29.0), s.pt(4.0, -30.0), s.pt(4.0, -27.6)], hex(0x14161C).a(k));
    };
    match s.m {
        Own(3) => {
            // The bell.
            let (x, y) = (cx, b.y + 9.0);
            let k = hill(q, 0.0, 0.08, 0.7, 0.9);
            let swing = 0.5 * (q * 22.0).sin() * (1.0 - q);
            let at = |u: f32, v: f32| (x + u * swing.cos() - v * swing.sin(), y + u * swing.sin() + v * swing.cos());
            let gold = hex(0xF2C14A).a(k);
            g.fill_poly(&[at(-2.6, -5.0), at(2.6, -5.0), at(4.2, 2.0), at(7.0, 5.6), at(-7.0, 5.6), at(-4.2, 2.0)], gold);
            let c = at(0.0, 7.4);
            g.circle(c.0, c.1, 1.9, gold);
            for i in 0..2 {
                let f = (q * 3.0 + 0.5 * i as f32).fract();
                g.ring(x, y, 9.0 + 15.0 * f, 1.0, hex(0xFFE9A0).a(0.7 * k * (1.0 - f)));
            }
        }
        Own(8) | Own(11) => {
            // One, two, three... up to eight.
            let k = hill(q, 0.32, 0.38, 0.78, 0.86);
            let c = (done(q, 0.38, 0.78) * 8.0).min(7.99);
            let down = &w.s[1 - s.who];
            let v = (c.fract() * PI).sin();
            striped(cx, if down.at.0 > cx { 1.0 } else { -1.0 }, [(12.0, -40.0 + 18.0 * v), (-5.0, -18.0)], k);
            if k > 0.2 {
                dots(g, &format!("{}", c as i32 + 1), cx, b.y + 4.0, 2.0, hex(0xFFD23F).a(k));
            }
            for i in 0..4 {
                let a = t * 5.0 + i as f32 * TAU / 4.0;
                let h = down.pt(0.0, -45.0);
                g.circle(h.0 + a.cos() * 7.0, h.1 + a.sin() * 3.0, 1.3, hex(0xFFD23F).a(hill(q, 0.28, 0.34, 0.6, 0.72)));
            }
        }
        Own(12) => {
            let k = hill(q, 0.42, 0.52, 0.84, 0.95);
            striped((w.s[0].at.0 + w.s[1].at.0) * 0.5, 1.0, [(12.0, -28.0), (-12.0, -28.0)], k);
        }
        Own(10) => {
            // Words, words, words.
            let k = hill(q, 0.1, 0.2, 0.8, 0.95);
            let h = w.s[s.who].pt(12.0, -44.0);
            g.rect(r(h.0 - 8.0, h.1 - 7.0, 20.0, 9.0), 4.0, FG.a(0.9 * k));
            for i in 0..3 {
                let up = (t * 9.0 - i as f32 * 0.8).sin().max(0.0) * 1.6;
                g.circle(h.0 - 3.0 + 5.0 * i as f32, h.1 - 2.4 - up, 1.2, hex(0x2A2E38).a(k));
            }
        }
        Own(13) | Own(7) | Own(16) => {
            for i in 0..8 {
                let f = (t * 1.5 + spread(i)).fract();
                let p = &w.s[i as usize % 2];
                let h = p.pt(3.0, -37.0);
                g.circle(h.0 + p.way * 6.0 * f, h.1 + 24.0 * f, 1.0, hex(0x9FD8FF).a(0.85 * (1.0 - f)));
            }
        }
        Own(15) => {
            for i in 0..12 {
                let f = done(q, 0.36, 0.8);
                let a = i as f32 * 0.52;
                if f > 0.0 && f < 1.0 {
                    g.circle(cx + a.cos() * 40.0 * f, base - 36.0 + a.sin() * 22.0 * f + 20.0 * f * f, 1.1, hex(0x9FD8FF).a(1.0 - f));
                }
            }
        }
        Own(17) | Own(18) => {
            let k = if s.own(17).is_some() { smooth(0.05, 0.25, q) } else { 1.0 - smooth(0.85, 1.0, q) };
            striped(cx, 1.0, [(9.0, -45.0), (-9.0, -45.0)], k);
            confetti(g, b, t, if s.own(17).is_some() { smooth(0.4, 0.8, q) } else { 1.0 });
        }
        Own(19) => {
            let up = hill(q, 0.42, 0.52, 0.86, 0.98);
            let y = base - 25.0 - 17.0 * up;
            let k = hill(q, 0.14, 0.24, 0.9, 1.0);
            halo(g, cx, y, 24.0, hex(0xFFD98A).a(0.5 * k));
            g.line(&[(cx - 13.0, y + 1.0), (cx, y + 2.6), (cx + 13.0, y + 1.0)], 4.4, hex(0x7A2A2A).a(k));
            g.circle(cx, y + 2.0, 5.4, hex(0xF2C14A).a(k));
            g.circle(cx, y + 2.0, 3.0, hex(0xFFE9A0).a(k));
            for m in [-8.5, 8.5] {
                g.circle(cx + m, y + 1.6, 2.4, hex(0xF2C14A).a(k));
            }
            confetti(g, b, t, 1.0 - smooth(0.6, 1.0, q));
        }
        Leave => confetti(g, b, t, 0.0),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The user's rule: at least two minutes, and always something new, never one thing drawn out.
    #[test]
    fn every_rivalry_is_long_and_full() {
        for (name, l) in [("curses", tales::CURSES), ("ninjas", tales::NINJAS), ("sabers", tales::SABERS), ("football", FOOTBALL), ("boxing", BOXING)] {
            let long = length(l);
            println!("{name}: {} moves, {long:.1} s", l.len());
            assert!((125.0..=165.0).contains(&long), "{name} lasts {long}");
            assert!(l.len() >= 48, "{name} has {} moves", l.len());
            assert!(l.iter().all(|b| b.0 <= 5.5), "{name} drags");
            // The same move never twice in a row, apart from throw-ins.
            assert!(l.windows(2).filter(|w| w[0].2 == w[1].2 && w[0].1 == w[1].1).count() <= 1, "{name} repeats itself");
        }
        let long: f32 = TENNIS.iter().map(|s| s.0).sum();
        println!("tennis: {} strokes, {long:.1} s", TENNIS.len());
        assert!((110.0..=165.0).contains(&long) && TENNIS.len() >= 60, "tennis lasts {long}");
        assert!(RACE.windows(2).all(|w| w[1] - w[0] <= 5.1) && RACE.len() >= 40);
    }

    /// Nobody jumps from one place to another between two pictures, unless he means to.
    #[test]
    fn nobody_jumps() {
        let b = r(0.0, 0.0, 140.0, 66.0);
        let mut all = 0;
        for (name, l, reach, own) in [
            ("curses", tales::CURSES, 26.0, tales::curse as fn(&mut World, u8, usize, f32)),
            ("ninjas", tales::NINJAS, 25.0, tales::ninja),
            ("sabers", tales::SABERS, 33.0, tales::saber),
            ("football", FOOTBALL, 25.0, footy),
            ("boxing", BOXING, 24.0, boxer),
        ] {
            let at = |p: f32| play(b, p, p, reach, None, false, l, own);
            let mut bad = vec![];
            let mut p = 0.0;
            while p < length(l) - 0.02 {
                let (a, z) = (at(p), at(p + 0.01));
                for i in 0..2 {
                    let (u, v) = (&a.w.s[i], &z.w.s[i]);
                    let gone = |s: &Stance| s.at.1 < 0.0 || s.thin.abs() < 0.2 || !(-9.0..149.0).contains(&s.at.0);
                    let d = (u.at.0 - v.at.0).abs();
                    assert!(v.at.0.is_finite() && v.at.1.is_finite(), "{name} {p}");
                    if d > 8.0 && !gone(u) && !gone(v) {
                        bad.push(format!("{p:.2} {:?} who {i} by {d:.0}", z.m));
                    }
                }
                p += 0.01;
            }
            println!("{name}: {bad:?}");
            all += bad.len();
        }
        assert_eq!(all, 0);
    }

    /// Processor time for one picture of each story, all the way through.
    #[test]
    #[ignore = "timing"]
    fn live_cost_of_each_story() {
        use crate::gfx::{Frame, Gfx};
        let mut g = Gfx::new(None, 160, 70, 1.0).unwrap();
        let b = r(10.0, 0.0, 132.0, 66.0);
        type Draw = fn(&Gfx, R, f32);
        let all: [(&str, Draw); 9] = [("race car", everyday::race), ("duel", legends::duel), ("curses", tales::curses), ("ninjas", tales::ninjas), ("sabers", tales::sabers), ("football", football), ("racers", racers), ("tennis", tennis), ("boxing", boxing)];
        for (name, draw) in all {
            let (mut sum, mut worst, mut at) = (0.0f32, 0.0f32, 0.0);
            for i in 0..720 {
                let t = i as f32 * 0.2;
                g.begin(Frame::Whole).unwrap();
                let was = std::time::Instant::now();
                draw(&g, b, t);
                let ms = was.elapsed().as_secs_f32() * 1000.0;
                g.end(false);
                sum += ms;
                if ms > worst {
                    (worst, at) = (ms, t);
                }
            }
            println!("{name}: {:.3} ms a picture, at worst {worst:.2} at {at:.0} s", sum / 720.0);
            assert!(sum / 720.0 < 4.0);
        }
    }
}
