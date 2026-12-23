//! Web, chat, quick controls, launcher and calls.

use super::*;
use crate::net::{chat_url, site_name, tidy_url};
use crate::store::Site;

fn brand(url: &str) -> (Col, &'static str) {
    let has = |s: &str| url.contains(s);
    if has("spotify") {
        (hex(0x1ED760), icons::MUSIC)
    } else if has("music.youtube") {
        (hex(0xE5173F), icons::MUSIC)
    } else if has("youtube") {
        (hex(0xE5173F), icons::PLAY)
    } else {
        // A steady colour per address.
        let h = url.bytes().fold(5u32, |a, b| a.wrapping_mul(33) ^ b as u32) % 6;
        (hex([0x4C8DFF, 0xA66BFF, 0xFF8A3D, 0x2EC4B6, 0xFF5D8F, 0xE0B63A][h as usize]), icons::GLOBE)
    }
}

pub fn web(cx: &mut Cx) {
    let area = r(30.0, 52.0, 690.0, 300.0);
    let n = cx.c.sites.len();
    let rows = (n / 3 + 1) as f32;
    let off = cx.ui.scroller("web", area, rows * 97.0 - 14.0, 280.0, 97.0);
    cx.ui.g.clip(r(26.0, 50.0, 698.0, 290.0));
    let at = |i: usize| r(30.0 + (i % 3) as f32 * 234.0, 52.0 + (i / 3) as f32 * 97.0 - off, 222.0, 83.0);
    let mut gone = None;
    for (i, s) in cx.c.sites.clone().into_iter().enumerate() {
        let b = at(i);
        let h = cx.ui.hit(("site", i), b);
        let (col, icon) = brand(&s.url);
        let base = cx.ui.th.card;
        cx.ui.g.gradient(b, 26.0, (b.x, b.y), (b.x + b.w, b.y + b.h * 0.5), &[(0.0, base.mix(col, 0.36 + 0.1 * h.t)), (1.0, base.mix(col, 0.08 + 0.1 * h.t))]);
        cx.ui.g.rect(r(b.x + 14.0, b.cy() - 24.0, 48.0, 48.0), 14.0, hex(0).a(0.34));
        cx.ui.g.circle(b.x + 38.0, b.cy(), 15.0, col);
        if icon == icons::PLAY {
            cx.ui.g.icon_solid(icon, b.x + 39.0, b.cy(), 14.0, FG);
        } else {
            cx.ui.g.icon(icon, b.x + 38.0, b.cy(), 17.0, hex(0x101010));
        }
        cx.ui.g.text(&s.name, r(b.x + 74.0, b.y + 14.0, 116.0, 28.0), T21M, FG, Al::L);
        let host = s.url.split("://").nth(1).unwrap_or(&s.url);
        cx.ui.g.text(host, r(b.x + 74.0, b.y + 41.0, 116.0, 26.0), T19, DIM, Al::L);
        let mut del = false;
        if h.t > 0.0 {
            let x = cx.ui.hit(("sitex", i), r(b.x + b.w - 34.0, b.y + 4.0, 30.0, 30.0));
            cx.ui.g.icon(icons::CLOSE, b.x + b.w - 19.0, b.y + 19.0, 17.0, DIM.mix(FG, x.t).a(h.t));
            if x.clicked {
                (del, gone) = (true, Some(i));
            }
        }
        if h.clicked && !del {
            cx.act.push(Action::Drawer { tag: s.url.clone(), title: s.name, url: s.url });
        }
    }
    let b = at(n);
    let h = cx.ui.hit(("siteadd", 0), b);
    cx.ui.g.dashed(b.inset(1.0), 24.0, FG.a(0.22 + 0.3 * h.t));
    cx.ui.g.icon(icons::PLUS, b.x + 52.0, b.cy(), 20.0, DIM.mix(FG, h.t));
    cx.ui.g.text("Add a site", r(b.x + 74.0, b.y, 140.0, b.h), T21, DIM.mix(FG, h.t), Al::L);
    cx.ui.g.unclip();
    if h.clicked {
        cx.v.adding = true;
        cx.ui.focus(("sitefield", 0), "");
    }
    if let Some(i) = gone {
        cx.c.sites.remove(i);
    }
    if cx.v.adding {
        if let Some(t) = cx.ui.field(("sitefield", 0), r(30.0, 362.0, 690.0, 48.0), "Type an address and press Enter") {
            if let Some(url) = tidy_url(&t) {
                cx.c.sites.push(Site { name: site_name(&url), url });
            }
        }
        if cx.ui.focus.is_none() {
            cx.v.adding = false;
        }
    } else {
        cx.ui.g.text("Add a site: any page, signed in, one click away.", r(30.0, 380.0, 690.0, 32.0), T20, FG, Al::L);
    }
}

pub fn chat(cx: &mut Cx) {
    let b = r(30.0, 52.0, 690.0, 130.0);
    cx.card(b);
    let on = cx.v.drawer.as_deref() == Some("chat");
    let ok = chat_url(&cx.c.chat);
    cx.ui.g.ring(68.0, b.cy(), 14.0, 2.5, if on { GREEN } else { FAINT });
    if on {
        cx.ui.g.circle(68.0, b.cy(), 7.0, GREEN);
    }
    let line = if on { format!("Showing chat for {}.", cx.c.chat) } else { "Chat overlay is stopped.".into() };
    cx.ui.g.text(&line, r(106.0, b.y, 590.0, b.h), St(23.0, 400, false), FG, Al::L);
    let p = r(30.0, 205.0, 122.0, 46.0);
    if on {
        if cx.ui.button(("chatgo", 0), p, icons::CLOSE, "Stop", hex(0x2A2A2A), FG) {
            cx.act.push(Action::CloseDrawer);
        }
    } else {
        let live = ok.is_some();
        if cx.ui.button(("chatgo", 0), p, icons::PLAY, "Start", if live { FG } else { hex(0x3A3A3A) }, if live { DARK } else { DIM }) {
            match ok {
                Some(url) => cx.act.push(Action::Drawer { tag: "chat".into(), title: "Chat".into(), url }),
                None => cx.ui.focus(("chatfield", 0), ""),
            }
        }
    }
    let id = ("chatfield", 0);
    let hint = if cx.c.chat.is_empty() { "Twitch channel or YouTube live link".to_string() } else { cx.c.chat.clone() };
    if let Some(t) = cx.ui.field(id, r(168.0, 205.0, 552.0, 46.0), &hint) {
        cx.c.chat = t;
    }
}

pub fn controls(cx: &mut Cx) {
    let (sys, au) = (cx.s.sys.clone(), cx.s.audio.clone());
    // Tall sliders.
    for (i, (level, icon)) in [(sys.brightness, icons::SUN), (Some(au.volume), if au.muted { icons::VOLUME_OFF } else { icons::VOLUME })].into_iter().enumerate() {
        let b = r(30.0 + 120.0 * i as f32, 52.0, 105.0, 223.0);
        let id = ("tall", i);
        let h = cx.ui.hit(id, b);
        cx.card(b);
        let Some(level) = level else {
            cx.ui.g.icon(icon, b.cx(), b.y + b.h - 32.0, 32.0, FAINT);
            cx.ui.g.text("n/a", r(b.x, b.y + 12.0, b.w, 32.0), M20, FAINT, Al::C);
            continue;
        };
        let mut v = h.held.then(|| (1.0 - (cx.ui.inp.y - b.y) / b.h).clamp(0.0, 1.0));
        if h.hover && cx.ui.inp.wheel != 0.0 {
            v = Some((level + cx.ui.inp.wheel * 0.05).clamp(0.0, 1.0));
        }
        if let Some(v) = v {
            if i == 0 {
                let _ = cx.cmd.sys.send(SysCmd::Brightness(v));
                cx.s.sys.brightness = Some(v);
            } else {
                let _ = cx.cmd.audio.send(AudioCmd::Volume(v));
            }
        }
        let shown = cx.dragged(id, v, level);
        let y = b.y + b.h * (1.0 - shown);
        cx.ui.g.clip(r(b.x, y, b.w, b.h - (y - b.y)));
        cx.ui.g.rect(b, 28.0, FG.mix(hex(0xFFFFFF), h.t));
        cx.ui.g.unclip();
        let ink = |edge: f32| if y < edge { DARK } else { FG };
        cx.ui.g.icon(icon, b.cx(), b.y + b.h - 32.0, 32.0, ink(b.y + b.h - 32.0));
        cx.ui.g.text(&format!("{}%", (shown * 100.0).round()), r(b.x, b.y + 12.0, b.w, 32.0), M20, ink(b.y + 28.0), Al::C);
    }
    let onoff = |v: Option<bool>| v.map_or("Not found", |v| if v { "On" } else { "Off" }).to_string();
    let (bat, plug) = match sys.battery {
        Some((p, ac)) => (format!("{p}%"), if ac { "Plugged in" } else { "On battery" }),
        None => ("Power".into(), "Plugged in"),
    };
    let ac = sys.battery.is_none_or(|b| b.1);
    let tiles: [(&'static str, String, String, Col, bool); 6] = [
        (icons::WIFI, "Wi-Fi".into(), onoff(sys.wifi), BLUE, sys.wifi == Some(true)),
        (icons::BLUETOOTH, "Bluetooth".into(), onoff(sys.bluetooth), BLUE, sys.bluetooth == Some(true)),
        (icons::MOON, "Night light".into(), "Settings".into(), BLUE, false),
        (icons::BELL_OFF, "Focus".into(), "Settings".into(), BLUE, false),
        (if au.muted { icons::VOLUME_OFF } else { icons::VOLUME }, "Mute".into(), if au.muted { "Muted" } else { "Sound on" }.into(), hex(0xFF9F0A), au.muted),
        (if ac { icons::BOLT } else { icons::BATTERY }, bat, plug.into(), GREEN, false),
    ];
    for (i, (icon, a, b2, col, on)) in tiles.into_iter().enumerate() {
        let b = r(270.0 + 155.0 * (i % 3) as f32, 52.0 + 119.0 * (i / 3) as f32, 140.0, 104.0);
        let h = cx.ui.hit(("tile", i), b);
        let lit = cx.ui.fade(("tileon", i), on, 14.0);
        let base = cx.ui.th.card;
        cx.ui.g.rect(b, 28.0, base.mix(FG, 0.08 * h.t).mix(base.mix(col, 0.3 + 0.1 * h.t), lit));
        let green = i == 5 && ac;
        cx.ui.g.circle(b.x + 35.0, b.y + 34.0, 21.5, if green { GREEN.a(0.22) } else { FG.a(0.1).mix(col, lit) });
        cx.ui.g.icon(icon, b.x + 35.0, b.y + 34.0, 25.0, if green { GREEN } else { FG });
        cx.ui.g.text(&a, r(b.x + 16.0, b.y + 53.0, 122.0, 26.0), T21, FG, Al::L);
        cx.ui.g.text(&b2, r(b.x + 16.0, b.y + 74.0, 122.0, 25.0), T20, FG.a(0.85), Al::L);
        if h.clicked {
            match i {
                0 => {
                    if let Some(w) = sys.wifi {
                        let _ = cx.cmd.sys.send(SysCmd::Wifi(!w));
                        cx.s.sys.wifi = Some(!w);
                    }
                }
                1 => {
                    if let Some(w) = sys.bluetooth {
                        let _ = cx.cmd.sys.send(SysCmd::Bluetooth(!w));
                        cx.s.sys.bluetooth = Some(!w);
                    }
                }
                2 => cx.act.push(Action::Open("ms-settings:nightlight".into())),
                3 => cx.act.push(Action::Open("ms-settings:quiethours".into())),
                4 => {
                    let _ = cx.cmd.audio.send(AudioCmd::ToggleMute);
                }
                _ => cx.act.push(Action::Open("ms-settings:powersleep".into())),
            }
        }
    }
    // Power mode.
    let b = r(30.0, 290.0, 690.0, 60.0);
    cx.ui.g.rect(b, 24.0, hex(0xFFFFFF).a(0.05));
    if let Some(cur) = sys.power {
        // The selected pill slides between positions.
        let e = cx.ui.scroll.entry("power").or_insert((cur as f32, 0.0));
        e.0 = crate::anim::ease(e.0, cur as f32, 16.0, cx.ui.dt);
        let p = e.0;
        if p != cur as f32 {
            cx.ui.moving = true;
        }
        cx.ui.g.rect(r(b.x + 6.0 + p * 229.0, b.y + 6.0, 220.0, 48.0), 18.0, FG);
        for (i, s) in ["Battery", "Balanced", "Performance"].into_iter().enumerate() {
            let q = r(b.x + 6.0 + i as f32 * 229.0, b.y + 6.0, 220.0, 48.0);
            let h = cx.ui.hit(("power", i), q);
            let near = (1.0 - (p - i as f32).abs()).clamp(0.0, 1.0);
            cx.ui.g.text(s, q, T21, DIM.mix(FG, h.t).mix(DARK, near), Al::C);
            if h.clicked {
                let _ = cx.cmd.sys.send(SysCmd::Power(i));
                cx.s.sys.power = Some(i);
            }
        }
    } else {
        cx.ui.g.text("Power mode is not available on this PC", b, T20, FAINT, Al::C);
    }
}

pub fn launch(cx: &mut Cx) {
    for (i, (icon, s)) in [(icons::CAMERA, "Screenshot"), (icons::SCISSORS, "Snip"), ("", "Record")].into_iter().enumerate() {
        let b = r(30.0 + 235.0 * i as f32, 52.0, 220.0, 66.0);
        let h = cx.ui.hit(("cap", i), b);
        let c = cx.ui.th.card.mix(FG, 0.08 * h.t);
        cx.ui.g.rect(b, 24.0, c);
        let w = cx.ui.g.measure(s, T21M);
        let x = b.cx() - (w + 36.0) / 2.0;
        if icon.is_empty() {
            cx.ui.g.circle(x + 12.0, b.cy(), 9.5, RED);
        } else {
            cx.ui.g.icon(icon, x + 12.0, b.cy(), 26.0, FG);
        }
        cx.ui.g.text(s, r(x + 36.0, b.y, w + 8.0, b.h), T21M, FG, Al::L);
        if h.clicked {
            cx.act.push([Action::Screenshot, Action::Snip, Action::Record].into_iter().nth(i).unwrap());
        }
    }
    let mut gone = None;
    for i in 0..6 {
        let x = 83.0 + 116.8 * i as f32;
        let b = r(x - 40.0, 148.0, 80.0, 80.0);
        let h = cx.ui.hit(("app", i), b);
        let app = cx.c.apps.get(i).cloned();
        let Some(p) = app else {
            cx.ui.g.dashed(b, 22.0, FG.a(0.22 + 0.3 * h.t));
            cx.ui.g.icon(icons::PLUS, x, b.cy(), 24.0, DIM.mix(FG, h.t));
            cx.ui.g.text("Add", r(x - 56.0, 238.0, 112.0, 28.0), T20, FG, Al::C);
            if h.clicked {
                cx.act.push(Action::Pick(Pick::App));
            }
            continue;
        };
        let c = cx.ui.th.card.mix(FG, 0.08 * h.t);
        cx.ui.g.rect(b, 22.0, c);
        match cx.thumb(&p) {
            Some(t) => cx.ui.g.image_fit(&t, b.inset(if h.held { 18.0 } else { 14.0 }), 1.0),
            None => cx.ui.g.icon(icons::FILE, x, b.cy(), 30.0, DIM),
        }
        let name = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        cx.ui.g.text(&name, r(x - 56.0, 238.0, 112.0, 28.0), T20, FG, Al::C);
        let mut del = false;
        if h.t > 0.0 {
            let q = r(b.x + 58.0, b.y - 8.0, 30.0, 30.0);
            let k = cx.ui.hit(("appx", i), q);
            cx.ui.g.circle(q.cx(), q.cy(), 13.0, hex(0x3A3A3A).mix(RED, k.t).a(h.t));
            cx.ui.g.icon(icons::CLOSE, q.cx(), q.cy(), 15.0, FG.a(h.t));
            if k.clicked {
                (del, gone) = (true, Some(i));
            }
        }
        if h.clicked && !del {
            cx.act.push(Action::Open(p.to_string_lossy().into_owned()));
            cx.act.push(Action::Collapse);
        }
    }
    if let Some(i) = gone {
        cx.c.apps.remove(i);
    }
}

pub fn calls(cx: &mut Cx) {
    let au = cx.s.audio.clone();
    let mut glide = |name, to: f32| {
        let e = cx.ui.scroll.entry(name).or_insert((0.0, 0.0));
        e.0 = crate::anim::ease(e.0, to.clamp(0.0, 1.0), 14.0, cx.ui.dt);
        cx.ui.moving |= e.0 != to.clamp(0.0, 1.0);
        e.0
    };
    let level = glide("mic", if au.mic_muted { 0.0 } else { au.mic_level.sqrt() });
    let out = glide("out", au.out_level.sqrt());
    let (x, y) = (150.0, 163.0);
    let on = au.has_mic && !au.mic_muted;
    let col = if !au.has_mic { FAINT } else if on { GREEN } else { RED };
    let h = cx.ui.hit(("mic", 0), r(x - 62.0, y - 62.0, 124.0, 124.0));
    cx.ui.g.glow(x, y, 68.0 + 16.0 * level, col.a(0.35 + 0.5 * level));
    let bg = cx.ui.th.bg;
    cx.ui.g.circle(x, y, 59.0, bg.mix(col, 0.24 + 0.08 * h.t));
    cx.ui.g.ring(x, y, 59.0, 3.5, col.a(0.85));
    cx.ui.g.icon(if on { icons::MIC } else { icons::MIC_OFF }, x, y, 48.0, FG);
    let (a, b) = if !au.has_mic { ("No microphone", "Plug one in") } else if !on { ("Muted everywhere", "Click to unmute") } else if level > 0.12 { ("Hearing you", "Click to mute") } else { ("Microphone on", "Click to mute") };
    cx.ui.g.text(a, r(20.0, 236.0, 260.0, 28.0), T21, col, Al::C);
    cx.ui.g.text(b, r(20.0, 262.0, 260.0, 28.0), T20, FG, Al::C);
    if h.clicked && au.has_mic {
        let _ = cx.cmd.audio.send(AudioCmd::ToggleMic);
    }

    let (t, sub) = match &cx.s.sys.call {
        Some((app, _)) => (app.clone(), "is using your microphone"),
        None => ("No call right now".into(), "Ctrl+Alt+M mutes you in every app"),
    };
    cx.ui.g.text(&t, r(296.0, 54.0, 424.0, 34.0), St(24.0, 500, false), FG, Al::L);
    cx.ui.g.icon(icons::HEADPHONES, 306.0, 103.0, 20.0, DIM);
    cx.ui.g.text(sub, r(326.0, 88.0, 394.0, 30.0), T20, DIM, Al::L);

    let rows = [(icons::HEADPHONES, au.out_name.clone(), "Speakers", out, BLUE), (icons::MIC, au.mic_name.clone(), "Microphone", level, GREEN)];
    for (i, (icon, name, kind, lv, col)) in rows.into_iter().enumerate() {
        let b = r(296.0, 132.0 + 62.0 * i as f32, 424.0, 50.0);
        let h = cx.ui.hit(("dev", i), b);
        let base = cx.ui.th.card;
        cx.ui.g.rect(b, 16.0, base.mix(FG, 0.08 * h.t));
        let w = b.w * lv.clamp(0.0, 1.0);
        if w > 2.0 {
            cx.ui.g.clip(r(b.x, b.y, w, b.h));
            cx.ui.g.rect(b, 16.0, col.a(0.24));
            cx.ui.g.unclip();
            cx.ui.g.rect(r(b.x + 8.0, b.y + b.h - 3.0, (w - 8.0).clamp(0.0, b.w - 16.0), 3.0), 1.5, col);
        }
        cx.ui.g.icon(icon, b.x + 26.0, b.cy(), 23.0, FG);
        // "Speakers (Realtek Audio)" reads better as just the device.
        let name = if name.is_empty() { format!("No {}", kind.to_lowercase()) } else { name };
        cx.ui.g.text(&name, r(b.x + 50.0, b.y, 262.0, b.h), T21, FG, Al::L);
        if i == 0 {
            let t = r(b.x + b.w - 84.0, b.y + 7.0, 76.0, 36.0);
            if cx.ui.pill(("test", i), t, "Test", false, T20) {
                let _ = cx.cmd.audio.send(AudioCmd::TestSpeakers);
                continue;
            }
        } else {
            cx.ui.g.icon(icons::RIGHT, b.x + b.w - 24.0, b.cy(), 21.0, DIM);
        }
        if h.clicked {
            cx.act.push(Action::Open("ms-settings:sound".into()));
        }
    }
    let b = r(296.0, 257.0, 216.0, 50.0);
    let c = cx.ui.th.card;
    if cx.ui.button(("cam", 0), b, icons::CAMERA, "Check camera", c, FG) {
        cx.act.push(Action::Open("microsoft.windows.camera:".into()));
    }
}
