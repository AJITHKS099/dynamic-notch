//! Reminders typed as plain words. Times are local wall-clock seconds, so 9:00 stays 9:00 all year.

use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToFileTime};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub enum Repeat {
    #[default]
    Never,
    Daily,
    Weekdays,
    Weekly,
}
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Reminder {
    pub text: String,
    /// When it is meant for.
    pub at: i64,
    /// When it next rings: later than `at` after a snooze.
    pub due: i64,
    #[serde(default)]
    pub repeat: Repeat,
}

const DAY: i64 = 86_400;

pub fn now() -> i64 {
    let mut f = FILETIME::default();
    let _ = unsafe { SystemTimeToFileTime(&GetLocalTime(), &mut f) };
    (((f.dwHighDateTime as i64) << 32) | f.dwLowDateTime as i64) / 10_000_000
}
/// 0 is Sunday. The count starts at 1 January 1601, a Monday.
fn weekday(t: i64) -> i64 {
    (t.div_euclid(DAY) + 1) % 7
}

impl Reminder {
    /// Finished with this time: moves on to the next one, or says it can go.
    pub fn done(&mut self, now: i64) -> bool {
        if self.repeat == Repeat::Never {
            return true;
        }
        let week = self.repeat == Repeat::Weekly;
        while self.at <= now || (self.repeat == Repeat::Weekdays && matches!(weekday(self.at), 0 | 6)) {
            self.at += if week { 7 * DAY } else { DAY };
        }
        self.due = self.at;
        false
    }
}

/// "Today 6:00 PM", "Fri 9:00", "Every day 7:30 AM".
pub fn say(at: i64, repeat: Repeat, now: i64, h24: bool) -> String {
    let s = at.rem_euclid(DAY);
    let (t, ap) = crate::views::hm((s / 3600) as u16, (s / 60 % 60) as u16, h24);
    let name = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][weekday(at) as usize];
    let day = match (repeat, at.div_euclid(DAY) - now.div_euclid(DAY)) {
        (Repeat::Daily, _) => "Every day".into(),
        (Repeat::Weekdays, _) => "Weekdays".into(),
        (Repeat::Weekly, _) => format!("Every {name}"),
        (_, 0) => "Today".into(),
        (_, 1) => "Tomorrow".into(),
        (_, -1) => "Yesterday".into(),
        (_, 2..=6) => name.to_string(),
        _ => {
            let f = (at * 10_000_000) as u64;
            let mut d = SYSTEMTIME::default();
            let _ = unsafe { FileTimeToSystemTime(&FILETIME { dwLowDateTime: f as u32, dwHighDateTime: (f >> 32) as u32 }, &mut d) };
            let m = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][(d.wMonth.clamp(1, 12) - 1) as usize];
            format!("{} {m}", d.wDay)
        }
    };
    format!("{day} {t} {ap}").trim_end().to_string()
}

/// Hours and minutes, and whether the half of the day is certain.
fn clock(w: &str, next: Option<&str>) -> Option<(i64, i64, bool, usize)> {
    let half = |s: &str| match s {
        "am" | "a.m." | "a.m" => Some(0),
        "pm" | "p.m." | "p.m" => Some(12),
        _ => None,
    };
    if w == "noon" || w == "midnight" {
        return Some((if w == "noon" { 12 } else { 0 }, 0, true, 1));
    }
    let end = w.find(|c: char| !c.is_ascii_digit() && c != ':' && c != '.').unwrap_or(w.len());
    let (num, tail) = w.split_at(end);
    let (num, tail) = if num.ends_with('.') { (&num[..num.len() - 1], &w[num.len() - 1..]) } else { (num, tail) };
    let (h, m) = num.split_once([':', '.']).unwrap_or((num, "0"));
    if num.contains([':', '.']) && m.len() != 2 {
        return None;
    }
    let (h, m) = (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?);
    let (ap, used) = if tail.is_empty() { next.and_then(half).map_or((None, 1), |a| (Some(a), 2)) } else { (Some(half(tail)?), 1) };
    match ap {
        _ if m > 59 => None,
        Some(a) => (1..=12).contains(&h).then_some((h % 12 + a, m, true, used)),
        None => (h < 24).then_some((h, m, h > 12 || h == 0 || (num.len() == 5 && h < 10), used)),
    }
}

/// Finds the time in what was typed; the rest is what to be reminded of.
pub fn parse(s: &str, now: i64) -> Option<Reminder> {
    let words: Vec<&str> = s.split_whitespace().collect();
    let low: Vec<String> = words.iter().map(|w| w.to_lowercase().trim_end_matches([',', ';', '!']).to_string()).collect();
    let at = |i: usize| low.get(i).map(|s| s.as_str());
    let mut keep = vec![true; words.len()];
    let (mut time, mut day, mut wait, mut repeat) = (None, None, None, Repeat::Never);
    let name = |w: &str| ["sun", "mon", "tue", "wed", "thu", "fri", "sat"].iter().position(|d| w == *d || (w.len() > 5 && w.strip_suffix("day").is_some_and(|x| x.starts_with(d)))).map(|d| d as i64);
    let mut i = 0;
    while i < words.len() {
        let w = low[i].as_str();
        let mut used = 0;
        if w == "in" && wait.is_none() {
            let (n, k) = match (at(i + 1), at(i + 2)) {
                (Some("half"), Some("an" | "a")) => (Some(0.5), 3),
                (Some("a" | "an" | "one"), _) => (Some(1.0), 2),
                (Some(x), _) => match x.find(|c: char| c.is_alphabetic()) {
                    Some(j) if j > 0 => (x[..j].parse::<f64>().ok(), 1),
                    _ => (x.parse().ok(), 2),
                },
                _ => (None, 0),
            };
            let unit = at(i + k).map(|u| u.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.'));
            let secs = match unit {
                Some("m" | "min" | "mins" | "minute" | "minutes") => 60.0,
                Some("h" | "hr" | "hrs" | "hour" | "hours") => 3600.0,
                Some("d" | "day" | "days") => 86400.0,
                Some("week" | "weeks") => 7.0 * 86400.0,
                _ => 0.0,
            };
            if let Some(n) = n.filter(|n| secs > 0.0 && *n > 0.0 && n * secs < 400.0 * 86400.0) {
                wait = Some((n * secs) as i64);
                used = k + 1;
            }
        } else if matches!(w, "every" | "each") {
            used = 2;
            match at(i + 1) {
                Some("day" | "morning" | "evening" | "night") => repeat = Repeat::Daily,
                Some("weekday" | "workday") => repeat = Repeat::Weekdays,
                Some(d) if name(d.trim_end_matches('s')).or(name(d)).is_some() => {
                    repeat = Repeat::Weekly;
                    day = name(d.trim_end_matches('s')).or(name(d)).map(|d| (d, true));
                }
                _ => used = 0,
            }
        } else if matches!(w, "daily" | "everyday") {
            (repeat, used) = (Repeat::Daily, 1);
        } else if matches!(w, "today" | "tonight" | "tomorrow") {
            day = Some((if w == "tomorrow" { 1 } else { 0 }, false));
            if w == "tonight" && time.is_none() {
                time = Some((20, 0, true, false));
            }
            used = 1;
        } else if matches!(w, "on" | "next" | "this") && at(i + 1).and_then(name).is_some() {
            day = at(i + 1).and_then(name).map(|d| (d, true));
            used = 2;
        } else if let Some(d) = name(w).filter(|_| w.len() > 3 && day.is_none()) {
            (day, used) = (Some((d, true)), 1);
        } else {
            let lead = (w == "at" || w == "@" || w == "by") as usize;
            // A bare number is only a time after "at"; "6pm" and "18:30" speak for themselves.
            if let Some((h, m, sure, k)) = at(i + lead).and_then(|w| clock(w, at(i + lead + 1))) {
                if lead == 1 || k == 2 || low[i].contains(':') || low[i].ends_with('m') || low[i].starts_with(['n']) || low[i] == "midnight" {
                    time = Some((h, m, sure, true));
                    used = lead + k;
                }
            }
        }
        for k in keep.iter_mut().skip(i).take(used) {
            *k = false;
        }
        i += used.max(1);
    }
    let text: Vec<_> = words.iter().zip(&keep).filter(|(_, k)| **k).map(|(w, _)| *w).collect();
    let text = text.join(" ");
    let text = text.strip_prefix("remind me to ").or(text.strip_prefix("Remind me to ")).unwrap_or(&text).trim();
    let text = if text.is_empty() { "Reminder".to_string() } else { text.to_string() };
    let make = |at| Some(Reminder { text: text.clone(), at, due: at, repeat });
    if let Some(w) = wait {
        return make(now + w);
    }
    if time.is_none() && day.is_none() && repeat == Repeat::Never {
        return None;
    }
    let today = now.div_euclid(DAY) * DAY;
    let (h, m, sure, _) = time.unwrap_or((9, 0, true, false));
    let mut t = today + h * 3600 + m * 60;
    match day {
        // A named weekday is the next one still to come.
        Some((d, true)) => {
            t += (d - weekday(now)).rem_euclid(7) * DAY;
            if !sure && h < 7 {
                t += 12 * 3600;
            }
            if t <= now {
                t += 7 * DAY;
            }
        }
        Some((n, false)) => {
            t += n * DAY;
            // "Tomorrow at 6" could be either; before seven, evening is likelier.
            if !sure && ((n > 0 && h < 7) || (n == 0 && t <= now && h < 12)) {
                t += 12 * 3600;
            }
            if t <= now {
                t += DAY;
            }
        }
        None => {
            // "At 6" is whichever six comes first, but not in the middle of the night.
            let step = if sure || h > 12 { DAY } else { DAY / 2 };
            while t <= now || (step < DAY && t.rem_euclid(DAY) < 7 * 3600) {
                t += step;
            }
        }
    }
    while repeat == Repeat::Weekdays && matches!(weekday(t), 0 | 6) {
        t += DAY;
    }
    make(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekdays_match_windows() {
        let d = unsafe { GetLocalTime() };
        assert_eq!(weekday(now()), d.wDayOfWeek as i64);
    }

    #[test]
    fn plain_words() {
        // A Wednesday, 14:00.
        let base = (0..7).map(|d| 153_000 * DAY + d * DAY).find(|t| weekday(*t) == 3).unwrap();
        let now = base + 14 * 3600;
        for (s, text, want) in [
            ("call mum at 6 pm", "call mum", "Today 18:00"),
            ("call mum at 6", "call mum", "Today 18:00"),
            ("call mum at 1", "call mum", "Tomorrow 13:00"),
            ("call mum at 9", "call mum", "Today 21:00"),
            ("call mum at 12", "call mum", "Tomorrow 12:00"),
            ("6:30pm gym", "gym", "Today 18:30"),
            ("stand up in 20 min", "stand up", "Today 14:20"),
            ("tea in 5m", "tea", "Today 14:05"),
            ("in half an hour check oven", "check oven", "Today 14:30"),
            ("in an hour leave", "leave", "Today 15:00"),
            ("in 1.5 hours leave", "leave", "Today 15:30"),
            ("pay rent tomorrow", "pay rent", "Tomorrow 09:00"),
            ("pay rent tomorrow at 6", "pay rent", "Tomorrow 18:00"),
            ("dentist on friday at 10:15", "dentist", "Fri 10:15"),
            ("dentist Wednesday 1pm", "dentist", "30 Dec 13:00"),
            ("standup every weekday at 9:30 am", "standup", "Weekdays 09:30"),
            ("water plants every day at 8am", "water plants", "Every day 08:00"),
            ("bins every monday at 7 pm", "bins", "Every Mon 19:00"),
            ("Remind me to buy 6 eggs at noon", "buy 6 eggs", "Tomorrow 12:00"),
            ("film tonight", "film", "Today 20:00"),
            ("at 18:45", "Reminder", "Today 18:45"),
            ("meet Sam at the cafe at 5 p.m.", "meet Sam at the cafe", "Today 17:00"),
        ] {
            let r = parse(s, now).unwrap_or_else(|| panic!("{s}"));
            let said = say(r.at, r.repeat, now, true);
            assert_eq!(r.text, text, "{s}");
            if !want.starts_with("30 Dec") {
                assert_eq!(said, want, "{s}");
            } else {
                assert_eq!(r.at, base + 7 * DAY + 13 * 3600);
            }
            assert!(r.at > now, "{s}");
        }
        let late = parse("wake at 9", base + 22 * 3600).unwrap();
        assert_eq!(say(late.at, late.repeat, base + 22 * 3600, true), "Tomorrow 09:00");
        for s in ["", "buy 6 eggs", "call mum", "at the cafe", "in the garden", "at 25", "at 6:7", "sun cream", "in 0 min", "żółć ęą"] {
            assert_eq!(parse(s, now), None, "{s}");
        }
    }

    #[test]
    fn repeats_move_on_and_snoozes_do_not_shift_them() {
        let fri = (0..7).map(|d| 153_000 * DAY + d * DAY).find(|t| weekday(*t) == 5).unwrap() + 9 * 3600;
        let mut r = Reminder { text: "x".into(), at: fri, due: fri + 600, repeat: Repeat::Weekdays };
        assert!(!r.done(fri + 700));
        assert_eq!((r.at, r.due), (fri + 3 * DAY, fri + 3 * DAY), "Friday to Monday");
        r.repeat = Repeat::Daily;
        r.done(fri + 10 * DAY + 5);
        assert_eq!(r.at, fri + 11 * DAY, "missed days are not caught up one by one");
        r.repeat = Repeat::Never;
        assert!(r.done(0));
    }
}
