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

    let view = r(b.x, b.y + 48.0, b.w, b.h - 56.0);
    let total = cx.v.settings_h;
    let off = cx.ui.scroller("settings", view, total, view.h, 90.0);
    cx.ui.g.clip(view);
    let mut y = view.y + 10.0 - off;
    let old = (cx.c.shape, cx.c.size);
    news(cx, view, &mut y);
    cx.ui.g.text("APPEARANCE", r(b.x + 20.0, y, 300.0, 24.0), St(14.0, 400, true), DIM, Al::L);
    y += 32.0;
    let c = cx.c.clone();
    if let Some(i) = row(cx, view, &mut y, 0, "Shape", "A floating island, or a notch at the top edge. Over browsers it is always an island.", &SHAPES, c.shape) {
        cx.c.shape = i;
    }
    if let Some(i) = row(cx, view, &mut y, 1, "Surface", "The notch's colour. The soft themes each bring their own accent and edge.", &SURFACES, c.surface) {
        cx.c.surface = i;
    }
    if let Some(i) = row(cx, view, &mut y, 2, "Progress bar", "How the card shows how far the song has played.", &PROGRESS, c.progress) {
        cx.c.progress = i;
    }
    if let Some(i) = row(cx, view, &mut y, 3, "Visualizer", "What moves on the closed island while something plays.", &VISUALS, c.visualizer) {
        cx.c.visualizer = i;
    }
    if let Some(i) = row(cx, view, &mut y, 10, "Lyrics", "Words that follow the song. Looks up its title and artist on lrclib.net.", &["Off", "Music tab", "Music tab and notch"], c.lyrics) {
        cx.c.lyrics = i;
    }
    if let Some(i) = row(cx, view, &mut y, 8, "Decoration", "A small scene beside the clock on your country's festive days.", &["Off", "On the day"], c.decor) {
        cx.c.decor = i;
    }
    if let Some(i) = row(cx, view, &mut y, 9, "Keep one on", "Shows this scene every day instead.", &SCENE_NAMES, c.decor.wrapping_sub(2)) {
        cx.c.decor = i + 2;
    }
    let about = season::still(cx).unwrap_or("The festive scenes, the sky and the weather.");
    if let Some(i) = row(cx, view, &mut y, 20, "Moving scenes", about, &["Follow Windows and battery", "Always move"], c.always_move as usize) {
        cx.c.always_move = i == 1;
    }
    if let Some(i) = row(cx, view, &mut y, 21, "Frame rate", "Fewer frames use less power. As the screen is the smoothest.", &["As the screen", "60 on battery", "60 fps", "30 fps"], c.fps) {
        cx.c.fps = i;
        crate::log::count("frame rate setting", i as i64);
    }
    country(cx, view, &mut y);
    if let Some(i) = row(cx, view, &mut y, 4, "Size", "How large the notch and its text are.", &SIZES, c.size) {
        cx.c.size = i;
    }
    tabs(cx, view, &mut y);
    if let Some(i) = row(cx, view, &mut y, 5, "Clock", "How the time is written.", &["12-hour", "24-hour"], c.clock24 as usize) {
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
    if let Some(i) = row(cx, view, &mut y, 18, "Messages from other apps", about, &opts, cur) {
        if let Some(w) = why.filter(|_| i == 4) {
            cx.act.push(Action::Open(w.page().into()));
        } else {
            chat_ask::choose(cx, ORDER[i]);
        }
    }
    if let Some(i) = row(cx, view, &mut y, 24, "Coding agents", "Says when Claude, Codex or Antigravity is done or needs your input.", &["Off", "On"], c.agent_note as usize) {
        cx.c.agent_note = i == 1;
    }
    if let Some(i) = row(cx, view, &mut y, 19, "Headphones and Bluetooth", "Says so when they connect or disconnect, with the battery level if known.", &["Off", "On"], c.device_note as usize) {
        cx.c.device_note = i == 1;
    }
    if let Some(i) = row(cx, view, &mut y, 23, "Volume and brightness", "Shows the level in the closed notch, in place of Windows' own display.", &["Off", "On"], c.knob_note as usize) {
        cx.c.knob_note = i == 1;
    }
    if let Some(i) = row(cx, view, &mut y, 11, "Clipboard history", "Kept on this PC only, encrypted for your Windows account.", &["Forget on restart", "Keep"], c.keep_clips as usize) {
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
    if let Some(i) = row(cx, view, &mut y, 14, "Dim at night", about, &["Off", "Sunset to sunrise", &hours[0], &hours[1]], c.dim_at) {
        cx.c.dim_at = i;
        crate::log::count("dim at night", i as i64);
    }
    if c.dim_at > 0 {
        if let Some(i) = row(cx, view, &mut y, 15, "How dim", "You can still move the brightness slider at any time.", &["A little", "Medium", "A lot"], c.dim_by) {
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
    if let Some(i) = row(cx, view, &mut y, 13, "Problem log", "No personal information, and only to improve the app. Off deletes it.", opts, cur) {
        if on && i == opts.len() - 1 {
            cx.act.push(Action::ShowLog);
        } else {
            consent::answer(cx, i > 0, sends.then_some(i == 2));
        }
    }
    let about = if on { "Opens a form on GitHub, and shows the log so that you can attach it." } else { "Opens a form on GitHub. Nothing is sent until you post it." };
    if row(cx, view, &mut y, 16, "Report a problem", about, &["Open the form"], 9).is_some() {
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
    match row(cx, view, &mut y, 17, "Automatic updates", about, opts, !c.auto_update as usize) {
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
    if let Some(i) = row(cx, view, &mut y, 6, "Start with Windows", "Open the notch when you sign in.", &["Off", "On"], auto) {
        cx.v.autostart = i == 1;
        cx.act.push(Action::Autostart(i == 1));
    }
    if row(cx, view, &mut y, 7, "Close the notch", "Stops it until you open it again.", &["Quit"], 9).is_some() {
        cx.act.push(Action::Quit);
    }
    cx.v.settings_h = y - view.y + off + 4.0;
    cx.ui.g.unclip();
    let bar = view.h * view.h / total;
    cx.ui.g.rect(r(b.x + b.w - 9.0, view.y + (view.h - bar) * off / (total - view.h), 5.0, bar), 2.5, FG.a(0.25));
    if (cx.c.shape, cx.c.size) != old {
        cx.act.push(Action::Layout);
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

/// The tabs as tiles: click one to hide or show it, drag it to another place.
fn tabs(cx: &mut Cx, view: R, y: &mut f32) {
    const STEP: f32 = 67.0;
    let left = view.x + 20.0;
    let changed = !cx.c.tab_order.is_empty() || !cx.c.tab_hidden.is_empty();
    let top = *y + 54.0;
    let list = arranged(cx.c);
    let key = |t: Tab| format!("{t:?}");
    if top < view.y + view.h && top + 66.0 > view.y {
        // The one being carried is drawn last, over the others.
        let carried = cx.v.carry.filter(|c| c.3).map(|c| c.0);
        let mut order: Vec<usize> = (0..list.len()).collect();
        order.sort_by_key(|i| Some(list[*i].0) == carried);
        for i in order {
            let (tab, icon, on) = list[i];
            let n = tab as usize;
            let home = left + i as f32 * STEP;
            let mut x = cx.slide(("tabset", n), home);
            let b = r(x, top, STEP - 6.0, 62.0);
            let cut = b.y.max(view.y);
            let h = cx.ui.hit(("tabset", n), r(b.x, cut, b.w, (b.y + b.h).min(view.y + view.h) - cut));
            let mouse = cx.ui.inp.x;
            if h.pressed {
                cx.v.carry = Some((tab, mouse - x, mouse, false));
            }
            if let Some((_, grab, from, moved)) = cx.v.carry.filter(|c| c.0 == tab && h.held) {
                let moved = moved || (mouse - from).abs() > 6.0;
                cx.v.carry = Some((tab, grab, from, moved));
                if moved {
                    x = (mouse - grab).clamp(left - 8.0, left + STEP * (list.len() - 1) as f32 + 8.0);
                    // From here it glides home when let go.
                    cx.v.slides.insert(("tabset", n), x);
                    let to = (((x - left) / STEP).round().max(0.0) as usize).min(list.len() - 1);
                    if to != i {
                        let mut l: Vec<String> = list.iter().map(|t| key(t.0)).collect();
                        let k = l.remove(i);
                        l.insert(to, k);
                        cx.c.tab_order = l;
                    }
                } else if h.clicked {
                    let shown = list.iter().filter(|t| t.2).count();
                    if !on {
                        cx.c.tab_hidden.retain(|k| *k != key(tab));
                    } else if shown > 1 {
                        cx.c.tab_hidden.push(key(tab));
                    }
                }
            }
            let up = cx.ui.fade(("tabup", n), carried == Some(tab), 18.0);
            let a = cx.ui.fade(("tabshow", n), on, 18.0);
            let b = r(x, top - 3.0 * up, b.w, b.h);
            cx.ui.g.rect(b, 14.0, hex(0x050505));
            cx.ui.g.rect(b, 14.0, WARM.mix(FG, 0.06 * h.t + 0.1 * up).a(0.25 + 0.75 * a));
            let c = FAINT.mix(FG, a);
            cx.ui.g.icon(icon, b.cx(), b.y + 23.0, 22.0, c.a(0.45 + 0.55 * a));
            cx.ui.g.text(tab.label(), r(b.x - 4.0, b.y + 38.0, b.w + 8.0, 18.0), St(12.5, 500, false), c.a(0.6 + 0.4 * a), Al::C);
        }
        if !cx.ui.inp.down {
            cx.v.carry = None;
        }
    }
    *y += 70.0;
    // The tiles take the place of the first line of choices.
    let opts: &[&str] = if changed { &["Back to the usual"] } else { &[] };
    let at = *y - 70.0;
    if at < view.y + view.h && at + 46.0 > view.y {
        cx.ui.g.text("Tabs", r(left, at, 560.0, 24.0), St(17.0, 600, false), FG, Al::L);
        cx.ui.g.text("Click one to hide or show it. Drag it to move it.", r(left, at + 22.0, 610.0, 22.0), St(15.5, 400, false), DIM, Al::L);
    }
    *y += 54.0;
    if changed && pills(cx, view, y, 21 * 32, opts, 9).is_some() {
        cx.c.tab_order.clear();
        cx.c.tab_hidden.clear();
    }
    cx.ui.g.rect(r(left, *y + 4.0, 590.0, 1.0), 0.0, FG.a(0.06));
    *y += 16.0;
}

/// Which country's festivals to show, with a list to pick from.
fn country(cx: &mut Cx, view: R, y: &mut f32) {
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
fn pills(cx: &mut Cx, view: R, y: &mut f32, base: usize, opts: &[&str], cur: usize) -> Option<usize> {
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
        cx.ui.g.rect(b, 16.0, WARM.a(sel.max(h.t * 0.7)));
        cx.ui.g.text(s, b, St(16.0, if i == cur { 600 } else { 400 }, false), DIM.mix(FG, sel.max(h.t)), Al::C);
        if h.clicked {
            out = Some(i);
        }
    }
    *y += 38.0;
    out
}

#[allow(clippy::too_many_arguments)]
fn row(cx: &mut Cx, view: R, y: &mut f32, n: usize, name: &str, about: &str, opts: &[&str], cur: usize) -> Option<usize> {
    let x = view.x + 20.0;
    if *y < view.y + view.h && *y + 46.0 > view.y {
        cx.ui.g.text(name, r(x, *y, 560.0, 24.0), St(17.0, 600, false), FG, Al::L);
        cx.ui.g.text(about, r(x, *y + 22.0, 610.0, 22.0), St(15.5, 400, false), DIM, Al::L);
    }
    *y += 52.0;
    let out = pills(cx, view, y, n * 32, opts, cur);
    cx.ui.g.rect(r(x, *y + 4.0, 590.0, 1.0), 0.0, FG.a(0.06));
    *y += 16.0;
    out
}
