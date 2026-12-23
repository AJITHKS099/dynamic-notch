//! Asks once whether a log may be kept. Until there is an answer, nothing is.

use super::*;

pub const HEIGHT: f32 = 384.0;

/// Is there something to ask? Someone who allowed a log before it could be sent is asked about the sending.
pub fn open(c: &Config) -> bool {
    c.log.is_none() || (c.log == Some(true) && c.send.is_none() && crate::log::can_send())
}

/// Takes the answer, from here or from the settings. `send` is None where sending was not asked about.
pub fn answer(cx: &mut Cx, keep: bool, send: Option<bool>) {
    cx.c.log = Some(keep);
    cx.c.send = send;
    cx.act.push(Action::Log(keep, keep && send == Some(true)));
}

pub fn draw(cx: &mut Cx) {
    let (sends, kept) = (crate::log::can_send(), cx.c.log == Some(true));
    cx.ui.g.text("Help improve Dynamic Notch?", r(30.0, 58.0, 690.0, 36.0), St(25.0, 600, false), FG, Al::C);
    // The promises come first and in full strength; what is kept follows.
    for (i, s) in ["No personal information is taken.", if sends { "It is not shared with third-party companies." } else { "Nothing is sent to third-party companies." }, "It is only used to improve Dynamic Notch."].into_iter().enumerate() {
        let y = 106.0 + 30.0 * i as f32;
        cx.ui.g.icon(icons::CHECK, 186.0, y + 15.0, 20.0, GREEN);
        cx.ui.g.text(s, r(208.0, y, 490.0, 30.0), T21M, FG, Al::L);
    }
    let small = if sends {
        [
            "With a yes, a small log goes to the developer once a week: errors, crashes,",
            "slow moments, features used, app and Windows version, screen, memory and",
            "graphics chip. Settings can show it, keep it on this PC, or turn it off.",
        ]
    } else {
        [
            "With a yes, a small log is kept on this PC: errors, crashes, slow moments,",
            "features used, app and Windows version, screen, memory and graphics chip.",
            "It stays here unless you share it. Settings can show it or turn it off.",
        ]
    };
    for (i, s) in small.into_iter().enumerate() {
        cx.ui.g.text(s, r(30.0, 206.0 + 26.0 * i as f32, 690.0, 26.0), T19, FG.a(0.75), Al::C);
    }
    // Both answers look alike, so that neither is pushed.
    let words = match (sends, kept) {
        (true, true) => ["No, keep it here", "Yes, send it weekly"],
        (true, false) => ["No, keep nothing", "Yes, send it weekly"],
        _ => ["No, keep nothing", "Yes, keep a log"],
    };
    for (i, s) in words.into_iter().enumerate() {
        let b = r(127.0 + 254.0 * i as f32, 302.0, 242.0, 50.0);
        let h = cx.ui.hit(("consent", i), b);
        let c = cx.ui.th.card.mix(FG, 0.10 + 0.12 * h.t);
        cx.ui.g.rect(b, 25.0, c);
        cx.ui.g.text(s, b, T21M, FG, Al::C);
        if h.clicked {
            answer(cx, kept || i == 1, sends.then_some(i == 1));
        }
    }
}
