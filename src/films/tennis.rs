//! Federer against Nadal: clay, grass, a rain break, the last light of Wimbledon, and the bench they shared at the end.

use super::figures::*;
use super::*;
use std::f32::consts::PI;

const VIEW: [V4; 30] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(5.0, 0.0, 0.0, 0.10),
    v4(8.0, -0.38, -0.04, 0.85),
    v4(11.0, 0.0, 0.0, 0.05),
    v4(18.0, 0.0, 0.0, 0.0),
    v4(23.0, 0.05, -0.03, 0.12),
    v4(29.0, 0.0, 0.0, 0.0),
    v4(34.0, 0.0, 0.0, 0.05),
    v4(38.0, 0.38, -0.04, 0.75),
    v4(41.5, 0.0, 0.0, 0.05),
    v4(50.0, 0.0, 0.0, 0.10),
    v4(57.0, 0.0, 0.0, 0.0),
    v4(60.0, 0.0, -0.02, 0.10),
    v4(66.0, 0.0, -0.05, 0.30),
    v4(70.0, 0.0, 0.0, 0.0),
    v4(78.0, 0.0, 0.0, 0.08),
    v4(86.0, 0.0, 0.0, 0.0),
    v4(92.0, 0.0, -0.02, 0.12),
    v4(99.0, 0.0, 0.0, 0.0),
    v4(103.5, 0.34, -0.06, 0.60),
    v4(107.0, 0.0, 0.0, 0.05),
    v4(111.0, 0.0, -0.04, 0.50),
    v4(115.0, 0.0, 0.0, 0.30),
    v4(120.0, 0.0, 0.0, 0.0),
    v4(125.0, 0.0, 0.0, 0.10),
    v4(131.0, 0.0, 0.0, 0.0),
    v4(135.0, 0.0, -0.06, 0.70),
    v4(141.0, 0.0, -0.06, 1.05),
    v4(147.0, 0.0, -0.02, 0.20),
    v4(151.0, 0.0, 0.0, 0.0),
];
const G: f32 = -0.37;
const SIZE: f32 = 0.50;

const fn p(hip: f32, lean: f32, nod: f32, h: [f32; 4], f: [f32; 4]) -> Pose {
    Pose { hip, lean, nod, hands: [v2(h[0], h[1]), v2(h[2], h[3])], feet: [v2(f[0], f[1]), v2(f[2], f[3])] }
}
const READY: Pose = p(0.385, 0.32, -0.15, [0.17, -0.06, 0.15, -0.09], [0.15, -0.385, -0.16, -0.385]);
const TOSS: Pose = p(0.42, -0.16, -0.45, [-0.17, 0.02, 0.10, 0.28], [0.13, -0.42, -0.11, -0.42]);
const SMASH: Pose = p(0.45, 0.22, -0.25, [0.12, 0.28, 0.04, -0.16], [0.07, -0.40, -0.16, -0.34]);
const FORE_BACK: Pose = p(0.385, 0.06, 0.0, [-0.24, 0.05, 0.20, 0.03], [0.19, -0.385, -0.17, -0.385]);
const FORE_HIT: Pose = p(0.39, 0.22, -0.05, [0.28, -0.02, 0.0, 0.0], [0.21, -0.39, -0.18, -0.38]);
/// He ends it over his shoulder; the other whips the racket up behind his head.
const FORE_END: Pose = p(0.40, 0.14, -0.1, [0.06, 0.16, 0.05, -0.05], [0.19, -0.40, -0.16, -0.38]);
const WHIP_END: Pose = p(0.40, 0.04, -0.1, [-0.05, 0.28, 0.14, -0.06], [0.18, -0.40, -0.17, -0.38]);
const BACK_BACK: Pose = p(0.38, 0.24, 0.1, [-0.14, 0.03, -0.10, -0.02], [0.20, -0.38, -0.16, -0.38]);
/// One hand on the racket, the other arm thrown back: the most beautiful stroke of all.
const BACK_HIT: Pose = p(0.40, 0.06, -0.1, [0.28, 0.06, -0.26, 0.02], [0.18, -0.40, -0.19, -0.37]);
const BACK_END: Pose = p(0.41, -0.06, -0.25, [0.17, 0.25, -0.24, -0.06], [0.16, -0.41, -0.17, -0.37]);
const SLIDE: Pose = p(0.27, 0.34, -0.1, [0.29, -0.06, -0.20, 0.10], [0.34, -0.26, -0.22, -0.24]);

/// A rally: when it begins, and then every stroke: (second, who hits, where he stands, kind, how high over the net).
/// Kinds: 0 serve, 1 forehand, 2 backhand, 3 at the net, 4 slide, 5 lob, 6 smash, 7 winner.
type Stroke = (f32, usize, f32, u8, f32);
const RALLIES: [&[Stroke]; 7] = [
    // Clay.
    &[(10.6, 1, 0.66, 0, 0.16), (11.55, 0, -0.62, 2, 0.24), (12.65, 1, 0.58, 1, 0.34), (13.8, 0, -0.70, 1, 0.20), (14.85, 1, 0.70, 4, 0.36), (16.05, 0, -0.50, 1, 0.16), (16.95, 1, 0.50, 1, 0.34), (18.05, 0, -0.64, 2, 0.20), (19.1, 1, 0.64, 4, 0.40), (20.35, 0, -0.36, 1, 0.12), (21.15, 1, 0.56, 7, 0.26)],
    // Grass.
    &[(32.4, 0, -0.66, 0, 0.14), (33.25, 1, 0.62, 2, 0.20), (34.1, 0, -0.34, 3, 0.10), (34.8, 1, 0.68, 1, 0.16), (35.5, 0, -0.20, 3, 0.14), (36.2, 1, 0.60, 7, 0.30)],
    &[(42.6, 1, 0.66, 0, 0.16), (43.5, 0, -0.60, 2, 0.16), (44.5, 1, 0.56, 1, 0.30), (45.55, 0, -0.68, 1, 0.16), (46.5, 1, 0.70, 2, 0.20), (47.5, 0, -0.44, 2, 0.14), (48.4, 1, 0.48, 5, 0.58), (50.1, 0, -0.60, 6, 0.24), (50.75, 1, 0.74, 4, 0.34), (51.9, 0, -0.30, 7, 0.10)],
    // After the rain.
    &[(72.0, 0, -0.66, 0, 0.14), (72.85, 1, 0.60, 1, 0.28), (73.9, 0, -0.60, 2, 0.16), (74.85, 1, 0.66, 1, 0.30), (75.9, 0, -0.52, 1, 0.14), (76.75, 1, 0.52, 2, 0.20), (77.75, 0, -0.68, 2, 0.18), (78.8, 1, 0.34, 3, 0.10), (79.45, 0, -0.70, 7, 0.22)],
    // The last game, in the last light.
    &[(87.4, 1, 0.66, 0, 0.16), (88.3, 0, -0.62, 2, 0.18), (89.35, 1, 0.56, 1, 0.34), (90.5, 0, -0.66, 1, 0.16), (91.45, 1, 0.66, 1, 0.32), (92.55, 0, -0.46, 2, 0.16), (93.5, 1, 0.58, 1, 0.34), (94.65, 0, -0.70, 2, 0.18), (95.7, 1, 0.44, 1, 0.28), (96.7, 0, -0.56, 1, 0.14), (97.6, 1, 0.68, 4, 0.36), (98.8, 0, -0.60, 1, 0.04)],
    &[],
    &[],
];

/// Somebody between two strokes: runs to where the next ball comes, swings, and goes back.
fn playing(who: usize, t: f32, r: &[Stroke], side: f32) -> (Pose, f32, f32, f32) {
    let mine: Vec<&Stroke> = r.iter().filter(|s| s.1 == who).collect();
    let home = side * 0.60;
    let next = mine.iter().find(|s| t < s.0 + 0.42);
    let last = mine.iter().rev().find(|s| t >= s.0 + 0.42);
    let from = last.map_or(home, |s| s.2);
    let Some(s) = next else {
        let x = lerp(from, home, ss(0.0, 1.2, t - last.map_or(0.0, |s| s.0 + 0.42)));
        return (READY, x, 0.0, 0.0);
    };
    let u = t - s.0;
    let gap = last.map_or(1.4, |l| (s.0 - l.0 - 0.42).clamp(0.3, 1.6));
    // First back toward the middle, then where the ball will be.
    let go = ss(-gap, -0.14, u);
    let x = lerp(from, s.2, go) + (home - from) * 0.35 * (go * PI).sin();
    let moves = (s.2 - from).abs() > 0.05 && u < -0.34;
    let run_ = if moves { during(go, 0.02, 0.98, 0.2) } else { 0.0 };
    let (back, hit, end) = match s.3 {
        0 | 6 => (TOSS, SMASH, FORE_END),
        2 => (BACK_BACK, BACK_HIT, BACK_END),
        3 => (READY, FORE_HIT, READY),
        4 => (FORE_BACK, SLIDE, if who == 1 { WHIP_END } else { FORE_END }),
        _ => (FORE_BACK, FORE_HIT, if who == 1 { WHIP_END } else { FORE_END }),
    };
    let slow = if s.3 == 0 { 0.9 } else { 0.38 };
    let pose = READY.mix(run(t), run_ * 0.85).mix(back, ss(-slow, -slow * 0.35, u)).mix(hit, ss(-0.10, 0.0, u)).mix(end, ss(0.02, 0.20, u)).mix(READY, ss(0.24, 0.42, u));
    let lift = if matches!(s.3, 0 | 6) { 0.055 * during(u, -0.16, 0.22, 0.12) } else { 0.0 };
    // How the racket stands to the arm.
    let swing = lerp(lerp(0.5, -1.2, ss(-slow, -0.12, u)), 0.9, ss(-0.10, 0.12, u));
    (pose, x, lift, swing)
}

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 clay, 1 grass, 2 grass under covers in the rain, 3 grass at dusk, 4 the ceremony in the dark, 5 the bench.
    const SETS: [f32; 6] = [29.8, 56.6, 69.8, 85.8, 108.8, 130.4];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let place = [0.0, 1.0, 2.0, 1.0, 3.0, 4.0, 5.0][n];
    let cuts = SETS.iter().map(|c| during(t, c - 0.4, c + 0.4, 0.39)).fold(0.0, f32::max);
    let light = if n == 3 { 0.35 } else if n == 4 { lerp(0.55, 0.92, ss(85.8, 104.0, t)) } else if n >= 5 { 1.0 } else { 0.0 };
    s.put(0, (t, place, light, 1.0 - ss(0.0, 1.0, t) + ss(148.9, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let rain = ss(54.0, 57.5, t) * (1.0 - ss(67.0, 69.0, t));

    // Which rally, and the ball in it.
    let r: &[Stroke] = RALLIES.iter().rev().find(|r| r.first().is_some_and(|f| t > f.0 - 2.4)).copied().unwrap_or(&[]);
    let over = r.last().map_or(0.0, |l| l.0);
    let (pa, xa, la, wa) = playing(0, t, r, -1.0);
    let (pb, xb, lb, wb) = playing(1, t, r, 1.0);
    let mut a = Body { pose: pa, at: v2(xa, G + la), face: 1.0, size: SIZE * 1.02, spin: 0.0 };
    let mut b = Body { pose: pb, at: v2(xb, G + lb), face: -1.0, size: SIZE, spin: 0.0 };
    let (mut ra, mut rb, mut rackets) = (wa, wb, 1.0);
    let win = |t: f32, from: f32, to: f32| during(t, from, to, 0.35);
    let calm = |b: &mut Body, pose: Pose, k: f32| b.pose = b.pose.mix(pose, k);
    // The point is over: a fist, a leap, or a long look at the strings.
    let (fist, hang) = (p(0.38, 0.22, -0.2, [0.15, 0.06, 0.05, -0.16], [0.17, -0.38, -0.17, -0.38]), p(0.43, 0.14, 0.45, [0.07, -0.26, -0.04, -0.28], [0.06, -0.43, -0.07, -0.43]));
    for (from, to, winner) in [(22.2, 30.0, 1), (37.1, 41.6, 1), (52.9, 57.0, 0), (80.4, 86.0, 0)] {
        let k = win(t, from, to);
        let (w, l) = if winner == 0 { (&mut a, &mut b) } else { (&mut b, &mut a) };
        calm(w, if (t - from) < 1.7 { fist.mix(uppercut(t), 0.5 + 0.5 * (t * 9.0).sin()) } else { walk(t) }, k);
        calm(l, hang, k);
    }
    if t < 10.0 {
        // They bounce the ball, they tug at their shirts.
        calm(&mut a, walk(t).mix(hips(t), ss(3.0, 3.6, t)), 1.0 - ss(8.6, 9.4, t));
        calm(&mut b, stand(t).mix(scratch(t), ss(5.0, 5.6, t) * (1.0 - ss(7.0, 7.6, t))), 1.0 - ss(8.4, 9.2, t));
        a.at.x = lerp(-1.25, xa, ss(-1.0, 3.4, t));
        b.at.x = lerp(1.25, xb, ss(-1.0, 2.8, t));
    }
    if n == 2 {
        // Rain: both sit under one umbrella each and wait.
        (a.at, b.at) = (v2(-0.44, G + 0.085), v2(0.44, G + 0.085));
        a.pose = sitting(t);
        b.pose = sitting(t + 1.0).mix(yawn(t), 0.0);
        rackets = 0.0;
    }
    if n == 4 && t > over + 0.5 {
        // The ball is in the net. He falls on his back; then they meet at the net.
        let fall = ss(99.6, 100.4, t);
        b.pose = b.pose.mix(lie(t), fall).mix(kneel(t), ss(102.6, 103.4, t)).mix(walk(t), ss(104.0, 104.6, t));
        b.at.x = lerp(0.66, 0.10, ss(104.0, 107.2, t));
        a.pose = a.pose.mix(hang, ss(99.6, 100.4, t)).mix(walk(t), ss(103.2, 103.8, t));
        a.at.x = lerp(xa, -0.10, ss(103.4, 107.0, t));
        let hug = p(0.42, 0.10, 0.1, [0.19, 0.0, 0.18, -0.07], [0.05, -0.42, -0.08, -0.42]);
        let k = ss(106.9, 107.5, t);
        (a.pose, b.pose) = (a.pose.mix(hug, k), b.pose.mix(hug, k));
        rackets = 1.0 - ss(99.4, 99.8, t);
    }
    if n == 5 {
        (a.at, b.at) = (v2(-0.24, G), v2(0.24, G));
        (a.face, b.face) = (1.0, -1.0);
        a.pose = stand(t).mix(raise(t), ss(119.5, 120.3, t) * (1.0 - ss(126.0, 127.0, t)));
        b.pose = stand(t).mix(raise(t), ss(110.2, 111.0, t) * (1.0 - ss(117.4, 118.4, t))).mix(bow(t), 0.55 * during(t, 112.6, 115.4, 0.5)).mix(cheer(t), ss(127.0, 127.8, t));
        if t > 127.0 {
            a.pose = a.pose.mix(cheer(t + 0.3), ss(127.2, 128.0, t));
        }
        rackets = 0.0;
    }
    if n == 6 {
        // The last evening: side by side on a bench, and neither can hold back the tears.
        (a.at, b.at, a.face, b.face) = (v2(-0.13, G + 0.085), v2(0.13, G + 0.085), 1.0, -1.0);
        let sob = 0.012 * (t * 8.0).sin() * during(t, 136.0, 143.0, 1.0);
        let sit = p(0.155 + sob, 0.10, 0.30, [0.15, -0.14, 0.10, -0.16], [0.24, -0.145, 0.18, -0.15]);
        let wipe = p(0.155 + sob, 0.12, 0.34, [0.14, 0.10, 0.10, -0.16], [0.24, -0.145, 0.18, -0.15]);
        a.pose = sit.mix(wipe, during(t, 134.0, 138.0, 0.6));
        b.pose = sit.mix(wipe, during(t, 137.0, 141.0, 0.6));
        // One hand finds the other.
        let hold = ss(141.4, 142.6, t);
        a.pose.hands[1] = lerp(a.pose.hands[1], v2(0.20, -0.17), hold);
        b.pose.hands[1] = lerp(b.pose.hands[1], v2(0.20, -0.17), hold);
        rackets = 0.0;
    }
    let (ja, jb) = (a.put(s, 14, 1.0, 0.0), b.put(s, 25, 1.0, 1.0));
    let racket = |j: &Joints, face: f32, swing: f32| {
        let d = (j.hands[0] - j.elbows[0]).unit().turn(-face * swing * 0.55);
        (j.hands[0], d)
    };
    ra = racket(&ja, 1.0, ra).1.angle();
    rb = racket(&jb, -1.0, rb).1.angle();
    s.put(2, (ja.hands[0], V2::at(ra)));
    s.put(3, (jb.hands[0], V2::at(rb)));

    let mut ball = v2(99.0, 0.0);
    let mut old = ball;
    let fly_ = |t: f32| -> Option<V2> {
        let i = r.iter().rposition(|k| t >= k.0)?;
        let h = &r[i];
        let side = if h.1 == 0 { 1.0 } else { -1.0 };
        let high = |k: &Stroke| match k.3 { 0 | 6 => 0.52, 3 => 0.26, 4 => 0.12, _ => 0.22 };
        let from = v2(h.2 + side * 0.19, G + high(h));
        let (to, until, after) = match r.get(i + 1) {
            Some(n) => (v2(n.2 + side * 0.19 * -1.0 + side * 0.0, G + high(n)), n.0, false),
            None => (v2(side * if h.4 < 0.08 { 0.015 } else { 1.25 }, G + if h.4 < 0.08 { 0.07 } else { 0.16 }), h.0 + if h.4 < 0.08 { 0.34 } else { 0.85 }, true),
        };
        let u = (t - h.0) / (until - h.0);
        if after && u > 1.0 {
            // It drops down, on this side of the net.
            let v = (u - 1.0) * (until - h.0);
            return (h.4 < 0.08 && v < 5.0).then(|| v2(-0.03 - 0.05 * v.min(1.0), G + 0.015 + (0.055 - 0.9 * v * v).max(0.0)));
        }
        // It bounces once on the other side, unless it is taken out of the air.
        let volley = r.get(i + 1).is_some_and(|n| matches!(n.3, 3 | 6));
        let m = 0.68;
        let x = lerp(from.x, to.x, u);
        if volley {
            return Some(v2(x, lerp(from.y, to.y, u) + h.4 * 1.3 * 4.0 * u * (1.0 - u) * 0.6));
        }
        Some(v2(x, if u < m { lerp(from.y, G + 0.012, sq(u / m)) + h.4 * 4.0 * (u / m) * (1.0 - u / m) * 0.9 } else { let v = (u - m) / (1.0 - m); lerp(G + 0.012, to.y, v) + 0.10 * 4.0 * v * (1.0 - v) * 0.7 }))
    };
    if let Some(b) = fly_(t) {
        ball = b;
        old = fly_(t - 0.05).filter(|o| (*o - b).len() < 0.4).unwrap_or(b);
    } else if let Some(f) = r.first().filter(|f| t > f.0 - 0.95 && t < f.0) {
        // Thrown up before the serve.
        let (side, u) = (if f.1 == 0 { 1.0 } else { -1.0 }, (t - f.0 + 0.95) / 0.95);
        ball = v2(f.2 + side * (0.12 + 0.07 * u), G + 0.30 + 0.22 * u + 0.42 * u * (1.0 - u));
        old = ball;
    }
    s.put(4, (ball, old));
    s.put(5, (rackets, rain, during(t, 109.4, 127.0, 0.6), ss(118.0, 119.0, t)));
    // Who clapped last, and what the board says.
    let noise = [22.0, 37.0, 52.8, 80.2, 99.3, 111.0, 120.3].iter().map(|g| ss(*g, g + 0.3, t) * (1.0 - ss(g + 2.5, g + 4.5, t))).fold(0.0, f32::max);
    s.put(6, (noise, during(t, 109.0, 130.0, 1.0), on(n == 4) * ss(98.0, 108.0, t), 0.0));
    let (ca, cb) = ((ja.hands[0] + ja.hands[1]) * 0.5, (jb.hands[0] + jb.hands[1]) * 0.5);
    s.put(7, (lerp(cb, ca, ss(118.2, 119.2, t)) + v2(0.0, 0.07), 0.0, 0.0));
    let mut bits = vec![];
    // Clay and chalk, thrown up where a ball lands or a foot slides.
    for k in r.iter() {
        let u = t - k.0;
        if k.3 == 4 && (0.0..1.3).contains(&(u + 0.25)) {
            for i in 0..9 {
                let h = h22(v2(i as f32, k.0));
                let v = u + 0.25;
                let side = if k.1 == 0 { 1.0 } else { -1.0 };
                let o = v2(k.2 + side * (0.17 + 0.10 * h.x - 0.10 * v), G + 0.01 + (0.05 + 0.09 * h.y) * v * (1.6 - v));
                bits.push((o, 0.07, (o, 0.018 + 0.035 * v, 0.5 * ss(1.3, 0.2, v)).into()));
            }
        }
    }
    if n >= 5 {
        for i in 0..if wide { 60 } else { 26 } {
            let n_ = i as f32;
            let q = t * (0.12 + 0.07 * h11(n_)) + h11(n_ * 2.1);
            let (l, id) = (frac(q), q.floor() * 71.0 + n_);
            let far = if wide { 3.3 } else { 1.0 };
            let o = v2(lerp(-far, far, h11(id)) + 0.05 * (l * 17.0 + n_).sin(), 0.55 - 1.05 * l);
            bits.push((o, 0.03, (o, 0.010, 2.0 + n_).into()));
        }
    }
    s.sort(40, 56, 160, &bits);

}
