//! Third widgets page: write a reminder on the left, what is coming on the right.

use super::*;
use crate::remind::{self, Repeat};

const AMBER: Col = hex(0xFFB340);
const SNOOZE: i64 = 600;

pub fn draw(cx: &mut Cx) {
    let now = remind::now();
    let left = r(30.0, 52.0, 337.0, 283.0);
    cx.card(left);
    let ringing = cx.c.reminders.iter().enumerate().filter(|(_, r)| r.due <= now).min_by_key(|(_, r)| r.due).map(|(i, _)| i);
    match ringing {
        Some(i) => ring(cx, i, now),
        None => write(cx, now),
    }
    list(cx, now);
}

fn ring(cx: &mut Cx, i: usize, now: i64) {
    let it = cx.c.reminders[i].clone();
    let more = cx.c.reminders.iter().filter(|r| r.due <= now).count() - 1;
    let b = r(30.0, 52.0, 337.0, 283.0);
    cx.ui.g.rect(b, 28.0, AMBER.a(0.08));
    cx.ui.g.stroke(b.inset(1.0), 28.0, 2.0, AMBER.a(0.7));
    cx.ui.g.icon(icons::BELL, 68.0, 84.0, 25.0, AMBER);
    cx.ui.g.text(&remind::say(it.at, Repeat::Never, now, cx.c.clock24), r(92.0, 66.0, 190.0, 36.0), T21M, AMBER, Al::L);
    if more > 0 {
        cx.ui.g.text(&format!("+{more}"), r(280.0, 66.0, 66.0, 36.0), T21M, DIM, Al::R);
    }
    cx.ui.g.para(&it.text, r(54.0, 114.0, 270.0, 112.0), St(27.0, 600, false), FG);
    if cx.ui.pill(("rsnooze", 0), r(50.0, 270.0, 150.0, 48.0), "Snooze 10 min", false, T20) {
        cx.c.reminders[i].due = now + SNOOZE;
    }
    if cx.ui.pill(("rdone", 0), r(210.0, 270.0, 124.0, 48.0), "Done", true, T21) && cx.c.reminders[i].done(now) {
        cx.c.reminders.remove(i);
    }
}

fn write(cx: &mut Cx, now: i64) {
    cx.ui.g.icon(icons::BELL, 66.0, 82.0, 23.0, FG);
    cx.ui.g.text("Reminders", r(90.0, 64.0, 200.0, 36.0), T21M, FG, Al::L);
    let id = ("remindfield", 0);
    let typing = cx.ui.focus == Some(id);
    if !typing {
        cx.ui.g.stroke(r(48.0, 112.0, 301.0, 50.0).inset(-0.75), 17.0, 1.5, FG.a(0.14));
    }
    let found = |s: &str| remind::parse(s, now);
    if let Some(s) = cx.ui.field(id, r(48.0, 112.0, 301.0, 50.0), "Call mum at 6 pm") {
        match found(&s) {
            Some(it) => {
                cx.c.reminders.push(it);
                cx.c.reminders.sort_by_key(|r| r.due);
            }
            // Keep the words so only the time needs adding.
            None if !s.is_empty() => {
                cx.ui.focus(id, &(s + " "));
                cx.v.no_time = true;
            }
            None => {}
        }
        return;
    }
    let buf = cx.ui.focus_buf.clone();
    let area = r(52.0, 172.0, 270.0, 30.0);
    if typing && !buf.trim().is_empty() {
        match found(&buf) {
            Some(it) => {
                cx.v.no_time = false;
                cx.ui.g.text(&remind::say(it.at, it.repeat, now, cx.c.clock24), area, T20, AMBER, Al::L);
            }
            None => cx.ui.g.text("Add a time, like at 6 pm", area, T20, if cx.v.no_time { RED } else { DIM }, Al::L),
        }
        return;
    }
    cx.ui.g.para("Add a time in plain words: in 20 min, tomorrow at 9, every weekday at 8:30 am.", r(52.0, 174.0, 262.0, 90.0), T19, FAINT);
    for (i, (name, wait)) in [("10 min", 600), ("30 min", 1800), ("1 hour", 3600)].into_iter().enumerate() {
        if cx.ui.pill(("rquick", i), r(48.0 + 97.0 * i as f32, 276.0, 90.0, 44.0), name, false, T20) {
            cx.c.reminders.push(remind::Reminder { text: "Reminder".into(), at: now + wait, due: now + wait, repeat: Repeat::Never });
            cx.c.reminders.sort_by_key(|r| r.due);
        }
    }
}

fn list(cx: &mut Cx, now: i64) {
    let b = r(383.0, 52.0, 337.0, 283.0);
    cx.card(b);
    let next: Vec<usize> = (0..cx.c.reminders.len()).filter(|i| cx.c.reminders[*i].due > now).collect();
    cx.ui.g.text("Coming up", r(424.0, 64.0, 200.0, 36.0), T21M, FG, Al::L);
    cx.ui.g.text(&next.len().to_string(), r(600.0, 64.0, 98.0, 36.0), T21M, DIM, Al::R);
    if next.is_empty() {
        cx.ui.g.text("Nothing to remember", r(424.0, 170.0, 280.0, 44.0), T21, FAINT, Al::L);
        return;
    }
    let area = r(396.0, 106.0, 312.0, 216.0);
    let off = cx.ui.scroller("remind", area, next.len() as f32 * 54.0, area.h, 54.0);
    cx.ui.g.clip(area);
    let mut gone = None;
    for (row, &i) in next.iter().enumerate() {
        let b = r(area.x, area.y + row as f32 * 54.0 - off, area.w, 54.0);
        let top = b.y.max(area.y);
        let vis = r(b.x, top, b.w, (b.y + b.h).min(area.y + area.h) - top);
        if vis.h <= 0.0 {
            continue;
        }
        let h = cx.ui.hit(("remind", i), vis);
        let it = cx.c.reminders[i].clone();
        // The round button in the middle covers part of these rows' left edge.
        let x = 424.0;
        cx.ui.g.text(&it.text, r(x, b.y + 1.0, 246.0, 28.0), T21, FG, Al::L);
        let when = if it.due == it.at { remind::say(it.at, it.repeat, now, cx.c.clock24) } else { format!("Snoozed, {}", remind::say(it.due, Repeat::Never, now, cx.c.clock24)) };
        cx.ui.g.text(&when, r(x, b.y + 26.0, 246.0, 22.0), St(17.0, 400, false), DIM, Al::L);
        if h.t > 0.0 {
            let k = cx.ui.hit(("remindx", i), r(b.x + b.w - 36.0, vis.y, 36.0, vis.h));
            cx.ui.g.icon(icons::CLOSE, b.x + b.w - 18.0, b.y + 26.0, 18.0, DIM.mix(FG, k.t).a(h.t));
            if k.clicked {
                gone = Some(i);
            }
        }
    }
    cx.ui.g.unclip();
    if let Some(i) = gone {
        cx.c.reminders.remove(i);
    }
}
