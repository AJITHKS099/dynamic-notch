//! The films of the closed notch (`crate::films`), chosen by the date or by hand: in the gap between the clock and the
//! signs, or over the whole of it.

use super::*;
use crate::anim::smooth;
use crate::gfx::Shown;
use crate::world::{Fest, Scene, SCENES};

/// The scene for the `decor` setting: 0 off, 1 by date, then a fixed one.
fn chosen(decor: usize, today: Option<Fest>) -> Option<Scene> {
    match decor {
        0 => None,
        1 => today.map(|f| f.1),
        n => SCENES.get(n - 2).copied(),
    }
}

/// Why the scenes stand still, if they do.
pub fn still(cx: &Cx) -> Option<&'static str> {
    if cx.c.always_move {
        return None;
    }
    if cx.s.sys.battery.is_some_and(|(p, ac)| !ac && p <= 20) {
        return Some("Standing still now to save the battery.");
    }
    (!motion_allowed()).then_some("Standing still now, because Windows' own animation effects are off.")
}
/// Windows' own "Animation effects" switch.
fn motion_allowed() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::*;
    let mut on = windows::core::BOOL(1);
    let _ = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    on.as_bool()
}

/// Does a scene play in the closed notch today?
pub fn any(s: &Shared, c: &Config) -> bool {
    chosen(c.decor, s.fest.now).is_some()
}
/// The film that plays now, if the scene is one.
pub fn film(s: &Shared, c: &Config) -> Option<&'static crate::films::Film> {
    chosen(c.decor, s.fest.now).and_then(crate::gfx::film)
}
/// The closed notch is all film, and its words and signs lie on it.
pub fn whole(s: &Shared, c: &Config) -> bool {
    c.look.whole && c.look.middle == 0 && film(s, c).is_some()
}
/// Three dots while a film is on its way: the graphics driver takes a few seconds over one it has never met.
fn dots(cx: &mut Cx, x: f32, y: f32, still: bool) {
    cx.ui.calm = 1.0 / 30.0;
    let a = smooth(0.5, 1.5, cx.ui.g.film_wait());
    for i in 0..3 {
        let p = if still { 0.5 } else { 0.5 + 0.5 * (cx.ui.now as f32 * 3.6 - i as f32 * 0.9).sin() };
        cx.ui.g.circle(x + (i as f32 - 1.0) * 9.0, y, 2.0 + 0.5 * p, FG.a(a * (0.14 + 0.36 * p)));
    }
}
/// What else there is while a film fills the notch.
#[derive(Clone, Copy, PartialEq)]
pub enum Beside {
    /// Nothing that moves: the film needs no frames but its own.
    Still,
    /// Bars that dance to the music.
    Lively,
    /// A whole page; this is only a small copy on it.
    Page,
}
/// Draws the film over the whole closed notch `b`, enlarged `zoom` times. `geo` is its outline, with what it was made
/// from, unless that masks everything already. True if it is there; then words and signs belong on it.
pub fn fill(cx: &mut Cx, b: R, zoom: f32, geo: Option<(&Geo, [f32; 7])>, beside: Beside) -> bool {
    let Some(f) = film(cx.s, cx.c) else { return false };
    let (still, now) = (still(cx).is_some(), cx.ui.now);
    cx.ui.g.flag = flag(cx.s.fest.colours);
    // Words on a film are light, so a white notch is a dark one under it.
    cx.ui.g.ground = if cx.ui.g.light { hex(0x0E1219) } else { cx.ui.th.bg.a(1.0 - cx.c.look.glass) };
    if let Some((g, key)) = geo.filter(|_| beside == Beside::Still) {
        if cx.ui.g.film_under(f, b, g, key, now, still) {
            cx.v.gap = (!still).then(|| (b, cx.ui.g.pixels(b)));
            cx.ui.calm = if still { 0.0 } else { cx.ui.g.film_pace(f) };
            return true;
        }
    }
    let shown = cx.ui.g.film_all(f, b, zoom, geo.map(|g| g.0), now, still);
    if beside == Beside::Lively && geo.is_some() && shown == Shown::Yes {
        // Something else moves in front of it, so all of it is drawn together.
        cx.ui.live(b);
    }
    cx.v.coming = shown == Shown::Soon;
    if shown == Shown::Yes && !still {
        cx.ui.calm = cx.ui.g.film_pace(f);
    }
    shown == Shown::Yes
}
/// The dots for a film that will fill the whole notch, in the middle of it.
pub fn coming(cx: &mut Cx, x: f32, y: f32) {
    if cx.v.coming {
        let still = still(cx).is_some();
        dots(cx, x, y, still);
    }
}

/// A country's colours, for a film about its day. India's where there are none.
fn flag(codes: &str) -> [crate::films::math::V3; 3] {
    use crate::films::math::hex;
    let c: Vec<_> = codes
        .trim_start_matches('/')
        .chars()
        .map(|c| match c {
            'R' => hex(0xE0202B),
            'W' => hex(0xF6F4EE),
            'B' => hex(0x1F4FC4),
            'G' => hex(0x12914A),
            'Y' => hex(0xFFCF2E),
            'O' => hex(0xFF8A1F),
            'K' => hex(0x2C2C34),
            'L' => hex(0x62B8F0),
            _ => hex(0x8C1D40),
        })
        .collect();
    match c.len() {
        0 => [hex(0xFF9933), hex(0xF6F4EE), hex(0x138808)],
        n => [c[0], c[1 % n], c[2 % n]],
    }
}

/// A strip of the film in the gap between the clock and the signs.
pub fn season(cx: &mut Cx, b: R) {
    let Some(f) = film(cx.s, cx.c).filter(|_| b.w > 50.0) else { return };
    let still = still(cx).is_some();
    if !still {
        cx.ui.calm = cx.ui.g.film_pace(f);
    }
    // On a see-through notch nothing can be painted over, so there the whole frame is drawn again.
    let solid = !cx.ui.g.glass;
    cx.v.gap = solid.then(|| (b, cx.ui.g.pixels(r(b.x - 5.0, b.y, b.w + 10.0, b.h))));
    // Kept clear of the outline. Painting the background makes this enough for a frame of its own.
    let area = r(b.x - 4.0, b.y + 2.2, b.w + 8.0, b.h - 4.4);
    if solid {
        cx.ui.g.rect(area.inset(-0.8), 0.0, cx.ui.th.bg);
    }
    cx.ui.g.flag = flag(cx.s.fest.colours);
    if cx.ui.g.film(f, area, cx.ui.now, still, solid.then_some(cx.ui.th.bg)) == Shown::Soon {
        dots(cx, b.cx(), b.cy(), still);
    }
}

/// A repeatable random number from 0 to 1.
pub fn rnd(a: i32, b: i32) -> f32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFFFF) as f32 / 65535.0
}
/// Even spacing for a handful of things, without an obvious pattern.
pub fn spread(i: i32) -> f32 {
    (i as f32 * 0.618_034).fract()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Scene::*;

    #[test]
    fn setting_picks_a_scene() {
        assert_eq!(chosen(0, Some(("", Snow))), None);
        assert_eq!(chosen(2, None), Some(Snow));
        assert_eq!(chosen(8, None), Some(Diwali));
        assert_eq!(chosen(99, None), None);
        assert_eq!(chosen(1, Some(("", Eggs))), Some(Eggs));
        assert_eq!(chosen(1, None), None);
    }
}
