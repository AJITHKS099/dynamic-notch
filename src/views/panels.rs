//! Web, quick controls, launcher and calls.

use super::*;
use crate::net::{site_name, tidy_url};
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
            cx.act.push(Action::Open(s.url));
            cx.act.push(Action::Collapse);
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
        cx.ui.g.text("Pages open in your own browser.", r(30.0, 380.0, 690.0, 32.0), T20, FG, Al::L);
    }
}

pub fn controls(cx: &mut Cx) {
    // The tiles and the list behind an arrow take each other's place.
    let list = cx.v.near;
    let t = cx.ui.fade(("nearin", 0), list.is_some(), 15.0);
    let (seen, shift) = if list.is_some() { (t, (1.0 - t) * 26.0) } else { (1.0 - t, t * -26.0) };
    if seen < 1.0 {
        cx.ui.g.layer(None, r(0.0, 46.0, W, 334.0), seen);
    }
    cx.ui.enter(shift, 0.0);
    match list {
        Some(l) => nearby::draw(cx, l),
        None => tiles(cx),
    }
    cx.ui.leave(shift, 0.0);
    if seen < 1.0 {
        cx.ui.g.unlayer();
    }
}

/// The brightness slider's lowest part darkens the picture, for less than the screen's own minimum.
const FLOOR: f32 = 0.27;

/// Where the slider stands.
fn place(level: f32, dim: f32) -> f32 {
    if dim > 0.0 { FLOOR * (1.0 - dim) } else { FLOOR + (1.0 - FLOOR) * level }
}
/// The screen's own level, and the extra dimming.
fn split(p: f32) -> (f32, f32) {
    (((p - FLOOR) / (1.0 - FLOOR)).max(0.0), (1.0 - p / FLOOR).max(0.0))
}
/// A step of the wheel. It rests at the screen's minimum, so that nobody goes below by accident.
fn turn(p: f32, by: f32) -> f32 {
    let to = (p + by).clamp(0.0, 1.0);
    if (p - FLOOR) * (to - FLOOR) < -1e-6 { FLOOR } else { to }
}

fn look(cx: &Cx) -> crate::night::Look {
    crate::night::Look { night: cx.c.night, warmth: cx.c.warmth, mono: cx.c.mono, dim: cx.v.dim, slow: false }
}

fn onoff(v: Option<bool>) -> String {
    v.map_or("Not found", |v| if v { "On" } else { "Off" }).into()
}
/// The two lines on the Wi-Fi tile: the network, or just on and off. The sign beside them shows how strong it is.
fn net_words(on: Option<bool>, net: Option<&(String, u8)>) -> (String, String) {
    match net.filter(|_| on == Some(true)) {
        Some((name, bars)) => (name.clone(), if *bars == 0 { "No signal" } else { "Connected" }.into()),
        None => ("Wi-Fi".into(), if on == Some(true) { "Not joined".into() } else { onoff(on) }),
    }
}
/// The same for Bluetooth: the device, its battery if it tells, and how many more there are.
fn dev_words(on: Option<bool>, l: &[Linked]) -> (String, String) {
    let Some(d) = l.first().filter(|_| on == Some(true)) else { return ("Bluetooth".into(), onoff(on)) };
    let s = match (d.battery, l.len() - 1) {
        (Some(b), 0) => format!("{b}% battery"),
        (Some(b), n) => format!("{b}%, +{n} more"),
        (None, 0) => "Connected".into(),
        (None, n) => format!("On, +{n} more"),
    };
    (d.name.clone(), s)
}
/// And for the hotspot: how many devices use it, or what is in the way.
fn spot_words(s: Option<Hotspot>) -> String {
    match s {
        None => "Not found".into(),
        Some(Hotspot::On(0)) => "On".into(),
        Some(Hotspot::On(1)) => "1 device".into(),
        Some(Hotspot::On(n)) => format!("{n} devices"),
        Some(Hotspot::Off) => "Off".into(),
        Some(Hotspot::Busy) => "One moment".into(),
        Some(Hotspot::Offline) => "No internet".into(),
        Some(Hotspot::Failed(why)) => why.into(),
    }
}

fn tiles(cx: &mut Cx) {
    let (sys, au) = (cx.s.sys.clone(), cx.s.audio.clone());
    // Tall sliders.
    let sun = if cx.v.dim > 0.0 { icons::MOON } else { icons::SUN };
    for (i, (level, icon)) in [(sys.brightness.map(|b| place(b, cx.v.dim)), sun), (Some(au.volume), if au.muted { icons::VOLUME_OFF } else { icons::VOLUME })].into_iter().enumerate() {
        let b = r(30.0 + 120.0 * i as f32, 52.0, 105.0, 223.0);
        let id = ("tall", i);
        let h = cx.ui.hit(id, b);
        cx.card(b);
        let Some(level) = level else {
            cx.ui.g.icon(icon, b.cx(), b.y + b.h - 32.0, 32.0, FAINT);
            cx.ui.g.text("n/a", r(b.x, b.y + 12.0, b.w, 32.0), M20, FAINT, Al::C);
            continue;
        };
        // For a moment after a change the wish counts, not what Windows still reports.
        let (wish, at) = cx.v.want[i];
        let base = if cx.ui.now - at < 1.5 { wish } else { level };
        let mut v = h.held.then(|| (1.0 - (cx.ui.inp.y - b.y) / b.h).clamp(0.0, 1.0));
        if h.hover && cx.ui.inp.wheel != 0.0 {
            let by = cx.ui.inp.wheel * 0.05;
            v = Some(if i == 0 { turn(base, by) } else { (base + by).clamp(0.0, 1.0) });
        }
        if let Some(v) = v {
            // Brightness is set on letting go (see `bright`); volume follows along.
            if i == 0 {
                if !h.held || cx.ui.inp.released {
                    let _ = cx.cmd.bright.send(crate::bright::Want::Level(split(v).0, h.held));
                }
                // The extra dimming is ours, and quick enough to follow the hand.
                let dim = split(v).1;
                if dim != cx.v.dim {
                    if cx.v.dim == 0.0 {
                        cx.v.dim_from = f32::MAX;
                        crate::log::used("dimmed below the minimum");
                    }
                    cx.v.dim = dim;
                    let _ = cx.cmd.night.send(look(cx));
                }
            } else if (v - wish).abs() >= 0.004 || at == 0.0 || cx.ui.inp.released {
                let _ = cx.cmd.audio.send(AudioCmd::Volume(v));
            }
            cx.v.want[i] = (v, cx.ui.now.max(0.001));
        }
        let to = v.unwrap_or(base);
        let e = cx.ui.scroll.entry(["tall0", "tall1"][i]).or_insert((to, 0.0));
        e.0 = crate::anim::ease(e.0, to, if h.held { 45.0 } else { 18.0 }, cx.ui.dt);
        let shown = e.0;
        cx.ui.moving |= shown != to;
        let y = b.y + b.h * (1.0 - shown);
        cx.ui.g.clip(r(b.x, y, b.w, b.h - (y - b.y)));
        cx.ui.g.rect(b, 28.0, FG.mix(hex(0xFFFFFF), h.t));
        cx.ui.g.unclip();
        let ink = |edge: f32| if y < edge { DARK } else { FG };
        cx.ui.g.icon(icon, b.cx(), b.y + b.h - 32.0, 32.0, ink(b.y + b.h - 32.0));
        let mut words = format!("{}%", (to * 100.0).round());
        if i == 0 {
            let (level, dim) = split(to);
            words = if dim > 0.0 { format!("-{}%", (dim * 100.0).round().max(1.0)) } else { format!("{}%", (level * 100.0).round()) };
            // Marks where the screen's own range ends.
            let m = b.y + b.h * (1.0 - FLOOR);
            cx.ui.g.rect(r(b.cx() - 14.0, m - 1.0, 28.0, 2.0), 1.0, ink(m).a(0.3));
        }
        cx.ui.g.text(&words, r(b.x, b.y + 12.0, b.w, 32.0), M20, ink(b.y + 28.0), Al::C);
    }
    // Scrolling over the night light makes it warmer or cooler.
    let over = r(580.0, 52.0, 140.0, 104.0).has(cx.ui.inp.x, cx.ui.inp.y);
    if over && cx.c.night && cx.ui.inp.wheel != 0.0 {
        cx.c.warmth = (cx.c.warmth + cx.ui.inp.wheel * 0.05).clamp(0.0, 1.0);
        let _ = cx.cmd.night.send(look(cx));
    }
    let night = match (cx.c.night, over) {
        (true, true) => format!("Scroll: {:.0}%", cx.c.warmth * 100.0),
        (on, _) => onoff(Some(on)),
    };
    let (net, joined) = net_words(sys.wifi, sys.net.as_ref());
    let (dev, full) = dev_words(sys.bluetooth, &cx.s.linked);
    // Windows counts five bars, the sign has four parts.
    let bars = sys.net.as_ref().filter(|_| sys.wifi == Some(true)).map(|n| (n.1.min(5) * 4).div_ceil(5));
    // Where the notch shows the messages itself, Do Not Disturb has to stay on, or Windows would show them too.
    // Focus then quiets the notch, like the bell.
    let ours = cx.c.notices == crate::notify::CHATS && cx.c.banners.1;
    let focus = if ours { Some(cx.c.quiet) } else { sys.focus };
    let tiles: [(&'static str, String, String, Col, bool); 6] = [
        (icons::WIFI, net, joined, BLUE, sys.wifi == Some(true)),
        (icons::BLUETOOTH, dev, full, BLUE, sys.bluetooth == Some(true)),
        (icons::MOON, "Night light".into(), night, hex(0xFF9A3C), cx.c.night),
        (icons::BELL_OFF, "Focus".into(), focus.map_or("Not found", |f| if f { "On" } else { "Off" }).into(), hex(0x8E7BFF), focus == Some(true)),
        (icons::HOTSPOT, "Hotspot".into(), spot_words(sys.hotspot), hex(0x34C759), matches!(sys.hotspot, Some(Hotspot::On(_)))),
        (icons::CONTRAST, "B&W screen".into(), onoff(Some(cx.c.mono)), hex(0x9A9AA2), cx.c.mono),
    ];
    for (i, (icon, a, b2, col, on)) in tiles.into_iter().enumerate() {
        let b = r(270.0 + 155.0 * (i % 3) as f32, 52.0 + 119.0 * (i / 3) as f32, 140.0, 104.0);
        let h = cx.ui.hit(("tile", i), b);
        let lit = cx.ui.fade(("tileon", i), on, 14.0);
        let base = cx.ui.th.card;
        cx.ui.g.rect(b, 28.0, base.mix(FG, 0.08 * h.t).mix(base.mix(col, 0.3 + 0.1 * h.t), lit));
        cx.ui.g.circle(b.x + 35.0, b.y + 34.0, 21.5, FG.a(0.1).mix(col, lit));
        match bars.filter(|_| i == 0) {
            Some(n) => wifi(cx, b.x + 35.0, b.y + 34.0, 25.0, n, FG),
            None => cx.ui.g.icon(icon, b.x + 35.0, b.y + 34.0, 25.0, FG),
        }
        cx.ui.g.text_fade(&a, r(b.x + 16.0, b.y + 53.0, 118.0, 26.0), T21, FG);
        cx.ui.g.text(&b2, r(b.x + 16.0, b.y + 74.0, 122.0, 25.0), T20, FG.a(0.85), Al::L);
        // The arrow to what is in reach.
        if (i == 0 && sys.wifi.is_some()) || (i == 1 && sys.bluetooth.is_some()) {
            let q = r(b.x + b.w - 50.0, b.y + 12.0, 44.0, 44.0);
            let h = cx.ui.hit(("tilego", i), q);
            cx.ui.g.circle(q.cx(), q.cy(), 17.0, FG.a(0.10 + 0.16 * h.t));
            cx.ui.g.icon(icons::RIGHT, q.cx() + 1.0, q.cy(), 21.0, FG);
            if h.clicked {
                nearby::open(cx, [crate::near::Radio::Wifi, crate::near::Radio::Bluetooth][i]);
            }
        }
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
                2 => {
                    cx.c.night = !cx.c.night;
                    crate::log::used("switched the night light");
                    let _ = cx.cmd.night.send(look(cx));
                }
                3 => {
                    if ours {
                        cx.c.quiet = !cx.c.quiet;
                        crate::log::used("switched Focus");
                    } else if let Some(f) = sys.focus {
                        let _ = cx.cmd.sys.send(SysCmd::Focus(!f));
                        crate::log::used("switched Focus");
                        cx.s.sys.focus = Some(!f);
                    }
                }
                4 => {
                    let on = !matches!(sys.hotspot, Some(Hotspot::On(_)));
                    if !matches!(sys.hotspot, None | Some(Hotspot::Busy | Hotspot::Offline)) {
                        let _ = cx.cmd.sys.send(SysCmd::Hotspot(on));
                        crate::log::used("switched the hotspot");
                        cx.s.sys.hotspot = Some(Hotspot::Busy);
                    }
                }
                _ => {
                    cx.c.mono = !cx.c.mono;
                    crate::log::used("switched black and white");
                    let _ = cx.cmd.night.send(look(cx));
                }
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
                crate::log::used("changed the power mode");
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
    // Two big switches: every app's microphone, and every app's camera.
    let on = au.has_mic && !au.mic_muted;
    let mic = if !au.has_mic { ("No mic", "Plug one in", FAINT) } else if !on { ("Mic muted", "Unmute", RED) } else { (if level > 0.12 { "Hearing you" } else { "Mic on" }, "Mute", GREEN) };
    let cam = cx.s.sys.camera;
    let asking = crate::camera::ASKING.load(std::sync::atomic::Ordering::Relaxed);
    let camera = match cam {
        None => ("No camera", "Plug one in", FAINT),
        Some(_) if asking => ("Asking you", "See the prompt", hex(0xFF9F0A)),
        Some(Access::Blocked) => ("Camera off", "Turn on", RED),
        Some(Access::InUse) => ("Camera in use", "Turn off", GREEN),
        Some(Access::Allowed) => ("Camera on", "Turn off", GREEN),
    };
    let seen = cam.is_some_and(|c| c != Access::Blocked);
    for (i, (x, (a, b, col), icon, level, there)) in [(84.0, mic, if on { icons::MIC } else { icons::MIC_OFF }, level, au.has_mic), (216.0, camera, if seen { icons::VIDEO } else { icons::VIDEO_OFF }, (cam == Some(Access::InUse)) as i32 as f32 * 0.4, cam.is_some() && !asking)].into_iter().enumerate() {
        let y = 150.0;
        let h = cx.ui.hit(("mic", i), r(x - 54.0, y - 54.0, 108.0, 108.0));
        cx.ui.g.glow(x, y, 56.0 + 14.0 * level, col.a(0.35 + 0.5 * level));
        let bg = cx.ui.th.bg;
        cx.ui.g.circle(x, y, 49.0, bg.mix(col, 0.24 + 0.08 * h.t));
        cx.ui.g.ring(x, y, 49.0, 3.0, col.a(0.85));
        cx.ui.g.icon(icon, x, y, 40.0, FG);
        cx.ui.g.text(a, r(x - 66.0, 212.0, 132.0, 28.0), T21, col, Al::C);
        cx.ui.g.text(b, r(x - 66.0, 238.0, 132.0, 28.0), T20, FG, Al::C);
        if h.clicked && there {
            if i == 0 {
                let _ = cx.cmd.audio.send(AudioCmd::ToggleMic);
            } else {
                cx.c.camera_off = seen;
                let _ = cx.cmd.sys.send(SysCmd::Camera(!seen));
                crate::log::used("switched the camera");
            }
        }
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
    if let Some(app) = &cx.s.sys.camera_app {
        cx.ui.g.text(&format!("{app} is filming"), r(526.0, 257.0, 194.0, 50.0), T20, GREEN, Al::L);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_name_what_is_connected() {
        let d = |n: &str, battery| Linked { name: n.into(), what: crate::near::What::Audio, battery };
        let two = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(dev_words(Some(true), &[d("Buds", Some(80)), d("Mouse", None)]), two("Buds", "80%, +1 more"));
        assert_eq!(dev_words(Some(true), &[d("Buds", Some(80))]), two("Buds", "80% battery"));
        assert_eq!(dev_words(Some(true), &[d("Buds", None)]), two("Buds", "Connected"));
        assert_eq!(dev_words(Some(false), &[d("Buds", None)]), two("Bluetooth", "Off"));
        assert_eq!(net_words(Some(true), Some(&("Home".into(), 4))), two("Home", "Connected"));
        assert_eq!(net_words(Some(true), None), two("Wi-Fi", "Not joined"));
        assert_eq!(net_words(Some(false), Some(&("Home".into(), 4))), two("Wi-Fi", "Off"));
    }
    #[test]
    fn the_slider_goes_below_the_minimum() {
        for (level, dim) in [(1.0, 0.0), (0.4, 0.0), (0.0, 0.0), (0.0, 0.5), (0.0, 1.0)] {
            let (a, b) = split(place(level, dim));
            assert!((a - level).abs() < 1e-5 && (b - dim).abs() < 1e-5, "{level} {dim}: {a} {b}");
        }
        assert_eq!(turn(FLOOR + 0.02, -0.05), FLOOR, "rests at the minimum");
        assert!(turn(FLOOR, -0.05) < FLOOR);
        assert_eq!(turn(FLOOR - 0.02, 0.05), FLOOR, "and on the way up");
        assert_eq!(split(FLOOR), (0.0, 0.0));
    }
}
