//! Figures that run, fight and fall: how a body is held, what lies between two poses, and the joints that follow from them.

use super::*;
use std::f32::consts::TAU;

/// How a body is held. Everything is in body heights, and forward is +x.
#[derive(Clone, Copy)]
pub struct Pose {
    /// How high the hip is above the ground.
    pub hip: f32,
    /// How far the back leans forward and the head nods, as angles.
    pub lean: f32,
    pub nod: f32,
    /// Hands as seen from the shoulder, and feet as seen from the hip; the near one first.
    pub hands: [V2; 2],
    pub feet: [V2; 2],
}
pub const fn pose(hip: f32, lean: f32, nod: f32, h: [f32; 4], f: [f32; 4]) -> Pose {
    Pose { hip, lean, nod, hands: [v2(h[0], h[1]), v2(h[2], h[3])], feet: [v2(f[0], f[1]), v2(f[2], f[3])] }
}
impl Pose {
    pub fn mix(self, o: Pose, k: f32) -> Pose {
        let both = |a: [V2; 2], b: [V2; 2]| [lerp(a[0], b[0], k), lerp(a[1], b[1], k)];
        Pose { hip: lerp(self.hip, o.hip, k), lean: lerp(self.lean, o.lean, k), nod: lerp(self.nod, o.nod, k), hands: both(self.hands, o.hands), feet: both(self.feet, o.feet) }
    }
}

/// Something a body does: a pose for every moment.
pub type Act = fn(f32) -> Pose;
macro_rules! acts {
    ($($(#[$d:meta])* $n:ident $t:ident $e:expr;)*) => { $($(#[$d])* #[allow(dead_code, unused_variables)] pub fn $n($t: f32) -> Pose { $e })* };
}
/// Breathing, as a small lift.
fn air(t: f32) -> f32 {
    0.006 * (t * 2.1).sin()
}
acts! {
    stand t pose(0.435 + air(t), 0.02, 0.0, [0.03, -0.285 + air(t), -0.02, -0.285], [0.07, -0.435, -0.06, -0.435]);
    /// Arms folded, waiting.
    folded t pose(0.435 + air(t), -0.04, 0.0, [0.10, -0.10, 0.13, -0.08], [0.07, -0.435, -0.07, -0.435]);
    hips t pose(0.435 + air(t), -0.05, -0.05, [-0.04, -0.20, 0.06, -0.20], [0.10, -0.435, -0.08, -0.435]);
    guard t pose(0.395 + 0.8 * air(t * 2.0), 0.16, 0.02, [0.19, 0.03 + air(t * 3.0), 0.12, 0.07], [0.19, -0.395, -0.15, -0.395]);
    walk t { let a = t * 6.4; pose(0.425 + 0.012 * (a * 2.0).cos(), 0.05, 0.0, [-0.13 * a.sin(), -0.26, 0.13 * a.sin(), -0.26], [0.15 * a.sin(), -0.425 + 0.05 * a.cos().max(0.0), -0.15 * a.sin(), -0.425 + 0.05 * (-a.cos()).max(0.0)]) };
    run t { let a = t * 13.0; pose(0.40 + 0.025 * (a * 2.0).cos(), 0.34, -0.15, [-0.19 * a.sin(), -0.10 + 0.05 * a.sin(), 0.19 * a.sin(), -0.10 - 0.05 * a.sin()], [0.25 * a.sin(), -0.36 + 0.16 * a.cos().max(0.0), -0.25 * a.sin(), -0.36 + 0.16 * (-a.cos()).max(0.0)]) };
    /// Low and fast, arms trailing behind.
    dash t { let a = t * 17.0; pose(0.37, 0.95, -0.7, [-0.27, 0.02, -0.25, 0.08], [0.25 * a.sin(), -0.33 + 0.14 * a.cos().max(0.0), -0.25 * a.sin(), -0.33 + 0.14 * (-a.cos()).max(0.0)]) };
    punch t pose(0.385, 0.34, -0.1, [0.30, 0.03, 0.06, -0.03], [0.22, -0.385, -0.22, -0.385]);
    straight t pose(0.385, 0.40, -0.15, [0.05, -0.04, 0.31, 0.05], [0.20, -0.385, -0.24, -0.385]);
    uppercut t pose(0.445, -0.05, -0.2, [0.16, 0.25, 0.04, -0.10], [0.14, -0.40, -0.17, -0.445]);
    windup t pose(0.37, 0.05, 0.0, [-0.20, -0.02, 0.18, 0.02], [0.17, -0.37, -0.20, -0.37]);
    /// Fists too fast to count.
    flurry t { let a = (t * 31.0).sin(); pose(0.385, 0.30, -0.1, [0.19 + 0.11 * a, 0.02 + 0.05 * (t * 23.0).sin(), 0.19 - 0.11 * a, 0.04 + 0.05 * (t * 19.0).cos()], [0.21, -0.385, -0.20, -0.385]) };
    kick t pose(0.43, -0.34, 0.2, [-0.10, -0.05, 0.12, 0.02], [0.41, 0.06, -0.06, -0.43]);
    knee t pose(0.45, -0.12, 0.1, [0.05, 0.10, 0.12, 0.05], [0.20, -0.14, -0.05, -0.45]);
    low_kick t pose(0.27, -0.25, 0.1, [-0.16, -0.16, 0.10, 0.02], [0.40, -0.21, -0.10, -0.26]);
    axe t pose(0.44, -0.10, 0.1, [-0.14, 0.02, 0.10, -0.08], [0.27, 0.27, -0.05, -0.44]);
    block t pose(0.38, -0.08, 0.16, [0.12, 0.10, 0.10, 0.13], [0.18, -0.38, -0.18, -0.38]);
    /// Struck: the head flies back, the arms come after.
    struck t pose(0.40, -0.42, -0.45, [0.20, 0.06, 0.16, 0.14], [0.17, -0.38, -0.12, -0.40]);
    doubled t pose(0.37, 0.72, 0.4, [0.13, -0.15, 0.10, -0.17], [0.07, -0.37, -0.14, -0.37]);
    stagger t pose(0.395 + 0.01 * (t * 5.0).sin(), 0.10 + 0.14 * (t * 2.6).sin(), 0.25, [0.06 + 0.04 * (t * 3.0).sin(), -0.25, -0.08, -0.24], [0.14, -0.395, -0.12, -0.395]);
    /// Thrown through the air.
    flung t pose(0.30, -1.15, -0.4, [0.17, 0.22, 0.05, 0.28], [0.30, 0.10, 0.34, -0.06]);
    lie t pose(0.055, -1.52, -0.05, [-0.06, 0.22, 0.02, -0.20], [0.40, 0.0, 0.42, 0.03]);
    sitting t pose(0.155 + air(t), 0.06, 0.05, [0.16, -0.13, 0.12, -0.12], [0.24, -0.14, 0.18, -0.15]);
    kneel t pose(0.25 + air(t), 0.28, 0.25, [0.14, -0.22, 0.05, -0.26], [0.18, -0.25, -0.20, -0.235]);
    crouch t pose(0.27, 0.62, -0.3, [-0.10, -0.16, 0.12, -0.15], [0.16, -0.27, -0.12, -0.27]);
    jump t pose(0.43, 0.10, -0.2, [0.05, 0.26, -0.10, 0.20], [0.13, -0.27, -0.06, -0.40]);
    tuck t pose(0.36, 0.55, 0.3, [0.13, -0.17, 0.11, -0.16], [0.13, -0.14, 0.09, -0.16]);
    /// Flat through the air, a fist ahead.
    fly t pose(0.40, 1.30, -1.0, [0.04, 0.30, -0.06, -0.26], [-0.40, -0.06, -0.38, -0.13]);
    hover t pose(0.43 + 0.9 * air(t), 0.0, 0.0, [0.10, -0.25, -0.10, -0.24], [0.04, -0.40, -0.05, -0.34]);
    /// Gathering strength: fists at the sides, back bent.
    gather t pose(0.375, 0.10 + 0.03 * (t * 27.0).sin(), -0.35, [0.05, -0.16, 0.10, -0.15], [0.20, -0.375, -0.18, -0.375]);
    /// Both hands cupped at the hip, then thrust forward.
    cup t pose(0.37, 0.14, -0.1, [-0.12, -0.17, -0.08, -0.14], [0.20, -0.37, -0.20, -0.37]);
    push t pose(0.375, 0.24, -0.15, [0.28, 0.03, 0.27, 0.07], [0.22, -0.375, -0.23, -0.375]);
    palm t pose(0.43, 0.02, 0.0, [0.29, 0.05, -0.02, -0.28], [0.08, -0.43, -0.08, -0.43]);
    point t pose(0.43 + air(t), -0.03, -0.1, [0.20, 0.22, -0.03, -0.28], [0.08, -0.43, -0.08, -0.43]);
    raise t pose(0.44, -0.08, -0.35, [0.06, 0.29, -0.07, 0.29], [0.09, -0.44, -0.09, -0.44]);
    cheer t { let a = (t * 7.0).sin(); pose(0.44 + 0.02 * a.abs(), -0.06, -0.3, [0.11, 0.26 + 0.03 * a, -0.10, 0.26 - 0.03 * a], [0.08, -0.43, -0.08, -0.43]) };
    shrug t pose(0.435, -0.03, 0.12, [0.15, -0.12, -0.13, -0.12], [0.07, -0.435, -0.07, -0.435]);
    scratch t pose(0.435 + air(t), 0.0, 0.1, [0.05 + 0.012 * (t * 15.0).sin(), 0.15, -0.02, -0.28], [0.07, -0.435, -0.06, -0.435]);
    yawn t pose(0.435 + air(t), -0.10, -0.35, [0.10, 0.10, -0.03, -0.28], [0.07, -0.435, -0.06, -0.435]);
    bow t pose(0.43, 0.75, 0.4, [0.08, -0.28, 0.05, -0.28], [0.05, -0.43, -0.05, -0.43]);
    fist_bump t pose(0.43 + air(t), 0.10, 0.0, [0.26, 0.0, -0.03, -0.27], [0.10, -0.43, -0.08, -0.43]);
    wave t pose(0.435 + air(t), 0.0, -0.05, [0.12 + 0.05 * (t * 9.0).sin(), 0.24, -0.02, -0.28], [0.07, -0.435, -0.06, -0.435]);
}

/// A figure's part, key by key: from when on, what it does, where its feet stand, how high above the ground, which way it
/// looks (1 or -1, or how far it has turned), and how many seconds the change takes.
pub type Key = (f32, Act, f32, f32, f32, f32);

/// A body at a moment.
#[derive(Clone, Copy)]
pub struct Body {
    pub pose: Pose,
    pub at: V2,
    /// Which way it looks, from -1 to 1.
    pub face: f32,
    pub size: f32,
    /// It tumbles round its hip by this angle.
    pub spin: f32,
}
pub fn play(keys: &[Key], t: f32, size: f32) -> Body {
    let i = keys.iter().rposition(|k| t >= k.0).unwrap_or(0);
    let (b, a) = (&keys[i], &keys[i.saturating_sub(1)]);
    let k = if b.5 > 0.0 { ss(0.0, b.5, t - b.0) } else { 1.0 };
    Body { pose: a.1(t).mix(b.1(t), k), at: lerp(v2(a.2, a.3), v2(b.2, b.3), k), face: lerp(a.4, b.4, k), size, spin: 0.0 }
}

/// Where the joints are, in the picture.
pub struct Joints {
    pub hip: V2,
    pub neck: V2,
    pub head: V2,
    pub shoulders: [V2; 2],
    pub elbows: [V2; 2],
    pub hands: [V2; 2],
    pub hips: [V2; 2],
    pub knees: [V2; 2],
    pub feet: [V2; 2],
    pub toes: [V2; 2],
    tilt: f32,
}
/// The joint between two bones of these lengths, bent to one side; `to` comes as near as they reach.
fn bend(from: V2, to: &mut V2, a: f32, b: f32, side: f32) -> V2 {
    let d = *to - from;
    let far = d.len().clamp(1e-4, (a + b) * 0.998);
    let way = d.unit();
    *to = from + way * far;
    let x = (a * a - b * b + far * far) / (2.0 * far);
    from + way * x + way.left() * (side * (a * a - x * x).max(0.0).sqrt())
}
impl Body {
    pub fn joints(&self) -> Joints {
        let p = &self.pose;
        let flip = if self.face < 0.0 { -1.0 } else { 1.0 };
        // Turning round, a body becomes narrow.
        let narrow = self.face.abs().max(0.25);
        let hip = v2(0.0, p.hip);
        let up = V2::at(TAU / 4.0 - p.lean);
        let neck = hip + up * 0.285;
        let head = neck + V2::at(TAU / 4.0 - p.lean * 0.55 - p.nod) * 0.118;
        let side = -up.left();
        let mut j = Joints { hip, neck, head, shoulders: [neck - up * 0.040 - side * 0.045, neck - up * 0.036 + side * 0.055], elbows: [hip; 2], hands: [hip; 2], hips: [hip - side * 0.030, hip + side * 0.032], knees: [hip; 2], feet: [hip; 2], toes: [hip; 2], tilt: p.lean * 0.55 + p.nod };
        for i in 0..2 {
            j.hands[i] = j.shoulders[i] + p.hands[i];
            j.elbows[i] = bend(j.shoulders[i], &mut j.hands[i], 0.150, 0.150, -1.0);
            j.feet[i] = j.hips[i] + p.feet[i];
            j.knees[i] = bend(j.hips[i], &mut j.feet[i], 0.215, 0.215, 1.0);
            let shin = (j.feet[i] - j.knees[i]).unit();
            // Flat on the ground; in the air the toes hang.
            let flat = ss(0.05, 0.0, (j.feet[i].y + self.at.y / self.size).abs().min((j.feet[i].y).abs()));
            j.toes[i] = j.feet[i] + lerp((shin.left() * 0.8 + shin * 0.45).unit(), v2(1.0, 0.0), flat) * 0.065;
        }
        let (s, c) = self.spin.sin_cos();
        let put = |v: V2| {
            let d = v - hip;
            let v = hip + v2(d.x * c + d.y * s, d.y * c - d.x * s);
            self.at + v2(v.x * flip * narrow, v.y) * self.size
        };
        for v in [&mut j.hip, &mut j.neck, &mut j.head] {
            *v = put(*v);
        }
        for v in [&mut j.shoulders, &mut j.elbows, &mut j.hands, &mut j.hips, &mut j.knees, &mut j.feet, &mut j.toes] {
            *v = v.map(put);
        }
        j.tilt = (j.tilt + self.spin) * flip;
        j
    }
    /// Hands the figure over, in eleven numbers from `k` on. `seen` is how solid it is, `more` is the film's own.
    pub fn put(&self, s: &mut Stage, k: usize, seen: f32, more: f32) -> Joints {
        let j = self.joints();
        let all = [j.hip, j.head, j.elbows[0], j.elbows[1], j.hands[0], j.hands[1], j.knees[0], j.knees[1], j.toes[0], j.toes[1], j.feet[0], j.feet[1]];
        let edge = V2::splat(0.16 * self.size);
        let (lo, hi) = all.iter().fold((all[0], all[0]), |(l, h), v| (min(l, *v), max(h, *v)));
        s.put(k, (lo - edge, hi + edge));
        s.put(k + 1, (j.hip, j.neck));
        s.put(k + 2, (j.head, if self.face < 0.0 { -1.0 } else { 1.0 }, self.size));
        s.put(k + 3, (V2::at(j.tilt), seen, more));
        s.put(k + 4, (j.shoulders[0], j.elbows[0]));
        s.put(k + 5, (j.hands[0], j.shoulders[1]));
        s.put(k + 6, (j.elbows[1], j.hands[1]));
        s.put(k + 7, (j.hips[0], j.knees[0]));
        s.put(k + 8, (j.feet[0], j.toes[0]));
        s.put(k + 9, (j.hips[1], j.knees[1]));
        s.put(k + 10, (j.feet[1], j.toes[1]));
        j
    }
}

/// How much the picture shakes after blows at these moments, each as strong as it says.
pub fn shake(blows: impl Iterator<Item = (f32, f32)>, t: f32) -> V2 {
    let s: f32 = blows.filter(|b| t >= b.0 && t < b.0 + 1.5).map(|b| b.1 * (-(t - b.0) * 5.0).exp()).sum();
    v2((t * 71.0).sin() + (t * 43.0).sin(), (t * 83.0).cos() + (t * 37.0).sin()) * (0.5 * s)
}
