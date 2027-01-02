//! The Customize page of the settings: everything about how the notch looks and moves.

use super::settings::{country, panels, pills, row, slider, tabs};
use super::*;
use crate::store::Look;

/// The scenes that belong to no day, and the festive ones, by their place in the stored list.
const DAILY: [usize; 24] = [28, 18, 19, 20, 21, 22, 23, 24, 25, 26, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51];
/// Two against each other, each a story of more than two minutes.
const RIVALS: [usize; 8] = [27, 31, 32, 33, 34, 35, 36, 37];
const FESTIVE: [usize; 20] = [0, 1, 2, 3, 4, 5, 6, 29, 30, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];

fn head(cx: &mut Cx, view: R, y: &mut f32, s: &str) {
    cx.ui.g.text(s, r(view.x + 20.0, *y, 300.0, 24.0), St(14.0, 400, true), DIM, Al::L);
    *y += 32.0;
}

/// The closed notch and the slit as they are now, on a bit of wallpaper. `near` shows the notch alone, and larger.
fn preview(cx: &mut Cx, view: R, y: &mut f32, near: bool) {
    let b = r(view.x + 20.0, *y, 602.0, if near { 20.0 + 1.5 * IDLE_H } else { 132.0 });
    *y += b.h + 14.0;
    if b.y > view.y + view.h || b.y + b.h < view.y {
        return;
    }
    cx.ui.g.gradient(b, 16.0, (b.x, b.y), (b.x + b.w, b.y + b.h), &[(0.0, hex(0x3E6FA8)), (0.55, hex(0x8C7BB8)), (1.0, hex(0xE0A07A))]);
    let l = cx.c.look.clone();
    // Lyrics are left out: they follow the song, and would move twice.
    let lyrics = std::mem::take(&mut cx.c.lyrics);
    let gap = cx.v.gap.take();
    let w = idle_width(&mut cx.ui.g, cx.s, cx.c, cx.v, false) + l.long;
    let half = idle_width(&mut cx.ui.g, cx.s, cx.c, cx.v, true) * 0.5 * l.slit_long;
    let most = if near { 1.5 / l.tall } else { 0.94 };
    let z = (570.0 / (w * l.tall)).min(most);
    let float = cx.c.shape == 0;
    let top = if float { b.y + 8.0 } else { b.y };
    let (bg, edge, light) = (cx.ui.th.bg.a(1.0 - l.glass), cx.ui.th.edge, cx.ui.g.light);
    let shapes = [(w * l.tall, IDLE_H * l.tall, top, if float { 33.0 * l.tall } else { 26.0 }), (half, l.slit, b.y + b.h - 26.0, if float { 33.0 } else { 7.0 })];
    for (w, h, y, rad) in shapes.into_iter().take(if near { 1 } else { 2 }) {
        let (w, h) = (w * z, h * z);
        let rad = (rad * l.round * z).min(h * if float { 0.5 } else { 1.0 });
        let s = r(b.cx() - w / 2.0, y, w, h);
        if let Ok(o) = cx.ui.g.island(s, rad, if float { 0.0 } else { h.min(8.0) * z }, if float { rad } else { 0.0 }) {
            cx.ui.g.fill_geo(&o, bg);
            if h > l.slit * z && whole(cx.s, cx.c) {
                cx.ui.g.spot = 1 + near as usize;
                let on = fill(cx, s, 1.0, Some((&o, [0.0; 7])), Beside::Page);
                (cx.ui.g.light, cx.ui.g.shade) = (light && !on, on);
            }
            cx.ui.g.stroke_geo(&o, 1.0, edge.a(0.7));
        }
    }
    let k = z * l.tall;
    cx.ui.g.offset(b.cx() - w * k / 2.0, top);
    cx.ui.g.turn(0.0, k, 0.0, 0.0);
    let glass = std::mem::replace(&mut cx.ui.g.glass, true);
    idle(cx, w);
    (cx.ui.g.glass, cx.ui.g.light, cx.ui.g.shade, cx.ui.g.spot) = (glass, light, false, 0);
    cx.ui.g.pop();
    cx.ui.g.pop();
    cx.v.gap = gap;
    cx.c.lyrics = lyrics;
}

pub fn page(cx: &mut Cx, view: R, y: &mut f32) {
    const NO_YES: [&str; 2] = ["Off", "On"];
    const OWN: [&str; 2] = ["From the surface", "My own"];
    preview(cx, view, y, false);
    let c = cx.c.clone();
    let l = &c.look;
    let percent = |v: f32| format!("{:.0}%", v * 100.0);

    head(cx, view, y, "COLOURS");
    if let Some(i) = row(cx, view, y, 1, "Surface", "The notch's colour. The soft themes each bring their own accent and edge.", &SURFACES, c.surface) {
        (cx.c.surface, cx.c.look.depth) = (i, 0.0);
    }
    if let Some(i) = row(cx, view, y, 50, "Notch colour", "Any other colour, over the surface.", &OWN, (l.depth > 0.0) as usize) {
        cx.c.look.depth = if i == 1 { l.depth.max(0.5) } else { 0.0 };
    }
    if l.depth > 0.0 {
        if let Some(v) = slider(cx, view, y, 0, "Which colour", "Slide to the one you like.", "", l.hue, (0.0, 1.0), true) {
            cx.c.look.hue = v;
        }
        if let Some(v) = slider(cx, view, y, 1, "How strong", "From nearly black to a clear colour.", &percent(l.depth), l.depth, (0.02, 1.0), false) {
            cx.c.look.depth = v;
        }
    }
    if let Some(i) = row(cx, view, y, 51, "Accent colour", "For what is switched on or chosen.", &OWN, l.accent.is_some() as usize) {
        cx.c.look.accent = (i == 1).then(|| l.accent.unwrap_or(0.55));
    }
    if let Some(a) = l.accent {
        if let Some(v) = slider(cx, view, y, 2, "Which accent", "Slide to the one you like.", "", a, (0.0, 1.0), true) {
            cx.c.look.accent = Some(v);
        }
    }
    if let Some(v) = slider(cx, view, y, 3, "See-through", "Lets what is behind the notch shine through.", &percent(l.glass), l.glass, (0.0, 0.6), false) {
        cx.c.look.glass = if v < 0.015 { 0.0 } else { v };
    }

    head(cx, view, y, "SHAPE AND SIZE");
    if let Some(i) = row(cx, view, y, 0, "Shape", "A floating island, or a notch at the top edge.", &SHAPES, c.shape) {
        cx.c.shape = i;
    }
    let cur = SIZE_ORDER.iter().position(|s| *s == c.size).unwrap_or(1);
    if let Some(i) = row(cx, view, y, 4, "Size", "Of everything: the notch, its pages and their text.", &SIZES, cur) {
        cx.c.size = SIZE_ORDER[i];
    }
    if let Some(v) = slider(cx, view, y, 4, "Roundness", "Of the corners.", &percent(l.round), l.round, (0.2, 1.2), false) {
        cx.c.look.round = near(v, 1.0, 0.03);
    }
    if let Some(v) = slider(cx, view, y, 5, "Closed notch: size", "With the text in it.", &percent(l.tall), l.tall, (0.8, 1.3), false) {
        cx.c.look.tall = near(v, 1.0, 0.015);
    }
    if let Some(v) = slider(cx, view, y, 6, "Closed notch: length", "Adds room between its two ends.", &format!("+{:.0}", l.long), l.long, (0.0, 200.0), false) {
        cx.c.look.long = if v < 6.0 { 0.0 } else { v.round() };
    }
    if let Some(v) = slider(cx, view, y, 7, "Slit: length", "The slit is what stays over full windows.", &percent(l.slit_long), l.slit_long, (0.5, 2.0), false) {
        cx.c.look.slit_long = near(v, 1.0, 0.04);
    }
    if let Some(v) = slider(cx, view, y, 8, "Slit: thickness", "Thin stays out of the way, thick is easier to find.", &percent(l.slit / 10.0), l.slit, (6.0, 18.0), false) {
        cx.c.look.slit = near(v, 10.0, 0.4);
    }

    head(cx, view, y, "ON THE CLOSED NOTCH");
    if let Some(i) = row(cx, view, y, 47, "Clock", "The time on the closed notch.", &NO_YES, l.clock as usize) {
        cx.c.look.clock = i == 1;
        // On means that it can be seen.
        if i == 1 && !matches!(l.left, 0 | 1) && l.right != 2 {
            cx.c.look.left = 0;
        }
    }
    if let Some(i) = row(cx, view, y, 48, "Battery level", "The percentage on the closed notch.", &NO_YES, l.battery as usize) {
        cx.c.look.battery = i == 1;
        if i == 1 && l.left != 3 && l.right != 0 {
            cx.c.look.right = 0;
        }
    }
    if let Some(i) = row(cx, view, y, 49, "Camera icon", "Shows whether apps can use the camera.", &NO_YES, l.camera as usize) {
        cx.c.look.camera = i == 1;
    }
    if let Some(i) = row(cx, view, y, 56, "Microphone icon", "Shows whether apps can use the microphone.", &NO_YES, l.mic as usize) {
        cx.c.look.mic = i == 1;
    }
    if let Some(i) = row(cx, view, y, 52, "What stands left", "Calls and songs take its place while they last.", &idle::LEFT, l.left) {
        cx.c.look.left = i;
        cx.c.look.clock |= i < 2;
        cx.c.look.battery |= i == 3;
    }
    if let Some(i) = row(cx, view, y, 53, "What stands in the middle", "Between the two ends.", &idle::MIDDLE, l.middle) {
        cx.c.look.middle = i;
    }
    if let Some(i) = row(cx, view, y, 54, "What stands right", "Calls, timers and the visualizer take its place while they last.", &idle::RIGHT, l.right) {
        cx.c.look.right = i;
        cx.c.look.battery |= i == 0;
        cx.c.look.clock |= i == 2;
    }
    if let Some(i) = row(cx, view, y, 55, "Songs", "The cover and the visualizer while something plays.", &NO_YES, l.song as usize) {
        cx.c.look.song = i == 1;
    }
    if let Some(i) = row(cx, view, y, 3, "Visualizer", "What moves on the closed notch while something plays.", &VISUALS, c.visualizer) {
        cx.c.visualizer = i;
    }
    if let Some(i) = row(cx, view, y, 2, "Progress bar", "How the music card shows how far the song has played.", &PROGRESS, c.progress) {
        cx.c.progress = i;
    }

    head(cx, view, y, "DECORATION");
    if let Some(i) = row(cx, view, y, 8, "Decoration", "A film on the closed notch on your country's festive days. Or pick one below.", &["Off", "On the day"], c.decor) {
        cx.c.decor = i;
    }
    let one = c.decor.wrapping_sub(2);
    let at = |l: &[usize]| l.iter().position(|i| *i == one).unwrap_or(usize::MAX);
    // Always there, so that the list does not jump when the first one is chosen.
    preview(cx, view, y, true);
    if let Some(i) = row(cx, view, y, 63, "Fill the whole notch", "Behind the clock and the signs. With those switched off above, only the film is left.", &NO_YES, l.whole as usize) {
        cx.c.look.whole = i == 1;
    }
    if let Some(i) = row(cx, view, y, 57, "For every day", "Films that play all the time. Each tells a story of over two minutes.", &DAILY.map(|i| SCENE_NAMES[i]), at(&DAILY)) {
        (cx.c.decor, cx.c.look.middle) = (DAILY[i] + 2, 0);
    }
    if let Some(i) = row(cx, view, y, 58, "Rivalries", "Two against each other, in stories of over two minutes.", &RIVALS.map(|i| SCENE_NAMES[i]), at(&RIVALS)) {
        (cx.c.decor, cx.c.look.middle) = (RIVALS[i] + 2, 0);
    }
    if let Some(i) = row(cx, view, y, 9, "Festive, every day", "Keeps one of the festive films on.", &FESTIVE.map(|i| SCENE_NAMES[i]), at(&FESTIVE)) {
        (cx.c.decor, cx.c.look.middle) = (FESTIVE[i] + 2, 0);
    }
    country(cx, view, y);
    let about = season::still(cx).unwrap_or("The scenes, the sky and the weather.");
    if let Some(i) = row(cx, view, y, 20, "Moving scenes", about, &["Follow Windows and battery", "Always move"], c.always_move as usize) {
        cx.c.always_move = i == 1;
    }

    head(cx, view, y, "SWITCHING WINDOWS AND DESKTOPS");
    const OFF_ON: [&str; 2] = ["Off", "On"];
    let dock = crate::rings::elsewhere();
    let about = if dock { "MacDock is running and does this already. The notch takes over when it is closed." } else { "Alt+Tab lifts your open windows into a ring that turns. Let go to switch." };
    if let Some(i) = row(cx, view, y, 59, "Ring of windows", about, &OFF_ON, c.ring_windows as usize) {
        cx.c.ring_windows = i == 1;
    }
    let about = if dock { "MacDock is running and does this already. The notch takes over when it is closed." } else { "Ctrl+Alt+Tab, or a sideways swipe with four fingers, turns through your desktops." };
    if let Some(i) = row(cx, view, y, 60, "Ring of desktops", about, &OFF_ON, c.ring_desktops as usize) {
        cx.c.ring_desktops = i == 1;
    }
    if c.ring_desktops {
        let about = "Turns that ring. Takes the place of Windows' own swipe, which is back when this is off.";
        if let Some(i) = row(cx, view, y, 61, "Four-finger swipe", about, &OFF_ON, c.ring_swipes as usize) {
            cx.c.ring_swipes = i == 1;
        }
    }
    if c.ring_windows || c.ring_desktops {
        if let Some(i) = row(cx, view, y, 62, "Speed of the rings", "How fast they open, turn and close.", &["Slow", "Normal", "Fast"], c.ring_speed) {
            cx.c.ring_speed = i;
        }
    }
    head(cx, view, y, "MOVEMENT");
    if let Some(v) = slider(cx, view, y, 9, "Speed", "How fast the notch opens, closes and changes its shape.", &percent(l.speed), l.speed, (0.5, 2.0), false) {
        cx.c.look.speed = near(v, 1.0, 0.04);
    }
    let ms = |v: f32| format!("{:.2} s", v / 1000.0);
    if let Some(v) = slider(cx, view, y, 10, "Opens after", "How long the mouse rests on it first.", &ms(l.open_after), l.open_after, (0.0, 1000.0), false) {
        cx.c.look.open_after = (v / 10.0).round() * 10.0;
    }
    if let Some(v) = slider(cx, view, y, 11, "Closes after", "How long it waits once the mouse has left.", &ms(l.close_after), l.close_after, (0.0, 2000.0), false) {
        cx.c.look.close_after = (v / 10.0).round() * 10.0;
    }
    if let Some(i) = row(cx, view, y, 21, "Frame rate", "Fewer frames use less power. As the screen is the smoothest.", &["As the screen", "60 on battery", "60 fps", "30 fps"], c.fps) {
        cx.c.fps = i;
        crate::log::count("frame rate setting", i as i64);
    }

    head(cx, view, y, "PAGES");
    tabs(cx, view, y);
    panels(cx, view, y);
    if !cx.ui.inp.down {
        cx.v.carry = None;
    }

    cx.ui.g.text("Start over", r(view.x + 20.0, *y, 560.0, 24.0), St(17.0, 600, false), FG, Al::L);
    cx.ui.g.text("Puts everything on this page back as it came. Nothing else changes.", r(view.x + 20.0, *y + 22.0, 610.0, 22.0), St(15.5, 400, false), DIM, Al::L);
    *y += 52.0;
    // Asks once more, because it cannot be undone.
    let sure = cx.ui.fade(("resetsure", 0), cx.v.sure > cx.ui.now, 12.0) > 0.5;
    if pills(cx, view, y, 58 * 32, &[if sure { "Click again to reset" } else { "Reset the look" }], if sure { 0 } else { 9 }).is_some() {
        if cx.v.sure > cx.ui.now {
            reset(cx.c);
            cx.v.sure = 0.0;
        } else {
            cx.v.sure = cx.ui.now + 4.0;
        }
    }
    *y += 8.0;
}

/// Snaps to the usual value close to it.
fn near(v: f32, usual: f32, reach: f32) -> f32 {
    if (v - usual).abs() < reach { usual } else { v }
}

fn reset(c: &mut Config) {
    let d = Config::default();
    c.look = Look::default();
    (c.surface, c.shape, c.size, c.progress, c.visualizer) = (d.surface, d.shape, d.size, d.progress, d.visualizer);
    (c.decor, c.country, c.always_move, c.fps) = (d.decor, d.country, d.always_move, d.fps);
    (c.tab_order, c.tab_hidden, c.panel_order, c.panel_hidden) = (d.tab_order, d.tab_hidden, d.panel_order, d.panel_hidden);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn starting_over_keeps_everything_else() {
        let mut c = Config { city: "Kochi".into(), surface: 3, size: 4, lyrics: 2, panel_hidden: vec!["Clock".into()], ..Default::default() };
        c.look.tall = 1.3;
        c.look.accent = Some(0.2);
        reset(&mut c);
        assert_eq!(c, Config { city: "Kochi".into(), lyrics: 2, ..Default::default() });
        assert_eq!(SIZE_ORDER.len(), SIZES.len());
        // Every scene can be picked, and only once.
        let mut all: Vec<_> = DAILY.into_iter().chain(RIVALS).chain(FESTIVE).collect();
        all.sort();
        assert!(all.into_iter().eq(0..SCENE_NAMES.len()));
    }
}
