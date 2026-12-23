//! Frame timing for test builds.

use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Perf {
    last: Option<Instant>,
    gaps: Vec<f32>,
    work: Vec<f32>,
    seen: Option<(u32, u32)>,
    shown: u32,
    missed: u32,
    longest: u32,
    marks: Vec<(&'static str, Instant)>,
    blame: std::collections::BTreeMap<&'static str, (u32, f32)>,
    settled: bool,
}

impl Perf {
    /// Call after each presented frame. `moving` is whether the next one follows straight away.
    pub fn frame(&mut self, work: Duration, moving: bool, on_screen: Option<(u32, u32)>) {
        // While moving, every refresh should show a new frame.
        if let (Some(a), Some(b)) = (self.seen, on_screen) {
            let (n, r) = (b.0.wrapping_sub(a.0), b.1.wrapping_sub(a.1));
            if n > 0 && self.last.is_some() && !std::mem::replace(&mut self.settled, true) {
                // The first change after a pause spans the pause.
            } else if n > 0 && self.last.is_some() {
                self.shown += n;
                self.missed += r.saturating_sub(n);
                self.longest = self.longest.max(r.saturating_sub(n));
            }
        }
        self.settled &= moving;
        self.seen = on_screen;
        let now = Instant::now();
        if let Some(l) = self.last {
            self.gaps.push((now - l).as_secs_f32() * 1000.0);
            // For a late frame, name the step that took longest.
            if now - l > Duration::from_millis(9) {
                let mut at = l;
                let mut worst = ("none", 0.0);
                for (name, t) in self.marks.iter().copied().chain([("present", now)]) {
                    let d = (t - at).as_secs_f32() * 1000.0;
                    if d > worst.1 {
                        worst = (name, d);
                    }
                    at = t;
                }
                let e = self.blame.entry(worst.0).or_default();
                *e = (e.0 + 1, e.1.max(worst.1));
            }
        }
        self.work.push(work.as_secs_f32() * 1000.0);
        self.last = moving.then_some(now);
        self.marks.clear();
    }
    /// Notes the end of a step within the current frame.
    pub fn mark(&mut self, name: &'static str) {
        self.marks.push((name, Instant::now()));
    }
    pub fn report(&mut self, period: f32) {
        let line = |v: &mut Vec<f32>| {
            v.sort_by(f32::total_cmp);
            let at = |q: f32| v.get(((v.len() as f32 - 1.0) * q) as usize).copied().unwrap_or(0.0);
            format!("p50 {:.2}  p95 {:.2}  p99 {:.2}  max {:.2} ms", at(0.5), at(0.95), at(0.99), at(1.0))
        };
        let late = self.gaps.iter().filter(|g| **g > period * 1.5).count();
        eprintln!("frames {}  late {} ({:.1}%)", self.gaps.len(), late, 100.0 * late as f32 / self.gaps.len().max(1) as f32);
        eprintln!("  on screen {}  missed refreshes {}  longest {}", self.shown, self.missed, self.longest);
        eprintln!("  late because of (count, worst ms): {:?}", self.blame);
        eprintln!("  gap  {}", line(&mut self.gaps));
        eprintln!("  work {}", line(&mut self.work));
        *self = Perf::default();
    }
}
