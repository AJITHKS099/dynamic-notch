//! The settings card that floats over the island.

use super::*;
use crate::notify::Why;
use crate::update::{Ask, State};

pub const OVERLAY: R = r(52.0, 84.0, 650.0, 500.0);
const WARM: Col = hex(0x211C15);

pub fn overlay(cx: &mut Cx) {
    let b = OVERLAY;
    let g = &cx.ui.g;
    for i in 0..5 {
        let d = i as f32 * 3.0;
        g.rect(r(b.x - d, b.y - d + 6.0, b.w + 2.0 * d, b.h + 2.0 * d), 18.0 + d, hex(0).a(0.09));
    }
    g.rect(b, 16.0, hex(0x050505));
    g.stroke(b.inset(0.5), 16.0, 1.0, FG.a(0.13));
    let logo = r(b.x + 18.0, b.y + 13.0, 22.0, 22.0);
    g.rect(logo, 6.0, hex(0x232323));
    g.rect(r(logo.x + 5.0, logo.y, 12.0, 6.0), 2.5, FG);
    let name = St(17.0, 650, false);
    let nw = cx.ui.g.measure("Dynamic Notch", name);
    cx.ui.g.text("Dynamic Notch", r(b.x + 50.0, b.y + 8.0, 160.0, 32.0), name, FG, Al::L);
    cx.ui.g.text(env!("CARGO_PKG_VERSION"), r(b.x + 60.0 + nw, b.y + 9.0, 80.0, 32.0), St(14.0, 400, true), DIM, Al::L);
    let h = cx.ui.hit(("setx", 0), r(b.x + b.w - 44.0, b.y + 6.0, 36.0, 36.0));
    cx.ui.g.icon(icons::CLOSE, b.x + b.w - 26.0, b.y + 24.0, 19.0, DIM.mix(FG, h.t));
    if h.clicked {
        cx.v.settings = false;
    }

    // Two pages: how it works, and how it looks.
    let mut x = b.x + b.w - 52.0;
    for (i, s) in ["Customize", "Settings"].into_iter().enumerate() {
        let st = St(15.5, 600, false);
        let w = cx.ui.g.measure(s, st) + 26.0;
        x -= w + 4.0;
        if cx.ui.pill(("setpage", i), r(x, b.y + 8.0, w, 32.0), s, cx.v.custom == (i == 0), st) {
            cx.v.custom = i == 0;
            cx.ui.focus = None;
        }
    }

    let view = r(b.x, b.y + 48.0, b.w, b.h - 56.0);
    let page = cx.v.custom as usize;
    let total = cx.v.settings_h[page].max(view.h + 1.0);
    let off = cx.ui.scroller(["settings", "customize"][page], view, total, view.h, 90.0);
    cx.ui.g.clip(view);
    let mut y = view.y + 10.0 - off;
    let old = (cx.c.shape, cx.c.size, cx.c.look.tall);
    if page == 1 {
        custom::page(cx, view, &mut y);
    } else {
        works(cx, view, &mut y);
    }
    cx.v.settings_h[page] = y - view.y + off + 4.0;
    cx.ui.g.unclip();
    let bar = view.h * view.h / total;
    cx.ui.g.rect(r(b.x + b.w - 9.0, view.y + (view.h - bar) * off / (total - view.h), 5.0, bar), 2.5, FG.a(0.25));
    if (cx.c.shape, cx.c.size, cx.c.look.tall) != old {
        cx.act.push(Action::Layout);
    }
}

/// How the notch works.
fn works(cx: &mut Cx, view: R, y: &mut f32) {
    const NO_YES: [&str; 2] = ["Off", "On"];
    news(cx, view, y);
    let c = cx.c.clone();
    if let Some(i) = row(cx, view, y, 40, "Open where I left it", "On the same page as last time, after a restart too. Off starts at the first page.", &NO_YES, c.keep_place as usize) {
        cx.c.keep_place = i == 1;
    }
    let about = "A notch, but an island where a tab is behind it. It looks at that spot and keeps nothing.";
    if let Some(i) = row(cx, view, y, 41, "Over browsers", about, &["Always an island", "Make way for tabs"], c.yield_tabs as usize) {
        cx.c.yield_tabs = i == 1;
    }
    if let Some(i) = row(cx, view, y, 10, "Lyrics", "Words that follow the song. Looks up its title and artist on lrclib.net.", &["Off", "Music tab", "Music tab and notch"], c.lyrics) {
        cx.c.lyrics = i;
    }
    if c.lyrics > 0 {
        if let Some(i) = row(cx, view, y, 42, "Long lines of lyrics", "Slide along with the song, so that the last words are seen too.", &["Cut off", "Slide"], c.slide_words as usize) {
            cx.c.slide_words = i == 1;
        }
        if let Some(i) = row(cx, view, y, 43, "Hindi, Tamil and other Indian lyrics", "The same words in English letters. Malayalam always stays in Malayalam.", &["Their own letters", "English letters"], c.latin_words as usize) {
            cx.c.latin_words = i == 1;
        }
    }
    if let Some(i) = row(cx, view, y, 5, "Clock", "How the time is written.", &["12-hour", "24-hour"], c.clock24 as usize) {
        cx.c.clock24 = i == 1;
    }
    let why = cx.s.silent;
    let about = match why {
        Some(Why::Off) if c.notices == crate::notify::CHATS => "Notifications are off in Windows, so this can say which app has a message, but not who wrote.",
        Some(Why::Blocked) => "Windows does not let this app read notifications yet. You can allow it there.",
        Some(Why::Off) => "Notifications are off in Windows itself, so none arrive. You can turn them on there.",
        None if c.notices == crate::notify::CHATS => "Says who wrote on WhatsApp, Discord and other chat apps, during Do not disturb too. The bell silences it.",
        None if c.notices == 0 && crate::banners::off() => "Chats only also turns on Windows notifications, with Do not disturb. Off puts both back.",
        None => "Slides new messages out of the closed notch. Quiet during Focus. Nothing is kept.",
    };
    // Shown in another order than they are kept in, because one came later.
    const ORDER: [usize; 4] = [0, crate::notify::CHATS, 1, 2];
    let mut opts = vec!["Off", "Chats only", "App name", "Full message"];
    if why.is_some() {
        opts.push("Allow in Windows");
    }
    let cur = ORDER.iter().position(|o| *o == c.notices).unwrap_or(0);
    if let Some(i) = row(cx, view, y, 18, "Messages from other apps", about, &opts, cur) {
        if let Some(w) = why.filter(|_| i == 4) {
            cx.act.push(Action::Open(w.page().into()));
        } else {
            chat_ask::choose(cx, ORDER[i]);
        }
    }
    if let Some(i) = row(cx, view, y, 24, "Coding agents", "Says when Claude, Codex or Antigravity is done or needs your input.", &["Off", "On"], c.agent_note as usize) {
        cx.c.agent_note = i == 1;
    }
    if let Some(i) = row(cx, view, y, 19, "Headphones and Bluetooth", "Says so when they connect or disconnect, with the battery level if known.", &["Off", "On"], c.device_note as usize) {
        cx.c.device_note = i == 1;
    }
    if let Some(i) = row(cx, view, y, 23, "Volume and brightness", "Shows the level in the closed notch, in place of Windows' own display.", &["Off", "On"], c.knob_note as usize) {
        cx.c.knob_note = i == 1;
    }
    let about = "With PCs on the same Wi-Fi or cable, from the shelf page. You are asked before a file arrives.";
    if let Some(i) = row(cx, view, y, 46, "Files between computers", about, &["Off", "On"], c.lan as usize) {
        cx.c.lan = i == 1;
    }
    if let Some(i) = row(cx, view, y, 11, "Clipboard history", "Kept on this PC only, encrypted for your Windows account.", &["Forget on restart", "Keep"], c.keep_clips as usize) {
        cx.c.keep_clips = i == 1;
        cx.v.clips_at = Some(std::time::Instant::now());
    }
    let hours = widgets::NIGHTS.map(|(a, b)| {
        let t = |h: i32| {
            let (t, half) = widgets::hm(h as u16, 0, c.clock24);
            format!("{t} {half}").trim_end().to_string()
        };
        format!("{} to {}", t(a), t(b))
    });
    let about = if c.city.is_empty() { "Slowly darkens the picture. Without a weather city, sunset is 6:30 PM." } else { "Slowly darkens the picture, and brings it back in the morning." };
    if let Some(i) = row(cx, view, y, 14, "Dim at night", about, &["Off", "Sunset to sunrise", &hours[0], &hours[1]], c.dim_at) {
        cx.c.dim_at = i;
        crate::log::count("dim at night", i as i64);
    }
    if c.dim_at > 0 {
        if let Some(i) = row(cx, view, y, 15, "How dim", "You can still move the brightness slider at any time.", &["A little", "Medium", "A lot"], c.dim_by) {
            cx.c.dim_by = i;
        }
    }
    let on = c.log == Some(true);
    let sends = crate::log::can_send();
    let (opts, cur): (&[&str], usize) = match (sends, on) {
        (true, true) => (&["Off", "Keep it here", "Send it weekly", "Show the file"], 1 + (c.send == Some(true)) as usize),
        (true, false) => (&["Off", "Keep it here", "Send it weekly"], 0),
        (false, true) => (&["Off", "On", "Show the file"], 1),
        (false, false) => (&["Off", "On"], 0),
    };
    if let Some(i) = row(cx, view, y, 13, "Problem log", "No personal information, and only to improve the app. Off deletes it.", opts, cur) {
        if on && i == opts.len() - 1 {
            cx.act.push(Action::ShowLog);
        } else {
            consent::answer(cx, i > 0, sends.then_some(i == 2));
        }
    }
    let about = if on { "Opens a form on GitHub, and shows the log so that you can attach it." } else { "Opens a form on GitHub. Nothing is sent until you post it." };
    if row(cx, view, y, 16, "Report a problem", about, &["Open the form"], 9).is_some() {
        cx.act.push(Action::Open(crate::log::form()));
        if on {
            cx.act.push(Action::ShowLog);
        }
    }
    let state = cx.s.update.clone();
    let about = match &state {
        State::Looking => "Looking\u{2026}",
        State::Newest => "This is the newest version.",
        State::Failed(e) => e,
        _ if c.auto_update => "Looks once a day, and installs new versions while you are away.",
        _ => "Off: it neither looks nor installs until you ask.",
    };
    let opts: &[&str] = if state.news() { &["On", "Off"] } else { &["On", "Off", "Check now"] };
    match row(cx, view, y, 17, "Automatic updates", about, opts, !c.auto_update as usize) {
        Some(2) if state != State::Looking => {
            let _ = cx.cmd.update.send(Ask::Check);
        }
        Some(i) if i < 2 => {
            cx.c.auto_update = i == 0;
            let _ = cx.cmd.update.send(Ask::Auto(i == 0));
        }
        _ => {}
    }
    let auto = cx.v.autostart as usize;
    if let Some(i) = row(cx, view, y, 6, "Start with Windows", "Open the notch when you sign in.", &["Off", "On"], auto) {
        cx.v.autostart = i == 1;
        cx.act.push(Action::Autostart(i == 1));
    }
    if row(cx, view, y, 7, "Close the notch", "Stops it until you open it again.", &["Quit"], 9).is_some() {
        cx.act.push(Action::Quit);
    }
}

/// A new version, first in the list for as long as there is one.
fn news(cx: &mut Cx, view: R, y: &mut f32) {
    let (about, go) = match cx.s.update.clone() {
        State::Ready(v) if cx.c.auto_update => (format!("Version {v} installs when you are away, or right now. Your settings stay."), format!("Update to {v}")),
        State::Ready(v) => (format!("Version {v} is ready. The notch closes for a moment; your settings stay."), format!("Update to {v}")),
        State::Getting(p) => ("Downloading from GitHub.".into(), format!("{:.0}%", p * 100.0)),
        State::Starting => ("Checked. The new version starts in a moment.".into(), "Installing\u{2026}".into()),
        State::Broken(e) => (e.to_string(), "Try again".into()),
        _ => return,
    };
    let ready = matches!(cx.s.update, State::Ready(_) | State::Broken(_));
    if row(cx, view, y, 22, "Update", &about, &[&go], 0).is_some() && ready {
        crate::log::used("updated");
        cx.s.update = State::Getting(0.0);
        let _ = cx.cmd.update.send(Ask::Get);
    }
}

/// What somebody did to a row of tiles.
#[derive(Default)]
pub struct Moved {
    pub order: Option<Vec<String>>,
    pub clicked: Option<usize>,
    pub reset: bool,
}
/// Things as tiles, each with its key, sign, name and whether it is shown: click one to hide or show it, drag it to
/// another place.
#[allow(clippy::too_many_arguments)]
pub fn tiles(cx: &mut Cx, view: R, y: &mut f32, tag: &'static str, n: usize, name: &str, about: &str, list: &[(String, &'static str, &str, bool)], changed: bool) -> Moved {
    let step = (604.0 / list.len() as f32).min(86.0);
    let left = view.x + 20.0;
    let top = *y + 54.0;
    let mut out = Moved::default();
    if top < view.y + view.h && top + 66.0 > view.y {
        // The place of each is kept under its name, which stays the same while the order changes.
        let id = |k: &str| (tag, k.bytes().fold(7usize, |a, b| (a * 31 + b as usize) % 1_000_003));
        // The one being carried is drawn last, over the others.
        let carried = cx.v.carry.filter(|c| c.3).map(|c| c.0);
        let mut order: Vec<usize> = (0..list.len()).collect();
        order.sort_by_key(|i| Some(id(&list[*i].0)) == carried);
        for i in order {
            let (key, icon, label, on) = &list[i];
            let id = id(key);
            let home = left + i as f32 * step;
            let mut x = cx.slide(id, home);
            let b = r(x, top, step - 6.0, 62.0);
            let cut = b.y.max(view.y);
            let h = cx.ui.hit(id, r(b.x, cut, b.w, (b.y + b.h).min(view.y + view.h) - cut));
            let mouse = cx.ui.inp.x;
            if h.pressed {
                cx.v.carry = Some((id, mouse - x, mouse, false));
            }
            if let Some((_, grab, from, moved)) = cx.v.carry.filter(|c| c.0 == id && h.held) {
                let moved = moved || (mouse - from).abs() > 6.0;
                cx.v.carry = Some((id, grab, from, moved));
                if moved {
                    x = (mouse - grab).clamp(left - 8.0, left + step * (list.len() - 1) as f32 + 8.0);
                    // From here it glides home when let go.
                    cx.v.slides.insert(id, x);
                    let to = (((x - left) / step).round().max(0.0) as usize).min(list.len() - 1);
                    if to != i {
                        let mut l: Vec<String> = list.iter().map(|t| t.0.clone()).collect();
                        let k = l.remove(i);
                        l.insert(to, k);
                        out.order = Some(l);
                    }
                } else if h.clicked {
                    out.clicked = Some(i);
                }
            }
            let up = cx.ui.fade((tag, id.1 + 2_000_000), carried == Some(id), 18.0);
            let a = cx.ui.fade((tag, id.1 + 4_000_000), *on, 18.0);
            let b = r(x, top - 3.0 * up, b.w, b.h);
            cx.ui.g.rect(b, 14.0, hex(0x050505));
            cx.ui.g.rect(b, 14.0, WARM.mix(FG, 0.06 * h.t + 0.1 * up).a(0.25 + 0.75 * a));
            let c = FAINT.mix(FG, a);
            cx.ui.g.icon(icon, b.cx(), b.y + 23.0, 22.0, c.a(0.45 + 0.55 * a));
            cx.ui.g.text(label, r(b.x - 4.0, b.y + 38.0, b.w + 8.0, 18.0), St(12.5, 500, false), c.a(0.6 + 0.4 * a), Al::C);
        }
    }
    title(cx, view, *y, name, about);
    *y += 124.0;
    out.reset = changed && pills(cx, view, y, n * 32, &["Back to the usual"], 9).is_some();
    line(cx, view, y);
    out
}
/// Shows or hides `key`.
fn flip(l: &mut Vec<String>, key: &str) {
    let n = l.len();
    l.retain(|k| k != key);
    if l.len() == n {
        l.push(key.into());
    }
}
pub fn tabs(cx: &mut Cx, view: R, y: &mut f32) {
    let all = arranged(cx.c);
    let list: Vec<_> = all.iter().map(|t| (format!("{:?}", t.0), t.1, t.0.label(), t.2)).collect();
    let changed = !cx.c.tab_order.is_empty() || !cx.c.tab_hidden.is_empty();
    let m = tiles(cx, view, y, "tabset", 44, "Tabs", "Click one to hide or show it. Drag it to move it.", &list, changed);
    if let Some(i) = m.clicked {
        let on = all[i].2;
        if !on && all[i].0 == Tab::Widgets && !board::panels(cx.c).iter().any(|p| p.3) {
            // It was gone because it had nothing left to show.
            cx.c.panel_hidden.clear();
            cx.c.tab_hidden.retain(|k| *k != list[i].0);
        } else if !on || all.iter().filter(|t| t.2).count() > 1 {
            flip(&mut cx.c.tab_hidden, &list[i].0);
        }
    }
    if let Some(l) = m.order {
        cx.c.tab_order = l;
    }
    if m.reset {
        cx.c.tab_order.clear();
        cx.c.tab_hidden.clear();
    }
}
pub fn panels(cx: &mut Cx, view: R, y: &mut f32) {
    let list: Vec<_> = board::panels(cx.c).into_iter().map(|(p, icon, name, on)| (format!("{p:?}"), icon, name, on)).collect();
    let changed = !cx.c.panel_order.is_empty() || !cx.c.panel_hidden.is_empty();
    let m = tiles(cx, view, y, "panelset", 45, "Panels of the widgets tab", "Click one to hide or show it, drag it to move it. The others fill the gap.", &list, changed);
    if let Some(i) = m.clicked {
        flip(&mut cx.c.panel_hidden, &list[i].0);
    }
    if let Some(l) = m.order {
        cx.c.panel_order = l;
    }
    if m.reset {
        cx.c.panel_order.clear();
        cx.c.panel_hidden.clear();
    }
}

/// Which country's festivals to show, with a list to pick from.
pub fn country(cx: &mut Cx, view: R, y: &mut f32) {
    let picked = cx.c.country.clone();
    let auto = crate::store::Config { country: String::new(), ..cx.c.clone() };
    let auto = format!("Automatic: {}", crate::world::name(&crate::world::country(&auto)));
    let about = match (&cx.s.fest.now, cx.s.fest.next.as_str()) {
        (Some((f, _)), n) if !n.is_empty() => format!("Whose festivals to show. Today: {f}. Then: {n}."),
        (None, n) if !n.is_empty() => format!("Whose festivals to show. Next: {n}."),
        _ => "Whose festivals to show. Automatic follows your weather city.".into(),
    };
    let more = if cx.v.countries { "Close list" } else { "Choose" };
    let own = crate::world::name(&picked).to_string();
    let opts: Vec<&str> = if picked.is_empty() { vec![&auto, more] } else { vec![&auto, &own, more] };
    let id = ("countryfield", 0);
    match row(cx, view, y, 12, "Country", &about, &opts, !picked.is_empty() as usize) {
        Some(0) => cx.c.country.clear(),
        Some(i) if i == opts.len() - 1 => {
            cx.v.countries = !cx.v.countries;
            if cx.v.countries {
                cx.ui.focus(id, "");
            } else if cx.ui.focus == Some(id) {
                cx.ui.focus = None;
            }
        }
        _ => {}
    }
    if !cx.v.countries {
        return;
    }
    let x = view.x + 20.0;
    let field = r(x, *y, 320.0, 44.0);
    *y += 56.0;
    let typed = if cx.ui.focus == Some(id) { cx.ui.focus_buf.trim().to_lowercase() } else { String::new() };
    let all: Vec<_> = crate::world::countries().filter(|c| c.name.to_lowercase().contains(&typed)).collect();
    let entered = if field.y > view.y - 40.0 && field.y < view.y + view.h { cx.ui.field(id, field, "Search for a country") } else { None };
    let names: Vec<&str> = all.iter().map(|c| c.name).collect();
    let cur = all.iter().position(|c| c.code == picked).unwrap_or(usize::MAX);
    let hit = pills(cx, view, y, 1000, &names, cur);
    if names.is_empty() {
        cx.ui.g.text("No country by that name", r(x, *y, 400.0, 30.0), St(16.0, 400, false), DIM, Al::L);
        *y += 38.0;
    }
    *y += 16.0;
    // Enter takes the first match.
    if let Some(c) = hit.or(entered.filter(|t| !t.is_empty()).map(|_| 0)).and_then(|i| all.get(i)) {
        cx.c.country = c.code.into();
        cx.v.countries = false;
        cx.ui.focus = None;
    }
}

/// Choices side by side, on as many lines as they need. Moves `y` below them.
pub fn pills(cx: &mut Cx, view: R, y: &mut f32, base: usize, opts: &[&str], cur: usize) -> Option<usize> {
    let (left, mut out) = (view.x + 22.0, None);
    let mut px = left;
    for (i, s) in opts.iter().enumerate() {
        let w = cx.ui.g.measure(s, St(16.0, 600, false)) + 28.0;
        if px + w > view.x + view.w - 20.0 && px > left {
            (px, *y) = (left, *y + 38.0);
        }
        let b = r(px, *y, w, 32.0);
        px += w + 6.0;
        let top = b.y.max(view.y);
        let seen = r(b.x, top, b.w, (b.y + b.h).min(view.y + view.h) - top);
        if seen.h <= 0.0 {
            continue;
        }
        let h = cx.ui.hit(("set", base + i), seen);
        let sel = (i == cur) as i32 as f32;
        let on = if cx.c.look.accent.is_some() { hex(0x050505).mix(cx.ui.th.mark, 0.3) } else { WARM };
        cx.ui.g.rect(b, 16.0, on.a(sel.max(h.t * 0.7)));
        cx.ui.g.text(s, b, St(16.0, if i == cur { 600 } else { 400 }, false), DIM.mix(FG, sel.max(h.t)), Al::C);
        if h.clicked {
            out = Some(i);
        }
    }
    *y += 38.0;
    out
}

fn title(cx: &mut Cx, view: R, y: f32, name: &str, about: &str) {
    if y < view.y + view.h && y + 46.0 > view.y {
        let x = view.x + 20.0;
        cx.ui.g.text(name, r(x, y, 560.0, 24.0), St(17.0, 600, false), FG, Al::L);
        cx.ui.g.text(about, r(x, y + 22.0, 610.0, 22.0), St(15.5, 400, false), DIM, Al::L);
    }
}
fn line(cx: &mut Cx, view: R, y: &mut f32) {
    cx.ui.g.rect(r(view.x + 20.0, *y + 4.0, 590.0, 1.0), 0.0, FG.a(0.06));
    *y += 16.0;
}

#[allow(clippy::too_many_arguments)]
pub fn row(cx: &mut Cx, view: R, y: &mut f32, n: usize, name: &str, about: &str, opts: &[&str], cur: usize) -> Option<usize> {
    title(cx, view, *y, name, about);
    *y += 52.0;
    let out = pills(cx, view, y, n * 32, opts, cur);
    line(cx, view, y);
    out
}

/// A slider from `lo` to `hi`, with its value in words beside it. `hues` paints the rainbow on it.
#[allow(clippy::too_many_arguments)]
pub fn slider(cx: &mut Cx, view: R, y: &mut f32, n: usize, name: &str, about: &str, says: &str, v: f32, (lo, hi): (f32, f32), hues: bool) -> Option<f32> {
    title(cx, view, *y, name, about);
    let b = r(view.x + 22.0, *y + 52.0, 480.0, 32.0);
    *y += 90.0;
    line(cx, view, y);
    let cut = b.y.max(view.y);
    let seen = r(b.x, cut, b.w, (b.y + b.h).min(view.y + view.h) - cut);
    if seen.h <= 0.0 {
        return None;
    }
    let (h, to) = cx.ui.slide(("setslide", n), seen);
    let p = to.unwrap_or(((v - lo) / (hi - lo)).clamp(0.0, 1.0));
    let t = r(b.x, b.cy() - 4.0, b.w, 8.0);
    let x = t.x + 9.0 + (t.w - 18.0) * p;
    if hues {
        let stops: Vec<_> = (0..=6).map(|i| (i as f32 / 6.0, hsv(i as f32 / 6.0, 0.6, 0.95))).collect();
        cx.ui.g.gradient(t, 4.0, (t.x, 0.0), (t.x + t.w, 0.0), &stops);
    } else {
        cx.ui.g.rect(t, 4.0, FG.a(0.14));
        cx.ui.g.rect(r(t.x, t.y, x - t.x, t.h), 4.0, cx.ui.th.mark.a(0.8));
    }
    cx.ui.g.circle(x, b.cy(), 9.0 + h.t, FG);
    cx.ui.g.text(says, r(b.x + b.w + 14.0, b.y, 110.0, b.h), St(16.0, 600, false), FG, Al::L);
    to.map(|p| lo + (hi - lo) * p)
}
