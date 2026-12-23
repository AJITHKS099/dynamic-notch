//! Clipboard history. `keep` stores it over restarts; pinned text goes to the saved snippets.

use crate::gfx::{hex, Col, Img};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use windows::core::w;
use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND, POINT};
use windows::Win32::Storage::Compression::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::UI::Shell::{DragQueryFileW, DROPFILES, HDROP};

const CF_TEXT: u32 = 13;
const CF_DIB: u32 = 8;
const CF_HDROP: u32 = 15;
const KEEP: usize = 200;
const MAX_IMAGE: usize = 80_000_000;
/// Memory that pictures and very long texts may take in all; the oldest go first.
const ROOM: usize = 32_000_000;

#[derive(Clone)]
pub enum Kind {
    Text(String),
    Link(String),
    Colour(String, Col),
    Path(String),
    Files(Vec<PathBuf>),
    /// A preview for drawing, the original for pasting (compressed), and the original size.
    Image(Arc<Img>, Arc<Vec<u8>>, (u32, u32)),
}

#[derive(Clone)]
pub struct Entry {
    pub kind: Kind,
    /// Seconds since 1970, so that it still means something after a restart.
    pub at: u64,
}
pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn classify(s: &str) -> Kind {
    let t = s.trim();
    let one = !t.contains(char::is_whitespace);
    if one && t.len() == 7 && t.starts_with('#') {
        if let Ok(v) = u32::from_str_radix(&t[1..], 16) {
            return Kind::Colour(t.to_uppercase(), hex(v));
        }
    }
    let low = t.get(..8).unwrap_or(t).to_ascii_lowercase();
    if one && (low.starts_with("http://") || low.starts_with("https://")) && t.len() > 10 {
        return Kind::Link(t.into());
    }
    let b = t.as_bytes();
    let drive = b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/');
    if !t.contains('\n') && (drive || (t.starts_with(r"\\") && t.len() > 4)) {
        return Kind::Path(t.into());
    }
    Kind::Text(s.into())
}

pub fn age(d: Duration) -> String {
    match d.as_secs() {
        0..=59 => "now".into(),
        s @ 60..=3599 => format!("{}m", s / 60),
        s @ 3600..=86_399 => format!("{}h", s / 3600),
        s => format!("{}d", s / 86_400),
    }
}

/// Turns a clipboard bitmap (BITMAPINFOHEADER + pixels) into opaque BGRA.
pub fn parse_dib(d: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let i32_at = |o: usize| d.get(o..o + 4).map(|b| i32::from_le_bytes(b.try_into().unwrap()));
    let head = i32_at(0)?;
    if head < 40 {
        return None;
    }
    let (w, h) = (i32_at(4)?, i32_at(8)?);
    let bits = i32_at(12)? >> 16;
    let comp = i32_at(16)?;
    let up = h > 0;
    let h = h.checked_abs()?;
    if w <= 0 || h == 0 || w > 32_000 || h > 32_000 || !(bits == 24 || bits == 32) || !(comp == 0 || comp == 3) {
        return None;
    }
    let (w, h, bpp) = (w as usize, h as usize, bits as usize / 8);
    if w * h * 4 > MAX_IMAGE * 2 {
        return None;
    }
    let start = head as usize + if comp == 3 && head == 40 { 12 } else { 0 };
    let row = (w * bpp).div_ceil(4) * 4;
    let px = d.get(start..start.checked_add(row * h)?)?;
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let sy = if up { h - 1 - y } else { y };
        for p in px[sy * row..sy * row + w * bpp].chunks_exact(bpp) {
            out.extend([p[0], p[1], p[2], 255]);
        }
    }
    Some((w as u32, h as u32, out))
}

/// A small copy for drawing, and the full size. A whole screenshot in a small card would stall the first frame.
pub fn preview(dib: &[u8]) -> Option<(Arc<Img>, (u32, u32))> {
    let (w, h, px) = parse_dib(dib)?;
    let full = Img::new(w, h, px);
    let z = (280.0 / w.min(h) as f32).min(1.0);
    Some((if z < 1.0 { full.shrink((w as f32 * z) as u32, (h as f32 * z) as u32) } else { full }, (w, h)))
}

struct Open;
impl Open {
    fn new(h: Option<HWND>) -> Option<Open> {
        // Another app may hold the clipboard for a moment.
        for _ in 0..40 {
            if unsafe { OpenClipboard(h) }.is_ok() {
                return Some(Open);
            }
            std::thread::sleep(Duration::from_millis(12));
        }
        None
    }
}
impl Drop for Open {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

unsafe fn bytes(fmt: u32, max: usize) -> Option<Vec<u8>> {
    let h = GetClipboardData(fmt).ok()?;
    let g = HGLOBAL(h.0);
    let n = GlobalSize(g);
    if n == 0 || n > max {
        return None;
    }
    let p = GlobalLock(g) as *const u8;
    if p.is_null() {
        return None;
    }
    let v = std::slice::from_raw_parts(p, n).to_vec();
    let _ = GlobalUnlock(g);
    Some(v)
}

/// Reads what was just copied. None for private or unsupported content.
pub fn read() -> Option<Kind> {
    unsafe {
        let _o = Open::new(None)?;
        // Password managers set these so that history tools stay away.
        for f in [w!("ExcludeClipboardContentFromMonitorProcessing"), w!("Clipboard Viewer Ignore")] {
            if IsClipboardFormatAvailable(RegisterClipboardFormatW(f)).is_ok() {
                return None;
            }
        }
        let keep = RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"));
        if IsClipboardFormatAvailable(keep).is_ok() && bytes(keep, 64).is_some_and(|b| b.iter().all(|x| *x == 0)) {
            return None;
        }
        if IsClipboardFormatAvailable(CF_HDROP).is_ok() {
            let d = HDROP(GetClipboardData(CF_HDROP).ok()?.0);
            let v = drop_paths(d);
            return (!v.is_empty()).then_some(Kind::Files(v));
        }
        if IsClipboardFormatAvailable(CF_TEXT).is_ok() {
            let b = bytes(CF_TEXT, 4_000_000)?;
            let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
            let s = String::from_utf16_lossy(&u);
            return (!s.trim().is_empty()).then(|| classify(&s));
        }
        if IsClipboardFormatAvailable(CF_DIB).is_ok() {
            let b = bytes(CF_DIB, MAX_IMAGE)?;
            let (small, size) = preview(&b)?;
            return Some(Kind::Image(small, Arc::new(b), size));
        }
        None
    }
}

pub fn drop_paths(d: HDROP) -> Vec<PathBuf> {
    unsafe {
        let n = DragQueryFileW(d, u32::MAX, None);
        (0..n.min(500))
            .map(|i| {
                let mut b = vec![0u16; DragQueryFileW(d, i, None) as usize + 1];
                let len = DragQueryFileW(d, i, Some(&mut b)) as usize;
                PathBuf::from(String::from_utf16_lossy(&b[..len]))
            })
            .collect()
    }
}

/// Puts an entry back on the clipboard, ready to paste.
pub fn write(hwnd: HWND, k: &Kind) {
    let (fmt, data) = match k {
        Kind::Text(s) | Kind::Link(s) | Kind::Colour(s, _) | Kind::Path(s) => (CF_TEXT, s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<u8>>()),
        Kind::Image(_, d, _) => (CF_DIB, unpack(d)),
        Kind::Files(v) => {
            let head = DROPFILES { pFiles: size_of::<DROPFILES>() as u32, pt: POINT::default(), fNC: false.into(), fWide: true.into() };
            let mut b = unsafe { std::slice::from_raw_parts(&head as *const _ as *const u8, size_of::<DROPFILES>()) }.to_vec();
            for p in v {
                b.extend(p.to_string_lossy().encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
            }
            b.extend([0, 0]);
            (CF_HDROP, b)
        }
    };
    unsafe {
        let Some(_o) = Open::new(Some(hwnd)) else { return };
        let _ = EmptyClipboard();
        if let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, data.len()) {
            let p = GlobalLock(g) as *mut u8;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
                let _ = GlobalUnlock(g);
                let _ = SetClipboardData(fmt, Some(HANDLE(g.0)));
            }
        }
    }
}

pub fn text(hwnd: HWND) -> Option<String> {
    let _o = Open::new(Some(hwnd))?;
    let b = unsafe { bytes(CF_TEXT, 100_000)? };
    let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
    Some(String::from_utf16_lossy(&u))
}

fn same(a: &Kind, b: &Kind) -> bool {
    match (a, b) {
        (Kind::Text(x) | Kind::Link(x) | Kind::Colour(x, _) | Kind::Path(x), Kind::Text(y) | Kind::Link(y) | Kind::Colour(y, _) | Kind::Path(y)) => x == y,
        (Kind::Files(x), Kind::Files(y)) => x == y,
        (Kind::Image(_, x, _), Kind::Image(_, y, _)) => x == y,
        _ => false,
    }
}

/// Screenshots shrink to a fraction this way, losing nothing. Done after the clipboard is free again.
pub fn pack(k: Kind) -> Kind {
    let Kind::Image(small, d, size) = k else { return k };
    let packed = unsafe {
        let mut h = COMPRESSOR_HANDLE::default();
        let mut out = vec![0u8; d.len() + d.len() / 16 + 4096];
        let mut n = 0;
        let ok = CreateCompressor(COMPRESS_ALGORITHM_XPRESS_HUFF, None, &mut h).and_then(|_| Compress(h, Some(d.as_ptr() as _), d.len(), Some(out.as_mut_ptr() as _), out.len(), &mut n));
        let _ = CloseCompressor(h);
        out.truncate(n);
        // A fresh copy, so the large buffer goes back at once.
        ok.is_ok().then(|| out.as_slice().to_vec())
    };
    Kind::Image(small, packed.map_or(d, Arc::new), size)
}
pub fn unpack(d: &[u8]) -> Vec<u8> {
    unsafe {
        let mut h = DECOMPRESSOR_HANDLE::default();
        if CreateDecompressor(COMPRESS_ALGORITHM_XPRESS_HUFF, None, &mut h).is_err() {
            return d.to_vec();
        }
        let mut n = 0;
        let _ = Decompress(h, Some(d.as_ptr() as _), d.len(), None, 0, Some(&mut n));
        let mut out = vec![0u8; n.min(MAX_IMAGE)];
        let ok = Decompress(h, Some(d.as_ptr() as _), d.len(), Some(out.as_mut_ptr() as _), out.len(), Some(&mut n));
        let _ = CloseDecompressor(h);
        if ok.is_ok() { out } else { d.to_vec() }
    }
}
fn weight(k: &Kind) -> usize {
    match k {
        Kind::Image(i, d, _) => i.px.len() + d.len(),
        Kind::Text(s) if s.len() > 100_000 => s.len(),
        _ => 0,
    }
}

/// Adds to the front; copying the same thing again just moves it there.
pub fn add(list: &mut Vec<Entry>, k: Kind) {
    list.retain(|e| !same(&e.kind, &k));
    list.insert(0, Entry { kind: k, at: now() });
    limit(list);
}
/// Puts back what was there before the restart, behind anything copied since.
pub fn restore(list: &mut Vec<Entry>, old: Vec<Entry>) {
    for e in old {
        if !list.iter().any(|x| same(&x.kind, &e.kind)) {
            list.push(e);
        }
    }
    limit(list);
}
fn limit(list: &mut Vec<Entry>) {
    list.truncate(KEEP);
    let mut room = ROOM;
    let mut first = true;
    list.retain(|e| {
        let w = weight(&e.kind);
        let fits = w == 0 || w <= room || std::mem::take(&mut first);
        first &= w == 0;
        room = room.saturating_sub(w);
        fits
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies() {
        assert!(matches!(classify("#ff2d55"), Kind::Colour(s, _) if s == "#FF2D55"));
        assert!(matches!(classify(" https://a.bc/x "), Kind::Link(s) if s == "https://a.bc/x"));
        assert!(matches!(classify(r"C:\Users\me\a b.docx"), Kind::Path(_)));
        for t in ["#gg2d55", "see https://a.bc now", "docs/island-notes.md", "ééééééé", "#éaéa", "a:b"] {
            assert!(matches!(classify(t), Kind::Text(_)), "{t}");
        }
    }

    fn dib(w: i32, h: i32, bits: i32, px: &[u8]) -> Vec<u8> {
        let mut v: Vec<u8> = [40, w, h, 1 | bits << 16, 0, 0, 0, 0, 0, 0].iter().flat_map(|x: &i32| x.to_le_bytes()).collect();
        v.extend(px);
        v
    }

    #[test]
    fn pictures_are_packed_whole_and_kept_within_limits() {
        let img = |seed: u32, n: usize| {
            // Hard to compress, so the limit is reached.
            let mut x = seed;
            let v: Vec<u8> = (0..n).map(|_| { x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (x >> 24) as u8 }).collect();
            (v.clone(), pack(Kind::Image(Img::new(1, 1, vec![0; 4]), Arc::new(v), (1, 1))))
        };
        let (raw, k) = img(1, 300_000);
        assert!(matches!(&k, Kind::Image(_, d, _) if unpack(d) == raw));
        let flat = pack(Kind::Image(Img::new(1, 1, vec![0; 4]), Arc::new(vec![7; 9_000_000]), (1, 1)));
        assert!(weight(&flat) < 200_000);
        assert!(matches!(&flat, Kind::Image(_, d, _) if unpack(d) == vec![7; 9_000_000]));
        let mut l = vec![];
        add(&mut l, Kind::Text("kept".into()));
        for i in 0..5 {
            add(&mut l, img(i, 9_000_000).1);
        }
        assert_eq!(l.iter().filter(|e| weight(&e.kind) > 0).count(), 3);
        assert!(matches!(&l.last().unwrap().kind, Kind::Text(_)));
        add(&mut l, img(9, 40_000_000).1);
        assert!(weight(&l[0].kind) > ROOM, "the newest always stays");
    }

    #[test]
    fn bitmaps_flip_and_pad() {
        // 1x2, 24 bit, bottom row first, padded to 4 bytes.
        let d = dib(1, 2, 24, &[1, 2, 3, 0, 4, 5, 6, 0]);
        assert_eq!(parse_dib(&d), Some((1, 2, vec![4, 5, 6, 255, 1, 2, 3, 255])));
    }

    #[test]
    fn malformed_bitmaps_are_rejected() {
        let good = dib(2, 2, 32, &[9; 16]);
        assert!(parse_dib(&good).is_some());
        for n in 0..good.len() {
            assert_eq!(parse_dib(&good[..n]), None, "cut at {n}");
        }
        for (w, h, b) in [(-1, 2, 32), (2, 0, 32), (i32::MAX, i32::MAX, 32), (2, i32::MIN, 32), (2, 2, 8)] {
            assert_eq!(parse_dib(&dib(w, h, b, &[0; 16])), None);
        }
    }

    #[test]
    fn repeats_move_to_front_and_list_is_bounded() {
        let mut l = vec![];
        for i in 0..300 {
            add(&mut l, Kind::Text(i.to_string()));
        }
        add(&mut l, Kind::Text("50".into()));
        assert_eq!(l.len(), KEEP);
        assert!(matches!(&l[0].kind, Kind::Text(s) if s == "50"));
        assert_eq!(l.iter().filter(|e| matches!(&e.kind, Kind::Text(s) if s == "50")).count(), 1);
    }

    #[test]
    fn old_entries_come_back_behind_new_ones() {
        let mut l = vec![];
        add(&mut l, Kind::Text("new".into()));
        restore(&mut l, ["new", "old"].map(|s| Entry { kind: Kind::Text(s.into()), at: 5 }).into());
        let t: Vec<_> = l.iter().map(|e| if let Kind::Text(s) = &e.kind { s.as_str() } else { "" }).collect();
        assert_eq!(t, ["new", "old"]);
    }

    #[test]
    fn ages() {
        let s = |n| age(Duration::from_secs(n));
        assert_eq!([s(5), s(125), s(7300), s(200_000)], ["now", "2m", "2h", "2d"]);
    }
}
