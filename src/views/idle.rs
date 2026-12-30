//! The closed notch.

use super::*;
use crate::media::clock;

fn filetime_secs() -> u64 {
    let f = unsafe { windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime() };
    (((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64) / 10_000_000
}

const CLOCK: St = St(24.0, 600, false);

/// Width at rest; the slit is half of the plain one.
pub fn idle_width(g: &mut Gfx, s: &Shared, c: &Config, v: &View, slit: bool) -> f32 {
    if !slit && super::lyrics::on_notch(s, c, v) {
        560.0
    } else if s.obs.rec.is_some() || s.obs.live.is_some() || s.media.is_some() || s.sys.call.is_some() || v.timer.is_some() {
        397.0
    } else if slit {
        330.0
    } else if super::season::any(s, c) || v.sending.is_some() {
        // Room for a scene beside the microphone and camera.
        372.0
    } else {
        // Only as wide as what it says. Every digit counts alike, so that it keeps still while the minutes pass.
        let (h, m, _) = super::widgets::local_time();
        let t: String = super::widgets::hm(h, m, c.clock24).0.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();
        let signs = s.audio.has_mic as u8 + s.sys.camera.is_some() as u8;
        let bell = c.reminders.iter().any(|r| r.due <= crate::remind::now());
        let right = if s.sys.battery.is_some() { 74.0 } else { 0.0 } + 31.0 * signs as f32 + if bell { 30.0 } else { 0.0 };
        (24.0 + g.measure(&t, CLOCK) + 20.0 + right + 24.0).max(170.0).round()
    }
}

pub fn idle(cx: &mut Cx, w: f32) {
    let cy = IDLE_H / 2.0;
    let left = r(11.0, 10.0, 46.0, 46.0);
    let mut right = w - 24.0;
    let words = super::lyrics::on_notch(cx.s, cx.c, cx.v);
    let bell = cx.c.reminders.iter().any(|r| r.due <= crate::remind::now());
    let obs = cx.s.obs.rec.clone().map(|r| ("REC", r)).or(cx.s.obs.live.clone().map(|r| ("LIVE", r)));
    let call = cx.s.sys.call.clone();
    let on_call = call.is_some();
    let media = cx.s.media.clone();
    let mono = St(21.0, 500, true);
    let (mut clock_only, mut gap) = (false, 0.0);
    // Left side: the call, else the song, else the time.
    if call.is_some() {
        cx.ui.g.rect(left, 14.0, GREEN.a(0.2));
        cx.ui.g.icon(icons::MIC, left.cx(), left.cy(), 25.0, GREEN);
    } else if let Some(m) = &media {
        match &m.art {
            Some(a) => cx.ui.g.image(a, left, 12.0, if m.playing { 1.0 } else { 0.55 }),
            None => {
                cx.ui.g.rect(left, 12.0, m.accent.a(0.25));
                cx.ui.g.icon(icons::MUSIC, left.cx(), left.cy(), 24.0, m.accent);
            }
        }
    } else {
        clock_only = true;
        let (h, m, _) = super::widgets::local_time();
        let (t, _) = super::widgets::hm(h, m, cx.c.clock24);
        let st = CLOCK;
        gap = 24.0 + cx.ui.g.measure(&t, st) + 6.0;
        cx.ui.g.text(&t, r(24.0, 0.0, 140.0, IDLE_H), st, FG, Al::L);
    }
    // Right side.
    if let Some((_, start)) = call {
        let t = clock(filetime_secs().saturating_sub(start) as f64);
        cx.ui.g.text(&t, r(w - 170.0, 0.0, 146.0, IDLE_H), mono, GREEN, Al::R);
        right -= cx.ui.g.measure(&t, mono) + 24.0;
    } else if let Some((end, _)) = cx.v.timer {
        let t = clock((end - cx.ui.now).max(0.0).ceil());
        cx.ui.g.text(&t, r(w - 170.0, 0.0, 146.0, IDLE_H), mono, hex(0xFFB340), Al::R);
        right -= cx.ui.g.measure(&t, mono) + 24.0;
    } else if let Some((what, run)) = obs {
        // OBS is recording or live.
        let t = clock(run.secs());
        let c = if run.paused { DIM } else { RED };
        cx.ui.g.text(&t, r(w - 170.0, 0.0, 146.0, IDLE_H), mono, FG, Al::R);
        let mut x = w - 24.0 - cx.ui.g.measure(&t, mono) - 10.0;
        let st = St(18.0, 650, false);
        let n = cx.ui.g.measure(what, st);
        cx.ui.g.text(what, r(x - n, 0.0, n + 2.0, IDLE_H), st, c, Al::L);
        x -= n + 12.0;
        cx.ui.g.circle(x, cy, 5.5, c);
        right = x - 20.0;
        if !run.paused {
            cx.v.wake_in(1.02 - run.secs().fract() as f32);
        }
    } else if let Some(m) = &media {
        visual(cx, m, w - 61.0, cy);
        right -= 58.0;
    } else if let Some((p, ac)) = cx.s.sys.battery {
        let c = if ac { GREEN } else if p <= 20 { RED } else { FG };
        cx.ui.g.text(&format!("{p}%"), r(w - 130.0, 0.0, 106.0, IDLE_H), St(22.0, 500, false), c, Al::R);
        right -= 74.0;
    }
    // White: apps may use it. Green: one does. Red: none can.
    let muted = cx.s.audio.mic_muted;
    let mic = if muted { Access::Blocked } else { cx.s.sys.mic };
    // During a call the green microphone is already on the left.
    let mic = (cx.s.audio.has_mic && !(on_call && mic == Access::InUse)).then_some(mic);
    for (state, on, off) in [(mic, icons::MIC, icons::MIC_OFF), (cx.s.sys.camera, icons::VIDEO, icons::VIDEO_OFF)] {
        let Some(state) = state else { continue };
        let (icon, c) = match state {
            Access::Allowed => (on, FG),
            Access::InUse => (on, GREEN),
            Access::Blocked => (off, RED),
        };
        cx.ui.g.icon(icon, right - 10.0, cy, 23.0, c);
        right -= 31.0;
    }
    if bell {
        cx.ui.g.icon(icons::BELL, right - 10.0, cy, 24.0, hex(0xFFB340));
        right -= 30.0;
    }
    if let Some(m) = media.as_ref().filter(|_| words) {
        super::lyrics::line(cx, m, r(70.0, 0.0, right - 12.0 - 70.0, IDLE_H));
    }
    if clock_only {
        let b = r(gap, 0.0, right - 6.0 - gap, IDLE_H);
        match cx.v.sending {
            // A transfer takes the place of the scene.
            Some(p) => {
                cx.ui.g.icon(icons::PHONE, b.cx() - 30.0, cy, 21.0, GREEN);
                cx.ui.g.text(&format!("{:.0}%", p * 100.0), r(b.cx() - 14.0, 0.0, 70.0, IDLE_H), St(21.0, 500, false), GREEN, Al::L);
            }
            // A scene needs some room.
            None if b.w > 60.0 => super::season::season(cx, b),
            None => {}
        }
    }
}

fn visual(cx: &mut Cx, m: &Media, x: f32, cy: f32) {
    // Levels arrive about 35 times a second; glide between them. Quick to rise, slow to fall.
    let mut b = cx.v.bands;
    let mut going = false;
    for (v, to) in b.iter_mut().zip(if m.playing { cx.s.audio.bands } else { [0.0; 5] }) {
        *v = crate::anim::ease(*v, to, if to > *v { 32.0 } else { 11.0 }, cx.ui.dt);
        going |= *v != to || to > 0.0;
    }
    cx.v.bands = b;
    if going {
        cx.ui.live(r(x - 3.0, cy - 30.0, 48.0, 60.0));
    }
    let col = m.accent.a(if m.playing { 1.0 } else { 0.5 });
    let g = &cx.ui.g;
    match cx.c.visualizer {
        0 => {
            for (i, v) in b.iter().enumerate() {
                // The top pixel fades in and out rather than blinking.
                for k in 0..5 {
                    let a = if k == 0 { 1.0 } else { (v * 4.6 - (k - 1) as f32).clamp(0.0, 1.0) };
                    if a > 0.0 {
                        g.rect(r(x + i as f32 * 8.0, cy + 9.0 - k as f32 * 8.0, 6.0, 6.0), 1.0, col.a(col.3 * a));
                    }
                }
            }
        }
        1 => {
            for (i, v) in b.iter().enumerate() {
                let h = 6.0 + v * 28.0;
                g.rect(r(x + i as f32 * 8.0, cy - h / 2.0, 5.0, h), 2.5, col);
            }
        }
        2 => {
            let pts: Vec<_> = (0..=38)
                .map(|i| {
                    let p = i as f32 / 38.0 * 4.0;
                    let k = (p as usize).min(3);
                    let v = b[k] + (b[k + 1] - b[k]) * (p - k as f32);
                    (x + i as f32, cy + (i as f32 * 0.55 - cx.ui.beat * 7.0).sin() * (1.0 + v * 13.0))
                })
                .collect();
            g.line(&pts, 3.0, col);
        }
        _ => {}
    }
}
