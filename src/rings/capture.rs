//! Pictures of windows, wallpapers and whole desktops.
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
use windows::Win32::System::Com::*;
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Top-down BGRA, premultiplied.
#[derive(Clone)]
pub struct Img {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
}

impl Img {
    pub fn solid(w: i32, h: i32, c: [u8; 4]) -> Img {
        Img { w, h, px: c.repeat((w * h) as usize) }
    }
}

pub fn frame_rect(h: HWND) -> RECT {
    unsafe {
        let mut r = RECT::default();
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, 16).is_err() || r.right <= r.left {
            let _ = GetWindowRect(h, &mut r);
        }
        r
    }
}

pub fn window(h: HWND) -> Option<Img> {
    unsafe {
        if IsHungAppWindow(h).as_bool() || IsIconic(h).as_bool() {
            return None;
        }
        let mut wr = RECT::default();
        GetWindowRect(h, &mut wr).ok()?;
        let (w, ht) = (wr.right - wr.left, wr.bottom - wr.top);
        if w < 8 || ht < 8 || w > 16000 || ht > 16000 {
            return None;
        }
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: -ht, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(Some(screen), &bi, DIB_RGB_COLORS, &mut bits, None, 0);
        ReleaseDC(None, screen);
        let Ok(bmp) = bmp else {
            let _ = DeleteDC(dc);
            return None;
        };
        let old = SelectObject(dc, bmp.into());
        let ok = PrintWindow(h, dc, PRINT_WINDOW_FLAGS(2)).as_bool();
        let _ = GdiFlush();
        let mut out = None;
        if ok {
            let mut src = std::borrow::Cow::Borrowed(std::slice::from_raw_parts(bits as *const u8, (w * ht * 4) as usize));
            // Apps that know nothing of display scaling draw small and Windows enlarges them;
            // the picture arrives before that step, in the top left corner.
            let zoom = GetDpiForWindow(h) as f32 / GetDpiForSystem() as f32;
            if zoom > 0.1 && zoom < 0.99 {
                src = enlarge(&src, w, ht, zoom).into();
            }
            let f = frame_rect(h);
            let (l, t) = ((f.left - wr.left).clamp(0, w - 1), (f.top - wr.top).clamp(0, ht - 1));
            let (r, b) = ((f.right - wr.left).clamp(l + 1, w), (f.bottom - wr.top).clamp(t + 1, ht));
            let mut px = Vec::with_capacity(((r - l) * (b - t) * 4) as usize);
            for y in t..b {
                let o = (y * w) as usize * 4;
                px.extend_from_slice(&src[o + l as usize * 4..o + r as usize * 4]);
            }
            let blank = px.chunks_exact(4).step_by(97).all(|c| c[0] == 0 && c[1] == 0 && c[2] == 0);
            for c in px.chunks_exact_mut(4) {
                c[3] = 255;
            }
            if !blank {
                out = Some(Img { w: r - l, h: b - t, px });
            }
        }
        SelectObject(dc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        out
    }
}

/// Stretch the top left `zoom` part of a w x h picture over all of it, blending between pixels.
fn enlarge(src: &[u8], w: i32, h: i32, zoom: f32) -> Vec<u8> {
    let (mx, my) = (((w as f32 * zoom) as i32 - 1).max(0), ((h as f32 * zoom) as i32 - 1).max(0));
    let spot = |v: i32, m: i32| {
        let f = ((v as f32 + 0.5) * zoom - 0.5).clamp(0.0, m as f32);
        (f as i32, (f as i32 + 1).min(m), (f.fract() * 256.0) as u32)
    };
    let cols: Vec<_> = (0..w).map(|x| spot(x, mx)).collect();
    let mut out = Vec::with_capacity(src.len());
    for y in 0..h {
        let (y0, y1, fy) = spot(y, my);
        for &(x0, x1, fx) in &cols {
            let at = |x: i32, y: i32, k: usize| src[((y * w + x) * 4) as usize + k] as u32;
            for k in 0..4 {
                let (a, b) = (at(x0, y0, k) * (256 - fx) + at(x1, y0, k) * fx, at(x0, y1, k) * (256 - fx) + at(x1, y1, k) * fx);
                out.push(((a * (256 - fy) + b * fy) >> 16) as u8);
            }
        }
    }
    out
}

/// Decode an image file and scale it to cover `w`x`h`, like Windows' "Fill" wallpaper mode.
pub fn cover(path: &str, w: i32, h: i32) -> Result<Img> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_ALL)?;
        let dec = f.CreateDecoderFromFilename(&HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
        let fr = dec.GetFrame(0)?;
        let (mut iw, mut ih) = (0, 0);
        fr.GetSize(&mut iw, &mut ih)?;
        let s = (w as f32 / iw as f32).max(h as f32 / ih as f32);
        let (sw, sh) = (((iw as f32 * s).ceil() as i32).max(w), ((ih as f32 * s).ceil() as i32).max(h));
        let conv = f.CreateFormatConverter()?;
        conv.Initialize(&fr, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let sc = f.CreateBitmapScaler()?;
        sc.Initialize(&conv, sw as u32, sh as u32, WICBitmapInterpolationModeFant)?;
        let mut px = vec![0u8; (w * h * 4) as usize];
        // Windows cuts wide pictures evenly, but tall ones a third from the top and two thirds from the bottom.
        let rc = WICRect { X: (sw - w) / 2, Y: (sh - h) / 3, Width: w, Height: h };
        sc.CopyPixels(&rc, w as u32 * 4, &mut px)?;
        for c in px.chunks_exact_mut(4) {
            c[3] = 255;
        }
        Ok(Img { w, h, px })
    }
}

/// Paint `src` onto `dst` at x,y with corners of radius `rad` left out.
pub fn paste(dst: &mut Img, src: &Img, x: i32, y: i32, rad: i32) {
    for sy in 0..src.h {
        let dy = y + sy;
        if dy < 0 || dy >= dst.h {
            continue;
        }
        let e = rad - sy.min(src.h - 1 - sy);
        let inset = if e > 0 { rad - ((rad * rad - e * e) as f32).max(0.0).sqrt() as i32 } else { 0 };
        let a = (x + inset).max(0);
        let b = (x + src.w - inset).min(dst.w);
        if b <= a {
            continue;
        }
        let d = ((dy * dst.w + a) * 4) as usize;
        let s = ((sy * src.w + a - x) * 4) as usize;
        let n = ((b - a) * 4) as usize;
        dst.px[d..d + n].copy_from_slice(&src.px[s..s + n]);
    }
}

/// The desktop as it is, icons and all, or else its wallpaper.
pub fn desk(w: i32, h: i32) -> Img {
    unsafe {
        let real = FindWindowW(w!("Progman"), None).ok().and_then(window).filter(|i| (i.w, i.h) == (w, h));
        real.or_else(|| super::desktops::wallpaper(&GUID::zeroed()).and_then(|p| cover(&p, w, h).ok())).unwrap_or_else(|| Img::solid(w, h, [60, 40, 30, 255]))
    }
}

/// A much smaller copy, to remember a window by.
pub fn small(i: &Img) -> Img {
    let k = (i.w / 640).max(1);
    let (w, h) = ((i.w / k).max(1), (i.h / k).max(1));
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let mut s = [0u32; 4];
            for yy in 0..k {
                for xx in 0..k {
                    for j in 0..4 {
                        s[j] += i.px[(((y * k + yy) * i.w + x * k + xx) * 4) as usize + j] as u32;
                    }
                }
            }
            px.extend(s.map(|v| (v / (k * k) as u32) as u8));
        }
    }
    Img { w, h, px }
}

/// What stands in for a window nobody has seen yet: its icon on a dark card.
pub fn card(icon: Option<&Img>) -> Img {
    let mut c = Img::solid(960, 600, [44, 37, 34, 255]);
    if let Some(i) = icon {
        let (x0, y0) = ((c.w - i.w) / 2, (c.h - i.h) / 2);
        for y in 0..i.h {
            for x in 0..i.w {
                let (s, d) = (((y * i.w + x) * 4) as usize, (((y + y0) * c.w + x + x0) * 4) as usize);
                if x + x0 < 0 || y + y0 < 0 || x + x0 >= c.w || y + y0 >= c.h {
                    continue;
                }
                let a = i.px[s + 3] as u32;
                for j in 0..3 {
                    c.px[d + j] = (i.px[s + j] as u32 + c.px[d + j] as u32 * (255 - a) / 255).min(255) as u8;
                }
            }
        }
    }
    c
}

/// Small, heavily blurred copy; stretched back up it reads as frosted glass.
pub fn blurred(i: &Img) -> Img {
    let (w, h) = (96, (96 * i.h / i.w).max(1));
    let mut f = vec![[0f32; 3]; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let (x0, x1, y0, y1) = (x * i.w / w, (x + 1) * i.w / w, y * i.h / h, (y + 1) * i.h / h);
            let (mut s, mut n) = ([0f32; 3], 0f32);
            for yy in (y0..y1).step_by(4) {
                for xx in (x0..x1).step_by(4) {
                    let o = ((yy * i.w + xx) * 4) as usize;
                    for k in 0..3 {
                        s[k] += i.px[o + k] as f32;
                    }
                    n += 1.0;
                }
            }
            f[(y * w + x) as usize] = s.map(|v| v / n.max(1.0));
        }
    }
    for _ in 0..3 {
        for (dx, dy) in [(1, 0), (0, 1)] {
            let g = f.clone();
            for y in 0..h {
                for x in 0..w {
                    let mut s = [0f32; 3];
                    for k in -2..=2i32 {
                        let c = g[((y + k * dy).clamp(0, h - 1) * w + (x + k * dx).clamp(0, w - 1)) as usize];
                        for j in 0..3 {
                            s[j] += c[j] / 5.0;
                        }
                    }
                    f[(y * w + x) as usize] = s;
                }
            }
        }
    }
    Img { w, h, px: f.iter().flat_map(|c| [c[0] as u8, c[1] as u8, c[2] as u8, 255]).collect() }
}

#[cfg(test)]
mod tests {
    #[test]
    fn scaled_windows_fill_their_frame() {
        // 10x5 frame, content only in the top left 8x4 (125% scaling); the rest is black.
        let src: Vec<u8> = (0..5).flat_map(|y| (0..10).flat_map(move |x| [if x < 8 && y < 4 { 200u8 } else { 0 }; 4])).collect();
        let out = super::enlarge(&src, 10, 5, 0.8);
        assert_eq!(out.len(), src.len());
        assert!(out.iter().all(|v| *v == 200));
    }
    #[test]
    fn small_copies_and_cards_have_the_right_size() {
        use super::*;
        let s = small(&Img::solid(1920, 1200, [9, 8, 7, 255]));
        assert_eq!((s.w, s.h, s.px.len()), (640, 400, 640 * 400 * 4));
        assert!(s.px.chunks_exact(4).all(|c| c == [9, 8, 7, 255]));
        let c = card(Some(&Img::solid(2000, 10, [1, 2, 3, 255])));
        assert_eq!(c.px.len(), 960 * 600 * 4);
    }
}
