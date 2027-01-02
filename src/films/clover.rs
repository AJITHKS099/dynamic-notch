//! St Patrick's Day: rain and sun over green hills, somebody small with a great deal of gold, a dance, and a knot of light.

use super::figures::*;
use super::party::*;
use super::*;
use std::f32::consts::TAU;

const VIEW: [V4; 18] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(12.0, 0.0, 0.0, 0.10),
    v4(26.0, 0.0, -0.05, 0.25),
    v4(36.0, 0.0, 0.0, 0.0),
    v4(38.0, 0.0, 0.0, 0.0),
    v4(50.0, 0.0, -0.05, 0.20),
    v4(64.0, 0.0, 0.0, 0.05),
    v4(74.0, 0.0, 0.0, 0.0),
    v4(76.0, 0.0, 0.0, 0.0),
    v4(88.0, 0.0, -0.05, 0.20),
    v4(102.0, 0.0, 0.0, 0.0),
    v4(111.0, 0.0, 0.0, 0.0),
    v4(113.0, 0.0, 0.0, 0.0),
    v4(128.0, 0.0, 0.0, 0.10),
    v4(140.0, 0.0, 0.0, 0.0),
    v4(147.0, 0.0, 0.0, 0.0),
    v4(150.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the hills, 1 the pot of gold, 2 the pub, 3 the clover in the night.
    const SETS: [f32; 3] = [37.0, 75.0, 112.0];
    let n = SETS.iter().filter(|x| t >= **x).count();
    let cuts = SETS.iter().map(|c| during(t, c - 0.6, c + 0.6, 0.59)).fold(0.0, f32::max);
    let u = t - if n == 0 { 0.0 } else { SETS[n - 1] };
    s.put(0, (t, n as f32, u, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    let side: f32 = if wide { 2.2 } else { 1.0 };
    let mut bits = vec![];
    match n {
        0 => {
            s.put(2, (ss(7.0, 17.0, u), ss(11.0, 24.0, u), 0.0, 0.0));
            // Sheep graze, wander, and one after the other jumps the wall.
            for i in 0..if wide { 7 } else { 4 } {
                let k = i as f32;
                let a = u * 0.5 + k * 2.1;
                let go = ss(19.0 + 2.6 * k, 23.5 + 2.6 * k, u);
                let x = lerp(if wide { -1.32 } else { -0.62 } + 0.21 * k, 0.58 * side.sqrt() + 0.17 * k, go) + 0.03 * a.sin() * (1.0 - go);
                let over = sat((x - 0.07) / 0.22);
                let y = 0.155 * 4.0 * over * (1.0 - over);
                let busy = on(go > 0.0 && go < 1.0);
                s.put(4 + i, (x, y, u * lerp(1.0, 11.0, busy) + k, lerp(0.5 + 0.5 * (u * 0.9 + k * 1.7).sin(), 0.0, busy) + 2.0 * busy));
            }
            s.put(3, (if wide { 7.0 } else { 4.0 }, 0.0, 0.0, 0.0));
        }
        1 => {
            // He comes running, dances round his pot, throws gold about, and is gone.
            let come = ss(1.0, 7.0, u);
            let jig = ss(9.5, 10.5, u) * (1.0 - ss(31.8, 32.0, u));
            let x = lerp(-1.3 * side, -0.33, come) + jig * (0.66 * ss(15.0, 17.5, u) - 0.66 * ss(24.0, 26.5, u));
            let hop = jig * (u * 7.0).sin().abs();
            let p = if u < 7.0 { run(u) } else { stand(u).mix(pose(0.43, 0.0, 0.0, [-0.04, -0.19, 0.06, -0.19], [0.10 + 0.13 * (u * 7.0).sin().max(0.0), -0.43 + 0.20 * (u * 7.0).sin().max(0.0), -0.06, -0.43]), jig) };
            let toss = during(frac(u / 3.6) * 3.6, 0.2, 1.1, 0.3) * on((18.0..23.8).contains(&u) || (27.0..31.5).contains(&u));
            let b = Body { pose: p.mix(raise(u), toss), at: v2(x, -0.40 + 0.055 * hop), face: if x < 0.0 { 1.0 } else { -1.0 }, size: 0.40, spin: 0.0 };
            let gone = ss(32.9, 33.0, u);
            b.put(s, 30, 1.0 - gone, 0.0);
            s.put(2, (ss(7.5, 10.0, u), toss, u - 32.9, x));
            // Coins: some bubble out of the pot, some are thrown, and at the end it rains them.
            let many = if wide { 46 } else { 34 };
            for i in 0..many {
                let k = i as f32;
                let q = u * 0.62 + h11(k * 1.7);
                let (l, id) = (frac(q) * 1.62, q.floor() * 53.0 + k);
                let g = h22(v2(id, 3.0));
                let start = (q.floor() - h11(k * 1.7)) / 0.62;
                if start < 9.0 || start > 31.0 || h11(id + 5.0) > 0.35 + 0.65 * ss(9.0, 20.0, start) {
                    continue;
                }
                let v = v2((g.x - 0.5) * 1.5, 0.95 + 0.50 * g.y);
                let mut o = v2(0.0, -0.13) + v * l - v2(0.0, 1.05 * l * l);
                if o.y < -0.43 {
                    o.y = -0.43 + 0.02 * ((l * 14.0).sin().abs()) * (1.6 - l);
                }
                bits.push((o, 0.03, (o, 0.021, id).into()));
            }
            if u > 30.0 {
                bits.extend(drift(s, 11, t, 0.42, 0.0, 0.03, |o, _, k| (o, 0.021 * ss(30.0, 33.0, u), k).into()));
            }
        }
        2 => {
            // Three who dance as if their arms had nothing to do with it, and two who play.
            let a = u * 8.4;
            for i in 0..if wide { 7 } else { 5 } {
                let k = i as f32;
                let b = if i < 3 || i > 4 {
                    let line = ss(16.0, 19.0, u) * (1.0 - ss(28.0, 31.0, u));
                    let (c, step) = (a + lerp(0.0, 1.1 * k, line), (u / 7.6).floor() as i32 % 3);
                    let (f, g) = (c.sin(), (c * 0.5).sin());
                    let feet = match step {
                        0 => [0.05 + 0.26 * f.max(0.0), -0.43 + 0.26 * f.max(0.0), -0.05, -0.43],
                        1 => [0.04 + 0.12 * f, -0.43 + 0.10 * (c * 2.0).sin().max(0.0), -0.04 - 0.12 * f, -0.43 + 0.10 * (-(c * 2.0).sin()).max(0.0)],
                        _ => [0.06 + 0.34 * g.max(0.0), -0.43 + 0.40 * g.max(0.0), -0.06 + 0.05 * f, -0.43 + 0.05 * f.max(0.0)],
                    };
                    let x = [-0.24, 0.06, 0.36, 0.0, 0.0, 0.66, 0.96][i];
                    Body { pose: pose(0.43, -0.03, 0.0, [0.02, -0.285, -0.03, -0.285], feet), at: v2(x + 0.05 * (u * 0.8).sin(), -0.395 + 0.05 * f.abs()), face: if (u * 0.27 + k * line).sin() > 0.0 { 1.0 } else { -1.0 }, size: 0.52, spin: 0.0 }
                } else {
                    let bow = (a * 1.5).sin();
                    let p = if i == 3 { pose(0.43, 0.03 + 0.03 * (a * 0.5).sin(), 0.10, [0.15 + 0.08 * bow, 0.07 + 0.02 * bow, 0.265, 0.04], [0.07, -0.43 + 0.02 * (a * 0.5).sin().max(0.0), -0.08, -0.43]) } else { pose(0.155, 0.10, 0.05, [0.19 + 0.04 * bow, -0.05 + 0.03 * bow, 0.14, 0.02], [0.24, -0.14, 0.18, -0.15]) };
                    Body { pose: p, at: v2(if i == 3 { -0.52 } else { -0.80 }, -0.395 + if i == 4 { 0.07 } else { 0.0 }), face: 1.0, size: 0.50, spin: 0.0 }
                };
                b.put(s, 30 + 11 * i, 1.0, if i == 3 { 1.0 } else if i == 4 { 2.0 } else { 0.0 });
            }
            s.put(2, (if wide { 7.0 } else { 5.0 }, ss(2.0, 15.0, u), 0.0, 0.0));
            bits.extend(drift(s, if wide { 16 } else { 20 }, t, 0.13, 0.05, 0.03, |o, h, k| (o, (0.016 + 0.007 * h) * ss(21.0, 23.5, u), k).into()));
        }
        _ => {
            // The clover unfolds leaf by leaf; round it a knot is drawn, all in one line.
            s.put(2, (ss(1.0, 8.0, u), ss(9.0, 29.0, u), ss(28.0, 31.0, u), (u / 2.6 * TAU).sin()));
            let many = if wide { 40 } else { 18 };
            for i in 0..many {
                let k = i as f32;
                let a = t * (0.3 + 0.3 * h11(k)) + k * 2.0;
                let far = if wide { 3.2 } else { 1.0 };
                let o = v2(lerp(-far, far, h11(k + 4.0)) + 0.10 * a.sin(), lerp(-0.40, 0.38, h11(k + 9.0)) + 0.06 * (a * 1.7).cos());
                bits.push((o, 0.05, (o, 0.014 * (0.35 + 0.65 * (a * 2.0 + k).sin().max(0.0)), k).into()));
            }
        }
    }
    s.sort(11, 108, 148, &bits);
}
