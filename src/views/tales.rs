//! Three rivalries from comics and films. Each is a script of short moves; what the library of moves lacks is told here.

use super::festive::oval;
use super::legends::*;
use super::rivals::{M::*, *};
use super::season::{edge, halo, rnd, spread};
use super::*;
use crate::anim::smooth;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const FLASH: Col = hex(0xFFF2C0);

fn past(s: &Moment, l: &[Beat], n: u8) -> bool {
    l.iter().position(|b| b.2 == Own(n)).is_some_and(|k| s.i > k)
}
/// Where in the story the clock stands.
fn now(t: f32, l: &[Beat]) -> f32 {
    (t % ROUND) * length(l) / ROUND
}
/// A soft ball of light.
fn orb(g: &Gfx, (x, y): P, rad: f32, c: Col) {
    if rad > 0.1 {
        halo(g, x, y, rad * 2.6, c.a(0.75));
        g.circle(x, y, rad, c);
        g.circle(x, y, rad * 0.55, c.mix(hex(0xFFFFFF), 0.8));
    }
}

// Sukuna is 0, Gojo is 1.
pub const CURSES: &[Beat] = &[
    (2.6, 0, Enter), (2.6, 1, Enter), (2.4, 1, Own(1)), (1.6, 0, Taunt), (2.6, 0, Own(2)), (1.4, 0, Flip), (3.0, 0, Own(3)), (1.2, 2, Close),
    (2.0, 1, Behind), (2.0, 1, Jabs), (1.9, 1, Duck), (1.9, 0, Spin), (2.2, 1, Catch), (2.4, 0, Own(4)), (1.8, 1, Fly), (1.7, 1, Kick), (1.2, 2, Part),
    (3.2, 1, Own(5)), (1.8, 1, Upper), (2.0, 1, Slam), (1.8, 0, Kick), (2.4, 0, Own(16)), (1.2, 2, Part), (3.2, 1, Own(6)), (2.0, 0, Own(21)), (3.4, 0, Own(15)),
    (3.6, 0, Own(7)), (1.1, 2, Close), (1.8, 0, Flurry), (1.9, 0, Throw), (1.7, 1, Sweep), (1.8, 0, Head), (1.9, 0, Behind), (1.2, 2, Part),
    (2.0, 2, Own(8)), (2.6, 2, Own(9)), (3.0, 1, Own(10)), (1.8, 1, Flurry), (3.0, 0, Own(11)), (2.0, 0, Pass), (2.2, 1, Air), (2.2, 2, Own(12)), (1.2, 2, Part),
    (2.4, 0, Own(13)), (3.4, 1, Own(14)), (2.1, 0, Smash), (1.8, 0, Slam), (1.2, 2, Part), (2.4, 1, Own(17)), (1.8, 1, Slide), (2.2, 0, Hammer), (1.8, 1, Spin), (1.5, 1, Flip), (1.2, 2, Part),
    (3.6, 1, Own(18)), (2.6, 1, Own(19)), (3.2, 2, Own(20)), (2.4, 0, Own(23)), (2.6, 0, Leave), (1.8, 1, Own(24)),
];
pub fn curse(w: &mut World, n: u8, who: usize, q: f32) {
    let (t, base, reach, homes) = (w.t, w.base, w.reach, w.homes());
    let h = |a: f32, b: f32, c: f32, d: f32| hill(q, a, b, c, d);
    let mut fx = std::mem::take(&mut w.fx);
    let (a, o) = w.two(who % 2);
    let dir = a.way;
    let (xa, xo) = (a.at.0, o.at.0);
    let jab = (t * 25.0).sin();
    let sign = [(6.0, -29.0), (5.0, -26.0)];
    match n {
        1 => a.pose([(3.5, -38.5), (-4.5, -15.0)], h(0.15, 0.35, 0.65, 0.85)),
        2 => {
            // Every fist stops a hand's breadth away.
            a.go(q * 2.6, 0.0, 0.55, xo - dir * (reach + 5.0));
            let k = h(0.2, 0.28, 0.84, 0.94);
            a.pose([(13.0 + 4.0 * jab, -29.0 + 3.0 * jab), (13.0 - 4.0 * jab, -25.0)], k);
            a.lean += 0.18 * k;
            o.pose([(3.0, -15.5), (-4.0, -15.5)], 1.0);
        }
        3 => {
            let s = (q * 5.0).fract();
            a.pose([(14.0 - 10.0 * s, -36.0 + 20.0 * s), (3.0, -22.0)], h(0.02, 0.1, 0.9, 1.0));
            o.pose([(11.0, -28.0), (-4.0, -15.5)], h(0.05, 0.15, 0.85, 0.95));
        }
        4 => {
            let k = h(0.05, 0.2, 0.7, 0.9);
            a.lean += 0.75 * k;
            a.at.1 += 5.0 * k;
            a.pose([(1.0, -6.0), (-6.0, -20.0)], k);
            o.at.1 -= (done(q, 0.42, 0.8) * PI).sin() * 10.0;
            o.kick = 0.4 * h(0.45, 0.55, 0.65, 0.78);
            fx.push(Fx::Dust(xo, (q - 0.45) / 0.4));
        }
        5 => {
            a.pose([(13.0, -30.0), (-5.0, -20.0)], h(0.05, 0.2, 0.85, 0.98));
            let f = smooth(0.3, 0.85, q);
            o.at.0 += (xa + dir * (reach + 3.0) - xo) * f;
            let k = h(0.28, 0.4, 0.8, 0.95);
            o.lean += 0.5 * k;
            o.legs += 5.0 * k;
            o.pose([(-9.0, -34.0), (-10.0, -28.0)], k);
        }
        6 => {
            a.pose([(14.0, -28.0), (-5.0, -20.0)], h(0.05, 0.2, 0.6, 0.75));
            a.lean -= 0.25 * h(0.44, 0.47, 0.52, 0.7);
            let f = done(q, 0.5, 0.62);
            if q < 0.74 {
                o.at.0 += dir * 75.0 * f;
                o.turn = -9.0 * f;
                o.at.1 -= 7.0 * (f * PI).sin();
            } else {
                o.at.0 = homes[1 - (who % 2)] + dir * 60.0 * (1.0 - smooth(0.74, 0.98, q));
                o.legs = (t * 11.0).sin() * 5.0;
            }
            fx.push(Fx::Burst((xo, base - 26.0), (q - 0.5) / 0.12, 2.4));
            fx.push(Fx::Ring((xo, base - 26.0), (q - 0.5) / 0.25));
        }
        7 => {
            let k = h(0.05, 0.2, 0.55, 0.66);
            a.pose([(14.0, -28.0), (-3.0 - 5.0 * smooth(0.25, 0.5, q), -28.0)], k);
            a.legs += 4.0 * k;
            o.thin = 1.0 - h(0.56, 0.6, 0.84, 0.92);
            fx.push(Fx::Blink((xo, base), h(0.54, 0.59, 0.62, 0.7).max(h(0.82, 0.87, 0.9, 0.98))));
            fx.push(Fx::Burst((xo, base - 20.0), (q - 0.66) / 0.14, 3.0));
        }
        8 | 9 => {
            for s in [a, o] {
                s.pose(sign, if n == 8 { smooth(0.1, 0.35, q) } else { 1.0 - smooth(0.8, 1.0, q) });
            }
        }
        10 => {
            // Too much of everything at once: he cannot move.
            a.pose(sign, h(0.0, 0.1, 0.85, 1.0));
            let k = h(0.1, 0.2, 0.85, 0.95);
            o.pose([(4.0, -39.0), (-4.0, -39.0)], k);
            o.lean -= 0.15 * k;
            o.at.0 += (t * 51.0).sin() * 0.7 * k;
        }
        11 => {
            a.pose([(9.0, -36.0), (-9.0, -36.0)], h(0.05, 0.15, 0.85, 1.0));
            let k = h(0.08, 0.18, 0.85, 0.95);
            o.pose([(8.0, -36.0), (6.0, -32.0)], k);
            o.lean += 0.2 * k;
            o.at.0 += (q * 16.0).sin() * 5.0 * k;
        }
        12 => {
            for s in [a, o] {
                let k = h(0.2, 0.3, 0.6, 0.9);
                s.lean -= 0.35 * k;
                s.at.0 -= s.way * 6.0 * smooth(0.2, 0.4, q);
                s.pose([(9.0, -33.0), (-7.0, -28.0)], k);
            }
        }
        13 => {
            a.pose([(9.0, -40.0), (-9.0, -40.0)], h(0.1, 0.35, 0.8, 0.95));
            o.lean -= 0.1 * h(0.3, 0.5, 0.8, 0.95);
        }
        14 => {
            for i in 0..3 {
                let c = 0.12 + 0.28 * i as f32;
                a.pose([(16.0, -28.0), (-4.0, -20.0)], h(c - 0.08, c, c + 0.04, c + 0.12));
            }
            // The first one hurts, the second less, the third not at all.
            o.lean -= 0.4 * h(0.24, 0.27, 0.32, 0.4) + 0.15 * h(0.52, 0.55, 0.58, 0.64);
            o.pose([(12.0, -28.0), (-4.0, -18.0)], h(0.72, 0.78, 0.88, 0.97));
        }
        15 => {
            a.pose([(7.0, -43.0), (5.0, -26.0)], h(0.05, 0.18, 0.4, 0.55));
            let k = h(0.5, 0.58, 0.82, 0.92);
            o.at.0 -= dir * 14.0 * h(0.46, 0.58, 0.85, 1.0);
            o.pose([(6.0, -42.0), (-4.0, -40.0)], k);
            o.lean += 0.3 * k;
        }
        16 | 17 => {
            a.go(q * 2.4, 0.1, 0.75, xo - dir * reach);
            a.pose([(-10.0, -26.0), (6.0, -24.0)], h(0.1, 0.25, 0.36, 0.42));
            a.pose([(18.0, -27.0), (-6.0, -20.0)], h(0.4, 0.44, 0.62, 0.8));
            a.lean += 0.3 * h(0.4, 0.44, 0.62, 0.8);
            let f = done(q, 0.54, 0.8);
            o.at.0 = (xo + dir * 30.0 * f).clamp((homes[0] - 9.0).min(xo), (homes[1] + 9.0).max(xo));
            o.at.1 -= (f * PI).sin() * 7.0;
            o.turn = -TAU * f;
            fx.push(Fx::Dust(o.at.0, (q - 0.8) / 0.2));
        }
        18 => {
            let k = h(0.02, 0.12, 0.9, 1.0);
            let f = smooth(0.4, 0.62, q);
            a.pose([mid((13.0, -36.0), (13.0, -28.0), f), mid((-12.0, -36.0), (10.0, -26.0), f)], k);
            a.legs += 3.0 * k;
            o.pose([(9.0, -33.0), (7.0, -28.0)], h(0.5, 0.7, 0.95, 1.0));
        }
        19 => {
            a.pose([(16.0, -28.0), (-6.0, -20.0)], h(0.0, 0.08, 0.6, 0.85));
            a.lean -= 0.2 * h(0.05, 0.1, 0.3, 0.6);
            let k = h(0.0, 0.1, 0.75, 1.0);
            o.pose([(9.0, -34.0), (8.0, -28.0)], k);
            o.at.0 += dir * 9.0 * smooth(0.14, 0.5, q);
            o.at.0 += (t * 50.0).sin() * 0.8 * k;
        }
        20 => {
            for (s, d) in [(a, 0.0), (o, 0.6)] {
                let k = h(0.0, 0.15, 0.7, 0.95);
                s.lean += k * (0.4 + 0.06 * (t * 6.0 + d).sin());
                s.at.1 += 5.0 * k;
                s.legs += 3.0 * k;
                s.pose([(6.0, -13.0), (1.0, -13.0)], k);
            }
        }
        21 => {
            let k = h(0.05, 0.2, 0.85, 1.0);
            a.lean -= k * (0.22 + 0.05 * (t * 22.0).sin());
            a.pose([(10.0, -35.0), (-10.0, -33.0)], k);
        }
        23 => {
            for s in [a, o] {
                s.pose([(9.0, -36.0), (-4.0, -15.0)], h(0.1, 0.3, 0.7, 0.9));
                s.lean += 0.2 * h(0.45, 0.52, 0.6, 0.7);
            }
        }
        24 => {
            a.pose([(4.0, -40.0), (-4.0, -15.0)], h(0.05, 0.2, 0.5, 0.6));
            a.thin = 1.0 - smooth(0.5, 0.58, q);
            fx.push(Fx::Blink((xa, base), h(0.46, 0.55, 0.62, 0.85)));
            if q > 0.6 {
                a.at.0 = -400.0;
            }
        }
        _ => {}
    }
    w.fx = fx;
}

/// Sukuna against Gojo.
pub fn curses(g: &Gfx, b: R, t: f32) {
    let s = play(b, now(t, CURSES), t, 26.0, None, false, CURSES, curse);
    let (w, q) = (&s.w, s.q);
    let base = w.base;
    let (su, go) = (&w.s[0], &w.s[1]);
    let (blue, red, purple) = (hex(0x3D8BFF), hex(0xFF3B3B), hex(0xA24BFF));
    let dom = s.during(CURSES, 9, 12);

    // A dark city.
    for i in 0..11 {
        let x = b.x + b.w * i as f32 / 11.0;
        let high = 12.0 + 26.0 * rnd(i, 3);
        g.rect(r(x, base - high, b.w / 11.0 - 1.0, high), 0.5, hex(0x1C2136));
        for k in 0..3 {
            if rnd(i, 10 + k + (t * 0.4 + rnd(i, k)) as i32) > 0.55 {
                g.rect(r(x + 2.0 + 3.0 * k as f32, base - high + 4.0 + 5.0 * rnd(i, k + 30), 1.4, 1.4), 0.0, hex(0xFFD98A).a(0.55));
            }
        }
    }
    if dom > 0.01 {
        // Two worlds push against each other.
        let lean = if s.own(10).is_some() { -16.0 } else if s.own(11).is_some() { 16.0 } else { 0.0 };
        let lean = lean * hill(q, 0.0, 0.2, 0.8, 1.0);
        let split = b.cx() + lean + 4.0 * (t * 1.7).sin();
        // Which side each stands on changes, the worlds do not.
        let (x0, x1, y) = (b.x - 4.0, b.x + b.w + 4.0, b.y);
        let half = b.h * dom;
        let top = y + (b.h - half) * 0.5;
        g.gradient(r(x0, top, split - x0, half), 0.0, (0.0, y), (0.0, y + b.h), &[(0.0, hex(0x3A0A10)), (1.0, hex(0x8E1A1A))]);
        g.gradient(r(split, top, x1 - split, half), 0.0, (0.0, y), (0.0, y + b.h), &[(0.0, hex(0x070A24)), (1.0, hex(0x2A2F86))]);
        if dom > 0.6 {
            // The shrine: roofs with turned-up ends over a dark door, skulls below.
            let c = b.x + 30.0;
            for (k, wide) in [(0.0, 21.0), (1.0, 16.0)] {
                let y = base - 20.0 - 12.0 * k;
                g.fill_poly(&[(c - wide, y - 3.0), (c - wide * 0.55, y - 1.0), (c - 5.0, y - 8.0), (c + 5.0, y - 8.0), (c + wide * 0.55, y - 1.0), (c + wide, y - 3.0), (c + wide * 0.6, y + 3.0), (c - wide * 0.6, y + 3.0)], hex(0x24070A));
            }
            g.rect(r(c - 10.0, base - 18.0, 20.0, 18.0), 0.0, hex(0x1B0507));
            for i in 0..5 {
                let x = c - 18.0 + 9.0 * i as f32;
                g.circle(x, base - 2.5, 2.4, hex(0xD8CFC4));
                g.circle(x + 0.7, base - 2.8, 0.7, hex(0x24070A));
            }
            // The void: a black sun with its ring, and stars that rush outward.
            let (ex, ey) = (b.x + b.w - 32.0, b.y + 22.0);
            for i in 0..22 {
                let f = (t * 0.35 + spread(i)).fract();
                let a = i as f32 * 2.4;
                let p = (ex + a.cos() * 60.0 * f, ey + a.sin() * 40.0 * f);
                if p.0 > split {
                    g.circle(p.0, p.1, 0.5 + 0.7 * f, hex(0xDDE6FF).a(f.min(0.8)));
                }
            }
            halo(g, ex, ey, 21.0, hex(0x9FC0FF).a(0.6));
            g.circle(ex, ey, 9.0, hex(0x03040C));
            g.ring(ex, ey, 9.6, 1.3, hex(0xE6EEFF));
            oval(g, (ex, ey), (17.0, 1.3), -0.25, 0.0, hex(0xE6EEFF));
        }
        bolt(g, (split, b.y), (split, base), t, 1, 1.2, hex(0xFFFFFF).a(dom));
    }
    g.line(&[(b.x + 4.0, base), (b.x + b.w - 4.0, base)], 1.0, FG.a(0.25));

    // The wheel over his head, that turns a notch each time he has learned something.
    let wheel = s.during(CURSES, 13, 20);
    if wheel > 0.01 {
        let notch = match s.own(14) {
            Some(q) => smooth(0.34, 0.42, q) + smooth(0.62, 0.7, q),
            None if past(&s, CURSES, 14) => 2.0 + smooth(0.0, 1.0, (t * 0.4).fract() * 4.0) + (t * 0.4).floor(),
            None => 0.0,
        };
        let c = su.pt(0.0, -40.0);
        let gold = hex(0xE9C46A).a(wheel);
        g.ring(c.0, c.1, 12.0, 1.6, gold);
        g.ring(c.0, c.1, 6.0, 0.9, gold);
        for i in 0..8 {
            let (sn, cs) = (notch * FRAC_PI_2 * 0.5 + i as f32 * TAU / 8.0).sin_cos();
            g.line(&[(c.0 + cs * 5.0, c.1 + sn * 5.0), (c.0 + cs * 14.5, c.1 + sn * 14.5)], 1.3, gold);
            g.circle(c.0 + cs * 14.5, c.1 + sn * 14.5, 1.5, gold);
        }
    }

    let mut white = Kit::new(LIGHT, hex(0xF0ECE4), hex(0xDDD7CB), hex(0x3A3A40), hex(0xF28C9E), Hair::Spikes);
    (white.robe, white.belt, white.eye) = (true, hex(0x26262E), hex(0xD01F2A));
    let mut navy = Kit::new(LIGHT, hex(0x3C4370), hex(0x2D3358), hex(0x4C4F60), hex(0xF4F7FF), Hair::Up);
    let open = past(&s, CURSES, 1) || s.own(1).is_some_and(|q| q > 0.55);
    navy.eye = if open { hex(0x39B8FF) } else { hex(0x101018) };
    if let Some(q) = s.own(7).filter(|q| (0.6..0.9).contains(q)) {
        // While he is away, only the fire is there.
        halo(g, w.homes()[1], base - 18.0, 34.0 * hill(q, 0.6, 0.7, 0.8, 0.95), hex(0xFF7A1F).a(0.9));
    }
    person(g, su, &white);
    // The marks on his face.
    for v in [-34.6, -33.2] {
        g.line(&[su.pt(1.6, v), su.pt(4.0, v)], 0.6, hex(0x26262E).a(su.fade));
    }
    person(g, go, &navy);
    if !open {
        g.line(&[go.pt(5.2, -36.6), go.pt(-4.4, -37.4)], 2.8, hex(0x14151C));
    }
    effects(g, w, FLASH);

    let hand = |s: &Stance| s.pt(s.hands[0].0 + 4.0, s.hands[0].1 - 1.0);
    match s.m {
        Own(1) => burst(g, go.pt(4.5, -36.5), (q - 0.55) / 0.2, 1.2, hex(0x9FE2FF)),
        Own(2) => {
            let c = go.pt(9.0, -26.0);
            for i in 0..4 {
                let f = (t * 1.8 + i as f32 * 0.25).fract();
                let k = hill(q, 0.25, 0.32, 0.84, 0.92) * (1.0 - f);
                let l: Vec<_> = (-5..=5).map(|j| j as f32 * 0.17).map(|a| (c.0 + go.way * a.cos() * (2.0 + 9.0 * f) - go.way * 4.0, c.1 + a.sin() * 26.0 * (0.4 + 0.6 * f))).collect();
                g.line(&l, 1.3, hex(0x9FD4FF).a(0.8 * k));
            }
        }
        Own(3) => {
            for i in 0..5 {
                let f = (q * 5.0 - i as f32 - 0.25) / 0.7;
                if (0.0..1.0).contains(&f) {
                    let stop = go.pt(12.0, -26.0).0;
                    let x = su.at.0 + su.way * 10.0 + (stop - su.at.0 - su.way * 10.0) * (f * 1.6).min(1.0);
                    let tilt = (rnd(i, 4) - 0.5) * 26.0;
                    g.line(&[(x - tilt * 0.4, base - 42.0), (x + tilt * 0.4, base - 8.0)], 1.8, hex(0xFFFFFF).a(1.0 - smooth(0.7, 1.0, f)));
                    if f > 0.6 {
                        g.ring(stop, base - 25.0, 14.0 * (f - 0.6) + 3.0, 1.2, hex(0x9FD4FF).a(1.0 - f));
                    }
                }
            }
        }
        Own(4) => {
            // A cut that runs along the ground.
            let from = su.at.0 + su.way * 10.0;
            let f = smooth(0.22, 0.6, q);
            let n = (12.0 * f) as i32;
            let l: Vec<_> = (0..=n).map(|i| (from + (go.at.0 + su.way * 12.0 - from) * i as f32 / 12.0, base + if i % 2 == 0 { 1.5 } else { -3.0 })).collect();
            g.line(&l, 2.2, red.a(1.0 - smooth(0.75, 1.0, q)));
            g.line(&l, 0.8, hex(0xFFE1C4).a(1.0 - smooth(0.75, 1.0, q)));
        }
        Own(5) => {
            let c = hand(go);
            let k = hill(q, 0.1, 0.3, 0.82, 0.95);
            orb(g, c, 5.5 * k, blue);
            for i in 0..14 {
                let f = (t * 1.1 + spread(i)).fract();
                let a = i as f32 * 1.7 + f * 5.0;
                let d = 44.0 * (1.0 - f);
                g.circle(c.0 + a.cos() * d, (c.1 + a.sin() * d * 0.6).min(base), 1.4, hex(0xA9B4C8).a(k * f));
            }
            for i in 0..3 {
                let a0 = t * 7.0 + i as f32 * TAU / 3.0;
                let l: Vec<_> = (0..8).map(|j| j as f32).map(|j| (c.0 + (a0 + j * 0.3).cos() * (5.0 + j * 1.5), c.1 + (a0 + j * 0.3).sin() * (5.0 + j * 1.5))).collect();
                g.line(&l, 1.2, hex(0xBFDcFF).a(0.8 * k));
            }
        }
        Own(6) => {
            let to = (w.homes()[0], base - 26.0);
            let f = done(q, 0.44, 0.51);
            orb(g, mid(hand(go), to, f), 5.0 * hill(q, 0.08, 0.36, 0.5, 0.53), red);
            for i in 0..5 {
                let k = hill(q, 0.1, 0.2, 0.4, 0.44);
                let a = t * 9.0 + i as f32 * TAU / 5.0;
                let c = hand(go);
                g.line(&[(c.0 + a.cos() * 7.0, c.1 + a.sin() * 7.0), (c.0 + a.cos() * 11.0, c.1 + a.sin() * 11.0)], 1.2, red.a(k));
            }
        }
        Own(7) => {
            // A bow of flames.
            let (h, k) = (hand(su), hill(q, 0.08, 0.25, 0.56, 0.62));
            let l: Vec<_> = (-6..=6).map(|i| i as f32 / 6.0).map(|u| (h.0 - su.way * 7.0 * u * u + (t * 30.0 + u * 9.0).sin() * 0.6, h.1 + u * 17.0)).collect();
            g.line(&l, 4.0, hex(0xFF5A1F).a(0.8 * k));
            g.line(&l, 1.7, hex(0xFFE08A).a(k));
            let f = done(q, 0.56, 0.66);
            if q > 0.2 && f < 1.0 {
                let x = h.0 + (go.at.0 - h.0) * f;
                g.line(&[(x - su.way * 20.0, h.1), (x + su.way * 3.0, h.1)], 3.6, hex(0xFF7A1F).a(smooth(0.2, 0.35, q)));
                g.line(&[(x - su.way * 16.0, h.1), (x + su.way * 3.0, h.1)], 1.5, hex(0xFFF2C0).a(smooth(0.2, 0.35, q)));
            }
            let up = done(q, 0.66, 0.95);
            if up > 0.0 && up < 1.0 {
                for i in 0..16 {
                    let (dx, rise) = ((spread(i) - 0.5) * 34.0, 46.0 * up * rnd(i, 1));
                    let c = hex(0xFFE08A).mix(hex(0xE8391C), rnd(i, 2));
                    g.circle(w.homes()[1] + dx, base - 2.0 - rise, 6.0 * (1.0 - up) + 2.0, c.a(0.7 * (1.0 - up)));
                }
            }
        }
        Own(8) => {
            for s in [su, go] {
                let c = s.pt(6.0, -29.0);
                burst(g, c, (q - 0.4) / 0.3, 1.0, FLASH);
            }
        }
        Own(10) => {
            // Everything there is to know, all at once.
            for i in 0..18 {
                let f = (t * 1.6 + spread(i)).fract();
                let a = i as f32 * TAU / 18.0;
                let c = su.pt(0.0, -36.0);
                let (n, d) = (30.0 * (1.0 - f), 30.0 * (1.0 - f) + 7.0);
                g.line(&[(c.0 + a.cos() * n, c.1 + a.sin() * n), (c.0 + a.cos() * d, c.1 + a.sin() * d)], 0.9, hex(0xCFE0FF).a(f * hill(q, 0.1, 0.2, 0.8, 0.95)));
            }
        }
        Own(11) => {
            for i in 0..5 {
                let v = q * 9.0 + i as f32 * 0.37;
                let (f, n) = (v.fract(), v as i32);
                let (x, y) = (go.at.0 + 44.0 * (rnd(i, n) - 0.5), base - 26.0 + 30.0 * (rnd(i, n + 9) - 0.5));
                let a = rnd(i, n + 20) * PI;
                let d = 15.0;
                g.line(&[(x - a.cos() * d, y - a.sin() * d), (x + a.cos() * d, y + a.sin() * d)], 1.8 * (1.0 - f), hex(0xFFFFFF).a((1.0 - f) * hill(q, 0.05, 0.1, 0.88, 0.95)));
            }
        }
        Own(12) => {
            // Both worlds break like glass.
            for i in 0..22 {
                let f = done(q, 0.2, 0.9);
                let c = (b.x + b.w * spread(i * 3), b.y + b.h * rnd(i, 1));
                let p = (c.0 + (c.0 - b.cx()) * 0.7 * f, c.1 + 34.0 * f * f + (rnd(i, 2) - 0.5) * 16.0 * f);
                let (a, z) = (i as f32 + 6.0 * f * (rnd(i, 3) - 0.5), 3.0 + 4.0 * rnd(i, 4));
                let tri: Vec<_> = (0..3).map(|k| a + k as f32 * TAU / 3.0).map(|a| (p.0 + a.cos() * z, p.1 + a.sin() * z)).collect();
                let c = if spread(i * 3) < 0.5 { hex(0xC83434) } else { hex(0x5B6BE0) };
                g.fill_poly(&tri, c.a(0.85 * smooth(0.15, 0.2, q) * (1.0 - f)));
            }
        }
        Own(14) => {
            for i in 0..3 {
                let c = 0.12 + 0.28 * i as f32;
                let f = done(q, c, c + 0.12);
                if f > 0.0 && f < 1.0 {
                    orb(g, mid(go.pt(17.0, -28.0), su.pt(9.0, -28.0), f), 3.6, blue);
                }
                if i < 2 {
                    burst(g, su.pt(6.0, -28.0), (q - c - 0.12) / 0.1, 1.7 - 0.7 * i as f32, hex(0xBFE0FF));
                } else {
                    // The last one breaks on his palm.
                    let f = done(q, c + 0.12, c + 0.3);
                    if f > 0.0 && f < 1.0 {
                        for k in 0..7 {
                            let a = -1.2 + 0.4 * k as f32;
                            let o = su.pt(13.0, -28.0);
                            g.circle(o.0 + su.way * a.cos() * 22.0 * f, o.1 + a.sin() * 22.0 * f, 1.5, blue.a(1.0 - f));
                        }
                    }
                }
            }
        }
        Own(15) => {
            // A great owl of thunder.
            let f = done(q, 0.22, 0.86);
            if f > 0.0 && f < 1.0 {
                let to = w.homes()[1];
                let x = if f < 0.5 { b.x - 20.0 + (to - b.x + 20.0) * f * 2.0 } else { to + (b.x + b.w + 30.0 - to) * (f - 0.5) * 2.0 };
                let y = b.y + 13.0 + 6.0 * (f * PI).sin();
                let beat = (t * 9.0).sin() * 9.0;
                for m in [-1.0, 1.0] {
                    g.fill_poly(&[(x, y - 2.0), (x + m * 11.0, y - 5.0 - beat), (x + m * 23.0, y - beat * 1.3), (x + m * 14.0, y + 3.0 - beat * 0.4), (x, y + 4.0)], hex(0xD98B3A));
                }
                oval(g, (x, y), (5.0, 7.0), 0.0, 0.0, hex(0xF0B45A));
                g.circle(x, y - 4.0, 3.6, hex(0xF6E7CF));
                g.line(&[(x - 1.4, y - 4.4), (x + 1.4, y - 4.4)], 1.2, hex(0x1C1C22));
                if (0.36..0.66).contains(&f) {
                    for i in 0..3 {
                        bolt(g, (x, y + 7.0), (to - 12.0 + 12.0 * i as f32, base), t, i, 1.2, hex(0xFFE27A));
                    }
                }
            }
        }
        Own(16) | Own(17) => {
            let (a, o) = if s.who == 0 { (su, go) } else { (go, su) };
            let c = a.pt(18.0, -27.0);
            let k = hill(q, 0.42, 0.45, 0.6, 0.78);
            if k > 0.02 {
                halo(g, c.0, c.1, 20.0 * k, hex(0xE01030).a(0.9));
                for i in 0..6 {
                    let a = i as f32 * TAU / 6.0 + (t * 9.0).floor();
                    bolt(g, c, (c.0 + a.cos() * 25.0, c.1 + a.sin() * 21.0), t, i, 1.7, hex(0xE01030).a(k));
                    g.line(&[c, (c.0 + a.cos() * 13.0, c.1 + a.sin() * 12.0)], 1.8, hex(0x08080C).a(k));
                }
                g.circle(c.0, c.1, 4.0 * k, hex(0x08080C));
            }
            let _ = o;
        }
        Own(18) => {
            let (l, m) = (smooth(0.08, 0.3, q), smooth(0.4, 0.62, q));
            let c = go.pt(17.0, -30.0);
            let (p, n) = (go.pt(17.0, -40.0), go.pt(-15.0, -40.0));
            // They circle each other and become one.
            let a = m * 9.0;
            let d = 9.0 * (1.0 - m);
            let (pb, pr) = (mid(p, (c.0 + a.cos() * d, c.1 + a.sin() * d), smooth(0.36, 0.44, q)), mid(n, (c.0 - a.cos() * d, c.1 - a.sin() * d), smooth(0.36, 0.44, q)));
            if m < 0.98 {
                orb(g, pb, 4.5 * l, blue);
                orb(g, pr, 4.5 * l, red);
            }
            let grown = smooth(0.58, 0.95, q);
            orb(g, c, 9.0 * grown, purple);
            for i in 0..4 {
                if grown > 0.2 {
                    let a = t * 6.0 + i as f32 * TAU / 4.0;
                    bolt(g, c, (c.0 + a.cos() * 17.0, c.1 + a.sin() * 15.0), t, i, 0.9, hex(0xE3C4FF).a(grown));
                }
            }
        }
        Own(19) => {
            let c = go.pt(17.0, -30.0);
            let f = done(q, 0.06, 0.34);
            let x = c.0 + go.way * 130.0 * f;
            let k = 1.0 - smooth(0.4, 0.7, q);
            for (w, col) in [(30.0, purple.a(0.25)), (19.0, purple.a(0.55)), (9.0, hex(0xF1DEFF))] {
                g.line(&[c, (x, c.1)], w * k, col.a(col.3 * k));
            }
            orb(g, (x, c.1), 11.0 * k, purple);
            g.rect(r(b.x - 4.0, b.y, b.w + 8.0, b.h), 0.0, hex(0xF1DEFF).a(0.7 * hill(q, 0.3, 0.38, 0.42, 0.75)));
        }
        Own(20) => {
            smoke(g, b, su.at.0, 70.0, done(q, 0.0, 0.8), hex(0x9C94B0));
            smoke(g, b, b.cx(), 90.0, done(q, 0.0, 1.0), hex(0x8E93A0));
        }
        _ => {}
    }
}

// Naruto is 0, Sasuke is 1.
pub const NINJAS: &[Beat] = &[
    (1.6, 0, Own(1)), (1.6, 1, Own(1)), (2.0, 2, Own(2)), (3.0, 2, Own(3)), (2.0, 0, Pass), (1.2, 2, Part), (2.6, 1, Own(10)), (1.1, 2, Close), (2.0, 0, Jabs), (1.9, 1, Duck), (1.8, 1, Spin), (1.7, 0, Sweep), (1.2, 2, Part),
    (1.8, 0, Own(5)), (4.0, 1, Own(6)), (3.4, 1, Own(7)), (2.4, 1, Own(8)), (1.8, 0, Kick), (1.9, 0, Slam), (1.8, 1, Fly), (1.9, 1, Throw), (2.0, 2, Air), (1.2, 2, Part),
    (2.6, 1, Own(9)), (2.0, 1, Pass), (2.2, 0, Catch), (1.8, 0, Head), (1.8, 0, Flurry), (1.8, 1, Kick), (1.8, 0, Spin), (2.0, 1, Smash), (1.2, 2, Part), (2.4, 0, Own(11)), (2.2, 1, Own(12)), (2.8, 2, Own(13)), (2.0, 0, Smash), (1.9, 1, Behind), (1.8, 1, Upper), (1.2, 2, Part),
    (2.4, 0, Own(14)), (2.4, 1, Own(15)), (2.2, 0, Own(16)), (2.2, 1, Own(17)), (3.0, 1, Own(18)), (2.0, 0, Slide), (2.0, 1, Hammer), (1.2, 2, Part), (3.8, 2, Own(19)), (2.2, 2, Own(20)),
    (1.9, 0, Jabs), (1.9, 1, Jabs), (1.8, 0, Head), (1.8, 1, Sweep), (1.9, 0, Upper), (1.2, 2, Part), (2.2, 2, Own(21)), (2.8, 2, Own(22)), (3.4, 2, Own(23)), (2.4, 2, Own(24)), (3.4, 2, Own(25)), (3.0, 2, Own(26)),
];
pub fn ninja(w: &mut World, n: u8, who: usize, q: f32) {
    let (t, base, reach, cx, homes) = (w.t, w.base, w.reach, w.cx(), w.homes());
    let h = |a: f32, b: f32, c: f32, d: f32| hill(q, a, b, c, d);
    let mut fx = std::mem::take(&mut w.fx);
    let i = who % 2;
    let (a, o) = w.two(i);
    let dir = a.way;
    let (xa, xo) = (a.at.0, o.at.0);
    let seal = [(6.0, -28.0), (5.0, -25.0)];
    match n {
        1 => {
            // Down from a rock.
            a.at.0 = homes[i];
            a.way = if i == 0 { 1.0 } else { -1.0 };
            let f = done(q, 0.1, 0.42);
            a.at.1 -= 75.0 * (1.0 - f * f);
            let k = h(0.4, 0.44, 0.56, 0.85);
            a.at.1 += 6.0 * k;
            a.lean += 0.4 * k;
            a.pose([(8.0, -7.0), (-10.0, -28.0)], k);
            fx.push(Fx::Dust(a.at.0, (q - 0.42) / 0.45));
        }
        2 => {
            a.pose([(4.0, -39.5), (-3.0, -39.0)], h(0.08, 0.2, 0.42, 0.55));
            o.pose([(3.0, -40.0), (-4.0, -39.0)], h(0.4, 0.52, 0.75, 0.9));
        }
        3 => {
            for (s, d) in [(a, 0.0), (o, 0.1)] {
                let f = ((q - d * 0.4) * 5.0).fract();
                s.pose([mid((-4.0, -38.0), (16.0, -27.0), smooth(0.1, 0.4, f)), (4.0, -22.0)], h(0.02, 0.08, 0.92, 1.0));
                s.lean += 0.12 * (f * PI).sin();
            }
        }
        5 => {
            a.pose(seal, h(0.05, 0.25, 0.7, 0.9));
        }
        6 => {
            // One copy after the other, and a different answer to each.
            for k in 0..4 {
                let c = 0.17 + 0.22 * k as f32;
                let e = h(c - 0.05, c, c + 0.03, c + 0.09);
                match k {
                    0 => a.kick = a.kick.max(e),
                    1 => a.pose([(8.0, -46.0), (-3.0, -18.0)], e),
                    2 => a.thin = if (c - 0.05..c + 0.09).contains(&q) { (done(q, c - 0.05, c + 0.09) * TAU).cos() } else { a.thin },
                    _ => a.pose([(18.0, -27.0), (-6.0, -20.0)], e),
                }
            }
            o.pose([(12.0, -30.0), (2.0, -20.0)], h(0.0, 0.1, 0.8, 1.0) * (0.6 + 0.4 * (t * 8.0).sin()));
        }
        7 => {
            a.pose(if (q * 24.0) as i32 % 2 == 0 { seal } else { [(7.0, -25.0), (3.0, -29.0)] }, h(0.02, 0.06, 0.24, 0.3));
            let k = h(0.28, 0.34, 0.74, 0.84);
            a.pose([(6.0, -34.0), (-6.0, -19.0)], k);
            a.lean += 0.22 * k;
            // He spins his arms, and the fire parts around him.
            let k = h(0.32, 0.4, 0.8, 0.92);
            let s = t * 24.0;
            o.pose([(11.0 + 3.0 * s.cos(), -27.0 + 7.0 * s.sin()), (11.0 - 3.0 * s.cos(), -27.0 - 7.0 * s.sin())], k);
            o.legs += 3.0 * k;
            o.at.0 += dir * 4.0 * k;
        }
        8 => {
            // Hit, and it was only a log. He comes from above.
            a.go(q * 2.4, 0.0, 0.6, xo - dir * reach);
            a.pose([(17.0, -27.0), (-4.0, -20.0)], h(0.24, 0.32, 0.42, 0.55));
            if q > 0.33 {
                let f = done(q, 0.52, 0.72);
                o.at = (xo - dir * reach * 2.0 * smooth(0.52, 0.72, q), base - 70.0 * (1.0 - f * f));
                o.pose([(12.0, -20.0), (-5.0, -40.0)], h(0.5, 0.55, 0.72, 0.9));
            }
            a.lean += 0.4 * h(0.7, 0.74, 0.82, 0.95);
            fx.push(Fx::Burst((xa.max(xo) - (xo - xa).abs() * 0.5, base - 34.0), (q - 0.7) / 0.14, 1.3));
        }
        9 => {
            // A sword drawn, three quick strokes, and hops away from them.
            a.pose([(-6.0, -20.0), (-7.0, -22.0)], h(0.04, 0.12, 0.16, 0.24));
            for k in 0..3 {
                let c = 0.34 + 0.2 * k as f32;
                let f = done(q, c - 0.08, c + 0.06);
                a.pose([mid((8.0, -42.0), (15.0, -14.0), if k % 2 == 0 { f } else { 1.0 - f }), (-6.0, -22.0)], h(c - 0.12, c - 0.08, c + 0.06, c + 0.1));
                o.at.1 -= (done(q, c - 0.06, c + 0.1) * PI).sin() * 5.0;
                o.at.0 += dir * 4.0 * smooth(c - 0.06, c + 0.1, q);
                o.lean -= 0.3 * h(c - 0.06, c, c + 0.04, c + 0.1);
            }
            a.go(q * 2.6, 0.5, 2.2, xo - dir * (reach + 2.0));
        }
        10 => {
            // A star as large as a man, thrown, ducked under, and back again.
            a.pose([(-10.0, -34.0), (4.0, -24.0)], h(0.02, 0.14, 0.2, 0.26));
            a.pose([(17.0, -28.0), (-6.0, -20.0)], h(0.22, 0.28, 0.4, 0.5));
            for (c, up) in [(0.42, 1.0), (0.7, 0.0)] {
                let k = h(c - 0.08, c - 0.02, c + 0.04, c + 0.12);
                o.lean += 0.6 * k * up;
                o.at.1 += 8.0 * k * up - 12.0 * k * (1.0 - up);
            }
            a.pose([(10.0, -40.0), (-4.0, -20.0)], h(0.8, 0.86, 0.92, 1.0));
        }
        11 | 12 => {
            let k = h(0.05, 0.2, 0.9, 1.0);
            a.pose(if n == 11 { [(10.0, -24.0), (10.0, -32.0)] } else { [(4.0, -9.0), (-3.0, -22.0)] }, k);
            a.lean += if n == 12 { 0.5 * k } else { 0.05 * k };
            a.at.1 += if n == 12 { 4.0 * k } else { 0.0 };
            a.legs += 4.0 * k;
        }
        13 | 21 | 22 => {
            // They run at each other with all they have.
            let (run, hold) = match n {
                13 => (smooth(0.02, 0.28, q), h(0.02, 0.2, 0.62, 0.7)),
                21 => (0.0, smooth(0.1, 0.4, q)),
                _ => (smooth(0.0, 0.2, q), h(-0.1, 0.0, 0.5, 0.56)),
            };
            let back = if n == 13 { done(q, 0.64, 0.86) } else { 0.0 };
            for s in [a, o] {
                let (home, side) = (s.at.0, s.way);
                s.at.0 += (cx - side * 17.0 - home) * run;
                s.at.0 += (home - s.at.0) * back;
                s.at.1 -= 10.0 * (back * PI).sin();
                s.turn = -TAU * back;
                s.pose(if run > 0.8 || n == 22 { [(14.0, -27.0), (-7.0, -20.0)] } else { [(-9.0, -20.0), (6.0, -24.0)] }, hold);
                s.lean += 0.32 * hold * if n == 21 { 0.4 } else { 1.0 };
                s.legs = if run > 0.02 && run < 0.98 { (t * 16.0).sin() * 8.0 } else { s.legs + 4.0 * hold };
                s.at.0 += (t * 50.0).sin() * 0.7 * if run > 0.98 { hold } else { 0.0 };
                if n == 22 && q > 0.56 {
                    // Thrown apart, and they stay down.
                    let f = done(q, 0.56, 0.74);
                    s.at.0 = cx - side * (17.0 + 12.0 * f);
                    s.at.1 += 17.0 * f - 12.0 * (f * PI).sin();
                    s.way = -side;
                    s.turn = -FRAC_PI_2 * f;
                    s.legs = 3.0;
                    s.pose([(7.0, -20.0), (-7.0, -21.0)], 1.0);
                }
            }
        }
        14 | 15 => {
            let k = h(0.05, 0.2, 0.85, 1.0);
            a.pose([(9.0, -17.0), (-9.0, -17.0)], k);
            a.lean += if n == 14 { 0.3 * k } else { -0.1 * k };
            a.legs += 4.0 * k;
            a.at.0 += (t * 49.0).sin() * 0.7 * k;
        }
        16 | 17 | 18 => {
            a.pose([(16.0, -29.0), (-6.0, -20.0)], h(0.15, 0.35, 0.6, 0.8));
            let k = h(0.42, 0.48, 0.7, 0.9);
            o.pose([(8.0, -34.0), (7.0, -28.0)], k);
            o.at.0 += dir * 8.0 * h(0.42, 0.55, 0.8, 1.0);
            if n == 18 {
                o.at.1 -= (done(q, 0.55, 0.85) * PI).sin() * 9.0;
            }
        }
        19 => {
            let k = h(0.02, 0.12, 0.9, 1.0);
            for s in [a, o] {
                s.pose([(9.0, -40.0), (-8.0, -38.0)], k * (1.0 - smooth(0.4, 0.46, q)));
                s.pose([(15.0, -29.0), (12.0, -25.0)], k * smooth(0.4, 0.46, q));
                s.lean -= 0.2 * h(0.6, 0.66, 0.76, 0.9);
            }
        }
        20 => {
            for (s, d) in [(a, 0.0), (o, 1.1)] {
                let k = h(0.05, 0.2, 0.8, 1.0);
                s.lean += k * (0.32 + 0.06 * (t * 7.0 + d).sin());
                s.pose([(6.0, -14.0), (1.0, -14.0)], k);
            }
        }
        23 | 24 => {
            // On their backs, head to head, looking at the sky.
            for (s, side) in [(a, 1.0), (o, -1.0)] {
                let up = if n == 24 { smooth(0.35, 0.8, q) } else { 0.0 };
                s.at.0 = cx - side * (29.0 - 8.0 * up);
                s.at.1 += 17.0 * (1.0 - up);
                s.way = if up > 0.98 { side } else { -side };
                s.turn = -FRAC_PI_2 * (1.0 - up);
                s.legs = 3.0 + 2.0 * up;
                s.pose([(7.0, -20.0 + (t * 2.4).sin()), (-7.0, -21.0)], 1.0 - up);
                // A fist toward the sky, first one, then the other.
                let k = if n == 23 { if side > 0.0 { h(0.3, 0.4, 0.6, 0.7) } else { h(0.6, 0.7, 0.88, 0.98) } } else { 0.0 };
                s.pose([(17.0, -28.0), (-7.0, -21.0)], k);
            }
        }
        25 => {
            // The sign they made as children: two fingers, hooked.
            for s in [a, o] {
                let side = s.way;
                s.go(q * 3.4, 0.0, 0.9, cx - side * 15.0);
                s.pose([(14.5, -26.0), (-4.5, -15.5)], h(0.3, 0.42, 0.82, 0.95));
            }
        }
        _ => {
            // Home, side by side.
            for (s, d) in [(a, 0.0), (o, 14.0)] {
                s.way = 1.0;
                s.at.0 += (homes[1] + 45.0 + d - s.at.0) * done(q, 0.12, 1.0);
                s.legs = (t * 9.0 + d).sin() * 5.0;
                s.pose([(3.0, -38.5), (-3.0, -39.0)], if d == 0.0 { h(0.1, 0.25, 0.9, 1.0) } else { 0.0 });
            }
        }
    }
    let _ = xo;
    w.fx = fx;
}

/// Naruto against Sasuke, where the great waterfall is.
pub fn ninjas(g: &Gfx, b: R, t: f32) {
    let s = play(b, now(t, NINJAS), t, 25.0, None, false, NINJAS, ninja);
    let (w, q) = (&s.w, s.q);
    let base = w.base;
    let cx = b.cx();
    let (na, sa) = (&w.s[0], &w.s[1]);
    let sky = hex(0x5CC8FF);

    // Two stone figures, and the water falling between them.
    g.gradient(r(cx - 17.0, b.y, 34.0, base - b.y), 0.0, (0.0, b.y), (0.0, base), &[(0.0, hex(0x2A4A66)), (1.0, hex(0x18293A))]);
    for i in 0..9 {
        let x = cx - 15.0 + 3.7 * i as f32;
        let f = (t * (0.8 + 0.4 * rnd(i, 1)) + spread(i)).fract();
        let y = b.y + (base - b.y) * f;
        g.line(&[(x, y), (x, (y + 13.0).min(base))], 1.4, hex(0x8FC4E8).a(0.45 * (1.0 - f)));
    }
    for m in [-1.0, 1.0] {
        let x = |u: f32| cx + m * u;
        g.fill_poly(&[(x(18.0), base), (x(18.0), b.y + 20.0), (x(22.0), b.y + 14.0), (x(22.0), b.y + 8.0), (x(26.0), b.y + 4.0), (x(31.0), b.y + 7.0), (x(31.0), b.y + 14.0), (x(38.0), b.y + 20.0), (x(42.0), base)], hex(0x23262E));
        g.line(&[(x(19.0), b.y + 26.0), (x(12.0), b.y + 24.0)], 3.0, hex(0x23262E));
    }
    g.line(&[(b.x + 4.0, base), (b.x + b.w - 4.0, base)], 1.4, hex(0x4A90C4).a(0.7));
    for i in 0..7 {
        let x = b.x + b.w * (spread(i) + t * 0.03).fract();
        g.line(&[(x - 4.0, base + 3.5), (x + 4.0, base + 3.5)], 1.2, hex(0x4A90C4).a(0.4 * edge(b, x)));
    }

    // Their great shapes of light.
    let fox = s.during(NINJAS, 14, 20);
    let warrior = s.during(NINJAS, 15, 20);
    if fox > 0.01 {
        let c = hex(0xFF7A1F);
        let (x, m) = (na.at.0, na.way);
        for i in 0..5 {
            let a = 2.2 + 0.32 * i as f32;
            let l: Vec<_> = (0..=7).map(|k| k as f32 / 7.0).map(|u| (x - m * (4.0 + 30.0 * u * -a.cos()) + (t * 3.0 + i as f32 + u * 3.0).sin() * 3.5 * u, base - 14.0 - 40.0 * u * a.sin())).collect();
            g.line(&l, 4.4, c.a(0.35 * fox));
        }
        let at = |u: f32, v: f32| (x + m * u, base + v);
        g.fill_poly(&[at(-15.0, 0.0), at(-14.0, -28.0), at(-9.0, -42.0), at(-9.0, -56.0), at(-3.0, -47.0), at(5.0, -47.0), at(9.0, -56.0), at(10.0, -43.0), at(19.0, -35.0), at(10.0, -30.0), at(14.0, -14.0), at(14.0, 0.0)], c.a(0.33 * fox));
        halo(g, x, base - 24.0, 32.0, c.a(0.3 * fox));
        g.line(&[at(6.0, -41.0), at(10.0, -40.0)], 1.7, hex(0xFFF2C0).a(fox));
        let reach = s.own(16).map_or(0.0, |q| hill(q, 0.15, 0.42, 0.6, 0.85));
        let arm = [at(9.0, -24.0), at(17.0 + 12.0 * reach, -34.0 + 4.0 * reach), at(20.0 + 38.0 * reach, -23.0)];
        g.line(&arm, 6.0, c.a(0.5 * fox));
        for k in 0..3 {
            let (hx, hy) = arm[2];
            g.line(&[(hx, hy), (hx + m * 6.0, hy - 5.0 + 4.5 * k as f32)], 1.8, hex(0xFFD8A8).a(fox));
        }
    }
    if warrior > 0.01 {
        let c = hex(0x8B5CFF);
        let (x, m) = (sa.at.0, sa.way);
        let at = |u: f32, v: f32| (x + m * u, base + v);
        halo(g, x, base - 24.0, 32.0, c.a(0.35 * warrior));
        g.fill_poly(&[at(-16.0, 0.0), at(-18.0, -30.0), at(-8.0, -42.0), at(-6.0, -52.0), at(0.0, -57.0), at(6.0, -52.0), at(7.0, -42.0), at(17.0, -32.0), at(15.0, 0.0)], c.a(0.33 * warrior));
        for k in 0..4 {
            let v = -12.0 - 6.0 * k as f32;
            g.line(&[at(-12.0, v), at(0.0, v - 2.5), at(12.0, v)], 1.5, hex(0xCDB8FF).a(0.7 * warrior));
        }
        g.line(&[at(1.0, -48.0), at(5.0, -47.0)], 1.8, hex(0xFFF2C0).a(warrior));
        let k = s.own(17).map_or(0.0, |q| hill(q, 0.15, 0.3, 0.36, 0.44) - 1.6 * hill(q, 0.38, 0.46, 0.6, 0.85));
        let a = -0.5 - 0.9 * k;
        let hand = at(17.0, -26.0);
        g.line(&[at(12.0, -30.0), hand], 5.0, c.a(0.5 * warrior));
        let tip = (hand.0 + m * a.cos() * (24.0 + 16.0 * (-k).max(0.0)), hand.1 + a.sin() * 24.0);
        g.line(&[hand, tip], 3.4, hex(0xCDB8FF).a(0.7 * warrior));
        g.line(&[hand, tip], 1.2, hex(0xFFFFFF).a(warrior));
    }

    let mut sun = Kit::new(LIGHT, hex(0xFF8A1F), hex(0xFF8A1F), hex(0x2B4C8C), hex(0xFFD93B), Hair::Spikes);
    (sun.belt, sun.band, sun.sleeve, sun.eye) = (hex(0x23232B), Some(hex(0x3C5FA8)), hex(0xF07A14), if fox > 0.3 { hex(0xE02A2A) } else { hex(0x2F7BD8) });
    let mut moon = Kit::new(hex(0xF6D9BD), hex(0xE8EBF2), hex(0x3A4A86), hex(0x5A6070), hex(0x23283A), Hair::Tail);
    (moon.belt, moon.eye) = (hex(0x7A5CC8), hex(0xD8202A));

    // The copies stand beside him, and come one by one.
    let near = |c: f32| done(q, c - 0.13, c);
    if let Some(q5) = s.own(5) {
        for i in 0..4 {
            let mut c = *na;
            c.at.0 += [-13.0, 11.0, 23.0, 34.0][i as usize];
            c.fade = 0.9 * smooth(0.36 + 0.05 * i as f32, 0.46 + 0.05 * i as f32, q5);
            person(g, &c, &sun);
            smoke(g, r(b.x, b.y, b.w, b.h), c.at.0, 15.0, done(q5, 0.34 + 0.05 * i as f32, 0.75 + 0.05 * i as f32), hex(0xE6EAF2));
        }
    }
    if s.own(6).is_some() {
        for k in 0..4 {
            let i = 3 - k;
            let c0 = 0.17 + 0.22 * k as f32;
            let f = near(c0);
            let mut c = *na;
            let from = na.at.0 + [-13.0, 11.0, 23.0, 34.0][i];
            c.at.0 = from + (sa.at.0 - na.way * 21.0 - from) * f;
            c.at.1 -= (f * PI).sin() * [0.0, 9.0, 3.0, 11.0][k];
            c.legs = if f > 0.0 { (t * 15.0).sin() * 7.0 } else { c.legs };
            c.pose([(16.0, -28.0), (-6.0, -20.0)], f);
            if q < c0 + 0.02 {
                person(g, &c, &sun);
            }
            burst(g, (c.at.0 + na.way * 9.0, base - 28.0), (q - c0) / 0.07, 1.4, FLASH);
            smoke(g, b, c.at.0, 17.0, done(q, c0 + 0.02, c0 + 0.2), hex(0xE6EAF2));
        }
    }

    if s.own(8).is_some_and(|q| q > 0.33) {
        // What was left of him.
        let f = done(q, 0.33, 0.6);
        let x = na.at.0.max(sa.at.0) * 0.0 + s.w.homes()[0] + 4.0 * f;
        let (sn, cs) = (0.3 + 2.4 * f).sin_cos();
        let y = base - 18.0 - 14.0 * f * (1.0 - f) + 12.0 * f;
        g.line(&[(x - cs * 9.0, y - sn * 9.0), (x + cs * 9.0, y + sn * 9.0)], 8.0, hex(0x8A5A34).a(1.0 - smooth(0.75, 0.95, q)));
        g.circle(x + cs * 10.0, y + sn * 10.0, 3.2, hex(0xD9AE7A).a(1.0 - smooth(0.75, 0.95, q)));
        smoke(g, b, x, 26.0, done(q, 0.33, 0.7), hex(0xE6EAF2));
    }
    person(g, sa, &moon);
    person(g, na, &sun);
    // The whiskers on his cheek.
    for v in [-34.8, -33.4] {
        g.line(&[na.pt(0.2, v), na.pt(2.4, v + 0.2)], 0.5, hex(0x7A4A32).a(na.fade));
    }
    effects(g, w, FLASH);

    let star = |x: f32, y: f32, rad: f32, a: f32, c: Col| {
        let l: Vec<_> = (0..8).map(|k| (a + k as f32 * TAU / 8.0, if k % 2 == 0 { rad } else { rad * 0.32 })).map(|(a, d)| (x + a.cos() * d, y + a.sin() * d)).collect();
        g.fill_poly(&l, c);
    };
    // A ball of wind, turning in the hand.
    let spiral = |c: P, k: f32| {
        orb(g, c, 5.6 * k, sky);
        for i in 0..3 {
            let a0 = t * 15.0 + i as f32 * TAU / 3.0;
            let l: Vec<_> = (0..7).map(|j| j as f32).map(|j| (c.0 + (a0 + j * 0.45).cos() * (1.0 + j) * k, c.1 + (a0 + j * 0.45).sin() * (1.0 + j) * k)).collect();
            g.line(&l, 1.0, hex(0xFFFFFF).a(0.9 * k));
        }
    };
    let birds = |c: P, k: f32| {
        orb(g, c, 3.4 * k, hex(0x7FB4FF));
        for i in 0..6 {
            let a = i as f32 * TAU / 6.0 + (t * 14.0).floor() * 0.7;
            bolt(g, c, (c.0 + a.cos() * 15.0, (c.1 + a.sin() * 14.0).min(base)), t, i, 1.0, hex(0xBFD8FF).a(k));
        }
    };
    match s.m {
        Own(3) => {
            for i in 0..5 {
                // They meet in the air, each a little higher or lower.
                let f = (q * 5.0 - i as f32 - 0.25) / 0.42;
                let y = base - 20.0 - 17.0 * rnd(i, 2);
                let steel = hex(0xC9D0DC);
                if (0.0..1.0).contains(&f) {
                    star(na.at.0 + 12.0 + (cx - na.at.0 - 15.0) * f, y, 4.0, t * 26.0, steel);
                    star(sa.at.0 - 12.0 + (cx - sa.at.0 + 15.0) * f, y, 4.0, -t * 26.0, steel);
                }
                burst(g, (cx, y), (f - 1.0) / 0.5, 1.2, FLASH);
                let down = (f - 1.0) / 0.9;
                if (0.0..1.0).contains(&down) {
                    for m in [-1.0, 1.0] {
                        star(cx + m * 15.0 * down, y - 10.0 * down + 40.0 * down * down, 3.2, t * 20.0, steel.a(1.0 - down));
                    }
                }
            }
        }
        Own(7) => {
            let lip = sa.pt(9.0, -34.0);
            let long = (na.pt(12.0, 0.0).0 - lip.0).abs();
            flames(g, lip, sa.way * long, t, (q - 0.32) * 3.4, 1.4, [hex(0xFFF6C8), hex(0xFFB02E), hex(0xF0431C)]);
            let k = hill(q, 0.38, 0.46, 0.76, 0.86);
            let c = na.pt(13.0, -27.0);
            for m in [-1.0, 1.0] {
                for i in 0..6 {
                    let f = (t * 2.6 + spread(i)).fract();
                    g.circle(c.0 - na.way * 30.0 * f, c.1 + m * (6.0 + 19.0 * f), 2.0 + 3.0 * f, hex(0xFF9A2E).a(0.6 * k * (1.0 - f)));
                }
            }
            g.ring(c.0, c.1, 9.0 + (t * 30.0).sin(), 1.6, hex(0xBFE6FF).a(k));
        }
        Own(9) => {
            let k = hill(q, 0.1, 0.16, 0.88, 0.96);
            let h = sa.pt(sa.hands[0].0, sa.hands[0].1);
            let a = -0.9 + (sa.hands[0].1 + 42.0) * 0.045;
            let tip = (h.0 + sa.way * a.cos() * 21.0, h.1 + a.sin() * 21.0);
            g.line(&[h, tip], 1.9, hex(0xE8EEF8).a(k));
            for j in 0..3 {
                let c = 0.34 + 0.2 * j as f32;
                let f = done(q, c - 0.06, c + 0.12);
                if f > 0.0 && f < 1.0 {
                    let l: Vec<_> = (-5..=5).map(|i| i as f32 * 0.2).map(|a| (sa.at.0 + sa.way * (8.0 + 22.0 * a.cos()), base - 27.0 + 22.0 * a.sin())).collect();
                    g.line(&l, 2.4 * (1.0 - f), hex(0xDDEBFF).a(1.0 - f));
                }
            }
        }
        Own(10) => {
            let (from, to) = (sa.pt(14.0, -34.0), (b.x - 12.0, base - 36.0));
            let p = if q < 0.24 { sa.pt(sa.hands[0].0, sa.hands[0].1 - 6.0) } else if q < 0.56 { mid(from, to, done(q, 0.24, 0.56)) } else { mid((to.0, base - 13.0), from, done(q, 0.56, 0.86)) };
            if q < 0.88 {
                let a = t * if q < 0.24 { 6.0 } else { 24.0 };
                star(p.0, p.1, 11.0, a, hex(0xB9C2D2));
                g.circle(p.0, p.1, 3.2, hex(0x454C5C));
                g.circle(p.0, p.1, 1.5, hex(0x14161C));
            }
        }
        Own(11) => {
            // One copy helps him to shape it.
            let mut c = *na;
            c.at.0 += na.way * 25.0;
            c.way = -na.way;
            c.fade = 0.85 * hill(q, 0.08, 0.2, 0.8, 0.9);
            c.pose([(11.0 + 2.0 * (t * 22.0).sin(), -30.0), (11.0 - 2.0 * (t * 22.0).sin(), -25.0)], 1.0);
            person(g, &c, &sun);
            spiral(na.pt(14.0, -28.0), smooth(0.2, 0.75, q));
        }
        Own(12) => {
            spiral(na.pt(12.0, -24.0), 0.8);
            birds(sa.pt(5.0, -8.0), smooth(0.1, 0.4, q));
        }
        Own(13) | Own(21) | Own(22) => {
            let big = if s.own(13).is_some() { 1.0 } else { 1.35 };
            let on = match s.m {
                Own(21) => smooth(0.05, 0.6, q),
                Own(22) => 1.0 - smooth(0.52, 0.56, q),
                _ => 1.0 - smooth(0.6, 0.66, q),
            };
            if on > 0.02 {
                spiral(na.pt(na.hands[0].0 + 3.0, na.hands[0].1 - 1.0), on * big);
                birds(sa.pt(sa.hands[0].0 + 2.0, sa.hands[0].1), on);
            }
            let (a, z) = if s.own(13).is_some() { (0.28, 0.64) } else { (0.2, 0.55) };
            let k = hill(q, a, a + 0.03, z, z + 0.05);
            if s.own(21).is_none() && k > 0.02 {
                let c = (cx, base - 27.0);
                halo(g, c.0, c.1, 30.0 * big, hex(0xCFE6FF).a(0.8 * k));
                for i in 0..3 {
                    let f = (t * 2.0 + i as f32 / 3.0).fract();
                    g.ring(c.0, c.1, 4.0 + 46.0 * f, 1.7, sky.a(k * (1.0 - f)));
                }
                g.circle(c.0, c.1, (5.0 + 5.0 * done(q, a, z)) * k, hex(0xFFFFFF));
            }
            if s.own(22).is_some() {
                g.rect(r(b.x - 4.0, b.y, b.w + 8.0, b.h), 0.0, hex(0xFFFFFF).a(0.85 * hill(q, 0.5, 0.56, 0.58, 0.75)));
                smoke(g, b, cx, 100.0, done(q, 0.58, 1.0), hex(0xAEB6C4));
            } else {
                burst(g, (cx, base - 27.0), (q - 0.64) / 0.16, 3.0, FLASH);
            }
        }
        Own(16) => {
            burst(g, sa.pt(8.0, -26.0), (q - 0.42) / 0.16, 2.2, hex(0xFFC890));
            for i in 0..3 {
                let f = done(q, 0.42, 0.7);
                if f > 0.0 && f < 1.0 {
                    let x = sa.at.0 - 6.0 + 6.0 * i as f32;
                    g.line(&[(x + 5.0, base - 44.0), (x - 5.0, base - 10.0)], 2.6 * (1.0 - f), hex(0xFFE2C0).a(1.0 - f));
                }
            }
        }
        Own(17) => {
            burst(g, na.pt(8.0, -28.0), (q - 0.44) / 0.16, 2.2, hex(0xDCCBFF));
            let f = done(q, 0.4, 0.62);
            if f > 0.0 && f < 1.0 {
                let l: Vec<_> = (-6..=6).map(|i| i as f32 * 0.17).map(|a| (sa.at.0 + sa.way * (16.0 + 46.0 * f + 12.0 * a.cos()), base - 27.0 + 24.0 * a.sin())).collect();
                g.line(&l, 3.0 * (1.0 - f) + 0.5, hex(0xDCCBFF).a(1.0 - f));
            }
        }
        Own(18) => {
            // Black flames that cling to the fox, until he leaps out of them.
            let e = sa.pt(4.0, -37.0);
            halo(g, e.0, e.1, 9.0, hex(0xE02A2A).a(hill(q, 0.05, 0.18, 0.35, 0.5)));
            let k = hill(q, 0.28, 0.42, 0.7, 0.92);
            for i in 0..16 {
                let f = (t * 1.5 + spread(i)).fract();
                let x = s.w.homes()[0] + (spread(i * 3) - 0.5) * 34.0;
                let y = base - 34.0 * f * (0.5 + 0.5 * rnd(i, 1));
                g.circle(x, y, 4.6 * (1.0 - f) + 0.6, hex(0xB04A6A).a(0.8 * k));
                g.circle(x, y, 3.7 * (1.0 - f) + 0.3, hex(0x0A0A10).a(k));
            }
        }
        Own(19) => {
            // The fox gathers a dark ball, the warrior bends a bow of light.
            let k = smooth(0.06, 0.38, q);
            let (p, n) = (na.pt(20.0, -40.0), sa.pt(18.0, -33.0));
            let f = done(q, 0.42, 0.54);
            for i in 0..12 {
                let v = (t * 1.3 + spread(i)).fract();
                let a = i as f32 * 1.9;
                let c = if i % 2 == 0 { hex(0xFF5C5C) } else { hex(0x5C8CFF) };
                g.circle(p.0 + a.cos() * 25.0 * (1.0 - v), p.1 + a.sin() * 18.0 * (1.0 - v), 1.6, c.a(v * k * (1.0 - smooth(0.38, 0.42, q))));
            }
            let c = (cx, base - 33.0);
            if f < 1.0 {
                orb(g, mid(p, c, f), 7.5 * k, hex(0x7A3BD0));
                let bow: Vec<_> = (-6..=6).map(|i| i as f32 / 6.0).map(|u| (n.0 - sa.way * 8.0 * u * u, n.1 + u * 20.0)).collect();
                g.line(&bow, 2.6, hex(0xB79CFF).a(k * (1.0 - f)));
                let tip = mid(n, c, f);
                g.line(&[(tip.0 - sa.way * 20.0, tip.1), tip], 2.8, hex(0xE9DDFF).a(k));
            }
            let z = done(q, 0.54, 0.86);
            if z > 0.0 && z < 1.0 {
                halo(g, c.0, c.1, 20.0 + 50.0 * z, hex(0xD9A8FF).a(1.0 - z));
                g.circle(c.0, c.1, 6.0 + 34.0 * z, hex(0xF6EEFF).a((1.0 - z) * 0.9));
                for i in 0..3 {
                    g.ring(c.0, c.1, (12.0 + 14.0 * i as f32) * (0.4 + 1.6 * z), 2.0, hex(0xFFC890).a(1.0 - z));
                }
            }
            smoke(g, b, cx, 90.0, done(q, 0.6, 1.0), hex(0x9CA2B2));
        }
        Own(23) => {
            // Rain that ends, and a little light.
            for i in 0..20 {
                let f = (t * 1.8 + spread(i)).fract();
                let x = b.x + b.w * rnd(i, 7);
                g.line(&[(x, b.y + b.h * f), (x - 1.0, b.y + b.h * f + 5.0)], 0.8, hex(0xA9C8E8).a(0.5 * (1.0 - smooth(0.6, 0.95, q))));
            }
            halo(g, cx, b.y + 6.0, 40.0, hex(0xFFE9B0).a(0.5 * smooth(0.6, 1.0, q)));
        }
        Own(24) => halo(g, cx, b.y + 6.0, 40.0, hex(0xFFE9B0).a(0.5)),
        Own(25) => {
            halo(g, cx, b.y + 6.0, 40.0, hex(0xFFE9B0).a(0.5 * (1.0 - smooth(0.7, 1.0, q))));
            halo(g, cx, base - 27.0, 15.0, hex(0xFFE9B0).a(0.9 * hill(q, 0.42, 0.5, 0.8, 0.92)));
            burst(g, (cx, base - 27.0), (q - 0.44) / 0.16, 1.0, FLASH);
        }
        _ => {}
    }
}

// Luke is 0, Vader is 1.
pub const SABERS: &[Beat] = &[
    (2.8, 1, Enter), (2.6, 0, Enter), (1.8, 0, Own(1)), (1.8, 1, Own(2)), (2.4, 0, Own(3)), (1.2, 2, Close), (2.0, 0, Jabs), (2.0, 1, Hammer), (2.8, 2, Own(4)), (1.8, 0, Spin), (1.9, 1, Duck), (2.0, 1, Own(5)),
    (4.4, 1, Own(6)), (1.8, 0, Fly), (2.0, 0, Flurry), (2.0, 1, Pass), (1.2, 2, Part), (2.8, 1, Own(7)), (3.0, 2, Own(12)), (1.1, 2, Close), (1.8, 1, Smash), (1.5, 0, Flip), (3.4, 2, Own(8)),
    (1.2, 2, Close), (1.9, 1, Slam), (1.8, 0, Slide), (2.4, 0, Own(11)), (2.8, 1, Own(9)), (2.4, 0, Own(10)), (1.1, 2, Close), (2.0, 0, Catch), (1.8, 1, Kick), (1.9, 1, Fly), (1.8, 0, Sweep), (1.2, 2, Close),
    (1.8, 2, Own(13)), (2.0, 0, Flurry), (2.0, 1, Pass), (1.9, 1, Jabs), (2.0, 0, Air), (1.8, 0, Upper), (1.8, 2, Own(14)), (1.2, 2, Part), (3.0, 2, Own(15)), (1.2, 2, Close), (2.8, 0, Own(4)), (2.0, 0, Hammer), (1.8, 0, Kick), (1.8, 1, Sweep), (1.9, 0, Duck), (1.8, 1, Spin), (2.0, 0, Jabs), (1.8, 1, Head),
    (1.2, 2, Part), (2.2, 0, Own(16)), (3.4, 0, Own(17)), (3.2, 1, Own(18)), (2.4, 2, Own(19)), (3.0, 2, Own(20)), (3.0, 2, Own(21)), (2.4, 1, Own(22)), (3.6, 2, Own(23)),
];
pub fn saber(w: &mut World, n: u8, who: usize, q: f32) {
    let (t, base, reach, cx, homes) = (w.t, w.base, w.reach, w.cx(), w.homes());
    let h = |a: f32, b: f32, c: f32, d: f32| hill(q, a, b, c, d);
    let mut fx = std::mem::take(&mut w.fx);
    let (a, o) = w.two(who % 2);
    let dir = a.way;
    let (xa, xo) = (a.at.0, o.at.0);
    match n {
        1 | 2 => a.pose([(12.0, -25.0), (-4.5, -15.5)], h(0.1, 0.3, 0.8, 1.0)),
        3 => {
            // A wheel to the left, a wheel to the right, and ready.
            let s = q * TAU * 3.0;
            a.pose([(9.0 + 4.0 * s.cos(), -28.0 + 5.0 * s.sin()), (-4.0, -20.0)], h(0.02, 0.12, 0.8, 0.95));
            o.pose([(9.0, -25.0), (8.0, -22.0)], h(0.3, 0.5, 0.9, 1.0));
        }
        4 => {
            // Blade on blade: first one gives way, then the other.
            let c = (xa + xo) * 0.5;
            let k = h(0.0, 0.12, 0.84, 0.96);
            let push = (q * 9.0).sin() * 7.0 * k;
            a.at.0 += (c - dir * reach * 0.44 - xa) * k + push;
            o.at.0 += (c + dir * reach * 0.44 - xo) * k + push;
            for s in [a, o] {
                s.pose([(11.0, -28.0), (9.0, -25.0)], k);
                s.lean += 0.2 * k;
                s.legs += 5.0 * k;
                s.at.0 += (t * 44.0).sin() * 0.5 * k;
            }
        }
        5 => {
            a.pose([(5.0, -20.0), (17.0, -28.0)], h(0.1, 0.24, 0.5, 0.7));
            let room = 40.0f32.min(if dir > 0.0 { w.b.x + w.b.w - 13.0 - xo } else { xo - w.b.x - 13.0 });
            let (_, o) = w.two(who % 2);
            o.at.0 += dir * room * smooth(0.24, 0.6, q);
            o.lean -= 0.4 * h(0.24, 0.32, 0.6, 0.85);
            o.legs += 5.0 * h(0.24, 0.32, 0.7, 0.9);
            fx.push(Fx::Dust(xo + dir * room * smooth(0.24, 0.6, q), (q - 0.28) / 0.6));
            fx.push(Fx::Ring((xa + dir * 18.0, base - 28.0), (q - 0.22) / 0.3));
        }
        6 => {
            a.pose([(-4.0, -20.0), (16.0 + 2.0 * (q * 26.0).sin(), -33.0)], h(0.02, 0.08, 0.86, 0.96));
            for k in 0..5 {
                let c = 0.18 + 0.165 * k as f32;
                let f = done(q, c - 0.05, c + 0.04);
                let (up, down) = ((8.0, -42.0), (15.0, -15.0));
                o.pose([if k % 2 == 0 { mid(up, down, f) } else { mid(down, up, f) }, (4.0, -22.0)], h(c - 0.08, c - 0.05, c + 0.04, c + 0.08));
                o.lean += 0.15 * h(c - 0.05, c, c + 0.02, c + 0.08);
            }
        }
        7 => {
            a.pose([(-10.0, -30.0), (6.0, -22.0)], h(0.02, 0.12, 0.16, 0.22));
            a.pose([(16.0, -29.0), (-4.0, -18.0)], h(0.18, 0.24, 0.84, 0.95));
            for c in [0.42, 0.66] {
                let k = h(c - 0.08, c - 0.02, c + 0.03, c + 0.12);
                if c < 0.5 {
                    o.lean -= 0.7 * k;
                    o.at.1 += 5.0 * k;
                } else {
                    o.at.1 -= 12.0 * k;
                    o.legs += 5.0 * k;
                }
            }
        }
        8 => {
            // Back to back against a hail of bolts.
            a.go(q * 3.4, 0.0, 0.7, cx - 8.0);
            o.go(q * 3.4, 0.0, 0.7, cx + 8.0);
            let k = h(0.18, 0.24, 0.86, 0.96);
            for (s, side, d) in [(a, -1.0, 0.0), (o, 1.0, 0.5)] {
                if q > 0.18 {
                    s.way = side;
                }
                let v = (q * 13.0 + d).fract();
                let n = (q * 13.0 + d) as i32;
                s.pose([(12.0, if n % 2 == 0 { -38.0 + 18.0 * v } else { -20.0 - 18.0 * v }), (6.0, -23.0)], k);
            }
        }
        9 => {
            // Lifted by nothing at all.
            a.pose([(-4.0, -20.0), (15.0, -36.0)], h(0.05, 0.18, 0.78, 0.9));
            let k = h(0.15, 0.32, 0.74, 0.82);
            o.at.1 -= 11.0 * k;
            o.pose([(3.0, -31.0), (1.0, -31.0)], k);
            o.legs = 4.8 - 3.0 * k + 2.5 * k * (t * 13.0).sin();
            o.lean -= 0.12 * k;
            fx.push(Fx::Dust(xo, (q - 0.82) / 0.18));
        }
        10 => {
            // The blade lies out of reach. He stretches out his hand, and it comes.
            a.at.1 += 5.0 * (1.0 - smooth(0.5, 0.75, q));
            a.lean += 0.2 * (1.0 - smooth(0.5, 0.75, q));
            a.pose([(16.0, -27.0), (-4.0, -17.0)], h(0.05, 0.2, 0.7, 0.95));
            o.go(q * 2.4, 0.4, 2.0, xa + dir * (reach + 8.0));
            o.pose([(8.0, -42.0), (5.0, -40.0)], h(0.5, 0.65, 0.72, 0.8));
        }
        11 => {
            // A stroke that misses, and cuts a pipe.
            a.pose([(9.0, -44.0), (4.0, -40.0)], h(0.08, 0.2, 0.26, 0.32));
            a.pose([(17.0, -34.0), (4.0, -22.0)], h(0.28, 0.33, 0.5, 0.7));
            o.at.0 += dir * 12.0 * h(0.24, 0.34, 0.8, 1.0);
            o.pose([(6.0, -39.0), (5.0, -36.0)], h(0.4, 0.5, 0.8, 0.95));
            fx.push(Fx::Burst((cx, w.b.y + 13.0), (q - 0.31) / 0.14, 1.6));
        }
        12 => {
            for s in [a, o] {
                s.lean -= 0.12 * h(0.1, 0.2, 0.8, 0.95);
                s.pose([(9.0, -20.0), (3.0, -18.0)], h(0.1, 0.2, 0.8, 0.95));
            }
        }
        15 => {
            // A long look, circling.
            for s in [a, o] {
                let side = s.way;
                s.at.0 += side * 14.0 * (q * TAU).sin();
                s.legs = 4.0 + 3.0 * (q * TAU * 3.0).sin();
                s.pose([(6.0, -38.0), (4.0, -35.0)], h(0.1, 0.25, 0.8, 0.95));
            }
        }
        16 => {
            // He looks at his blade, and throws it away.
            a.pose([(13.0, -27.0), (-4.5, -15.5)], h(0.05, 0.2, 0.4, 0.5));
            a.pose([(-13.0, -26.0), (-4.5, -15.5)], h(0.48, 0.58, 0.68, 0.85));
            o.lean -= 0.1 * h(0.6, 0.7, 0.85, 1.0);
        }
        17 | 18 => {
            // Lightning from above. In the end the other steps in between.
            let (l, v) = if n == 17 { (a, o) } else { (o, a) };
            let k = if n == 17 { smooth(0.12, 0.2, q) } else { 1.0 - smooth(0.36, 0.42, q) };
            l.at.1 += 6.0 * k;
            l.lean += (0.35 + 0.08 * (t * 37.0).sin()) * k;
            l.pose([(9.0, -30.0 + 4.0 * (t * 31.0).sin()), (-9.0, -26.0 + 4.0 * (t * 28.0).cos())], k);
            if n == 17 {
                v.lean -= 0.1 * h(0.4, 0.5, 0.8, 1.0);
            } else {
                let lx = l.at.0;
                v.go(q * 3.2, 0.1, 1.2, lx + l.way * 17.0);
                v.pose([(6.0, -46.0), (-5.0, -45.0)], h(0.3, 0.4, 0.72, 0.85));
                v.lean -= 0.15 * h(0.3, 0.4, 0.72, 0.85);
                v.at.1 += 3.0 * h(0.5, 0.6, 0.75, 0.9);
            }
        }
        19 => {
            for s in [a, o] {
                let side = s.way;
                s.go(q * 2.4, 0.1, 1.4, cx - side * 12.0);
            }
        }
        20 => {
            // A hand on a shoulder.
            for (s, i) in [(a, 0), (o, 1)] {
                s.pose(if i == 1 { [(15.0, -30.0), (-4.5, -15.5)] } else { [(12.0, -23.0), (-4.5, -15.5)] }, h(0.12 + 0.2 * (1 - i) as f32, 0.3 + 0.2 * (1 - i) as f32, 0.84, 0.96));
                s.lean += 0.08 * h(0.5, 0.6, 0.7, 0.8);
            }
        }
        21 => {
            // Someone small rolls through.
            for s in [a, o] {
                let side = -s.way;
                s.at.0 += side * 16.0 * smooth(0.05, 0.25, q);
                s.lean += 0.12 * h(0.3, 0.45, 0.7, 0.85);
            }
        }
        22 => {
            a.pose([(9.0, -42.0), (-4.5, -15.5)], h(0.1, 0.3, 0.7, 0.9));
            o.pose([(9.0, -42.0), (-4.5, -15.5)], h(0.3, 0.45, 0.75, 0.9));
        }
        23 => {
            for (s, d) in [(a, 0.0), (o, 18.0)] {
                s.way = 1.0;
                s.at.0 += (homes[1] + 48.0 + d - s.at.0) * done(q, 0.08, 1.0);
                s.legs = (t * 8.0 + d).sin() * 5.0;
            }
        }
        _ => {}
    }
    w.fx = fx;
}

/// Luke against Vader, high above the stars.
pub fn sabers(g: &Gfx, b: R, t: f32) {
    let s = play(b, now(t, SABERS), t, 33.0, None, false, SABERS, saber);
    let (w, q) = (&s.w, s.q);
    let base = w.base;
    let cx = b.cx();
    let (lu, va) = (&w.s[0], &w.s[1]);
    let (green, red) = (hex(0x4BE36A), hex(0xFF3A3A));
    let night = s.during(SABERS, 13, 14);

    // A round window full of stars, and the hall around it.
    g.fill_poly(&(0..28).map(|i| i as f32 * TAU / 28.0).map(|a| (cx + a.cos() * 36.0, b.y + 28.0 + a.sin() * 25.0)).collect::<Vec<_>>(), hex(0x0C1226).a(1.0 - night));
    for i in 0..20 {
        let a = i as f32 * 2.4;
        let d = 34.0 * spread(i).sqrt();
        g.circle(cx + a.cos() * d, b.y + 28.0 + a.sin() * d * 0.68, 0.5 + 0.4 * rnd(i, 1), FG.a((0.3 + 0.5 * rnd(i, (t * 1.5) as i32)) * (1.0 - night)));
    }
    g.ring(cx, b.y + 28.0, 26.0, 0.8, hex(0x4A5268).a(0.5 * (1.0 - night)));
    for m in [-1.0, 1.0] {
        for k in 0..3 {
            let x = cx + m * (44.0 + 9.0 * k as f32);
            g.line(&[(x, b.y + 6.0), (x, base - 4.0)], 1.6, hex(0x2A3042).a(1.0 - night));
            let on = rnd(k + if m > 0.0 { 5 } else { 0 }, (t * 1.2) as i32) > 0.5;
            g.circle(x, b.y + 18.0 + 9.0 * k as f32, 1.2, if on { hex(0xFF9A3C) } else { hex(0x5C8CFF) }.a(0.8 * (1.0 - night)));
        }
    }
    g.line(&[(b.x + 4.0, base), (b.x + b.w - 4.0, base)], 1.2, hex(0x7C869C).a(0.6 - 0.4 * night));
    for i in 0..12 {
        let x = b.x + 8.0 + (b.w - 16.0) * i as f32 / 11.0;
        g.line(&[(x, base + 3.0), (x + (x - cx) * 0.06, base + 6.0)], 0.9, hex(0x7C869C).a(0.3 * (1.0 - night)));
    }
    if let Some(q) = s.own(12) {
        // Outside, one ship hunts another.
        let x = cx - 60.0 + 120.0 * q;
        let y = b.y + 24.0 + 5.0 * (q * 9.0).sin();
        for (dx, k) in [(14.0, 0), (-16.0, 1)] {
            let (x, y) = (x + dx, y + dx * 0.12 + 2.0 * (q * 14.0 + k as f32).sin());
            if (x - cx).abs() < 31.0 {
                if k == 0 {
                    g.line(&[(x - 5.0, y - 4.0), (x + 1.0, y), (x - 5.0, y + 4.0)], 1.3, hex(0xE6EAF2));
                    g.line(&[(x - 5.0, y), (x + 6.0, y)], 2.0, hex(0xE6EAF2));
                    halo(g, x - 7.0, y, 4.0, hex(0xFF7A5C).a(0.9));
                } else {
                    g.line(&[(x - 4.0, y - 5.5), (x - 4.0, y + 5.5)], 1.3, hex(0x9AA4B8));
                    g.line(&[(x + 4.0, y - 5.5), (x + 4.0, y + 5.5)], 1.3, hex(0x9AA4B8));
                    g.circle(x, y, 2.7, hex(0x9AA4B8));
                    let f = (q * 8.0).fract();
                    g.line(&[(x + 5.0 + 20.0 * f, y - 2.0 * f), (x + 11.0 + 20.0 * f, y - 2.6 * f)], 1.2, green.a(1.0 - f));
                }
            }
        }
        burst(g, (cx + 25.0, b.y + 20.0), (q - 0.7) / 0.1, 1.2, hex(0xFFC890));
        burst(g, (cx + 8.0, b.y + 31.0), (q - 0.45) / 0.1, 0.9, hex(0xFFC890));
    }

    let mut young = Kit::new(LIGHT, hex(0x4A5064), hex(0x3C4256), hex(0x767E92), hex(0xE0B25C), Hair::Long);
    (young.belt, young.hand) = (hex(0x9AA0B0), (LIGHT, 2.0));
    let mut dark = Kit::new(LIGHT, hex(0x3A3D4A), hex(0x2E313C), hex(0x555A6A), hex(0x23252E), Hair::Helmet);
    (dark.belt, dark.hand) = (hex(0x8A90A0), (hex(0x4A4E5C), 2.3));
    if night > 0.0 {
        let c = |c: Col| c.mix(hex(0x0A0A0E), 0.72 * night);
        for k in [&mut young, &mut dark] {
            (k.skin, k.top, k.sleeve, k.legs, k.shin, k.boots, k.belt, k.hair) = (c(k.skin), c(k.top), c(k.sleeve), c(k.legs), c(k.shin), c(k.boots), c(k.belt), c(k.hair));
            k.hand.0 = c(k.hand.0);
        }
    }
    // The cape.
    let f = |k: f32| (t * 4.0 + k).sin() * 1.6;
    let wide = va.legs.abs() + 6.0;
    let cape = [va.pt(4.0, -31.0), va.pt(-5.0, -31.0), va.pt(-9.0, -18.0 + f(1.0) * 0.4), va.pt(-wide - 5.0 + f(0.0), -3.0), va.pt(-2.0, -1.0), va.pt(wide * 0.4, -4.0)];
    let edge_of = [cape[1], cape[2], cape[3], cape[4]];
    g.fill_poly(&cape, hex(0x1B1D26).mix(hex(0x0A0A0E), night));
    g.line(&edge_of, 1.1, hex(0x656B80).a(1.0 - 0.8 * night));
    person(g, va, &dark);
    for (i, c) in [red, hex(0x5CC8FF), green].into_iter().enumerate() {
        let p = va.pt(0.5 + 1.9 * i as f32, -24.0);
        g.circle(p.0, p.1, 0.8, c.a(0.5 + 0.5 * (t * 5.0 + i as f32 * 2.0).sin()));
    }
    person(g, lu, &young);
    effects(g, w, hex(0xFFF6DC));

    // The blades follow the hand: up at rest, forward in a stroke.
    let done_with = past(&s, SABERS, 19);
    let mut len = [if past(&s, SABERS, 1) { 1.0 } else { 0.0 }, if past(&s, SABERS, 2) { 1.0 } else { 0.0 }];
    match s.m {
        Own(1) => len[0] = smooth(0.3, 0.5, q),
        Own(2) => len[1] = smooth(0.3, 0.5, q),
        Own(9) => len[0] = 1.0 - smooth(0.2, 0.3, q),
        Own(10) => len[0] = smooth(0.5, 0.62, q),
        Own(16) => len[0] = 1.0 - smooth(0.44, 0.52, q),
        Own(7) => len[1] = if (0.22..0.86).contains(&q) { 0.0 } else { 1.0 },
        Own(18) => len[1] = 1.0 - smooth(0.02, 0.12, q),
        _ => {}
    }
    if past(&s, SABERS, 16) {
        len[0] = 0.0;
    }
    if past(&s, SABERS, 18) || done_with {
        len[1] = 0.0;
    }
    let blade = |from: P, a: f32, way: f32, long: f32, c: Col| {
        let to = (from.0 + way * a.cos() * long, from.1 + a.sin() * long);
        for (w, k) in [(8.5, 0.14), (5.4, 0.3), (3.2, 0.8)] {
            g.line(&[from, to], w, c.a(k));
        }
        g.line(&[from, to], 1.5, hex(0xFFFFFF));
        to
    };
    let mut tips = [None, None];
    for (i, (p, c)) in [(lu, green), (va, red)].into_iter().enumerate() {
        if len[i] < 0.03 || p.thin.abs() < 0.12 {
            continue;
        }
        let (hx, hy) = p.hands[0];
        let out = smooth(9.0, 16.0, hx);
        let mut a = -1.15 * (1.0 - out) + (hy + 27.5) * 0.045 * out + (hy + 24.0) * 0.03 * (1.0 - out);
        if s.own(3).is_some() && i == 0 {
            a = -1.1 + hill(q, 0.0, 0.1, 0.84, 0.95) * q * TAU * 3.0;
        }
        if s.own(4).is_some() {
            a = -1.15 + 0.35 * hill(q, 0.0, 0.12, 0.84, 0.96) + 0.1 * (t * 9.0).sin();
        }
        if s.own(8).is_some() {
            a = (hy + 28.0) * 0.06;
        }
        let to = blade(p.pt(hx, hy), a + p.turn, p.way * p.thin.signum(), 24.0 * len[i], c);
        tips[i] = Some(to);
        halo(g, to.0, to.1, 9.0, c.a(0.25 + 0.3 * night));
    }

    match s.m {
        Own(4) => {
            let k = hill(q, 0.08, 0.14, 0.84, 0.92);
            let c = ((lu.at.0 + va.at.0) * 0.5, base - 38.0);
            halo(g, c.0, c.1, 15.0, hex(0xFFF6DC).a(0.9 * k));
            for i in 0..12 {
                let f = (t * 2.7 + spread(i)).fract();
                let a = i as f32 * 1.31;
                g.circle(c.0 + a.cos() * 20.0 * f, c.1 + a.sin() * 14.0 * f + 14.0 * f * f, 1.0, hex(0xFFD98A).a(k * (1.0 - f)));
            }
        }
        Own(6) => {
            for k in 0..5 {
                let c = 0.18 + 0.165 * k as f32;
                let f = done(q, c - 0.16, c);
                let rise = done(q, c - 0.16, c - 0.09);
                let from = (va.at.0 - va.way * 8.0 + 9.0 * rnd(k, 1), base - 6.0);
                let hit = lu.pt(20.0, -27.0);
                let up = (from.0 + va.way * 6.0, b.y + 13.0);
                let grey = hex(0x7C869C);
                if f > 0.0 && f < 1.0 {
                    let p = if rise < 1.0 { mid(from, up, rise) } else { mid(up, hit, done(q, c - 0.09, c)) };
                    let a = f * 7.0;
                    let l: Vec<_> = (0..4).map(|i| a + i as f32 * FRAC_PI_2).map(|a| (p.0 + a.cos() * 6.4, p.1 + a.sin() * 6.4)).collect();
                    g.fill_poly(&l, grey);
                    g.line(&[l[0], l[2]], 1.0, hex(0x4A5268));
                }
                burst(g, hit, (q - c) / 0.05, 1.5, hex(0xE6FFE0));
                // In two halves past him.
                let z = done(q, c, c + 0.16);
                if z > 0.0 && z < 1.0 {
                    for m in [-1.0, 1.0] {
                        let p = (hit.0 + va.way * 30.0 * z, (hit.1 + m * 11.0 * z + 24.0 * z * z).min(base - 2.0));
                        let a = m * z * 5.0;
                        let l: Vec<_> = (0..3).map(|i| a + i as f32 * FRAC_PI_2).map(|a| (p.0 + a.cos() * 6.0, p.1 + a.sin() * 6.0)).collect();
                        g.fill_poly(&l, grey.a(1.0 - z));
                        g.line(&[l[0], l[2]], 1.2, hex(0xFFB03A).a(1.0 - z));
                    }
                }
            }
        }
        Own(7) if (0.22..0.86).contains(&q) => {
            // It flies out in a circle and comes back.
            let f = done(q, 0.22, 0.86);
            let (x0, x1) = (va.pt(18.0, 0.0).0, b.x + 6.0);
            let p = (x0 + (x1 - x0) * (f * PI).sin(), base - 34.0 + 20.0 * smooth(0.35, 0.65, f));
            let a = t * 27.0;
            for m in [0.0, PI] {
                blade(p, a + m, 1.0, 12.0, red);
            }
        }
        Own(8) => {
            let k = hill(q, 0.18, 0.22, 0.9, 0.96);
            for (m, p, d) in [(-1.0, lu, 0.0), (1.0, va, 0.5)] {
                let v = q * 13.0 + d;
                let (f, n) = (v.fract(), v as i32);
                let (from, at) = ((cx + m * 80.0, base - 18.0 - 22.0 * rnd(n, 3)), p.pt(18.0, -28.0));
                let c = hex(0xFF5A3C);
                let (u, z) = if f < 0.5 { (mid(from, at, f * 2.0), mid(from, at, (f * 2.0 - 0.18).max(0.0))) } else {
                    let to = (cx + m * 75.0, b.y - 6.0 + 70.0 * rnd(n, 8));
                    (mid(at, to, f * 2.0 - 1.0), mid(at, to, (f * 2.0 - 1.18).max(0.0)))
                };
                g.line(&[u, z], 2.0, c.a(k));
                g.line(&[u, z], 0.8, hex(0xFFE1C4).a(k));
                if f > 0.5 {
                    burst(g, at, (f - 0.5) * 3.0, 0.9 * k, hex(0xFFF6DC));
                }
            }
        }
        Own(9) => {
            let c = lu.pt(1.0, -31.0);
            let k = hill(q, 0.2, 0.32, 0.72, 0.8);
            for i in 0..3 {
                let f = (t * 1.6 + i as f32 / 3.0).fract();
                g.ring(c.0, c.1, 12.0 * (1.0 - f) + 2.0, 1.0, hex(0xB9C2D8).a(0.6 * k * f));
            }
            let x = lu.at.0 + lu.way * 15.0;
            let f = done(q, 0.2, 0.45);
            if q > 0.2 {
                g.line(&[(x - 3.0, (base - 22.0 + 21.0 * f * f).min(base - 1.2)), (x + 3.0, (base - 22.0 + 21.0 * f * f).min(base - 1.2))], 2.0, hex(0xB9C2D8));
            }
        }
        Own(10) => {
            let from = (lu.at.0 + lu.way * 30.0, base - 1.2);
            let h = lu.pt(lu.hands[0].0, lu.hands[0].1);
            let f = smooth(0.22, 0.5, q);
            let p = arc(from, h, 6.0, f);
            if f < 1.0 {
                let (sn, cs) = (f * 9.0).sin_cos();
                g.line(&[(p.0 - cs * 3.0, p.1 - sn * 3.0), (p.0 + cs * 3.0, p.1 + sn * 3.0)], 2.0, hex(0xD8DEEC));
            }
            burst(g, h, (q - 0.5) / 0.15, 0.9, hex(0xE6FFE0));
        }
        Own(11) => {
            g.line(&[(cx - 32.0, b.y + 12.0), (cx - 2.0, b.y + 12.0)], 3.2, hex(0x5C667C));
            g.line(&[(cx + if q > 0.3 { 3.0 } else { -2.0 }, b.y + 12.0 + 3.0 * smooth(0.3, 0.4, q)), (cx + 32.0, b.y + 12.0)], 3.2, hex(0x5C667C));
            let k = hill(q, 0.3, 0.36, 0.8, 0.98);
            for i in 0..14 {
                let f = (t * 1.7 + spread(i)).fract();
                g.circle(cx + (rnd(i, 1) - 0.5) * 34.0 * f, b.y + 15.0 + 34.0 * f, 2.0 + 5.0 * f, hex(0xDCE4F0).a(0.4 * k * (1.0 - f)));
            }
        }
        Own(13) => {
            // The lights go out one after the other.
            for i in 0..4 {
                let c = 0.1 + 0.12 * i as f32;
                burst(g, (b.x + b.w * (0.2 + 0.2 * i as f32), b.y + 8.0), (q - c) / 0.1, 0.9, hex(0xFFD98A));
            }
        }
        Own(16) => {
            let f = done(q, 0.58, 0.9);
            if f > 0.0 {
                let p = arc(lu.pt(-13.0, -26.0), (lu.at.0 - lu.way * 22.0, base - 1.0), 8.0, f);
                g.line(&[(p.0 - 3.0, p.1), (p.0 + 3.0, p.1)], 2.0, hex(0xD8DEEC).a(1.0 - smooth(0.92, 1.0, q)));
            }
        }
        Own(17) | Own(18) => {
            let from = (cx - 8.0, b.y - 2.0);
            let k = if s.own(17).is_some() { smooth(0.1, 0.14, q) } else { 1.0 - smooth(0.66, 0.7, q) };
            // Once he holds up his arms, it strikes him instead.
            let took = s.own(18).map_or(0.0, |q| smooth(0.34, 0.42, q));
            if k > 0.05 {
                for i in 0..5 {
                    let to = if took < 0.5 { lu.pt(-8.0 + 4.0 * i as f32, -34.0 + 6.0 * (i % 3) as f32) } else { va.pt(-6.0 + 3.5 * i as f32, -46.0) };
                    bolt(g, (from.0 + 5.0 * i as f32, from.1), to, t, i, 1.2, hex(0xA58CFF).a(k));
                }
                halo(g, from.0 + 10.0, from.1, 18.0, hex(0xA58CFF).a(0.8 * k));
            }
            if s.own(18).is_some() {
                // Thrown back where it came from.
                let f = done(q, 0.66, 0.8);
                if f > 0.0 && f < 1.0 {
                    bolt(g, va.pt(0.0, -46.0), (from.0 + 10.0, from.1), t, 9, 3.0 * (1.0 - f), hex(0xD9CCFF));
                }
                burst(g, (from.0 + 10.0, b.y + 3.0), (q - 0.72) / 0.2, 3.0, hex(0xE9E2FF));
                g.rect(r(b.x - 4.0, b.y, b.w + 8.0, b.h), 0.0, hex(0xD9CCFF).a(0.35 * hill(q, 0.7, 0.74, 0.76, 0.9)));
            }
        }
        Own(21) => {
            // A small round friend on wheels, with a lot to say.
            let x = b.x - 12.0 + (b.w + 24.0) * smooth(0.0, 1.0, q);
            let y = base + (t * 17.0).sin() * 0.4;
            let (white, blue) = (hex(0xEEF1F6), hex(0x3D6FD0));
            for m in [-6.2, 6.2] {
                g.line(&[(x + m, y - 13.0), (x + m, y - 1.5)], 2.4, hex(0xC9D0DC));
            }
            g.rect(r(x - 5.0, y - 15.0, 10.0, 12.0), 1.5, white);
            g.rect(r(x - 3.2, y - 13.0, 6.4, 2.0), 0.4, blue);
            g.rect(r(x - 3.2, y - 9.0, 2.6, 4.0), 0.4, blue);
            let dome: Vec<_> = (0..=10).map(|i| PI + PI * i as f32 / 10.0).map(|a| (x + a.cos() * 5.2, y - 15.0 + a.sin() * 5.2)).collect();
            g.fill_poly(&dome, hex(0xB9C6DC));
            let look = (q * 9.0).sin() * 2.4;
            g.circle(x + look, y - 17.2, 1.4, hex(0x14161C));
            g.circle(x - look, y - 16.2, 0.8, if (t * 5.0) as i32 % 2 == 0 { red } else { hex(0x5CC8FF) });
            for i in 0..2 {
                let f = (q * 5.0 + 0.5 * i as f32).fract();
                g.circle(x + 7.0 + 5.0 * f, y - 21.0 - 9.0 * f, 1.3, hex(0x9FE2FF).a(1.0 - f));
            }
        }
        _ => {}
    }
}
