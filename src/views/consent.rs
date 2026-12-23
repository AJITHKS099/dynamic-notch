//! Asks once whether a log may be kept. Until there is an answer, nothing is.

use super::*;

pub const HEIGHT: f32 = 384.0;

/// Takes the answer, from here or from the settings.
pub fn answer(cx: &mut Cx, yes: bool) {
    cx.c.log = Some(yes);
    cx.act.push(Action::Log(yes));
}

pub fn draw(cx: &mut Cx) {
    cx.ui.g.text("Help improve Dynamic Notch?", r(30.0, 58.0, 690.0, 36.0), St(25.0, 600, false), FG, Al::C);
    // The promises come first and in full strength; what is kept follows.
    for (i, s) in ["No personal information is taken.", "Nothing is sent to third-party companies.", "It is only used to improve Dynamic Notch."].into_iter().enumerate() {
        let y = 106.0 + 30.0 * i as f32;
        cx.ui.g.icon(icons::CHECK, 196.0, y + 15.0, 20.0, GREEN);
        cx.ui.g.text(s, r(218.0, y, 480.0, 30.0), T21M, FG, Al::L);
    }
    for (i, s) in [
        "With a yes, a small log is kept on this PC: errors, crashes, slow moments,",
        "features used, app and Windows version, screen, memory and graphics chip.",
        "It stays here unless you share it. Settings can show it or turn it off.",
    ]
    .into_iter()
    .enumerate()
    {
        cx.ui.g.text(s, r(30.0, 206.0 + 26.0 * i as f32, 690.0, 26.0), T19, FG.a(0.75), Al::C);
    }
    // Both answers look alike, so that neither is pushed.
    for (i, s) in ["No, keep nothing", "Yes, keep a log"].into_iter().enumerate() {
        let b = r(127.0 + 254.0 * i as f32, 302.0, 242.0, 50.0);
        let h = cx.ui.hit(("consent", i), b);
        let c = cx.ui.th.card.mix(FG, 0.10 + 0.12 * h.t);
        cx.ui.g.rect(b, 25.0, c);
        cx.ui.g.text(s, b, T21M, FG, Al::C);
        if h.clicked {
            answer(cx, i == 1);
        }
    }
}
