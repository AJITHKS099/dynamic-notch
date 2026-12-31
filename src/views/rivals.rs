//! What the rivalries are made of: people and their clothes, a library of moves, and the player that strings short moves into a long story.

use super::festive::oval;
use super::legends::*;
use super::season::{edge, rnd, spread};
use super::*;
use crate::anim::smooth;
use std::f32::consts::{PI, TAU};

/// How someone's head looks: outlines around its middle, facing right.
#[derive(Clone, Copy, PartialEq)]
pub enum Hair {
    /// Spikes that stand up.
    Up,
    Spikes,
    Tail,
    Short,
    Long,
    Round,
    Helmet,
}
/// What someone wears.
#[derive(Clone, Copy)]
pub struct Kit {
    pub skin: Col,
    pub top: Col,
    pub sleeve: Col,
    pub legs: Col,
    /// Below the knee.
    pub shin: Col,
    pub boots: Col,
    pub belt: Col,
    pub hair: Col,
    pub style: Hair,
    pub beard: bool,
    pub band: Option<Col>,
    pub eye: Col,
    pub hand: (Col, f32),
    pub robe: bool,
}
pub const LIGHT: Col = hex(0xF3C79B);
pub const TAN: Col = hex(0xDDA878);
pub const BROWN: Col = hex(0x9A6240);
pub const DARK_EYE: Col = hex(0x16161A);
impl Kit {
    pub const fn new(skin: Col, top: Col, legs: Col, boots: Col, hair: Col, style: Hair) -> Kit {
        Kit { skin, top, sleeve: top, legs, shin: legs, boots, belt: legs, hair, style, beard: false, band: None, eye: DARK_EYE, hand: (skin, 2.1), robe: false }
    }
}

pub fn person(g: &Gfx, s: &Stance, k: &Kit) {
    if s.thin.abs() < 0.12 || s.fade < 0.02 {
        return;
    }
    s.arm(g, 1, k.sleeve, k.hand.0, k.hand.1);
    if k.robe {
        // Wide cloth down to the ankles, with a fold that follows the step.
        for m in [-1.0, 1.0] {
            s.limb(g, (m * s.legs * 0.8, -5.0), (m * s.legs * 0.9, -3.0), (m * s.legs + 1.2, -1.4), 3.0, k.boots);
        }
        let w = s.legs.abs();
        g.fill_poly(&[s.pt(-4.0, -17.0), s.pt(4.0, -17.0), s.pt(w + 3.2, -3.6), s.pt(0.4, -5.2), s.pt(-w - 3.2, -3.6)], s.c(k.legs));
    } else {
        for m in [-1.0, 1.0] {
            let kick = if m > 0.0 { s.kick } else { 0.0 };
            let foot = mid((m * s.legs, -1.8), (14.0, -21.0), kick);
            let knee = mid((m * s.legs * 0.75 + 1.2, -8.8), (8.0, -20.0), kick);
            s.limb(g, knee, mid(knee, foot, 0.5), foot, 3.7, k.shin);
            s.limb(g, (m * 1.8, -16.0), mid((m * 1.8, -16.0), knee, 0.6), knee, 4.8, k.legs);
            s.limb(g, foot, mid(foot, (foot.0 + 1.0, foot.1), 0.5), (foot.0 + 2.0 * (1.0 - kick), foot.1 + 0.3 - 2.0 * kick), 3.7, k.boots);
        }
    }
    g.fill_poly(&[s.pt(-5.6, -30.0), s.pt(5.6, -30.0), s.pt(3.9, -15.0), s.pt(-3.9, -15.0)], s.c(k.top));
    g.line(&[s.pt(-3.4, -16.6), s.pt(3.4, -16.6)], 2.2, s.c(k.belt));

    let hc = |u: f32, v: f32| s.pt(u, v - 36.0);
    let c = hc(0.6, 0.0);
    let light = |c: Col| c.mix(hex(0xFFFFFF), 0.35);
    if k.style == Hair::Helmet {
        // A black dome that flares over the shoulders, and the mask under it.
        let l: Vec<_> = [(5.0, -2.4), (3.8, -6.4), (0.0, -8.0), (-4.0, -6.8), (-6.0, -2.0), (-8.6, 5.6), (-3.0, 5.0), (4.0, 4.8), (6.4, 5.0)].iter().map(|q| hc(q.0, q.1)).collect();
        let mut rim = l.clone();
        rim.push(l[0]);
        g.line(&rim, 1.3, s.c(light(k.hair)));
        g.fill_poly(&l, s.c(k.hair));
        g.fill_poly(&[hc(5.4, -1.8), hc(1.0, -1.8), hc(0.6, 1.4), hc(3.0, 4.8), hc(6.6, 4.4)], s.c(hex(0x62656F)));
        g.line(&[hc(2.0, -0.6), hc(5.0, -0.6)], 1.7, s.c(hex(0x0C0C0F)));
        g.line(&[hc(3.4, 2.4), hc(5.6, 2.4)], 1.0, s.c(hex(0x0C0C0F)));
        s.arm(g, 0, k.sleeve, k.hand.0, k.hand.1);
        return;
    }
    oval(g, c, (5.0 * s.thin.abs(), 5.0), 0.0, 0.0, s.c(k.skin));
    let hair: &[P] = match k.style {
        Hair::Up => &[(5.0, -1.6), (6.4, -7.6), (3.4, -5.6), (3.8, -11.6), (0.6, -6.6), (-1.4, -12.6), (-3.2, -6.4), (-7.2, -10.4), (-5.4, -3.0), (-8.0, -4.6), (-5.4, 0.6), (-4.6, 2.0), (-2.6, -1.0), (1.6, -2.8)],
        Hair::Spikes => &[(5.4, -0.6), (8.0, -4.6), (4.6, -4.8), (6.0, -10.2), (1.8, -6.6), (0.4, -11.8), (-2.4, -6.8), (-6.2, -9.8), (-5.4, -4.4), (-9.6, -4.4), (-6.0, -0.4), (-8.0, 2.6), (-3.6, 2.0), (-2.4, -1.4), (1.6, -3.0)],
        Hair::Tail => &[(5.6, 1.6), (5.0, -4.6), (1.2, -7.6), (-3.4, -7.0), (-9.4, -9.6), (-7.0, -5.2), (-11.2, -4.4), (-6.4, -1.0), (-8.6, 2.0), (-4.4, 2.8), (-2.6, -1.0), (1.8, -3.2), (4.2, 1.8)],
        Hair::Short => &[(5.2, -2.2), (5.6, -5.4), (2.0, -7.2), (-3.0, -6.8), (-5.6, -3.6), (-5.6, 0.8), (-4.0, 1.6), (-3.2, -1.8), (1.0, -3.2)],
        Hair::Long => &[(5.2, -2.0), (4.8, -5.6), (1.0, -7.4), (-3.6, -6.8), (-6.4, -3.0), (-7.4, 3.0), (-6.0, 6.0), (-3.0, 4.4), (-3.0, -1.2), (1.4, -3.2)],
        Hair::Round | Hair::Helmet => &[(4.6, -2.4), (5.4, -5.0), (3.0, -7.8), (-1.0, -8.6), (-5.0, -7.0), (-6.8, -3.0), (-6.0, 1.0), (-3.8, 1.8), (-3.2, -1.6), (1.0, -3.4)],
    };
    let l: Vec<_> = hair.iter().map(|q| hc(q.0, q.1)).collect();
    // Dark hair needs a light edge on the black notch.
    if k.hair.0 + k.hair.1 + k.hair.2 < 1.1 {
        let mut rim = l.clone();
        rim.push(l[0]);
        g.line(&rim, 1.1, s.c(light(k.hair)));
    }
    if k.beard {
        g.fill_poly(&[hc(5.2, 1.4), hc(4.6, 4.6), hc(1.4, 5.8), hc(-2.4, 4.0), hc(-3.0, 0.8), hc(-0.6, 2.6), hc(3.0, 2.6)], s.c(k.hair));
    }
    g.fill_poly(&l, s.c(k.hair));
    if let Some(b) = k.band {
        g.line(&[hc(5.2, -2.6), hc(0.0, -3.4), hc(-5.2, -2.4)], 2.0, s.c(b));
    }
    g.line(&[hc(3.0, -0.7), hc(3.0, 0.7)], 1.2, s.c(k.eye));
    s.arm(g, 0, k.sleeve, k.hand.0, k.hand.1);
}

/// Follows a list of moments and values, gliding from each to the next.
pub fn keys(p: f32, l: &[(f32, f32)]) -> f32 {
    let i = l.partition_point(|k| k.0 <= p);
    match (i.checked_sub(1).map(|j| l[j]), l.get(i)) {
        (Some(a), Some(b)) => a.1 + (b.1 - a.1) * smooth(a.0, b.0, p),
        (Some(a), None) => a.1,
        (None, Some(b)) => b.1,
        _ => 0.0,
    }
}
/// From 0 to 1 between two moments, at an even pace.
pub fn done(p: f32, a: f32, b: f32) -> f32 {
    ((p - a) / (b - a)).clamp(0.0, 1.0)
}
/// A throw from one place to another, `high` above the straight way.
pub fn arc(a: P, b: P, high: f32, f: f32) -> P {
    let q = mid(a, b, f);
    (q.0, q.1 - 4.0 * high * f * (1.0 - f))
}

/// One move of a story. Every one starts and ends standing, so that they fit together in any order.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum M {
    Enter,
    Leave,
    /// Both go back to their sides.
    Part,
    Close,
    Jabs,
    Kick,
    Upper,
    Sweep,
    Spin,
    /// Over the other's head with a kick.
    Fly,
    Throw,
    Slam,
    /// Gone, and there again on the other side.
    Behind,
    Flip,
    Catch,
    Slide,
    Head,
    /// Through each other with one stroke.
    Pass,
    Flurry,
    Smash,
    Taunt,
    Duck,
    Air,
    Hammer,
    /// A move only this story knows.
    Own(u8),
}
/// Seconds, who does it (0 or 1; 2 for both), and what.
pub type Beat = (f32, usize, M);

pub enum Fx {
    Burst(P, f32, f32),
    Ring(P, f32),
    Dust(f32, f32),
    Blink(P, f32),
    Slash(P, P, f32),
}
pub struct World {
    pub s: [Stance; 2],
    pub ball: P,
    pub fx: Vec<Fx>,
    pub b: R,
    pub t: f32,
    pub base: f32,
    /// How far apart they stand when they fight.
    pub reach: f32,
    /// Whom no blow moves.
    pub stone: Option<usize>,
}
impl World {
    pub fn two(&mut self, who: usize) -> (&mut Stance, &mut Stance) {
        let (a, b) = self.s.split_at_mut(1);
        if who == 1 { (&mut b[0], &mut a[0]) } else { (&mut a[0], &mut b[0]) }
    }
    pub fn homes(&self) -> [f32; 2] {
        [self.b.x + 22.0, self.b.x + self.b.w - 22.0]
    }
    pub fn cx(&self) -> f32 {
        self.b.cx()
    }
    fn stand(&mut self) {
        let t = self.t;
        let (x0, x1) = (self.s[0].at.0, self.s[1].at.0);
        for (i, x) in [x0, x1].into_iter().enumerate() {
            let h = (t * 2.2 + i as f32 * 1.7).sin() * 0.4;
            let way = if (x0 <= x1) == (i == 0) { 1.0 } else { -1.0 };
            self.s[i] = Stance::new(x, self.base, way, 0.05, [(8.0, -23.0 + h), (4.0, -20.0 + h)], 4.8);
        }
    }

    /// The library. `q` runs from 0 to 1 over the move, `d` is how long it takes.
    fn act(&mut self, who: usize, m: M, q: f32, d: f32) {
        let (t, reach, base, cx, homes) = (self.t, self.reach, self.base, self.cx(), self.homes());
        let (lo, hi) = (self.b.x + 13.0, self.b.x + self.b.w - 13.0);
        let h = |a: f32, b: f32, c: f32, d: f32| hill(q, a, b, c, d);
        let old = self.s;
        let mut fx = std::mem::take(&mut self.fx);
        let w = who % 2;
        let (a, o) = self.two(w);
        let dir = a.way;
        let (xa, xo) = (a.at.0, o.at.0);
        let near = xo - dir * reach;
        let run = |s: &mut Stance, from: f32, to: f32, x: f32| s.go(q * d, from * d, (to * d).max(from * d + 0.51), x);
        let hop = |a: f32, b: f32, high: f32| (done(q, a, b) * PI).sin() * high;
        let guard = [(8.0, -31.0), (7.0, -27.0)];
        let face = |a: &mut Stance, o: &mut Stance| (a.way, o.way) = (-dir, dir);
        match m {
            M::Enter => {
                for (i, s) in [(w, &mut *a), (1 - w, &mut *o)] {
                    if who == 2 || i == who {
                        let side = if i == 0 { 1.0 } else { -1.0 };
                        s.way = side;
                        s.at.0 = homes[i] - side * 52.0;
                        run(s, 0.0, 0.9, homes[i]);
                    }
                }
            }
            M::Leave => {
                for (i, s) in [(w, &mut *a), (1 - w, &mut *o)] {
                    if who == 2 || i == who {
                        let side = if s.at.0 < cx { -1.0 } else { 1.0 };
                        s.way = side;
                        run(s, 0.05, 1.0, if side < 0.0 { lo - 43.0 } else { hi + 43.0 });
                    }
                }
            }
            M::Part => {
                let (x0, x1) = if xa < xo { (homes[0], homes[1]) } else { (homes[1], homes[0]) };
                run(a, 0.0, 0.9, x0);
                run(o, 0.0, 0.9, x1);
            }
            M::Close => {
                run(a, 0.0, 0.9, cx - dir * reach * 0.5);
                run(o, 0.0, 0.9, cx + dir * reach * 0.5);
            }
            M::Jabs => {
                run(a, 0.0, 0.18, near);
                for k in 0..4 {
                    let c = 0.28 + 0.16 * k as f32;
                    let e = h(c - 0.07, c, c + 0.02, c + 0.09);
                    let mut to = a.hands;
                    to[k % 2] = (17.0, -32.0 + 5.0 * (k % 3) as f32);
                    a.pose(to, e);
                    a.lean += 0.12 * e;
                    o.lean -= 0.22 * e;
                    o.at.0 += dir * 2.0 * smooth(c, c + 0.05, q);
                    a.at.0 += dir * 2.0 * smooth(c, c + 0.05, q);
                    fx.push(Fx::Burst((o.at.0 - dir * 5.0, base - 33.0 + 5.0 * (k % 3) as f32), (q - c) / 0.12, 0.9));
                }
                o.pose(guard, h(0.2, 0.3, 0.85, 0.98));
            }
            M::Kick => {
                run(a, 0.0, 0.3, near);
                let k = h(0.3, 0.42, 0.52, 0.7);
                a.kick = k;
                a.lean -= 0.28 * k;
                o.at.0 += dir * 17.0 * smooth(0.42, 0.66, q);
                o.lean -= 0.4 * h(0.42, 0.47, 0.6, 0.85);
                o.legs += 4.0 * h(0.42, 0.5, 0.7, 0.9);
                fx.push(Fx::Burst((xo - dir * 5.0, base - 24.0), (q - 0.42) / 0.16, 1.4));
                fx.push(Fx::Dust(o.at.0, (q - 0.45) / 0.4));
            }
            M::Upper => {
                run(a, 0.0, 0.24, near + dir * 3.0);
                a.at.1 += 4.0 * h(0.18, 0.27, 0.3, 0.38);
                a.pose([(9.0, -45.0), (-3.0, -17.0)], h(0.31, 0.39, 0.55, 0.72));
                let f = done(q, 0.37, 0.8);
                o.at.0 += dir * 15.0 * f;
                o.at.1 -= hop(0.37, 0.8, 11.0);
                o.turn = -1.5 * (f * PI).sin();
                fx.push(Fx::Burst((xo - dir * 2.0, base - 34.0), (q - 0.37) / 0.16, 1.5));
                fx.push(Fx::Dust(o.at.0, (q - 0.8) / 0.2));
            }
            M::Sweep => {
                run(a, 0.0, 0.28, near);
                let k = h(0.28, 0.4, 0.55, 0.75);
                a.legs += 9.0 * k;
                a.at.1 += 5.0 * k;
                a.lean -= 0.3 * k;
                a.at.0 += dir * 5.0 * k;
                o.at.1 -= hop(0.34, 0.68, 10.0);
                o.legs += 4.0 * h(0.34, 0.45, 0.55, 0.68);
                fx.push(Fx::Dust(a.at.0 + dir * 12.0, (q - 0.38) / 0.4));
            }
            M::Spin => {
                run(a, 0.0, 0.2, near);
                a.thin = (done(q, 0.2, 0.5) * TAU).cos();
                a.kick = h(0.48, 0.56, 0.64, 0.8);
                o.pose(guard, h(0.35, 0.48, 0.7, 0.9));
                o.at.0 += dir * 9.0 * smooth(0.56, 0.75, q);
                a.at.0 -= dir * 6.0 * smooth(0.7, 0.95, q);
                fx.push(Fx::Burst((xo - dir * 6.0, base - 26.0), (q - 0.56) / 0.15, 1.2));
                fx.push(Fx::Ring((xo - dir * 6.0, base - 26.0), (q - 0.56) / 0.35));
            }
            M::Fly => {
                a.at.0 += (xo + dir * reach - xa) * smooth(0.15, 0.68, q);
                a.at.1 -= hop(0.15, 0.68, 14.0);
                a.turn = 1.0 * h(0.15, 0.25, 0.5, 0.66);
                a.pose([(4.0, -41.0), (-4.0, -15.0)], h(0.15, 0.25, 0.5, 0.66));
                let k = h(0.22, 0.34, 0.5, 0.66);
                o.lean += 0.55 * k;
                o.at.1 += 5.0 * k;
                o.legs += 4.0 * k;
                fx.push(Fx::Dust(xo + dir * reach, (q - 0.66) / 0.3));
                if q > 0.72 {
                    face(a, o);
                }
            }
            M::Throw => {
                run(a, 0.0, 0.22, near + dir * 6.0);
                let grab = h(0.2, 0.28, 0.4, 0.62);
                a.pose([(12.0, -27.0), (11.0, -22.0)], grab * (1.0 - smooth(0.34, 0.45, q)));
                a.pose([(-6.0, -40.0), (-8.0, -34.0)], h(0.36, 0.44, 0.52, 0.7));
                let f = done(q, 0.3, 0.64);
                let to = near + dir * 6.0 - dir * reach;
                o.at.0 += (to - xo) * f;
                o.at.1 -= (f * PI).sin() * 15.0;
                o.turn = TAU * f;
                o.lean += 0.4 * h(0.64, 0.66, 0.75, 0.95);
                fx.push(Fx::Dust(to, (q - 0.64) / 0.3));
                fx.push(Fx::Ring((to, base - 4.0), (q - 0.64) / 0.25));
                if q > 0.5 {
                    face(a, o);
                }
            }
            M::Slam => {
                let up = smooth(0.05, 0.26, q);
                let down = done(q, 0.4, 0.48);
                a.at.0 += (xo - xa) * smooth(0.2, 0.38, q);
                a.at.1 -= 80.0 * up * (1.0 - down * down);
                a.pose([(5.0, -44.0), (-5.0, -43.0)], h(0.05, 0.15, 0.42, 0.48));
                a.at.1 += 5.0 * h(0.47, 0.49, 0.58, 0.8);
                let f = done(q, 0.38, 0.62);
                o.at.0 += dir * 25.0 * f * if xo + dir * 25.0 > hi || xo + dir * 25.0 < lo { -1.0 } else { 1.0 };
                o.at.1 -= (f * PI).sin() * 5.0;
                o.turn = -TAU * f;
                fx.push(Fx::Dust(xo, (q - 0.48) / 0.35));
                fx.push(Fx::Ring((xo, base - 3.0), (q - 0.48) / 0.3));
            }
            M::Behind => {
                a.thin = 1.0 - h(0.06, 0.16, 0.24, 0.34);
                fx.push(Fx::Blink((xa, base), h(0.04, 0.12, 0.18, 0.34)));
                fx.push(Fx::Blink((xo + dir * reach, base), h(0.18, 0.24, 0.3, 0.44)));
                if q > 0.2 {
                    a.at.0 = xo + dir * reach;
                    a.way = -dir;
                }
                a.pose([(17.0, -29.0), (0.0, -22.0)], h(0.42, 0.5, 0.58, 0.74));
                if q > 0.44 {
                    o.way = dir;
                }
                o.pose(guard, h(0.42, 0.48, 0.7, 0.9));
                fx.push(Fx::Burst((xo + dir * 8.0, base - 29.0), (q - 0.5) / 0.16, 1.2));
            }
            M::Flip => {
                let f = done(q, 0.12, 0.72);
                let room = if dir > 0.0 { xa - lo } else { hi - xa };
                a.at.0 -= dir * room.min(36.0) * f;
                a.at.1 -= (f * PI).sin() * 10.0;
                a.turn = -TAU * f;
                o.pose([(13.0, -27.0), (2.0, -21.0)], h(0.1, 0.2, 0.3, 0.45));
                fx.push(Fx::Dust(xa - dir * room.min(36.0), (q - 0.72) / 0.28));
            }
            M::Catch => {
                run(a, 0.0, 0.24, near);
                let k = h(0.24, 0.32, 0.72, 0.8);
                let tug = (t * 38.0).sin() * 0.8 * k;
                a.pose([(15.0, -27.0), (-4.0, -20.0)], k);
                o.pose([(10.0, -27.0), (5.0, -20.0)], k);
                a.at.0 += tug;
                o.at.0 += tug;
                a.legs += 4.0 * k;
                o.legs += 4.0 * k;
                a.lean += 0.16 * k;
                o.lean += 0.16 * k;
                a.at.0 -= dir * 24.0 * smooth(0.76, 0.96, q);
                a.lean -= 0.4 * h(0.76, 0.8, 0.86, 0.98);
                for i in 0..3 {
                    fx.push(Fx::Burst((xo - dir * 10.0, base - 27.0), (q - 0.32 - 0.14 * i as f32) / 0.12, 0.8 + 0.3 * i as f32));
                }
                fx.push(Fx::Dust(a.at.0, (q - 0.78) / 0.22));
            }
            M::Slide => {
                let k = h(0.1, 0.2, 0.56, 0.72);
                a.at.0 += (xo + dir * reach - xa) * smooth(0.1, 0.66, q);
                a.turn = -1.2 * k;
                a.at.1 += 13.0 * k;
                a.pose([(9.0, -30.0), (-7.0, -34.0)], k);
                o.at.1 -= hop(0.24, 0.62, 12.0);
                o.legs += 5.0 * h(0.24, 0.35, 0.5, 0.62);
                fx.push(Fx::Dust(a.at.0 - dir * 10.0, (q - 0.15) / 0.45));
                if q > 0.74 {
                    face(a, o);
                }
            }
            M::Head => {
                let c = (xa + xo) * 0.5;
                let k = h(0.0, 0.34, 0.42, 0.5);
                a.at.0 += (c - dir * 9.0 - xa) * k;
                o.at.0 += (c + dir * 9.0 - xo) * k;
                for s in [&mut *a, &mut *o] {
                    s.lean += 0.36 * h(0.1, 0.32, 0.42, 0.5) - 0.35 * h(0.5, 0.56, 0.7, 0.9);
                    s.pose([(-6.0, -20.0), (-9.0, -21.0)], h(0.05, 0.2, 0.42, 0.6));
                }
                a.at.0 += (c - dir * (reach * 0.5 + 9.0) - xa) * smooth(0.42, 0.7, q);
                o.at.0 += (c + dir * (reach * 0.5 + 9.0) - xo) * smooth(0.42, 0.7, q);
                fx.push(Fx::Burst((c, base - 38.0), (q - 0.34) / 0.2, 2.0));
                fx.push(Fx::Ring((c, base - 36.0), (q - 0.34) / 0.4));
            }
            M::Pass => {
                let k = h(0.02, 0.14, 0.3, 0.36);
                for s in [&mut *a, &mut *o] {
                    s.lean += 0.3 * k;
                    s.legs += 4.0 * k;
                    s.pose([(-6.0, -20.0), (-3.0, -22.0)], k);
                    s.pose([(16.0, -24.0), (-6.0, -20.0)], h(0.34, 0.38, 0.66, 0.8));
                }
                let f = smooth(0.33, 0.44, q);
                a.at.0 += (xo - xa) * f;
                o.at.0 += (xa - xo) * f;
                // The one who was struck feels it a moment later.
                let hurt = h(0.6, 0.65, 0.78, 0.95);
                o.lean += 0.45 * hurt;
                o.at.1 += 4.0 * hurt;
                let y = base - 25.0;
                fx.push(Fx::Slash((xa, y + 4.0), (xo, y - 6.0), (q - 0.37) / 0.3));
                fx.push(Fx::Slash((xa, y - 6.0), (xo, y + 5.0), (q - 0.4) / 0.3));
                fx.push(Fx::Burst((xa, y), (q - 0.6) / 0.15, 1.3));
                if q > 0.82 {
                    face(a, o);
                }
            }
            M::Flurry => {
                run(a, 0.0, 0.14, near);
                let k = h(0.1, 0.18, 0.86, 0.96);
                trade(a, o, t, k, &mut fx);
            }
            M::Smash => {
                run(a, 0.0, 0.26, near);
                a.pose([(-9.0, -30.0), (6.0, -24.0)], h(0.1, 0.24, 0.32, 0.38));
                a.pose([(18.0, -27.0), (-6.0, -20.0)], h(0.34, 0.39, 0.52, 0.7));
                a.lean += 0.3 * h(0.34, 0.39, 0.52, 0.7);
                let f = done(q, 0.38, 0.64);
                o.at.0 += dir * 46.0 * f;
                o.at.1 -= (f * PI).sin() * 9.0;
                o.turn = -TAU * f;
                o.lean += 0.45 * h(0.64, 0.67, 0.8, 0.98);
                fx.push(Fx::Burst((xo - dir * 4.0, base - 27.0), (q - 0.38) / 0.2, 2.2));
                fx.push(Fx::Ring((xo - dir * 4.0, base - 27.0), (q - 0.38) / 0.4));
                fx.push(Fx::Dust(o.at.0, (q - 0.62) / 0.35));
            }
            M::Taunt => {
                let k = h(0.05, 0.2, 0.8, 0.95);
                a.pose([(12.0 + 2.0 * (t * 13.0).sin(), -28.0 - 2.0 * (t * 13.0).sin()), (-5.0, -15.0)], k);
                a.lean -= 0.12 * k;
                o.pose([(8.0, -21.0), (7.0, -24.0)], k);
                o.lean += 0.1 * k * (t * 6.0).sin();
            }
            M::Duck => {
                run(a, 0.0, 0.2, near);
                a.pose([(18.0, -37.0), (0.0, -22.0)], h(0.22, 0.34, 0.42, 0.55));
                a.lean += 0.2 * h(0.22, 0.34, 0.42, 0.55);
                let k = h(0.22, 0.32, 0.44, 0.56);
                o.lean += 0.5 * k;
                o.at.1 += 6.0 * k;
                o.pose([(18.0, -21.0), (2.0, -20.0)], h(0.5, 0.58, 0.66, 0.82));
                let hit = h(0.58, 0.62, 0.72, 0.9);
                a.lean += 0.4 * hit;
                a.at.0 -= dir * 12.0 * smooth(0.58, 0.8, q);
                fx.push(Fx::Slash((near, base - 39.0), (xo + dir * 8.0, base - 39.0), (q - 0.3) / 0.25));
                fx.push(Fx::Burst((near + dir * 5.0, base - 22.0), (q - 0.58) / 0.16, 1.4));
            }
            M::Air => {
                run(a, 0.0, 0.16, near + dir * 2.0);
                let k = h(0.16, 0.3, 0.74, 0.9);
                let up = 9.0 * k + 2.0 * k * (q * 14.0).sin();
                a.at.1 -= up;
                o.at.1 -= up;
                trade(a, o, t, k, &mut fx);
                a.turn = 0.5 * k;
                o.turn = 0.5 * k;
                fx.push(Fx::Dust((xa + xo) * 0.5, (q - 0.18) / 0.3));
                fx.push(Fx::Dust((near + xo) * 0.5, (q - 0.88) / 0.12));
            }
            M::Hammer => {
                run(a, 0.0, 0.18, near + dir * 2.0);
                for k in 0..3 {
                    let c = 0.32 + 0.2 * k as f32;
                    a.pose([(5.0, -46.0), (1.0, -45.0)], h(c - 0.13, c - 0.05, c - 0.04, c));
                    a.pose([(15.0, -30.0), (13.0, -28.0)], h(c - 0.03, c, c + 0.02, c + 0.08));
                    fx.push(Fx::Burst((xo - dir * 7.0, base - 34.0), (q - c) / 0.13, 1.2));
                    let sink = h(c, c + 0.03, c + 0.05, c + 0.14);
                    o.at.1 += (2.0 + 1.5 * k as f32) * sink;
                }
                o.pose([(8.0, -39.0), (4.0, -40.0)], h(0.18, 0.28, 0.78, 0.92));
                o.legs += 4.0 * h(0.2, 0.3, 0.8, 0.95);
            }
            M::Own(_) => {}
        }
        if !matches!(m, M::Enter | M::Leave) {
            for s in [a, o] {
                s.at.0 = s.at.0.clamp(lo, hi);
            }
        }
        self.fx = fx;
        self.settle(w, m, q, &old);
    }
    /// By the end of a move nobody stands in the other, not even at the edge of the picture.
    fn settle(&mut self, w: usize, m: M, q: f32, old: &[Stance; 2]) {
        // A man of stone takes no notice.
        let stone = self.stone.filter(|i| *i != w);
        if let Some(i) = stone {
            self.s[i] = old[i];
        }
        if matches!(m, M::Enter | M::Leave | M::Own(_)) {
            return;
        }
        let (lo, hi) = (self.b.x + 13.0, self.b.x + self.b.w - 13.0);
        let (l, r) = if self.s[0].at.0 <= self.s[1].at.0 { (0, 1) } else { (1, 0) };
        let short = (self.reach - (self.s[r].at.0 - self.s[l].at.0)).max(0.0) * smooth(0.72, 1.0, q);
        // Whoever has room behind him gives way.
        let (room_l, room_r) = (self.s[l].at.0 - lo, hi - self.s[r].at.0);
        let left = if stone == Some(l) { 0.0 } else if stone == Some(r) { short } else { (short * 0.5).max(short - room_r).min(room_l.max(0.0)) };
        self.s[l].at.0 -= left;
        self.s[r].at.0 += short - left;
    }
}
/// Blows given and taken in turn, very fast.
pub fn trade(a: &mut Stance, o: &mut Stance, t: f32, w: f32, fx: &mut Vec<Fx>) {
    let s = (t * 4.6 * PI).sin();
    let n = (t * 4.6) as i32;
    let y = a.at.1.min(o.at.1);
    let c = (a.at.0 + o.at.0) * 0.5;
    for (f, e) in [(&mut *a, s.max(0.0)), (&mut *o, (-s).max(0.0))] {
        let e = e.powf(0.6);
        let ready = [(8.0, -28.0), (5.0, -24.0)];
        let hit = if n % 4 < 2 { [(17.0, -30.0), (4.0, -23.0)] } else { [(4.0, -24.0), (17.0, -25.0)] };
        f.pose([mid(ready[0], hit[0], e), mid(ready[1], hit[1], e)], w);
        f.lean += w * (0.24 * e - 0.10 * (1.0 - e));
        f.at.0 += f.way * w * (3.0 * e - 1.5);
        f.legs += (6.0 - f.legs) * w;
    }
    if w > 0.5 {
        fx.push(Fx::Burst((c + 9.0 * (rnd(n, 1) - 0.5), y - 20.0 - 16.0 * rnd(n, 2)), (t * 4.6).fract() * 1.3 + 0.01, 1.0));
    }
}

/// What is on at a moment of a story.
pub struct Moment {
    pub w: World,
    /// Which beat, who does it, what, and how far it is.
    pub i: usize,
    pub who: usize,
    pub m: M,
    pub q: f32,
}
impl Moment {
    /// How far the story's own move `n` is, if it is on.
    pub fn own(&self, n: u8) -> Option<f32> {
        (self.m == M::Own(n)).then_some(self.q)
    }
    /// From 0 to 1 while the story is between two of its own moves, both included.
    pub fn during(&self, l: &[Beat], from: u8, to: u8) -> f32 {
        let at = |n: u8| l.iter().position(|b| b.2 == M::Own(n)).unwrap_or(usize::MAX);
        let (a, b) = (at(from), at(to));
        if self.i < a || self.i > b {
            0.0
        } else if self.i == a {
            smooth(0.35, 0.9, self.q)
        } else if self.i == b {
            1.0 - smooth(0.2, 0.7, self.q)
        } else {
            1.0
        }
    }
}
pub fn length(l: &[Beat]) -> f32 {
    l.iter().map(|b| b.0).sum()
}
/// Plays a script. `own` does the moves the library lacks.
pub fn play(b: R, p: f32, t: f32, reach: f32, stone: Option<usize>, inside: bool, l: &[Beat], own: impl Fn(&mut World, u8, usize, f32)) -> Moment {
    let base = b.y + b.h - 9.0;
    let new = |x: f32| Stance::new(x, base, 1.0, 0.0, [(0.0, 0.0); 2], 4.0);
    let mut w = World { s: [new(b.x - 30.0), new(b.x + b.w + 30.0)], ball: (b.cx(), base - 3.0), fx: Vec::with_capacity(12), b, t, base, reach, stone };
    if inside {
        let h = w.homes();
        (w.s[0].at.0, w.s[1].at.0) = (h[0], h[1]);
    }
    let mut left = p.min(length(l) - 0.001);
    for (i, &(d, who, m)) in l.iter().enumerate() {
        w.stand();
        let q = (left / d).min(1.0);
        match m {
            M::Own(n) => own(&mut w, n, who, q),
            _ => w.act(who, m, q, d),
        }
        if left < d {
            return Moment { w, i, who, m, q };
        }
        left -= d;
        w.fx.clear();
    }
    let (i, last) = (l.len() - 1, l[l.len() - 1]);
    Moment { w, i, who: last.1, m: last.2, q: 1.0 }
}

pub fn effects(g: &Gfx, w: &World, c: Col) {
    for f in &w.fx {
        match *f {
            Fx::Burst(at, f, big) => burst(g, at, f, big, c),
            Fx::Ring((x, y), f) if f > 0.0 && f < 1.0 => g.ring(x, y, 4.0 + 34.0 * f, 1.8, c.a(0.65 * (1.0 - f))),
            Fx::Dust(x, f) if f > 0.0 && f < 1.0 => {
                for i in 0..6 {
                    let dx = (spread(i) - 0.5) * 34.0 * (0.3 + 0.7 * f);
                    g.circle(x + dx, w.base - 1.0 - 8.0 * f * rnd(i, 2), 1.4 + 3.2 * f, hex(0xC8CCD4).a(0.42 * (1.0 - f) * edge(w.b, x + dx)));
                }
            }
            Fx::Blink(at, a) => blink(g, at, a),
            Fx::Slash(a, b, f) if f > 0.0 && f < 1.0 => {
                let (from, to) = (mid(a, b, (f * 1.6 - 0.6).max(0.0)), mid(a, b, (f * 3.0).min(1.0)));
                g.line(&[from, to], 2.6 * (1.0 - f) + 0.4, c.a(1.0 - f));
            }
            _ => {}
        }
    }
}

/// Digits and a few letters of three by five dots, centred on `x`.
pub fn dots(g: &Gfx, s: &str, x: f32, y: f32, px: f32, c: Col) {
    let shape = |c: char| -> [u8; 5] {
        match c {
            '0' | 'O' => [7, 5, 5, 5, 7],
            '1' | 'I' => [2, 2, 2, 2, 2],
            '2' => [7, 1, 7, 4, 7],
            '3' => [7, 1, 3, 1, 7],
            '4' => [5, 5, 7, 1, 1],
            '5' | 'S' => [7, 4, 7, 1, 7],
            '6' => [7, 4, 7, 5, 7],
            '7' => [7, 1, 1, 1, 1],
            '8' => [7, 5, 7, 5, 7],
            '9' => [7, 5, 7, 1, 7],
            'U' => [5, 5, 5, 5, 7],
            'L' => [4, 4, 4, 4, 7],
            'A' => [7, 5, 7, 5, 5],
            'P' => [7, 5, 7, 4, 4],
            'K' => [5, 5, 6, 5, 5],
            '!' => [2, 2, 2, 0, 2],
            '-' => [0, 0, 7, 0, 0],
            _ => [0; 5],
        }
    };
    let mut at = x - (s.chars().count() as f32 * 4.0 - 1.0) * px * 0.5;
    for ch in s.chars() {
        for (row, bits) in shape(ch).into_iter().enumerate() {
            let y = y + row as f32 * px;
            // A full row is one stroke.
            if bits == 7 {
                g.rect(r(at, y, 3.0 * px, px), 0.0, c);
                continue;
            }
            for k in (0..3).filter(|k| bits & (4 >> k) != 0) {
                g.rect(r(at + k as f32 * px, y, px, px), 0.0, c);
            }
        }
        at += 4.0 * px;
    }
}
/// Paper snippets raining down.
pub fn confetti(g: &Gfx, b: R, t: f32, a: f32) {
    if a < 0.02 {
        return;
    }
    for i in 0..26 {
        let q = t * (0.28 + 0.2 * rnd(i, 1)) + spread(i);
        let (f, n) = (q.fract(), q as i32);
        let (x, y) = (b.x + b.w * rnd(i, n) + (t * 2.0 + i as f32).sin() * 3.0, b.y - 3.0 + f * (b.h + 4.0));
        let c = [hex(0xFFD23F), hex(0xFF5C5C), hex(0x5CC8FF), hex(0x6BE08A), hex(0xC58CFF)][i as usize % 5];
        g.rect(r(x, y, 2.4, 1.0 + 1.6 * (t * 7.0 + i as f32).sin().abs()), 0.3, c.a(a * edge(b, x)));
    }
}
/// Smoke or dust that rises and thins out. `f` runs from 0 to 1.
pub fn smoke(g: &Gfx, b: R, x: f32, wide: f32, f: f32, c: Col) {
    if f <= 0.0 || f >= 1.0 {
        return;
    }
    for i in 0..12 {
        let sx = x + (spread(i) - 0.5) * wide * (0.4 + 0.6 * f);
        g.circle(sx, b.y + b.h - 12.0 - 26.0 * f * rnd(i, 1), 4.0 + 6.0 * f, c.a(0.36 * (1.0 - f) * edge(b, sx)));
    }
}
/// A crooked line of lightning.
pub fn bolt(g: &Gfx, a: P, b: P, t: f32, seed: i32, w: f32, c: Col) {
    let n = (t * 22.0) as i32 + seed * 17;
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = (dx * dx + dy * dy).sqrt().max(1.0);
    let k = ((l / 7.0) as i32).clamp(3, 14);
    let p: Vec<_> = (0..=k).map(|i| {
        let q = mid(a, b, i as f32 / k as f32);
        let o = if i == 0 || i == k { 0.0 } else { (rnd(n, i) - 0.5) * 9.0 };
        (q.0 - dy / l * o, q.1 + dx / l * o)
    }).collect();
    g.line(&p, w * 2.4, c.a(0.3 * c.3));
    g.line(&p, w, c.mix(hex(0xFFFFFF), 0.5));
}
/// A stream of fire from a mouth, over the last `LIFE` seconds of burning. `p` is how long it burns, `long` for how long it will.
pub fn flames(g: &Gfx, lip: P, reach: f32, t: f32, p: f32, long: f32, cols: [Col; 3]) {
    const LIFE: f32 = 0.7;
    for i in 0..34 {
        let q = t / LIFE + spread(i);
        let (f, k) = (q.fract(), q as i32);
        let born = p - f * LIFE;
        if born < 0.0 || born > long {
            continue;
        }
        let x = lip.0 + reach * f.powf(0.85) * (0.8 + 0.2 * rnd(i, k));
        let y = lip.1 + (rnd(i, k + 3) - 0.5) * 30.0 * f - 5.0 * f * f;
        let hot = cols[0].mix(cols[1], smooth(0.0, 0.3, f)).mix(cols[2], smooth(0.35, 0.9, f));
        g.circle(x, y, 1.8 + 7.0 * f, hot.a((1.0 - f).powf(0.7) * 0.6));
    }
}
