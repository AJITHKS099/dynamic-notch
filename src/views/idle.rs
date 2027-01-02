//! The closed notch.

use super::*;
use crate::media::clock;

fn filetime_secs() -> u64 {
    let f = unsafe { windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime() };
    (((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64) / 10_000_000
}

const CLOCK: St = St(24.0, 600, false);

/// What each end of the closed notch can show. The order is stored in people's settings.
pub const LEFT: [&str; 5] = ["Time", "Time and date", "Date", "Battery", "Nothing"];
pub const MIDDLE: [&str; 3] = ["Decoration", "Date", "Nothing"];
pub const RIGHT: [&str; 4] = ["Battery", "Date", "Time", "Nothing"];

#[derive(Clone, Copy, PartialEq)]
enum Bit {
    Time,
    Both,
    Date,
    Battery,
    None,
}
fn ends(c: &Config) -> (Bit, Bit) {
    let l = [Bit::Time, Bit::Both, Bit::Date, Bit::Battery, Bit::None];
    let r = [Bit::Battery, Bit::Date, Bit::Time, Bit::None];
    // Switched off means gone from either end.
    let kept = |b| match b {
        Bit::Time if !c.look.clock => Bit::None,
        Bit::Both if !c.look.clock => Bit::Date,
        Bit::Battery if !c.look.battery => Bit::None,
        b => b,
    };
    (kept(l[c.look.left.min(4)]), kept(r[c.look.right.min(3)]))
}
/// The words for it, in their style and colour.
fn says(b: Bit, s: &Shared, c: &Config) -> Option<(String, St, Col)> {
    let time = || {
        let (h, m, _) = super::widgets::local_time();
        super::widgets::hm(h, m, c.clock24).0
    };
    let date = || {
        let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        format!("{} {}", ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][t.wDayOfWeek as usize % 7], t.wDay)
    };
    let small = St(22.0, 500, false);
    Some(match b {
        Bit::Time => (time(), CLOCK, FG),
        Bit::Both => (format!("{}  {}", time(), date()), CLOCK, FG),
        Bit::Date => (date(), small, FG),
        Bit::Battery => {
            let (p, ac) = s.sys.battery?;
            (format!("{p}%"), small, if ac { GREEN } else if p <= 20 { RED } else { FG })
        }
        Bit::None => return None,
    })
}
/// Every digit counts alike, so that the notch keeps still while the minutes pass.
fn room(g: &mut Gfx, w: &(String, St, Col)) -> f32 {
    let t: String = w.0.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();
    g.measure(&t, w.1)
}

/// Width at rest; the slit is half of the plain one.
pub fn idle_width(g: &mut Gfx, s: &Shared, c: &Config, v: &View, slit: bool) -> f32 {
    if !slit && super::lyrics::on_notch(s, c, v) {
        return 560.0;
    }
    let plain = s.obs.rec.is_none() && s.obs.live.is_none() && (s.media.is_none() || !c.look.song) && s.sys.call.is_none() && v.timer.is_none();
    if slit {
        return if plain { 330.0 } else { 397.0 };
    }
    // All film, it keeps its size whatever is switched off: as if everything were there.
    let mut all;
    let (mut c, filled) = (c, super::season::whole(s, c));
    if filled {
        all = c.clone();
        (all.look.clock, all.look.battery, all.look.mic, all.look.camera) = (true, true, true, true);
        if all.look.left == 4 {
            all.look.left = 0;
        }
        if all.look.right == 3 {
            all.look.right = 0;
        }
        c = &all;
    }
    let (l, r) = ends(c);
    let left = says(l, s, c).map_or(0.0, |w| room(g, &w));
    // Only as wide as what it says.
    let signs = (s.audio.has_mic && c.look.mic) as u8 + (s.sys.camera.is_some() && c.look.camera) as u8;
    let bell = c.reminders.iter().any(|r| r.due <= crate::remind::now());
    let right = match says(r, s, c) {
        Some(_) if r == Bit::Battery => 74.0,
        Some(w) => room(g, &w) + 16.0,
        None => 0.0,
    } + 31.0 * signs as f32 + if bell { 30.0 } else { 0.0 };
    let mid = match c.look.middle {
        0 if super::season::any(s, c) || v.sending.is_some() => 88.0,
        1 => says(Bit::Date, s, c).map_or(0.0, |w| room(g, &w)),
        _ => 0.0,
    };
    let need = 24.0 + left + if mid > 0.0 { 24.0 + mid } else { 0.0 } + 20.0 + right + 24.0;
    if !plain {
        need.max(397.0)
    } else if mid > 0.0 && c.look.middle == 0 {
        // Room for a scene beside the microphone and camera.
        need.max(372.0)
    } else {
        need.max(170.0)
    }
    .round()
}

pub fn idle(cx: &mut Cx, w: f32) {
    let cy = IDLE_H / 2.0;
    // Where words and signs are. A film behind them keeps dark there, and plays its story in between.
    cx.ui.g.quiet_from();
    let (mut from, mut to) = (0.0, w);
    let left = r(11.0, 10.0, 46.0, 46.0);
    let mut right = w - 24.0;
    let words = super::lyrics::on_notch(cx.s, cx.c, cx.v);
    let bell = cx.c.reminders.iter().any(|r| r.due <= crate::remind::now());
    let obs = cx.s.obs.rec.clone().map(|r| ("REC", r)).or(cx.s.obs.live.clone().map(|r| ("LIVE", r)));
    let call = cx.s.sys.call.clone();
    let on_call = call.is_some();
    let media = cx.s.media.clone().filter(|_| cx.c.look.song);
    let (lead, trail) = ends(cx.c);
    let mono = St(21.0, 500, true);
    let (mut clock_only, mut gap) = (false, 0.0);
    // Left side: the call, else the song, else the time.
    if call.is_some() || media.is_some() {
        from = left.x + left.w;
    }
    if call.is_some() {
        cx.ui.g.quiet(left);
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
        gap = 18.0;
        if let Some((t, st, c)) = says(lead, cx.s, cx.c) {
            let n = cx.ui.g.measure(&t, st);
            gap = 24.0 + n + 6.0;
            from = gap;
            cx.ui.g.quiet(r(24.0, cy - 9.0, n, 18.0));
            cx.ui.g.text(&t, r(24.0, 0.0, n + 8.0, IDLE_H), st, c, Al::L);
        }
    }
    // Right side.
    let end = right;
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
        if cx.c.visualizer < 3 {
            cx.ui.g.quiet(r(w - 61.0, cy - 14.0, 38.0, 26.0));
        }
        visual(cx, m, w - 61.0, cy);
        right -= 58.0;
    } else if let Some((t, st, c)) = says(trail, cx.s, cx.c) {
        let n = cx.ui.g.measure(&t, st);
        cx.ui.g.text(&t, r(w - 24.0 - n - 8.0, 0.0, n + 8.0, IDLE_H), st, c, Al::R);
        right -= if trail == Bit::Battery { 74.0 } else { n + 16.0 };
        cx.ui.g.quiet(r(w - 24.0 - n, cy - 8.0, n, 16.0));
    }
    if right < end && media.is_none() && trail == Bit::None {
        // A call, a timer or a recording says how long it lasts.
        cx.ui.g.quiet(r(right + 20.0, cy - 9.0, w - 44.0 - right, 18.0));
    }
    // White: apps may use it. Green: one does. Red: none can.
    let muted = cx.s.audio.mic_muted;
    let mic = if muted { Access::Blocked } else { cx.s.sys.mic };
    // During a call the green microphone is already on the left.
    let mic = (cx.s.audio.has_mic && cx.c.look.mic && !(on_call && mic == Access::InUse)).then_some(mic);
    for (state, on, off) in [(mic, icons::MIC, icons::MIC_OFF), (cx.s.sys.camera.filter(|_| cx.c.look.camera), icons::VIDEO, icons::VIDEO_OFF)] {
        let Some(state) = state else { continue };
        let (icon, c) = match state {
            Access::Allowed => (on, FG),
            Access::InUse => (on, GREEN),
            Access::Blocked => (off, RED),
        };
        cx.ui.g.icon(icon, right - 10.0, cy, 23.0, c);
        cx.ui.g.quiet(r(right - 20.0, cy - 10.0, 20.0, 20.0));
        right -= 31.0;
    }
    if bell {
        cx.ui.g.icon(icons::BELL, right - 10.0, cy, 24.0, hex(0xFFB340));
        cx.ui.g.quiet(r(right - 20.0, cy - 10.0, 20.0, 20.0));
        right -= 30.0;
    }
    if right < end {
        to = right - 6.0;
    }
    if let Some(m) = media.as_ref().filter(|_| words) {
        cx.ui.g.quiet(r(70.0, cy - 12.0, right - 12.0 - 70.0, 24.0));
        super::lyrics::line(cx, m, r(70.0, 0.0, right - 12.0 - 70.0, IDLE_H));
    }
    // Between its two ends, unless those leave hardly any room.
    cx.ui.g.quiet_to(if to - from > 60.0 && !words { (from + to) / 2.0 } else { w / 2.0 });
    super::season::coming(cx, (from + to) / 2.0, cy);
    if clock_only {
        // Not as far as where the corners are round.
        let gap = gap.max(30.0);
        let b = r(gap, 0.0, right - 6.0 - gap, IDLE_H);
        match cx.v.sending {
            // A transfer takes the place of the scene.
            Some(p) => {
                cx.ui.g.quiet(r(b.cx() - 42.0, cy - 10.0, 84.0, 20.0));
                cx.ui.g.icon(icons::PHONE, b.cx() - 30.0, cy, 21.0, GREEN);
                cx.ui.g.text(&format!("{:.0}%", p * 100.0), r(b.cx() - 14.0, 0.0, 70.0, IDLE_H), St(21.0, 500, false), GREEN, Al::L);
            }
            // A scene needs some room.
            None if cx.c.look.middle == 1 => {
                if let Some((t, st, c)) = says(Bit::Date, cx.s, cx.c) {
                    cx.ui.g.text(&t, r(b.x, 0.0, b.w, IDLE_H), st, c.a(0.75), Al::C);
                }
            }
            None if b.w > 60.0 && cx.c.look.middle == 0 && !super::season::whole(cx.s, cx.c) => super::season::season(cx, b),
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_switched_off_is_gone_from_both_ends() {
        let mut c = Config::default();
        assert!(ends(&c) == (Bit::Time, Bit::Battery));
        (c.look.clock, c.look.battery) = (false, false);
        assert!(ends(&c) == (Bit::None, Bit::None));
        (c.look.left, c.look.right) = (1, 2);
        assert!(ends(&c) == (Bit::Date, Bit::None), "the date is not the clock");
    }
}
