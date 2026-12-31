//! Files to and from other computers on the same network.

use super::*;
use crate::lan::Ask;

const TITLE: R = r(276.0, 62.0, 440.0, 36.0);
const TEXT: R = r(276.0, 104.0, 430.0, 96.0);
const BIG: St = St(28.0, 600, false);

/// "12.4 MB"
pub fn size(b: u64) -> String {
    let (mut v, mut u) = (b as f64, 0);
    while v >= 1000.0 && u < 4 {
        (v, u) = (v / 1000.0, u + 1);
    }
    let n = if u == 0 || v >= 100.0 { format!("{v:.0}") } else { format!("{v:.1}") };
    format!("{n} {}", ["B", "KB", "MB", "GB", "TB"][u])
}
fn screen(cx: &mut Cx, on: bool) {
    let b = r(46.0, 62.0, 196.0, 196.0);
    cx.ui.g.rect(b, 28.0, FG.a(0.06));
    let c = if on { FG } else { DIM };
    cx.ui.g.icon(icons::LAPTOP, b.cx(), b.cy(), 92.0, c);
}
/// Back to the files on the shelf.
fn back(cx: &mut Cx, x: f32) {
    if cx.ui.button(("lanback", 0), r(x, 214.0, 116.0, 46.0), icons::FOLDER, "Shelf", hex(0x2C2C2C), FG) {
        cx.v.lan = false;
    }
}

pub fn draw(cx: &mut Cx) {
    let send = |cx: &Cx, a| {
        let _ = cx.cmd.lan.send(a);
    };
    if !cx.c.lan {
        screen(cx, false);
        cx.ui.g.text("Share between computers", TITLE, BIG, FG, Al::L);
        cx.ui.g.para("With PCs on the same Wi-Fi, router or Ethernet hub. Turn it on in both. You are asked before any file arrives. If Windows asks, choose Allow.", TEXT, T19, DIM);
        if cx.ui.button(("lanon", 0), r(276.0, 214.0, 132.0, 46.0), icons::LINK, "Turn on", FG, DARK) {
            cx.c.lan = true;
        }
        return back(cx, 420.0);
    }
    if let Some(o) = cx.s.lan.offer.clone() {
        screen(cx, true);
        cx.ui.g.text_fade(&format!("{} sends you {}", o.from, shelf::amount(o.names.len() - o.folders, o.folders)), TITLE, BIG, FG);
        let mut names = o.names.iter().take(3).map(|n| shelf::short(n, 28)).collect::<Vec<_>>().join(", ");
        if o.names.len() > 3 {
            names += &format!(" and {} more", o.names.len() - 3);
        }
        cx.ui.g.para(&format!("{names}. {}, for your Downloads folder and the shelf.", size(o.size)), TEXT, T19, DIM);
        if cx.ui.button(("lanyes", 0), r(276.0, 214.0, 128.0, 46.0), icons::CHECK, "Accept", FG, DARK) {
            crate::log::used("got files from a computer");
            send(cx, Ask::Answer(true));
        }
        if cx.ui.button(("lanno", 0), r(416.0, 214.0, 132.0, 46.0), icons::CLOSE, "Decline", hex(0x2C2C2C), FG) {
            send(cx, Ask::Answer(false));
        }
        return;
    }
    let moving = cx.s.lan.progress().is_some();
    if moving || cx.s.lan.asking || !cx.s.lan.moves.is_empty() {
        screen(cx, true);
        let moves = cx.s.lan.moves.clone();
        let with = cx.s.lan.with.clone();
        let incoming = moves.first().is_some_and(|m| m.incoming);
        let title = match (cx.s.lan.asking, incoming) {
            (true, _) => format!("Asking {with}\u{2026}"),
            (_, true) => format!("From {with}"),
            _ => format!("To {with}"),
        };
        cx.ui.g.text_fade(&title, TITLE, BIG, FG);
        if moves.is_empty() {
            cx.ui.g.para("It goes as soon as somebody accepts it there.", TEXT, T19, DIM);
        }
        shelf::rows(cx, &moves, 108.0);
        if moving || cx.s.lan.asking {
            if cx.ui.button(("lanstop", 0), r(276.0, 214.0, 116.0, 46.0), icons::CLOSE, "Stop", FG, DARK) {
                send(cx, Ask::Cancel);
            }
        } else if cx.ui.button(("lanok", 0), r(276.0, 214.0, 116.0, 46.0), icons::CHECK, "Done", FG, DARK) {
            cx.s.lan.moves.clear();
        }
        return back(cx, 404.0);
    }

    let n = cx.c.shelf.len();
    let folders = cx.c.shelf.iter().filter(|f| shelf::is_dir(f)).count();
    cx.ui.g.text("Computers nearby", r(33.0, 52.0, 300.0, 34.0), St(24.0, 500, false), FG, Al::L);
    if cx.ui.button(("lanback", 1), r(604.0, 46.0, 116.0, 45.0), icons::FOLDER, "Shelf", hex(0x2C2C2C), FG) {
        cx.v.lan = false;
    }
    if cx.ui.button(("lanadd", 0), r(350.0, 46.0, 116.0, 45.0), icons::PLUS, "Add", hex(0x2C2C2C), FG) {
        return browse::show(cx);
    }
    if cx.ui.button(("lanoff", 0), r(474.0, 46.0, 122.0, 45.0), icons::LINK, "Turn off", hex(0x2C2C2C), FG) {
        cx.c.lan = false;
    }
    let peers = cx.s.lan.peers.clone();
    let area = r(12.0, 98.0, 726.0, 132.0);
    if peers.is_empty() {
        let b = r(30.0, 104.0, 690.0, 120.0);
        cx.ui.g.dashed(b, 28.0, FG.a(0.22));
        cx.ui.g.text("Looking for computers\u{2026}", r(b.x, b.y + 22.0, b.w, 34.0), T21M, FG, Al::C);
        cx.ui.g.text("Turn this on in Dynamic Notch on the other one too.", r(b.x, b.y + 60.0, b.w, 30.0), T19, DIM, Al::C);
    }
    let len = peers.len() as f32 * 176.0;
    let off = cx.ui.scroller("computers", area, len, 700.0, 176.0);
    cx.ui.g.clip(area);
    for (i, p) in peers.iter().enumerate() {
        let b = r(30.0 + 176.0 * i as f32 - off, 104.0, 164.0, 120.0);
        if b.x > W || b.x + b.w < 0.0 {
            continue;
        }
        let h = cx.ui.hit(("computer", i), b);
        cx.ui.g.rect(b, 24.0, FG.a(0.07 + 0.08 * h.t));
        cx.ui.g.icon(icons::LAPTOP, b.cx(), b.y + 46.0, 46.0, if n > 0 { FG } else { DIM });
        cx.ui.g.text(&shelf::short(&p.name, 16), r(b.x + 6.0, b.y + 80.0, b.w - 12.0, 28.0), T19, FG, Al::C);
        if h.clicked && n > 0 {
            crate::log::used("sent files to a computer");
            send(cx, Ask::Send(p.clone(), cx.c.shelf.clone()));
        }
    }
    cx.ui.g.unclip();
    let (say, c) = match &cx.s.lan.note {
        Some((e, at)) if at.elapsed().as_secs() < 8 => (e.clone(), RED),
        _ if peers.is_empty() => (format!("Others see this one as {}.", cx.s.lan.me), DIM),
        _ if n == 0 => ("Add files or folders first, then click a computer to send them.".into(), DIM),
        _ => (format!("Click a computer to send it the {} on your shelf.", shelf::amount(n - folders, folders)), DIM),
    };
    cx.ui.g.text(&say, r(33.0, 234.0, 684.0, 28.0), T19, c, Al::L);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizes_in_words() {
        for (b, s) in [(0, "0 B"), (999, "999 B"), (1500, "1.5 KB"), (12_400_000, "12.4 MB"), (250_000_000, "250 MB"), (3_200_000_000, "3.2 GB")] {
            assert_eq!(size(b), s);
        }
    }
}
