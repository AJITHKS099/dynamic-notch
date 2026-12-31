//! Picks files and whole folders for the shelf, inside the notch.
//!
//! Windows' own file window cannot do what is wanted here: there, a double click always goes into a folder. Here it
//! takes the folder as it is, and a right click goes into it.

use super::*;
use crate::watch::Chore;
use std::path::Path;
use std::sync::Arc;

pub const HEIGHT: f32 = 372.0;
const ROW: f32 = 50.0;
const ACROSS: usize = 3;
/// Two clicks this close together are a double click, in seconds.
const TWICE: f64 = 0.5;

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub path: PathBuf,
    pub name: String,
    pub dir: bool,
}
/// What a folder holds, as read from the disk. No folder at all stands for the places to start from.
#[derive(Default)]
pub struct Listing {
    pub dir: Option<PathBuf>,
    /// None until the disk has answered.
    pub items: Option<std::result::Result<Arc<Vec<Item>>, ()>>,
}

/// What the picker remembers.
#[derive(Default)]
pub struct Browse {
    pub open: bool,
    /// Where it is, also the next time it opens.
    pub dir: Option<PathBuf>,
    /// Taken so far, also from other folders.
    pub taken: Vec<PathBuf>,
    /// The last click: on what, and when.
    last: Option<(PathBuf, f64)>,
}
impl Browse {
    /// A left click: once takes it or lets it go, twice takes it and is done.
    fn click(&mut self, p: &Path, now: f64) -> bool {
        let twice = self.last.take().is_some_and(|(q, t)| q == p && now - t < TWICE);
        let at = self.taken.iter().position(|t| t == p);
        match at {
            Some(i) if !twice => {
                self.taken.remove(i);
            }
            None => self.taken.push(p.into()),
            _ => {}
        }
        if !twice {
            self.last = Some((p.into(), now));
        }
        twice
    }
}

/// Opens the picker where it was last.
pub fn show(cx: &mut Cx) {
    cx.v.browse.open = true;
    cx.v.browse.taken.clear();
    let dir = cx.v.browse.dir.clone();
    go(cx, dir);
}
fn go(cx: &mut Cx, dir: Option<PathBuf>) {
    cx.v.browse.last = None;
    cx.v.browse.dir = dir.clone();
    cx.s.listing = Listing { dir: dir.clone(), items: None };
    cx.ui.scroll.insert("browse", (0.0, 0.0));
    let _ = cx.cmd.chore.send(Chore::List(dir));
}
fn close(cx: &mut Cx) {
    cx.v.browse.open = false;
    cx.v.browse.taken.clear();
    cx.s.listing = Listing::default();
}
/// Puts what was taken on the shelf.
fn finish(cx: &mut Cx) {
    crate::log::used("picked for the shelf");
    for p in std::mem::take(&mut cx.v.browse.taken) {
        if !cx.c.shelf.contains(&p) {
            cx.c.shelf.push(p);
        }
    }
    cx.ui.scroll.insert("shelf", (0.0, f32::MAX));
    close(cx);
}

/// Reads a folder: folders first, then files, sorted as in Explorer. What Windows hides stays hidden.
pub fn list(dir: &Path) -> std::io::Result<Vec<Item>> {
    use std::os::windows::fs::MetadataExt;
    use windows::core::HSTRING;
    const HIDDEN: u32 = 2 | 4;
    const FOLDER: u32 = 16;
    let mut v: Vec<(HSTRING, Item)> = std::fs::read_dir(dir)?
        .flatten()
        .filter_map(|e| {
            let a = e.metadata().ok()?.file_attributes();
            let name = e.file_name().to_string_lossy().into_owned();
            (a & HIDDEN == 0).then(|| (HSTRING::from(&name), Item { path: e.path(), name, dir: a & FOLDER != 0 }))
        })
        .collect();
    v.sort_by(|(a, x), (b, y)| y.dir.cmp(&x.dir).then_with(|| unsafe { windows::Win32::UI::Shell::StrCmpLogicalW(a, b) }.cmp(&0)));
    Ok(v.into_iter().map(|e| e.1).collect())
}
/// The person's own folders and the drives.
pub fn places() -> Vec<Item> {
    use windows::Win32::Storage::FileSystem::GetLogicalDrives;
    let mut v: Vec<Item> = crate::shell::places().into_iter().map(|(n, path)| Item { path, name: n.into(), dir: true }).collect();
    let on = unsafe { GetLogicalDrives() };
    v.extend((0..26u8).filter(|i| on >> i & 1 == 1).map(|i| {
        let c = (b'A' + i) as char;
        Item { path: format!("{c}:\\").into(), name: format!("Drive {c}:"), dir: true }
    }));
    v
}

fn sign(i: &Item) -> (&'static str, Col) {
    match shelf::by_name(&i.path) {
        _ if i.dir => (icons::FOLDER, hex(0xF2C14E)),
        Some(shelf::Type::Picture) => (icons::IMAGE, hex(0x7FB8F5)),
        Some(shelf::Type::Video) => (icons::VIDEO, hex(0xC79BF2)),
        Some(shelf::Type::Sound) => (icons::MUSIC, hex(0xF27E9D)),
        _ => (icons::FILE, DIM),
    }
}

pub fn draw(cx: &mut Cx) {
    let dir = cx.v.browse.dir.clone();
    // Read it again if the picker comes up without a list.
    if cx.s.listing.dir != dir {
        go(cx, dir.clone());
    }
    let title = match &dir {
        None => "Choose a place".into(),
        Some(d) => d.file_name().map_or_else(|| format!("Drive {}", d.to_string_lossy().trim_end_matches('\\')), |n| n.to_string_lossy().into_owned()),
    };
    let mut x = 33.0;
    if let Some(d) = &dir {
        if cx.ui.icon_button(("browseup", 0), 48.0, 68.0, icons::LEFT, 25.0) {
            return go(cx, d.parent().map(Into::into));
        }
        x = 76.0;
    }
    cx.ui.g.text_fade(&title, r(x, 52.0, 388.0 - x, 34.0), St(24.0, 500, false), FG);
    if dir.is_some() && cx.ui.icon_button(("browsehome", 0), 414.0, 68.0, icons::GRID, 23.0) {
        return go(cx, None);
    }
    let n = cx.v.browse.taken.len();
    let (bg, fg) = if n > 0 { (FG, DARK) } else { (hex(0x3A3A3A), DIM) };
    let say = if n > 1 { format!("Add {n}") } else { "Add".into() };
    if cx.ui.button(("browseadd", 0), r(444.0, 46.0, 132.0, 45.0), icons::PLUS, &say, bg, fg) && n > 0 {
        return finish(cx);
    }
    if cx.ui.button(("browseno", 0), r(584.0, 46.0, 136.0, 45.0), icons::CLOSE, "Cancel", hex(0x2C2C2C), FG) {
        return close(cx);
    }

    let area = r(24.0, 100.0, 702.0, 222.0);
    let note = |cx: &mut Cx, s: &str| cx.ui.g.text(s, area, T21, DIM, Al::C);
    let items = match &cx.s.listing.items {
        Some(Ok(v)) => v.clone(),
        Some(Err(())) => {
            note(cx, "This folder cannot be opened");
            Default::default()
        }
        None => {
            note(cx, "Opening\u{2026}");
            Default::default()
        }
    };
    if items.is_empty() && matches!(cx.s.listing.items, Some(Ok(_))) {
        note(cx, "This folder is empty");
    }
    let tall = items.len().div_ceil(ACROSS) as f32 * ROW;
    let off = cx.ui.scroller("browse", area, tall, area.h, ROW * 2.0);
    let (mut into, mut done) = (None, false);
    cx.ui.g.clip(area);
    // Only the rows in sight, however many there are.
    let from = (off / ROW) as usize * ACROSS;
    let over = area.has(cx.ui.inp.x, cx.ui.inp.y);
    for (i, it) in items.iter().enumerate().skip(from).take(ACROSS * (area.h / ROW + 2.0) as usize) {
        let b = r(area.x + (i % ACROSS) as f32 * 234.0 + 3.0, area.y + (i / ACROSS) as f32 * ROW - off + 2.0, 228.0, ROW - 5.0);
        // The hidden part of a row takes no clicks.
        let top = b.y.max(area.y);
        let h = cx.ui.hit(("browse", i), r(b.x, top, b.w, (b.y + b.h).min(area.y + area.h) - top));
        let on = cx.v.browse.taken.contains(&it.path);
        cx.ui.g.rect(b, 13.0, FG.a(0.05 + 0.08 * h.t));
        if on {
            cx.ui.g.rect(b, 13.0, cx.ui.th.mark.a(0.24));
        }
        let (icon, col) = sign(it);
        cx.ui.g.icon(if on { icons::CHECK } else { icon }, b.x + 25.0, b.cy(), 24.0, if on { FG } else { col });
        let arrow = it.dir && dir.is_some();
        cx.ui.g.text_fade(&it.name, r(b.x + 46.0, b.y, b.w - if arrow { 82.0 } else { 54.0 }, b.h), T20, FG);
        let mut enter = false;
        if arrow {
            // The same as a right click, for those without one.
            let q = r(b.x + b.w - 36.0, top, 36.0, (b.y + b.h - top).max(0.0));
            let k = cx.ui.hit(("browsein", i), q);
            cx.ui.g.icon(icons::RIGHT, q.cx(), b.cy(), 20.0, DIM.mix(FG, k.t));
            enter = k.clicked;
        }
        // A place is only somewhere to start: nobody sends a whole drive by a slip.
        if over && it.dir && (h.right || enter || (dir.is_none() && h.clicked)) {
            into = Some(it.path.clone());
        } else if over && h.clicked {
            let now = cx.ui.now as f64;
            done |= cx.v.browse.click(&it.path, now);
        }
    }
    cx.ui.g.unclip();
    if tall > area.h {
        let len = (area.h * area.h / tall).max(24.0);
        cx.ui.g.rect(r(729.0, area.y + (area.h - len) * off / (tall - area.h), 4.0, len), 2.0, FG.a(0.25));
    }
    let hint = if dir.is_none() { "Click a place to look inside." } else { "Double click adds it, right click opens a folder. Click to pick several." };
    cx.ui.g.text(hint, r(33.0, 330.0, 590.0, 28.0), T19, DIM, Al::L);
    if cx.ui.pill(("browsewin", 0), r(622.0, 329.0, 98.0, 30.0), "Windows", false, St(18.0, 500, false)) {
        // Windows' own window, for its search and for places in the network.
        close(cx);
        cx.act.push(Action::Pick(Pick::Shelf));
        return;
    }
    if done {
        finish(cx);
    } else if let Some(d) = into {
        go(cx, Some(d));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_click_chooses_and_two_take_it() {
        let (mut b, p, q) = (Browse::default(), Path::new("a"), Path::new("b"));
        assert!(!b.click(p, 1.0) && b.taken == [p]);
        assert!(!b.click(p, 2.0) && b.taken.is_empty(), "later clicks let it go again");
        assert!(!b.click(p, 5.0) && !b.click(q, 5.2), "on two different ones");
        assert!(b.click(q, 5.4) && b.taken == [p, q], "with what was chosen before");
        // Chosen already, then clicked twice: it stays.
        b.last = None;
        assert!(!b.click(q, 9.0) && b.click(q, 9.2) && b.taken == [p, q]);
    }
    #[test]
    fn folders_come_first_and_numbers_count() {
        let d = std::env::temp_dir().join(format!("notch-browse-{}", std::process::id()));
        for f in ["Zoo", "alpha"] {
            std::fs::create_dir_all(d.join(f)).unwrap();
        }
        for f in ["10.txt", "9.txt", "B.png"] {
            std::fs::write(d.join(f), "x").unwrap();
        }
        let v = list(&d).unwrap();
        assert_eq!(v.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["alpha", "Zoo", "9.txt", "10.txt", "B.png"]);
        assert!(v[1].dir && !v[2].dir);
        assert!(list(&d.join("missing")).is_err());
        let _ = std::fs::remove_dir_all(d);
        let p = places();
        assert!(p.iter().any(|i| i.name == "Downloads") && p.iter().any(|i| i.name == "Drive C:"));
    }
}
