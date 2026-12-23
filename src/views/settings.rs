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
    let total = 1218.0;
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
    if let Some(i) = row(cx, view, &mut y, 8, "Decoration", "A small scene beside the clock on festive days: Christmas, New Year, Diwali and more.", &["Off", "On the day"], c.decor) {
        cx.c.decor = i;
    }
    if let Some(i) = row(cx, view, &mut y, 9, "Keep one on", "Shows this scene every day instead.", &season::SCENE_NAMES, c.decor.wrapping_sub(2)) {
        cx.c.decor = i + 2;
    }
    if let Some(i) = row(cx, view, &mut y, 4, "Size", "How large the notch and its text are.", &SIZES, c.size) {
        cx.c.size = i;
    }
    if let Some(i) = row(cx, view, &mut y, 5, "Clock", "How the time is written.", &["12-hour", "24-hour"], c.clock24 as usize) {
        cx.c.clock24 = i == 1;
    }
    let auto = cx.v.autostart as usize;
    if let Some(i) = row(cx, view, &mut y, 6, "Start with Windows", "Open the notch when you sign in.", &["Off", "On"], auto) {
        cx.v.autostart = i == 1;
        cx.act.push(Action::Autostart(i == 1));
    }
    if row(cx, view, &mut y, 7, "Close the notch", "Stops it until you open it again.", &["Quit"], 9).is_some() {
        cx.act.push(Action::Quit);
    }
    cx.ui.g.unclip();
    let bar = view.h * view.h / total;
    cx.ui.g.rect(r(b.x + b.w - 9.0, view.y + (view.h - bar) * off / (total - view.h), 5.0, bar), 2.5, FG.a(0.25));
    if (cx.c.shape, cx.c.size) != old {
        cx.act.push(Action::Layout);
    }
}

#[allow(clippy::too_many_arguments)]
fn row(cx: &mut Cx, view: R, y: &mut f32, n: usize, name: &str, about: &str, opts: &[&str], cur: usize) -> Option<usize> {
    let x = view.x + 20.0;
    let y0 = *y;
    *y += 106.0;
    if y0 > view.y + view.h || y0 + 106.0 < view.y {
        return None;
    }
    cx.ui.g.text(name, r(x, y0, 560.0, 24.0), St(17.0, 600, false), FG, Al::L);
    cx.ui.g.text(about, r(x, y0 + 22.0, 600.0, 22.0), St(15.5, 400, false), DIM, Al::L);
    let (mut px, mut out) = (x + 2.0, None);
    for (i, s) in opts.iter().enumerate() {
        let st = St(16.0, if i == cur { 600 } else { 400 }, false);
        let w = cx.ui.g.measure(s, St(16.0, 600, false)) + 28.0;
        let b = r(px, y0 + 52.0, w, 32.0);
        let top = b.y.max(view.y);
        let seen = r(b.x, top, b.w, (b.y + b.h).min(view.y + view.h) - top);
        let h = cx.ui.hit(("set", n * 20 + i), seen);
        let sel = (i == cur) as i32 as f32;
        cx.ui.g.rect(b, 16.0, WARM.a(sel.max(h.t * 0.7)));
        cx.ui.g.text(s, b, st, DIM.mix(FG, sel.max(h.t)), Al::C);
        if h.clicked {
            out = Some(i);
        }
        px += w + 6.0;
    }
    cx.ui.g.rect(r(x, y0 + 94.0, 590.0, 1.0), 0.0, FG.a(0.06));
    out
}
