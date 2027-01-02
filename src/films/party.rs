//! What many festive films need: fireworks, and things that drift through the air.

use super::*;

/// Fireworks that go up one after the other between `from` and `to`, `every` so many seconds: where each one bursts, its
/// age (below 0 it is still rising), and its number. At most `room` at once.
pub fn rockets(s: &Stage, t: f32, from: f32, to: f32, every: f32, room: usize) -> Vec<V4> {
    let side = if s.wide() { (-2.0, 3.1) } else { (-0.78, 0.78) };
    let last = ((t - from + 0.9) / every).floor() as i32;
    (0..room as i32)
        .map(|i| last - i)
        .filter(|n| *n >= 0)
        .map(|n| (n as f32, t - from - n as f32 * every))
        .filter(|(n, u)| *u < 2.9 && from + n * every < to)
        .map(|(n, u)| v4(lerp(side.0, side.1, frac(n * 0.618_034 + 0.37 + 0.11 * h11(n))), 0.12 + 0.24 * h11(n * 2.3 + 1.0), u, n))
        .collect()
}
/// Puts them at `k`, and far away whatever is left of `room`.
pub fn launch(s: &mut Stage, k: usize, room: usize, all: &[V4]) {
    for i in 0..room {
        s.put(k + i, all.get(i).copied().unwrap_or(v4(0.0, 0.0, 9.0, 0.0)));
    }
}
/// Many small things that sink, or rise where `pace` is below 0: each comes in somewhere else every time. `f` makes the
/// numbers of each from where it is, its chance from 0 to 1, and its number.
pub fn drift(s: &Stage, n: usize, t: f32, pace: f32, sway: f32, room: f32, f: impl Fn(V2, f32, f32) -> Four) -> Vec<(V2, f32, Four)> {
    let far = if s.wide() { 3.55 } else { 1.12 };
    let many = if s.wide() { n * 5 / 2 } else { n };
    (0..many)
        .map(|i| {
            let n = i as f32;
            let q = t * pace.abs() * (0.75 + 0.5 * h11(n * 1.3)) + h11(n * 2.1);
            let (l, id) = (frac(q), q.floor() * 97.0 + n);
            let l = if pace < 0.0 { 1.0 - l } else { l };
            let o = v2(lerp(-far, far, h11(id)) + sway * ((l * 9.0 + n).sin() + 0.4 * (l * 23.0 + n * 2.0).sin()), 0.58 - 1.16 * l);
            (o, room, f(o, h11(id + 5.0), id % 512.0))
        })
        .collect()
}
