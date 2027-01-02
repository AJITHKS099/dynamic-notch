//! Windows shell work: pictures, thumbnails, drag and drop, dialogs, launching.

use crate::clipboard::drop_paths;
use crate::gfx::Img;
use crate::state::*;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use windows::core::{implement, w, Ref, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Ole::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Decodes any picture Windows understands, no larger than `max` on a side.
pub fn decode_image(b: &[u8], max: u32) -> Option<Arc<Img>> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let s = SHCreateMemStream(Some(b))?;
        let d = f.CreateDecoderFromStream(&s, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
        let fr = d.GetFrame(0).ok()?;
        let (mut w, mut h) = (0, 0);
        fr.GetSize(&mut w, &mut h).ok()?;
        let z = (max as f32 / w.max(h).max(1) as f32).min(1.0);
        let (w, h) = (((w as f32 * z) as u32).max(1), ((h as f32 * z) as u32).max(1));
        let sc = f.CreateBitmapScaler().ok()?;
        sc.Initialize(&fr, w, h, WICBitmapInterpolationModeFant).ok()?;
        let c = f.CreateFormatConverter().ok()?;
        c.Initialize(&sc, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom).ok()?;
        let mut px = vec![0u8; (w * h * 4) as usize];
        c.CopyPixels(std::ptr::null(), w * 4, &mut px).ok()?;
        Some(Img::new(w, h, px))
    }
}

/// A picture of a file as Explorer shows it. For a program that is its icon.
pub fn thumb(p: &Path) -> Option<Arc<Img>> {
    unsafe {
        let it: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(p), None).ok()?;
        let bmp = it.GetImage(SIZE { cx: 192, cy: 192 }, SIIGBF_RESIZETOFIT).ok()?;
        let mut b = BITMAP::default();
        GetObjectW(bmp.into(), size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as _));
        let (w, h) = (b.bmWidth, b.bmHeight.abs());
        let mut bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut px = vec![0u8; (w * h * 4).max(0) as usize];
        let dc = GetDC(None);
        let n = GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr() as _), &mut bi, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(bmp.into());
        if n == 0 || w <= 0 {
            return None;
        }
        // Plain photos come back without alpha.
        if px.chunks_exact(4).all(|p| p[3] == 0) {
            px.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        }
        Some(Img::new(w as u32, h as u32, px))
    }
}

pub fn thumbs(hub: Arc<Hub>, rx: Receiver<PathBuf>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    for p in rx {
        let t = thumb(&p);
        hub.lock().thumbs.insert(p, t);
        hub.wake();
    }
}

pub enum Drop {
    Over,
    Left,
    Files(Vec<PathBuf>),
}

/// Accepts files dragged onto the island.
#[implement(IDropTarget)]
pub struct Target {
    pub send: Box<dyn Fn(Drop)>,
}
impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(&self, _d: Ref<'_, IDataObject>, _k: MODIFIERKEYS_FLAGS, _p: &POINTL, e: *mut DROPEFFECT) -> Result<()> {
        (self.send)(Drop::Over);
        unsafe { *e = DROPEFFECT_COPY };
        Ok(())
    }
    fn DragOver(&self, _k: MODIFIERKEYS_FLAGS, _p: &POINTL, e: *mut DROPEFFECT) -> Result<()> {
        unsafe { *e = DROPEFFECT_COPY };
        Ok(())
    }
    fn DragLeave(&self) -> Result<()> {
        (self.send)(Drop::Left);
        Ok(())
    }
    fn Drop(&self, d: Ref<'_, IDataObject>, _k: MODIFIERKEYS_FLAGS, _p: &POINTL, e: *mut DROPEFFECT) -> Result<()> {
        let mut v = vec![];
        if let Some(d) = d.as_ref() {
            let f = FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
            unsafe {
                if let Ok(mut m) = d.GetData(&f) {
                    v = drop_paths(HDROP(m.u.hGlobal.0));
                    ReleaseStgMedium(&mut m);
                }
            }
        }
        unsafe { *e = if v.is_empty() { DROPEFFECT_NONE } else { DROPEFFECT_COPY } };
        (self.send)(Drop::Files(v));
        Ok(())
    }
}

/// Files as Windows hands them from one app to another. None when all of them are gone.
fn parcel(files: &[PathBuf]) -> Option<IDataObject> {
    unsafe {
        let ids: Vec<_> = files.iter().filter(|p| p.exists()).map(|p| ILCreateFromPathW(&HSTRING::from(p.as_path()))).filter(|i| !i.is_null()).collect();
        let list: Vec<_> = ids.iter().map(|i| *i as *const _).collect();
        let d = (!list.is_empty()).then(|| SHCreateShellItemArrayFromIDLists(&list).and_then(|a| a.BindToHandler(None, &BHID_DataObject)).ok()).flatten();
        ids.into_iter().for_each(|i| ILFree(Some(i)));
        d
    }
}
/// Drags files out of the island, until they are dropped. Copy only: the originals never move.
pub fn drag_out(hwnd: HWND, files: &[PathBuf]) {
    if let Some(d) = parcel(files) {
        let _ = unsafe { SHDoDragDrop(Some(hwnd), &d, None, DROPEFFECT_COPY) };
    }
}

pub fn pictures() -> PathBuf {
    std::env::temp_dir().join("Dynamic Notch")
}
/// Removes pictures made for dragging, once whoever got them has had an hour to read them.
pub fn tidy_pictures(age: std::time::Duration) {
    for f in std::fs::read_dir(pictures()).into_iter().flatten().flatten() {
        if f.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e >= age)) {
            let _ = std::fs::remove_file(f.path());
        }
    }
}
/// A copied picture is no file yet, so this makes one.
pub fn picture_file(packed: &[u8]) -> Option<PathBuf> {
    const HOUR: std::time::Duration = std::time::Duration::from_secs(3600);
    std::thread::spawn(|| {
        std::thread::sleep(HOUR + std::time::Duration::from_secs(5));
        tidy_pictures(HOUR);
    });
    let (w, h, px) = crate::clipboard::parse_dib(&crate::clipboard::unpack(packed))?;
    let dir = pictures();
    std::fs::create_dir_all(&dir).ok()?;
    let to = free_name(&dir, Path::new("Copied picture.png"));
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let s = f.CreateStream().ok()?;
        s.InitializeFromFilename(&HSTRING::from(to.as_path()), GENERIC_WRITE.0).ok()?;
        let e = f.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()).ok()?;
        e.Initialize(&s, WICBitmapEncoderNoCache).ok()?;
        let mut fr = None;
        e.CreateNewFrame(&mut fr, std::ptr::null_mut()).ok()?;
        let fr = fr?;
        fr.Initialize(None).ok()?;
        fr.SetSize(w, h).ok()?;
        fr.SetPixelFormat(&mut GUID_WICPixelFormat32bppBGRA.clone()).ok()?;
        fr.WritePixels(h, w * 4, &px).ok()?;
        fr.Commit().ok()?;
        e.Commit().ok()?;
    }
    Some(to)
}

/// Shows a file dialog on its own thread; the choice arrives in `Shared::picked`.
pub fn pick(hub: Arc<Hub>, why: Pick) {
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let r = (|| -> Result<Vec<PathBuf>> {
            let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let o = d.GetOptions()? | FOS_FORCEFILESYSTEM;
            match why {
                Pick::Shelf | Pick::Got | Pick::Phone => {
                    d.SetOptions(o | FOS_ALLOWMULTISELECT)?;
                    d.SetTitle(w!("Add to shelf"))?;
                }
                Pick::App => {
                    d.SetOptions(o | FOS_NODEREFERENCELINKS)?;
                    d.SetTitle(w!("Choose an app"))?;
                    if let Some(data) = std::env::var_os("ProgramData") {
                        let menu = PathBuf::from(data).join(r"Microsoft\Windows\Start Menu\Programs");
                        if let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(menu.as_path()), None) {
                            d.SetFolder(&i)?;
                        }
                    }
                }
                Pick::SaveTo => {
                    d.SetOptions(o | FOS_PICKFOLDERS)?;
                    d.SetTitle(w!("Copy shelf files to"))?;
                }
            }
            d.Show(None)?;
            let all = d.GetResults()?;
            let mut v = vec![];
            for i in 0..all.GetCount()? {
                let n = all.GetItemAt(i)?.GetDisplayName(SIGDN_FILESYSPATH)?;
                v.push(PathBuf::from(n.to_string().unwrap_or_default()));
                CoTaskMemFree(Some(n.0 as _));
            }
            Ok(v)
        })();
        #[cfg(debug_assertions)]
        if let Err(e) = &r {
            println!("file dialog: {e}");
        }
        if let Err(e) = &r {
            // Not when the person pressed Cancel.
            if e.code().0 as u32 != 0x800704C7 {
                crate::log::fault("file dialog", e.code().0 as i64);
            }
        }
        if let Ok(v) = r {
            hub.lock().picked.push((why, v));
            hub.wake();
        }
    });
}

/// Copies files into a folder, adding " (2)" and so on rather than replacing anything.
/// Returns memory this program is not using to Windows.
pub fn give_back() {
    use windows::Win32::System::Memory::*;
    use windows::Win32::System::Threading::GetCurrentProcess;
    unsafe {
        let how = windows::Win32::System::SystemServices::HEAP_OPTIMIZE_RESOURCES_INFORMATION { Version: 1, Flags: 0 };
        let _ = HeapSetInformation(None, HeapOptimizeResources, Some(&how as *const _ as _), size_of_val(&how));
        let _ = SetProcessWorkingSetSizeEx(GetCurrentProcess(), usize::MAX, usize::MAX, Default::default());
    }
}

/// One of the user's own folders, wherever they keep it.
fn known(id: &windows::core::GUID) -> Option<PathBuf> {
    let p = unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) }.ok()?;
    unsafe {
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s.map(PathBuf::from)
    }
}
pub fn downloads() -> PathBuf {
    known(&FOLDERID_Downloads).unwrap_or_else(|| crate::store::dir().join("received"))
}
/// Where people keep their things, by name.
pub fn places() -> Vec<(&'static str, PathBuf)> {
    [("Desktop", FOLDERID_Desktop), ("Downloads", FOLDERID_Downloads), ("Documents", FOLDERID_Documents), ("Pictures", FOLDERID_Pictures), ("Videos", FOLDERID_Videos), ("Music", FOLDERID_Music)]
        .into_iter()
        .filter_map(|(n, id)| Some((n, known(&id)?)))
        .collect()
}

pub fn copy_into(files: Vec<PathBuf>, dir: PathBuf) {
    std::thread::spawn(move || {
        for f in &files {
            // A folder cannot go into itself.
            if !dir.starts_with(f) {
                let _ = copy_all(f, &free_name(&dir, f));
            }
        }
        open(&dir.to_string_lossy());
    });
}
/// Copies a file, or a folder with everything in it. Links are left out: they could lead round in a circle.
pub fn copy_all(from: &Path, to: &Path) -> std::io::Result<()> {
    let m = std::fs::symlink_metadata(from)?;
    if m.is_dir() {
        std::fs::create_dir_all(to)?;
        for f in std::fs::read_dir(from)?.flatten() {
            let _ = copy_all(&f.path(), &to.join(f.file_name()));
        }
    } else if !m.file_type().is_symlink() {
        std::fs::copy(from, to)?;
    }
    Ok(())
}
pub fn free_name(dir: &Path, f: &Path) -> PathBuf {
    let stem = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let ext = f.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let mut p = dir.join(format!("{stem}{ext}"));
    for n in 2.. {
        if !p.exists() {
            break;
        }
        p = dir.join(format!("{stem} ({n}){ext}"));
    }
    p
}

/// Opens a file, folder, app or address the way Explorer would.
pub fn open(what: &str) {
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(what), None, None, SW_SHOWNORMAL) };
}

/// Presses a key combination, for Windows features that only have a shortcut.
pub fn keys(combo: &[VIRTUAL_KEY]) {
    let ev = |k: VIRTUAL_KEY, up| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } } };
    let v: Vec<INPUT> = combo.iter().map(|k| ev(*k, false)).chain(combo.iter().rev().map(|k| ev(*k, true))).collect();
    unsafe { SendInput(&v, size_of::<INPUT>() as i32) };
}

const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: PCWSTR = w!("DynamicNotch");
pub fn autostart() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, NAME, RRF_RT_REG_SZ, None, None, None) == ERROR_SUCCESS }
}
pub fn set_autostart(on: bool) {
    if let Ok(e) = std::env::current_exe() {
        set_autostart_for(on.then_some(e.as_path()));
    }
}
/// Which program to start when the user signs in, or none.
pub fn set_autostart_for(exe: Option<&Path>) {
    unsafe {
        let Some(e) = exe else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME);
            return;
        };
        let v: Vec<u16> = format!("\"{}\"", e.display()).encode_utf16().chain([0]).collect();
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAME, REG_SZ.0, Some(v.as_ptr() as _), v.len() as u32 * 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_over_files_from_different_folders() {
        let _ = unsafe { OleInitialize(None) };
        let d = std::env::temp_dir().join(format!("notch-parcel-{}", std::process::id()));
        let files = [d.join("a/One.txt"), d.join("b c/Zwei ä.png")].map(|f| PathBuf::from(f.to_string_lossy().replace('/', "\\")));
        for f in &files {
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, "x").unwrap();
        }
        let got = |v: &[PathBuf]| {
            let f = FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
            parcel(v).map(|p| unsafe {
                let mut m = p.GetData(&f).expect("browsers ask for this format");
                let v = drop_paths(HDROP(m.u.hGlobal.0));
                ReleaseStgMedium(&mut m);
                v
            })
        };
        assert_eq!(got(&files).unwrap(), files);
        assert_eq!(got(&[d.join("gone.txt"), files[1].clone()]).unwrap(), files[1..]);
        assert!(got(&[d.join("gone.txt")]).is_none());
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn a_copied_picture_becomes_a_png() {
        let _ = unsafe { OleInitialize(None) };
        // Two by one, 32 bits: blue, then red.
        let mut dib: Vec<u8> = [40i32, 2, 1, 1 | 32 << 16, 0, 0, 0, 0, 0, 0].iter().flat_map(|v| v.to_le_bytes()).collect();
        dib.extend([255, 0, 0, 0, 0, 0, 255, 0]);
        let f = picture_file(&dib).unwrap();
        let i = decode_image(&std::fs::read(&f).unwrap(), 100).unwrap();
        std::fs::remove_file(&f).unwrap();
        assert_eq!((i.w, i.h, &i.px[..]), (2, 1, &[255, 0, 0, 255, 0, 0, 255, 255][..]));
        assert!(picture_file(b"nonsense").is_none());
    }
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn files_dropped_from_explorer_arrive() {
        unsafe {
            OleInitialize(None).unwrap();
            let f = std::env::temp_dir().join(format!("island drop é {}.txt", std::process::id()));
            std::fs::write(&f, "x").unwrap();
            let it: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(f.as_path()), None).unwrap();
            let d: IDataObject = it.BindToHandler(None, &BHID_DataObject).unwrap();
            let got = Rc::new(RefCell::new(vec![]));
            let g = got.clone();
            let t: IDropTarget = Target {
                send: Box::new(move |d| {
                    if let Drop::Files(v) = d {
                        g.borrow_mut().extend(v)
                    }
                }),
            }
            .into();
            let mut e = DROPEFFECT_COPY;
            t.Drop(&d, MODIFIERKEYS_FLAGS(0), POINTL::default(), &mut e).unwrap();
            assert_eq!(e, DROPEFFECT_COPY);
            assert_eq!(got.borrow()[0].file_name(), f.file_name());
        }
    }

    #[test]
    fn copies_never_replace() {
        let d = std::env::temp_dir().join(format!("island-copy-{}", std::process::id()));
        // Left by an earlier run with the same number.
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let f = Path::new(r"C:\x\a.b.png");
        assert_eq!(free_name(&d, f), d.join("a.b.png"));
        std::fs::write(d.join("a.b.png"), "").unwrap();
        std::fs::write(d.join("a.b (2).png"), "").unwrap();
        assert_eq!(free_name(&d, f), d.join("a.b (3).png"));
    }
}
