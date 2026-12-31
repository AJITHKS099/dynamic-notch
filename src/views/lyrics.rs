//! The song's words: a few lines under the player, or one in the closed notch.

use super::*;
use crate::lyrics::Lyrics;

/// Extra height of the music panel while words are showing.
pub const ROOM: f32 = 156.0;
const STEP: f32 = 37.0;

/// Words for the song that is on now.
pub fn words(s: &Shared) -> Option<&Lyrics> {
    let m = s.media.as_ref()?;
    s.lyrics.as_ref().filter(|l| !l.lines.is_empty() && l.song.title == m.title && l.song.artist == m.artist)
}

/// Lines appear a touch early, so they can be read as they are sung.
fn now(m: &Media) -> f32 {
    m.now() as f32 + 0.2
}

/// Wakes the island when the next line begins.
fn next(cx: &mut Cx, m: &Media, at: Option<f32>) {
    if let Some(t) = at.filter(|_| m.playing) {
        cx.v.wake_in(t - now(m));
    }
}

/// How far a line that is `over` too long has moved to the left: it waits a moment, and shows its last words
/// before the next line comes.
fn slip(t: f32, len: f32, over: f32) -> f32 {
    let (lead, tail) = ((len * 0.2).min(0.9), (len * 0.18).min(0.8));
    let p = ((t - lead) / (len - lead - tail).max(0.1)).clamp(0.0, 1.0);
    // Even in the middle, so that it can be read, and soft at both ends.
    over * (p * 0.6 + crate::anim::smooth(0.0, 1.0, p) * 0.4)
}
/// The same for the line being sung now, gliding over small corrections of the player's clock.
fn slide(cx: &mut Cx, m: &Media, id: f32, from: f32, until: Option<f32>, over: f32, area: R) -> f32 {
    let len = until.map_or(6.0, |u| u - from).max(0.4);
    let to = slip(now(m) - from, len, over);
    let was = cx.v.slid;
    let off = if was.0 != id || (to - was.1).abs() > 60.0 { to } else { crate::anim::ease(was.1, to, 14.0, cx.ui.dt) };
    cx.v.slid = (id, off);
    if m.playing && off < over {
        cx.ui.live(area);
    }
    off
}

pub fn draw(cx: &mut Cx, m: &Media) {
    let Some(l) = words(cx.s) else { return };
    let at = l.at(now(m)).map_or(-1.0, |i| i as f32);
    let after = l.lines.get((at + 1.0) as usize).map(|l| l.0);
    // A seek jumps; the next line glides.
    let was = cx.v.lyric;
    let pos = if (at - was).abs() > 3.0 { at } else { crate::anim::ease(was, at, 9.0, cx.ui.dt) };
    let around: Vec<(usize, f32, Box<str>)> = ((pos.floor() - 2.0).max(0.0) as usize..).take(7).filter_map(|i| l.lines.get(i).map(|x| (i, x.0, x.1.clone()))).collect();
    cx.v.lyric = pos;
    if pos != at {
        cx.ui.moving = true;
        cx.ui.g.glide = true;
    }
    let area = r(41.0, 281.0, 670.0, ROOM - 14.0);
    cx.ui.g.clip(area);
    for (i, t, s) in around {
        let y = area.y + 36.0 + (i as f32 - pos) * STEP;
        // Clear at the current line, melting away towards both edges.
        let far = (i as f32 - pos).abs();
        let edge = ((y - area.y + 26.0) / 26.0).min((area.y + area.h - y - 20.0) / 34.0).clamp(0.0, 1.0);
        let lit = (1.0 - far).max(0.0);
        if edge <= 0.0 {
            continue;
        }
        let b = r(area.x, y, area.w, STEP);
        let h = cx.ui.hit(("lyric", i % 16), if area.has(cx.ui.inp.x, cx.ui.inp.y) { b } else { r(0.0, 0.0, 0.0, 0.0) });
        let col = FG.a((0.34 + 0.66 * lit).max(0.34 + 0.4 * h.t) * edge);
        let (st, s) = (St(25.0, 600, false), if s.is_empty() { "♪" } else { &*s });
        let over = if i as f32 == at && cx.c.slide_words { cx.ui.g.measure(s, st) - b.w } else { 0.0 };
        if over > 0.0 {
            let off = slide(cx, m, at, t, after, over, area);
            cx.ui.g.text_slid(s, b, st, col, off);
        } else {
            cx.ui.g.text(s, b, st, col, Al::L);
        }
        if h.clicked && m.len > 0.5 {
            let _ = cx.cmd.media.send(MediaCmd::Seek(t as f64));
            if let Some(x) = &mut cx.s.media {
                (x.pos, x.at) = (t as f64, std::time::Instant::now());
            }
        }
    }
    cx.ui.g.unclip();
    cx.ui.g.glide = cx.ui.g.glide && cx.v.gliding;
    next(cx, m, after);
}

/// True when the closed notch makes room for the words.
pub fn on_notch(s: &Shared, c: &Config, v: &View) -> bool {
    c.lyrics == 2 && c.look.song && s.sys.call.is_none() && v.timer.is_none() && s.media.as_ref().is_some_and(|m| m.playing) && words(s).is_some()
}

/// The current line between the cover and the visualizer.
pub fn line(cx: &mut Cx, m: &Media, b: R) {
    let Some(l) = words(cx.s) else { return };
    let at = l.at(now(m));
    let after = l.lines.get(at.map_or(0, |i| i + 1)).map(|l| l.0);
    let s: Box<str> = at.map_or("".into(), |i| l.lines[i].1.clone());
    let id = at.map_or(-1.0, |i| i as f32);
    if cx.v.notch_line.0 != id {
        cx.v.notch_line = (id, 0.0);
    }
    let t = crate::anim::ease(cx.v.notch_line.1, 1.0, 12.0, cx.ui.dt);
    cx.v.notch_line.1 = t;
    if t < 1.0 {
        cx.ui.moving = true;
        cx.ui.g.glide = true;
    }
    // Before the first words and in long pauses, the title.
    let (s, col) = if s.is_empty() { (m.title.as_str(), DIM) } else { (&*s, FG) };
    let (st, place) = (St(20.0, 500, false), r(b.x, b.y + (1.0 - t) * 8.0, b.w, b.h));
    let over = if col == FG && cx.c.slide_words { cx.ui.g.measure(s, st) - b.w } else { 0.0 };
    if over > 0.0 {
        let from = at.and_then(|i| words(cx.s).map(|l| l.lines[i].0)).unwrap_or(0.0);
        let off = slide(cx, m, id, from, after, over, b);
        cx.ui.g.text_slid(s, place, st, col.a(t), off);
    } else {
        cx.ui.g.text_fade(s, place, st, col.a(t));
    }
    cx.ui.g.glide = cx.v.gliding;
    next(cx, m, after);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_long_line_shows_its_end_in_time() {
        for len in [0.5, 2.0, 5.0, 20.0] {
            assert_eq!(slip(0.0, len, 100.0), 0.0, "starts at its beginning");
            assert_eq!(slip(len - (len * 0.1).min(0.7), len, 100.0), 100.0, "{len}: its end is seen before the next line");
            assert!((1..100).all(|i| slip(len * i as f32 / 100.0, len, 100.0) >= slip(len * (i - 1) as f32 / 100.0, len, 100.0)));
        }
    }
}
