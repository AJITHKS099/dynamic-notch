//! Bigger little stories: a duel, a dragon, and Kerala's two festivals. Pure functions of time like the others.

use super::festive::oval;
use super::rivals::{effects, play, Beat, World, M};
use super::season::{edge, halo, rnd, spread};
use super::*;
use crate::anim::smooth;
use std::f32::consts::{PI, TAU};

pub type P = (f32, f32);
pub fn mid(a: P, b: P, p: f32) -> P {
    (a.0 + (b.0 - a.0) * p, a.1 + (b.1 - a.1) * p)
}
/// Rises from 0 to 1 between `a` and `b`, and falls again between `c` and `d`.
pub fn hill(p: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    smooth(a, b, p) * (1.0 - smooth(c, d, p))
}

/// How a fighter stands. Everything is measured from the point between the feet, facing right.
#[derive(Clone, Copy)]
pub struct Stance {
    pub at: P,
    /// 1 looks right, -1 left.
    pub way: f32,
    pub lean: f32,
    /// The front hand, then the back one.
    pub hands: [P; 2],
    pub legs: f32,
    /// How far the front leg is stretched out in a kick.
    pub kick: f32,
    /// Turned about the hips, for tumbling.
    pub turn: f32,
    /// Squeezed to a line while he comes or goes in an instant.
    pub thin: f32,
    pub fade: f32,
}
impl Stance {
    pub fn new(x: f32, base: f32, way: f32, lean: f32, hands: [P; 2], legs: f32) -> Stance {
        Stance { at: (x, base), way, lean, hands, legs, kick: 0.0, turn: 0.0, thin: 1.0, fade: 1.0 }
    }
    pub fn pt(&self, u: f32, v: f32) -> P {
        let (mut u, mut v) = (u - v * self.lean, v);
        if self.turn != 0.0 {
            let (s, c) = self.turn.sin_cos();
            (u, v) = (u * c - (v + 20.0) * s, u * s + (v + 20.0) * c - 20.0);
        }
        (self.at.0 + self.way * u * self.thin, self.at.1 + v)
    }
    pub fn c(&self, c: Col) -> Col {
        c.a(c.3 * self.fade)
    }
    /// Moves the hands toward a pose.
    pub fn pose(&mut self, to: [P; 2], w: f32) {
        self.hands = [0, 1].map(|i| mid(self.hands[i], to[i], w));
    }
    /// Walks, runs or slides to a place between two moments.
    pub fn go(&mut self, p: f32, a: f32, b: f32, x: f32) {
        self.at.0 += (x - self.at.0) * smooth(a, b, p);
        let w = hill(p, a, a + 0.25, b - 0.25, b);
        self.legs += ((p * 9.0).sin() * 5.0 - self.legs) * w;
    }
    pub fn limb(&self, g: &Gfx, from: P, bend: P, to: P, w: f32, c: Col) {
        g.line(&[self.pt(from.0, from.1), self.pt(bend.0, bend.1), self.pt(to.0, to.1)], w * (0.4 + 0.6 * self.thin), self.c(c));
    }
    pub fn arm(&self, g: &Gfx, i: usize, sleeve: Col, skin: Col, fist: f32) {
        let (from, to) = ((if i == 0 { 3.5 } else { -3.5 }, -27.5), self.hands[i]);
        let m = mid(from, to, 0.5);
        self.limb(g, from, (m.0 - 1.0, m.1 + 2.4), to, 3.6, sleeve);
        let h = self.pt(to.0, to.1);
        g.circle(h.0, h.1, fist, self.c(skin));
    }
    pub fn body(&self, g: &Gfx, suit: Col, boots: Col, belt: Col) {
        for m in [-1.0, 1.0] {
            let k = if m > 0.0 { self.kick } else { 0.0 };
            let foot = mid((m * self.legs, -1.8), (14.0, -21.0), k);
            let knee = mid((m * self.legs * 0.75 + 1.2, -8.5), (8.0, -20.0), k);
            self.limb(g, (m * 1.8, -16.0), knee, foot, 4.6, suit);
            let shin = mid(knee, foot, 0.55);
            self.limb(g, shin, mid(shin, foot, 0.7), (foot.0 + 1.6 * (1.0 - k), foot.1 + 0.2 - 1.8 * k), 4.0, boots);
        }
        g.fill_poly(&[self.pt(-5.6, -30.0), self.pt(5.6, -30.0), self.pt(3.8, -15.0), self.pt(-3.8, -15.0)], self.c(suit));
        g.line(&[self.pt(-3.4, -17.0), self.pt(3.4, -17.0)], 2.2, self.c(belt));
    }
}

const SKIN: Col = hex(0xF3C79B);
pub const SKY: Col = hex(0x5CC8FF);

/// `gold` and `blue` are his two stronger forms.
fn goku(g: &Gfx, him: &Stance, gold: f32, blue: f32) {
    if him.thin < 0.12 {
        return;
    }
    let (gi, navy) = (hex(0xFF7A1F), hex(0x2F63D8));
    him.arm(g, 1, SKIN, SKIN, 2.0);
    him.body(g, gi, navy, navy);
    g.fill_poly(&[him.pt(-2.4, -30.4), him.pt(3.0, -30.4), him.pt(0.8, -26.0)], navy);
    him.arm(g, 0, SKIN, SKIN, 2.2);
    let up = gold.max(blue);
    let hair = hex(0x26262E).mix(hex(0xFFDB3A), gold).mix(hex(0x35B8F5), blue);
    let hc = |u: f32, v: f32| him.pt(u, v - 36.0);
    // Black spikes to every side; in the stronger forms they stand up.
    let wild = [(5.2, -1.0), (6.6, -7.0), (3.4, -5.4), (3.4, -11.5), (0.2, -6.6), (-3.6, -12.0), (-3.6, -5.6), (-10.0, -8.2), (-5.6, -2.2), (-10.6, -1.2), (-5.4, 1.2), (-6.0, 4.0), (-2.4, 2.0), (1.6, -2.4)];
    let tall = [(5.0, -1.0), (7.4, -9.0), (3.8, -6.0), (4.6, -14.0), (0.6, -7.4), (-1.4, -16.0), (-3.4, -6.8), (-7.4, -13.0), (-5.4, -3.0), (-9.4, -6.4), (-5.4, 0.4), (-5.6, 3.0), (-2.4, 2.0), (1.6, -2.4)];
    let c = hc(0.6, 0.0);
    oval(g, c, (5.0 * him.thin, 5.0), 0.0, 0.0, SKIN);
    let l: Vec<_> = wild.iter().zip(tall).map(|(a, b)| mid(*a, b, up)).map(|q| hc(q.0, q.1)).collect();
    // A thin light edge, or black hair would vanish on the black notch.
    let mut rim = l.clone();
    rim.push(l[0]);
    g.line(&rim, 1.3, hex(0x8A8A98).mix(hex(0xFFF2A8), gold).mix(hex(0xC9F1FF), blue));
    g.fill_poly(&l, hair);
    g.line(&[hc(3.0, -0.6), hc(3.0, 0.8)], 1.2, hex(0x16161A));
}

/// `blow` is how hard the wind pulls his cape, `big` how much he means his fist.
fn saitama(g: &Gfx, he: &Stance, t: f32, blow: f32, big: f32) {
    let flap = |k: f32| (t * 6.0 + k).sin() * (1.0 + 2.0 * blow);
    let cape = [he.pt(4.0, -30.5), he.pt(-4.5, -30.5), he.pt(-7.0 - 3.0 * blow, -20.0 + 0.4 * flap(1.0)), he.pt(-8.0 - 7.0 * blow + 0.5 * flap(0.4), -9.0 + flap(0.0) * blow), he.pt(-2.0 - 3.0 * blow, -5.0 + 0.6 * flap(2.0)), he.pt(1.0, -8.0)];
    g.fill_poly(&cape, he.c(hex(0xE9ECF2)));
    let (suit, red) = (hex(0xFFD93B), hex(0xE5392F));
    he.arm(g, 1, suit, red, 2.4);
    he.body(g, suit, red, hex(0x2A2A2E));
    g.line(&[he.pt(-4.6, -30.0), he.pt(4.6, -30.0)], 2.2, he.c(hex(0xF6F8FC)));
    let h = he.pt(0.4, -36.4);
    oval(g, h, (4.7, 5.5), 0.0, 0.0, he.c(SKIN));
    // The shine on his head, and a face that says little.
    let shine = he.pt(-1.4, -39.8);
    g.circle(shine.0, shine.1, 1.3 + 0.4 * (t * 2.0).sin(), he.c(hex(0xFFFFFF).a(0.9)));
    for u in [1.2, 3.6] {
        let e = he.pt(u, -36.6);
        g.circle(e.0, e.1, 0.75, he.c(hex(0x16161A)));
    }
    g.line(&[he.pt(1.6, -33.6), he.pt(3.4, -33.6)], 0.7, he.c(hex(0x7A4A32)));
    he.arm(g, 0, suit, red, 2.5 + 1.1 * big);
}

/// Tongues of light around him, and pebbles rising from the ground.
pub fn aura(g: &Gfx, b: R, t: f32, at: P, power: f32, c: Col) {
    if power < 0.01 {
        return;
    }
    let (x, y) = at;
    halo(g, x, y - 20.0, 25.0, c.a(0.34 * power.min(1.2)));
    let l: Vec<_> = (0..=22).map(|i| {
        let a = PI + i as f32 / 22.0 * PI;
        let tip = if i % 2 == 0 { 1.0 } else { 1.18 + 0.14 * (t * 21.0 + i as f32 * 1.9).sin() };
        (x + a.cos() * 13.5 * tip, y + a.sin() * 42.0 * tip.min(1.24))
    }).collect();
    g.fill_poly(&l, c.a(0.22 * power.min(1.3)));
    for i in 0..6 {
        let q = (t * 0.9 + spread(i)).fract();
        let px = x - 17.0 + 34.0 * spread(i * 3 + 1);
        g.circle(px, b.y + b.h - 9.0 - q * 26.0, 1.0, FG.a(0.6 * power.min(1.0) * (1.0 - q)));
    }
}
/// A blow: a star that bursts. `f` runs from 0 to 1.
pub fn burst(g: &Gfx, (x, y): P, f: f32, big: f32, c: Col) {
    if f <= 0.0 || f >= 1.0 {
        return;
    }
    let star: Vec<_> = (0..12).map(|k| (k as f32 * TAU / 12.0 + 0.3, if k % 2 == 0 { (2.0 + 6.0 * f) * big } else { 1.6 * big })).map(|(a, r)| (x + a.cos() * r, y + a.sin() * r)).collect();
    g.fill_poly(&star, c.a(1.0 - f));
}
/// Blows that land on nothing, all around a place.
fn blows(g: &Gfx, t: f32, (x, y): P, a: f32) {
    if a < 0.5 {
        return;
    }
    for i in 0..3 {
        let q = t * 7.0 + i as f32 / 3.0;
        let (f, n) = (q.fract(), q as i32);
        burst(g, (x + 9.0 * (rnd(i, n) - 0.5), y + 22.0 * (rnd(i, n + 5) - 0.5)), f, 0.9, hex(0xFFF2C0));
    }
}
/// The streaks left where someone came or went in an instant.
pub fn blink(g: &Gfx, (x, y): P, a: f32) {
    if a < 0.02 {
        return;
    }
    for i in 0..5 {
        let dx = -7.0 + 3.5 * i as f32;
        let h = 14.0 + 22.0 * spread(i * 2 + 1);
        g.line(&[(x + dx, y - 20.0 - h * 0.5), (x + dx, y - 20.0 + h * 0.5)], 1.2, hex(0xCFE9FF).a(0.8 * a));
    }
}
/// A bowl of noodles, held out in front.
pub fn noodles(g: &Gfx, (x, y): P, t: f32, a: f32) {
    if a < 0.02 {
        return;
    }
    for i in 0..3 {
        let q = (t * 0.6 + i as f32 / 3.0).fract();
        g.circle(x - 2.5 + 2.5 * i as f32 + (t * 2.0 + i as f32).sin(), y - 3.0 - 11.0 * q, 1.2 + 1.2 * q, FG.a(0.35 * a * (1.0 - q)));
    }
    let l: Vec<_> = (0..=8).map(|i| PI * i as f32 / 8.0).map(|k| (x + k.cos() * 5.4, y - 1.6 + k.sin() * 5.0)).collect();
    g.fill_poly(&l, hex(0xF4F4F6).a(a));
    g.line(&[(x - 4.6, y - 1.8), (x + 4.6, y - 1.8)], 1.7, hex(0xFFCE5A).a(a));
    g.line(&[(x - 4.4, y + 0.6), (x + 4.4, y + 0.6)], 1.0, hex(0xE5392F).a(a));
}

/// Three bouts of single moves within the duel. Each ends where it began.
const FIRST: &[Beat] = &[(1.7, 0, M::Jabs), (1.5, 0, M::Kick), (1.6, 0, M::Sweep), (1.6, 0, M::Spin), (1.5, 0, M::Flip), (1.8, 0, M::Slam), (1.3, 0, M::Part)];
const SECOND: &[Beat] = &[(1.5, 0, M::Upper), (1.7, 0, M::Catch), (1.4, 0, M::Part)];
const THIRD: &[Beat] = &[(1.8, 0, M::Head), (1.9, 0, M::Hammer), (1.8, 0, M::Smash), (1.5, 0, M::Part)];

/// Goku against Saitama, from hello to noodles, in thirteen acts. Lasts `ROUND` seconds, which has to divide the clock's two hours.
pub const ROUND: f32 = 144.0;
pub fn duel(g: &Gfx, b: R, t: f32) {
    let base = b.y + b.h - 9.0;
    let p = t % ROUND;
    let (left, right, cx) = (b.x + 22.0, b.x + b.w - 20.0, b.cx());
    let done = |a: f32, b: f32| ((p - a) / (b - a)).clamp(0.0, 1.0);
    g.line(&[(b.x + 4.0, base), (b.x + b.w - 4.0, base)], 1.0, FG.a(0.22));

    let gold = hill(p, 12.8, 13.6, 68.5, 69.5);
    let blue = hill(p, 68.5, 69.5, 122.6, 124.0);
    // How brightly the aura burns: most while he gathers strength.
    let power = gold.max(blue) * (0.75 + 0.5 * hill(p, 12.5, 13.5, 15.5, 16.2) + 0.55 * hill(p, 66.5, 69.5, 72.0, 73.0) + 0.3 * hill(p, 91.0, 92.0, 99.0, 100.0));

    let breath = (t * 2.2).sin() * 0.4;
    let mut him = Stance::new(left, base, 1.0, 0.10, [(8.5, -22.0 + breath), (3.0, -18.5 + breath)], 5.5);
    let mut he = Stance::new(right, base, -1.0, 0.0, [(5.0, -14.5 + breath * 0.5), (-5.0, -14.5 + breath * 0.5)], 3.4);
    let (mut blow, mut big, mut bag) = (0.35f32, 0.0f32, (right + 11.0, base));
    let jab = (t * 24.0).sin();
    let fists = [(12.0 + 6.0 * jab, -27.0 + 3.0 * jab), (12.0 - 6.0 * jab, -24.0)];
    let guard = [(9.0, -26.0), (6.0, -22.0)];
    let clench = [(8.5, -16.0), (-8.5, -16.0)];
    let one = [(14.0, -26.0), (-6.0, -20.0)];
    let head = [(2.0, -41.0), (-5.0, -14.5)];
    let mut spar: Option<World> = None;

    match p {
        // 1. Goku appears out of nothing, Saitama comes back from the shops.
        p if p < 8.0 => {
            him.thin = smooth(1.0, 1.3, p);
            he.at.0 = b.x + b.w + 22.0;
            he.go(p, 2.0, 5.6, right);
            let carry = 1.0 - smooth(6.0, 6.6, p);
            he.pose([(5.0, -14.5), (-6.0, -14.0)], carry);
            let hand = he.pt(-6.0, -13.0);
            bag = mid(bag, (hand.0, hand.1 + 9.0), carry);
            him.pose([(9.0 + 2.5 * (t * 9.0).sin(), -39.0), (3.0, -18.5)], hill(p, 4.6, 5.0, 6.8, 7.4));
        }
        // 2. Warming up. One of them yawns, the other turns golden.
        p if p < 16.0 => {
            let warm = hill(p, 8.2, 8.6, 11.4, 11.9);
            him.at.1 -= warm * (t * 7.0).sin().abs() * 3.0;
            him.pose(fists, warm * 0.6);
            he.pose([(3.6, -33.6), (-5.0, -14.5)], hill(p, 9.4, 9.9, 11.2, 11.8));
            let w = hill(p, 12.0, 12.5, 15.4, 16.0);
            him.pose(clench, w);
            him.legs += 3.5 * w;
            him.at.0 += (t * 47.0).sin() * 0.6 * w;
            blow += 0.6 * smooth(12.8, 13.4, p) * w;
        }
        // 3. Everything he has learned, one thing after the other. Saitama scratches his head.
        p if p < 27.0 => {
            let w = play(b, p - 16.0, t, 27.0, Some(1), true, FIRST, |_, _, _, _| {}).w;
            him = w.s[0];
            he.way = w.s[1].way;
            he.pose(head, hill(p, 21.0, 21.4, 22.2, 22.6));
            blow += 0.4 * hill(p, 16.2, 16.6, 25.0, 26.0);
            spar = Some(w);
        }
        // 4. He is here, there and behind, and still hits nothing.
        p if p < 37.0 => {
            let c = hill(p, 27.0, 28.0, 35.8, 37.0);
            he.go(p, 27.0, 28.0, cx);
            he.go(p, 35.8, 37.0, right);
            const SPOTS: [(f32, f32); 6] = [(-21.0, 0.0), (21.0, 0.0), (-21.0, 15.0), (22.0, 14.0), (-21.0, 0.0), (20.0, 2.0)];
            let q = (p - 28.2) / 1.2;
            if (0.0..6.0).contains(&q) {
                let (k, f) = (q as usize, q.fract());
                let (dx, up) = SPOTS[k];
                him.at = (cx + dx, base - up);
                him.way = -dx.signum();
                him.thin = hill(f, 0.0, 0.12, 0.86, 1.0);
                let hit = hill(f, 0.25, 0.4, 0.62, 0.78);
                him.pose(fists, 1.0);
                him.kick = if k % 2 == 1 { hit } else { 0.0 };
                him.lean = 0.25 * hit;
                // From above he comes head first.
                if up > 10.0 {
                    him.turn = 1.15;
                    him.pose([(3.0, -39.0 - 4.0 * hit), (-4.0, -15.0)], 1.0);
                    him.kick = 0.0;
                }
                he.at.0 += -dx.signum() * -5.0 * hit * if k % 2 == 0 { 1.0 } else { -1.0 };
                he.lean = 0.35 * hit * if dx < 0.0 { -1.0 } else { 1.0 };
                blow += 0.5 * hit * c;
            } else {
                him.thin = if p < 28.2 { 1.0 - smooth(27.9, 28.1, p) } else { smooth(35.5, 35.8, p) };
            }
        }
        // 5. A hail of light, slapped away ball by ball.
        p if p < 47.0 => {
            let w = hill(p, 37.4, 38.0, 45.6, 46.2);
            let k = (t * 7.4).sin();
            him.pose([(11.0 + 3.0 * k, -26.0), (11.0 - 3.0 * k, -23.0)], w);
            him.legs += 2.0 * w;
            let slap = (p - 38.0) / 0.8;
            if (0.4..9.4).contains(&slap) {
                let f = (slap - 0.6).rem_euclid(1.0);
                he.pose([(8.0, -36.0 + 20.0 * (f * 2.0 - 0.6).clamp(0.0, 1.0) * (1.0 - smooth(0.84, 1.0, f))), (-5.0, -14.5)], 1.0);
            }
            he.pose([(1.0, -22.0 + 3.0 * (t * 16.0).sin()), (-5.0, -14.5)], hill(p, 46.0, 46.2, 46.7, 47.0));
        }
        // 6. Up into the air: they cross again and again.
        p if p < 57.0 => {
            let w = hill(p, 47.0, 47.8, 55.8, 56.8);
            let q = (p - 47.4) / 1.05;
            let swing = (q * PI).cos();
            let lift = 11.0 + 5.0 * (q * 2.1).sin();
            him.at = mid(him.at, (cx - swing * 27.0, base - lift - 3.0), w);
            he.at = mid(he.at, (cx + swing * 27.0, base - lift + 3.0), w);
            if w > 0.6 {
                him.way = if swing > 0.0 { 1.0 } else { -1.0 };
                he.way = -him.way;
            }
            // They fly flat, a fist ahead.
            for f in [&mut him, &mut he] {
                f.pose([(3.5, -42.0), (-5.0, -14.0)], w);
                f.turn = 1.2 * w;
                f.legs += (2.4 - f.legs) * w;
            }
            blow += 0.6 * w;
        }
        // 7. One finger is enough.
        p if p < 66.0 => {
            he.go(p, 57.4, 59.2, left + 21.0);
            he.pose([(12.0, -34.0), (-5.0, -14.5)], hill(p, 59.6, 60.0, 60.6, 61.0));
            let out = done(60.25, 60.7);
            let back = 1.0 - (1.0 - done(63.0, 63.9)).powi(2);
            if p < 62.9 {
                him.at.0 -= out * 60.0;
                him.at.1 -= (out * PI).sin() * 10.0;
                him.turn = -out * 5.0;
            } else {
                him.at.0 -= (1.0 - back) * 60.0;
                him.at.1 -= (1.0 - back) * 16.0;
                him.lean += 0.5 * (1.0 - back);
                him.pose(guard, 1.0 - smooth(64.4, 65.0, p));
            }
            he.pose(head, hill(p, 61.2, 61.6, 62.2, 62.6));
            if (62.6..64.6).contains(&p) {
                he.way = 1.0;
            }
            he.go(p, 62.6, 64.6, right);
        }
        // 8. Goku finds a stronger form, and tries it out.
        p if p >= 72.4 && p < 77.0 => {
            let w = play(b, p - 72.4, t, 27.0, Some(1), true, SECOND, |_, _, _, _| {}).w;
            him = w.s[0];
            blow += 0.5;
            spar = Some(w);
        }
        p if p < 77.0 => {
            let w = hill(p, 66.2, 66.8, 71.6, 72.3);
            him.pose(clench, w);
            him.legs += 4.0 * w;
            him.lean -= 0.12 * w;
            him.at.0 += (t * 47.0).sin() * (0.4 + 0.7 * smooth(66.5, 69.0, p)) * w;
            he.pose([(5.0, -37.0), (-5.0, -14.5)], hill(p, 69.0, 69.6, 71.4, 72.0));
            blow += w * (0.3 + 0.7 * smooth(68.0, 69.5, p));
        }
        // 9. Saitama hops from side to side, too fast to see. Then he stands still again, and it is no use either.
        p if (83.0..90.0).contains(&p) => {
            let w = play(b, p - 83.0, t, 27.0, Some(1), true, THIRD, |_, _, _, _| {}).w;
            him = w.s[0];
            he.way = w.s[1].way;
            he.pose([(3.6, -33.6), (-5.0, -14.5)], hill(p, 85.4, 85.8, 87.2, 87.6));
            blow += 0.5;
            spar = Some(w);
        }
        p if p < 90.0 => {
            let n = hill(p, 77.2, 77.6, 82.2, 82.8);
            let w = hill(p, 77.6, 78.2, 81.6, 82.4);
            let hop = |t: f32| right - 14.0 + (t * 9.0).sin() * 15.0;
            him.at.0 += n * (right - left - 52.0);
            him.pose(fists, n);
            him.lean += 0.2 * n;
            him.kick = n * (t * 3.7).sin().max(0.0).powi(3);
            for i in (1..=3).rev() {
                let mut ghost = he;
                ghost.at.0 += (hop(t - 0.075 * i as f32) - right) * w;
                ghost.fade = 0.32 * w / i as f32;
                if w > 0.1 {
                    saitama(g, &ghost, t, 0.8, 0.0);
                }
            }
            he.at.0 += (hop(t) - right) * w;
            he.lean = 0.16 * (t * 9.0).cos() * w;
            blow += 0.6 * w;
        }
        // 10. The great wave against one punch.
        p if p < 104.0 => {
            let charge = hill(p, 91.0, 91.6, 95.0, 95.2);
            let beam = hill(p, 95.0, 95.3, 101.0, 101.6);
            him.pose([(-7.0, -17.0), (-8.5, -19.0)], charge);
            him.pose([(13.0, -26.0), (12.5, -23.0)], beam);
            him.lean += 0.14 * beam - 0.1 * charge;
            him.legs += 3.0 * charge.max(beam);
            him.at.0 += (t * 47.0).sin() * (0.3 * charge + 0.5 * beam);
            big = hill(p, 97.6, 98.2, 101.8, 102.6);
            he.pose(one, big);
            he.lean += 0.16 * big;
            he.legs += 3.0 * big;
            blow += 0.65 * beam;
        }
        // 11. A ball made of everyone's strength.
        p if p < 116.0 => {
            let up = hill(p, 104.4, 105.2, 110.6, 110.9);
            him.pose([(5.0, -43.0), (-4.0, -43.0)], up);
            him.pose([(13.0, -24.0), (11.0, -20.0)], hill(p, 110.6, 110.9, 112.4, 113.0));
            him.lean += 0.25 * hill(p, 110.6, 110.9, 112.4, 113.0) - 0.05 * up;
            he.pose([(13.0, -29.0), (-5.0, -14.5)], hill(p, 111.0, 111.4, 113.0, 113.15));
            big = hill(p, 113.0, 113.2, 113.9, 114.5);
            he.pose([(9.0, -43.0), (-6.0, -20.0)], big);
            blow += 0.6 * hill(p, 110.8, 111.4, 114.0, 115.0);
        }
        // 12. Fist against fist, once.
        p if p < 128.0 => {
            let ready = hill(p, 116.4, 117.0, 118.0, 118.2);
            let meet = hill(p, 118.0, 118.45, 121.0, 121.35);
            him.at.0 += meet * (cx - 15.5 - left);
            he.at.0 += meet * (cx + 15.5 - right);
            for f in [&mut him, &mut he] {
                f.pose([(-7.0, -22.0), (6.0, -23.0)], ready);
                f.pose([(14.5, -26.0), (-7.0, -19.0)], meet);
                f.lean += 0.14 * ready + 0.22 * meet;
                f.legs += 3.5 * ready.max(meet);
                f.at.0 += (t * 53.0).sin() * 0.7 * meet;
            }
            big = meet;
            blow += 0.65 * meet.max(hill(p, 121.0, 121.2, 122.0, 124.0));
            // Out of breath.
            let worn = hill(p, 122.4, 123.4, 126.8, 127.8);
            him.pose([(7.0, -13.5), (1.0, -13.0)], worn);
            him.lean += worn * (0.24 + 0.05 * (t * 5.0).sin());
            he.pose([(9.0, -31.0), (-5.0, -14.5)], hill(p, 124.0, 124.5, 126.4, 127.0));
        }
        // 13. Noodles, a last bump of fists, and home.
        _ => {
            him.go(p, 128.4, 130.4, cx - 19.0);
            he.go(p, 128.4, 130.4, cx + 19.0);
            let eat = hill(p, 130.6, 131.0, 138.4, 138.9);
            for (f, k) in [(&mut him, 0.0), (&mut he, 1.3)] {
                let sip = (t * 2.6 + k).sin().max(0.0);
                f.pose([(8.0, -22.0), (6.0 - 2.5 * sip, -23.0 - 9.0 * sip)], eat);
                f.pose([(16.5, -26.0), (-4.0, -18.0)], hill(p, 139.2, 139.6, 140.4, 140.8));
            }
            him.pose([(3.5, -38.5), (3.0, -18.5)], hill(p, 141.0, 141.3, 142.3, 142.5));
            him.thin = 1.0 - smooth(142.2, 142.5, p);
            if p > 140.9 {
                he.way = 1.0;
            }
            he.go(p, 140.9, 143.7, b.x + b.w + 22.0);
            // The shopping goes home with him.
            let hand = he.pt(6.0, -13.0);
            if he.at.0 > right + 3.0 {
                he.pose([(6.0, -14.0), (-5.0, -14.5)], 1.0);
                bag = (hand.0.max(bag.0), base - (base - hand.1 - 9.0) * smooth(right + 3.0, right + 8.0, he.at.0));
            }
        }
    }

    // The shopping bag waits at the side.
    g.line(&[(bag.0 - 2.0, bag.1 - 8.0), (bag.0, bag.1 - 11.0), (bag.0 + 2.0, bag.1 - 8.0)], 0.9, hex(0xD8DCE4));
    g.fill_poly(&[(bag.0 - 3.6, bag.1 - 8.4), (bag.0 + 3.6, bag.1 - 8.4), (bag.0 + 4.4, bag.1), (bag.0 - 4.4, bag.1)], hex(0xF1F3F7));
    g.line(&[(bag.0 + 1.6, bag.1 - 8.4), (bag.0 + 3.2, bag.1 - 13.0)], 1.4, hex(0x5DB84A));

    if him.thin > 0.5 {
        let c = hex(0xFFD23F).mix(SKY, blue);
        // Lying flat in the air he only glows.
        let flat = smooth(0.1, 0.7, him.turn.abs());
        aura(g, b, t, him.at, power * (1.0 - flat), c);
        halo(g, him.at.0, him.at.1 - 20.0, 27.0, c.a(0.5 * power * flat));
    }
    goku(g, &him, gold, blue);
    saitama(g, &he, t, blow.min(1.0), big);

    if let Some(w) = &spar {
        effects(g, w, hex(0xFFF2C0));
    }
    // What flies, flashes and smokes, act by act.
    let chest = |s: &Stance| s.pt(3.0, -25.0);
    match p {
        p if p < 8.0 => blink(g, (left, base), hill(p, 0.6, 0.95, 1.1, 1.6)),
        p if p < 37.0 => {
            blink(g, (left, base), hill(p, 27.8, 28.0, 28.1, 28.4).max(hill(p, 35.2, 35.5, 35.7, 36.1)));
            let q = (p - 28.2) / 1.2;
            if (0.0..6.0).contains(&q) {
                blink(g, him.at, 1.0 - smooth(0.0, 0.25, q.fract()));
                burst(g, mid(him.pt(14.0, -26.0), chest(&he), 0.4), (q.fract() - 0.4) / 0.4, 1.1, hex(0xFFF2C0));
            }
        }
        p if p < 47.0 => {
            let (from, to) = (him.pt(15.0, -25.0), he.pt(10.0, -27.0));
            for i in 0..9 {
                let q = (p - 38.0) / 0.8 - i as f32;
                let away = (b.x + b.w * (0.30 + 0.62 * rnd(i, 4)), b.y + 9.0 + 9.0 * rnd(i, 6));
                let at = if q < 0.6 { mid(from, to, q / 0.6) } else { mid(to, away, (q - 0.6) / 0.6) };
                if (0.0..1.2).contains(&q) {
                    halo(g, at.0, at.1, 8.0, hex(0xFFD23F).a(0.7));
                    g.circle(at.0, at.1, 2.7, hex(0xFFFBE0));
                }
                burst(g, to, (q - 0.6) / 0.3, 0.8, hex(0xFFFFFF));
                burst(g, away, (q - 1.2) / 0.6, 1.5, hex(0xFFB03A));
            }
        }
        p if p < 57.0 => {
            // They meet halfway through each crossing.
            let q = (p - 47.4) / 1.05;
            let f = (q - 0.5).rem_euclid(1.0);
            if q > 0.5 && q < 8.6 {
                let at = (cx, him.at.1 - 18.0);
                burst(g, at, f / 0.45, 1.8, hex(0xFFF2C0));
                if f < 0.5 {
                    g.ring(cx, at.1, 5.0 + 34.0 * f, 1.4, FG.a(0.6 * (1.0 - f * 2.0)));
                }
            }
        }
        p if p < 66.0 => {
            burst(g, (left + 5.0, base - 36.0), done(60.2, 60.7), 1.7, hex(0xFFFFFF));
            // Dust where he was thrown out and where he lands.
            for i in 0..7 {
                let q = done(60.3, 61.8).max(0.0) * 1.0;
                let r = done(63.6, 65.0);
                for (f, x) in [(q, b.x + 8.0), (r, left)] {
                    if f > 0.0 && f < 1.0 {
                        g.circle(x + (spread(i) - 0.3) * 34.0 * f, base - 1.0 - 9.0 * f * rnd(i, 2), 1.5 + 3.5 * f, hex(0xC8CCD4).a(0.4 * (1.0 - f)));
                    }
                }
            }
        }
        p if p < 77.0 => {
            // Lightning runs over him.
            let w = hill(p, 68.6, 69.2, 71.6, 72.4);
            for i in 0..3 {
                let n = (t * 9.0) as i32 + i * 31;
                if w > 0.1 && rnd(i, n) > 0.35 {
                    let (x, y) = (him.at.0 - 15.0 + 30.0 * rnd(n, 1), base - 38.0 + 26.0 * rnd(n, 2));
                    let l: Vec<_> = (0..4).map(|k| (x + 3.4 * (rnd(n, 3 + k) - 0.5) * 2.0, y + 4.2 * k as f32)).collect();
                    g.line(&l, 1.0, hex(0xE2F7FF).a(0.9 * w));
                }
            }
            let f = done(69.2, 70.4);
            if f > 0.0 && f < 1.0 {
                g.ring(him.at.0, base - 20.0, 8.0 + 80.0 * f, 2.0, SKY.a(0.7 * (1.0 - f)));
            }
        }
        p if p < 90.0 => blows(g, t, (him.at.0 + 17.0, base - 25.0), hill(p, 77.4, 77.8, 82.0, 82.4)),
        p if p < 104.0 => wave(g, &him, &he, t, p - 90.0),
        p if p < 116.0 => {
            let above = (left + 3.0, b.y + 11.0);
            let to = he.pt(17.0, -29.0);
            let grow = smooth(105.4, 110.0, p);
            let fly = done(110.7, 111.6);
            let off = done(113.1, 113.7);
            let at = mid(mid(above, to, fly * fly * (3.0 - 2.0 * fly)), (to.0 - 12.0, b.y - 26.0), off * off);
            // From everywhere light comes to it.
            let come = hill(p, 105.0, 105.5, 109.4, 110.2);
            for i in 0..16 {
                let q = (t * 0.7 + spread(i)).fract();
                let from = (b.x + b.w * spread(i * 5 + 2), if i % 3 == 0 { b.y + 4.0 } else { base });
                let d = mid(from, above, q * q);
                g.circle(d.0, d.1, 1.2, hex(0xCFF1FF).a(come * smooth(0.0, 0.15, q) * (1.0 - smooth(0.85, 1.0, q))));
            }
            if grow > 0.01 && off < 1.0 {
                let r = 11.5 * grow * (1.0 + 0.04 * (t * 13.0).sin());
                halo(g, at.0, at.1, r * 1.9, SKY.a(0.6));
                g.circle(at.0, at.1, r, hex(0x7FD6FF));
                g.circle(at.0 - r * 0.15, at.1 - r * 0.15, r * 0.72, hex(0xCFF1FF));
                g.circle(at.0 - r * 0.25, at.1 - r * 0.25, r * 0.4, hex(0xFFFFFF));
            }
            burst(g, to, done(113.05, 113.5), 2.4, hex(0xFFFFFF));
            // It bursts far above, and the sky lights up.
            let sky = hill(p, 113.7, 113.9, 114.0, 115.6);
            if sky > 0.01 {
                g.gradient(r(b.x - 4.0, b.y, b.w + 8.0, b.h), 0.0, (0.0, b.y), (0.0, b.y + b.h), &[(0.0, SKY.a(0.5 * sky)), (1.0, SKY.a(0.0))]);
            }
            for i in 0..14 {
                let q = done(113.9, 115.9) * (0.7 + 0.5 * rnd(i, 1));
                if q > 0.0 && q < 1.0 {
                    let x = b.x + b.w * spread(i * 3 + 1);
                    g.circle(x, b.y + 2.0 + 44.0 * q, 1.1, hex(0xE6F8FF).a((1.0 - q) * edge(b, x)));
                }
            }
        }
        p if p < 128.0 => {
            let at = (cx, base - 27.0);
            let push = hill(p, 118.4, 118.6, 121.0, 121.2);
            if push > 0.01 {
                let near = smooth(118.4, 121.0, p);
                halo(g, at.0, at.1, 12.0 + 16.0 * near, hex(0xFFF2C0).a(0.9 * push));
                for i in 0..3 {
                    let q = (t * 1.9 + i as f32 / 3.0).fract();
                    g.ring(at.0, at.1, 4.0 + 44.0 * q, 1.6, FG.a(0.6 * push * (1.0 - q)));
                }
                g.circle(at.0, at.1, 3.0 + 3.0 * near + (t * 40.0).sin() * 0.6, hex(0xFFFFFF).a(push));
            }
            // White for a moment, then smoke.
            g.rect(r(b.x - 4.0, b.y, b.w + 8.0, b.h), 0.0, hex(0xFFFFFF).a(0.75 * hill(p, 120.7, 121.05, 121.15, 122.0)));
            for i in 0..12 {
                let q = done(121.1, 124.6 + 1.6 * rnd(i, 3));
                if q > 0.0 && q < 1.0 {
                    let x = cx + (spread(i) - 0.5) * 78.0 * (0.4 + 0.6 * q);
                    g.circle(x, base - 3.0 - 24.0 * q * rnd(i, 1), 4.0 + 6.0 * q, hex(0xA9AEB8).a(0.34 * (1.0 - q) * edge(b, x)));
                }
            }
        }
        _ => {
            let a = hill(p, 130.6, 131.0, 138.4, 138.8);
            for s in [&him, &he] {
                let at = s.pt(9.0, -23.5);
                noodles(g, at, t, a);
            }
            // One of them is hungry: the empty bowls pile up beside him.
            for i in 0..9 {
                let c = 131.5 + 0.75 * i as f32;
                let a = smooth(c, c + 0.25, p) * (1.0 - smooth(140.2, 140.8, p));
                let (x, y) = (cx - 36.0 + 1.3 * (i as f32 * 2.3).sin(), base - 3.4 * i as f32 - 9.0 * (1.0 - smooth(c, c + 0.25, p)));
                g.fill_poly(&[(x - 5.0, y - 4.0), (x + 5.0, y - 4.0), (x + 3.0, y), (x - 3.0, y)], hex(0xF4F4F6).a(a));
                g.line(&[(x - 4.4, y - 2.8), (x + 4.4, y - 2.8)], 0.9, hex(0xE5392F).a(a));
            }
            burst(g, (cx, base - 26.5), done(139.5, 140.2), 1.3, hex(0xFFF2C0));
            blink(g, him.at, hill(p, 142.0, 142.3, 142.5, 143.0));
        }
    }
}

/// The wave: gathered at the hip, sent out, and pushed back by one punch. `p` counts from the start of its act.
fn wave(g: &Gfx, him: &Stance, he: &Stance, t: f32, p: f32) {
    let charge = hill(p, 1.2, 1.8, 5.0, 5.2);
    let beam = hill(p, 5.0, 5.3, 11.0, 11.6);
    if charge > 0.01 {
        let grown = 0.4 + 0.6 * smooth(1.2, 4.8, p);
        let o = him.pt(-8.0, -18.0);
        halo(g, o.0, o.1, 16.0 * charge * grown, SKY.a(0.8));
        g.circle(o.0, o.1, (4.6 + 0.6 * (t * 40.0).sin()) * charge * grown, hex(0xF2FBFF));
        for i in 0..6 {
            let q = (t * 1.4 + spread(i)).fract();
            let a = i as f32 * TAU / 6.0 + t;
            let d = 17.0 * (1.0 - q);
            g.circle(o.0 + a.cos() * d, o.1 + a.sin() * d, 1.0, hex(0xCFF1FF).a(charge * q));
        }
    }
    if beam > 0.01 {
        let (from, to) = (him.pt(15.0, -24.5), he.pt(17.0, -26.0));
        // It wins ground, loses it, and is gone.
        let sway = 0.06 * (t * 2.6).sin() * hill(p, 5.6, 6.2, 9.6, 10.0);
        let end = mid(from, to, smooth(5.05, 5.5, p) * (1.0 - 0.9 * smooth(9.8, 11.0, p)) - sway.abs());
        let wide = beam * (1.0 + 0.14 * (t * 37.0).sin());
        for (w, c) in [(17.0, SKY.a(0.18)), (11.0, SKY.a(0.45)), (6.0, hex(0xF2FBFF))] {
            g.line(&[from, end], w * wide, c);
        }
        halo(g, end.0, end.1, 17.0 * wide, SKY.a(0.8));
        g.circle(end.0, end.1, 5.0 * wide, hex(0xFFFFFF));
        for i in 0..8 {
            let q = (t * 3.0 + spread(i)).fract();
            let a = PI * 1.5 + PI * spread(i * 3 + 2);
            let d = 5.0 + 17.0 * q;
            g.circle(end.0 + a.cos().abs() * d * 0.6 - 4.0 * q, end.1 + a.sin() * d, 1.1, hex(0xCFF1FF).a((1.0 - q) * beam));
        }
    }
    // The wind of that punch.
    let q = smooth(10.6, 12.8, p);
    let hit = hill(p, 10.4, 10.8, 11.6, 12.8);
    if hit > 0.01 {
        let from = he.pt(18.0, -26.0);
        for i in 0..3 {
            let d = 8.0 + (34.0 + 9.0 * i as f32) * q;
            let arc: Vec<_> = (-6..=6).map(|k| k as f32 * 0.11).map(|a| (from.0 - a.cos() * d, from.1 + a.sin() * d)).collect();
            g.line(&arc, 1.8, FG.a(0.55 * hit * (1.0 - q)));
        }
    }
}

/// One stop on the dragon's way: where, and whether it is on the near side of the coil.
#[derive(Clone, Copy)]
struct Stop {
    at: P,
    front: bool,
}
/// The whole way, in even steps of one unit, and the step where the head rests.
fn way(b: R) -> (Vec<Stop>, f32) {
    let (cx, wide, low, high) = (b.x + b.w * 0.36, 21.0, b.y + b.h - 10.5, b.y + 34.0);
    let mut raw: Vec<Stop> = Vec::with_capacity(260);
    // In from the left along the ground.
    for i in 0..24 {
        let p = i as f32 / 24.0;
        raw.push(Stop { at: (b.x - 26.0 + (cx - b.x + 26.0) * p, low + 5.0 - 3.0 * (p * PI * 2.0).sin()), front: true });
    }
    // Two and a half rounds upward. Seen from the front, the far side runs back to the left.
    let turns = 2.5 * TAU;
    for i in 0..=120 {
        let p = i as f32 / 120.0;
        let a = p * turns;
        let grow = 1.0 - 0.22 * p;
        raw.push(Stop { at: (cx + a.sin() * wide * grow, low + (high - low) * p + a.cos() * 5.0), front: a.cos() >= 0.0 });
    }
    // The neck: up, over and forward.
    let from = raw[raw.len() - 1].at;
    let curve = |p0: P, p1: P, p2: P, p3: P, n: i32| (1..=n).map(move |i| i as f32 / n as f32).map(move |p| {
        let q = 1.0 - p;
        let w = [q * q * q, 3.0 * q * q * p, 3.0 * q * p * p, p * p * p];
        (p0.0 * w[0] + p1.0 * w[1] + p2.0 * w[2] + p3.0 * w[3], p0.1 * w[0] + p1.1 * w[1] + p2.1 * w[2] + p3.1 * w[3])
    });
    let head = (cx + 21.0, b.y + 24.0);
    raw.extend(curve(from, (from.0 - 36.0, from.1 - 1.0), (cx - 24.0, b.y + 4.0), head, 40).map(|at| Stop { at, front: true }));
    let rest = raw.len() - 1;
    // Out to the right in one wave.
    raw.extend(curve(head, (head.0 + 34.0, head.1 + 22.0), (b.x + b.w - 14.0, b.y + b.h + 4.0), (b.x + b.w + 30.0, b.y + 12.0), 40).map(|at| Stop { at, front: true }));
    raw.push(Stop { at: (b.x + b.w + 330.0, b.y + 12.0), front: true });
    let (mut out, mut stop, mut gone, mut next) = (Vec::with_capacity(720), 0.0, 0.0, 0.0);
    for (i, w) in raw.windows(2).enumerate() {
        let d = ((w[1].at.0 - w[0].at.0).powi(2) + (w[1].at.1 - w[0].at.1).powi(2)).sqrt();
        while next <= gone + d {
            out.push(Stop { at: mid(w[0].at, w[1].at, (next - gone) / d.max(0.001)), front: w[0].front });
            next += 1.0;
        }
        gone += d;
        if i + 1 == rest {
            stop = gone;
        }
    }
    (out, stop)
}

/// A long dragon coils up, breathes fire and flies on.
pub fn dragon(g: &Gfx, b: R, t: f32) {
    const LONG: f32 = 262.0;
    const STEP: usize = 3;
    let p = (t / 10.0).fract() * 10.0;
    let (path, rest) = way(b);
    // Slows down into the coil, and gathers speed when it leaves.
    let come = 1.0 - (1.0 - (p / 3.4).min(1.0)).powf(1.7);
    let go = ((p - 7.0) / 2.8).clamp(0.0, 1.0).powf(1.6);
    let head = (rest * come + go * (path.len() as f32 - 1.0 - rest)).min(path.len() as f32 - 1.0);
    let ready = hill(p, 3.3, 3.7, 6.3, 6.8);
    let (green, dark, belly, fin) = (hex(0x35C46A), hex(0x17683A), hex(0xF4DE96), hex(0xFF7A3D));
    let spot = |s: f32| -> P {
        let i = s.clamp(0.0, path.len() as f32 - 1.001);
        let q = mid(path[i as usize].at, path[i as usize + 1].at, i.fract());
        // It is never quite still.
        (q.0, q.1 + (s * 0.075 - t * 4.2).sin() * 0.9)
    };
    // Along the body from the tail: place, sideways direction, half width.
    let n = (LONG as usize) / STEP;
    let body: Vec<(P, P, f32, bool, usize)> = (0..=n).filter_map(|i| {
        let s = head - LONG + (i * STEP) as f32;
        if s < 0.0 {
            return None;
        }
        let (q, a, z) = (spot(s), spot(s - 1.5), spot(s + 1.5));
        let (dx, dy) = (z.0 - a.0, z.1 - a.1);
        let l = (dx * dx + dy * dy).sqrt().max(0.001);
        let u = i as f32 / n as f32;
        Some((q, (dy / l, -dx / l), 0.5 + 3.5 * smooth(0.0, 0.42, u) - 0.7 * smooth(0.86, 1.0, u), path[(s as usize).min(path.len() - 1)].front, i))
    }).collect();
    for front in [false, true] {
        let mut i = 0;
        while i < body.len() {
            let mut e = i;
            while e < body.len() && body[e].3 == body[i].3 {
                e += 1;
            }
            // One piece further, so that the parts join.
            let part = &body[i..(e + 1).min(body.len())];
            if body[i].3 == front && part.len() > 1 {
                let side = |k: f32, tip: f32| part.iter().map(move |(q, d, w, _, i)| {
                    let o = k * w + if i % 2 == 0 { tip * (w / 4.0) } else { 0.0 };
                    (q.0 + d.0 * o, q.1 + d.1 * o)
                });
                let shape = |a: Vec<P>, b: Vec<P>| -> Vec<P> { a.into_iter().chain(b.into_iter().rev()).collect() };
                let shade = |c: Col| if front { c } else { c.mix(hex(0), 0.45) };
                g.fill_poly(&shape(side(0.7, 3.6).collect(), side(0.0, 0.0).collect()), shade(fin));
                g.fill_poly(&shape(side(1.0, 0.0).collect(), side(-1.0, 0.0).collect()), if front { green } else { dark });
                if front {
                    g.fill_poly(&shape(side(-0.25, 0.0).collect(), side(-0.95, 0.0).collect()), belly);
                }
            }
            i = e;
        }
    }

    // The head.
    let (o, back) = (spot(head), spot(head - 6.0));
    let (dx, dy) = (o.0 - back.0, o.1 - back.1);
    let l = (dx * dx + dy * dy).sqrt().max(0.001);
    // While it breathes fire it looks straight ahead.
    let (mut c, mut s) = (dx / l * (1.0 - ready) + ready, dy / l * (1.0 - ready));
    let l = (c * c + s * s).sqrt().max(0.001);
    (c, s) = (c / l, s / l);
    let m = if c < 0.0 { -1.0 } else { 1.0 };
    let at = |u: f32, v: f32| (o.0 + u * c - v * m * s, o.1 + u * s + v * m * c);
    let open = 0.12 + 0.55 * hill(p, 3.5, 3.9, 6.2, 6.6);
    let fire = (3.9, 6.2);
    // Fire: each spark was born while the mouth was open.
    const LIFE: f32 = 0.75;
    let lip = at(11.0, 2.0);
    let reach = (b.x + b.w - lip.0 - 4.0).max(20.0);
    if p > fire.0 && p < fire.1 + LIFE {
        for (from, to, big) in [(0, 26, 1.0), (26, 44, 0.55)] {
            for i in from..to {
                let q = t / LIFE + spread(i);
                let (f, k) = (q.fract(), q as i32);
                let born = p - f * LIFE;
                if born < fire.0 || born > fire.1 {
                    continue;
                }
                let x = lip.0 + reach * f.powf(0.85) * (0.8 + 0.2 * rnd(i, k));
                let y = lip.1 + (rnd(i, k + 3) - 0.5) * 30.0 * f - 5.0 * f * f;
                let hot = hex(0xFFF6C8).mix(hex(0xFFC22E), smooth(0.0, 0.3, f)).mix(hex(0xF0431C), smooth(0.35, 0.9, f));
                g.circle(x, y, (1.8 + 7.0 * f) * big, hot.a((1.0 - f).powf(0.7) * if big == 1.0 { 0.55 } else { 0.9 }));
            }
        }
        halo(g, lip.0 + 8.0, lip.1, 20.0, hex(0xFF9A2E).a(0.4 * hill(p, 3.9, 4.1, 6.1, 6.4)));
    }
    let (js, jc) = open.sin_cos();
    let jaw = |u: f32, v: f32| at(1.0 + u * jc - v * js, 1.6 + u * js + v * jc);
    g.fill_poly(&[jaw(-1.0, 0.0), jaw(10.0, 0.0), jaw(9.0, 2.2), jaw(0.0, 3.4)], hex(0x24944F));
    if open > 0.2 {
        g.fill_poly(&[at(1.0, 1.2), at(10.0, 1.6), jaw(8.5, 0.2)], hex(0x8E1B22));
    }
    // Mane, horns, then the skull with its long snout.
    let w = (t * 5.0).sin();
    g.fill_poly(&[at(1.0, -4.0), at(-9.0, -7.0 + w), at(-4.0, -2.6), at(-11.0, -1.0 + w), at(-4.0, 1.0), at(-9.0, 5.0 + w), at(0.0, 3.6)], fin);
    g.line(&[at(0.5, -3.6), at(-3.0, -8.5), at(-8.0, -10.5)], 1.7, belly);
    g.line(&[at(-3.0, -8.5), at(-3.6, -11.6)], 1.3, belly);
    g.fill_poly(&[at(-3.0, -3.8), at(2.0, -5.0), at(5.4, -3.0), at(10.0, -2.8), at(12.4, -1.0), at(11.8, 1.6), at(1.0, 2.6), at(-3.0, 3.2)], green);
    let nose = at(11.0, -2.2);
    g.circle(nose.0, nose.1, 1.2, green);
    for k in [0.0, 1.0] {
        g.line(&[at(10.6, -0.6), at(8.0 - k * 3.0, 5.0 + w + k), at(3.0 - k * 4.0, 7.0 - w * 1.4 - 9.0 * k)], 0.8, belly);
    }
    let eye = at(3.0, -2.0);
    g.circle(eye.0, eye.1, 1.5, hex(0xFFF3B0));
    g.circle(eye.0, eye.1, 0.7, hex(0xB3140F));
}

/// Onam: a snake boat rows past, with a flower carpet behind it like a rising sun.
pub fn onam(g: &Gfx, b: R, t: f32) {
    let water = b.y + b.h - 15.0;
    let x0 = b.cx();
    halo(g, x0, water - 6.0, 46.0, hex(0xFFB02E).a(0.22));
    // Ring by ring, from the outside. Only the half above the water.
    let rings: [(f32, f32, f32, Col); 7] = [(39.0, 24.0, 0.05, hex(0xE8481F)), (34.0, 24.0, 0.06, hex(0xFF9A1F)), (28.5, 16.0, 0.09, hex(0xFFD83B)), (22.5, 16.0, 0.08, hex(0xD92B6A)), (17.0, 8.0, 0.16, hex(0x8E44C9)), (11.5, 8.0, 0.12, hex(0x4CA83A)), (6.5, 8.0, 0.10, hex(0xFFC21F))];
    for (i, (rad, petals, deep, c)) in rings.into_iter().enumerate() {
        let turn = t * 0.12 * if i % 2 == 0 { 1.0 } else { -1.0 };
        let l: Vec<_> = (0..=96).map(|k| PI + PI * k as f32 / 96.0).map(|a| {
            let d = rad * (1.0 - deep + deep * ((a - turn) * petals * 0.5).cos().abs() * 2.0 - deep * 0.5);
            (x0 + a.cos() * d, water + a.sin() * d)
        }).collect();
        g.fill_poly(&l, c);
    }
    // Loose petals.
    for i in 0..9 {
        let q = t * (0.10 + 0.05 * rnd(i, 1)) + spread(i);
        let (f, n) = (q.fract(), q as i32);
        let (x, y) = (b.x + b.w * rnd(i, n) + (t * 1.3 + i as f32).sin() * 4.0, b.y - 3.0 + f * (water - b.y + 3.0));
        let c = [hex(0xFFD83B), hex(0xFF9A1F), hex(0xFF5C93)][i as usize % 3];
        oval(g, (x, y), (2.5, 1.4), t * 1.6 + i as f32, 0.0, c.a(0.95 * edge(b, x) * (1.0 - smooth(0.9, 1.0, f))));
    }

    // The boat: low at the bow, the stern reared up like a snake's hood.
    let half = (b.w * 0.5 - 8.0).min(56.0);
    let (ox, oy) = (x0 + (t * 0.7).sin() * 2.5, water + 1.0 + (t * 2.6).sin() * 0.7);
    let deck = |u: f32| oy - 3.4 - 21.0 * smooth(-0.55, -1.0, u).powf(1.6) - 5.0 * smooth(0.6, 1.0, u).powi(2);
    let keel = |u: f32| (oy + 4.5 * (1.0 - u.powi(4)).max(0.0)).min(deck(u) + 9.0 * (1.0 - u.abs().powi(6)) + 0.8);
    let us = |i: i32| -1.0 + i as f32 / 20.0;
    // Rowers in time, with their paddles.
    let beat = t * 5.0;
    let (sweep, dip) = (beat.sin(), beat.cos());
    let red = hex(0xD8262B);
    // A silk parasol for the guest of honour.
    let (px, py) = (ox - half * 0.36, oy - 25.0);
    g.line(&[(px, oy - 4.0), (px, py)], 1.2, hex(0xE8C46A));
    let dome: Vec<_> = (0..=14).map(|k| PI + PI * k as f32 / 14.0).map(|a| (px + a.cos() * 10.5, py + a.sin() * 8.0)).collect();
    g.fill_poly(&dome, red);
    g.line(&[(px - 10.5, py), (px + 10.5, py)], 1.9, hex(0xFFD35A));
    for k in 0..7 {
        let fx = px - 9.6 + 3.2 * k as f32;
        g.line(&[(fx, py + 1.0), (fx + (t * 4.0 + k as f32).sin() * 0.4, py + 3.2)], 1.0, hex(0xFFD35A));
    }
    for i in 0..9 {
        let u = -0.62 + i as f32 * 0.165;
        if (1..=2).contains(&i) {
            continue;
        }
        let (x, y) = (ox + half * u, deck(u));
        let lean = 1.6 * sweep;
        g.line(&[(x, y), (x + lean, y - 6.0)], 4.0, hex(0xFDFDF6));
        g.circle(x + lean * 1.3, y - 10.0, 2.4, hex(0x8A5230));
        g.line(&[(x + lean * 1.3 - 1.6, y - 11.4), (x + lean * 1.3 + 1.6, y - 11.4)], 1.5, red);
    }
    let mut hull: Vec<_> = (0..=40).map(us).map(|u| (ox + half * u, deck(u))).collect();
    let rim = hull.clone();
    hull.extend((0..=40).rev().map(us).map(|u| (ox + half * u, keel(u))));
    g.fill_poly(&hull, hex(0x7A3F1E));
    g.line(&rim, 1.5, hex(0xF2C14A));
    for i in 0..3 {
        let u = -0.985 + 0.045 * i as f32;
        g.circle(ox + half * u, deck(u) + 1.5 + i as f32, 1.5, hex(0xFFD35A));
    }
    for i in (0..9).filter(|i| !(1..=2).contains(i)) {
        let u = -0.62 + i as f32 * 0.165;
        let (x, y, lean) = (ox + half * u, deck(u), 1.6 * sweep);
        let (hx, hy) = (x + lean + 2.0, y - 5.0);
        g.line(&[(hx, hy), (x + 4.0 - 6.0 * sweep, oy + 8.5 - 4.0 * dip.max(0.0))], 1.6, hex(0xFFD98A));
    }
    // Water, running backwards.
    for (k, (dy, c, a)) in [(3.0, hex(0x2C8FD0), 0.9), (6.6, hex(0x1F6FB0), 0.8), (10.0, hex(0x174F86), 0.7)].into_iter().enumerate() {
        for i in 0..9 {
            let q = 1.0 - (i as f32 / 9.0 + t * (0.16 + 0.05 * k as f32) + 0.37 * k as f32).fract();
            let x = b.x - 8.0 + q * (b.w + 16.0);
            let l: Vec<_> = (-4..=4).map(|j| j as f32).map(|j| (x + j * 1.7, water + dy + 1.0 * (j * 0.8).cos())).collect();
            g.line(&l, 1.7, c.a(a * edge(b, x)));
        }
    }
}

/// A tall brass lamp with its wicks burning.
fn lamp(g: &Gfx, x: f32, base: f32, t: f32, seed: f32) {
    let (brass, deep) = (hex(0xE9B544), hex(0xA9741F));
    let top = base - 27.0;
    halo(g, x, top - 5.0, 17.0, hex(0xFF9A2E).a(0.5));
    g.fill_poly(&[(x - 7.0, base), (x + 7.0, base), (x + 3.0, base - 4.0), (x - 3.0, base - 4.0)], deep);
    g.line(&[(x, base - 3.0), (x, top - 12.0)], 2.2, brass);
    for (dy, w) in [(9.0, 3.0), (16.0, 2.6)] {
        g.line(&[(x - w * 0.5, base - dy), (x + w * 0.5, base - dy)], 2.6, brass);
    }
    let bowl: Vec<_> = (0..=10).map(|i| PI * i as f32 / 10.0).map(|a| (x + a.cos() * 8.5, top + a.sin() * 4.2)).collect();
    g.fill_poly(&bowl, brass);
    g.fill_poly(&[(x - 2.2, top - 11.0), (x + 2.2, top - 11.0), (x, top - 17.0)], brass);
    for (i, u) in [-7.6f32, 0.0, 7.6].into_iter().enumerate() {
        let f = 1.0 + 0.16 * (t * 9.0 + seed + i as f32 * 2.1).sin() + 0.08 * (t * 17.0 + seed).sin();
        let (fx, sway) = (x + u, (t * 3.1 + seed + i as f32).sin() * 0.8);
        g.fill_poly(&[(fx - 1.9, top - 1.8), (fx + sway, top - 1.0 - 8.0 * f), (fx + 1.9, top - 1.8), (fx, top + 0.4)], hex(0xFF9A2E));
        g.fill_poly(&[(fx - 0.9, top - 1.6), (fx + sway * 0.6, top - 5.0 * f), (fx + 0.9, top - 1.6)], hex(0xFFF3C4));
    }
}

/// Vishu: the first sight of the year. A bowl of plenty between two lamps, under golden shower blossom.
pub fn vishu(g: &Gfx, b: R, t: f32) {
    let base = b.y + b.h - 9.0;
    let x = b.cx();
    let (yellow, light, leaf) = (hex(0xFFD21F), hex(0xFFEB7A), hex(0x4CA83A));
    halo(g, x, base - 20.0, 40.0, hex(0xFFC23D).a(0.20));
    // Blossom hanging from the top.
    let bunches = ((b.w / 15.0) as i32).clamp(4, 14);
    for i in 0..bunches {
        let q = (i as f32 + 0.5) / bunches as f32;
        let bx = b.x + b.w * q;
        // Shorter in the middle, where the mirror stands.
        let long = 5 - (1.0 - smooth(0.10, 0.34, (q - 0.5).abs()) * 1.0).round() as i32 * 2 + (i % 2);
        let long = if (q - 0.5).abs() < 0.36 { long } else { 3 };
        let sway = (t * 1.2 + i as f32 * 0.9).sin();
        g.line(&[(bx, b.y), (bx + sway * 0.24 * long as f32, b.y + 2.0 + 3.4 * long as f32)], 0.9, leaf);
        for k in 0..long {
            let (y, dx) = (b.y + 3.4 + 3.4 * k as f32, sway * 0.24 * k as f32);
            let w = 3.1 * (1.0 - 0.6 * k as f32 / long as f32);
            g.circle(bx + dx - w * 0.75, y, 2.1 - 0.16 * k as f32, yellow);
            g.circle(bx + dx + w * 0.75, y + 1.2, 2.1 - 0.16 * k as f32, if k % 2 == 0 { light } else { yellow });
        }
    }
    let far = (b.w * 0.5 - 15.0).min(47.0);
    lamp(g, x - far, base, t, 0.0);
    lamp(g, x + far, base, t, 1.7);

    // The mirror with its long handle, and the light that runs over it.
    let my = base - 30.0;
    g.line(&[(x, my + 7.0), (x, base - 12.0)], 2.6, hex(0xC98F2C));
    g.circle(x, my, 9.0, hex(0xE9B544));
    g.circle(x, my, 6.9, hex(0xBFD9EA));
    let run = (t * 0.45).fract() * 3.0 - 1.0;
    if run.abs() < 0.9 {
        let (u, h) = (run * 6.4, 6.4 * (1.0 - run * run).sqrt());
        g.line(&[(x + u + 0.25 * h, my - h * 0.85), (x + u - 0.25 * h, my + h * 0.85)], 2.0, hex(0xFFFFFF).a(0.85));
    }
    // What the year shall bring: rice, a golden cucumber, a coconut, mangoes, flowers.
    oval(g, (x, base - 11.5), (19.0, 4.6), 0.0, 0.0, hex(0xF7F3E4));
    oval(g, (x - 5.5, base - 15.0), (9.5, 4.3), -0.22, 0.0, hex(0xFFB81F));
    g.line(&[(x - 12.0, base - 14.4), (x - 5.5, base - 16.6), (x + 1.0, base - 17.0)], 1.0, hex(0xFFE28A));
    g.circle(x + 9.5, base - 14.8, 5.4, hex(0x7B4A26));
    oval(g, (x + 9.9, base - 16.6), (4.3, 2.4), 0.1, 0.0, hex(0xFDFDF6));
    oval(g, (x + 2.2, base - 12.6), (3.4, 2.7), 0.5, 0.0, hex(0x7CBF3A));
    oval(g, (x - 14.5, base - 12.6), (2.9, 2.4), -0.4, 0.0, hex(0xF0662B));
    // The wide bronze bowl with its two rings.
    let bowl: Vec<_> = (0..=20).map(|i| PI * i as f32 / 20.0).map(|a| (x + a.cos().signum() * a.cos().abs().powf(0.6) * 21.0, base - 11.0 + a.sin().max(0.0).powf(0.8) * 11.0)).collect();
    g.fill_poly(&bowl, hex(0xB9782A));
    g.line(&[(x - 23.0, base - 11.0), (x + 23.0, base - 11.0)], 2.8, hex(0xEDBE55));
    g.line(&[(x - 14.0, base - 5.4), (x + 14.0, base - 5.4)], 1.0, hex(0xEDBE55).a(0.7));
    for m in [-1.0, 1.0] {
        g.ring(x + m * 23.0, base - 7.6, 2.8, 1.3, hex(0xEDBE55));
    }
    for i in 0..5 {
        let u = -16.0 + 8.0 * i as f32;
        g.circle(x + u, base - 11.8, 1.9, if i % 2 == 0 { yellow } else { light });
    }
    // Petals come down.
    for i in 0..8 {
        let q = t * (0.13 + 0.06 * rnd(i, 1)) + spread(i);
        let (f, n) = (q.fract(), q as i32);
        let (px, py) = (b.x + b.w * rnd(i, n) + (t * 1.5 + i as f32).sin() * 3.0, b.y + 10.0 + f * (b.h - 16.0));
        oval(g, (px, py), (2.2, 1.3), t * 2.0 + i as f32, 0.0, yellow.a(edge(b, px) * hill(f, 0.0, 0.1, 0.88, 1.0)));
    }
    g.line(&[(b.x + 4.0, base), (b.x + b.w - 4.0, base)], 1.0, FG.a(0.18));
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_long_duel_fits_the_clock() {
        // Scenes run on a clock of two hours; another length would jump at its end.
        assert_eq!(7200.0 % super::ROUND, 0.0);
        assert!(super::ROUND >= 120.0);
    }
}
