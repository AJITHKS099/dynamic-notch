//! Clock, to-do, weather and battery; then PC stats and a timer; then reminders.

use super::*;
use super::sky;
use crate::media::clock;
use crate::store::Todo;
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
use windows::Win32::System::Time::*;

/// Hour, minute, weekday (0 is Sunday).
pub fn local_time() -> (u16, u16, u16) {
    let t = unsafe { GetLocalTime() };
    (t.wHour, t.wMinute, t.wDayOfWeek)
}
pub fn hm(h: u16, m: u16, h24: bool) -> (String, &'static str) {
    if h24 {
        return (format!("{h:02}:{m:02}"), "");
    }
    (format!("{}:{m:02}", if h % 12 == 0 { 12 } else { h % 12 }), if h < 12 { "AM" } else { "PM" })
}

const CITIES: [(&str, &str); 14] = [
    ("Tokyo", "Tokyo Standard Time"),
    ("London", "GMT Standard Time"),
    ("New York", "Eastern Standard Time"),
    ("San Francisco", "Pacific Standard Time"),
    ("Chicago", "Central Standard Time"),
    ("São Paulo", "E. South America Standard Time"),
    ("Paris", "Romance Standard Time"),
    ("Berlin", "W. Europe Standard Time"),
    ("Dubai", "Arabian Standard Time"),
    ("Mumbai", "India Standard Time"),
    ("Singapore", "Singapore Standard Time"),
    ("Seoul", "Korea Standard Time"),
    ("Sydney", "AUS Eastern Standard Time"),
    ("Auckland", "New Zealand Standard Time"),
];

type Zones = std::collections::HashMap<String, DYNAMIC_TIME_ZONE_INFORMATION>;

/// Every time zone Windows knows. Slow to list, so `main` warms it up in the background.
pub fn zones() -> &'static Zones {
    static ALL: std::sync::OnceLock<Zones> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = Zones::new();
        let mut z = DYNAMIC_TIME_ZONE_INFORMATION::default();
        for i in 0.. {
            if unsafe { EnumDynamicTimeZoneInformation(i, &mut z) } != 0 {
                break;
            }
            let n = z.TimeZoneKeyName;
            let end = n.iter().position(|c| *c == 0).unwrap_or(n.len());
            all.insert(String::from_utf16_lossy(&n[..end]), z);
        }
        all
    })
}

/// Minutes after midnight here, or at the weather's place, and that day's sunrise and sunset.
fn here(s: &Shared, pretend: Option<i32>) -> (i32, (i32, i32)) {
    let (h, m, _) = local_time();
    let m = pretend.unwrap_or(h as i32 * 60 + m as i32);
    // The weather's sun is right for this PC too when both keep the same time.
    match &s.weather {
        Some(Ok(w)) if (there(pretend, w) - m).abs() < 3 => (m, w.sun),
        _ => (m, (375, 1110)),
    }
}
/// The hours to choose from for dimming at night.
pub const NIGHTS: [(i32, i32); 2] = [(21, 7), (23, 7)];
/// How far below the screen's minimum: a little, medium, a lot.
pub const DIMS: [f32; 3] = [0.207, 0.415, 0.622];

fn within(m: i32, (from, to): (i32, i32)) -> bool {
    m >= from || m < to
}
/// Is it time to dim the screen?
pub fn dark(s: &Shared, pretend: Option<i32>, mode: usize) -> bool {
    let (m, (rise, set)) = here(s, pretend);
    match mode {
        0 => false,
        1 => within(m, (set, rise)),
        n => NIGHTS.get(n - 2).is_some_and(|(a, b)| within(m, (a * 60, b * 60))),
    }
}
fn there(pretend: Option<i32>, w: &Weather) -> i32 {
    let utc = crate::clipboard::now() as i64;
    pretend.unwrap_or(((utc + w.offset).rem_euclid(86_400) / 60) as i32)
}

fn world(key: &str) -> Option<(u16, u16)> {
    let z = zones().get(key)?;
    unsafe {
        let (utc, mut out) = (GetSystemTime(), SYSTEMTIME::default());
        SystemTimeToTzSpecificLocalTimeEx(Some(z), &utc, &mut out).ok()?;
        Some((out.wHour, out.wMinute))
    }
}

const A: R = r(30.0, 52.0, 337.0, 134.0);
const B: R = r(383.0, 52.0, 337.0, 134.0);
const C: R = r(30.0, 201.0, 337.0, 134.0);
const D: R = r(383.0, 201.0, 337.0, 134.0);

pub fn draw(cx: &mut Cx) {
    if cx.v.page == 0 {
        in_own_colours(cx, time);
        todo(cx);
        in_own_colours(cx, weather);
        battery(cx);
    } else if cx.v.page == 1 {
        stats(cx);
        timer(cx);
    } else {
        super::reminders::draw(cx);
    }
    // The round button in the middle swaps pages.
    let (x, y) = (375.0, 193.5);
    let h = cx.ui.hit(("page", 0), r(x - 37.0, y - 37.0, 74.0, 74.0));
    let bg = cx.ui.th.bg;
    cx.ui.g.circle(x, y, 40.0, bg);
    cx.ui.g.circle(x, y, 36.0, hex(0x232323).mix(hex(0x383838), h.t));
    cx.ui.g.ring(x, y, 36.0, 1.5, FG.a(0.16));
    cx.ui.g.icon([icons::TIMER, icons::BELL, icons::GRID][cx.v.page % 3], x, y, 29.0, FG);
    if h.clicked {
        cx.v.page = (cx.v.page + 1) % 3;
    }
}

/// The living pictures and the words on them look the same in white mode.
fn in_own_colours(cx: &mut Cx, draw: fn(&mut Cx)) {
    let was = std::mem::replace(&mut cx.ui.g.light, false);
    draw(cx);
    cx.ui.g.light = was;
}

fn time(cx: &mut Cx) {
    let (now, sun) = here(cx.s, cx.v.pretend);
    sky::lake(cx, A, now, sun);
    let (h, m, d) = local_time();
    // Sample pictures show the time their sky has.
    let off = cx.v.pretend.map_or(0, |p| p - (h as i32 * 60 + m as i32));
    let at = |h: u16, m: u16| {
        let t = (h as i32 * 60 + m as i32 + off).rem_euclid(1440) as u16;
        (t / 60, t % 60)
    };
    let (h, m) = at(h, m);
    let (t, ap) = hm(h, m, cx.c.clock24);
    let big = St(46.0, 650, false);
    let w = cx.ui.g.measure(&t, big);
    cx.ui.g.text(&t, r(52.0, 62.0, 200.0, 60.0), big, FG, Al::L);
    cx.ui.g.text(ap, r(60.0 + w, 86.0, 60.0, 30.0), T21, FG.a(0.8), Al::L);
    cx.ui.g.text(["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"][d as usize % 7], r(260.0, 64.0, 85.0, 30.0), T21M, FG, Al::R);
    let (city, key) = CITIES[cx.c.world % CITIES.len()];
    let b = r(40.0, 136.0, 317.0, 40.0);
    let hh = cx.ui.hit(("world", 0), b);
    cx.ui.g.rect(b, 14.0, FG.a(0.06 * hh.t));
    cx.ui.g.icon(icons::GLOBE, 62.0, 156.0, 21.0, FG.a(0.75 + 0.25 * hh.t));
    cx.ui.g.text(city, r(82.0, 136.0, 160.0, 40.0), T21, FG, Al::L);
    if let Some((h, m)) = world(key).map(|(h, m)| at(h, m)) {
        let (t, ap) = hm(h, m, cx.c.clock24);
        cx.ui.g.text(format!("{t} {ap}").trim(), r(220.0, 136.0, 125.0, 40.0), T21, FG, Al::R);
    }
    if hh.clicked {
        cx.c.world = (cx.c.world + 1) % CITIES.len();
    }
}

fn todo(cx: &mut Cx) {
    let all = !cx.c.todos.is_empty() && cx.c.todos.iter().all(|t| t.done);
    sky::ticks(cx, B, all);
    let open = cx.c.todos.iter().filter(|t| !t.done).count();
    cx.ui.g.text(&format!("To do  {open}"), r(406.0, 62.0, 200.0, 36.0), T21M, FG, Al::L);
    let h = cx.ui.hit(("todoadd", 0), r(660.0, 61.0, 40.0, 40.0));
    cx.ui.g.circle(680.0, 81.0, 18.0, FG.a(0.1 + 0.12 * h.t));
    cx.ui.g.icon(icons::PLUS, 680.0, 81.0, 20.0, DIM.mix(FG, h.t));
    let id = ("todofield", 0);
    if h.clicked {
        cx.ui.focus(id, "");
    }
    if cx.ui.focus == Some(id) {
        if let Some(t) = cx.ui.field(id, r(400.0, 112.0, 304.0, 48.0), "") {
            if !t.is_empty() {
                cx.c.todos.insert(0, Todo { text: t, done: false });
                // Ready for the next one.
                cx.ui.focus(id, "");
            }
        }
        return;
    }
    if cx.c.todos.is_empty() {
        cx.ui.g.text("Nothing to do", r(406.0, 112.0, 260.0, 34.0), T21, DIM, Al::L);
        return;
    }
    let area = r(396.0, 103.0, 312.0, 74.0);
    let len = cx.c.todos.len() as f32 * 34.0;
    let off = cx.ui.scroller("todo", area, len, area.h, 34.0);
    cx.ui.g.clip(area);
    let mut gone = None;
    for i in 0..cx.c.todos.len() {
        let b = r(area.x, area.y + i as f32 * 34.0 - off, area.w, 34.0);
        if b.y + b.h < area.y || b.y > area.y + area.h {
            continue;
        }
        let vis = r(b.x, b.y.max(area.y), b.w, (b.y + b.h).min(area.y + area.h) - b.y.max(area.y));
        let h = cx.ui.hit(("todo", i), vis);
        let t = cx.c.todos[i].clone();
        let (x, y) = (b.x + 20.0, b.cy());
        if t.done {
            cx.ui.g.circle(x, y, 10.5, GREEN);
            cx.ui.g.icon(icons::CHECK, x, y, 14.0, DARK);
        } else {
            cx.ui.g.ring(x, y, 10.0, 2.0, DIM.mix(FG, h.t));
        }
        cx.ui.g.text(&t.text, r(b.x + 41.0, b.y, b.w - 75.0, b.h), T21, if t.done { FAINT } else { FG }, Al::L);
        let mut del = false;
        if h.t > 0.0 {
            let k = cx.ui.hit(("todox", i), r(b.x + b.w - 32.0, vis.y, 32.0, vis.h));
            cx.ui.g.icon(icons::CLOSE, b.x + b.w - 16.0, y, 17.0, DIM.mix(FG, k.t).a(h.t));
            if k.clicked {
                (del, gone) = (true, Some(i));
            }
        }
        if h.clicked && !del {
            cx.c.todos[i].done = !t.done;
        }
    }
    cx.ui.g.unclip();
    if let Some(i) = gone {
        cx.c.todos.remove(i);
    }
}

fn weather(cx: &mut Cx) {
    let id = ("cityfield", 0);
    let w = cx.s.weather.clone();
    let h = cx.ui.hit(("weather", 0), C);
    let ok = match &w {
        Some(Ok(w)) if !cx.v.city_edit => w.clone(),
        _ => {
            let (now, sun) = here(cx.s, cx.v.pretend);
            sky::weather(cx, C, now, sun, 2, 20.0);
            let s = match &w {
                Some(Err(e)) => e.as_str(),
                None if !cx.c.city.is_empty() => "Loading weather",
                _ => "Weather",
            };
            cx.ui.g.text(s, r(52.0, 214.0, 260.0, 36.0), T21M, FG, Al::L);
            if cx.v.city_edit {
                if let Some(t) = cx.ui.field(id, r(46.0, 262.0, 305.0, 48.0), "City") {
                    cx.c.city = t.clone();
                    cx.s.weather = None;
                    let _ = cx.cmd.ask.send(Ask::City(t));
                }
                if cx.ui.focus != Some(id) {
                    cx.v.city_edit = false;
                }
            } else {
                cx.ui.g.text(if cx.c.city.is_empty() { "Click to set your city" } else { "Click to change city" }, r(52.0, 280.0, 300.0, 34.0), T20, FG.a(0.8 + 0.2 * h.t), Al::L);
                if h.clicked {
                    cx.v.city_edit = true;
                    cx.ui.focus(id, "");
                }
            }
            return;
        }
    };
    sky::weather(cx, C, there(cx.v.pretend, &ok), ok.sun, ok.code, ok.temp);
    cx.ui.g.text(&format!("{}°", ok.temp.round()), r(50.0, 212.0, 170.0, 66.0), St(52.0, 600, false), FG, Al::L);
    let name = if ok.day && ok.code <= 1 { "Sunny" } else { crate::net::sky(ok.code) };
    cx.ui.g.text(&format!("{name} · {}", ok.place), r(52.0, 294.0, 186.0, 34.0), T20, FG, Al::L);
    cx.ui.g.text(&format!("H {}°  L {}°", ok.hi.round(), ok.lo.round()), r(220.0, 294.0, 125.0, 34.0), T20, FG, Al::R);
    if h.clicked {
        cx.v.city_edit = true;
        cx.ui.focus(id, "");
    }
}

fn battery(cx: &mut Cx) {
    let Some((p, ac)) = cx.s.sys.battery else {
        sky::tank(cx, D, 0.5, true, hex(0x5AA9FF));
        cx.ui.g.icon(icons::BOLT, 418.0, D.cy(), 24.0, FG);
        cx.ui.g.text("This PC runs on mains power", r(440.0, D.y, 268.0, D.h), T20, FG, Al::L);
        return;
    };
    let col = if p <= 20 && !ac { RED } else { GREEN };
    sky::tank(cx, D, p as f32 / 100.0, ac && p < 100, col);
    cx.ui.g.icon(if ac { icons::BOLT } else { icons::BATTERY }, 422.0, D.cy(), 26.0, FG);
    cx.ui.g.text("This PC", r(446.0, D.cy() - 28.0, 130.0, 28.0), T21M, FG, Al::L);
    let what = if !ac { "On battery" } else if p < 100 { "Charging" } else { "Fully charged" };
    cx.ui.g.text(what, r(446.0, D.cy(), 130.0, 26.0), T20, FG.a(0.85), Al::L);
    cx.ui.g.text(&format!("{p}%"), r(560.0, D.y, 138.0, D.h), St(40.0, 600, false), FG, Al::R);
}

fn stats(cx: &mut Cx) {
    let b = r(30.0, 52.0, 337.0, 283.0);
    cx.card(b);
    let s = cx.s.stats.clone();
    let fans = cx.s.fans.clone();
    // The fans take the space below, so the bars move closer together.
    let gap = if fans.is_some() { 50.0 } else { 64.0 };
    cx.ui.g.icon(icons::CPU, 64.0, 82.0, 23.0, FG);
    cx.ui.g.text("PC stats", r(86.0, 64.0, 140.0, 36.0), T21M, FG, Al::L);
    cx.ui.g.text(if s.argus { "Argus" } else { "Windows" }, r(230.0, 64.0, 115.0, 36.0), T19, DIM, Al::R);
    for (i, (name, v, t, col)) in [("CPU", s.cpu, s.cpu_temp, 0x5AA9FF), ("GPU", s.gpu, s.gpu_temp, 0xB58CFF), ("RAM", s.ram, None, 0x35E065)].into_iter().enumerate() {
        let y = if fans.is_some() { 106.0 } else { 116.0 } + i as f32 * gap;
        cx.ui.g.text(name, r(52.0, y, 80.0, 28.0), T21, FG, Al::L);
        let num = v.map_or("–".into(), |v| format!("{}%", v.round()));
        let num = match t {
            Some(t) => format!("{}°   {num}", t.round()),
            None => num,
        };
        // Leaves room for the round button at the right edge.
        let right = if i == 1 || (i == 2 && fans.is_some()) { 318.0 } else { 345.0 };
        cx.ui.g.text(&num, r(right - 180.0, y, 180.0, 28.0), M20, FG, Al::R);
        let w = right - 52.0;
        cx.ui.g.rect(r(52.0, y + 34.0, w, 7.0), 3.5, FG.a(0.13));
        let id = ["scpu", "sgpu", "sram"][i];
        let e = cx.ui.scroll.entry(id).or_insert((0.0, 0.0));
        let to = (v.unwrap_or(0.0) / 100.0).clamp(0.0, 1.0);
        e.0 = crate::anim::ease(e.0, to, 7.0, cx.ui.dt);
        if e.0 != to {
            cx.ui.moving = true;
        }
        let p = e.0;
        if p > 0.0 {
            cx.ui.g.rect(r(52.0, y + 34.0, (w * p).max(7.0), 7.0), 3.5, hex(col));
        }
    }
    if let Some(f) = fans {
        return fan_row(cx, f);
    }
    // Many PCs keep the processor's temperature from ordinary programs.
    if s.argus || s.cpu.is_none() || s.cpu_temp.is_some() {
        return;
    }
    let line = r(52.0, 303.0, 300.0, 26.0);
    if s.has_argus {
        let h = cx.ui.hit(("argus", 0), r(48.0, 300.0, 300.0, 30.0));
        cx.ui.g.text("Open Argus for the CPU temperature", line, St(17.0, 400, false), DIM.mix(FG, h.t), Al::L);
        if h.clicked {
            cx.act.push(Action::Open(crate::stats::exe().to_string_lossy().into_owned()));
        }
    } else {
        cx.ui.g.text("CPU temperature: not shared by this PC", line, St(17.0, 400, false), DIM, Al::L);
    }
}

fn fan_row(cx: &mut Cx, f: crate::fans::Fans) {
    let failed = f.failed.is_some();
    let note = match f.rpm {
        _ if failed => "not changed".into(),
        _ if f.busy => "changing…".into(),
        Some(n) => format!("{n} rpm"),
        None => String::new(),
    };
    cx.ui.g.text("Fans", r(52.0, 247.0, 60.0, 28.0), T21, FG, Al::L);
    cx.ui.g.text(&note, r(165.0, 247.0, 180.0, 28.0), if failed { T19 } else { M20 }, if failed { RED } else { FG }, Al::R);
    let modes = f.maker.modes();
    let w = 293.0 / modes.len() as f32;
    cx.ui.g.rect(r(52.0, 276.0, 293.0, 32.0), 16.0, FG.a(0.09));
    cx.ui.g.text("Experimental. May not work on every laptop.", r(52.0, 310.0, 293.0, 20.0), St(14.5, 400, false), DIM, Al::L);
    for (i, name) in modes.iter().enumerate() {
        let b = r(52.0 + w * i as f32, 276.0, w, 32.0);
        let h = cx.ui.hit(("fan", i), b);
        let on = f.mode == Some(i);
        if on || h.t > 0.0 {
            cx.ui.g.rect(b.inset(3.0), 13.0, if on { FG } else { FG.a(0.12 * h.t) });
        }
        cx.ui.g.text(name, b, St(17.0, 500, false), if on { DARK } else { DIM.mix(FG, h.t) }, Al::C);
        if h.clicked && !f.busy {
            let _ = cx.cmd.fans.send(i);
            crate::log::count("fan mode", i as i64);
        }
    }
}

fn timer(cx: &mut Cx) {
    let b = r(383.0, 52.0, 337.0, 283.0);
    let rang = cx.v.timer_rang.is_some_and(|t| cx.ui.now - t < 30.0);
    let left = cx.v.timer.map(|(end, _)| (end - cx.ui.now).max(0.0)).zip(cx.v.timer).map(|(l, (_, total))| (l as f32, (l / total) as f32));
    sky::dial(cx, b, left, rang && left.is_none());
    cx.ui.g.icon(icons::TIMER, 421.0, 82.0, 23.0, FG);
    cx.ui.g.text("Timer", r(443.0, 64.0, 140.0, 36.0), T21M, FG, Al::L);
    let big = St(58.0, 500, true);
    let mid = r(b.x + 20.0, 116.0, b.w - 20.0, 84.0);
    if let Some((end, total)) = cx.v.timer {
        let left = (end - cx.ui.now).max(0.0);
        cx.ui.g.text(&clock(left.ceil()), mid, big, hex(0xFFB340), Al::C);
        let t = r(430.0, 212.0, 260.0, 7.0);
        cx.ui.g.rect(t, 3.5, FG.a(0.13));
        cx.ui.g.rect(r(t.x, t.y, (t.w * (left / total) as f32).max(7.0), 7.0), 3.5, hex(0xFFB340));
        if cx.ui.pill(("tplus", 0), r(420.0, 262.0, 130.0, 48.0), "+1 min", false, T21) {
            cx.v.timer = Some((end + 60.0, total + 60.0));
        }
        if cx.ui.pill(("tstop", 0), r(564.0, 262.0, 130.0, 48.0), "Stop", true, T21) {
            cx.v.timer = None;
        }
        return;
    }
    if rang {
        cx.ui.g.text("Time's up", mid, St(40.0, 600, false), hex(0xFFB340), Al::C);
    } else {
        cx.ui.g.text("0:00", mid, big, DIM, Al::C);
    }
    for (i, m) in [1, 5, 10, 15, 25, 60].into_iter().enumerate() {
        let q = r(418.0 + 94.0 * (i % 3) as f32, 218.0 + 54.0 * (i / 3) as f32, 86.0, 44.0);
        if cx.ui.pill(("tset", i), q, &format!("{m} min"), false, T20) {
            let s = m as f64 * 60.0;
            cx.v.timer = Some((cx.ui.now + s, s));
            cx.v.timer_rang = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn night_runs_across_midnight() {
        let s = Shared::default();
        let at = |mode, h: i32, m: i32| dark(&s, Some(h * 60 + m), mode);
        assert!(!at(0, 2, 0), "off");
        assert!(at(1, 18, 30) && at(1, 6, 14) && !at(1, 6, 15) && !at(1, 18, 29), "no city: a usual day");
        assert!(at(2, 21, 0) && at(2, 0, 0) && at(2, 6, 59) && !at(2, 7, 0) && !at(2, 20, 59));
        assert!(at(3, 23, 0) && !at(3, 22, 59) && !at(9, 23, 0));
    }

    #[test]
    fn hours() {
        assert_eq!(hm(0, 5, false), ("12:05".into(), "AM"));
        assert_eq!(hm(12, 0, false), ("12:00".into(), "PM"));
        assert_eq!(hm(19, 5, false), ("7:05".into(), "PM"));
        assert_eq!(hm(7, 5, true), ("07:05".into(), ""));
    }
    #[test]
    fn every_listed_city_has_a_clock() {
        for (c, k) in CITIES {
            assert!(world(k).is_some(), "{c}");
        }
    }
}
