//! The watch: its tick, and what each mechanism is doing.

use super::*;
use std::f32::consts::PI;

/// Each tick passes in a moment and rebounds a hair.
fn tick(beat: f32) -> f32 {
    let f = frac(beat);
    beat.floor() + ss(0.0, 0.20, f) + 0.10 * (f * 26.0).sin() * (-f * 11.0).exp() * on(f >= 0.16)
}
/// The tune of the repeater: low strokes for the hours, double ones for the quarters, high ones for the minutes.
const LOW: [f32; 6] = [2.0, 3.1, 4.2, 5.3, 7.0, 8.5];
const HIGH: [f32; 8] = [6.72, 8.22, 10.2, 11.0, 11.8, 12.6, 13.4, 14.2];
/// How long ago it was struck, and how far the hammer is drawn back for the next stroke.
fn strike(tune: &[f32], s: f32) -> (f32, f32) {
    let last = tune.iter().filter(|&&x| s >= x).next_back().map_or(99.0, |x| s - x);
    let next = tune.iter().find(|&&x| s < x).map_or(99.0, |x| x - s);
    (last, ss(0.55, 0.10, next) * ss(0.0, 0.07, next))
}

pub fn cast(s: &mut Stage) {
    let (time, t, wide) = (s.t, s.t % 150.0, s.wide());
    let light = t * 0.11 + 2.1;
    let sun = v3(light.cos() * 0.62, light.sin() * 0.30 + 0.42, 0.72).unit();
    // Three ticks a second.
    let beat = time * 3.0;
    s.put(0, (t, tick(beat), beat, (beat * PI + 0.35).sin() * 2.35));
    s.put(1, (sun, sun.y.atan2(sun.x)));
    // From one to the next every twenty-five seconds. In a wide picture its neighbours are seen as well.
    const STEP: f32 = 2.45;
    let n = (t / 25.0).floor();
    let x = (n + ss(20.8, 25.0, t - n * 25.0)) * STEP + 0.05 * (t * 0.17).sin();
    let mut seen = 0;
    for m in -2i32..9 {
        let at = m as f32 * STEP - x;
        if at.abs() > s.half + 1.42 || !wide && !(0..6).contains(&m) {
            continue;
        }
        let (kind, own) = (m.rem_euclid(6), t - m as f32 * 25.0);
        s.put(8 + seen, (kind as f32, at, own, 0.0));
        seen += 1;
        match kind {
            // The ring of days: a hand that jumps at midnight.
            2 => {
                let q = own / 2.6;
                s.k[4][1] = q.floor() + ss(0.0, 0.10, frac(q)) + 0.25 * (frac(q) * 30.0).sin() * (-frac(q) * 12.0).exp();
            }
            // The stopwatch starts at 3, stops at 12, is back at 14, and starts again at 16.
            3 => {
                let after = |from: f32| if own >= from { (-(own - from) * 7.0).exp() } else { 0.0 };
                let press = after(3.0) + after(12.0) + after(14.0) + after(16.0);
                let run = own.clamp(3.0, 12.0) - 3.0;
                let hand = if own < 14.0 {
                    run * 0.46
                } else if own < 16.0 {
                    9.0 * 0.46 * (1.0 - ss(14.0, 14.16, own)) + 0.12 * ((own - 14.1) * 40.0).sin() * (-(own - 14.1).max(0.0) * 9.0).exp() * on(own >= 14.1)
                } else {
                    (own - 16.0) * 0.46
                };
                let pressed = [3.0, 12.0, 14.0, 16.0].iter().filter(|&&x| own >= x);
                let count = pressed.clone().count() as f32;
                let column = count - pressed.last().map_or(0.0, |x| 1.0 - ss(0.0, 0.14, own - x));
                s.put(3, (press, hand, column, 0.05 * (count % 2.0)));
                s.k[4][0] = if own > 3.0 && own < 12.0 || own > 16.0 { 0.0 } else { 0.030 };
            }
            4 => {
                let (low, high) = (strike(&LOW, own), strike(&HIGH, own));
                s.put(5, (low.0, high.0, low.1, high.1));
            }
            // Eight turns of the crown, each with a click.
            5 => {
                let n = ((own - 2.2) / 1.35).clamp(0.0, 8.0);
                let turned = n.floor() + ss(0.0, 0.62, frac(n));
                s.put(6, (n, turned, turned / 8.0, if (0.01..7.99).contains(&n) { 0.16 * (-frac(n) * 9.0).exp() } else { 0.0 }));
            }
            _ => {}
        }
    }
    s.put(2, (x, 0.012 * (t * 0.23).sin(), seen as f32, 0.0));
}
