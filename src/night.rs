//! The notch's own night light: warms the screen through its colour tables, and undoes it on the way out.
//! Where those cannot be used (HDR screens, some drivers) Windows' magnifier tints the picture instead.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Mutex;
use std::time::Duration;
use windows::core::{w, Interface, PCWSTR};
use windows::Win32::Graphics::Dxgi::Common::DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::ColorSystem::{GetDeviceGammaRamp, SetDeviceGammaRamp};
use windows::Win32::UI::Magnification::*;

type Ramp = [u16; 768];

/// How much red, green and blue remain. `s` fades the effect in; `warmth` runs 0 to 1.
fn gains(s: f32, warmth: f32) -> [f32; 3] {
    let k = 5500.0 - 2000.0 * warmth.clamp(0.0, 1.0);
    // Colour of a glowing body at this temperature (Tanner Helland's fit).
    let t = k / 100.0;
    let g = (99.470_8 * t.ln() - 161.119_57) / 255.0;
    let b = (138.517_73 * (t - 10.0).ln() - 305.044_8) / 255.0;
    [1.0, g, b].map(|v| 1.0 + (v.clamp(0.0, 1.0) - 1.0) * s)
}
fn plain() -> Ramp {
    std::array::from_fn(|i| (i % 256 * 257) as u16)
}
fn tint(base: &Ramp, g: [f32; 3]) -> Ramp {
    std::array::from_fn(|i| (base[i] as f32 * g[i / 256]) as u16)
}
/// A table left warm by a crash must not be taken for the screen's own.
fn trusted(r: Ramp) -> Ramp {
    if (r[767] as f32) < r[255] as f32 * 0.9 { plain() } else { r }
}

/// Each screen's own table, as it was before.
static OWN: Mutex<Option<HashMap<String, Ramp>>> = Mutex::new(None);

fn screens() -> Vec<String> {
    let mut v = vec![];
    for i in 0.. {
        let mut d = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        if !unsafe { EnumDisplayDevicesW(None, i, &mut d, 0) }.as_bool() {
            return v;
        }
        if d.StateFlags.contains(DISPLAY_DEVICE_ATTACHED_TO_DESKTOP) {
            let n = d.DeviceName.iter().position(|c| *c == 0).unwrap_or(d.DeviceName.len());
            v.push(String::from_utf16_lossy(&d.DeviceName[..n]));
        }
    }
    v
}
fn with_dc<T>(name: &str, f: impl FnOnce(HDC) -> Option<T>) -> Option<T> {
    unsafe {
        let n: Vec<u16> = name.encode_utf16().chain([0]).collect();
        let dc = CreateDCW(w!("DISPLAY"), PCWSTR(n.as_ptr()), None, None);
        if dc.is_invalid() {
            return None;
        }
        let r = f(dc);
        let _ = DeleteDC(dc);
        r
    }
}
fn get(dc: HDC) -> Option<Ramp> {
    let mut r = [0; 768];
    unsafe { GetDeviceGammaRamp(dc, r.as_mut_ptr() as _) }.as_bool().then_some(r)
}
fn put(dc: HDC, r: &Ramp) -> bool {
    unsafe { SetDeviceGammaRamp(dc, r.as_ptr() as _) }.as_bool()
}

fn any_hdr() -> bool {
    unsafe {
        let Ok(f) = CreateDXGIFactory1::<IDXGIFactory1>() else { return false };
        (0..).map_while(|i| f.EnumAdapters1(i).ok()).any(|a| {
            (0..).map_while(|i| a.EnumOutputs(i).ok()).any(|o| o.cast::<IDXGIOutput6>().and_then(|o| o.GetDesc1()).is_ok_and(|d| d.ColorSpace == DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020))
        })
    }
}
/// The colours Windows shows for a warmth and for how far they fade to grey, 0 to 1.
fn colours(g: [f32; 3], grey: f32) -> [f32; 25] {
    // How bright each colour looks to the eye.
    const EYE: [f32; 3] = [0.2126, 0.7152, 0.0722];
    let mut m = [0.0; 25];
    for from in 0..3 {
        for to in 0..3 {
            m[from * 5 + to] = g[to] * (EYE[from] * grey + if from == to { 1.0 - grey } else { 0.0 });
        }
    }
    (m[18], m[24]) = (1.0, 1.0);
    m
}
fn magnify(g: [f32; 3], grey: f32) -> bool {
    unsafe { MagSetFullscreenColorEffect(&MAGCOLOREFFECT { transform: colours(g, grey) }) }.as_bool()
}

/// Warms every screen. False when a screen refused.
fn warm(s: f32, warmth: f32) -> bool {
    let mut own = OWN.lock().unwrap_or_else(|e| e.into_inner());
    let own = own.get_or_insert_default();
    let mut all = true;
    for n in screens() {
        let ok = with_dc(&n, |dc| {
            if !own.contains_key(&n) {
                own.insert(n.clone(), trusted(get(dc)?));
            }
            let r = tint(&own[&n], gains(s, warmth));
            // Windows may limit how far a table can go: take the most it allows.
            Some(get(dc) == Some(r) || put(dc, &r) || put(dc, &tint(&own[&n], gains(s, warmth).map(|v| v.max(0.6)))))
        });
        all &= ok == Some(true);
    }
    all
}

/// Puts every screen back as it was.
pub fn restore() {
    if let Some(own) = OWN.lock().unwrap_or_else(|e| e.into_inner()).take() {
        for (n, r) in own {
            with_dc(&n, |dc| Some(put(dc, &r)));
        }
    }
}

/// Follows (night light, warmth, black and white), fading between them.
pub fn run(rx: Receiver<(bool, f32, bool)>) {
    let (mut s, mut to, mut warmth) = (0.0f32, 0.0f32, 0.5f32);
    let (mut grey, mut grey_to) = (0.0f32, 0.0f32);
    // `lens`: the night light goes through Windows' magnifier too. `open`: that magnifier is in use.
    let (mut lens, mut open) = (false, false);
    let mut first = true;
    let step = |v: f32, to: f32| if v < to { (v + 0.04).min(to) } else { (v - 0.04).max(to) };
    loop {
        // Games and drivers sometimes reset the tables, so they are looked after while it is on.
        let wait = if s != to || grey != grey_to { Duration::from_millis(16) } else { Duration::from_secs(if to > 0.0 { 2 } else { 86_400 }) };
        match rx.recv_timeout(wait) {
            Err(RecvTimeoutError::Disconnected) => return,
            Ok(mut m) => {
                while let Ok(n) = rx.try_recv() {
                    m = n;
                }
                (to, warmth, grey_to) = (m.0 as i32 as f32, m.1, m.2 as i32 as f32);
                if first && m.0 {
                    first = false;
                    lens = any_hdr();
                }
            }
            Err(_) => {}
        }
        (s, grey) = (step(s, to), step(grey, grey_to));
        if !lens {
            if s == 0.0 && to == 0.0 {
                restore();
            } else if !warm(s, warmth) && s == to {
                restore();
                lens = true;
            }
        }
        let used = grey > 0.0 || (lens && s > 0.0);
        if used && !open {
            open = unsafe { MagInitialize() }.as_bool();
        }
        if open {
            magnify(if lens { gains(s, warmth) } else { [1.0; 3] }, grey);
            // Let go when nothing is left to change, so that games draw straight to the screen again.
            if !used && s == to && grey == grey_to {
                open = !unsafe { MagUninitialize() }.as_bool();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grey_treats_every_colour_alike() {
        let m = colours([1.0; 3], 0.0);
        assert!((0..25).all(|i| m[i] == (i % 6 == 0) as i32 as f32), "unchanged");
        let m = colours([1.0, 0.8, 0.5], 1.0);
        for from in 0..3 {
            assert!((m[from * 5 + 1] - 0.8 * m[from * 5]).abs() < 1e-6 && (m[from * 5 + 2] - 0.5 * m[from * 5]).abs() < 1e-6);
        }
        assert!((m[0] + m[5] + m[10] - 1.0).abs() < 1e-6, "white stays white");
    }

    /// Turns the real screen grey for a second, reading a colourful pixel through the magnifier's own settings.
    #[test]
    #[ignore]
    fn live_black_and_white_comes_and_goes() {
        let read = || {
            let mut e = MAGCOLOREFFECT::default();
            unsafe { MagGetFullscreenColorEffect(&mut e) }.as_bool().then_some(e.transform)
        };
        assert!(unsafe { MagInitialize() }.as_bool());
        let was = read().unwrap();
        assert!(magnify([1.0; 3], 1.0));
        assert_eq!(read().unwrap(), colours([1.0; 3], 1.0));
        std::thread::sleep(Duration::from_millis(700));
        assert!(magnify([1.0; 3], 0.0));
        assert_eq!(read().unwrap(), was);
        assert!(unsafe { MagUninitialize() }.as_bool());
    }

    #[test]
    fn warmer_means_less_blue() {
        assert_eq!(gains(0.0, 1.0), [1.0; 3]);
        let (a, b) = (gains(1.0, 0.1), gains(1.0, 0.9));
        assert!(a[0] == 1.0 && a[2] < a[1] && b[2] < a[2] && b[1] < a[1] && b[2] > 0.5, "{a:?} {b:?}");
        let r = tint(&plain(), gains(1.0, 0.5));
        assert!(r[255] == 65535 && r[767] < 50_000 && (512..767).all(|i| r[i] <= r[i + 1]));
        assert_eq!(trusted(r), plain());
        assert_eq!(trusted(plain()), plain());
    }

    /// Warms the real screen for a moment, then checks that it is exactly as before.
    #[test]
    #[ignore]
    fn live_night_light_comes_and_goes() {
        let see = || screens().into_iter().map(|n| with_dc(&n, get)).collect::<Vec<_>>();
        let was = see();
        for w in [0.0, 0.5, 1.0] {
            assert!(warm(1.0, w), "warmth {w}");
            std::thread::sleep(Duration::from_millis(150));
            let r = see()[0].unwrap();
            println!("warmth {w}: blue {:.2}, wanted {:.2}", r[767] as f32 / 65535.0, gains(1.0, w)[2]);
            assert!((r[767] as f32 / 65535.0 - gains(1.0, w)[2]).abs() < 0.01);
        }
        restore();
        assert!(see() == was);
    }
}
