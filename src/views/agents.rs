//! The agents tab: who needs you, what is working and what is done.

use super::*;
use crate::agents::{now_ms, Agent, Kind as Maker, Mood};
use std::f32::consts::TAU;

const AMBER: Col = hex(0xFFB340);
const SKY: Col = hex(0x7CC8FF);
const CORAL: Col = hex(0xE07A5A);
const ROW: f32 = 89.0;
const TOP: f32 = 95.0;
const VIEW: f32 = ROW * 3.0 - 11.0;

fn tint(m: Mood) -> Col {
    match m {
        Mood::Needs => AMBER,
        Mood::Works => SKY,
        Mood::Done => GREEN,
    }
}

fn brand(k: Maker) -> Col {
    match k {
        Maker::Claude => CORAL,
        Maker::Codex => hex(0x4FD1A5),
        Maker::Antigravity => hex(0x6EA0FF),
    }
}
/// The agent's sign. 1 is its size in the list.
pub fn mark(cx: &mut Cx, k: Maker, x: f32, y: f32, z: f32) {
    let c = brand(k);
    match k {
        Maker::Claude => {
            for j in 0..6 {
                let (s, co) = (j as f32 / 6.0 * TAU + 0.26).sin_cos();
                cx.ui.g.line(&[(x + co * 3.0 * z, y + s * 3.0 * z), (x + co * 15.0 * z, y + s * 15.0 * z)], 3.4 * z, c);
            }
        }
        Maker::Codex => cx.ui.g.icon(icons::TERMINAL, x, y, 30.0 * z, c),
        // An arch that takes off.
        Maker::Antigravity => {
            let p: Vec<_> = (0..=24).map(|i| i as f32 / 12.0 - 1.0).map(|t| (x + t * 14.0 * z, y + (t.abs().powf(2.4) * 25.0 - 12.0) * z)).collect();
            cx.ui.g.line(&p, 4.4 * z, c);
        }
    }
}

fn ago(ms: u64) -> String {
    match ms / 1000 {
        s @ 0..=59 => format!("{s}s"),
        s @ 60..=3599 => format!("{}m", s / 60),
        s => format!("{}h", s / 3600),
    }
}

pub fn listed(cx: &Cx) -> Vec<Agent> {
    cx.s.agents.iter().filter(|a| a.mood != Mood::Done || !cx.v.cleared.contains(&(a.id.clone(), a.since))).cloned().collect()
}

pub fn draw(cx: &mut Cx) {
    let list = listed(cx);
    let count = |m| list.iter().filter(|a| a.mood == m).count();
    let mut x = 29.0;
    for (m, word) in [(Mood::Needs, "needs you"), (Mood::Works, "working"), (Mood::Done, "done")] {
        let n = count(m);
        if n == 0 {
            continue;
        }
        let word = if m == Mood::Needs && n > 1 { "need you" } else { word };
        let s = format!("{n} {word}");
        let w = cx.ui.g.measure(&s, T21M) + 43.0;
        let b = r(x, 50.0, w, 36.0);
        cx.ui.g.rect(b, 18.0, tint(m).a(0.13));
        cx.ui.g.circle(b.x + 17.0, b.cy(), 5.5, tint(m));
        cx.ui.g.text(&s, r(b.x + 29.0, b.y, w, b.h), T21M, tint(m).mix(FG, 0.25), Al::L);
        x += w + 10.0;
    }
    if list.is_empty() {
        let b = r(29.0, 56.0, 692.0, 290.0);
        cx.card(b);
        cx.ui.g.icon(icons::TERMINAL, b.cx(), b.cy() - 34.0, 40.0, DIM);
        cx.ui.g.text("No agents running", r(b.x, b.cy() + 2.0, b.w, 32.0), T21M, FG, Al::C);
        cx.ui.g.text("Start Claude Code, Codex or Antigravity and it shows up here", r(b.x, b.cy() + 32.0, b.w, 30.0), T20, DIM, Al::C);
        return;
    }
    if count(Mood::Done) > 0 {
        let h = cx.ui.hit(("aclear", 0), r(640.0, 48.0, 84.0, 41.0));
        cx.ui.g.text("Clear", r(620.0, 48.0, 86.0, 41.0), T21, DIM.mix(FG, h.t), Al::R);
        if h.clicked {
            cx.v.cleared = list.iter().filter(|a| a.mood == Mood::Done).map(|a| (a.id.clone(), a.since)).chain(std::mem::take(&mut cx.v.cleared)).take(200).collect();
        }
    }
    let area = r(16.0, TOP - 4.0, 718.0, VIEW + 14.0);
    let off = cx.ui.scroller("agents", area, list.len() as f32 * ROW - 11.0, VIEW, ROW);
    if list.len() > 3 {
        let first = (off / ROW).round() as usize + 1;
        cx.ui.g.text(&format!("{first}–{} of {}", (first + 2).min(list.len()), list.len()), r(x + 6.0, 50.0, 160.0, 36.0), T21M, FG.a(0.85), Al::L);
    }
    cx.ui.g.clip(area);
    let now = now_ms();
    for (i, a) in list.iter().enumerate() {
        let b = r(29.0, TOP + i as f32 * ROW - off, 692.0, ROW - 11.0);
        if b.y + b.h > area.y && b.y < area.y + area.h {
            row(cx, i, a, b, area, now);
        }
    }
    cx.ui.g.unclip();
}

fn row(cx: &mut Cx, i: usize, a: &Agent, b: R, area: R, now: u64) {
    let c = tint(a.mood);
    let on_screen = area.has(cx.ui.inp.x, cx.ui.inp.y);
    let h = cx.ui.hit(("agent", i), if on_screen { b } else { r(0.0, 0.0, 0.0, 0.0) });
    let bg = cx.ui.th.bg;
    let card = cx.ui.th.card;
    let brand = brand(a.kind);
    cx.ui.g.rect(b, 18.0, card.a(0.75).mix(FG, 0.05 * h.t));
    if a.mood == Mood::Needs {
        cx.ui.g.rect(b, 18.0, AMBER.a(0.07));
        cx.ui.g.stroke(b.inset(1.0), 18.0, 2.0, AMBER.a(0.85));
    }
    // The agent's mark, framed in the colour of its state.
    let k = r(b.x + 8.0, b.y + 7.0, 64.0, 64.0);
    cx.ui.g.rect(k, 15.0, brand.a(0.1));
    mark(cx, a.kind, k.cx(), k.cy(), 1.0);
    if a.mood == Mood::Works {
        cx.ui.g.stroke(k.inset(1.25), 15.0, 2.5, brand.a(0.18));
        // A bright stretch runs around the frame.
        let head = cx.ui.beat * 0.55;
        let pts: Vec<_> = (0..=12).map(|j| around(k.inset(1.25), 14.0, head - j as f32 * 0.02)).collect();
        for (j, w) in pts.windows(2).enumerate() {
            cx.ui.g.line(w, 2.5, brand.mix(FG, 0.3).a(1.0 - j as f32 / 12.0));
        }
        // And a glint along the bottom edge.
        let p = (cx.ui.beat * 0.38).fract();
        let x = b.x + 18.0 + (b.w - 36.0) * p;
        let fade = brand.a(0.9 * (p * std::f32::consts::PI).sin());
        let half = 90.0f32.min(x - b.x - 18.0).min(b.x + b.w - 18.0 - x).max(1.0);
        cx.ui.g.gradient(r(x - half, b.y + b.h - 2.0, half * 2.0, 2.0), 1.0, (x - half, 0.0), (x + half, 0.0), &[(0.0, brand.a(0.0)), (0.5, fade), (1.0, brand.a(0.0))]);
        cx.ui.live(b.inset(-1.0));
    } else {
        cx.ui.g.stroke(k.inset(1.25), 15.0, 2.5, c.a(0.9));
        let (x, y) = (k.x + k.w - 3.0, k.y + k.h - 3.0);
        cx.ui.g.circle(x, y, 14.5, bg);
        cx.ui.g.circle(x, y, 11.5, c);
        if a.mood == Mood::Needs {
            cx.ui.g.rect(r(x - 1.3, y - 6.5, 2.6, 8.0), 1.3, bg);
            cx.ui.g.circle(x, y + 4.7, 1.6, bg);
        } else {
            cx.ui.g.icon(icons::CHECK, x, y, 15.0, bg);
        }
    }
    let title = St(23.0, 450, false);
    let age = ago(now.saturating_sub(a.since));
    let right = b.x + b.w - 19.0;
    let aw = cx.ui.g.measure(&age, M20);
    cx.ui.g.text(&age, r(right - 90.0, b.y + 8.0, 90.0, 30.0), M20, FG.a(0.75), Al::R);
    let x = b.x + 88.0;
    cx.ui.g.text_fade(&a.title, r(x, b.y + 7.0, right - aw - 16.0 - x, 32.0), title, FG);
    let pw = cx.ui.g.measure(&a.project, T20).min(230.0);
    cx.ui.g.text(&a.project, r(right - pw, b.y + 38.0, pw + 1.0, 30.0), T20, FG.a(0.75), Al::R);
    cx.ui.g.icon(icons::FOLDER, right - pw - 17.0, b.y + 53.0, 18.0, FG.a(0.35));
    let col = match a.mood {
        Mood::Needs => AMBER,
        Mood::Works => brand.mix(FG, 0.2),
        Mood::Done => GREEN,
    };
    let said = match (&a.detail.1, a.mood) {
        (s, _) if !s.is_empty() => s.clone(),
        _ if now.saturating_sub(a.since) < 60_000 => "Finished just now".into(),
        _ => "Finished".into(),
    };
    cx.ui.g.icon(a.detail.0, x + 9.0, b.y + 53.0, 19.0, col);
    cx.ui.g.text_fade(&said, r(x + 27.0, b.y + 38.0, right - pw - 40.0 - x - 27.0, 30.0), T20, col);
    if h.clicked {
        let _ = cx.cmd.chore.send(crate::watch::Chore::Show(a.kind, a.pid));
        cx.act.push(Action::Collapse);
    }
}

/// The point a fraction `t` of the way round a rounded square.
fn around(b: R, rad: f32, t: f32) -> (f32, f32) {
    let (side, arc) = (b.w - 2.0 * rad, rad * TAU / 4.0);
    let mut d = t.rem_euclid(1.0) * 4.0 * (side + arc);
    let mut n = 0;
    while d > side + arc && n < 3 {
        d -= side + arc;
        n += 1;
    }
    // Along the top, then the corner after it; turned a quarter for each side.
    let h = b.w / 2.0;
    let (x, y) = if d < side { (d - side / 2.0, -h) } else { ((side / 2.0) + ((d - side) / rad).sin() * rad, -h + rad - ((d - side) / rad).cos() * rad) };
    let (x, y) = match n {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        _ => (y, -x),
    };
    (b.cx() + x, b.cy() + y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_path_is_unbroken() {
        let b = r(0.0, 0.0, 64.0, 64.0);
        let mut last = around(b, 14.0, 0.0);
        for i in 1..=1000 {
            let p = around(b, 14.0, i as f32 / 1000.0);
            assert!((p.0 - last.0).hypot(p.1 - last.1) < 0.4, "jump at {i}");
            assert!(p.0 > -0.01 && p.0 < 64.01 && p.1 > -0.01 && p.1 < 64.01);
            last = p;
        }
    }

    #[test]
    fn ages() {
        assert_eq!([ago(0), ago(20_000), ago(60_000), ago(7_300_000)], ["0s", "20s", "1m", "2h"]);
    }
}
