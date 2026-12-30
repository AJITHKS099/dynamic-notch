//! The lists behind the arrows on the Wi-Fi and Bluetooth tiles.

use super::*;
use crate::near::{Ask, Found, Nearby, Radio, What};

const ROW: f32 = 56.0;
const MORE: f32 = 58.0;

/// A number for a row that stays its own when the list is put in a new order.
fn mark(id: &str) -> usize {
    id.bytes().fold(5381usize, |h, b| h.wrapping_mul(33) ^ b as usize)
}
pub fn icon(w: What) -> &'static str {
    match w {
        What::Net(_) => icons::WIFI,
        What::Audio => icons::HEADPHONES,
        What::Mouse => icons::MOUSE,
        What::Keyboard => icons::KEYBOARD,
        What::Phone => icons::PHONE,
        What::Computer => icons::LAPTOP,
        What::Other => icons::BLUETOOTH,
    }
}

/// Opens a list from its tile.
pub fn open(cx: &mut Cx, r: Radio) {
    cx.v.near = Some(r);
    crate::log::used(if r == Radio::Wifi { "opened the Wi-Fi list" } else { "opened the Bluetooth list" });
    cx.v.near_ask = None;
    cx.s.near = Nearby { looking: true, ..Default::default() };
    cx.ui.scroll.insert("near", (0.0, 0.0));
}

pub fn draw(cx: &mut Cx, radio: Radio) {
    let wifi = radio == Radio::Wifi;
    let on = if wifi { cx.s.sys.wifi } else { cx.s.sys.bluetooth };
    let near = cx.s.near.clone();
    // Asked for a password, or it was refused.
    if let Some(id) = cx.s.near.password.take() {
        ask(cx, id);
    }
    let area = r(22.0, 104.0, 706.0, 262.0);
    if on != Some(true) {
        cx.ui.g.text(if wifi { "Wi-Fi is off" } else { "Bluetooth is off" }, r(30.0, 160.0, 690.0, 34.0), T21, DIM, Al::C);
        if cx.ui.button(("nearon", 0), r(309.0, 206.0, 132.0, 46.0), if wifi { icons::WIFI } else { icons::BLUETOOTH }, "Turn on", FG, DARK) {
            switch(cx, radio, true);
        }
    } else if near.blocked {
        cx.ui.g.text("Windows shows networks only while location is on", r(30.0, 160.0, 690.0, 34.0), T21, DIM, Al::C);
        if cx.ui.button(("nearon", 1), r(265.0, 206.0, 220.0, 46.0), icons::GEAR, "Location settings", FG, DARK) {
            cx.act.push(Action::Open("ms-settings:privacy-location".into()));
        }
    } else if near.list.is_empty() {
        let s = match (near.looking, wifi) {
            (true, _) => "Looking around\u{2026}",
            (_, true) => "No networks in reach",
            _ => "Nothing found. Put your device in pairing mode",
        };
        cx.ui.g.text(s, r(30.0, 180.0, 690.0, 34.0), T21, DIM, Al::C);
    } else {
        let more = |cx: &Cx, f: &Found| (cx.v.near_ask.as_ref() == Some(&f.id)) || (near.pin.is_some() && near.busy.as_ref() == Some(&f.id));
        let total: f32 = near.list.iter().map(|f| ROW + if more(cx, f) { MORE } else { 0.0 }).sum();
        // A row that opened below the edge is brought into view.
        let mut top = 0.0;
        for f in &near.list {
            if more(cx, f) {
                let e = cx.ui.scroll.entry("near").or_insert((0.0, 0.0));
                e.1 = e.1.clamp((top + ROW + MORE - area.h).max(0.0), top);
                break;
            }
            top += ROW;
        }
        let off = cx.ui.scroller("near", area, total, area.h, ROW);
        cx.ui.g.clip(area);
        let mut y = area.y - off;
        for f in &near.list {
            let big = more(cx, f);
            let h = ROW + if big { MORE } else { 0.0 };
            if y + h > area.y && y < area.y + area.h {
                row(cx, f, &near, radio, y, big);
            }
            y += h;
        }
        cx.ui.g.unclip();
    }
    // The heading comes last, so that it takes clicks before a row sliding under it.
    let back = r(30.0, 52.0, 44.0, 44.0);
    let h = cx.ui.hit(("nearback", 0), back);
    cx.ui.g.circle(back.cx(), back.cy(), 21.0, FG.a(0.08 + 0.12 * h.t));
    cx.ui.g.icon(icons::LEFT, back.cx() - 1.0, back.cy(), 24.0, FG);
    if h.clicked {
        cx.v.near = None;
        cx.v.near_ask = None;
        cx.ui.focus = None;
    }
    let name = if wifi { "Wi-Fi" } else { "Bluetooth" };
    let w = cx.ui.g.measure(name, T21M);
    cx.ui.g.text(name, r(88.0, 52.0, w + 8.0, 44.0), T21M, FG, Al::L);
    if on == Some(true) && near.looking && !near.list.is_empty() {
        cx.ui.g.text("Looking\u{2026}", r(100.0 + w, 52.0, 160.0, 44.0), T20, FAINT, Al::L);
    }
    if cx.ui.pill(("nearset", 0), r(478.0, 53.0, 150.0, 41.0), "All settings", false, T20) {
        cx.act.push(Action::Open(if wifi { "ms-settings:network-wifi" } else { "ms-settings:bluetooth" }.into()));
    }
    if let Some(v) = on {
        if cx.ui.pill(("nearsw", 0), r(638.0, 53.0, 82.0, 41.0), if v { "On" } else { "Off" }, v, T20) {
            switch(cx, radio, !v);
        }
    }
}

fn switch(cx: &mut Cx, radio: Radio, on: bool) {
    let wifi = radio == Radio::Wifi;
    let _ = cx.cmd.sys.send(if wifi { SysCmd::Wifi(on) } else { SysCmd::Bluetooth(on) });
    *(if wifi { &mut cx.s.sys.wifi } else { &mut cx.s.sys.bluetooth }) = Some(on);
    cx.v.near_ask = None;
}
/// Opens the password field under a network.
fn ask(cx: &mut Cx, id: String) {
    cx.ui.focus(("nearkey", mark(&id)), "");
    cx.v.near_ask = Some(id);
    cx.v.near_show = false;
}
fn join(cx: &mut Cx, id: &str, key: Option<String>) {
    let _ = cx.cmd.near.send(Ask::Join(id.into(), key));
    cx.s.near.busy = Some(id.into());
    cx.s.near.note = None;
    cx.v.near_ask = None;
}

fn row(cx: &mut Cx, f: &Found, near: &Nearby, radio: Radio, y: f32, big: bool) {
    let n = mark(&f.id);
    let wifi = radio == Radio::Wifi;
    let busy = near.busy.as_ref() == Some(&f.id);
    let b = r(30.0, y, 690.0, ROW - 6.0);
    let h = cx.ui.hit(("near", n), b);
    let base = cx.ui.th.card.mix(BLUE, if f.on { 0.22 } else { 0.0 });
    cx.ui.g.rect(r(b.x, b.y, b.w, b.h + if big { MORE } else { 0.0 }), 20.0, base.mix(FG, 0.08 * h.t));
    if matches!(f.what, What::Net(0 | 1)) {
        cx.ui.g.icon(icons::WIFI, b.x + 28.0, b.cy(), 24.0, FG.a(0.25));
    }
    let c = if f.on { BLUE.mix(FG, 0.35) } else { FG };
    match f.what {
        What::Net(n) => super::wifi(cx, b.x + 28.0, b.cy(), 24.0, n + 1, c),
        w => cx.ui.g.icon(icon(w), b.x + 28.0, b.cy(), 24.0, c),
    }
    let note = near.note.as_ref().filter(|x| x.0 == f.id);
    let full = f.battery.map(|p| format!("Battery {p}%"));
    let (say, col) = match (busy, note) {
        (true, _) if near.pin.is_some() => ("Pairing\u{2026}", DIM),
        (true, _) if f.on => ("Disconnecting\u{2026}", DIM),
        (true, _) if !wifi && !f.known => ("Pairing\u{2026}", DIM),
        (true, _) => ("Connecting\u{2026}", DIM),
        (_, Some((_, s))) => (s.as_str(), hex(0xFFB340)),
        _ if f.on => (full.as_deref().unwrap_or("Connected"), BLUE.mix(FG, 0.35)),
        _ if h.t > 0.5 => (if f.office { "Join in Settings" } else if !wifi && !f.known { "Pair" } else { "Connect" }, FG),
        _ if f.known => (if wifi { "Saved" } else { "Paired" }, FAINT),
        _ if wifi && !f.locked => ("No password", FAINT),
        _ => ("", FAINT),
    };
    // Bluetooth sound can be let go of from here; a mouse or keyboard only by switching it off.
    let free = f.on && !busy && (wifi || !matches!(f.what, What::Mouse | What::Keyboard));
    let mut right = b.x + b.w - 20.0;
    if free {
        let q = r(right - 118.0, b.y + 7.0, 126.0, b.h - 14.0);
        if cx.ui.pill(("nearoff", n), q, "Disconnect", false, T20) {
            let _ = cx.cmd.near.send(Ask::Leave(f.id.clone()));
            if !wifi {
                cx.s.near.busy = Some(f.id.clone());
            }
        }
        right = q.x - 14.0;
    }
    if f.locked {
        cx.ui.g.icon(icons::LOCK, right - 9.0, b.cy(), 18.0, DIM);
        right -= 30.0;
    }
    let w = cx.ui.g.measure(say, T20);
    cx.ui.g.text(say, r(right - w - 4.0, b.y, w + 4.0, b.h), T20, col, Al::R);
    cx.ui.g.text_fade(&f.name, r(b.x + 56.0, b.y, right - w - 24.0 - b.x - 56.0, b.h), T21, FG);
    if h.clicked && !f.on && near.busy.is_none() {
        if f.office {
            cx.act.push(Action::Open("ms-settings:network-wifi".into()));
        } else if wifi && f.locked && !f.known {
            if big {
                cx.v.near_ask = None;
                cx.ui.focus = None;
            } else {
                ask(cx, f.id.clone());
            }
        } else {
            join(cx, &f.id, None);
        }
    }
    if !big {
        return;
    }
    let y = b.y + b.h + 2.0;
    if let Some((pin, both)) = near.pin.as_ref().filter(|_| busy) {
        let s = if *both { format!("Does it show {pin}?") } else { format!("Type {pin} on it, then press Enter") };
        cx.ui.g.text(&s, r(b.x + 56.0, y, 400.0, 46.0), T21, FG, Al::L);
        if *both {
            for (i, (s, ic, bg, fg)) in [("Yes", icons::CHECK, FG, DARK), ("No", icons::CLOSE, hex(0x2C2C2C), FG)].into_iter().enumerate() {
                if cx.ui.button(("nearpin", i), r(b.x + b.w - 214.0 + 104.0 * i as f32, y, 96.0, 44.0), ic, s, bg, fg) {
                    let _ = cx.cmd.near.send(Ask::Same(i == 0));
                    cx.s.near.pin = None;
                }
            }
        }
        return;
    }
    // Buttons named "keep" leave the field its keyboard.
    let id = ("nearkey", n);
    let done = cx.ui.secret(id, r(b.x + 14.0, y, 500.0, 46.0), "Password", cx.v.near_show);
    if cx.ui.icon_button(("keep", 0), b.x + 540.0, y + 23.0, if cx.v.near_show { icons::EYE_OFF } else { icons::EYE }, 22.0) {
        cx.v.near_show = !cx.v.near_show;
    }
    let ready = cx.ui.focus == Some(id) && !cx.ui.focus_buf.is_empty();
    let go = cx.ui.button(("keep", 1), r(b.x + b.w - 120.0, y + 1.0, 106.0, 44.0), icons::CHECK, "Join", if ready { FG } else { FG.a(0.35) }, DARK);
    let key = done.or_else(|| (go && ready).then(|| std::mem::take(&mut cx.ui.focus_buf)));
    if let Some(k) = key.filter(|k| !k.is_empty()) {
        cx.ui.focus = None;
        join(cx, &f.id, Some(k));
    }
}
