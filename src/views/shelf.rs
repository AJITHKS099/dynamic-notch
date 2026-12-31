//! Files parked on the island.

use super::*;
use crate::pack::Pack;
use std::path::Path;

/// "Sunset over the bay.png" becomes "Sunset....png" so the type stays visible.
pub fn short(name: &str, max: usize) -> String {
    let n = name.chars().count();
    if n <= max {
        return name.into();
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 && name.len() - i <= 6 => name.split_at(i),
        _ => (name, ""),
    };
    let keep = max.saturating_sub(ext.chars().count() + 2).max(3);
    format!("{}…{}", stem.chars().take(keep).collect::<String>().trim_end(), ext)
}

/// Asks the disk once per path, then remembers.
pub fn is_dir(p: &Path) -> bool {
    thread_local!(static SEEN: std::cell::RefCell<std::collections::HashMap<PathBuf, bool>> = Default::default());
    SEEN.with(|s| *s.borrow_mut().entry(p.to_path_buf()).or_insert_with(|| p.is_dir()))
}

#[derive(PartialEq, Debug)]
pub enum Type {
    Picture,
    Video,
    Sound,
    Folder,
    Doc(&'static str, u32, u32),
}
pub fn kind(p: &Path) -> Type {
    match by_name(p) {
        _ if is_dir(p) => Type::Folder,
        Some(t) => t,
        None => Type::Doc("FILE", 0xDDDDDD, 0x5A5A66),
    }
}
/// What a file is by its ending, without asking the disk.
pub fn by_name(p: &Path) -> Option<Type> {
    let e = p.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    Some(match e.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "heic" | "tif" | "tiff" | "avif" => Type::Picture,
        "mp4" | "mov" | "mkv" | "avi" | "webm" | "wmv" => Type::Video,
        "mp3" | "wav" | "flac" | "m4a" | "ogg" | "aac" | "wma" => Type::Sound,
        "pdf" => Type::Doc("PDF", 0xF3C6CA, 0xE02D3C),
        "zip" | "7z" | "rar" | "gz" | "tar" => Type::Doc("ZIP", 0xE9DBBB, 0xC08A2B),
        "doc" | "docx" | "odt" | "rtf" => Type::Doc("DOC", 0xC9DAF5, 0x2B6CD4),
        "xls" | "xlsx" | "csv" => Type::Doc("XLS", 0xC6E8D2, 0x1F8F4E),
        "ppt" | "pptx" => Type::Doc("PPT", 0xF6D3C2, 0xD9532C),
        "txt" | "md" | "log" => Type::Doc("TXT", 0xDDDDDD, 0x6B6B6B),
        _ => return None,
    })
}
/// "2 files and 1 folder"
pub fn amount(files: usize, folders: usize) -> String {
    let some = |n, s| format!("{n} {s}{}", if n == 1 { "" } else { "s" });
    match (files, folders) {
        (n, 0) => some(n, "file"),
        (0, n) => some(n, "folder"),
        (a, b) => format!("{} and {}", some(a, "file"), some(b, "folder")),
    }
}

/// Draws a file as the object it is: a print, a film strip, a record or a sheet of paper.
pub fn object(cx: &mut Cx, p: &PathBuf, x: f32, y: f32, tilt: f32, zoom: f32) {
    let t = kind(p);
    let pic = match t {
        Type::Picture | Type::Video | Type::Folder => cx.thumb(p),
        Type::Doc("FILE", ..) => cx.thumb(p),
        _ => None,
    };
    let g = &mut cx.ui.g;
    g.turn(tilt, zoom, x, y);
    match t {
        Type::Picture => {
            g.rect(r(x - 52.0, y - 56.0, 106.0, 116.0), 5.0, hex(0).a(0.35));
            g.rect(r(x - 53.0, y - 58.0, 106.0, 116.0), 5.0, hex(0xF4F1EA));
            let b = r(x - 46.0, y - 51.0, 92.0, 88.0);
            match pic {
                Some(i) => g.image(&i, b, 2.0, 1.0),
                None => g.rect(b, 2.0, hex(0xCFCBC2)),
            }
        }
        Type::Video => {
            let b = r(x - 56.0, y - 44.0, 112.0, 88.0);
            g.rect(b, 9.0, hex(0x23262E));
            for i in 0..7 {
                for yy in [b.y + 4.0, b.y + b.h - 11.0] {
                    g.rect(r(b.x + 7.0 + i as f32 * 14.8, yy, 9.0, 7.0), 2.0, hex(0xD8DAE0).a(0.8));
                }
            }
            let s = r(b.x + 4.0, b.y + 15.0, b.w - 8.0, b.h - 30.0);
            match pic {
                Some(i) => g.image(&i, s, 3.0, 1.0),
                None => g.gradient(s, 3.0, (s.x, s.y), (s.x + s.w, s.y + s.h), &[(0.0, hex(0x5B4BE0)), (1.0, hex(0x2E8BFF))]),
            }
            g.circle(x, y, 17.0, hex(0x101626).a(0.8));
            g.icon_solid(icons::PLAY, x + 1.5, y, 16.0, FG);
        }
        Type::Sound => {
            g.circle(x, y, 52.0, hex(0x17171A));
            for i in 0..6 {
                g.ring(x, y, 48.0 - i as f32 * 4.6, 1.0, FG.a(if i % 2 == 0 { 0.16 } else { 0.07 }));
            }
            g.circle(x, y, 19.0, hex(0xF0245A));
            g.circle(x, y, 3.0, hex(0x0C0C0C));
        }
        Type::Folder => match pic {
            Some(i) => g.image_fit(&i, r(x - 52.0, y - 52.0, 104.0, 104.0), 1.0),
            None => g.icon(icons::FOLDER, x, y, 76.0, hex(0xF2C14E)),
        },
        Type::Doc("FILE", ..) if pic.is_some() => g.image_fit(&pic.unwrap(), r(x - 46.0, y - 46.0, 92.0, 92.0), 1.0),
        Type::Doc(s, paper, ink) => {
            let b = r(x - 48.0, y - 60.0, 96.0, 118.0);
            let (rt, bt) = (b.x + b.w, b.y + b.h);
            g.fill_poly(&[(b.x, b.y), (rt - 24.0, b.y), (rt, b.y + 24.0), (rt, bt), (b.x, bt)], hex(paper));
            g.fill_poly(&[(rt - 24.0, b.y), (rt, b.y + 24.0), (rt - 24.0, b.y + 24.0)], hex(paper).mix(hex(ink), 0.5));
            for (i, w) in [52.0, 60.0, 44.0].into_iter().enumerate() {
                g.rect(r(b.x + 12.0, b.y + 20.0 + i as f32 * 13.0, w, 4.0), 2.0, hex(ink).a(0.28));
            }
            let l = r(b.x + 10.0, bt - 40.0, b.w - 20.0, 29.0);
            g.rect(l, 7.0, hex(ink));
            g.text(s, l, St(18.0, 700, false), FG, Al::C);
        }
    }
    g.pop();
}

pub fn draw(cx: &mut Cx) {
    if cx.v.phone && cx.v.share.is_some() {
        return phone(cx);
    }
    if cx.v.browse.open {
        return browse::draw(cx);
    }
    if cx.v.lan {
        return super::computers::draw(cx);
    }
    // Moved or deleted files quietly leave the shelf. Checked every few seconds, not every frame.
    let tick = (cx.ui.now / 3.0) as i32 as f32;
    let seen = cx.ui.scroll.entry("shelfcheck").or_insert((-1.0, 0.0));
    if seen.0 != tick {
        seen.0 = tick;
        let _ = cx.cmd.chore.send(crate::watch::Chore::Check(cx.c.shelf.clone()));
    }
    let files = cx.c.shelf.clone();
    let n = files.len();
    cx.ui.g.text("Shelf", r(33.0, 52.0, 90.0, 34.0), St(24.0, 500, false), FG, Al::L);
    let count = if files.iter().any(|f| is_dir(f)) { format!("· {n} item{}", if n == 1 { "" } else { "s" }) } else { format!("· {}", amount(n, 0)) };
    let (count, col) = match cx.s.pack {
        Pack::Busy(p) => (format!("· zip {}%", (p * 100.0) as i32), FG),
        Pack::Failed(t) if t.elapsed().as_secs() < 5 => ("· zip failed".into(), RED),
        _ => (count, FG),
    };
    cx.ui.g.text(&count, r(104.0, 53.0, 112.0, 34.0), T21, col, Al::L);
    let (bg, fg) = if n > 0 { (FG, DARK) } else { (hex(0x3A3A3A), DIM) };
    if cx.ui.button(("send", 0), r(218.0, 46.0, 108.0, 45.0), icons::PHONE, "Send", bg, fg) && n > 0 {
        cx.act.push(Action::Share(files.clone()));
    }
    if cx.ui.button(("receive", 0), r(334.0, 46.0, 132.0, 45.0), icons::DOWNLOAD, "Receive", hex(0x2C2C2C), FG) {
        cx.act.push(Action::Share(vec![]));
    }
    if cx.ui.button(("computers", 0), r(474.0, 46.0, 102.0, 45.0), icons::LAPTOP, "PCs", hex(0x2C2C2C), FG) {
        cx.v.lan = true;
    }
    for (i, icon) in [icons::ARCHIVE, icons::UPLOAD, icons::TRASH, icons::FOLDER].into_iter().enumerate() {
        // The folder comes first: it picks more.
        if cx.ui.icon_button(("shelfbtn", i), 602.0 + 36.0 * ((i + 1) % 4) as f32, 68.0, icon, 25.0) {
            match i {
                0 if n > 0 => cx.act.push(Action::Zip(files.clone())),
                1 if n > 0 => cx.act.push(Action::Pick(Pick::SaveTo)),
                2 => cx.c.shelf.clear(),
                3 => return browse::show(cx),
                _ => {}
            }
        }
    }
    if n == 0 || cx.v.share_failed {
        let b = r(30.0, 108.0, 690.0, 150.0);
        cx.ui.g.dashed(b, 28.0, FG.a(0.22));
        let s = if cx.v.share_failed { "No network found to share over" } else { "Drop files and folders here, or pick them from this PC" };
        let t = if cx.v.share_failed { b } else { r(b.x, b.y + 22.0, b.w, 40.0) };
        cx.ui.g.text(s, t, T21, DIM, Al::C);
        if !cx.v.share_failed && cx.ui.button(("browse", 1), r(b.cx() - 90.0, b.y + 74.0, 180.0, 48.0), icons::FOLDER, "Browse", FG, DARK) {
            return browse::show(cx);
        }
        if cx.v.share_failed && cx.ui.hit(("shareok", 0), b).clicked {
            cx.v.share_failed = false;
        }
        return;
    }
    let area = r(12.0, 98.0, 726.0, 172.0);
    let len = n as f32 * 142.0;
    let off = cx.ui.scroller("shelf", area, len, 700.0, 142.0);
    cx.ui.g.clip(area);
    let mut gone = None;
    for (i, p) in files.iter().enumerate() {
        let x = 97.0 + i as f32 * 142.0 - off;
        if !(-80.0..W + 80.0).contains(&x) {
            continue;
        }
        let h = cx.ui.hit(("file", i), r(x - 68.0, 102.0, 136.0, 164.0));
        let tilt = [-3.0, 2.0, 0.0, -2.0, 1.5][i % 5];
        object(cx, p, x, 167.0, tilt * (1.0 - h.t), 1.0 + 0.05 * h.t);
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        cx.ui.g.text(&short(&name, 13), r(x - 70.0, 234.0, 140.0, 30.0), T20, FG, Al::C);
        let mut del = false;
        if h.t > 0.0 {
            let q = r(x + 34.0, 102.0, 32.0, 32.0);
            let k = cx.ui.hit(("filex", i), q);
            cx.ui.g.circle(q.cx(), q.cy(), 13.0, hex(0x3A3A3A).mix(RED, k.t).a(h.t));
            cx.ui.g.icon(icons::CLOSE, q.cx(), q.cy(), 15.0, FG.a(h.t));
            if k.clicked {
                (del, gone) = (true, Some(i));
            }
        }
        if pulled(cx, &h) {
            cx.act.push(Action::Drag(vec![p.clone()]));
        } else if h.clicked && !del {
            cx.act.push(Action::Open(p.to_string_lossy().into_owned()));
        }
    }
    cx.ui.g.unclip();
    cx.ui.arrows("shelf", 52.0, 698.0, 163.0, len, 700.0, 426.0);
    if let Some(i) = gone {
        cx.c.shelf.remove(i);
    }
}

/// Two files on their way, each with its progress.
pub fn rows(cx: &mut Cx, moves: &[crate::net::Move], top: f32) {
    // What is moving now, else what moved last.
    let mut show: Vec<_> = moves.iter().rev().filter(|m| m.ok.is_none()).chain(moves.iter().rev().filter(|m| m.ok.is_some())).take(2).collect();
    show.sort_by_key(|m| m.ok.is_some());
    for (i, m) in show.into_iter().enumerate() {
        let y = top + i as f32 * 47.0;
        let p = m.done as f32 / m.total.max(1) as f32;
        let (say, col) = match m.ok {
            None => (format!("{:.0}%", p * 100.0), FG),
            Some(true) if m.incoming => ("Received".into(), GREEN),
            Some(true) => ("Sent".into(), GREEN),
            Some(false) => ("Stopped".into(), RED),
        };
        cx.ui.g.icon(if m.incoming { icons::DOWNLOAD } else { icons::UPLOAD }, 286.0, y + 14.0, 20.0, DIM);
        cx.ui.g.text_fade(&m.name, r(306.0, y, 306.0, 28.0), T20, FG);
        cx.ui.g.text(&say, r(610.0, y, 100.0, 28.0), T20, col, Al::R);
        cx.ui.g.rect(r(276.0, y + 32.0, 434.0, 4.0), 2.0, FG.a(0.13));
        let w = 434.0 * if m.ok == Some(true) { 1.0 } else { p };
        if w > 0.0 {
            cx.ui.g.rect(r(276.0, y + 32.0, w.max(4.0), 4.0), 2.0, if m.ok == Some(false) { RED } else { GREEN });
        }
    }
}

fn phone(cx: &mut Cx) {
    let s = cx.v.share.as_ref().unwrap();
    let b = r(46.0, 62.0, 196.0, 196.0);
    // Phones read dark on light only, whatever the notch's colour.
    let was = std::mem::replace(&mut cx.ui.g.light, false);
    cx.ui.g.rect(b, 22.0, hex(0xFFFFFF));
    let n = s.qr.len() as f32;
    let m = 168.0 / n;
    for (y, row) in s.qr.iter().enumerate() {
        // Whole runs avoid hairline gaps between squares.
        let mut x = 0;
        while x < row.len() {
            let run = row[x..].iter().take_while(|v| **v).count();
            if run > 0 {
                cx.ui.g.rect(r(b.x + 14.0 + x as f32 * m, b.y + 14.0 + y as f32 * m, run as f32 * m + 0.3, m + 0.3), 0.0, hex(0));
            }
            x += run.max(1);
        }
    }
    cx.ui.g.light = was;
    let (seen, moves) = (s.seen(), s.moves());
    let title = if seen { "Phone connected" } else { "Scan with your phone" };
    cx.ui.g.text(title, r(276.0, 66.0, 440.0, 36.0), St(28.0, 600, false), FG, Al::L);
    if moves.is_empty() {
        let t = if seen { "Choose files on the phone's page. They land in Downloads and on your shelf." } else { "Use the same Wi-Fi on both devices. Files can go both ways, and the notch closes itself once your phone connects." };
        cx.ui.g.para(t, r(276.0, 108.0, 430.0, 90.0), T19, DIM);
    }
    rows(cx, &moves, 108.0);
    if cx.ui.button(("sharedone", 0), r(276.0, 214.0, 116.0, 46.0), icons::CHECK, "Done", FG, DARK) {
        cx.v.share = None;
        cx.v.phone = false;
    }
    if cx.ui.button(("shareback", 0), r(404.0, 214.0, 116.0, 46.0), icons::FOLDER, "Shelf", hex(0x2C2C2C), FG) {
        cx.v.phone = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_names_keep_their_type() {
        assert_eq!(short("a.png", 13), "a.png");
        assert_eq!(short("Sunset over the bay.png", 13), "Sunset….png");
        assert_eq!(short("no extension at all here", 13).chars().count(), 12);
        assert!(short("żółć żółć żółć żółć.pdf", 13).ends_with(".pdf"));
    }
    #[test]
    fn kinds() {
        assert_eq!(kind(Path::new("A.PNG")), Type::Picture);
        assert!(matches!(kind(Path::new("x.pdf")), Type::Doc("PDF", ..)));
        assert!(matches!(kind(Path::new("Makefile")), Type::Doc("FILE", ..)));
        assert_eq!([amount(1, 0), amount(0, 2), amount(3, 1)], ["1 file", "2 folders", "3 files and 1 folder"]);
    }
}
