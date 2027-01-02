//! Christmas: a village in the evening, a tree that gets its lights, a sleigh, a warm room, and a glass globe.

use super::party::*;
use super::*;

const VIEW: [V4; 19] = [
    v4(0.0, 0.0, 0.0, 0.0),
    v4(10.0, -0.35, -0.10, 0.60),
    v4(20.0, 0.10, 0.0, 0.10),
    v4(28.0, 0.0, -0.02, 0.50),
    v4(38.0, 0.0, 0.08, 0.90),
    v4(46.0, 0.0, 0.0, 0.0),
    v4(54.0, 0.0, 0.05, 0.05),
    v4(66.0, 0.0, 0.0, 0.0),
    v4(74.0, 0.32, -0.02, 0.85),
    v4(81.0, 0.0, 0.0, 0.0),
    v4(83.0, 0.0, 0.0, 0.0),
    v4(92.0, -0.35, -0.10, 0.60),
    v4(101.0, 0.20, -0.14, 0.75),
    v4(110.0, 0.45, 0.0, 0.50),
    v4(118.0, 0.0, 0.0, 0.0),
    v4(121.0, 0.0, 0.0, 0.0),
    v4(134.0, 0.0, 0.0, 0.10),
    v4(148.0, 0.0, 0.0, 0.0),
    v4(151.0, 0.0, 0.0, 0.0),
];

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    // 0 the village, 1 the room, 2 the globe on the shelf.
    let place = if t < 82.0 { 0.0 } else if t < 120.0 { 1.0 } else { 2.0 };
    let cuts = during(t, 81.4, 82.6, 0.58) + during(t, 119.2, 120.8, 0.75);
    s.put(0, (t, place, 1.0 - ss(0.0, 1.2, t) + ss(148.8, 149.95, t) + cuts, ss(0.0, 16.0, t)));
    let (at, near, _) = shot(&VIEW, t).held(time);
    s.put(1, (at, near, 0.0));
    // The lamps on the tree come on from below; then the star finds its place.
    let fly = ss(31.0, 37.0, t);
    let star = lerp(v2(if wide { -2.2 } else { -1.0 }, 0.42), v2(0.0, 0.262), fly) + v2(0.0, 0.16) * (fly * (1.0 - fly) * 4.0);
    s.put(2, (ss(22.0, 31.0, t), star.x, star.y, ss(36.6, 37.4, t)));
    // A sleigh with eight reindeer, past the moon and down to the chimneys.
    let u = (t - 47.0) / 20.0;
    let far = if wide { 4.2 } else { 1.9 };
    let way = |u: f32| v2(lerp(-far, far, u), 0.20 + 0.11 * (u * 7.5).sin());
    let a = (way(u + 0.01) - way(u - 0.01)).angle();
    s.put(3, (way(u), V2::at(a) * on((-0.1..1.1).contains(&u))));
    for i in 0..9 {
        let q = way(u + 0.135 / far * (1.0 + 0.95 * i as f32) * 0.5);
        s.put(4 + i, (q, t * 15.0 + i as f32 * 1.9, i as f32));
    }
    // Presents come down on small parachutes.
    for i in 0..5 {
        let n = i as f32;
        let from = 50.5 + 2.9 * n;
        let u = t - from;
        let x = way((from - 47.0) / 20.0).x;
        s.put(13 + i, (if (0.0..9.0).contains(&u) { v2(x + 0.05 * (u * 1.9 + n).sin(), 0.14 - 0.062 * u) } else { v2(99.0, 0.0) }, 0.20 * (u * 1.9 + n).cos(), n));
    }
    // In the room: the fire, the toy train round the tree, the cat that wants the ball.
    let round_ = (t - 82.0) * 0.16;
    s.put(18, (round_, 0.5 + 0.5 * (t * 2.2).sin(), ss(95.0, 97.0, t) * (1.0 - ss(103.0, 104.0, t)), ss(103.6, 104.2, t)));
    // Singers before the church, and how the globe is shaken.
    let shaken = during(t, 127.0, 129.4, 0.3);
    s.put(19, (during(t, 39.0, 82.0, 2.0), 0.05 * (t * 21.0).sin() * shaken, ss(121.0, 126.0, t), ss(127.2, 129.0, t) * (1.0 - ss(138.0, 149.0, t))));
    let flakes = if place == 1.0 { vec![] } else { drift(s, 0, t, 0.1, 0.05, 0.02, |o, h, n| (o, h, n).into()) };
    s.sort(24, 40, 8, &flakes);
}
