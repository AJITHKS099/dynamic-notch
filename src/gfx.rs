//! Direct2D drawing on a transparent DirectComposition swap chain.
//! All coordinates are in design units; `scale` turns them into pixels.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use windows::core::{Interface, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HMODULE, HWND, RECT};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dwm::{DwmFlush, DwmGetCompositionTimingInfo, DWM_TIMING_INFO};
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::Performance::QueryPerformanceFrequency;
use windows::Win32::System::Threading::WaitForSingleObjectEx;
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows_numerics::{Matrix3x2, Vector2};

mod decor;
pub use decor::film;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Col(pub f32, pub f32, pub f32, pub f32);

/// A colour by its hue, how strong and how bright, all 0 to 1.
pub fn hsv(h: f32, s: f32, v: f32) -> Col {
    let f = |n: f32| {
        let k = (n + h * 6.0).rem_euclid(6.0);
        v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    Col(f(5.0), f(3.0), f(1.0), 1.0)
}
pub const fn hex(v: u32) -> Col {
    Col(((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0, 1.0)
}

impl Col {
    pub const fn a(self, a: f32) -> Col {
        Col(self.0, self.1, self.2, a)
    }
    pub fn mix(self, o: Col, t: f32) -> Col {
        let m = |a: f32, b: f32| a + (b - a) * t;
        Col(m(self.0, o.0), m(self.1, o.1), m(self.2, o.2), m(self.3, o.3))
    }
    /// The same colour for a white background: dark and light change places, the hue stays, and what would be too
    /// pale to read there is deepened.
    pub fn light(self) -> Col {
        let (hi, lo) = (self.0.max(self.1).max(self.2), self.0.min(self.1).min(self.2));
        let s = 1.0 - hi - lo;
        let c = Col(self.0 + s, self.1 + s, self.2 + s, self.3);
        let luma = 0.21 * c.0 + 0.72 * c.1 + 0.07 * c.2;
        // Only real colours: greys and faint tints are as they should be.
        let k = 1.0 - (1.0 - (0.42 / luma.max(0.01)).min(1.0)) * crate::anim::smooth(0.35, 0.6, hi - lo);
        Col(c.0 * k, c.1 * k, c.2 * k, c.3)
    }
    fn d2d(self) -> D2D1_COLOR_F {
        D2D1_COLOR_F { r: self.0, g: self.1, b: self.2, a: self.3 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct R {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn r(x: f32, y: f32, w: f32, h: f32) -> R {
    R { x, y, w, h }
}

impl R {
    pub fn has(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    pub fn inset(&self, d: f32) -> R {
        r(self.x + d, self.y + d, self.w - 2.0 * d, self.h - 2.0 * d)
    }
    pub fn cx(&self) -> f32 {
        self.x + self.w / 2.0
    }
    pub fn cy(&self) -> f32 {
        self.y + self.h / 2.0
    }
    pub fn union(&self, o: &R) -> R {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        r(x, y, (self.x + self.w).max(o.x + o.w) - x, (self.y + self.h).max(o.y + o.h) - y)
    }
    fn d2d(self) -> D2D_RECT_F {
        D2D_RECT_F { left: self.x, top: self.y, right: self.x + self.w, bottom: self.y + self.h }
    }
}

/// Premultiplied BGRA pixels, independent of any graphics device.
pub struct Img {
    pub id: u64,
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

impl Img {
    pub fn new(w: u32, h: u32, px: Vec<u8>) -> Arc<Img> {
        assert_eq!(px.len(), (w * h * 4) as usize);
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Arc::new(Img { id: NEXT.fetch_add(1, Ordering::Relaxed), w, h, px })
    }

    /// Box-averages down to a tiny image, used as a soft backdrop.
    pub fn shrink(&self, w: u32, h: u32) -> Arc<Img> {
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                let (x0, y0) = (x * self.w / w, y * self.h / h);
                let x1 = ((x + 1) * self.w / w).max(x0 + 1).min(self.w);
                let y1 = ((y + 1) * self.h / h).max(y0 + 1).min(self.h);
                let mut sum = [0u64; 4];
                for sy in y0..y1 {
                    for sx in x0..x1 {
                        let i = ((sy * self.w + sx) * 4) as usize;
                        for c in 0..4 {
                            sum[c] += self.px[i + c] as u64;
                        }
                    }
                }
                let n = ((x1 - x0) * (y1 - y0)).max(1) as u64;
                out.extend(sum.map(|s| (s / n) as u8));
            }
        }
        Img::new(w, h, out)
    }

    /// The most characterful colour of the picture, lightened enough to read on black.
    pub fn accent(&self) -> Col {
        let small = self.shrink(12.min(self.w), 12.min(self.h));
        let mut best = (0.0f32, hex(0xE0E0E0));
        for p in small.px.chunks_exact(4) {
            let (b, g, rr) = (p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0);
            let (max, min) = (rr.max(g).max(b), rr.min(g).min(b));
            let score = (max - min) * (0.35 + max);
            if max > 0.15 && score > best.0 {
                best = (score, Col(rr, g, b, 1.0));
            }
        }
        if best.0 < 0.08 {
            return hex(0xDADADA);
        }
        let c = best.1;
        let k = 1.0 / c.0.max(c.1).max(c.2);
        let bright = Col(c.0 * k, c.1 * k, c.2 * k, 1.0);
        let lum = 0.3 * bright.0 + 0.59 * bright.1 + 0.11 * bright.2;
        // A little grey keeps vivid covers from glaring on black.
        bright.mix(Col(lum, lum, lum, 1.0), 0.2).mix(hex(0xFFFFFF), (0.62 - lum).clamp(0.08, 0.35)).mix(hex(0), 0.08)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Al {
    L,
    C,
    R,
}

/// How a layout sits in its box.
#[derive(Clone, Copy, PartialEq)]
enum Fit {
    Plain,
    L,
    C,
    R,
    Wrap,
}

/// Text style: size, weight, monospaced.
#[derive(Clone, Copy)]
pub struct St(pub f32, pub i32, pub bool);

/// The first font this PC has: Windows 10 lacks the newer ones.
fn font(dw: &IDWriteFactory, mono: bool) -> &'static str {
    let names: [&str; 2] = if mono { ["Cascadia Mono", "Consolas"] } else { ["Segoe UI Variable Display", "Segoe UI"] };
    let has = |n: &str| unsafe {
        let mut all = None;
        let (mut i, mut yes) = (0, windows::core::BOOL(0));
        let _ = dw.GetSystemFontCollection(&mut all, false);
        all.is_some_and(|a| a.FindFamilyName(&HSTRING::from(n), &mut i, &mut yes).is_ok()) && yes.as_bool()
    };
    if has(names[0]) { names[0] } else { names[1] }
}

/// How much of the picture a frame redraws. The screen cycles through three buffers, so anything
/// but `Whole` is right only after three whole frames showing the same thing.
#[derive(Clone, Copy, PartialEq)]
pub enum Frame {
    Whole,
    /// Drawn over what is there, all within these pixels.
    Over([i32; 4]),
    /// These pixels start empty and nothing outside them changes.
    Part([i32; 4]),
}

/// Signalled by Windows when the next frame may be drawn.
struct Ready(HANDLE);
impl Drop for Ready {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Seconds between two refreshes of the screen.
fn refresh_period() -> f32 {
    let mut t = DWM_TIMING_INFO { cbSize: size_of::<DWM_TIMING_INFO>() as u32, ..Default::default() };
    let mut f = 0;
    unsafe {
        let _ = DwmGetCompositionTimingInfo(HWND::default(), &mut t);
        let _ = QueryPerformanceFrequency(&mut f);
    }
    let (p, f) = (t.qpcRefreshPeriod, f as f64);
    let p = p as f64 / f.max(1.0);
    if (0.002..0.05).contains(&p) { p as f32 } else { 1.0 / 60.0 }
}

/// Pictures drawn by a shader (`scenes/scenes.hlsl`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Scene {
    Lake,
    /// The plain in fair weather, in great heat, in rain, and in snow or fog.
    Mild,
    Hot,
    Wet,
    Chill,
}
const INK: [&[u8]; 5] = [include_bytes!("scenes/lake.cso"), include_bytes!("scenes/mild.cso"), include_bytes!("scenes/hot.cso"), include_bytes!("scenes/wet.cso"), include_bytes!("scenes/chill.cso")];
/// A shader being made, or made. Drivers take up to a fifth of a second, so it happens on another thread.
#[derive(Default)]
enum Ink {
    #[default]
    None,
    Making(std::sync::mpsc::Receiver<Option<Inked>>),
    Made(ID3D11PixelShader),
    Failed,
}
/// The graphics device may be used from any thread, and so may what it makes.
struct Inked(ID3D11PixelShader);
unsafe impl Send for Inked {}
struct Maker(ID3D11Device);
unsafe impl Send for Maker {}
fn make_ink(d: Maker, which: Scene) -> Option<Inked> {
    let mut ink = None;
    unsafe { d.0.CreatePixelShader(INK[which as usize], None, Some(&mut ink)) }.ok()?;
    ink.map(Inked)
}
/// An outline.
pub type Geo = ID2D1PathGeometry1;
/// How drawing a scene went.
#[derive(PartialEq, Debug)]
pub enum Shown {
    Yes,
    /// Its shader is on the way: ask again in a moment.
    Soon,
    No,
}
struct Shaders {
    ic: ID3D11DeviceContext,
    cover: ID3D11VertexShader,
    ink: [Ink; 5],
    consts: ID3D11Buffer,
}
struct Canvas {
    px: (u32, u32),
    view: ID3D11RenderTargetView,
    bmp: ID2D1Bitmap1,
    /// What was drawn on it last.
    drawn: [f32; 12],
}

struct Dev {
    /// No graphics chip: scenes stand still.
    soft: bool,
    shaders: Option<Shaders>,
    canvas: HashMap<Scene, Canvas>,
    /// The film that plays in the notch.
    decor: Option<decor::Decor>,
    /// The screen's next picture, for a film that is painted straight onto it.
    back: Option<ID3D11RenderTargetView>,
    target: Option<ID2D1Bitmap1>,
    ctx: ID2D1DeviceContext5,
    d3d: ID3D11Device,
    swap: IDXGISwapChain1,
    ready: Ready,
    brush: ID2D1SolidColorBrush,
    _comp: Option<(IDCompositionDevice, IDCompositionTarget, IDCompositionVisual)>,
    bitmaps: HashMap<u64, (ID2D1Bitmap1, u64)>,
    svgs: HashMap<(usize, [u8; 4], u32), ID2D1SvgDocument>,
}

impl Dev {
    fn rt(&self) -> &ID2D1RenderTarget {
        &self.ctx
    }
}

pub struct Gfx {
    factory: ID2D1Factory1,
    dw: IDWriteFactory,
    dev: Dev,
    hwnd: Option<HWND>,
    px: (u32, u32),
    pub scale: f32,
    formats: HashMap<(u32, i32, bool), IDWriteTextFormat>,
    dash: ID2D1StrokeStyle,
    round: ID2D1StrokeStyle,
    stack: Vec<Matrix3x2>,
    frame: u64,
    pub lost: bool,
    waited: bool,
    part: Option<[i32; 4]>,
    clipped: bool,
    /// Seconds between screen refreshes.
    pub period: f32,
    /// White mode: every colour is drawn as its light counterpart. Pictures stay as they are.
    pub light: bool,
    /// The notch lets what is behind it shine through.
    pub glass: bool,
    /// Set while the shape moves: text then glides instead of snapping to whole pixels.
    pub glide: bool,
    /// Words lie on a picture and get a little shade of their own.
    pub shade: bool,
    /// The notch's own colour, for films that let it show.
    pub ground: Col,
    /// The colours of the country, for a film about its day.
    pub flag: [crate::films::math::V3; 3],
    /// Where words and signs lie on a notch that is all film, in pixels of the window, and the middle between them.
    /// There is one for the notch itself and one for each small copy of it in the settings; `spot` says which is drawn.
    quiet: [(Vec<[f32; 4]>, Option<f32>); 3],
    pub spot: usize,
    quiet_new: Vec<[f32; 4]>,
    /// How far the pane that is drawn on lies from the window's corner.
    shift: (f32, f32),
    /// The moment of the film that goes under this frame.
    film_now: f64,
    /// How many refreshes of the screen each frame stays, while things move.
    pub every: u32,
    layouts: HashMap<u64, (IDWriteTextLayout, u64)>,
}

fn make_dev(factory: &ID2D1Factory1, hwnd: Option<HWND>, w: u32, h: u32) -> Result<Dev> {
    unsafe {
        let (mut d3d, mut soft) = (None, false);
        for kind in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
            let ok = D3D11CreateDevice(None, kind, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d3d), None, None);
            if ok.is_ok() {
                soft = kind == D3D_DRIVER_TYPE_WARP;
                break;
            }
        }
        let d3d: ID3D11Device = d3d.ok_or_else(windows::core::Error::from_thread)?;
        let dxgi: IDXGIDevice = d3d.cast()?;
        let adapter = dxgi.GetAdapter()?;
        if let Ok(d) = adapter.GetDesc() {
            let n = d.Description.iter().position(|c| *c == 0).unwrap_or(d.Description.len());
            if crate::log::GPU.set(String::from_utf16_lossy(&d.Description[..n])).is_err() {
                crate::log::used("graphics restarted");
            }
        }
        if soft {
            crate::log::used("drawing without a graphics chip");
        }
        let f2: IDXGIFactory2 = adapter.GetParent()?;
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: w,
            Height: h,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 3,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            Flags: DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 as u32,
            ..Default::default()
        };
        let swap = f2.CreateSwapChainForComposition(&dxgi, &desc, None)?;
        // Two frames in flight. Measured at 165 Hz: one missed 18% of refreshes, two missed 6%, three 8%.
        let s2: IDXGISwapChain2 = swap.cast()?;
        s2.SetMaximumFrameLatency(2)?;
        let ready = Ready(s2.GetFrameLatencyWaitableObject());
        let ctx: ID2D1DeviceContext5 = factory.CreateDevice(&dxgi)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?.cast()?;
        ctx.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        let comp = match hwnd {
            Some(hwnd) => {
                let c: IDCompositionDevice = DCompositionCreateDevice(&dxgi)?;
                let t = c.CreateTargetForHwnd(hwnd, true)?;
                let v = c.CreateVisual()?;
                v.SetContent(&swap)?;
                t.SetRoot(&v)?;
                c.Commit()?;
                Some((c, t, v))
            }
            None => None,
        };
        let brush = ctx.CreateSolidColorBrush(&hex(0).d2d(), None)?;
        Ok(Dev { soft, shaders: None, canvas: HashMap::new(), decor: None, back: None, target: None, ctx, d3d, swap, ready, brush, _comp: comp, bitmaps: HashMap::new(), svgs: HashMap::new() })
    }
}

impl Gfx {
    pub fn new(hwnd: Option<HWND>, w: u32, h: u32, scale: f32) -> Result<Gfx> {
        unsafe {
            let factory: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let dev = make_dev(&factory, hwnd, w, h)?;
            let base = D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND,
                miterLimit: 1.0,
                ..Default::default()
            };
            let f0: &ID2D1Factory = &factory;
            let round = f0.CreateStrokeStyle(&base, None)?;
            let dash = f0.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { dashStyle: D2D1_DASH_STYLE_CUSTOM, ..base }, Some(&[3.5, 4.0]))?;
            Ok(Gfx { factory, dw, dev, hwnd, px: (w, h), scale, formats: HashMap::new(), dash, round, stack: vec![], frame: 0, lost: false, every: 1, waited: false, part: None, clipped: false, period: refresh_period(), light: false, glass: false, glide: false, shade: false, ground: hex(0), flag: Default::default(), quiet: Default::default(), spot: 0, quiet_new: vec![], shift: (0.0, 0.0), film_now: 0.0, layouts: HashMap::new() })
        }
    }

    pub fn resize(&mut self, w: u32, h: u32, scale: f32) {
        self.px = (w, h);
        self.scale = scale;
        // `begin` rebuilds, and keeps trying if the graphics driver is not ready.
        self.lost = true;
    }

    /// Replaces the graphics device. A window can hold only one composition target,
    /// so the old one has to go before the new one is made.
    fn rebuild(&mut self) -> Result<()> {
        self.dev._comp = None;
        self.period = refresh_period();
        self.waited = false;
        self.dev = make_dev(&self.factory, self.hwnd, self.px.0, self.px.1)?;
        Ok(())
    }

    /// Frames shown so far and the screen refresh the latest one appeared on.
    #[cfg(debug_assertions)]
    pub fn shown(&self) -> Option<(u32, u32)> {
        let mut s = DXGI_FRAME_STATISTICS::default();
        unsafe { self.dev.swap.GetFrameStatistics(&mut s) }.ok()?;
        Some((s.PresentCount, s.PresentRefreshCount))
    }

    /// Waits until the screen is ready for another frame. Reading the mouse after this keeps it fresh.
    pub fn wait(&mut self) {
        if !self.waited && !self.lost {
            unsafe { WaitForSingleObjectEx(self.dev.ready.0, 100, false) };
            // Counted in refreshes, so slower motion stays even too.
            for _ in 1..self.every {
                let _ = unsafe { DwmFlush() };
            }
            self.waited = true;
        }
    }

    /// The whole pixels an area covers, under the current transform.
    pub fn pixels(&self, b: R) -> [i32; 4] {
        let m = self.stack.last().unwrap();
        let (x, y) = (b.x * m.M11 + m.M31, b.y * m.M22 + m.M32);
        let end = |v: f32, hi: u32| (v.ceil() as i32).clamp(0, hi as i32);
        [(x.floor() as i32).max(0), (y.floor() as i32).max(0), end(x + b.w * m.M11, self.px.0), end(y + b.h * m.M22, self.px.1)]
    }

    /// Starts a frame.
    pub fn begin(&mut self, how: Frame) -> Result<()> {
        self.wait();
        if self.lost {
            self.rebuild()?;
            self.lost = false;
        }
        self.shift = (0.0, 0.0);
        if let Some(d) = &mut self.dev.decor {
            if !matches!(how, Frame::Over(_)) {
                d.anew();
            }
        }
        unsafe {
            self.frame += 1;
            // Buffer 0 is always the one to draw on, so one link to it serves every frame.
            if self.dev.target.is_none() {
                let surf: IDXGISurface = self.dev.swap.GetBuffer(0)?;
                let props = D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                    ..Default::default()
                };
                self.dev.target = Some(self.dev.ctx.CreateBitmapFromDxgiSurface(&surf, Some(&props))?);
            }
            if let Some(b) = &self.dev.target {
                self.dev.ctx.SetTarget(b);
            }
            self.dev.ctx.BeginDraw();
            self.part = match how {
                Frame::Whole => {
                    self.dev.ctx.Clear(None);
                    None
                }
                Frame::Over(p) => Some(p),
                Frame::Part(p) => {
                    self.dev.ctx.SetTransform(&Matrix3x2::identity());
                    let b = D2D_RECT_F { left: p[0] as f32, top: p[1] as f32, right: p[2] as f32, bottom: p[3] as f32 };
                    self.dev.ctx.PushAxisAlignedClip(&b, D2D1_ANTIALIAS_MODE_ALIASED);
                    self.dev.ctx.Clear(None);
                    self.clipped = true;
                    Some(p)
                }
            };
        }
        self.stack = vec![Matrix3x2::scale(self.scale, self.scale)];
        self.apply();
        Ok(())
    }

    /// Ends the drawing, and puts the film under it if there is one.
    fn finish(&mut self) -> Result<()> {
        let drawn = unsafe {
            if std::mem::take(&mut self.clipped) {
                self.dev.ctx.PopAxisAlignedClip();
            }
            let drawn = self.dev.ctx.EndDraw(None, None);
            self.dev.ctx.SetTarget(None);
            drawn
        };
        if self.dev.decor.as_ref().is_some_and(|d| d.under) {
            self.underlay(self.film_now);
        }
        drawn
    }
    /// Finishes the frame. A lost graphics device is rebuilt for the next one.
    pub fn end(&mut self, vsync: bool) {
        self.lost |= self.finish().is_err();
        self.present(vsync);
    }
    fn present(&mut self, vsync: bool) {
        unsafe {
            // Naming the changed area lets Windows leave the rest of the screen alone too.
            let shown = match self.part {
                Some(p) if p[2] > p[0] && p[3] > p[1] => {
                    let mut b = RECT { left: p[0], top: p[1], right: p[2], bottom: p[3] };
                    self.dev.swap.Present1(vsync as u32, DXGI_PRESENT(0), &DXGI_PRESENT_PARAMETERS { DirtyRectsCount: 1, pDirtyRects: &mut b, ..Default::default() })
                }
                _ => self.dev.swap.Present(vsync as u32, DXGI_PRESENT(0)),
            };
            self.lost |= shown.is_err();
        }
        self.waited = false;
        let f = self.frame;
        if f % 128 == 0 {
            self.layouts.retain(|_, (_, used)| *used + 400 > f);
        }
        self.dev.bitmaps.retain(|_, (_, used)| *used + 900 > f);
        if self.dev.svgs.len() > 600 {
            self.dev.svgs.clear();
        }
    }

    /// Lets go of everything that can be made again: text, icons, pictures and the driver's spare buffers.
    pub fn trim(&mut self) {
        self.layouts = HashMap::new();
        self.dev.svgs = HashMap::new();
        self.dev.bitmaps = HashMap::new();
        self.dev.canvas = HashMap::new();
        self.dev.shaders = None;
        // What plays in the closed notch stays; anything else would be seen to go and come back.
        if self.dev.decor.as_ref().is_some_and(|d| d.idle()) {
            self.dev.decor = None;
        }
        if let Ok(d) = self.dev.d3d.cast::<IDXGIDevice3>() {
            unsafe {
                self.dev.d3d.GetImmediateContext().map(|c| c.ClearState()).ok();
                d.Trim();
            }
        }
    }

    /// Ends the frame and returns its pixels (used by `--snapshot`).
    pub fn end_and_read(&mut self) -> Result<(u32, u32, Vec<u8>)> {
        self.finish()?;
        unsafe {
            let tex: ID3D11Texture2D = self.dev.swap.GetBuffer(0)?;
            let mut d = D3D11_TEXTURE2D_DESC::default();
            tex.GetDesc(&mut d);
            d.Usage = D3D11_USAGE_STAGING;
            d.BindFlags = 0;
            d.MiscFlags = 0;
            d.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            let mut st = None;
            self.dev.d3d.CreateTexture2D(&d, None, Some(&mut st))?;
            let st = st.unwrap();
            let ic = self.dev.d3d.GetImmediateContext()?;
            ic.CopyResource(&st, &tex);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            ic.Map(&st, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            let mut out = Vec::with_capacity((d.Width * d.Height * 4) as usize);
            for y in 0..d.Height as usize {
                let p = (m.pData as *const u8).add(y * m.RowPitch as usize);
                out.extend_from_slice(std::slice::from_raw_parts(p, d.Width as usize * 4));
            }
            ic.Unmap(&st, 0);
            Ok((d.Width, d.Height, out))
        }
    }

    fn apply(&self) {
        unsafe { self.dev.ctx.SetTransform(self.stack.last().unwrap()) }
    }

    pub fn push(&mut self, m: Matrix3x2) {
        let top = *self.stack.last().unwrap();
        self.stack.push(m * top);
        self.apply();
    }
    pub fn offset(&mut self, x: f32, y: f32) {
        self.push(Matrix3x2::translation(x, y));
    }
    /// Rotation in degrees and zoom, both about a point.
    pub fn turn(&mut self, deg: f32, zoom: f32, cx: f32, cy: f32) {
        self.push(Matrix3x2::translation(-cx, -cy) * Matrix3x2::scale(zoom, zoom) * Matrix3x2::rotation(deg) * Matrix3x2::translation(cx, cy));
    }
    pub fn pop(&mut self) {
        self.stack.pop();
        self.apply();
    }

    /// Nothing drawn in `b` can touch the part being redrawn. Skipping it saves far more than clipping it.
    fn away(&self, b: R) -> bool {
        let Some(p) = self.part.filter(|_| self.clipped) else { return false };
        let m = self.stack.last().unwrap();
        if m.M12 != 0.0 || m.M21 != 0.0 {
            return false;
        }
        // Soft edges, line widths and overhanging letters reach a little past the box.
        let q = self.pixels(b.inset(-8.0));
        q[2] <= p[0] || q[0] >= p[2] || q[3] <= p[1] || q[1] >= p[3]
    }
    fn away_line(&self, pts: &[(f32, f32)]) -> bool {
        let f = pts.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |a, p| (a.0.min(p.0), a.1.min(p.1), a.2.max(p.0), a.3.max(p.1)));
        self.away(r(f.0, f.1, f.2 - f.0, f.3 - f.1))
    }

    fn tone(&self, c: Col) -> Col {
        if self.light { c.light() } else { c }
    }
    fn solid(&self, c: Col) -> &ID2D1SolidColorBrush {
        unsafe { self.dev.brush.SetColor(&self.tone(c).d2d()) }
        &self.dev.brush
    }

    pub fn rect(&self, b: R, rad: f32, c: Col) {
        if self.away(b) {
            return;
        }
        let rr = D2D1_ROUNDED_RECT { rect: b.d2d(), radiusX: rad, radiusY: rad };
        unsafe { self.dev.ctx.FillRoundedRectangle(&rr, self.solid(c)) }
    }
    pub fn stroke(&self, b: R, rad: f32, w: f32, c: Col) {
        if self.away(b) {
            return;
        }
        let rr = D2D1_ROUNDED_RECT { rect: b.d2d(), radiusX: rad, radiusY: rad };
        unsafe { self.dev.ctx.DrawRoundedRectangle(&rr, self.solid(c), w, None) }
    }
    pub fn dashed(&self, b: R, rad: f32, c: Col) {
        if self.away(b) {
            return;
        }
        let rr = D2D1_ROUNDED_RECT { rect: b.d2d(), radiusX: rad, radiusY: rad };
        unsafe { self.dev.ctx.DrawRoundedRectangle(&rr, self.solid(c), 1.8, &self.dash) }
    }
    pub fn circle(&self, cx: f32, cy: f32, rad: f32, c: Col) {
        self.rect(r(cx - rad, cy - rad, rad * 2.0, rad * 2.0), rad, c)
    }
    pub fn ring(&self, cx: f32, cy: f32, rad: f32, w: f32, c: Col) {
        self.stroke(r(cx - rad, cy - rad, rad * 2.0, rad * 2.0), rad, w, c)
    }

    fn poly(&self, pts: &[(f32, f32)], close: bool) -> Result<ID2D1PathGeometry1> {
        unsafe {
            let g = self.factory.CreatePathGeometry()?;
            let s = g.Open()?;
            let v = |p: &(f32, f32)| Vector2 { X: p.0, Y: p.1 };
            s.BeginFigure(v(&pts[0]), if close { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
            for p in &pts[1..] {
                s.AddLine(v(p));
            }
            s.EndFigure(if close { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
            s.Close()?;
            Ok(g)
        }
    }
    pub fn line(&self, pts: &[(f32, f32)], w: f32, c: Col) {
        if pts.len() < 2 || self.away_line(pts) {
            return;
        }
        if let Ok(g) = self.poly(pts, false) {
            unsafe { self.dev.ctx.DrawGeometry(&g, self.solid(c), w, &self.round) }
        }
    }
    pub fn fill_poly(&self, pts: &[(f32, f32)], c: Col) {
        if self.away_line(pts) {
            return;
        }
        if let Ok(g) = self.poly(pts, true) {
            unsafe { self.dev.ctx.FillGeometry(&g, self.solid(c), None) }
        }
    }

    fn gradient_brush(&self, from: (f32, f32), to: (f32, f32), stops: &[(f32, Col)]) -> Result<ID2D1LinearGradientBrush> {
        unsafe {
            let st: Vec<_> = stops.iter().map(|(p, c)| D2D1_GRADIENT_STOP { position: *p, color: self.tone(*c).d2d() }).collect();
            let rt: &ID2D1RenderTarget = &self.dev.ctx;
            let col = rt.CreateGradientStopCollection(&st, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
            let p = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: from.0, Y: from.1 }, endPoint: Vector2 { X: to.0, Y: to.1 } };
            rt.CreateLinearGradientBrush(&p, None, &col)
        }
    }
    pub fn gradient(&self, b: R, rad: f32, from: (f32, f32), to: (f32, f32), stops: &[(f32, Col)]) {
        if self.away(b) {
            return;
        }
        if let Ok(br) = self.gradient_brush(from, to, stops) {
            let rr = D2D1_ROUNDED_RECT { rect: b.d2d(), radiusX: rad, radiusY: rad };
            unsafe { self.dev.ctx.FillRoundedRectangle(&rr, &br) }
        }
    }
    /// A soft round glow.
    pub fn glow(&self, cx: f32, cy: f32, rad: f32, c: Col) {
        for i in 0..8 {
            let t = i as f32 / 8.0;
            self.circle(cx, cy, rad * (1.0 - t * 0.35), c.a(c.3 * 0.16));
        }
    }

    fn bitmap(&mut self, img: &Img) -> Option<ID2D1Bitmap1> {
        let f = self.frame;
        if let Some(e) = self.dev.bitmaps.get_mut(&img.id) {
            e.1 = f;
            return Some(e.0.clone());
        }
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        };
        let size = D2D_SIZE_U { width: img.w, height: img.h };
        let b = unsafe { self.dev.ctx.CreateBitmap(size, Some(img.px.as_ptr() as _), img.w * 4, &props).ok()? };
        self.dev.bitmaps.insert(img.id, (b.clone(), f));
        Some(b)
    }

    /// Draws a picture filling `b`, cropped to keep its shape.
    pub fn image(&mut self, img: &Img, b: R, rad: f32, alpha: f32) {
        let z = (b.w / img.w as f32).max(b.h / img.h as f32);
        self.image_at(img, b, rad, alpha, z, z);
    }
    /// Draws a picture stretched to `b` exactly.
    pub fn image_stretch(&mut self, img: &Img, b: R, rad: f32, alpha: f32) {
        self.image_at(img, b, rad, alpha, b.w / img.w as f32, b.h / img.h as f32);
    }
    /// Draws a picture whole, centred inside `b`.
    pub fn image_fit(&mut self, img: &Img, b: R, alpha: f32) {
        let z = (b.w / img.w as f32).min(b.h / img.h as f32);
        let (w, h) = (img.w as f32 * z, img.h as f32 * z);
        self.image_at(img, r(b.cx() - w / 2.0, b.cy() - h / 2.0, w, h), 0.0, alpha, z, z);
    }
    fn image_at(&mut self, img: &Img, b: R, rad: f32, alpha: f32, zx: f32, zy: f32) {
        if self.away(b) {
            return;
        }
        if let Some(bmp) = self.bitmap(img) {
            self.paint(&bmp, (img.w as f32, img.h as f32), b, rad, alpha, zx, zy);
        }
    }
    fn paint(&self, bmp: &ID2D1Bitmap1, (w, h): (f32, f32), b: R, rad: f32, alpha: f32, zx: f32, zy: f32) {
        unsafe {
            let how = if zx == 1.0 / self.scale { D2D1_INTERPOLATION_MODE_LINEAR } else { D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC };
            let bp = D2D1_BITMAP_BRUSH_PROPERTIES1 { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: how };
            let (ox, oy) = (b.cx() - w * zx / 2.0, b.cy() - h * zy / 2.0);
            let p = D2D1_BRUSH_PROPERTIES { opacity: alpha, transform: Matrix3x2::scale(zx, zy) * Matrix3x2::translation(ox, oy) };
            if let Ok(br) = self.dev.ctx.CreateBitmapBrush(bmp, Some(&bp), Some(&p)) {
                let rr = D2D1_ROUNDED_RECT { rect: b.d2d(), radiusX: rad, radiusY: rad };
                self.dev.ctx.FillRoundedRectangle(&rr, &br);
            }
        }
    }

    /// Draws a scene in `b`. `c` is the shader's constants; the size in it is filled in here.
    /// The picture is kept, and made again only when something in it has moved. 
    pub fn scene(&mut self, which: Scene, b: R, rad: f32, mut c: [f32; 12]) -> Shown {
        if self.away(b) {
            return Shown::Yes;
        }
        let px = ((b.w * self.scale).round().max(1.0) as u32, (b.h * self.scale).round().max(1.0) as u32);
        (c[0], c[1]) = (px.0 as f32, px.1 as f32);
        // Thirty pictures a second, however fast the rest moves.
        c[2] = if self.dev.soft { 5.2 } else { (c[2] * 30.0).floor() / 30.0 };
        c[3] = c[2] * 0.05;
        match self.scene_in(which, px, c) {
            Ok(true) => {}
            Ok(false) => return Shown::Soon,
            Err(_) => return Shown::No,
        }
        let k = &self.dev.canvas[&which];
        self.paint(&k.bmp, (px.0 as f32, px.1 as f32), b, rad, 1.0, b.w / px.0 as f32, b.h / px.1 as f32);
        Shown::Yes
    }
    fn scene_in(&mut self, which: Scene, px: (u32, u32), c: [f32; 12]) -> Result<bool> {
        unsafe {
            let d = &self.dev.d3d;
            if self.dev.shaders.is_none() {
                let (mut cover, mut consts) = (None, None);
                d.CreateVertexShader(include_bytes!("scenes/cover.cso"), None, Some(&mut cover))?;
                let desc = D3D11_BUFFER_DESC { ByteWidth: 48, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() };
                d.CreateBuffer(&desc, None, Some(&mut consts))?;
                let gone = windows::core::Error::from_thread;
                self.dev.shaders = Some(Shaders { ic: d.GetImmediateContext()?, cover: cover.ok_or_else(gone)?, ink: Default::default(), consts: consts.ok_or_else(gone)? });
            }
            if self.dev.canvas.get(&which).is_none_or(|k| k.px != px) {
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: px.0,
                    Height: px.1,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
                    ..Default::default()
                };
                let (mut tex, mut view) = (None, None);
                d.CreateTexture2D(&desc, None, Some(&mut tex))?;
                let tex = tex.ok_or_else(windows::core::Error::from_thread)?;
                d.CreateRenderTargetView(&tex, None, Some(&mut view))?;
                let props = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE }, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
                let bmp = self.dev.ctx.CreateBitmapFromDxgiSurface(&tex.cast::<IDXGISurface>()?, Some(&props))?;
                self.dev.canvas.insert(which, Canvas { px, view: view.ok_or_else(windows::core::Error::from_thread)?, bmp, drawn: [f32::NAN; 12] });
            }
            let (Some(s), Some(k)) = (&mut self.dev.shaders, self.dev.canvas.get_mut(&which)) else { return Ok(false) };
            if k.drawn == c {
                return Ok(true);
            }
            let slot = &mut s.ink[which as usize];
            match slot {
                Ink::None => {
                    let ((tx, rx), d) = (std::sync::mpsc::channel(), Maker(d.clone()));
                    std::thread::spawn(move || tx.send(make_ink(d, which)));
                    *slot = Ink::Making(rx);
                }
                Ink::Making(rx) => match rx.try_recv() {
                    Ok(Some(i)) => *slot = Ink::Made(i.0),
                    Err(std::sync::mpsc::TryRecvError::Empty) => {}
                    _ => *slot = Ink::Failed,
                },
                _ => {}
            }
            let ink = match slot {
                Ink::Made(i) => &*i,
                Ink::Failed => return Err(windows::core::Error::from_hresult(windows::Win32::Foundation::E_FAIL)),
                _ => return Ok(false),
            };
            k.drawn = c;
            s.ic.UpdateSubresource(&s.consts, 0, None, c.as_ptr() as _, 0, 0);
            s.ic.OMSetRenderTargets(Some(&[Some(k.view.clone())]), None);
            s.ic.OMSetBlendState(None, None, u32::MAX);
            s.ic.RSSetState(None);
            s.ic.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: px.0 as f32, Height: px.1 as f32, MinDepth: 0.0, MaxDepth: 1.0 }]));
            s.ic.IASetInputLayout(None);
            s.ic.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            s.ic.VSSetShader(&s.cover, None);
            s.ic.GSSetShader(None, None);
            s.ic.PSSetShader(ink, None);
            s.ic.PSSetConstantBuffers(0, Some(&[Some(s.consts.clone())]));
            s.ic.Draw(3, 0);
            // Direct2D may read the picture only once it is no longer the target.
            s.ic.OMSetRenderTargets(None, None);
        }
        Ok(true)
    }

    fn icon_doc(&mut self, body: &'static str, c: Col, w: f32, fill: bool) -> Option<ID2D1SvgDocument> {
        let q = [c.0, c.1, c.2, c.3].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
        let key = (body.as_ptr() as usize, q, if fill { u32::MAX } else { (w * 100.0) as u32 });
        if let Some(d) = self.dev.svgs.get(&key) {
            return Some(d.clone());
        }
        let rgb = format!("#{:02x}{:02x}{:02x}", q[0], q[1], q[2]);
        let op = q[3] as f32 / 255.0;
        let paint = if fill {
            format!(r#"fill="{rgb}" fill-opacity="{op}""#)
        } else {
            format!(r#"fill="none" stroke="{rgb}" stroke-opacity="{op}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round""#)
        };
        let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><g {paint}>{body}</g></svg>"#);
        unsafe {
            let s = SHCreateMemStream(Some(svg.as_bytes()))?;
            let d = self.dev.ctx.CreateSvgDocument(&s, D2D_SIZE_F { width: 24.0, height: 24.0 }).ok()?;
            self.dev.svgs.insert(key, d.clone());
            Some(d)
        }
    }
    fn put_icon(&mut self, body: &'static str, cx: f32, cy: f32, size: f32, c: Col, w: f32, fill: bool) {
        if self.away(r(cx - size / 2.0, cy - size / 2.0, size, size)) {
            return;
        }
        let c = self.tone(c);
        let Some(d) = self.icon_doc(body, c, w, fill) else { return };
        let z = size / 24.0;
        self.push(Matrix3x2::scale(z, z) * Matrix3x2::translation(cx - size / 2.0, cy - size / 2.0));
        unsafe { self.dev.ctx.DrawSvgDocument(&d) }
        self.pop();
    }
    pub fn icon(&mut self, body: &'static str, cx: f32, cy: f32, size: f32, c: Col) {
        if self.shade {
            // The same glow of darkness as round words: the sign itself, in strokes that get wider and fainter.
            let strokes: &[(f32, f32)] = if self.glide { &[(5.0, 0.26)] } else { &[(3.6, 0.20), (5.6, 0.15), (8.0, 0.10), (11.0, 0.06), (14.5, 0.04)] };
            for (w, a) in strokes {
                self.put_icon(body, cx, cy + 0.5, size, hex(0).a(a * c.3), *w, false);
            }
        }
        self.put_icon(body, cx, cy, size, c, 1.75, false)
    }
    pub fn icon_solid(&mut self, body: &'static str, cx: f32, cy: f32, size: f32, c: Col) {
        self.put_icon(body, cx, cy, size, c, 0.0, true)
    }

    /// Shaped text, remembered between frames because shaping is the costliest part of drawing it.
    fn layout(&mut self, s: &str, st: St, w: f32, h: f32, fit: Fit) -> Option<IDWriteTextLayout> {
        let mut k = std::hash::DefaultHasher::new();
        (s, st.0.to_bits(), st.1, st.2, w.to_bits(), h.to_bits(), fit as u8).hash(&mut k);
        let k = k.finish();
        if let Some(e) = self.layouts.get_mut(&k) {
            e.1 = self.frame;
            return Some(e.0.clone());
        }
        let key = ((st.0 * 10.0) as u32, st.1, st.2);
        let dw = &self.dw;
        let fmt = self.formats.entry(key).or_insert_with(|| unsafe {
            let fam = HSTRING::from(font(dw, st.2));
            dw.CreateTextFormat(&fam, None, DWRITE_FONT_WEIGHT(st.1), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, st.0, PCWSTR(windows::core::w!("en-us").0)).expect("text format")
        });
        let u: Vec<u16> = s.encode_utf16().collect();
        let l = unsafe {
            let l = self.dw.CreateTextLayout(&u, &*fmt, w.max(1.0), h.max(1.0)).ok()?;
            l.SetWordWrapping(if fit == Fit::Wrap { DWRITE_WORD_WRAPPING_EMERGENCY_BREAK } else { DWRITE_WORD_WRAPPING_NO_WRAP }).ok()?;
            if fit != Fit::Wrap {
                l.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER).ok()?;
            }
            l.SetTextAlignment(match fit {
                Fit::C => DWRITE_TEXT_ALIGNMENT_CENTER,
                Fit::R => DWRITE_TEXT_ALIGNMENT_TRAILING,
                _ => DWRITE_TEXT_ALIGNMENT_LEADING,
            })
            .ok()?;
            if fit != Fit::Plain {
                let by = if fit == Fit::Wrap { DWRITE_TRIMMING_GRANULARITY_WORD } else { DWRITE_TRIMMING_GRANULARITY_CHARACTER };
                let sign = self.dw.CreateEllipsisTrimmingSign(&l).ok()?;
                l.SetTrimming(&DWRITE_TRIMMING { granularity: by, ..Default::default() }, &sign).ok()?;
            }
            l
        };
        self.layouts.insert(k, (l.clone(), self.frame));
        Some(l)
    }
    fn put_text(&self, l: &IDWriteTextLayout, x: f32, y: f32, br: &ID2D1Brush, o: D2D1_DRAW_TEXT_OPTIONS) {
        let o = if self.glide { o | D2D1_DRAW_TEXT_OPTIONS_NO_SNAP } else { o };
        unsafe { self.dev.rt().DrawTextLayout(Vector2 { X: x, Y: y }, l, br, o) }
    }
    pub fn measure(&mut self, s: &str, st: St) -> f32 {
        let Some(l) = self.layout(s, st, 4000.0, 100.0, Fit::Plain) else { return 0.0 };
        let mut m = DWRITE_TEXT_METRICS::default();
        unsafe { l.GetMetrics(&mut m).ok() };
        m.widthIncludingTrailingWhitespace
    }
    /// One line, centred vertically in `b`, shortened with an ellipsis when too long.
    pub fn text(&mut self, s: &str, b: R, st: St, c: Col, al: Al) {
        if self.away(b) {
            return;
        }
        let fit = match al {
            Al::L => Fit::L,
            Al::C => Fit::C,
            Al::R => Fit::R,
        };
        let Some(l) = self.layout(s, st, b.w, b.h, fit) else { return };
        if self.shade {
            // A soft glow of darkness, made of many faint copies around it. At rest it is drawn once and then kept.
            let rings: &[(f32, usize, f32)] = if self.glide { &[(1.8, 6, 0.16)] } else { &[(1.5, 8, 0.13), (3.2, 12, 0.07), (5.4, 14, 0.035)] };
            for (far, n, a) in rings {
                for i in 0..*n {
                    let (y, x) = (i as f32 / *n as f32 * std::f32::consts::TAU).sin_cos();
                    self.put_text(&l, b.x + x * far, b.y + y * far + 0.6, self.solid(hex(0).a(a * c.3)), D2D1_DRAW_TEXT_OPTIONS_NO_SNAP);
                }
            }
        }
        self.put_text(&l, b.x, b.y, self.solid(c), D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
    }
    /// One line that melts away at the right edge when too long.
    pub fn text_fade(&mut self, s: &str, b: R, st: St, c: Col) {
        if self.away(b) {
            return;
        }
        if self.measure(s, st) <= b.w {
            return self.text(s, b, st, c, Al::L);
        }
        let Some(l) = self.layout(s, st, b.w, b.h, Fit::Plain) else { return };
        if let Ok(br) = self.gradient_brush((b.x + b.w * 0.8, 0.0), (b.x + b.w, 0.0), &[(0.0, c), (1.0, c.a(0.0))]) {
            self.put_text(&l, b.x, b.y, &br, D2D1_DRAW_TEXT_OPTIONS_CLIP);
        }
    }
    /// A line longer than `b`, moved `off` to the left. It melts away at whichever edge cuts it.
    pub fn text_slid(&mut self, s: &str, b: R, st: St, c: Col, off: f32) {
        if self.away(b) {
            return;
        }
        let w = self.measure(s, st);
        let Some(l) = self.layout(s, st, w + 4.0, b.h, Fit::Plain) else { return };
        let soft = |left: f32| (left / 40.0).clamp(0.0, 1.0);
        let (a, z) = (1.0 - soft(off), 1.0 - soft(w - b.w - off));
        let e = 34.0 / b.w;
        if let Ok(br) = self.gradient_brush((b.x, 0.0), (b.x + b.w, 0.0), &[(0.0, c.a(c.3 * a)), (e, c), (1.0 - e, c), (1.0, c.a(c.3 * z))]) {
            self.clip(b);
            let was = std::mem::replace(&mut self.glide, true);
            self.put_text(&l, b.x - off, b.y, &br, D2D1_DRAW_TEXT_OPTIONS_NONE);
            self.glide = was;
            self.unclip();
        }
    }
    /// Wrapped text from the top of `b`, cut off with an ellipsis.
    pub fn para(&mut self, s: &str, b: R, st: St, c: Col) {
        if self.away(b) {
            return;
        }
        let Some(l) = self.layout(s, st, b.w, b.h, Fit::Wrap) else { return };
        self.put_text(&l, b.x, b.y, self.solid(c), D2D1_DRAW_TEXT_OPTIONS_CLIP);
    }

    /// Outline of the island. `flare` is the outward curve where a notch meets the screen edge;
    /// without one the upper corners are rounded by `top`.
    pub fn island(&self, b: R, rad: f32, flare: f32, top: f32) -> Result<ID2D1PathGeometry1> {
        unsafe {
            let g = self.factory.CreatePathGeometry()?;
            let s = g.Open()?;
            let v = |x: f32, y: f32| Vector2 { X: x, Y: y };
            let bz = |a: Vector2, b: Vector2, c: Vector2| D2D1_BEZIER_SEGMENT { point1: a, point2: b, point3: c };
            let (l, t, rt, bt) = (b.x, b.y, b.x + b.w, b.y + b.h);
            let rad = rad.min(b.w / 2.0).min(if flare > 0.0 { b.h - flare } else { b.h / 2.0 }).max(0.0);
            // Control points slightly past a circle give the soft, continuous corner.
            let k = rad * 0.36;
            let top = top.min(rad);
            let kt = top * 0.36;
            if flare > 0.0 {
                let e = flare * 0.4;
                s.BeginFigure(v(l - flare, t), D2D1_FIGURE_BEGIN_FILLED);
                s.AddBezier(&bz(v(l - e, t), v(l, t + e), v(l, t + flare)));
                s.AddLine(v(l, bt - rad));
            } else {
                s.BeginFigure(v(l + top, t), D2D1_FIGURE_BEGIN_FILLED);
                s.AddBezier(&bz(v(l + kt, t), v(l, t + kt), v(l, t + top)));
                s.AddLine(v(l, bt - rad));
            }
            s.AddBezier(&bz(v(l, bt - k), v(l + k, bt), v(l + rad, bt)));
            s.AddLine(v(rt - rad, bt));
            s.AddBezier(&bz(v(rt - k, bt), v(rt, bt - k), v(rt, bt - rad)));
            if flare > 0.0 {
                let e = flare * 0.4;
                s.AddLine(v(rt, t + flare));
                s.AddBezier(&bz(v(rt, t + e), v(rt + e, t), v(rt + flare, t)));
            } else {
                s.AddLine(v(rt, t + top));
                s.AddBezier(&bz(v(rt, t + kt), v(rt - kt, t), v(rt - top, t)));
            }
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
            s.Close()?;
            Ok(g)
        }
    }
    pub fn fill_geo(&self, g: &ID2D1PathGeometry1, c: Col) {
        unsafe { self.dev.ctx.FillGeometry(g, self.solid(c), None) }
    }
    pub fn stroke_geo(&self, g: &ID2D1PathGeometry1, w: f32, c: Col) {
        unsafe { self.dev.ctx.DrawGeometry(g, self.solid(c), w, None) }
    }

    /// Everything until `unlayer` is clipped to the shape and faded by `alpha`.
    pub fn layer(&self, g: Option<&ID2D1PathGeometry1>, b: R, alpha: f32) {
        let geo: Option<ID2D1Geometry> = g.and_then(|g| g.cast().ok());
        let mut p = D2D1_LAYER_PARAMETERS1 {
            contentBounds: b.d2d(),
            geometricMask: ManuallyDrop::new(geo),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity: alpha,
            opacityBrush: ManuallyDrop::new(None),
            layerOptions: D2D1_LAYER_OPTIONS1_NONE,
        };
        unsafe {
            self.dev.ctx.PushLayer(&p, None);
            ManuallyDrop::drop(&mut p.geometricMask);
        }
    }
    pub fn unlayer(&self) {
        unsafe { self.dev.ctx.PopLayer() }
    }
    pub fn clip(&self, b: R) {
        unsafe { self.dev.ctx.PushAxisAlignedClip(&b.d2d(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE) }
    }
    pub fn unclip(&self) {
        unsafe { self.dev.ctx.PopAxisAlignedClip() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hues() {
        let near = |a: Col, b: Col| [(a.0, b.0), (a.1, b.1), (a.2, b.2)].iter().all(|(a, b)| (a - b).abs() < 0.01);
        assert!(near(hsv(0.0, 1.0, 1.0), hex(0xFF0000)) && near(hsv(1.0 / 3.0, 1.0, 1.0), hex(0x00FF00)));
        assert!(near(hsv(2.0 / 3.0, 1.0, 1.0), hex(0x0000FF)) && near(hsv(0.3, 0.0, 0.5), Col(0.5, 0.5, 0.5, 1.0)));
    }

    fn time(g: &mut Gfx, which: Scene, kind: f32, t: f32) -> f32 {
        let at = std::time::Instant::now();
        g.scene_in(which, (421, 168), [421.0, 168.0, t, t * 0.05, 0.5, 0.3, kind, 1.0, -0.3, 0.3, -0.3, -0.4]).unwrap();
        unsafe {
            let k = &g.dev.canvas[&which];
            let tex: ID3D11Texture2D = k.view.GetResource().unwrap().cast().unwrap();
            let mut d = D3D11_TEXTURE2D_DESC::default();
            tex.GetDesc(&mut d);
            (d.Usage, d.BindFlags, d.CPUAccessFlags) = (D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32);
            let mut st = None;
            g.dev.d3d.CreateTexture2D(&d, None, Some(&mut st)).unwrap();
            let (st, ic) = (st.unwrap(), g.dev.d3d.GetImmediateContext().unwrap());
            ic.CopyResource(&st, &tex);
            // Waits until the picture is finished.
            ic.Map(&st, 0, D3D11_MAP_READ, 0, Some(&mut D3D11_MAPPED_SUBRESOURCE::default())).unwrap();
            ic.Unmap(&st, 0);
        }
        at.elapsed().as_secs_f32() * 1000.0
    }

    /// How long each scene takes the graphics chip at first, and then per picture, at the size of a card.
    #[test]
    #[ignore]
    fn live_scenes_are_quick() {
        let mut g = Gfx::new(None, 64, 64, 1.0).unwrap();
        for (which, kinds) in [(Scene::Lake, &[0.0][..]), (Scene::Mild, &[0.0, 1.0, 2.0]), (Scene::Hot, &[7.0]), (Scene::Wet, &[4.0, 6.0]), (Scene::Chill, &[3.0, 5.0])] {
            for kind in kinds {
                let at = std::time::Instant::now();
                while !g.scene_in(which, (421, 168), [0.0; 12]).unwrap() {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                let made = at.elapsed().as_millis();
                let mut draw = |t: f32| time(&mut g, which, *kind, t);
                let first = draw(1.0);
                let each = (0..40).map(|i| draw(2.0 + i as f32 / 30.0)).sum::<f32>() / 40.0;
                println!("scene {} kind {kind}: made in {made} ms, first {first:.0} ms, then {each:.2} ms", which as usize);
                assert!(each < 16.0, "slower than the thirty a second it is drawn at");
            }
        }
    }
}
