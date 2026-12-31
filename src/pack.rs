//! Packs the shelf's files into one ZIP file.

use crate::state::*;
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Storage::FileSystem::FileTimeToLocalFileTime;
use windows::Win32::System::WindowsProgramming::FileTimeToDosDateTime;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// How far it is, for the shelf to show.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Pack {
    #[default]
    No,
    Busy(f32),
    Failed(Instant),
}

/// A file or folder to pack, with its name inside the ZIP.
struct Item {
    path: PathBuf,
    name: String,
    dir: bool,
    len: u64,
}

/// Packs in the background. The finished file joins the shelf.
pub fn start(hub: Arc<Hub>, files: Vec<PathBuf>) {
    run(hub, files, |files, tell| Ok((Pick::Shelf, vec![pack(files, &crate::shell::downloads(), tell)?])));
}
/// A phone cannot take a folder, so each goes as a ZIP file, which is removed later.
pub fn for_phone(hub: Arc<Hub>, files: Vec<PathBuf>) {
    run(hub, files, |files, tell| {
        crate::shell::tidy_pictures(std::time::Duration::from_secs(3600));
        let dirs: Vec<_> = files.iter().filter(|f| f.is_dir()).cloned().collect();
        let mut out = files.to_vec();
        for (i, d) in dirs.iter().enumerate() {
            out.push(pack(std::slice::from_ref(d), &crate::shell::pictures(), &mut |p| tell((i as f32 + p) / dirs.len() as f32))?);
        }
        Ok((Pick::Phone, out))
    });
}
type Tell<'a> = &'a mut dyn FnMut(f32);
fn run(hub: Arc<Hub>, files: Vec<PathBuf>, job: impl FnOnce(&[PathBuf], Tell) -> io::Result<(Pick, Vec<PathBuf>)> + Send + 'static) {
    {
        let mut s = hub.lock();
        if files.is_empty() || matches!(s.pack, Pack::Busy(_)) {
            return;
        }
        s.pack = Pack::Busy(0.0);
    }
    std::thread::spawn(move || {
        let mut shown = 0;
        let made = job(&files, &mut |p| {
            // Drawing a hundred steps is plenty.
            if (p * 100.0) as i32 != shown {
                shown = (p * 100.0) as i32;
                hub.lock().pack = Pack::Busy(p);
                hub.wake();
            }
        });
        let mut s = hub.lock();
        match made {
            Ok(got) => {
                s.pack = Pack::No;
                s.picked.push(got);
            }
            Err(_) => s.pack = Pack::Failed(Instant::now()),
        }
        drop(s);
        hub.wake();
    });
}

/// Pictures, films, music and archives are packed already; trying again only takes time.
fn dense(p: &Path) -> bool {
    let e = p.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    ["jpg", "jpeg", "png", "gif", "webp", "heic", "avif", "mp4", "mov", "mkv", "avi", "webm", "wmv", "mp3", "m4a", "aac", "ogg", "flac", "wma", "zip", "7z", "rar", "gz", "docx", "xlsx", "pptx"].contains(&e.as_str())
}

fn walk(path: &Path, name: String, skip: &Path, out: &mut Vec<Item>) -> io::Result<()> {
    let m = std::fs::symlink_metadata(path)?;
    // Links could lead anywhere, even round in a circle.
    if m.file_type().is_symlink() || path == skip {
        return Ok(());
    }
    let dir = m.is_dir();
    out.push(Item { path: path.into(), name: name.clone(), dir, len: if dir { 0 } else { m.len() } });
    if dir {
        for f in std::fs::read_dir(path)? {
            let f = f?;
            walk(&f.path(), format!("{name}/{}", f.file_name().to_string_lossy()), skip, out)?;
        }
    }
    Ok(())
}

fn stamp(m: &std::fs::Metadata) -> zip::DateTime {
    let t = m.last_write_time();
    let t = FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 };
    let (mut l, mut d, mut h) = (FILETIME::default(), 0, 0);
    let ok = unsafe { FileTimeToLocalFileTime(&t, &mut l).is_ok() && FileTimeToDosDateTime(&l, &mut d, &mut h).is_ok() };
    ok.then(|| zip::DateTime::try_from_msdos(d, h).ok()).flatten().unwrap_or_default()
}

/// Writes the ZIP into `dir` and gives its path. A file that cannot be read ends it, rather than being left out quietly.
fn pack(files: &[PathBuf], dir: &Path, tell: &mut dyn FnMut(f32)) -> io::Result<PathBuf> {
    let title = match files {
        [one] if one.is_dir() => one.file_name().unwrap_or_default().to_string_lossy().into_owned(),
        [one] => one.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
        _ => "Shelf".into(),
    };
    std::fs::create_dir_all(dir)?;
    let part = crate::shell::free_name(dir, &dir.join(format!("{title}.zip.part")));
    let done = write(files, &part, tell).and_then(|()| {
        let to = crate::shell::free_name(dir, &dir.join(format!("{title}.zip")));
        std::fs::rename(&part, &to)?;
        Ok(to)
    });
    if done.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    done
}
fn write(files: &[PathBuf], part: &Path, tell: &mut dyn FnMut(f32)) -> io::Result<()> {
    let mut items = vec![];
    let mut taken = HashSet::new();
    for f in files {
        let (stem, ext) = (f.file_stem().unwrap_or_default().to_string_lossy(), f.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default());
        // Files of the same name can come from different folders.
        let mut name = format!("{stem}{ext}");
        for n in 2.. {
            if taken.insert(name.to_lowercase()) {
                break;
            }
            name = format!("{stem} ({n}){ext}");
        }
        walk(f, name, part, &mut items)?;
    }
    let all = items.iter().map(|i| i.len).sum::<u64>().max(1) as f32;
    let mut z = ZipWriter::new(io::BufWriter::new(File::create_new(part)?));
    let (mut sum, mut buf) = (0u64, vec![0u8; 256 * 1024]);
    for i in items {
        let how = if dense(&i.path) { CompressionMethod::Stored } else { CompressionMethod::Deflated };
        let o = SimpleFileOptions::default().compression_method(how).large_file(i.len > 0xF000_0000).last_modified_time(stamp(&std::fs::metadata(&i.path)?));
        if i.dir {
            z.add_directory(i.name, o)?;
            continue;
        }
        let mut f = File::open(&i.path)?;
        z.start_file(i.name, o)?;
        loop {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            z.write_all(&buf[..n])?;
            sum += n as u64;
            tell((sum as f32 / all).min(1.0));
        }
    }
    z.finish()?.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_files_and_folders_and_windows_can_read_it() {
        let d = std::env::temp_dir().join(format!("notch-pack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for p in ["a", "b", "folder/inner/empty", "out"] {
            std::fs::create_dir_all(d.join(p)).unwrap();
        }
        let text = "the same words again and again ".repeat(4000);
        std::fs::write(d.join("a/Notes.txt"), &text).unwrap();
        std::fs::write(d.join("b/notes.txt"), "other").unwrap();
        std::fs::write(d.join("folder/inner/Zoë 日本.jpg"), [7u8; 900]).unwrap();
        let files = [d.join("a/Notes.txt"), d.join("b/notes.txt"), d.join("folder")];
        let mut last = 0.0;
        let z = pack(&files, &d.join("out"), &mut |p| last = p).unwrap();
        assert_eq!((z.file_name().unwrap().to_str().unwrap(), last), ("Shelf.zip", 1.0));
        assert!(std::fs::metadata(&z).unwrap().len() < 4000, "text gets much smaller");
        // Windows' own unpacker, not ours.
        let ok = std::process::Command::new("powershell").args(["-NoProfile", "-Command", "Expand-Archive -LiteralPath $env:Z -DestinationPath $env:D"]).env("Z", &z).env("D", d.join("back")).status().unwrap();
        assert!(ok.success());
        assert_eq!(std::fs::read_to_string(d.join("back/Notes.txt")).unwrap(), text);
        assert_eq!(std::fs::read_to_string(d.join("back/notes (2).txt")).unwrap(), "other");
        assert_eq!(std::fs::read(d.join("back/folder/inner/Zoë 日本.jpg")).unwrap(), [7u8; 900]);
        assert!(d.join("back/folder/inner/empty").is_dir());
        // A second one never replaces the first, and a failure leaves nothing behind.
        assert_eq!(pack(&files[..1], &d.join("out"), &mut |_| {}).unwrap().file_name().unwrap(), "Notes.zip");
        assert_eq!(pack(&files, &d.join("out"), &mut |_| {}).unwrap().file_name().unwrap(), "Shelf (2).zip");
        assert!(pack(&[d.join("missing.txt")], &d.join("out"), &mut |_| {}).is_err());
        assert_eq!(std::fs::read_dir(d.join("out")).unwrap().count(), 3);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_phone_gets_folders_as_zip_files() {
        let d = std::env::temp_dir().join(format!("notch-phone-{}", std::process::id()));
        std::fs::create_dir_all(d.join("Trip v1.2/in")).unwrap();
        std::fs::write(d.join("Trip v1.2/in/a.txt"), "x").unwrap();
        std::fs::write(d.join("b.txt"), "y").unwrap();
        let hub = Hub::new();
        for_phone(hub.clone(), vec![d.join("Trip v1.2"), d.join("b.txt")]);
        let at = Instant::now();
        while hub.lock().picked.is_empty() {
            assert!(at.elapsed().as_secs() < 5);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let (why, v) = hub.lock().picked.remove(0);
        assert!(why == Pick::Phone && v.len() == 3 && v[0].is_dir() && v[1].is_file());
        assert!(v[2].file_name().unwrap().to_string_lossy().starts_with("Trip v1.2") && v[2].extension().unwrap() == "zip", "{:?}", v[2]);
        // The same way a folder is copied out of the shelf.
        crate::shell::copy_all(&d.join("Trip v1.2"), &d.join("copy")).unwrap();
        assert_eq!(std::fs::read(d.join("copy/in/a.txt")).unwrap(), b"x");
        let _ = std::fs::remove_file(&v[2]);
        let _ = std::fs::remove_dir_all(d);
    }
}
