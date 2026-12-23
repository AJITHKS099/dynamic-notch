//! The settings card that floats over the island.

use super::*;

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
    cx.ui.g.text("APPEARANCE", r(b.x + 20.0, y, 300.0, 24.0), St(14.0, 400, true), DIM, Al::L);
    y += 32.0;
    let c = cx.c.clone();
    if let Some(i) = row(cx, view, &mut y, 0, "Shape", "A floating island under the top edge, or a notch that hangs from it.", &SHAPES, c.shape) {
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
    country(cx, view, &mut y);
    if let Some(i) = row(cx, view, &mut y, 4, "Size", "How large the notch and its text are.", &SIZES, c.size) {
        cx.c.size = i;
    }
    if let Some(i) = row(cx, view, &mut y, 5, "Clock", "How the time is written.", &["12-hour", "24-hour"], c.clock24 as usize) {
        cx.c.clock24 = i == 1;
    }
    if let Some(i) = row(cx, view, &mut y, 11, "Clipboard history", "Kept on this PC only, encrypted for your Windows account.", &["Forget on restart", "Keep"], c.keep_clips as usize) {
        cx.c.keep_clips = i == 1;
        cx.v.clips_at = Some(std::time::Instant::now());
    }
    let on = c.log == Some(true);
    let opts: &[&str] = if on { &["Off", "On", "Show the file"] } else { &["Off", "On"] };
    match row(cx, view, &mut y, 13, "Problem log", "No personal information, and only to improve the app. Off deletes it.", opts, on as usize) {
        Some(2) => cx.act.push(Action::ShowLog),
        Some(i) => consent::answer(cx, i == 1),
        None => {}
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
