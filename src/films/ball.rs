//! Basketball: who does what, and where the ball is.
#![allow(non_snake_case, unused_mut, unused_assignments)]

use super::*;
use std::f32::consts::{PI, TAU};

#[allow(non_snake_case)]
struct G {
    T: f32,
    // the player, and another one
    M: Man,
    O: Man,
    // what the other one wears
    Kit2: V3,
    Ball: V2,
    // since the ball last hit wet ground; lightning
    Splash: f32,
    Flash: f32,
    t: f32,
    Spin: f32,
    Net: f32,
    Shake: f32,
    Back: f32,
    Under: f32,
    Deep: f32,
    Cheer: f32,
    Street: f32,
    Rain: f32,
    Night: f32,
    Clock: f32,
    Broken: f32,
    Paper: f32,
    Cup: f32,
    Slow: f32,
    Shot: V3,
    Far: f32,
    // The limbs, from the farthest to the nearest: from, to, radius at both ends, colour, how much light reaches it.
    Bone: [V4; 36 as usize],
    Kind: [V4; 36 as usize],
}
impl G {
    fn new(s: &Stage) -> G {
        G {
            T: s.t,
            M: Man::default(),
            O: Man::default(),
            Kit2: V3::default(),
            Ball: V2::default(),
            Splash: 0.0,
            Flash: 0.0,
            t: 0.0,
            Spin: 0.0,
            Net: 0.0,
            Shake: 0.0,
            Back: 0.0,
            Under: 0.0,
            Deep: 0.0,
            Cheer: 0.0,
            Street: 0.0,
            Rain: 0.0,
            Night: 0.0,
            Clock: 0.0,
            Broken: 0.0,
            Paper: 0.0,
            Cup: 0.0,
            Slow: 0.0,
            Shot: V3::default(),
            Far: 0.0,
            Bone: [V4::default(); 36 as usize],
            Kind: [V4::default(); 36 as usize],
        }
    }
}
// the floor, and the ball
const LAP: f32 = 135.0;
const F: f32 = -0.365;
const R: f32 = 0.060;
const RIM: V2 = v2(0.52, 0.235);
const WIDE: f32 = 0.098;
#[derive(Clone, Copy, Default)]
struct Man {
    hip: V2,
    neck: V2,
    hand0: V2,
    hand1: V2,
    foot0: V2,
    foot1: V2,
    face: f32,
    show: f32,
}
fn hump(x: f32) -> f32 {
    return 4.0 * sat(x) * (1.0 - sat(x));
}
// Feet of someone walking: `u` steps so far, `s` their length.
fn pace(u: f32, s: f32, lift: f32) -> V2 {
    let f = frac(u);
    return if f < 0.5 { v2(s * (0.5 - 2.0 * f), 0.0) } else { v2(s * (-0.5 + 2.0 * (f - 0.5)), lift * sin((f - 0.5) * TAU)) };
}
fn falls(_g: &mut G, t: f32, from: f32) -> f32 {
    return from - 2.5 * t * t;
}
// Standing at x, hips `up` above their usual height, leaning forward.
fn stand(m: &mut Man, x: f32, up: f32, lean: f32, face: f32, spread: f32) {
    m.show = 1.0;
    m.face = face;
    m.hip = v2(x, F + 0.235 + up);
    m.neck = m.hip + 0.188 * v2(sin(lean * face * 1.5), cos(lean));
    m.foot0 = v2(x - spread * face, F + max(up, 0.0));
    m.foot1 = v2(x + spread * face, F + max(up, 0.0));
    m.hand0 = m.hip + v2(0.055 * face, 0.035);
    m.hand1 = m.hip + v2(-0.040 * face, 0.030);
}
fn walk(m: &mut Man, x: f32, s: f32, face: f32, lean: f32) {
    { let mut m0 = *m; stand(&mut m0, x, 0.006 * sin(x * 40.0), lean, face, 0.0); *m = m0; };
    let u = x * 3.4 * face;
    let a = pace(u, s, 0.055);
    let b = pace(u + 0.5, s, 0.055);
    m.foot0 = v2(x, F) + a * v2(face, 1.0);
    m.foot1 = v2(x, F) + b * v2(face, 1.0);
    m.hand0 = m.hip + v2(0.075 * sin(u * TAU) * face, 0.035);
    m.hand1 = m.hip - v2(0.075 * sin(u * TAU) * face, -0.035);
}
// The ball under a hand: bounces `beat` times a second.
fn dribble(g: &mut G, m: &mut Man, s: f32, beat: f32, reach: f32, low: f32) {
    let f = frac(s / beat);
    m.hand0 = m.hip + v2(reach * m.face, low + 0.038 * cos(f * TAU));
    g.Ball = v2(m.hand0.x + 0.01 * m.face, lerp(F + R * 0.92, m.hand0.y - R * 0.9, abs(cos(f * PI))));
}
// After a hit on the floor at time 0 the ball bounces away, each time lower.
fn bounces(g: &mut G, b: f32, x: f32, v: f32, high: f32) {
    g.Ball.x = x + v * b;
    g.Ball.y = F + R + (if b < 0.62 { high * hump(b / 0.62) } else { if b < 1.08 { high * 0.52 * hump((b - 0.62) / 0.46) } else { if b < 1.42 { high * 0.25 * hump((b - 1.08) / 0.34) } else { 0.0 } } });
}
// From `from` into the basket in `len` seconds, then through the net and down. `s` counts from the throw.
fn shot(g: &mut G, s: f32, from: V2, len: f32, arc: f32, away: f32) {
    if s <= 0.0 {
        return;
    }
    let fly = s / len;
    let fall = s - len;
    g.Ball = lerp(from, RIM + v2(0.0, 0.02), min(fly, 1.0)) + v2(0.0, arc * hump(fly));
    g.Spin = 9.0 * s;
    if fall > 0.0 {
        let hit = sqrt((RIM.y + 0.02 - F - R) / 2.5);
        let b = fall - hit;
        g.Ball = v2(RIM.x - 0.02 * fall, falls(g, fall, RIM.y + 0.02));
        if b > 0.0 {
            bounces(g, b, RIM.x - 0.01, away, 0.24);
        }
    }
    g.Back = step(0.0, fall) * step(fall, 0.24);
    g.Net = ss(0.0, 0.07, fall) * exp(-max(fall - 0.1, 0.0) * 4.2);
}
// A jump shot that leaves the hand at s = .8.
fn jumper(g: &mut G, m: &mut Man, s: f32, x: f32, fade: f32) {
    let dip = ss(0.0, 0.35, s) * (1.0 - ss(0.42, 0.6, s));
    let j = hump((s - 0.48) / 0.95) * step(0.48, s) * step(s, 1.43);
    let over_ = ss(0.28, 0.74, s);
    let down = ss(2.4, 3.0, s);
    { let mut m0 = *m; stand(&mut m0, x - fade * 0.10 * ss(0.5, 1.4, s), 0.125 * j - 0.055 * dip, 0.09 * dip - fade * 0.16 * j, 1.0, 0.045); *m = m0; };
    m.foot0 += v2(0.02 * j + 0.05 * fade * j, -0.005 * j);
    m.foot1 += v2(-0.02 * j + 0.10 * fade * j, 0.0);
    let chest = m.hip + v2(0.03, 0.15);
    m.hand0 = lerp(chest + v2(0.095, -0.01), m.hip + v2(0.10 + 0.02 * ss(0.74, 0.9, s), 0.385), over_);
    m.hand1 = lerp(lerp(chest + v2(0.065, -0.025), m.hip + v2(0.055, 0.345), over_), m.hip + v2(-0.05, 0.03), ss(1.0, 1.7, s));
    m.hand0 = lerp(m.hand0, m.hip + v2(0.06, 0.05), down);
    g.Ball = lerp(m.hand0, m.hand1, 0.4) + v2(0.01, 0.035);
}
fn first(g: &mut G, t: f32) {
    let mut hip = V2::default();
    let mut lean = 0.05;
    // He comes in with the ball, stops, jumps and lets it fly.
    let go = ss(0.0, 2.9, t);
    let off = ss(6.6, 9.1, t);
    let x = lerp(-1.25 - g.Far, -0.44, go) - 0.85 * off * off;
    let walk_ = ss(0.0, 0.2, t) * (1.0 - ss(2.6, 2.95, t)) + ss(6.6, 6.9, t);
    let dip = ss(3.3, 3.75, t) * (1.0 - ss(3.85, 4.05, t));
    let jump = hump((t - 3.95) / 0.95) * step(3.95, t) * step(t, 4.9);
    hip = v2(x, F + 0.235 - 0.055 * dip + 0.125 * jump - 0.012 * walk_ + 0.006 * sin(t * 12.0) * walk_);
    g.M.face = if off > 0.0 { -1.0 } else { 1.0 };
    lean = 0.10 * walk_ + 0.09 * dip - 0.02 * jump;
    let u = x * 3.4;
    let a = pace(u, 0.20 * walk_, 0.055);
    let b = pace(u + 0.5, 0.20 * walk_, 0.055);
    g.M.foot0 = v2(x - 0.045 * (1.0 - walk_), F) + a + v2(0.02 * jump, 0.125 * jump * 0.96 - 0.02 * jump);
    g.M.foot1 = v2(x + 0.050 * (1.0 - walk_), F) + b + v2(-0.02 * jump, 0.125 * jump * 0.96);
    let chest = hip + v2(0.03, 0.15);
    // Dribble, gather, over the head, and hold the wrist up.
    let f = frac(t / 0.46);
    let up = ss(3.0, 3.5, t);
    let over_ = ss(3.75, 4.25, t);
    let down = ss(5.9, 6.5, t);
    let drib = hip + v2(0.105, 0.045 + 0.035 * cos(f * TAU));
    g.M.hand0 = lerp(lerp(drib, chest + v2(0.095, -0.01), up), hip + v2(0.10 + 0.02 * ss(4.25, 4.4, t), 0.385), over_);
    g.M.hand0 = lerp(g.M.hand0, hip + v2(0.08, 0.10 + 0.09 * hump((t - 6.0) / 0.5)), down);
    g.M.hand1 = lerp(hip + v2(-0.03 - 0.06 * sin(u * TAU) * walk_, 0.03), chest + v2(0.065, -0.025), up);
    g.M.hand1 = lerp(g.M.hand1, hip + v2(0.055, 0.345), over_);
    g.M.hand1 = lerp(g.M.hand1, hip + v2(-0.05, 0.03), ss(4.5, 5.2, t));
    g.Ball = v2(drib.x + 0.01, lerp(F + R * 0.92, drib.y - R * 0.9, abs(cos(f * PI))));
    g.Ball = lerp(g.Ball, lerp(g.M.hand0, g.M.hand1, 0.4) + v2(0.01, 0.035), ss(2.95, 3.2, t));
    g.Spin = t * 4.0;
    shot(g, t - 4.42, v2(-0.34, 0.300), 1.12, 0.155, 0.30);
    g.Cheer = ss(5.5, 5.7, t) * (1.0 - ss(6.6, 7.6, t));
    g.M.show = if g.Far > 0.0 { 1.0 } else { step(t, 9.1) };
    g.M.hip = hip;
    g.M.neck = hip + 0.188 * v2(sin(lean * g.M.face * 1.5), cos(lean));
}
// The drive: long steps, and up. `slow` draws the flight out; `far` is where he leaves the floor.
fn dunk(g: &mut G, s: f32, far: f32, wait: f32) {
    let run = sat(s / 2.35);
    let air = sat((s - 2.35) / (1.15 + wait));
    let e = s - wait;
    let hang = ss(3.42, 3.5, e) * (1.0 - ss(4.15, 4.25, e));
    let drop = sat((e - 4.2) / 0.42);
    let x = lerp(-1.25, far, run) + (0.30 - far) * air;
    let mut y = 0.215 * sin(min(air, 0.62) / 0.62 * PI / 2.0) - 0.06 * ss(0.62, 1.0, air);
    y = lerp(y, 0.145 + 0.012 * sin(s * 13.0) * hang, ss(3.3, 3.5, e));
    y *= 1.0 - drop * drop;
    let away = ss(6.9, 9.1, e);
    let x2 = -(1.75 + g.Far) * away * away;
    let party = ss(5.0, 5.3, e) * (1.0 - ss(6.7, 7.0, e));
    let hop = party * abs(sin(s * 6.5)) * 0.035;
    let hip = v2(x + x2 - 0.03 * drop, F + 0.232 + y + hop - 0.04 * hump((e - 4.55) / 0.45) * step(4.55, e));
    g.M.face = if e > 4.9 { -1.0 } else { 1.0 };
    g.M.show = if g.Far > 0.0 { 1.0 } else { step(e, 9.1) };
    let onfoot = step(s, 2.35);
    let u = x * 2.9 + x2 * 3.0;
    let walk_ = onfoot + away * step(0.01, away);
    let lean = 0.16 * onfoot + 0.10 * air * (1.0 - hang) - 0.10 * hang + 0.10 * walk_ * step(5.0, e);
    g.M.foot0 = v2(hip.x, F) + pace(u, 0.30 * sat(walk_), 0.09);
    g.M.foot1 = v2(hip.x, F) + pace(u + 0.5, 0.30 * sat(walk_), 0.09);
    // In the air one leg hangs, the other is pulled up.
    let up = ss(0.0, 0.25, air) * (1.0 - drop);
    g.M.foot0 = lerp(g.M.foot0, hip + v2(-0.11 - 0.03 * hang, -0.19 - 0.02 * hang), up);
    g.M.foot1 = lerp(g.M.foot1, hip + lerp(v2(0.045, -0.115), v2(0.06, -0.205), hang), up);
    if e > 4.2 && away <= 0.0 {
        g.M.foot0 = lerp(g.M.foot0, v2(hip.x - 0.07, F), drop);
        g.M.foot1 = lerp(g.M.foot1, v2(hip.x + 0.07, F), drop);
        g.M.foot0.y += hop * 0.8;
        g.M.foot1.y += hop * 0.8;
    }
    let f = frac(s / 0.42);
    let drib = hip + v2(0.125, 0.05 + 0.04 * cos(f * TAU));
    let gather = ss(2.0, 2.35, s);
    let high = ss(0.15, 0.55, air);
    let slam = ss(3.18, 3.36, e);
    let top = hip + lerp(v2(-0.055, 0.310), v2(0.13, 0.345), ss(2.95, 3.2, e));
    let grip = RIM + v2(-WIDE * 0.55, 0.012);
    g.M.hand0 = lerp(lerp(drib, hip + v2(0.10, 0.10), gather), top, high);
    g.M.hand0 = lerp(g.M.hand0, grip, slam * (1.0 - ss(4.2, 4.32, e)));
    g.M.hand1 = lerp(hip + v2(0.02 + 0.10 * sin(u * TAU) * onfoot, 0.05), hip + v2(0.14, 0.22), high * (1.0 - slam));
    g.M.hand0 = lerp(g.M.hand0, hip + v2(0.08, 0.05), ss(4.25, 4.6, e));
    g.M.hand0 = lerp(g.M.hand0, hip + v2(0.10, 0.35 + 0.02 * sin(s * 13.0)), party);
    g.M.hand1 = lerp(g.M.hand1, hip + v2(-0.115, 0.34 - 0.02 * sin(s * 13.0)), party);
    g.Ball = v2(drib.x + 0.01, lerp(F + R * 0.92, drib.y - R * 0.9, abs(cos(f * PI))));
    g.Ball = lerp(g.Ball, g.M.hand0 + v2(0.012, 0.040), gather);
    let fall = e - 3.36;
    if fall > 0.0 {
        let hit = 0.20;
        let b = fall - hit;
        g.Ball = v2(RIM.x - 0.02, lerp(RIM.y + 0.03, F + R, sat(fall / hit)));
        if b > 0.0 {
            bounces(g, b * 0.84, RIM.x - 0.02, 0.26, 0.34);
        }
    }
    g.Back = step(0.0, fall) * step(fall, 0.12);
    g.Net = ss(0.0, 0.05, fall) * exp(-max(fall - 0.1, 0.0) * 2.4) * 1.3;
    g.Shake = ss(0.0, 0.04, fall) * exp(-max(fall, 0.0) * 1.5);
    g.Spin = s * 5.0;
    g.Cheer = ss(3.3, 3.5, e) * (1.0 - ss(6.0, 7.6, e));
    g.M.hip = hip;
    g.M.neck = hip + 0.188 * v2(sin(lean * g.M.face * 1.5), cos(lean));
}
// Close to the rim: it bounces, runs round, leans in.
fn roll(g: &mut G, s: f32) {
    let in_ = (s - 1.0) / 0.75;
    let pop = (s - 1.75) / 0.62;
    let back = RIM + v2(WIDE * 0.98, R * 0.82);
    let on = RIM + v2(-WIDE * 0.95, R * 0.80);
    g.Ball = lerp(v2(-0.35, 0.52), back, sat(in_)) + v2(0.0, 0.13 * hump(in_));
    if pop > 0.0 {
        g.Ball = lerp(back, on, sat(pop)) + v2(0.0, 0.105 * hump(pop));
    }
    let r = s - 2.37;
    if r > 0.0 {
        let mut q = sat(r / 2.5);
        let a = PI + 15.2 * (q - 0.22 * q * q);
        let w = WIDE * lerp(0.95, 0.34, ss(0.62, 1.0, q));
        g.Ball = RIM + v2(cos(a) * w, sin(a) * w * 0.24 + R * lerp(0.80, 0.1, ss(0.7, 1.0, q)));
        g.Deep = 1.0 - 0.07 * sin(a);
        g.Back = step(0.0, sin(a)) * ss(0.0, 0.05, q);
        g.Spin = a * 1.5;
        let fall = r - 2.5;
        if fall > 0.0 {
            g.Ball = v2(RIM.x + w * cos(PI + 15.2 * 0.78) * (1.0 - ss(0.0, 0.2, fall)), falls(g, fall * 0.85, RIM.y));
            g.Back = step(fall, 0.30);
            g.Net = ss(0.0, 0.08, fall) * exp(-max(fall - 0.1, 0.0) * 3.2);
        }
    } else {
        g.Spin = s * 7.0;
    }
    g.Cheer = ss(4.8, 5.0, s) * (1.0 - ss(6.5, 8.0, s));
    let near_ = ss(0.0, 1.1, s) * (1.0 - ss(6.6, 8.5, s));
    g.Shot = { let q0 = lerp(v2(0.0, 0.0), RIM + v2(-0.06, -0.012), near_); v3(q0.x, q0.y, lerp(1.0, 2.35, near_)) };
    if s > 6.9 {
        g.Ball = v2(3.0, 0.0);
    }
}
// One against one: from hand to hand, past him, off the glass. Then he helps him up.
fn duel(g: &mut G, s: f32) {
    g.Kit2 = v3(0.48, 0.035, 0.030);
    let mut x = lerp(-1.25 - g.Far, -0.40, ss(0.0, 2.5, s));
    let mut swing = 0.0;
    let burst = ss(5.9, 7.1, s);
    let leap = sat((s - 7.1) / 0.9);
    x += 0.52 * burst + 0.25 * leap;
    if s < 2.5 {
        { let mut m0 = g.M; walk(&mut m0, x, 0.20, 1.0, 0.10); g.M = m0; };
        { let mut m0 = g.M; dribble(g, &mut m0, s, 0.46, 0.105, 0.045); g.M = m0; };
    } else if s < 5.9 {
        // Low, the ball from one hand to the other.
        let mut q = (s - 2.5) / 0.85;
        let n = floor(q);
        let f = frac(q);
        let dir = if fmod(n, 2.0) < 1.0 { 1.0 } else { -1.0 };
        swing = lerp(-dir, dir, ss(0.1, 0.9, f)) * (-1.0);
        { let mut m0 = g.M; stand(&mut m0, x + 0.035 * swing, -0.050, 0.22, 1.0, 0.085); g.M = m0; };
        let a = g.M.hip + v2(0.125, 0.0);
        let b = g.M.hip + v2(-0.085, 0.0);
        g.Ball = lerp(if dir > 0.0 { a } else { b }, if dir > 0.0 { b } else { a }, ss(0.15, 0.85, f));
        g.Ball.y = lerp(g.M.hip.y - 0.02, F + R, hump((f - 0.15) / 0.7));
        g.M.hand0 = a + v2(0.0, if f < 0.2 || f > 0.85 { 0.0 } else { 0.03 });
        g.M.hand1 = b + v2(0.0, if f > 0.8 { 0.0 } else { 0.03 });
        g.Spin = s * 6.0;
    } else if s < 7.1 {
        { let mut m0 = g.M; walk(&mut m0, x, 0.30, 1.0, 0.24); g.M = m0; };
        { let mut m0 = g.M; dribble(g, &mut m0, s, 0.36, 0.12, 0.02); g.M = m0; };
        if s > 6.3 && s < 6.65 {
            g.M.face = -1.0;
        }
    } else {
        let drop = sat((s - 8.2) / 0.4);
        let y = 0.20 * sin(leap * PI * 0.62) * (1.0 - drop);
        { let mut m0 = g.M; stand(&mut m0, x + 0.03 * drop, y, 0.04, 1.0, 0.05); g.M = m0; };
        g.M.foot0 = lerp(g.M.foot0, g.M.hip + v2(-0.08, -0.20), (1.0 - drop) * ss(0.0, 0.3, leap));
        g.M.foot1 = lerp(g.M.foot1, g.M.hip + v2(0.05, -0.12), (1.0 - drop) * ss(0.0, 0.3, leap));
        g.M.hand0 = lerp(g.M.hip + v2(0.10, 0.12), g.M.hip + v2(0.105, 0.37), ss(0.1, 0.6, leap));
        g.M.hand0 = lerp(g.M.hand0, g.M.hip + v2(0.05, 0.03), drop);
        g.Ball = g.M.hand0 + v2(0.015, 0.045);
        let fly = s - 7.85;
        let from = v2(0.475, 0.335);
        let pane = RIM + v2(WIDE + 0.045, 0.125);
        if fly > 0.0 {
            g.Ball = lerp(from, pane, sat(fly / 0.28));
        }
        if fly > 0.28 {
            g.Ball = lerp(pane, RIM + v2(0.01, 0.01), sat((fly - 0.28) / 0.26)) + v2(0.0, 0.03 * hump((fly - 0.28) / 0.26));
        }
        let fall = fly - 0.54;
        if fall > 0.0 {
            g.Ball = v2(RIM.x, falls(g, fall, RIM.y + 0.01));
            let b = fall - 0.43;
            if b > 0.0 {
                bounces(g, b, RIM.x, 0.30, 0.22);
            }
        }
        g.Back = step(0.0, fall) * step(fall, 0.24);
        g.Net = ss(0.0, 0.07, fall) * exp(-max(fall - 0.1, 0.0) * 4.2);
        g.Spin = s * 8.0;
        let back = ss(9.2, 11.0, s);
        let off = ss(12.9, 15.8, s);
        if s > 9.2 {
            { let mut m0 = g.M; walk(&mut m0, lerp(0.40, 0.175, back) - (1.5 + g.Far) * off, if off > 0.0 || back < 1.0 { 0.18 * step(0.01, back * (1.0 - back) + off) } else { 0.0 }, -1.0, 0.06); g.M = m0; };
            g.M.hand0 = lerp(g.M.hand0, g.M.hip + v2(-0.12, 0.03), during(s, 10.8, 12.6, 0.3));
        }
    }
    // The other: arms wide, always a moment late, and then his feet are gone.
    let lag = sin((s - 2.9) / 0.85 * PI) * step(2.5, s) * step(s, 5.9);
    let fell = ss(6.35, 6.75, s) * (1.0 - ss(11.3, 12.3, s));
    let off2 = ss(12.9, 15.8, s);
    { let mut m0 = g.O; stand(&mut m0, 0.03 + 0.035 * lag - 0.10 * ss(6.0, 6.5, s) - (1.5 + g.Far) * off2, -0.045 * (1.0 - ss(9.0, 10.0, s)), 0.12, -1.0, 0.085); g.O = m0; };
    g.O.hand0 = g.O.hip + v2(-0.15, 0.17 + 0.03 * sin(s * 7.0));
    g.O.hand1 = g.O.hip + v2(0.12, 0.20 - 0.03 * sin(s * 6.0));
    if off2 > 0.0 {
        { let mut m0 = g.O; walk(&mut m0, 0.03 - 0.10 - (1.5 + g.Far) * off2, 0.18, -1.0, 0.05); g.O = m0; };
    }
    g.O.hip = lerp(g.O.hip, v2(-0.06, F + 0.050), fell);
    g.O.neck = lerp(g.O.neck, v2(0.065, F + 0.175), fell);
    g.O.foot0 = lerp(g.O.foot0, v2(-0.235, F + 0.10 * during(s, 6.4, 7.2, 0.25)), fell);
    g.O.foot1 = lerp(g.O.foot1, v2(-0.20, F), fell);
    g.O.hand0 = lerp(g.O.hand0, v2(0.12, F + 0.02), fell);
    g.O.hand1 = lerp(g.O.hand1, lerp(v2(0.15, F + 0.02), v2(0.05, F + 0.24), ss(10.6, 11.2, s)), fell);
    g.Cheer = ss(6.4, 6.7, s) * 0.8 * (1.0 - ss(7.4, 8.0, s)) + ss(8.4, 8.6, s) * (1.0 - ss(9.8, 11.0, s));
}
// The last seconds: he throws from the other side of the court, and time nearly stops.
fn buzzer(g: &mut G, s: f32) {
    g.Clock = if s < 4.2 { 4.9 - s } else { max(0.7 - (s - 4.2) * 0.19, 0.0) };
    let mut x = lerp(-1.02, -0.70, ss(0.9, 3.0, s));
    g.Ball = lerp(v2(-1.5, 0.10), v2(-0.95, -0.02), sat(s / 0.8));
    if s < 0.8 {
        { let mut m0 = g.M; stand(&mut m0, -1.02, -0.01, 0.06, 1.0, 0.05); g.M = m0; };
        g.M.hand0 = g.M.hip + v2(0.12, 0.13);
        g.M.hand1 = g.M.hip + v2(0.06, 0.16);
    } else if s < 3.3 {
        { let mut m0 = g.M; walk(&mut m0, x, 0.24, 1.0, 0.16); g.M = m0; };
        { let mut m0 = g.M; dribble(g, &mut m0, s, 0.42, 0.12, 0.04); g.M = m0; };
    } else {
        { let mut m0 = g.M; jumper(g, &mut m0, s - 3.4, x, 0.0); g.M = m0; };
    }
    // In the air for four long seconds.
    let fly = sat((s - 4.25) / 3.9);
    g.Slow = during(s, 4.5, 8.3, 0.6);
    if s > 4.25 {
        g.Ball = lerp(v2(-0.58, 0.32), RIM + v2(-WIDE * 0.9, R * 0.9), fly) + v2(0.0, 0.125 * hump(fly));
        g.Spin = (s - 4.25) * 3.2;
    }
    let pop = (s - 8.15) / 0.9;
    if pop > 0.0 {
        g.Ball = lerp(RIM + v2(-WIDE * 0.9, R * 0.9), RIM + v2(0.0, 0.03), sat(pop)) + v2(0.0, 0.15 * hump(pop));
        g.Spin = 12.0 + pop * 5.0;
    }
    let fall = s - 9.05;
    if fall > 0.0 {
        g.Ball = v2(RIM.x, falls(g, fall, RIM.y + 0.02));
        let b = fall - 0.43;
        if b > 0.0 {
            bounces(g, b, RIM.x, 0.34, 0.22);
        }
    }
    g.Back = step(0.0, fall) * step(fall, 0.24);
    g.Net = ss(0.0, 0.07, fall) * exp(-max(fall - 0.1, 0.0) * 4.2);
    g.Shot = { let q0 = lerp(v2(0.0, 0.0), g.Ball * v2(0.9, 0.85), g.Slow); v3(q0.x, q0.y, lerp(1.0, 2.0, g.Slow)) };
    g.Cheer = ss(9.1, 9.3, s) * (1.0 - ss(15.5, 17.0, s));
    g.Paper = max(s - 9.3, 0.0) * step(s, 17.0);
    // Then he runs, arms wide, and slides on his knees.
    if s > 9.4 {
        let r = ss(9.4, 11.6, s);
        let slide = ss(11.3, 11.7, s);
        let stop = ss(11.3, 13.2, s);
        x = -0.70 + 0.55 * r + 0.40 * stop * 1.0;
        { let mut m0 = g.M; walk(&mut m0, x, 0.30 * (1.0 - slide), 1.0, 0.10); g.M = m0; };
        g.M.hip.y -= 0.105 * slide;
        g.M.neck = g.M.hip + 0.188 * v2(-0.20 * slide + 0.10 * (1.0 - slide), 0.98);
        g.M.foot0 = lerp(g.M.foot0, g.M.hip + v2(-0.17, -0.118), slide);
        g.M.foot1 = lerp(g.M.foot1, g.M.hip + v2(-0.15, -0.118), slide);
        g.M.hand0 = g.M.neck + lerp(v2(0.15, 0.03), v2(0.13, 0.12 + 0.012 * sin(s * 9.0)), slide);
        g.M.hand1 = g.M.neck + lerp(v2(-0.15, 0.03), v2(-0.13, 0.12 - 0.012 * sin(s * 9.0)), slide);
    }
}
// A street court at sunset: the ball on his finger, round his waist, between his legs, and over his shoulder.
fn tricks(g: &mut G, s: f32) {
    g.Street = 1.0;
    { let mut m0 = g.M; stand(&mut m0, -0.12, -0.010, 0.03, 1.0, 0.055); g.M = m0; };
    g.Spin = s * 15.0;
    let a = ss(3.9, 4.3, s);
    let b = ss(7.0, 7.4, s);
    let c0 = ss(9.9, 10.3, s);
    let f0 = g.M.hip + v2(0.105 + 0.006 * sin(s * 3.0), 0.375 + 0.006 * sin(s * 5.0));
    g.Ball = f0 + v2(0.0, R + 0.012);
    g.M.hand0 = f0;
    g.M.hand1 = g.M.hip + v2(-0.07, 0.02);
    if s > 3.9 {
        // Round the waist.
        let w = (s - 3.9) * 5.6;
        let o = g.M.hip + v2(0.125 * cos(w), 0.035 + 0.030 * sin(w));
        g.Ball = lerp(g.Ball, o, a);
        g.Under = step(0.5, a) * step(0.0, sin(w));
        g.M.hand0 = lerp(g.M.hand0, g.M.hip + v2(0.09 + 0.03 * cos(w), 0.035), a);
        g.M.hand1 = lerp(g.M.hand1, g.M.hip + v2(-0.09 + 0.03 * cos(w), 0.035), a);
        g.Spin = s * 5.0;
    }
    if s > 7.0 {
        // Between the legs.
        g.M.hip.y -= 0.045 * b * (1.0 - c0);
        g.M.neck = g.M.hip + 0.188 * v2(0.24 * b * (1.0 - c0), 0.97);
        g.M.foot0.x -= 0.035 * b;
        g.M.foot1.x += 0.045 * b;
        let mut q = (s - 7.0) / 0.62;
        let f = frac(q);
        let d = if fmod(floor(q), 2.0) < 1.0 { 1.0 } else { -1.0 };
        let o = v2(g.M.hip.x + lerp(0.12, -0.12, ss(0.0, 1.0, f)) * d, lerp(g.M.hip.y - 0.04, F + R, hump(f)));
        g.Ball = lerp(g.Ball, o, b);
        g.Under = 0.0;
        g.M.hand0 = lerp(g.M.hand0, g.M.hip + v2(0.125, -0.02), b);
        g.M.hand1 = lerp(g.M.hand1, g.M.hip + v2(-0.125, -0.02), b);
    }
    if s > 9.9 {
        // His back to the basket, without a look.
        g.M.face = -1.0;
        let h = g.M.hip + lerp(v2(0.02, 0.05), v2(0.09, 0.375), ss(10.0, 10.55, s));
        g.M.hand0 = lerp(g.M.hand0, h, c0);
        g.M.hand1 = lerp(g.M.hand1, g.M.hip + v2(-0.08, 0.06), c0);
        g.Ball = lerp(g.Ball, g.M.hand0 + v2(0.01, 0.04), c0);
        { let a1 = g.M.hip + v2(0.10, 0.415); shot(g, s - 10.55, a1, 1.15, 0.13, 0.20);  };
        let shrug = ss(11.8, 12.1, s) * (1.0 - ss(13.2, 13.7, s));
        g.M.hand0 = lerp(g.M.hand0, g.M.hip + v2(0.13, 0.17), ss(11.2, 11.7, s));
        g.M.hand1 = lerp(g.M.hand1, g.M.hip + v2(-0.13, 0.17), ss(11.2, 11.7, s));
        g.M.neck.y += 0.010 * shrug;
    }
    let push = ss(0.3, 2.0, s) * (1.0 - ss(9.0, 10.4, s));
    g.Shot = { let q0 = v2(-0.08, 0.055) * push; v3(q0.x, q0.y, 1.0 + 0.40 * push) };
}
// Two friends: a high pass, caught above the rim. Then they sit until it is dark.
fn lob(g: &mut G, s: f32) {
    g.Street = 1.0;
    g.Kit2 = v3(0.80, 0.46, 0.05);
    g.Night = ss(8.5, 13.5, s);
    { let mut m0 = g.O; stand(&mut m0, -0.82, -0.012, 0.05, 1.0, 0.05); g.O = m0; };
    { let mut m0 = g.O; dribble(g, &mut m0, s, 0.46, 0.10, 0.045); g.O = m0; };
    let up = ss(2.1, 2.7, s);
    let go = ss(2.3, 3.5, s);
    let leap = sat((s - 3.5) / 0.95);
    let hang = ss(4.55, 4.6, s) * (1.0 - ss(5.2, 5.3, s));
    let drop = sat((s - 5.25) / 0.4);
    g.O.hand0 = lerp(g.O.hand0, g.O.hip + v2(0.10, 0.22 + 0.15 * ss(2.6, 2.9, s)), up);
    g.O.hand1 = lerp(g.O.hand1, g.O.hip + v2(0.06, 0.20 + 0.14 * ss(2.6, 2.9, s)), up);
    g.Ball = lerp(g.Ball, g.O.hand0 + v2(0.0, 0.045), up);
    let x = lerp(-0.38, -0.02, go) + 0.31 * leap;
    { let mut m0 = g.M; walk(&mut m0, x, 0.28 * step(0.01, go) * step(go, 0.99), 1.0, 0.12 * step(0.01, go)); g.M = m0; };
    if s < 2.3 {
        { let mut m0 = g.M; stand(&mut m0, -0.38, -0.03, 0.12, 1.0, 0.07); g.M = m0; };
        g.M.hand0 = g.M.hip + v2(0.10, 0.12 + 0.05 * sin(s * 6.0));
    }
    if leap > 0.0 {
        let y = (0.23 * sin(min(leap, 0.7) / 0.7 * PI / 2.0) - 0.05 * ss(0.7, 1.0, leap)) * (1.0 - drop * drop);
        { let mut m0 = g.M; stand(&mut m0, x - 0.03 * drop, lerp(y, 0.145, hang), 0.03, 1.0, 0.06); g.M = m0; };
        g.M.foot0 = lerp(g.M.foot0, g.M.hip + v2(-0.10, -0.19), ss(0.0, 0.2, leap) * (1.0 - drop));
        g.M.foot1 = lerp(g.M.foot1, g.M.hip + lerp(v2(0.05, -0.12), v2(0.03, -0.215), hang), ss(0.0, 0.2, leap) * (1.0 - drop));
        let slam = ss(4.42, 4.58, s);
        g.M.hand0 = lerp(lerp(g.M.hip + v2(0.06, 0.10), g.M.hip + v2(0.09, 0.365), ss(0.1, 0.6, leap)), RIM + v2(-WIDE * 0.5, 0.012), slam * (1.0 - drop));
        g.M.hand1 = lerp(lerp(g.M.hip + v2(0.04, 0.10), g.M.hip + v2(0.05, 0.355), ss(0.1, 0.6, leap)), g.M.hip + v2(0.10, 0.2), slam);
        g.M.hand0 = lerp(g.M.hand0, g.M.hip + v2(0.06, 0.04), drop);
    }
    let fly = (s - 2.85) / 1.2;
    let hit = s - 4.58;
    if fly > 0.0 {
        g.Ball = if fly < 1.0 { lerp(g.O.hip + v2(0.12, 0.40), v2(0.235, 0.375), fly) + v2(0.0, 0.09 * hump(fly)) } else { lerp(g.M.hand0, g.M.hand1, 0.4) + v2(0.01, 0.04) };
        g.Spin = fly * 9.0;
    }
    if hit > 0.0 {
        g.Ball = v2(RIM.x - 0.01, lerp(RIM.y + 0.03, F + R, sat(hit / 0.22)));
        if hit > 0.22 {
            bounces(g, (hit - 0.22) * 0.9, RIM.x - 0.01, -0.30, 0.30);
            g.Ball.x = max(g.Ball.x, 0.17);
        }
    }
    g.Back = step(0.0, hit) * step(hit, 0.12);
    g.Net = ss(0.0, 0.05, hit) * exp(-max(hit - 0.1, 0.0) * 2.4);
    g.Shake = ss(0.0, 0.04, hit) * exp(-max(hit, 0.0) * 1.7);
    // Clap hands in the middle, sit down side by side.
    if s > 5.8 {
        let a = ss(5.9, 7.1, s);
        let sit = ss(8.3, 9.1, s);
        let five = hump((s - 7.0) / 0.7);
        let _m0 = 0.007 * hump((s - 7.0) / 0.7);
        { let mut m0 = g.M; walk(&mut m0, lerp(0.27, -0.235, a), 0.2 * step(a, 0.99), -1.0, 0.05); g.M = m0; };
        { let mut m0 = g.O; walk(&mut m0, lerp(-0.82, -0.47, a), 0.2 * step(a, 0.99), 1.0, 0.05); g.O = m0; };
        g.M.hand0 = lerp(g.M.hand0, v2(-0.352, g.M.hip.y + 0.33), five);
        g.O.hand0 = lerp(g.O.hand0, v2(-0.352, g.O.hip.y + 0.33), five);
        let mut q = [Man::default(); 2 as usize];
        q[0] = g.M;
        q[1] = g.O;
        for i in 0..2 {
            let X = if i != 0 { -0.47 } else { -0.235 };
            q[(i) as usize].face = lerp(q[(i) as usize].face, 1.0, step(0.5, sit));
            q[(i) as usize].hip = lerp(q[(i) as usize].hip, v2(X, F + 0.045), sit);
            q[(i) as usize].neck = lerp(q[(i) as usize].neck, v2(X - 0.020, F + 0.232 + 0.003 * sin(s * 2.0 + i as f32)), sit);
            q[(i) as usize].foot0 = lerp(q[(i) as usize].foot0, v2(X + 0.165, F), sit);
            q[(i) as usize].foot1 = lerp(q[(i) as usize].foot1, v2(X + 0.145, F), sit);
            q[(i) as usize].hand0 = lerp(q[(i) as usize].hand0, v2(X + 0.085, F + 0.125), sit);
            q[(i) as usize].hand1 = lerp(q[(i) as usize].hand1, v2(X - 0.07, F + 0.01), sit);
        }
        g.M = q[0];
        g.O = q[1];
    }
}
// Alone at night, in the rain, under one lamp: falling back, and the chain rings.
fn rain(g: &mut G, s: f32) {
    g.Street = 1.0;
    g.Night = 1.0;
    g.Rain = ss(0.0, 1.2, s) * (1.0 - ss(14.5, 16.0, s));
    let x = lerp(-1.2 - g.Far, -0.20, ss(0.0, 4.2, s));
    if s < 4.3 {
        { let mut m0 = g.M; walk(&mut m0, x, 0.15, 1.0, 0.04); g.M = m0; };
        { let mut m0 = g.M; dribble(g, &mut m0, s, 0.58, 0.10, 0.045); g.M = m0; };
    } else if s < 5.5 {
        { let mut m0 = g.M; stand(&mut m0, -0.20, -0.045, 0.18, 1.0, 0.07); g.M = m0; };
        { let mut m0 = g.M; dribble(g, &mut m0, s, 0.40, 0.11, 0.01); g.M = m0; };
    } else {
        // Time slows down for the jump.
        let mut j = if s < 6.0 { s - 5.5 } else { 0.5 + (s - 6.0) * 0.22 };
        if s > 8.6 {
            j = 1.07 + (s - 8.6);
        }
        { let mut m0 = g.M; jumper(g, &mut m0, j, -0.20, 1.2); g.M = m0; };
        g.Slow = during(s, 6.0, 8.6, 0.4);
        let fly = if s < 7.3 { 0.0 } else { if s < 8.6 { (s - 7.3) * 0.22 } else { 0.286 + (s - 8.6) } };
        { let a1 = g.M.hip + v2(0.11, 0.425); shot(g, fly, a1, 1.1, 0.14, 0.16);  };
        if fly <= 0.0 {
            g.Spin = 0.0;
        }
    }
    let _off = ss(11.6, 15.8, s);
    if s > 11.2 {
        // He picks it up and goes home with it under his arm.
        let y = ss(11.2, 12.4, s);
        { let mut m0 = g.M; walk(&mut m0, lerp(-0.30, 0.52, y), 0.2 * step(y, 0.99), 1.0, 0.05); g.M = m0; };
        if y >= 1.0 {
            { let mut m0 = g.M; walk(&mut m0, 0.52 - (1.9 + g.Far) * ss(12.9, 16.0, s), if s > 12.9 { 0.18 } else { 0.0 }, if s > 12.8 { -1.0 } else { 1.0 }, if s > 12.9 { 0.04 } else { 0.5 * hump((s - 12.4) / 0.6) }); g.M = m0; };
            g.M.hand0 = g.M.hip + v2(0.045 * g.M.face, 0.07);
            g.Ball = g.M.hip + v2(0.045 * g.M.face, 0.055);
        }
        g.Ball = if y < 1.0 { v2(max(g.Ball.x, 0.0), F + R) } else { g.Ball };
        if y < 1.0 {
            g.Ball.x = min(g.Ball.x, 0.60);
        }
        g.Net = 0.0;
        g.Back = 0.0;
    }
    // The eye stays with him: at the ball on the wet ground, at his hands as he falls back, at the chain, then far off.
    let a1 = during(s, 0.4, 5.0, 1.1);
    let a2 = during(s, 5.1, 8.9, 0.7);
    let a3 = during(s, 8.6, 11.2, 0.5);
    let a4 = during(s, 11.5, 14.6, 1.0);
    g.Shot = { let q0 = a1 * v2(max(x + 0.15, -0.45), -0.155) + a2 * v2(-0.02, 0.05) + a3 * (RIM + v2(-0.03, -0.045)) + a4 * v2(0.20, -0.10); v3(q0.x, q0.y, 1.0 + 0.80 * a1 + 0.45 * a2 + 1.30 * a3 + 0.45 * a4) };
    let bt = if s < 4.3 { 0.58 } else { 0.40 };
    let f = frac(s / bt);
    g.Splash = if s < 5.5 && s > 0.4 { (if f < 0.5 { f + 0.5 } else { f - 0.5 }) * bt } else { if s > 9.9 && s < 11.3 { frac((s - 9.9) / 0.5) * 0.5 } else { 9.0 } };
    g.Flash = exp(-max(s - 2.3, 0.0) * 6.0) * step(2.3, s) + 0.7 * exp(-max(s - 2.62, 0.0) * 8.0) * step(2.62, s) + exp(-max(s - 9.6, 0.0) * 7.0) * step(9.6, s) + exp(-max(s - 13.1, 0.0) * 5.0) * step(13.1, s);
}
// Everyone is there: he leaves the floor much too early, flies, and the glass comes down.
fn finale(g: &mut G, s: f32) {
    let _e = if s < 2.35 { s } else { if s < 5.6 { 2.35 + (s - 2.35) * 0.30 } else { s - 2.275 } };
    dunk(g, if s < 2.35 { s } else { 2.35 + (if s < 5.6 { (s - 2.35) * 0.30 } else { 0.975 + (s - 5.6) }) }, -0.42, 0.0);
    g.Slow = during(s, 2.4, 5.6, 0.5);
    g.Broken = max(s - 5.66, 0.0);
    g.Shot = { let q0 = lerp(v2(0.0, 0.0), v2(0.10, 0.045), g.Slow); v3(q0.x, q0.y, 1.0 + 0.15 * g.Slow) };
    g.Cheer = max(g.Cheer, g.Slow * 0.7);
    g.Shake *= 1.6;
}
fn cup(g: &mut G, s: f32) {
    g.Kit2 = v3(0.02, 0.26, 0.33);
    let lift = ss(3.2, 4.3, s);
    let hop = abs(sin(s * 5.5)) * 0.020 * ss(4.4, 5.0, s) * (1.0 - ss(11.0, 12.5, s));
    { let mut m0 = g.M; stand(&mut m0, -0.02, hop, 0.02, 1.0, 0.055); g.M = m0; };
    { let mut m0 = g.O; stand(&mut m0, -0.27, abs(sin(s * 5.5 + 0.9)) * 0.024 * ss(4.4, 5.0, s) * (1.0 - ss(11.0, 12.5, s)), 0.03, 1.0, 0.05); g.O = m0; };
    let in_ = 1.0 - ss(0.0, 2.4, s);
    if in_ > 0.0 {
        { let mut m0 = g.M; walk(&mut m0, -0.02 - (1.2 + g.Far) * in_, 0.18, 1.0, 0.06); g.M = m0; };
        { let mut m0 = g.O; walk(&mut m0, -0.27 - (1.2 + g.Far) * in_, 0.18, 1.0, 0.06); g.O = m0; };
    }
    g.M.hand0 = g.M.hip + lerp(v2(0.085, 0.11), v2(0.055, 0.375), lift);
    g.M.hand1 = g.M.hip + lerp(v2(0.02, 0.11), v2(-0.045, 0.375), lift);
    let wave = ss(4.4, 5.0, s);
    g.O.hand0 = lerp(g.O.hand0, g.O.hip + v2(0.07, 0.36 + 0.02 * sin(s * 9.0)), wave);
    g.O.hand1 = lerp(g.O.hand1, g.O.hip + v2(-0.11, 0.34 - 0.02 * sin(s * 9.0)), wave);
    g.Cup = 1.0;
    g.Ball = v2(0.33, F + R);
    g.Spin = 0.6;
    g.Cheer = ss(3.4, 4.2, s) * (1.0 - ss(12.0, 14.0, s));
    g.Paper = max(s - 4.0, 0.0);
    let push = during(s, 3.0, 12.5, 1.6);
    g.Shot = { let q0 = v2(-0.10, 0.030) * push; v3(q0.x, q0.y, 1.0 + 0.13 * push) };
}
// Bones of fixed length: where the joint between them has to be.
fn joint(a: V2, b: V2, l: f32, m: f32, side: f32) -> V2 {
    let mut d = b - a;
    let n = max(min(d.len(), l + m - 0.002), 0.01);
    d = (d + V2::splat(1e-5)).unit();
    let c = (l * l - m * m + n * n) / (2.0 * n);
    let h = sqrt(max(l * l - c * c, 0.0));
    return a + d * c + v2(-d.y, d.x) * h * side;
}
fn bones(g: &mut G, M: Man, o: i32) {
    let f = M.face;
    let up = (M.neck - M.hip).unit();
    let side = v2(up.y, -up.x);
    let toe = v2(f, 0.0);
    let a = v2(0.0, 0.020);
    let sh0 = M.neck - up * 0.022 + side * 0.012;
    let sh1 = M.neck - up * 0.022 - side * 0.012;
    let head = M.neck + up * 0.052 + toe * 0.008;
    let e1 = joint(sh1, M.hand1, 0.098, 0.095, -f);
    let e0 = joint(sh0, M.hand0, 0.098, 0.095, -f);
    let k0 = joint(M.hip, M.foot0 + a, 0.122, 0.120, f);
    let k1 = joint(M.hip, M.foot1 + a, 0.122, 0.120, f);
    let n = lerp(M.hip, M.neck, 0.56);
    let A = [sh1, e1, k1, M.hip, M.foot1 + v2(-0.010 * f, 0.012), k0, M.foot0 + v2(0.0, 0.032), M.foot0 + v2(-0.010 * f, 0.012), M.hip + up * 0.015, M.hip, M.neck - up * 0.012, head - toe * 0.002 - v2(0.0, 0.006), head - toe * 0.008 + v2(0.0, 0.014), head - toe * 0.020 + v2(0.0, 0.010), sh0, e0, M.hand0, n - up * 0.008];
    let B = [e1, M.hand1, M.foot1 + a, k1, M.foot1 + v2(0.034 * f, 0.009), M.foot0 + a, M.foot0 + a, M.foot0 + v2(0.036 * f, 0.009), M.neck - up * 0.030, lerp(M.hip, k0, 0.86), M.neck + up * 0.020, head + toe * 0.004 + v2(0.0, 0.008), head + toe * 0.006 + v2(0.0, 0.020), head + toe * 0.022 + v2(0.0, 0.013), e0, M.hand0, M.hand0 + V2::splat(0.008), n + up * 0.008];
    let K = [v4(0.0175, 0.0140, 0.0, 0.6), v4(0.0140, 0.0110, 0.0, 0.6), v4(0.0185, 0.0125, 0.0, 0.6), v4(0.0330, 0.0235, 1.0, 0.5), v4(0.0150, 0.0110, 2.0, 0.6), v4(0.0190, 0.0130, 0.0, 1.0), v4(0.0145, 0.0140, 3.0, 0.9), v4(0.0160, 0.0115, 2.0, 1.0), v4(0.0390, 0.0420, 1.0, 1.0), v4(0.0370, 0.0300, 1.0, 1.0), v4(0.0150, 0.0150, 0.0, 1.0), v4(0.0270, 0.0285, 0.0, 1.0), v4(0.0245, 0.0225, 4.0, 1.0), v4(0.0060, 0.0060, 3.0, 1.0), v4(0.0185, 0.0150, 0.0, 1.0), v4(0.0150, 0.0120, 0.0, 1.0), v4(0.0135, 0.0120, 0.0, 1.0), v4(0.0090, 0.0090, 3.0, 1.0)];
    for i in 0..18 {
        g.Bone[(o + i) as usize] = { let q0 = A[(i) as usize]; let q1 = B[(i) as usize]; v4(q0.x, q0.y, q1.x, q1.y) };
        g.Kind[(o + i) as usize] = K[(i) as usize];
    }
}
fn plan(g: &mut G) {
    g.t = fmod(g.T, LAP);
    g.Splash = 9.0;
    g.Flash = 0.0;
    g.Net = 0.0;
    g.Shake = 0.0;
    g.Back = 0.0;
    g.Under = 0.0;
    g.Cheer = 0.0;
    g.Street = 0.0;
    g.Rain = 0.0;
    g.Night = 0.0;
    g.Broken = 0.0;
    g.Paper = 0.0;
    g.Cup = 0.0;
    g.Slow = 0.0;
    g.Spin = 0.0;
    g.Deep = 1.0;
    g.Clock = -1.0;
    g.Shot = v3(0.0, 0.0, 1.0);
    g.Kit2 = V3::splat(0.0);
    g.Ball = v2(3.0, 0.0);
    { let mut m0 = g.M; stand(&mut m0, -3.0, 0.0, 0.0, 1.0, 0.0); g.M = m0; };
    g.M.show = 0.0;
    g.O = g.M;
    if g.t < 9.2 {
        { let a0 = g.t; first(g, a0);  };
    } else if g.t < 18.4 {
        { let a0 = g.t - 9.2; dunk(g, a0, -0.17, 0.0);  };
        let push = during(g.t, 11.4, 14.0, 0.7);
        g.Shot = v3(0.17 * push, 0.045 * push, 1.0 + 0.15 * push);
    } else if g.t < 27.0 {
        { let a0 = g.t - 18.4; roll(g, a0);  };
    } else if g.t < 43.0 {
        { let a0 = g.t - 27.0; duel(g, a0);  };
    } else if g.t < 60.0 {
        { let a0 = g.t - 43.0; buzzer(g, a0);  };
    } else if g.t < 74.0 {
        { let a0 = g.t - 60.0; tricks(g, a0);  };
    } else if g.t < 88.0 {
        { let a0 = g.t - 74.0; lob(g, a0);  };
    } else if g.t < 104.0 {
        { let a0 = g.t - 88.0; rain(g, a0);  };
    } else if g.t < 120.0 {
        { let a0 = g.t - 104.0; finale(g, a0);  };
    } else {
        { let a0 = g.t - 120.0; cup(g, a0);  };
    }
    { let a0 = g.M; bones(g, a0, 0);  };
    { let a0 = g.O; bones(g, a0, 18);  };
}

pub fn cast(s: &mut Stage) {
    let mut g = G::new(s);
    g.Far = if s.wide() { 1.65 } else { 0.0 };
    plan(&mut g);
    let t = g.t;
    // Lights out between one place and the next.
    let dark = [43.0, 60.0, 88.0, 104.0, 120.0, 135.0].iter().map(|c| ss(0.06, 0.55, (t - c).abs())).fold(ss(0.0, 0.5, t), f32::min);
    s.put(0, (t, g.Spin, g.Net, g.Shake));
    s.put(1, (g.Back, g.Under, g.Deep, g.Cheer));
    s.put(2, (g.Street, g.Rain, g.Night, g.Clock));
    s.put(3, (g.Broken, g.Paper, g.Cup, g.Slow));
    s.put(4, (g.Ball, g.Splash, g.Flash));
    s.put(5, (g.Shot, dark));
    s.put(6, g.Kit2);
    for (i, m) in [g.M, g.O].iter().enumerate() {
        s.put(7 + i, (m.hip.x, m.show, m.foot0.y.min(m.foot1.y), 0.0));
        let (mut lo, mut hi) = (v2(9.0, 9.0), v2(-9.0, -9.0));
        for n in 0..18 {
            let (b, k) = (g.Bone[i * 18 + n], g.Kind[i * 18 + n]);
            let (a, d) = (v2(b.x, b.y), v2(b.z - b.x, b.w - b.y));
            lo = min(lo, min(a, a + d));
            hi = max(hi, max(a, a + d));
            s.put(12 + i * 18 + n, (a, d));
            s.put(48 + i * 18 + n, (k.x, k.y, k.z + k.w * 0.5, 1.0 / d.dot(d).max(1e-6)));
        }
        s.put(10 + i, ((lo + hi) / 2.0, (hi - lo) / 2.0 + v2(0.05, 0.05)));
    }
    s.put(9, ((g.M.hand0 + g.M.hand1) / 2.0, 0.0, 0.0));
    // Glass, falling.
    if g.Broken > 0.0 && g.Broken < 3.5 {
        for i in 0..26 {
            let n = i as f32;
            let (h, u) = (h22(v2(n, 5.5)), g.Broken * 0.75);
            let v = v2(-0.55 * h.x + 0.16, 0.22 * h11(n + 2.5) - 0.05);
            let mut o = RIM + v2(WIDE + 0.030 + 0.125 * h.x, -0.02 + 0.23 * h.y) + v * u + v2(0.0, -1.05 * u * u);
            o.y = if o.y < F { F + 0.012 * n.sin().abs() } else { o.y };
            let a = n + g.Broken * (3.0 + 5.0 * h11(n)) * on(o.y > F + 0.02);
            let glint = (0.35 + 1.5 * (a * 2.0 + n).sin().abs().powi(8)) * ss(3.5, 2.2, g.Broken);
            let size = 0.013 + 0.016 * h11(n + 7.0);
            s.put(84 + i, (o, a + 100.0, size + (glint * 100.0).floor()));
        }
    }
    // Paper from the roof.
    if g.Paper > 0.0 {
        let (many, room) = if s.wide() { (96, 2.9) } else { (34, 1.1) };
        let mut all = vec![];
        for i in 0..many {
            let m = i as f32;
            let fall = g.Paper * (0.13 + 0.09 * h11(m + 2.0)) - 0.55 * h11(m * 1.9);
            if (0.0..1.0).contains(&fall) {
                let o = v2(h11(m * 3.3) * 2.0 * room - room + 0.07 * (s.t * 1.7 + m).sin(), 0.56 - fall);
                let a = s.t * (3.0 + 3.0 * h11(m)) + m;
                all.push((o, 0.025, (o, a % TAU, (i % 4) as f32 + 0.99 * ss(1.0, 0.9, fall)).into()));
            }
        }
        s.sort(110, 126, 130, &all);
    }
}
