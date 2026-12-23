//! Springs that drive the island's size, and eased values for hover states.

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
    pub target: f32,
}

const OMEGA: f32 = 16.5;
const DAMPING: f32 = 0.84;

impl Spring {
    pub fn new(x: f32) -> Self {
        Spring { x, v: 0.0, target: x }
    }

    /// Advances by `dt` seconds. Returns true while still moving.
    pub fn step(&mut self, dt: f32) -> bool {
        let mut left = dt.min(0.1);
        while left > 0.0 {
            let h = left.min(0.004);
            let a = OMEGA * OMEGA * (self.target - self.x) - 2.0 * DAMPING * OMEGA * self.v;
            self.v += a * h;
            self.x += self.v * h;
            left -= h;
        }
        if (self.target - self.x).abs() < 0.1 && self.v.abs() < 2.0 {
            self.x = self.target;
            self.v = 0.0;
            return false;
        }
        true
    }
}

/// Moves `x` toward `to` exponentially; `rate` is per second. Snaps when close.
pub fn ease(x: f32, to: f32, rate: f32, dt: f32) -> f32 {
    let n = x + (to - x) * (1.0 - (-rate * dt).exp());
    if (n - to).abs() < 0.004 {
        to
    } else {
        n
    }
}

/// 0 below `a`, 1 above `b`, smooth between.
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_settles_quickly_with_small_overshoot() {
        let mut s = Spring::new(397.0);
        s.target = 750.0;
        let (mut t, mut peak) = (0.0, 0.0f32);
        while s.step(1.0 / 165.0) {
            t += 1.0 / 165.0;
            peak = peak.max(s.x);
            assert!(t < 1.0, "never settled");
        }
        assert_eq!(s.x, 750.0);
        assert!(peak < 750.0 + 353.0 * 0.03, "overshoot {peak}");
    }

    #[test]
    fn spring_survives_a_long_stall() {
        let mut s = Spring::new(0.0);
        s.target = 100.0;
        s.step(30.0);
        assert!(s.x.is_finite() && s.x.abs() < 200.0);
    }

    #[test]
    fn ease_reaches_target() {
        let mut x = 0.0;
        for _ in 0..200 {
            x = ease(x, 1.0, 18.0, 1.0 / 60.0);
        }
        assert_eq!(x, 1.0);
    }
}
