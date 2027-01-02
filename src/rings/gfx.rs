//! The ring's own Direct3D device. It exists only while there is something to switch. Direct2D writes the caption, a
//! tiny textured mesh pipeline draws the ring.
use super::capture::Img;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::{Common::*, *};
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::{Common::*, *};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex {
    pub pos: [f32; 4],
    pub uv: [f32; 2],
    pub look: [f32; 4],
    pub light: f32,
}
// look = alpha, corner radius, picture width, picture height (pixels)

pub type Batch = (ID3D11ShaderResourceView, Vec<Vertex>);

/// Draw: Direct2D. Solid: the full-screen ring. That it is solid matters: Windows
/// blends a see-through surface with everything behind it, which cost two thirds of the frame rate.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Draw,
    Solid,
}

pub struct Surface {
    pub hwnd: HWND,
    pub w: i32,
    pub h: i32,
    swap: IDXGISwapChain1,
    _target: IDCompositionTarget,
    visual: IDCompositionVisual,
    bmp: Option<ID2D1Bitmap1>,
    rtv: Option<ID3D11RenderTargetView>,
    /// What is in front of what, for each pixel.
    near: Option<ID3D11DepthStencilView>,
}

pub struct Gfx {
    brush: ID2D1SolidColorBrush,
    d3d: ID3D11Device,
    ctx: ID3D11DeviceContext,
    dxgi: IDXGIDevice,
    factory: IDXGIFactory2,
    pub dc: ID2D1DeviceContext,
    dcomp: IDCompositionDevice,
    dw: IDWriteFactory,
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    layout: ID3D11InputLayout,
    vb: ID3D11Buffer,
    samp: ID3D11SamplerState,
    blend: ID3D11BlendState,
    rast: ID3D11RasterizerState,
    /// Draws only what is nearer, and remembers it or not.
    solid: ID3D11DepthStencilState,
    over: ID3D11DepthStencilState,
}

const MAX_VERTS: usize = 4096;

/// Compiled from `ring.hlsl` by `tools\scenes.ps1`.
const VS: &[u8] = include_bytes!("vs.cso");
const PS: &[u8] = include_bytes!("ps.cso");

/// The part of a picture within its round corners and soft edges, or nothing if it is see-through.
fn inside(v: &[Vertex]) -> Option<Vec<Vertex>> {
    let [a, b, c, _, _, d] = v else { return None };
    let [alpha, round, w, h] = a.look;
    if alpha < 0.997 {
        return None;
    }
    if round <= 0.0 {
        return Some(v.to_vec());
    }
    let (x, y) = (((round + 2.0) / w).min(0.5), ((round + 2.0) / h).min(0.5));
    let mix = |p: &Vertex, q: &Vertex, t: f32| Vertex {
        pos: std::array::from_fn(|i| p.pos[i] + (q.pos[i] - p.pos[i]) * t),
        uv: std::array::from_fn(|i| p.uv[i] + (q.uv[i] - p.uv[i]) * t),
        ..*p
    };
    let at = |x: f32, y: f32| mix(&mix(a, b, x), &mix(d, c, x), y);
    let (p, q, r, s) = (at(x, y), at(1.0 - x, y), at(1.0 - x, 1.0 - y), at(x, 1.0 - y));
    Some(vec![p, q, r, p, r, s])
}

pub fn color(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r, g, b, a }
}
pub fn rect(l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: l, top: t, right: r, bottom: b }
}

impl Gfx {
    pub fn new() -> Result<Gfx> {
        unsafe {
            let (mut dev, mut ctx) = (None, None);
            for kind in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
                if D3D11CreateDevice(None, kind, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).is_ok() {
                    break;
                }
            }
            let d3d: ID3D11Device = dev.ok_or(Error::from(E_FAIL))?;
            let ctx = ctx.unwrap();
            let dxgi: IDXGIDevice = d3d.cast()?;
            if let Ok(d1) = d3d.cast::<IDXGIDevice1>() {
                let _ = d1.SetMaximumFrameLatency(1);
            }
            let factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
            let d2f: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dc = d2f.CreateDevice(&dxgi)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = dc.CreateSolidColorBrush(&color(0.0, 0.0, 0.0, 0.0), None)?;
            let dcomp: IDCompositionDevice = DCompositionCreateDevice(&dxgi)?;
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let (mut vs, mut ps, mut layout, mut vb, mut samp, mut blend, mut rast) = (None, None, None, None, None, None, None);
            d3d.CreateVertexShader(VS, None, Some(&mut vs))?;
            d3d.CreatePixelShader(PS, None, Some(&mut ps))?;
            let el = |n: PCSTR, f, o| D3D11_INPUT_ELEMENT_DESC { SemanticName: n, Format: f, AlignedByteOffset: o, InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA, ..Default::default() };
            d3d.CreateInputLayout(
                &[
                    el(s!("POS"), DXGI_FORMAT_R32G32B32A32_FLOAT, 0),
                    el(s!("UV"), DXGI_FORMAT_R32G32_FLOAT, 16),
                    el(s!("LOOK"), DXGI_FORMAT_R32G32B32A32_FLOAT, 24),
                    el(s!("LIGHT"), DXGI_FORMAT_R32_FLOAT, 40),
                ],
                VS,
                Some(&mut layout),
            )?;
            d3d.CreateBuffer(
                &D3D11_BUFFER_DESC {
                    ByteWidth: (MAX_VERTS * size_of::<Vertex>()) as u32,
                    Usage: D3D11_USAGE_DYNAMIC,
                    BindFlags: D3D11_BIND_VERTEX_BUFFER.0 as u32,
                    CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                    ..Default::default()
                },
                None,
                Some(&mut vb),
            )?;
            d3d.CreateSamplerState(
                &D3D11_SAMPLER_DESC {
                    Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                    AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                    AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                    AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                    MaxLOD: f32::MAX,
                    ComparisonFunc: D3D11_COMPARISON_NEVER,
                    ..Default::default()
                },
                Some(&mut samp),
            )?;
            let mut bd = D3D11_BLEND_DESC::default();
            bd.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: 15,
            };
            d3d.CreateBlendState(&bd, Some(&mut blend))?;
            d3d.CreateRasterizerState(&D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, ..Default::default() }, Some(&mut rast))?;
            let (mut solid, mut over) = (None, None);
            let look = |write| D3D11_DEPTH_STENCIL_DESC { DepthEnable: true.into(), DepthWriteMask: write, DepthFunc: D3D11_COMPARISON_LESS, ..Default::default() };
            d3d.CreateDepthStencilState(&look(D3D11_DEPTH_WRITE_MASK_ALL), Some(&mut solid))?;
            d3d.CreateDepthStencilState(&look(D3D11_DEPTH_WRITE_MASK_ZERO), Some(&mut over))?;
            Ok(Gfx {
                brush,
                d3d,
                ctx,
                dxgi,
                factory,
                dc,
                dcomp,
                dw,
                vs: vs.unwrap(),
                ps: ps.unwrap(),
                layout: layout.unwrap(),
                vb: vb.unwrap(),
                samp: samp.unwrap(),
                blend: blend.unwrap(),
                rast: rast.unwrap(),
                solid: solid.unwrap(),
                over: over.unwrap(),
            })
        }
    }

    pub fn surface(&self, hwnd: HWND, w: i32, h: i32, kind: Kind) -> Result<Surface> {
        unsafe {
            let _ = &self.dxgi;
            let swap = self.factory.CreateSwapChainForComposition(
                &self.d3d,
                &DXGI_SWAP_CHAIN_DESC1 {
                    Width: w as u32,
                    Height: h as u32,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: 2,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                    AlphaMode: if kind == Kind::Solid { DXGI_ALPHA_MODE_IGNORE } else { DXGI_ALPHA_MODE_PREMULTIPLIED },
                    Scaling: DXGI_SCALING_STRETCH,
                    ..Default::default()
                },
                None,
            )?;
            let target = self.dcomp.CreateTargetForHwnd(hwnd, true)?;
            let visual = self.dcomp.CreateVisual()?;
            visual.SetContent(&swap)?;
            target.SetRoot(&visual)?;
            self.dcomp.Commit()?;
            let back: ID3D11Texture2D = swap.GetBuffer(0)?;
            let bmp = if kind == Kind::Draw {
                Some(self.dc.CreateBitmapFromDxgiSurface(
                    &back.cast::<IDXGISurface>()?,
                    Some(&D2D1_BITMAP_PROPERTIES1 {
                        pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                        dpiX: 96.0,
                        dpiY: 96.0,
                        bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                        ..Default::default()
                    }),
                )?)
            } else {
                None
            };
            let mut rtv = None;
            if kind != Kind::Draw {
                self.d3d.CreateRenderTargetView(&back, None, Some(&mut rtv))?;
            }
            let mut near = None;
            if kind == Kind::Solid {
                let mut t = None;
                let d = D3D11_TEXTURE2D_DESC { Width: w as u32, Height: h as u32, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_D16_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_DEPTH_STENCIL.0 as u32, ..Default::default() };
                self.d3d.CreateTexture2D(&d, None, Some(&mut t))?;
                self.d3d.CreateDepthStencilView(&t.unwrap(), None, Some(&mut near))?;
            }
            Ok(Surface { hwnd, w, h, swap, _target: target, visual, bmp, rtv, near })
        }
    }

    fn motion(&self, a: f32, b: f32, d: f32, out: bool) -> Result<IDCompositionAnimation> {
        unsafe {
            let m = self.dcomp.CreateAnimation()?;
            for (t, c) in super::geom::pieces(a, b, d, out) {
                m.AddCubic(t, c[0], c[1], c[2], c[3])?;
            }
            m.End(d as f64, b)?;
            Ok(m)
        }
    }
    /// Fade the whole picture. Windows' compositor plays it, so it stays smooth whatever this thread is doing.
    pub fn fade(&self, s: &Surface, a: f32, b: f32, d: f32) -> Result<()> {
        unsafe {
            let e = self.dcomp.CreateEffectGroup()?;
            e.SetOpacity(&self.motion(a, b, d, false)?)?;
            s.visual.SetEffect(&e)?;
            self.dcomp.Commit()
        }
    }

    /// Gives back what the driver keeps for next time. What was let go of is only really gone once the graphics chip no
    /// longer has it in hand.
    pub fn rest(&self) {
        unsafe {
            self.dc.SetTarget(None);
            if let Ok(d) = self.dc.GetDevice() {
                d.ClearResources(0);
            }
            let _ = self.dcomp.Commit();
            self.ctx.ClearState();
            self.ctx.Flush();
            if let Ok(d) = self.d3d.cast::<IDXGIDevice3>() {
                d.Trim();
            }
        }
    }

    /// Clear, draw with Direct2D, show.
    pub fn draw(&self, s: &Surface, wait: bool, f: impl FnOnce(&Gfx)) -> Result<()> {
        unsafe {
            let Some(b) = &s.bmp else { return Ok(()) };
            self.dc.SetTarget(b);
            self.dc.BeginDraw();
            self.dc.Clear(None);
            f(self);
            let r = self.dc.EndDraw(None, None);
            self.dc.SetTarget(None);
            r?;
            s.swap.Present(wait as u32, DXGI_PRESENT(0)).ok()
        }
    }

    /// Clear to transparent, draw textured triangles, show. Edges are smoothed in the shader, which
    /// costs far less than a multisampled buffer at full screen size.
    pub fn draw_mesh(&self, s: &Surface, wait: bool, batches: &[Batch]) -> Result<()> {
        unsafe {
            let rtv = s.rtv.as_ref().unwrap();
            let c = &self.ctx;
            let near = s.near.as_ref().unwrap();
            c.ClearRenderTargetView(rtv, &[0.0; 4]);
            c.ClearDepthStencilView(near, D3D11_CLEAR_DEPTH.0, 1.0, 0);
            c.OMSetRenderTargets(Some(&[Some(rtv.clone())]), near);
            c.OMSetBlendState(&self.blend, None, u32::MAX);
            c.RSSetState(&self.rast);
            c.IASetInputLayout(&self.layout);
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.IASetVertexBuffers(0, 1, Some(&Some(self.vb.clone())), Some(&(size_of::<Vertex>() as u32)), Some(&0));
            c.VSSetShader(&self.vs, None);
            c.PSSetShader(&self.ps, None);
            c.PSSetSamplers(0, Some(&[Some(self.samp.clone())]));
            let put = |i: usize, v: &[Vertex]| -> Result<()> {
                let n = v.len().min(MAX_VERTS);
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                c.Map(&self.vb, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut m))?;
                std::ptr::copy_nonoverlapping(v.as_ptr(), m.pData as *mut Vertex, n);
                c.Unmap(&self.vb, 0);
                // Each picture lies at one depth of its own, the later the nearer.
                let z = 1.0 - (i + 1) as f32 / (batches.len() + 2) as f32;
                c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: s.w as f32, Height: s.h as f32, MinDepth: z, MaxDepth: z, ..Default::default() }]));
                c.PSSetShaderResources(0, Some(&[Some(batches[i].0.clone())]));
                c.Draw(n as u32, 0);
                Ok(())
            };
            // First what nothing shines through, nearest first: then what is hidden costs nothing. At the start every
            // window is as large as the screen, and drawing them all over each other took twice the time there is.
            c.OMSetDepthStencilState(&self.solid, 0);
            for i in (0..batches.len()).rev() {
                if let Some(v) = inside(&batches[i].1) {
                    put(i, &v)?;
                }
            }
            // Then the soft edges and the glass, from the back.
            c.OMSetDepthStencilState(&self.over, 0);
            for (i, b) in batches.iter().enumerate() {
                if b.1.first().is_some_and(|v| v.look[0] > 0.003) {
                    put(i, &b.1)?;
                }
            }
            c.OMSetRenderTargets(None, None);
            s.swap.Present(wait as u32, DXGI_PRESENT(0)).ok()
        }
    }

    pub fn texture(&self, i: &Img) -> Result<ID3D11ShaderResourceView> {
        unsafe {
            let (mut t, mut v) = (None, None);
            self.d3d.CreateTexture2D(
                &D3D11_TEXTURE2D_DESC {
                    Width: i.w as u32,
                    Height: i.h as u32,
                    MipLevels: 0,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32,
                    MiscFlags: D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32,
                    ..Default::default()
                },
                None,
                Some(&mut t),
            )?;
            let t = t.unwrap();
            self.d3d.CreateShaderResourceView(&t, None, Some(&mut v))?;
            let v = v.unwrap();
            self.ctx.UpdateSubresource(&t, 0, None, i.px.as_ptr() as _, i.w as u32 * 4, 0);
            self.ctx.GenerateMips(&v);
            Ok(v)
        }
    }

    pub fn bitmap(&self, i: &Img) -> Result<ID2D1Bitmap1> {
        unsafe {
            self.dc.CreateBitmap(
                D2D_SIZE_U { width: i.w as u32, height: i.h as u32 },
                Some(i.px.as_ptr() as _),
                i.w as u32 * 4,
                &D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    ..Default::default()
                },
            )
        }
    }

    pub fn font(&self, family: PCWSTR, size: f32, bold: bool) -> Result<IDWriteTextFormat> {
        unsafe {
            let f = self.dw.CreateTextFormat(
                family,
                None,
                if bold { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL },
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("en-us"),
            )?;
            f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
            f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            Ok(f)
        }
    }

    pub fn text_width(&self, t: &str, f: &IDWriteTextFormat) -> f32 {
        unsafe {
            let u: Vec<u16> = t.encode_utf16().collect();
            let mut m = DWRITE_TEXT_METRICS::default();
            if let Ok(l) = self.dw.CreateTextLayout(&u, f, 4000.0, 100.0) {
                let _ = l.GetMetrics(&mut m);
            }
            m.widthIncludingTrailingWhitespace
        }
    }

    pub fn text(&self, t: &str, f: &IDWriteTextFormat, r: D2D_RECT_F, c: D2D1_COLOR_F) {
        unsafe {
            let u: Vec<u16> = t.encode_utf16().collect();
            self.brush.SetColor(&c);
            self.dc.DrawText(&u, f, &r, &self.brush, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL);
        }
    }

    pub fn round_rect(&self, r: D2D_RECT_F, rad: f32, fill: D2D1_COLOR_F, edge: Option<D2D1_COLOR_F>) {
        unsafe {
            let rr = D2D1_ROUNDED_RECT { rect: r, radiusX: rad, radiusY: rad };
            self.brush.SetColor(&fill);
            self.dc.FillRoundedRectangle(&rr, &self.brush);
            if let Some(e) = edge {
                self.brush.SetColor(&e);
                let i = D2D1_ROUNDED_RECT { rect: rect(r.left + 0.5, r.top + 0.5, r.right - 0.5, r.bottom - 0.5), ..rr };
                self.dc.DrawRoundedRectangle(&i, &self.brush, 1.0, None);
            }
        }
    }

    pub fn image(&self, b: &ID2D1Bitmap1, r: D2D_RECT_F, alpha: f32) {
        unsafe {
            self.dc.DrawBitmap(b, Some(&r), alpha, D2D1_INTERPOLATION_MODE_MULTI_SAMPLE_LINEAR, None, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad(alpha: f32, round: f32) -> Vec<Vertex> {
        let v = |x: f32, y: f32| Vertex { pos: [x * 2.0 - 1.0, 1.0 - y * 2.0, 0.5, 1.0], uv: [x, y], look: [alpha, round, 100.0, 50.0], light: 1.0 };
        vec![v(0.0, 0.0), v(1.0, 0.0), v(1.0, 1.0), v(0.0, 0.0), v(1.0, 1.0), v(0.0, 1.0)]
    }
    #[test]
    fn only_what_hides_everything_is_drawn_first() {
        assert!(inside(&quad(0.94, 8.0)).is_none());
        assert_eq!(inside(&quad(1.0, 0.0)).unwrap()[2].uv, [1.0, 1.0]);
        // 8 for the corner and 2 for the soft edge, of 100 by 50.
        let v = inside(&quad(1.0, 8.0)).unwrap();
        for (got, want) in [(v[0].uv, [0.1, 0.2]), (v[2].uv, [0.9, 0.8]), (v[5].uv, [0.1, 0.8])] {
            assert!((got[0] - want[0]).abs() < 1e-5 && (got[1] - want[1]).abs() < 1e-5, "{got:?}");
        }
        assert!((v[0].pos[0] + 0.8).abs() < 1e-5);
    }
}
