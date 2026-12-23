//! Now playing.

use super::*;
use crate::media::clock;

pub fn draw(cx: &mut Cx) {
    let art = r(41.0, 59.0, 138.0, 138.0);
    let Some(m) = cx.s.media.clone() else {
        cx.card(art);
        cx.ui.g.icon(icons::MUSIC, art.cx(), art.cy(), 46.0, FAINT);
        cx.ui.g.text("Nothing playing", r(210.0, 82.0, 480.0, 40.0), St(30.0, 600, false), FG, Al::L);
        cx.ui.g.text("Start a song or video in any app and it shows up here.", r(210.0, 124.0, 510.0, 34.0), T21, DIM, Al::L);
        volume(cx, 249.0);
        return;
    };
    // The art shrinks and dims while paused.
    let live = cx.ui.fade(("live", 0), m.playing, 12.0);
    let a = art.inset(7.0 * (1.0 - live));
    match &m.art {
        Some(i) => cx.ui.g.image(i, a, 26.0, 0.5 + 0.5 * live),
        None => {
            cx.ui.g.rect(a, 26.0, m.accent.a(0.22));
            cx.ui.g.icon(icons::MUSIC, a.cx(), a.cy(), 52.0, m.accent);
        }
    }
    let ring = cx.ui.th.bg;
    cx.ui.g.rect(r(143.0, 161.0, 54.0, 54.0), 18.0, ring);
    cx.ui.g.rect(r(147.5, 165.5, 45.0, 45.0), 14.0, m.accent);
    cx.ui.g.icon(icons::MUSIC, 169.0, 188.0, 26.0, hex(0x141414));

    cx.ui.g.text_fade(&m.title, r(210.0, 80.0, 252.0, 42.0), St(30.0, 650, false), FG);
    cx.ui.g.text_fade(&m.artist, r(210.0, 124.0, 252.0, 34.0), St(23.0, 400, false), m.accent);

    for (i, (x, w, icon, size)) in [(510.0, 68.0, icons::PREV, 32.0), (597.0, 90.0, if m.playing { icons::PAUSE } else { icons::PLAY }, 44.0), (684.0, 68.0, icons::NEXT, 32.0)].into_iter().enumerate() {
        let b = r(x - w / 2.0, 130.0 - w / 2.0, w, w);
        let h = cx.ui.hit(("play", i), b);
        cx.ui.g.rect(b, 22.0, FG.a(0.2 * h.t));
        let z = if h.held { 0.88 } else { 1.0 };
        cx.ui.g.icon_solid(icon, x, 130.0, size * z, FG);
        if h.clicked {
            let _ = cx.cmd.media.send([MediaCmd::Prev, MediaCmd::Toggle, MediaCmd::Next].into_iter().nth(i).unwrap());
        }
    }

    let pb = r(679.0, 12.0, 44.0, 44.0);
    let h = cx.ui.hit(("palette", 0), pb);
    cx.ui.g.rect(pb, 14.0, FG.a(0.04 + 0.12 * h.t));
    cx.ui.g.stroke(pb, 14.0, 1.5, FG.a(0.2));
    cx.ui.g.icon(icons::PALETTE, pb.cx(), pb.cy(), 25.0, DIM.mix(FG, h.t));
    if h.clicked {
        cx.c.art_backdrop = !cx.c.art_backdrop;
    }

    // Words on or off.
    let lb = r(627.0, 12.0, 44.0, 44.0);
    let h = cx.ui.hit(("lyricsbtn", 0), lb);
    let on = cx.c.lyrics > 0;
    cx.ui.g.rect(lb, 14.0, FG.a(if on { 0.12 } else { 0.04 } + 0.1 * h.t));
    cx.ui.g.stroke(lb, 14.0, 1.5, FG.a(0.2));
    cx.ui.g.icon(icons::LYRICS, lb.cx(), lb.cy(), 24.0, if on { FG } else { DIM.mix(FG, h.t) });
    if h.clicked {
        cx.c.lyrics = if on { 0 } else { 2 };
    }
    if on {
        super::lyrics::draw(cx, &m);
    }

    // Progress.
    let bar = r(41.0, 210.0, 670.0, 32.0);
    let (h, v) = cx.ui.slide(("seek", 0), bar);
    let known = m.len > 0.5;
    let actual = if known { (m.now() / m.len) as f32 } else { 0.0 };
    let shown = cx.dragged(("seek", 0), v.filter(|_| known), actual);
    if h.clicked && known {
        let t = shown as f64 * m.len;
        let _ = cx.cmd.media.send(MediaCmd::Seek(t));
        if let Some(x) = &mut cx.s.media {
            (x.pos, x.at) = (t, std::time::Instant::now());
        }
        cx.v.drag = None;
    }
    progress(cx, shown.clamp(0.0, 1.0), &m, live, h.t);
    let mono = St(21.0, 400, true);
    let t = shown as f64 * m.len;
    if known {
        cx.ui.g.text(&clock(t), r(41.0, 236.0, 120.0, 30.0), mono, DIM, Al::L);
        cx.ui.g.text(&format!("-{}", clock(m.len - t)), r(591.0, 236.0, 120.0, 30.0), mono, DIM, Al::R);
    }
    volume(cx, 251.0);
    if m.playing {
        // The bar and the times under it.
        cx.ui.live(r(30.0, 204.0, 690.0, 66.0));
    }
}

fn volume(cx: &mut Cx, y: f32) {
    let (au, level) = (cx.s.audio.muted, cx.s.audio.volume);
    let ic = cx.ui.hit(("vmute", 0), r(270.0, y - 16.0, 40.0, 32.0));
    cx.ui.g.icon(if au { icons::VOLUME_OFF } else { icons::VOLUME }, 291.0, y, 25.0, DIM.mix(FG, ic.t));
    if ic.clicked {
        let _ = cx.cmd.audio.send(AudioCmd::ToggleMute);
    }
    let b = r(321.0, y - 14.0, 157.0, 28.0);
    let (h, v) = cx.ui.slide(("vol", 0), b);
    let mut v = v;
    if h.hover && cx.ui.inp.wheel != 0.0 {
        v = Some((level + cx.ui.inp.wheel * 0.04).clamp(0.0, 1.0));
    }
    if let Some(v) = v {
        let _ = cx.cmd.audio.send(AudioCmd::Volume(v));
    }
    let shown = cx.dragged(("vol", 0), v, level);
    let t = 5.0 + 6.0 * h.t;
    cx.ui.g.rect(r(b.x, y - t / 2.0, b.w, t), t / 2.0, FG.a(0.16));
    cx.ui.g.rect(r(b.x, y - t / 2.0, (b.w * shown).max(t), t), t / 2.0, FG.a(if au { 0.35 } else { 1.0 }));
}

/// A stable pseudo-random height for each step of the "Song shape" bar.
fn shape(i: usize, title: &str) -> f32 {
    let seed = title.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let n = seed.wrapping_add((i as u32).wrapping_mul(2_654_435_761)).wrapping_mul(1_103_515_245) >> 16 & 255;
    0.25 + 0.75 * (n as f32 / 255.0) * (0.6 + 0.4 * (i as f32 * 0.21).sin().abs())
}

fn progress(cx: &mut Cx, p: f32, m: &Media, live: f32, hot: f32) {
    let (x0, x1, y) = (41.0, 711.0, 227.0);
    let x = x0 + (x1 - x0) * p;
    let (col, rest) = (m.accent, FG.a(0.16));
    let t = cx.ui.beat;
    let g = &mut cx.ui.g;
    let track = |g: &mut Gfx| {
        if x + 11.0 < x1 {
            g.rect(r(x + 11.0, y - 2.5, x1 - x - 11.0, 5.0), 2.5, rest);
        }
    };
    let mut thumb = true;
    match cx.c.progress {
        0 => {
            track(g);
            let n = ((x - x0) / 2.0) as usize;
            let end = x - x0;
            let pts: Vec<_> = (0..=n)
                .map(|i| i as f32 * 2.0)
                .chain([end])
                .map(|d| {
                    // Calm at both ends so the line meets the handle.
                    let soft = (d / 14.0).min((x - x0 - d) / 14.0).clamp(0.0, 1.0);
                    (x0 + d, y + (d * std::f32::consts::TAU / 38.0 - t * 3.2).sin() * 6.0 * live * soft)
                })
                .collect();
            g.line(&pts, 4.0, col);
        }
        1 => {
            for i in 0..67 {
                let bx = x0 + i as f32 * 10.0;
                g.rect(r(bx, y - 3.5, 7.0, 7.0), 1.0, if bx < x { col } else { rest });
            }
        }
        2 => {
            track(g);
            let b = r(x0, y - 3.5, (x - x0).max(1.0), 7.0);
            g.gradient(b, 3.5, (x0, 0.0), (x, 0.0), &[(0.0, col.a(0.0)), (1.0, col)]);
            g.glow(x, y, 16.0, col);
            g.circle(x, y, 7.0, FG);
            thumb = false;
        }
        3 => {
            for i in 0..84 {
                let bx = x0 + i as f32 * 8.0;
                let h = 4.0 + 22.0 * shape(i, &m.title);
                g.rect(r(bx, y - h / 2.0, 4.0, h), 2.0, if bx < x { col } else { rest });
            }
            thumb = false;
        }
        4 => {
            track(g);
            g.rect(r(x0, y - 2.5, (x - x0).max(1.0), 5.0), 2.5, col);
        }
        _ => {
            for i in 0..34 {
                let bx = x0 + 9.0 + i as f32 * 19.8;
                let on = bx < x;
                let beat = if on { 1.0 + 0.14 * live * (t * 5.0 - i as f32 * 0.5).sin() } else { 0.85 };
                g.icon_solid(icons::HEART, bx, y, 15.0 * beat, if on { col } else { rest });
            }
            thumb = false;
        }
    }
    if thumb {
        let h = 20.0 + 6.0 * hot;
        g.rect(r(x - 3.0, y - h / 2.0, 6.0, h), 2.5, FG);
    }
}
