//! The maths of the ring. No Windows calls, so all of it is tested. Shared with MacDock, where it comes from.

pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Frame-rate independent approach to a target.
pub fn approach(v: f32, target: f32, speed: f32, dt: f32) -> f32 {
    target + (v - target) * (-speed * dt).exp()
}

/// The ring of windows opens the way it closes, backwards: the windows lift off softly, and while they are on their way
/// it starts to turn. `t` runs from 0 to 1 over the opening.
pub const TURN_AT: f32 = 0.30;
/// The height while it opens: as soft at both ends as the way down, but sooner on its way, so that it answers at once.
pub fn rise(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    ease_in_out(t) + (ease_out(t) - ease_in_out(t)) * 0.42 * smooth(t / 0.35)
}

/// How much higher the ring still has to rise when it is left at the height `p0`. Let go right after Tab it has hardly
/// left the desktop; without this one window would just turn into another.
pub fn hop(p0: f32) -> f32 {
    0.62 * (1.0 - smooth(p0 / 0.5))
}
/// The height on the way down, `t` from 0 to 1, with a hop first if it needs one.
pub fn descend(t: f32, p0: f32, up: f32) -> f32 {
    p0 * (1.0 - ease_in_out(t)) + up * smooth(t / 0.44) * (1.0 - smooth((t - 0.44) / 0.56))
}
/// How far the ring has turned during a hop.
pub fn hop_turn(t: f32) -> f32 {
    ease_in_out((t - 0.10) / 0.66)
}
/// What is drawn over what: near things over far ones in the ring, and by their order on the desktop (`rank`) close to
/// it. It changes when they have slid apart, so that none jumps in front of another. Larger is further back.
pub fn behind(clip: &[[f32; 4]; 4], rank: f32, p: f32) -> f32 {
    clip.iter().map(|c| c[3]).sum::<f32>() / 4.0 + rank * 6.0 * (1.0 - p.clamp(0.0, 1.0)).powi(2)
}
/// Steps from window `i` to the front, 0 to 1, for a ring turned to `rot`.
pub fn aside(i: usize, rot: f32, n: usize) -> f32 {
    (rot - nearest_turn(rot, i, n)).abs().min(1.0)
}

/// Swings to a target with a soft start and without going past it, whatever moved it before. Gives place and speed.
pub fn swing(x: f32, v: f32, target: f32, stiff: f32, dt: f32) -> (f32, f32) {
    let d = x - target;
    let k = (v + stiff * d) * dt;
    let e = (-stiff * dt).exp();
    (target + (d + k) * e, (v - stiff * k) * e)
}

/// A movement as cubic pieces (start time, c0..c3), the form the compositor plays by itself.
/// The same curves as `ease_out` and `ease_in_out`, from `a` to `b` in `d` seconds.
pub fn pieces(a: f32, b: f32, d: f32, out: bool) -> Vec<(f64, [f32; 4])> {
    let v = b - a;
    if out {
        vec![(0.0, [a, 3.0 * v / d, -3.0 * v / (d * d), v / (d * d * d)])]
    } else {
        vec![(0.0, [a, 0.0, 0.0, 4.0 * v / (d * d * d)]), (d as f64 / 2.0, [a + v / 2.0, 3.0 * v / d, -6.0 * v / (d * d), 4.0 * v / (d * d * d)])]
    }
}
pub const FOV_F: f32 = 2.4142135; // 1/tan(22.5 degrees)

pub struct Panel {
    pub index: usize,
    pub clip: [[f32; 4]; 4],
    pub depth: f32,
    pub back: bool,
}

/// Ring of desktops seen by a camera. `p` 0 = front desktop exactly fills the screen, 1 = full ring
/// view. `rot` is in desktops (1.0 = the next one is in front). Corners go TL, TR, BR, BL in clip
/// space. Sorted far to near.
pub fn ring(n: usize, rot: f32, p: f32, aspect: f32) -> Vec<Panel> {
    place(n, rot, aspect, radius(n, aspect), p * 25f32.to_radians(), FOV_F / 2.0 + p * 0.80, 0.0)
}
fn radius(n: usize, aspect: f32) -> f32 {
    aspect / 2.0 / (std::f32::consts::PI / n.max(3) as f32).tan() * 1.14
}

/// Ring for switching windows: the front one stands clear of the dock, the far ones look over it.
pub fn window_ring(n: usize, rot: f32, aspect: f32) -> Vec<Panel> {
    let r = radius(n, aspect);
    // However many windows there are, the far side ends up equally high.
    let tilt = (0.52 / r).min(0.40).asin();
    let dist = FOV_F / 2.0 + 1.35;
    // Height of the front window's middle without a lift; bring it a little below the centre.
    let front = -r * tilt.sin() * FOV_F / (dist + r * (1.0 - tilt.cos()));
    place(n, rot, aspect, r, tilt, dist, -0.17 - front)
}

fn place(n: usize, rot: f32, aspect: f32, radius: f32, tilt: f32, dist: f32, lift: f32) -> Vec<Panel> {
    let step = std::f32::consts::TAU / n.max(1) as f32;
    let (ps, pc) = tilt.sin_cos();
    let mut v: Vec<Panel> = (0..n)
        .map(|i| {
            let (s, c) = ((i as f32 - rot) * step).sin_cos();
            let corner = |u: f32, y: f32| {
                let (x, z) = (radius * s + u * aspect * c, -radius * c + u * aspect * s);
                let (y2, z2) = (y * pc + z * ps, -y * ps + z * pc);
                let w = z2 + radius + dist;
                [x * FOV_F / aspect, y2 * FOV_F + lift * w, 0.5 * w, w]
            };
            let clip = [corner(-0.5, 0.5), corner(0.5, 0.5), corner(0.5, -0.5), corner(-0.5, -0.5)];
            let depth = clip.iter().map(|c| c[3]).sum::<f32>() / 4.0;
            // Signed area on screen tells which side of the panel faces us.
            let s = |k: usize| (clip[k][0] / clip[k][3].max(0.01), clip[k][1] / clip[k][3].max(0.01));
            let (a, b, d) = (s(0), s(1), s(3));
            let back = (b.0 - a.0) * (d.1 - a.1) - (b.1 - a.1) * (d.0 - a.0) > 0.0;
            Panel { index: i, clip, depth, back }
        })
        .collect();
    v.sort_by(|a, b| b.depth.total_cmp(&a.depth));
    v
}

/// Corners of a picture of this size inside a ring panel, keeping its shape; small windows stay
/// smaller. Panels seen from behind are turned so the picture still reads left to right.
pub fn fit(p: &Panel, size: (f32, f32), screen: (f32, f32)) -> [[f32; 4]; 4] {
    let (sw, sh) = (size.0 / screen.0, size.1 / screen.1);
    let k = (1.0 / sw.max(sh)).min(1.55) * 0.94;
    let (u, v) = (sw * k, sh * k);
    let c = if p.back { [p.clip[1], p.clip[0], p.clip[3], p.clip[2]] } else { p.clip };
    let at = |x: f32, y: f32| {
        std::array::from_fn(|i| {
            let (a, b) = (c[0][i] + (c[1][i] - c[0][i]) * x, c[3][i] + (c[2][i] - c[3][i]) * x);
            a + (b - a) * y
        })
    };
    let (l, r, t, b) = (0.5 - u / 2.0, 0.5 + u / 2.0, 0.5 - v / 2.0, 0.5 + v / 2.0);
    [at(l, t), at(r, t), at(r, b), at(l, b)]
}

/// Corners part of the way (`p` 0 to 1) from a flat rectangle on the screen to a place in the ring.
pub fn between(rect: [f32; 4], to: [[f32; 4]; 4], p: f32, w: f32, h: f32) -> [[f32; 4]; 4] {
    let [l, t, r, b] = rect;
    let from = [(l, t), (r, t), (r, b), (l, b)];
    std::array::from_fn(|i| {
        let (x, y) = (from[i].0 / w * 2.0 - 1.0, 1.0 - from[i].1 / h * 2.0);
        let c = to[i];
        let d = 1.0 + (c[3] - 1.0) * p;
        [(x + (c[0] / c[3] - x) * p) * d, (y + (c[1] / c[3] - y) * p) * d, 0.5 * d, d]
    })
}

/// Is the point (clip x,y) inside the panel?
pub fn hit(p: &Panel, x: f32, y: f32) -> bool {
    let q: Vec<(f32, f32)> = p.clip.iter().map(|c| (c[0] / c[3].max(0.01), c[1] / c[3].max(0.01))).collect();
    let side = |i: usize| {
        let (a, b) = (q[i], q[(i + 1) % 4]);
        (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0)
    };
    (0..4).all(|i| side(i) >= 0.0) || (0..4).all(|i| side(i) <= 0.0)
}

/// The rotation closest to `rot` that puts desktop `i` in front.
pub fn nearest_turn(rot: f32, i: usize, n: usize) -> f32 {
    let n = n as f32;
    i as f32 + ((rot - i as f32) / n).round() * n
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-3, "{a} vs {b}");
    }
    #[test]
    fn ring_front_desktop_fills_screen_when_closed() {
        for n in 1..9 {
            for r in 0..n {
                let v = ring(n, r as f32, 0.0, 1.6);
                let f = v.last().unwrap();
                assert_eq!(f.index, r);
                for (c, e) in f.clip.iter().zip([(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)]) {
                    near(c[0] / c[3], e.0);
                    near(c[1] / c[3], e.1);
                }
                assert!(!f.back);
            }
        }
    }
    #[test]
    fn ring_stays_in_front_of_camera() {
        for n in 1..13 {
            for k in 0..40 {
                for q in 0..=4 {
                    for p in ring(n, k as f32 / 40.0 * n as f32, q as f32 / 4.0, 1.6) {
                        assert!(p.clip.iter().all(|c| c[3] > 0.1));
                    }
                }
            }
        }
    }
    #[test]
    fn ring_open_view_has_near_low_and_far_high() {
        let v = ring(4, 0.0, 1.0, 1.6);
        let y = |p: &Panel| p.clip.iter().map(|c| c[1] / c[3]).sum::<f32>() / 4.0;
        assert!(y(v.last().unwrap()) < y(&v[0]));
        assert!(v[0].back && hit(v.last().unwrap(), 0.0, y(v.last().unwrap())));
        assert!(!hit(v.last().unwrap(), 0.99, 0.99));
    }
    #[test]
    fn compositor_plays_the_same_curves() {
        for out in [true, false] {
            let p = pieces(20.0, -80.0, 0.4, out);
            for i in 0..=40 {
                let t = i as f32 / 100.0;
                let (s, c) = p.iter().rev().find(|p| p.0 as f32 <= t + 1e-6).unwrap();
                let x = t - *s as f32;
                let e = if out { ease_out(t / 0.4) } else { ease_in_out(t / 0.4) };
                assert!((c[0] + x * (c[1] + x * (c[2] + x * c[3])) - (20.0 - 100.0 * e)).abs() < 0.01, "{out} {t}");
            }
        }
    }
    #[test]
    fn chosen_window_is_never_cut_off() {
        for n in 1..25 {
            for rot in 0..n {
                let v = window_ring(n, rot as f32, 1.6);
                let q = v.last().unwrap();
                assert_eq!(q.index, rot);
                // The dock and the caption fill the lowest part, a notch the highest.
                for c in q.clip {
                    let (x, y) = (c[0] / c[3], c[1] / c[3]);
                    assert!(x.abs() < 0.75 && y > -0.70 && y < 0.5, "{n}: {x} {y}");
                }
                for q in &v {
                    for c in q.clip {
                        assert!(c[3] > 0.1 && c[1] / c[3] < 0.9, "{n}: {}", c[1] / c[3]);
                    }
                }
            }
        }
    }
    #[test]
    fn windows_leave_from_where_they_are_and_keep_their_shape() {
        let v = ring(5, 0.0, 1.0, 1.6);
        for q in &v {
            let f = fit(q, (800.0, 600.0), (1920.0, 1200.0));
            let c = between([192.0, 120.0, 960.0, 600.0], f, 0.0, 1920.0, 1200.0);
            near(c[0][0], -0.8);
            near(c[0][1], 0.8);
            near(c[2][0], 0.0);
            near(c[2][1], 0.0);
            let c = between([0.0, 0.0, 9.0, 9.0], f, 1.0, 1920.0, 1200.0);
            for i in 0..4 {
                near(c[i][0] / c[i][3], f[i][0] / f[i][3]);
                near(c[i][3], f[i][3]);
            }
            // Never mirrored, front or back.
            assert!(f[0][0] / f[0][3] < f[1][0] / f[1][3] || (f[0][0] / f[0][3] - f[1][0] / f[1][3]).abs() < 0.2);
        }
        let front = v.last().unwrap();
        let f = fit(front, (1200.0, 1200.0), (1920.0, 1200.0));
        assert!((f[1][0] - f[0][0]).abs() < (front.clip[1][0] - front.clip[0][0]).abs());
    }
    #[test] fn swing_starts_softly_and_stops_where_it_should() {
        for dt in [1.0 / 165.0, 1.0 / 60.0] {
            let (mut x, mut v, mut most) = (0.0, 0.0, 0.0f32);
            let first = swing(x, v, 1.0, 9.0, dt).0;
            assert!(first < 0.02, "no jerk: {first}");
            for i in 0..(1.2 / dt) as i32 {
                (x, v) = swing(x, v, 1.0, 9.0, dt);
                most = most.max(x);
                // Seen to turn for a good part of a second.
                if (i as f32 * dt) < 0.15 { assert!(x < 0.5); }
            }
            near(x, 1.0); assert!(most <= 1.0005);
        }
    }
    /// The largest step between two pictures at 165 a second.
    fn steps(d: f32, f: impl Fn(f32) -> f32) -> Vec<f32> {
        let n = (d * 165.0) as i32;
        (0..n).map(|i| (f((i + 1) as f32 / n as f32) - f(i as f32 / n as f32)).abs()).collect()
    }
    #[test]
    fn the_ring_opens_softly_but_sooner_than_it_closes() {
        let (up, down) = (steps(0.44, rise), steps(0.5, |t| descend(t, 1.0, hop(1.0))));
        let most = |v: &[f32]| v.iter().copied().fold(0.0, f32::max);
        assert!(up[0] < 0.003 && up[up.len() - 1] < 0.003 && down[0] < 0.001, "{} {}", up[0], down[0]);
        // No part of it is any faster than the fastest part of the way down was before.
        assert!(most(&up) < most(&down) * 1.15, "{} {}", most(&up), most(&down));
        near(rise(0.0), 0.0);
        near(rise(1.0), 1.0);
        assert!((1..=100).all(|i| rise(i as f32 / 100.0) >= rise((i - 1) as f32 / 100.0)));
        // The first tenth of the height, which is when one sees that something happens.
        let seen = |d: f32, f: fn(f32) -> f32| (0..1000).find(|i| f(*i as f32 / 1000.0) > 0.1).unwrap() as f32 * d;
        let (now, was) = (seen(0.44, rise), seen(0.5, ease_in_out));
        println!("seen to move after {now:.0} ms, was {was:.0}");
        assert!(now < was * 0.65);
    }
    #[test]
    fn a_ring_left_early_hops_over_and_lands_softly() {
        near(hop(1.0), 0.0);
        for p0 in [0.0, 0.05, 0.3, 0.5, 1.0] {
            let d = |t: f32| descend(t, p0, hop(p0));
            near(d(0.0), p0);
            near(d(1.0), 0.0);
            let top = (0..=100).map(|i| d(i as f32 / 100.0)).fold(0.0, f32::max);
            assert!(top > 0.42, "{p0}: {top}");
            let s = steps(0.55, d);
            assert!(s.iter().all(|x| *x < 0.05) && s[0] < 0.002 && s[s.len() - 1] < 0.002, "{p0}");
        }
        near(hop_turn(0.0), 0.0);
        near(hop_turn(0.8), 1.0);
        // It is high up while one window passes another.
        assert!(descend(0.43, 0.0, hop(0.0)) > 0.6 && (hop_turn(0.43) - 0.5).abs() < 0.05);
    }
    #[test]
    fn the_order_follows_the_desktop_below_and_the_ring_above() {
        let flat = |w: f32| [[0.0, 0.0, 0.0, w]; 4];
        assert!(behind(&flat(1.0), 0.0, 0.0) < behind(&flat(1.0), 1.0, 0.0));
        assert!(behind(&flat(4.0), 0.0, 1.0) > behind(&flat(2.5), 1.0, 1.0));
        // Two windows as large as the screen change places only once most of each is clear of the other.
        for n in 3..9 {
            let (mut last, full) = (None, [0.0, 0.0, 1920.0, 1200.0]);
            for k in 0..=100 {
                let p = k as f32 / 100.0;
                let ring = window_ring(n, 0.0, 1.6);
                let put = |i: usize| {
                    let q = ring.iter().find(|q| q.index == i).unwrap();
                    between(full, fit(q, (1920.0, 1200.0), (1920.0, 1200.0)), p, 1920.0, 1200.0)
                };
                let (a, b) = (put(n - 1), put(n - 2));
                let over = behind(&a, (n - 1) as f32, p) < behind(&b, (n - 2) as f32, p);
                if last == Some(false) && over {
                    assert!(p > 0.5, "{n}: already at {p}");
                }
                last = Some(over);
            }
        }
        near(aside(0, 0.0, 3), 0.0);
        near(aside(2, -0.25, 3), 0.75);
        near(aside(1, 3.0, 3), 1.0);
    }
    #[test]
    fn turn_takes_short_way_round() {
        near(nearest_turn(3.0, 0, 4), 4.0);
        near(nearest_turn(0.0, 3, 4), -1.0);
        near(nearest_turn(9.0, 1, 4), 9.0);
    }
}
