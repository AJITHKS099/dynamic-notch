//! Paper: how each sheet is folded, where it goes, and who else flies.
#![allow(non_snake_case, unused_mut, unused_assignments)]

use super::*;
use std::f32::consts::{PI, TAU};

const MOONLIT: [V4; 9] = [v4(0.0, -0.05, 0.1, 0.45), v4(3.8, -0.08, 0.02, 0.85), v4(8.5, -0.05, 0.0, 0.95), v4(12.0, 0.0, 0.0, 0.15), v4(15.0, 0.0, 0.0, 0.0), v4(25.0, 0.0, 0.0, 0.0), v4(29.5, 0.0, 0.05, 0.7), v4(34.0, 0.0, 0.02, 0.0), v4(41.0, 0.0, 0.0, 0.0)];

/// When each part begins: the crane, the boat, the fox, the flock.
const FROM: [f32; 5] = [0.0, 37.0, 72.0, 110.0, 150.0];
/// Three corners of a face, and which side of the paper it shows: 0 the front, 1 the back, 2 the front in shade.
type Face = [usize; 4];
// The corners of the sheet and what becomes of them. 0 middle, 1-4 the tips (neck, near wing, tail, far wing),
// 5-8 the middles of its edges, 9-10 the foot of the neck, 11-12 of the tail, 13 the beak, 14 and 15 the hollow
// before and behind the back, 16 the throat.
#[rustfmt::skip]
const CRANE: [Face; 21] = [
    [0, 5, 2, 0], [0, 2, 6, 0], [0, 8, 4, 0], [0, 4, 7, 0], // wings
    [0, 9, 5, 0], [0, 10, 8, 0], [0, 11, 6, 0], [0, 12, 7, 0], [0, 14, 9, 0], [0, 14, 10, 0], [0, 15, 11, 0], [0, 15, 12, 0], // body
    [14, 1, 9, 0], [14, 1, 10, 0], [5, 9, 1, 0], [8, 10, 1, 0], // neck
    [15, 3, 11, 0], [15, 3, 12, 0], [6, 11, 3, 0], [7, 12, 3, 0], [16, 1, 13, 0], // tail and head
];
#[rustfmt::skip]
const HULL: [Face; 21] = [[0, 5, 6, 0], [0, 9, 5, 0], [0, 6, 10, 0], [0, 8, 7, 0], [0, 9, 8, 0], [0, 7, 10, 0], [1, 5, 2, 0], [5, 6, 2, 0], [6, 3, 2, 0], [1, 8, 4, 0], [8, 7, 4, 0],
    [7, 3, 4, 0], [1, 9, 5, 1], [1, 9, 8, 1], [3, 10, 6, 1], [3, 10, 7, 1], [0; 4], [0; 4], [0; 4], [0; 4], [0; 4]];
#[rustfmt::skip]
const LIMBS: [Face; 21] = [[5, 14, 13, 2], [6, 15, 13, 2], [9, 8, 10, 2], [12, 3, 16, 0], [12, 16, 6, 0], [0, 6, 12, 0], [0, 13, 6, 0], [0, 5, 13, 0], [9, 5, 0, 0], [9, 11, 5, 1], [6, 4, 13, 0],
    [5, 2, 13, 0], [9, 10, 11, 0], [10, 1, 11, 1], [9, 7, 10, 0], [0; 4], [0; 4], [0; 4], [0; 4], [0; 4], [0; 4]];
#[rustfmt::skip]
const SHEET: [V3; 17] = [v3(0.0, 0.0, 0.0), v3(0.62, 0.0, 0.0), v3(0.0, 0.0, 0.62), v3(-0.62, 0.0, 0.0), v3(0.0, 0.0, -0.62), v3(0.31, 0.0, 0.31), v3(-0.31, 0.0, 0.31), v3(-0.31, 0.0, -0.31), v3(0.31, 0.0, -0.31),
    v3(0.44, 0.0, 0.17), v3(0.44, 0.0, -0.17), v3(-0.44, 0.0, 0.17), v3(-0.44, 0.0, -0.17), v3(0.62, 0.0, 0.0), v3(0.33, 0.0, 0.0), v3(-0.33, 0.0, 0.0), v3(0.55, 0.0, 0.0)];
#[rustfmt::skip]
const BOAT: [V3; 17] = [v3(0.0, 0.42, 0.0), v3(0.56, 0.17, 0.0), v3(0.0, -0.11, 0.10), v3(-0.56, 0.17, 0.0), v3(0.0, -0.11, -0.10), v3(0.21, 0.05, 0.13), v3(-0.21, 0.05, 0.13), v3(-0.21, 0.05, -0.13), v3(0.21, 0.05, -0.13),
    v3(0.18, 0.05, 0.0), v3(-0.18, 0.05, 0.0), v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 0.0)];
#[rustfmt::skip]
const FOX: [V3; 17] = [v3(0.0, 0.125, 0.0), v3(0.60, 0.17, 0.0), v3(0.25, -0.27, 0.06), v3(-0.68, 0.235, 0.0), v3(-0.27, -0.27, 0.06), v3(0.27, 0.00, 0.07), v3(-0.25, 0.06, 0.07), v3(0.325, 0.475, 0.055), v3(0.255, 0.445, -0.055),
    v3(0.225, 0.285, 0.0), v3(0.395, 0.305, 0.02), v3(0.345, 0.105, 0.05), v3(-0.31, 0.115, 0.0), v3(0.0, -0.035, 0.08), v3(0.15, -0.26, -0.06), v3(-0.17, -0.26, -0.06), v3(-0.53, 0.015, 0.0)];

/// What a sheet becomes, and how that moves: the crane's wings; the boat; the fox's step, head and tail.
#[derive(Clone, Copy)]
enum Kind {
    Crane(f32),
    Boat,
    Fox(f32, f32, f32),
}

/// Every corner in the sheet's own space: x forward, y up, z to the viewer. `f` 0 is the flat sheet, 1 what it becomes.
/// Gives whether it has faces of its own already.
fn fold(kind: Kind, f: f32) -> ([V3; 17], bool) {
    let mut v = SHEET;
    if let Kind::Crane(flap) = kind {
        // The wing's root moves first and its tip follows.
        let tip = V2::at(0.20 + 0.66 * flap.sin()) * 0.66;
        #[rustfmt::skip]
        let bird = [v3(0.0, 0.085, 0.0), v3(0.44, 0.385, 0.0), v3(-0.07, 0.03 + tip.y, tip.x), v3(-0.53, 0.315, 0.0), v3(-0.07, 0.03 + tip.y, -tip.x), v3(0.150, -0.030, 0.048), v3(-0.165, -0.030, 0.048), v3(-0.165, -0.030, -0.048), v3(0.150, -0.030, -0.048),
            v3(0.215, -0.050, 0.020), v3(0.215, -0.050, -0.020), v3(-0.225, -0.045, 0.018), v3(-0.225, -0.045, -0.018), v3(0.575, 0.270, 0.0), v3(0.165, 0.010, 0.0), v3(-0.175, 0.010, 0.0), v3(0.395, 0.270, 0.0)];
        for (i, a) in v.iter_mut().enumerate() {
            // First the edges go down and in, then neck and tail rise, the wings last.
            let edge = (5..=8).contains(&i);
            let from = match i {
                5..=8 => 0.0,
                2 | 4 => 0.46,
                13 | 16 => 0.62,
                _ => 0.22,
            };
            let q = ss(from, from + 0.38, f);
            *a = lerp(SHEET[i], bird[i], q);
            a.y += 0.17 * (q * PI).sin() * if edge { -1.0 } else { 1.0 } * if i == 0 { 0.3 } else { 1.0 };
        }
        return (v, false);
    }
    // The others are folded to a small packet, corners in, and opened again as what they will be.
    if f < 0.5 {
        let (a, b) = (ss(0.0, 0.55, f * 2.0), ss(0.45, 1.0, f * 2.0));
        for v in &mut v {
            let n = v.x.abs() + v.z.abs();
            let over = (n - 0.31).max(0.0);
            let inward = *v - v3(v.x, 0.0, v.z) / n.max(0.01) * (over * 2.0);
            let mut w = lerp(*v, inward, a);
            w.y += (a * PI).sin() * over * 0.9;
            *v = w * lerp(1.0, 0.52, b);
        }
        return (v, false);
    }
    let q = ss(0.5, 1.0, f);
    for (i, o) in v.iter_mut().enumerate() {
        let mut v = if let Kind::Boat = kind { BOAT[i] } else { FOX[i] };
        if let Kind::Fox(step, look, tail) = kind {
            let (g, h) = (step.sin(), step.cos());
            let about = |v: V3, c: V3, a: f32| {
                let o = v2(v.x - c.x, v.y - c.y).turn(a);
                v3(c.x + o.x, c.y + o.y, v.z)
            };
            v = match i {
                2 => v + v3(0.10 * g, 0.05 * h.max(0.0), 0.0),
                14 => v + v3(-0.10 * g, 0.05 * (-h).max(0.0), 0.0),
                4 => v + v3(-0.11 * g, 0.05 * (-h).max(0.0), 0.0),
                15 => v + v3(0.11 * g, 0.05 * h.max(0.0), 0.0),
                1 | 7..=11 => about(v, FOX[9], look),
                3 => about(v, FOX[12], tail * 1.2),
                16 => about(v, FOX[12], tail * 0.6),
                _ => v,
            };
        }
        *o = lerp(v * v3(0.30, 0.10, 0.6), v, q);
    }
    (v, true)
}

/// One folded sheet: where it is, how large, how it is turned, and its two colours.
struct Thing {
    kind: Kind,
    at: V2,
    size: f32,
    turn: V3,
    fold: f32,
    front: V3,
    back: V3,
}
/// Hands over its faces as thing number `n`: for each a corner, the two sides from it, and the colour it has in this light.
fn make(s: &mut Stage, n: usize, t: &Thing, far: bool) {
    let (corners, own) = fold(t.kind, t.fold);
    let turned = corners.map(|mut a| {
        let q = v2(a.x, a.y).turn(t.turn.z);
        (a.x, a.y) = (q.x, q.y);
        let q = v2(a.y, a.z).turn(t.turn.x);
        (a.y, a.z) = (q.x, q.y);
        let q = v2(a.x, a.z).turn(t.turn.y);
        (a.x, a.z) = (q.x, q.y);
        a
    });
    let seen = turned.map(|a| {
        let p = t.at + v2(a.x, a.y) * (t.size / (1.0 - a.z * 0.22));
        v3(p.x, p.y, a.z)
    });
    let faces = match t.kind {
        Kind::Boat if own => &HULL,
        Kind::Fox(..) if own => &LIMBS,
        _ => &CRANE,
    };
    let (mut lo, mut hi, k) = (v2(9.0, 9.0), v2(-9.0, -9.0), 60 + n * 63);
    for (i, f) in faces.iter().enumerate() {
        let (a, ab, ad) = (seen[f[0]], seen[f[1]] - seen[f[0]], seen[f[2]] - seen[f[0]]);
        if (ab.x * ad.y - ab.y * ad.x).abs() < 1e-6 {
            s.put(k + i * 3, (99.0, 0.0, 0.0, 1.0));
            s.put(k + i * 3 + 1, (0.0, 0.0, 0.0, 1.0));
            continue;
        }
        for p in f[..3].iter().map(|c| seen[*c]) {
            (lo, hi) = (min(lo, v2(p.x, p.y)), max(hi, v2(p.x, p.y)));
        }
        let (b, d) = (turned[f[1]] - turned[f[0]], turned[f[2]] - turned[f[0]]);
        let n = (cross(b, d) + V3::splat(1e-6)).unit();
        let (b0, d0) = (SHEET[f[1]] - SHEET[f[0]], SHEET[f[2]] - SHEET[f[0]]);
        // Which side of the sheet is it? The upper one is coloured, the lower one pale.
        let upper = n.z * (b0.z * d0.x - b0.x * d0.z + 1e-6) > 0.0;
        let n = if n.z < 0.0 { -n } else { n };
        let paper = match f[3] {
            _ if !own => if (i < 4 || t.fold < 0.5) && !upper { t.back } else { t.front },
            0 => t.front,
            1 => t.back,
            _ => t.front * 0.45,
        };
        let light = v3(0.13, 0.12, 0.22) + v3(1.05, 0.84, 0.66) * sat(n.dot(v3(0.35, 0.80, 0.40).unit())) + v3(0.9, 0.34, 0.18) * (0.42 * sat(n.dot(v3(0.7, -0.5, 0.4).unit())));
        let c = if far { lerp(paper * light, v3(0.50, 0.17, 0.14), 0.16) } else { paper * light };
        s.put(k + i * 3, (a, ab.x));
        s.put(k + i * 3 + 1, (ab.y, ab.z, ad.x, ad.y));
        s.put(k + i * 3 + 2, (c, ad.z));
    }
    s.put(4 + n, ((lo + hi) / 2.0, (hi - lo) / 2.0 + v2(0.02, 0.02)));
}

/// The top of the paper sheet of water number `i`.
fn wave(x: f32, i: f32, storm: f32) -> f32 {
    let u = x * (4.6 - 0.5 * i) + i * 2.1;
    let s = 1.0 - (u * 0.5 + 0.3 * (u * 0.5).sin()).sin().abs();
    -0.16 - 0.085 * i + (0.035 + 0.045 * storm) * (s * 2.0 - 1.0) + 0.010 * (x * 13.0 + i).sin()
}

pub fn cast(s: &mut Stage) {
    let (time, t0, wide) = (s.t, s.t % 150.0, s.wide());
    let act = FROM[1..4].iter().filter(|f| t0 >= **f).count();
    let (t, fly) = (t0 - FROM[act], t0 * 0.085);
    // A page is turned between the parts.
    let dark = FROM[1..4].iter().map(|f| ss(0.05, 0.9, (t0 - f).abs())).fold(ss(0.0, 0.6, t0), f32::min) * (1.0 - ss(149.3, 150.0, t0));
    s.put(0, (act as f32, t, fly, dark));
    let (mut storm, mut flash, mut cold, mut way, mut things) = (0.0, 0.0, 0.0, 0.0, 1);
    s.put(3, (0.0, 0.0, 1.0, 0.0));
    // How far folded; then where, how large, which way. Every sheet comes down from above and turns while it is folded.
    let f = ss(3.2, 9.2, t);
    let open = 1.0 - f;
    let down = |to: f32| lerp(0.62, to, ss(0.0, 3.4, t));
    let sway = 0.050 * (t * 1.9).sin();
    let tilt = |x: f32, y: f32, z: f32, loose: f32| v3(lerp(x, 1.05 + 0.20 * (t * 2.1).sin(), open), lerp(y, 0.4 + t * 0.20, open), lerp(z, 0.16 * (t * 1.7).sin(), loose));
    let flap = if t < 9.0 { 0.55 } else { 0.55 + (t - 9.0) * 4.1 * ss(9.0, 9.8, t) };
    let gone = if wide { 1.9 } else { 1.0 };
    let it = match act {
        0 => {
            // Two that fly already, farther off.
            let others = [(v2(-0.66 + 0.10 * (t0 * 0.31).sin(), 0.225 + 0.035 * (t0 * 0.527 + 1.0).sin()), 0.36, 0.31, 4.5, v3(0.95, 0.66, 0.28)), (v2(0.58 + 0.10 * (t0 * 0.24 + 2.0).sin(), 0.285 + 0.035 * (t0 * 0.408 + 4.4).sin()), 0.29, 0.24, 5.2, v3(0.14, 0.36, 0.62))];
            for (b, (at, size, slow, beat, front)) in others.into_iter().enumerate() {
                let u = t0 * slow + b as f32 * 2.0;
                let at = if wide { at * v2(if b == 0 { 2.3 } else { 2.9 }, 1.0) } else { at };
                let turn = v3(0.24 + 0.06 * u.sin(), 0.42 + 0.15 * (u * 0.9).sin(), 0.08 * (u * 1.7).cos());
                make(s, b + 1, &Thing { kind: Kind::Crane(t0 * beat + b as f32), at, size, turn, fold: 1.0, front, back: v3(0.95, 0.90, 0.84) }, true);
            }
            things = 3;
            let leave = sq(sat((t - 29.5) / 6.0));
            let at = v2(lerp(-0.15, -0.03, ss(0.0, 10.0, t)) + 0.05 * (t0 * 0.4).sin() * f + 1.9 * gone * leave, down(-0.060) + sway * open + f * 0.030 * (t0 * 1.05).sin() + 0.65 * leave);
            let turn = tilt(0.24, 0.40 + 0.26 * (t0 * 0.33).sin(), 0.06 * (t0 * 1.05).cos() + 0.30 * ss(29.0, 31.0, t), open);
            Thing { kind: Kind::Crane(flap), at, size: lerp(0.60, 0.84, f), turn, fold: f, front: v3(0.95, 0.105, 0.055), back: v3(0.96, 0.92, 0.88) }
        }
        1 => {
            storm = ss(14.0, 18.0, t) * (1.0 - ss(25.5, 29.0, t));
            let b = t / 2.7;
            flash = if h11(b.floor() + 4.0) >= 0.45 { storm * (-frac(b) * 2.7 * 5.0).exp() } else { 0.0 };
            way = (t - 8.0).max(0.0) * 0.16;
            let x = lerp(-0.10, 0.05, f) + 0.10 * (t * 0.4).sin() * f + 1.7 * gone * sq(sat((t - 30.0) / 5.0));
            let ride = ss(6.6, 8.4, t);
            let top = |d: f32| wave(x + d + way * 1.15, 1.0, storm);
            let at = v2(x, lerp(down(0.10) + sway * (1.0 - ride), top(0.0) + 0.070, ride));
            let turn = tilt(0.20, 0.36 + 0.12 * (t * 0.5).sin(), ((top(0.12) - top(-0.12)) / 0.24).atan() * 0.85, 1.0 - ride);
            Thing { kind: Kind::Boat, at, size: lerp(0.60, 0.66, f), turn, fold: f, front: v3(0.82, 0.84, 0.86), back: v3(0.20, 0.38, 0.66) }
        }
        2 => {
            cold = ss(19.0, 25.0, t);
            let go = ss(10.0, 11.5, t) * (1.0 - ss(17.0, 18.2, t)) + ss(25.5, 26.8, t);
            way = ((t - 10.7).max(0.0) - (t - 17.6).max(0.0) + (t - 26.1).max(0.0) * 1.5) * 0.36;
            let leap = sat((t - 21.3) / 0.9) * PI;
            let hop = 0.17 * leap.sin();
            let run = way * 27.0;
            let x = -0.06 + 1.9 * gone * sq(sat((t - 32.2) / 4.8));
            let at = v2(x, lerp(down(0.05) + sway * open, -0.155, ss(6.8, 8.6, t)) + hop + 0.010 * run.sin().abs() * go);
            let turn = tilt(0.16, 0.34 + 0.10 * (t * 0.4).sin(), 0.04 * run.sin() * go + if hop > 0.001 { 0.5 * leap.cos() } else { 0.0 }, open);
            let look = -0.55 * during(t, 18.6, 20.6, 0.4) + 0.28 * during(t, 9.0, 10.3, 0.2) - 0.22 * during(t, 23.0, 25.2, 0.3) + 0.05 * (t * 2.1).sin();
            s.put(2, (x, 0.45 * ss(7.0, 8.6, t) * (1.0 - hop * 3.0), 0.0, 0.0));
            // Leaves, then snow.
            let (many, room) = if wide { (54, 6.2) } else { (22, 2.5) };
            let mut falls = vec![];
            for i in 0..many {
                let n = i as f32;
                let q = t * (0.12 + 0.07 * h11(n + 2.0)) + h11(n * 1.9);
                let (l, id) = (frac(q), q.floor() * 22.0 + n);
                let (o, a) = (v2((h11(id) - 0.5) * room + 0.08 * (l * 15.0 + id).sin() - 0.25 * l, 0.55 - l), l * 15.0 + id);
                let kind = if h11(id + 5.0) <= cold { 2.0 } else if h11(id + 5.0) > 0.75 * (1.0 - cold) { continue } else { on(h11(id + 7.0) < 0.5) };
                falls.push((o, 0.03, (o, a % TAU, kind).into()));
            }
            s.sort(8, 130, 126, &falls);
            Thing { kind: Kind::Fox(run, look, 0.22 * (t * 2.6).sin() + 0.175 * go * (run + 1.0).sin()), at, size: 0.60, turn, fold: f, front: v3(0.95, 0.33, 0.045), back: v3(0.94, 0.90, 0.85) }
        }
        _ => {
            // Night, and the golden one before all the others.
            let a = (t - 14.0) * 0.42 + 2.6;
            let mut cam = shot(&MOONLIT, t);
            cam.follow(v2(0.50 * a.cos(), 0.05 + 0.16 * a.sin()), 0.95, during(t, 15.5, 25.0, 2.5));
            let (c, near, _) = cam.held(time);
            s.put(3, (c, near, 0.0));
            let lead = ss(12.0, 15.0, t);
            let at = lerp(v2(lerp(-0.15, -0.05, ss(0.0, 10.0, t)), down(-0.02) + sway * open), v2(0.62 * a.cos(), 0.05 + 0.20 * a.sin()), lead) + v2(1.7 * gone, 0.5) * ss(33.0, 38.0, t);
            let turn = tilt(0.24, lerp(0.40, if a.sin() < 0.0 { 0.42 } else { 2.72 }, lead), 0.05 * t.cos(), open);
            // The flock comes from everywhere, joins the ring, and goes out with it.
            for g in 0..15 {
                let n = g as f32;
                let (ph, r) = (a - 0.34 - 0.36 * n, 0.55 + 0.13 * ((g % 3) as f32 - 1.0));
                let joined = ss(15.0 + 0.55 * n, 19.0 + 0.55 * n, t);
                let right = h11(n) > 0.5;
                let home = v2(if right { 1.5 } else { -1.5 } * gone, 0.5 * h11(n + 9.0) - 0.1);
                let ring = v2(r * ph.cos(), 0.05 + r * 0.33 * ph.sin() + 0.012 * (t * 2.0 + n).sin());
                let o = lerp(home, ring, joined) + v2(1.9 * gone, 0.55) * ss(32.5 + 0.25 * n, 38.0 + 0.2 * n, t);
                let forward = if joined >= 0.5 { ph.sin() < 0.0 } else { !right } || t > 33.0 + 0.25 * n;
                s.put(8 + g, (o, (0.165 - 0.050 * ph.sin()) * if forward { 1.0 } else { -1.0 }, 0.25 + 0.95 * (t * (4.6 + 0.5 * h11(n)) + n * 2.0).sin()));
                s.put(23 + g, (if ph.sin() > 0.0 { 0.55 } else { 0.95 }, 0.0, 0.0, 0.0));
            }
            // Lanterns of paper rise from behind the hills.
            for l in 0..18 {
                let n = l as f32;
                let (up, z) = (t - 17.5 - 1.15 * n * if wide { 0.5 } else { 1.0 }, 0.030 + 0.022 * h11(n * 3.1));
                let x = lerp(-0.95, 0.95, frac(n * 0.618 + 0.2)) * if wide { 3.0 } else { 1.0 } + 0.035 * (t * 0.7 + n).sin();
                let there = up >= 0.0 && (wide || l < 9);
                s.put(38 + l, (if there { x } else { 99.0 }, -0.44 + 0.052 * up * (0.7 + z * 12.0), z, 0.0));
            }
            Thing { kind: Kind::Crane(flap), at, size: lerp(lerp(0.60, 0.84, f), 0.44 - 0.10 * a.sin(), lead), turn, fold: f, front: v3(1.0, 0.66, 0.16), back: v3(1.0, 0.90, 0.66) }
        }
    };
    make(s, 0, &it, false);
    s.put(1, (storm, flash, way, cold));
    s.put(7, (things as f32, 0.0, 0.0, 0.0));
}
