//! Asks once, after installing or updating, whether chat messages may show in the notch. What that needs in Windows is
//! said here first and done only with a yes.

use super::*;

pub const HEIGHT: f32 = 354.0;

pub fn open(c: &Config) -> bool {
    !c.chats_asked && c.notices == 0
}

pub fn draw(cx: &mut Cx) {
    cx.ui.g.text("Show chat messages in the notch?", r(30.0, 58.0, 690.0, 36.0), St(25.0, 600, false), FG, Al::C);
    for (i, s) in ["Says who wrote on WhatsApp, Discord and the like.", "Nothing is kept, and nothing leaves this PC."].into_iter().enumerate() {
        let y = 106.0 + 30.0 * i as f32;
        cx.ui.g.icon(icons::CHECK, 144.0, y + 15.0, 20.0, GREEN);
        cx.ui.g.text(s, r(166.0, y, 560.0, 30.0), T21M, FG, Al::L);
    }
    let small = if crate::banners::off() {
        [
            "With a yes, Windows notifications are turned on, together with Do not disturb,",
            "so that Windows still shows no pop-ups of its own.",
            "Switching this off in the settings puts both back.",
        ]
    } else {
        ["With a yes, the notch reads new Windows notifications to see who wrote.", "Your notification settings in Windows stay as they are.", "The settings can switch this off at any time."]
    };
    for (i, s) in small.into_iter().enumerate() {
        cx.ui.g.text(s, r(30.0, 176.0 + 26.0 * i as f32, 690.0, 26.0), T19, FG.a(0.75), Al::C);
    }
    for (i, s) in ["No, thanks", "Yes, show them"].into_iter().enumerate() {
        let b = r(127.0 + 254.0 * i as f32, 272.0, 242.0, 50.0);
        let h = cx.ui.hit(("chatask", i), b);
        cx.ui.g.rect(b, 25.0, cx.ui.th.card.mix(FG, 0.10 + 0.12 * h.t));
        cx.ui.g.text(s, b, T21M, FG, Al::C);
        if h.clicked {
            cx.c.chats_asked = true;
            if i == 1 {
                choose(cx, crate::notify::CHATS);
            }
        }
    }
}

/// Another choice of which messages are shown, from here or from the settings.
pub fn choose(cx: &mut Cx, mode: usize) {
    cx.c.notices = mode;
    cx.c.chats_asked = true;
    let _ = cx.cmd.notify.send(crate::notify::Say::Choose(mode));
    crate::log::count("messages in the notch", mode as i64);
}
