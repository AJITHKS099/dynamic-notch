//! Clipboard history and saved snippets.

use super::*;
use crate::clipboard::age;
use crate::store::Snippet;

const TABS: [&str; 6] = ["All", "Text", "Links", "Images", "Files", "Snippets"];
const AMBER: Col = hex(0xF0A33A);

fn fits(k: &Kind, tab: usize) -> bool {
    match tab {
        0 => true,
        1 => matches!(k, Kind::Text(_) | Kind::Colour(..)),
        2 => matches!(k, Kind::Link(_)),
        3 => matches!(k, Kind::Image(..)),
        4 => matches!(k, Kind::Files(_) | Kind::Path(_)),
        _ => false,
    }
}

fn chars(s: &str) -> String {
    let n = s.chars().count();
    if n == 1 { "1 char".into() } else { format!("{n} chars") }
}

pub fn draw(cx: &mut Cx) {
    let mut x = 30.0;
    for (i, s) in TABS.into_iter().enumerate() {
        let w = cx.ui.g.measure(s, T21) + 34.0;
        if cx.ui.pill(("ctab", i), r(x, 48.0, w, 41.0), s, cx.v.clip_tab == i, T21) {
            cx.v.clip_tab = i;
            cx.ui.scroll.insert("clips", (0.0, 0.0));
        }
        x += w + 10.0;
    }
    let snips = cx.v.clip_tab == 5;
    if !snips && !cx.v.clips.is_empty() {
        let h = cx.ui.hit(("cclear", 0), r(640.0, 48.0, 84.0, 41.0));
        cx.ui.g.text("Clear", r(640.0, 48.0, 78.0, 41.0), T21, DIM.mix(FG, h.t), Al::R);
        if h.clicked {
            cx.v.clips.clear();
            cx.v.clips_at = Some(std::time::Instant::now());
        }
    }
    // (index in its list, colour, icon, heading, corner text, footer)
    let items: Vec<usize> = if snips { (0..cx.c.snippets.len()).collect() } else { (0..cx.v.clips.len()).filter(|i| fits(&cx.v.clips[*i].kind, cx.v.clip_tab)).collect() };
    if items.is_empty() {
        let b = r(30.0, 104.0, 690.0, 224.0);
        cx.card(b);
        let s = if snips { "Pin a copied text and it stays here for good" } else { "Copy something and it appears here" };
        cx.ui.g.text(s, b, T21, DIM, Al::C);
        return;
    }
    let len = items.len() as f32 * 229.0 - 19.0;
    let area = r(16.0, 100.0, 718.0, 250.0);
    let off = cx.ui.scroller("clips", area, len, 690.0, 229.0);
    cx.ui.g.clip(area);
    let mut gone = None;
    for (n, i) in items.iter().copied().enumerate() {
        let b = r(30.0 + n as f32 * 229.0 - off, 104.0, 210.0, 239.0);
        if b.x > W || b.x + b.w < 0.0 {
            continue;
        }
        let h = cx.ui.hit(("clip", i), b);
        let base = cx.ui.th.card.mix(FG, 0.08 * h.t);
        cx.ui.g.rect(b, 24.0, base);
        let (kind, col, icon, title, corner) = if snips {
            let s = &cx.c.snippets[i];
            (Kind::Text(s.text.clone()), hex(0x58D6A9), icons::BOOKMARK, s.name.clone(), String::new())
        } else {
            let e = &cx.v.clips[i];
            let a = age(std::time::Duration::from_secs(crate::clipboard::now().saturating_sub(e.at)));
            let (c, ic, t) = match &e.kind {
                Kind::Text(_) => (hex(0xC9C7C2), icons::TEXT, "Text"),
                Kind::Link(_) => (hex(0x5AA9FF), icons::LINK, "Link"),
                Kind::Colour(_, c) => (*c, icons::PALETTE, "Colour"),
                Kind::Path(_) => (hex(0xE8C24A), icons::FOLDER, "Path"),
                Kind::Files(v) if v.len() == 1 => (AMBER, icons::FILE, "File"),
                Kind::Files(_) => (AMBER, icons::FILES, "Files"),
                Kind::Image(..) => (GREEN, icons::IMAGE, "Image"),
            };
            (e.kind.clone(), c, ic, t.to_string(), a)
        };
        // Coloured heading strip that follows the card's round top.
        cx.ui.g.clip(r(b.x, b.y, b.w, 41.0));
        cx.ui.g.rect(b, 24.0, base.mix(col, 0.26));
        cx.ui.g.unclip();
        cx.ui.g.icon(icon, b.x + 25.0, b.y + 21.0, 20.0, col);
        cx.ui.g.text(&title, r(b.x + 43.0, b.y, 116.0, 41.0), T21, col.mix(FG, 0.25), Al::L);
        let copied = cx.v.copied.is_some_and(|(k, t)| k == i && cx.ui.now - t < 1.1);
        let mut used = false;
        if copied {
            cx.ui.g.icon(icons::CHECK, b.x + b.w - 25.0, b.y + 21.0, 22.0, GREEN);
            cx.ui.moving = true;
        } else if h.t > 0.5 {
            // On hover the age gives way to pin and remove.
            let text = matches!(kind, Kind::Text(_) | Kind::Link(_) | Kind::Path(_) | Kind::Colour(..));
            if text && !snips {
                let k = cx.ui.hit(("pin", i), r(b.x + b.w - 72.0, b.y + 4.0, 32.0, 32.0));
                cx.ui.g.icon(icons::BOOKMARK, b.x + b.w - 56.0, b.y + 21.0, 19.0, DIM.mix(FG, k.t));
                if k.clicked {
                    used = true;
                    if let Kind::Text(s) | Kind::Link(s) | Kind::Path(s) | Kind::Colour(s, _) = &kind {
                        let name: String = s.split_whitespace().take(2).collect::<Vec<_>>().join(" ").chars().take(18).collect();
                        cx.c.snippets.insert(0, Snippet { name, text: s.clone() });
                    }
                }
            }
            let k = cx.ui.hit(("clipx", i), r(b.x + b.w - 40.0, b.y + 4.0, 32.0, 32.0));
            cx.ui.g.icon(icons::CLOSE, b.x + b.w - 24.0, b.y + 21.0, 19.0, DIM.mix(FG, k.t));
            if k.clicked {
                (used, gone) = (true, Some(i));
            }
        } else {
            cx.ui.g.text(&corner, r(b.x + 120.0, b.y, 73.0, 41.0), T20, FG.a(0.9), Al::R);
        }
        content(cx, &kind, b);
        let pulled = pulled(cx, &h);
        let files = match &kind {
            _ if !pulled => None,
            Kind::Files(v) => Some(Action::Drag(v.clone())),
            Kind::Path(p) => Some(PathBuf::from(p.trim().trim_matches('"'))).filter(|p| p.exists()).map(|p| Action::Drag(vec![p])),
            Kind::Image(_, d, _) => Some(Action::DragPicture(d.clone())),
            _ => None,
        };
        if let Some(a) = files {
            cx.act.push(a);
        } else if h.clicked && !used {
            cx.v.copied = Some((i, cx.ui.now));
            cx.act.push(Action::Copy(kind));
        }
    }
    cx.ui.g.unclip();
    cx.ui.arrows("clips", 50.0, 698.0, 223.0, len, 690.0, 458.0);
    if let Some(i) = gone {
        cx.v.copied = None;
        if snips {
            cx.c.snippets.remove(i);
        } else {
            cx.v.clips.remove(i);
            cx.v.clips_at = Some(std::time::Instant::now());
        }
    }
}

fn content(cx: &mut Cx, k: &Kind, b: R) {
    let foot = r(b.x + 17.0, b.y + 201.0, b.w - 34.0, 32.0);
    let main = r(b.x + 17.0, b.y + 54.0, b.w - 34.0, 146.0);
    let name = |p: &PathBuf| p.file_name().map_or_else(|| p.to_string_lossy().into_owned(), |n| n.to_string_lossy().into_owned());
    match k {
        Kind::Text(s) | Kind::Link(s) => {
            let short = s.chars().count() < 40;
            let shown: String = s.trim().chars().take(400).collect();
            cx.ui.g.para(&shown, r(main.x, main.y, main.w, if short { 138.0 } else { 134.0 }), if short { St(23.0, 400, false) } else { T20 }, FG);
            cx.ui.g.text(&chars(s), foot, T20, FG.a(0.9), Al::L);
        }
        Kind::Colour(s, c) => {
            // A copied colour is shown as it is, in white mode too.
            let was = std::mem::replace(&mut cx.ui.g.light, false);
            cx.ui.g.rect(r(b.x, b.y + 41.0, b.w, 164.0), 0.0, *c);
            let light = 0.3 * c.0 + 0.59 * c.1 + 0.11 * c.2 > 0.6;
            cx.ui.g.text(s, r(b.x + 18.0, b.y + 164.0, 170.0, 32.0), M20, if light { DARK } else { FG }, Al::L);
            cx.ui.g.light = was;
            cx.ui.g.text(&chars(s), foot, T20, FG.a(0.9), Al::L);
        }
        Kind::Path(s) => {
            cx.ui.g.icon(icons::FOLDER, main.x + 14.0, main.y + 14.0, 28.0, hex(0xE8C24A));
            cx.ui.g.para(s, r(main.x, main.y + 40.0, main.w, 100.0), T20, FG);
            cx.ui.g.text(&chars(s), foot, T20, FG.a(0.9), Al::L);
        }
        Kind::Files(v) => {
            for (i, p) in v.iter().take(3).enumerate().rev() {
                shelf::object(cx, p, main.x + 27.0 + i as f32 * 30.0, main.y + 29.0, 0.0, 0.47);
            }
            if v.len() == 1 {
                cx.ui.g.para(&name(&v[0]), r(main.x, main.y + 66.0, main.w, 78.0), T21, FG);
            } else {
                cx.ui.g.text(&format!("{} files", v.len()), r(main.x, main.y + 66.0, main.w, 30.0), St(23.0, 400, false), FG, Al::L);
                cx.ui.g.text(&name(&v[0]), r(main.x, main.y + 94.0, main.w, 28.0), T20, FG, Al::L);
            }
            let dir = v[0].parent().map(|p| name(&p.to_path_buf())).unwrap_or_default();
            cx.ui.g.text(&dir, foot, T20, FG.a(0.9), Al::L);
        }
        Kind::Image(i, _, (w, h)) => {
            cx.ui.g.image(i, r(b.x, b.y + 41.0, b.w, 160.0), 0.0, 1.0);
            cx.ui.g.text(&format!("{w} × {h}"), foot, T20, FG.a(0.9), Al::L);
        }
    }
}
