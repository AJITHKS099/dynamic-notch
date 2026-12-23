//! Keeps the clipboard history over a restart, encrypted so that only this Windows account can read it.

use crate::clipboard::{classify, preview, unpack, Entry, Kind};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::*;

#[derive(Serialize, Deserialize)]
enum What {
    Text(String),
    Files(Vec<PathBuf>),
    /// File name, width, height.
    Picture(String, u32, u32),
}
#[derive(Serialize, Deserialize)]
struct Saved {
    at: u64,
    what: What,
}

pub fn dir() -> PathBuf {
    crate::store::dir().join("clipboard")
}

fn crypt(b: &[u8], lock: bool) -> Option<Vec<u8>> {
    unsafe {
        let from = CRYPT_INTEGER_BLOB { cbData: b.len() as u32, pbData: b.as_ptr() as *mut u8 };
        let mut to = CRYPT_INTEGER_BLOB::default();
        if lock {
            CryptProtectData(&from, PCWSTR::null(), None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut to).ok()?;
        } else {
            CryptUnprotectData(&from, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut to).ok()?;
        }
        let v = std::slice::from_raw_parts(to.pbData, to.cbData as usize).to_vec();
        LocalFree(Some(HLOCAL(to.pbData as _)));
        Some(v)
    }
}
fn write(p: &Path, b: &[u8]) -> Option<()> {
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, crypt(b, true)?).ok()?;
    std::fs::rename(tmp, p).ok()
}
fn name(b: &[u8]) -> String {
    let h = b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ *x as u64).wrapping_mul(0x100_0000_01b3));
    format!("{h:016x}-{}.pic", b.len())
}

pub fn save(dir: &Path, list: &[Entry]) -> Option<()> {
    std::fs::create_dir_all(dir).ok()?;
    let mut pics = vec![];
    let all: Vec<Saved> = list
        .iter()
        .filter_map(|e| {
            let what = match &e.kind {
                Kind::Text(s) | Kind::Link(s) | Kind::Colour(s, _) | Kind::Path(s) => What::Text(s.clone()),
                Kind::Files(v) => What::Files(v.clone()),
                Kind::Image(_, d, (w, h)) => {
                    let n = name(d);
                    let p = dir.join(&n);
                    if !p.exists() {
                        write(&p, d)?;
                    }
                    pics.push(n.clone());
                    What::Picture(n, *w, *h)
                }
            };
            Some(Saved { at: e.at, what })
        })
        .collect();
    write(&dir.join("list.dat"), &serde_json::to_vec(&all).ok()?)?;
    // Pictures no longer in the list.
    for f in std::fs::read_dir(dir).ok()?.flatten() {
        let n = f.file_name().to_string_lossy().into_owned();
        if n.ends_with(".pic") && !pics.contains(&n) {
            let _ = std::fs::remove_file(f.path());
        }
    }
    Some(())
}

pub fn load(dir: &Path) -> Vec<Entry> {
    let read = |n: &str| crypt(&std::fs::read(dir.join(n)).ok()?, false);
    let all: Vec<Saved> = read("list.dat").and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    all.into_iter()
        .filter_map(|s| {
            let kind = match s.what {
                What::Text(t) => classify(&t),
                What::Files(v) if !v.is_empty() => Kind::Files(v),
                What::Files(_) => return None,
                What::Picture(n, w, h) => {
                    let d = read(&n)?;
                    Kind::Image(preview(&unpack(&d))?.0, Arc::new(d), (w, h))
                }
            };
            Some(Entry { kind, at: s.at })
        })
        .collect()
}

/// Removes only what this module wrote.
pub fn forget(dir: &Path) {
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let n = f.file_name().to_string_lossy().into_owned();
        if n == "list.dat" || n.ends_with(".pic") || n.ends_with(".tmp") {
            let _ = std::fs::remove_file(f.path());
        }
    }
    let _ = std::fs::remove_dir(dir);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clipboard::pack;

    #[test]
    fn history_survives_a_restart() {
        let d = std::env::temp_dir().join(format!("notch-clips-{}", std::process::id()));
        let head: Vec<u8> = [40i32, 2, 1, 1 | 32 << 16, 0, 0, 0, 0, 0, 0].iter().flat_map(|x| x.to_le_bytes()).chain([1, 2, 3, 0, 4, 5, 6, 0]).collect();
        let pic = pack(Kind::Image(preview(&head).unwrap().0, Arc::new(head.clone()), (2, 1)));
        let e = |kind, at| Entry { kind, at };
        let l = vec![e(classify("secret words"), 50), e(pic, 40), e(classify("https://a.bc/xy"), 30), e(Kind::Files(vec![PathBuf::from(r"C:\ä b.txt")]), 20)];
        save(&d, &l).unwrap();
        save(&d, &l).unwrap();
        let raw = std::fs::read(d.join("list.dat")).unwrap();
        assert!(!raw.windows(6).any(|w| w == b"secret"), "encrypted on disk");
        let b = load(&d);
        assert_eq!(b.iter().map(|e| e.at).collect::<Vec<_>>(), [50, 40, 30, 20]);
        assert!(matches!(&b[0].kind, Kind::Text(s) if s == "secret words"));
        assert!(matches!(&b[1].kind, Kind::Image(_, p, (2, 1)) if unpack(p) == head));
        assert!(matches!(&b[2].kind, Kind::Link(_)));
        assert!(matches!(&b[3].kind, Kind::Files(v) if v.len() == 1));
        save(&d, &l[..1]).unwrap();
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1, "unused pictures go");
        std::fs::write(d.join("list.dat"), b"junk").unwrap();
        assert!(load(&d).is_empty());
        forget(&d);
        assert!(!d.exists());
    }
}
