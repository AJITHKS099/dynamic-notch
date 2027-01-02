//! Plays the films (`films`) in the closed notch: on a small strip in its middle, or all over it.

use super::*;
use crate::films::{math::V3, Film, Stage, FILMS, KEPT};
use crate::world::Scene as Decoration;
use std::io::Read;
use std::sync::{atomic::AtomicUsize, mpsc};
use std::time::{Duration, Instant};
use windows::Win32::System::Threading::{GetCurrentThread, SetThreadInformation, ThreadPowerThrottling, THREAD_POWER_THROTTLING_CURRENT_VERSION, THREAD_POWER_THROTTLING_EXECUTION_SPEED, THREAD_POWER_THROTTLING_STATE};

/// The film of a decoration. They bear the same name.
pub fn film(s: Decoration) -> Option<&'static Film> {
    let n = format!("{s:?}");
    FILMS.iter().find(|f| f.name.eq_ignore_ascii_case(&n))
}

/// What the shader around every film is told (`C` in `films/common.hlsli`).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Told {
    size: [f32; 2],
    t: f32,
    mode: f32,
    /// Where the middle of the story is, and where the picture begins on what it is drawn on.
    mid: [f32; 2],
    at: [f32; 2],
    /// Where words and signs are: left, top, right, bottom.
    quiet: [[f32; 4]; 4],
    /// The colour of the notch itself, when the picture lies straight on it.
    ground: [f32; 4],
    fade: f32,
    rest: [f32; 3],
}
const STRIP: f32 = 0.0;
const FRAMED: f32 = 1.0;
const WHOLE: f32 = 2.0;
/// The whole notch with its words and its outline, straight onto the screen.
const ALL: f32 = 3.0;
const FAR: [f32; 4] = [-9999.0; 4];
impl Told {
    fn new(px: (u32, u32), mode: f32) -> Told {
        let size = [px.0 as f32, px.1 as f32];
        Told { size, t: 0.0, mode, mid: [size[0] / 2.0, size[1] / 2.0], at: [0.0; 2], quiet: [FAR; 4], ground: [0.0; 4], fade: 1.0, rest: [0.0; 3] }
    }
    /// The same picture, apart from the moment.
    fn like(&self, o: &Told) -> bool {
        Told { t: 0.0, ..*self } == Told { t: 0.0, ..*o }
    }
}

/// What a film hands over for one picture.
type Kept = [[f32; 4]; KEPT];
/// Where it is then. A film with several shaders has one for each place, and says which in its second number.
fn place(k: &Kept, inks: usize) -> usize {
    if inks > 1 { k[0][1] as usize } else { 0 }
}
/// The shaders of a film, one after the other. Each tells in its header how long it is.
fn unpack(f: &Film) -> Option<Vec<Vec<u8>>> {
    let (mut all, mut inks) = (vec![], vec![]);
    flate2::read::DeflateDecoder::new(f.pack).read_to_end(&mut all).ok()?;
    while !all.is_empty() {
        let n = u32::from_le_bytes(all.get(24..28)?.try_into().ok()?) as usize;
        if !all.starts_with(b"DXBC") || n < 32 || n > all.len() {
            return None;
        }
        let rest = all.split_off(n);
        inks.push(std::mem::replace(&mut all, rest));
    }
    Some(inks)
}
/// The places of a film in the order in which they come, beginning at second `from`: which, after how many seconds, and a
/// few moments there.
fn places(f: &Film, inks: usize, from: f32) -> Vec<(usize, f32, Vec<f32>)> {
    let mut all: Vec<(usize, f32, Vec<f32>)> = vec![];
    let mut k = [[0.0; 4]; KEPT];
    let round = f.round.min(300.0);
    for i in 0..(round * 2.0) as usize {
        let (after, t) = (i as f32 * 0.5, (from + i as f32 * 0.5) % f.round);
        (f.cast)(&mut Stage { t, half: 1.0, flag: Default::default(), k: &mut k });
        let at = place(&k, inks);
        match all.iter_mut().find(|p| p.0 == at) {
            Some(p) => p.2.push(t),
            None => all.push((at, after, vec![t])),
        }
    }
    for p in &mut all {
        let n = p.2.len();
        p.2 = (0..6).map(|i| p.2[i * (n - 1) / 6]).collect();
    }
    all
}

/// What a film is drawn with. It belongs to one graphics device.
struct Pen {
    ic: ID3D11DeviceContext,
    cover: ID3D11VertexShader,
    told: ID3D11Buffer,
    kept: ID3D11Buffer,
    /// Its shaders: a single one, or one for each place it plays at. Some may still be on their way.
    inks: Vec<Option<ID3D11PixelShader>>,
    cast: fn(&mut Stage),
}
impl Pen {
    fn new(d: &ID3D11Device, film: &Film, inks: usize) -> Result<Pen> {
        let mut cover = None;
        let gone = windows::core::Error::from_thread;
        let buffer = |n: usize| {
            let desc = D3D11_BUFFER_DESC { ByteWidth: n as u32, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() };
            let mut b = None;
            unsafe { d.CreateBuffer(&desc, None, Some(&mut b))? };
            b.ok_or_else(gone)
        };
        unsafe {
            d.CreateVertexShader(include_bytes!("../scenes/cover.cso"), None, Some(&mut cover))?;
            Ok(Pen { ic: d.GetImmediateContext()?, cover: cover.ok_or_else(gone)?, told: buffer(size_of::<Told>())?, kept: buffer(KEPT * 16)?, inks: vec![None; inks], cast: film.cast })
        }
    }
    fn learn(&mut self, d: &ID3D11Device, i: usize, ink: &[u8]) -> Result<()> {
        unsafe { d.CreatePixelShader(ink, None, Some(&mut self.inks[i])) }
    }
    /// The shader for a moment of its story.
    fn ink(&self, k: &Kept) -> Option<&ID3D11PixelShader> {
        self.inks.get(place(k, self.inks.len()))?.as_ref()
    }
    /// One moment of its story. `over` holds the words and the outline for `ALL`.
    fn draw(&self, view: &ID3D11RenderTargetView, c: &Told, flag: [V3; 3], over: Option<&[Option<ID3D11ShaderResourceView>; 2]>) {
        let mut k = [[0.0; 4]; KEPT];
        (self.cast)(&mut Stage { t: c.t, half: c.mid[0].max(c.size[0] - c.mid[0]) / c.size[1], flag, k: &mut k });
        let Some(ink) = self.ink(&k) else { return };
        unsafe {
            self.ic.UpdateSubresource(&self.told, 0, None, c as *const _ as _, 0, 0);
            self.ic.UpdateSubresource(&self.kept, 0, None, k.as_ptr() as _, 0, 0);
            self.ic.OMSetRenderTargets(Some(&[Some(view.clone())]), None);
            self.ic.OMSetBlendState(None, None, u32::MAX);
            self.ic.RSSetState(None);
            self.ic.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: c.at[0], TopLeftY: c.at[1], Width: c.size[0], Height: c.size[1], MinDepth: 0.0, MaxDepth: 1.0 }]));
            self.ic.IASetInputLayout(None);
            self.ic.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            self.ic.VSSetShader(&self.cover, None);
            self.ic.GSSetShader(None, None);
            self.ic.PSSetShader(ink, None);
            self.ic.PSSetConstantBuffers(0, Some(&[Some(self.told.clone()), Some(self.kept.clone())]));
            if let Some(o) = over {
                self.ic.PSSetShaderResources(0, Some(o));
            }
            self.ic.Draw(3, 0);
            // Direct2D may use these pictures only once they are no longer in use here.
            if over.is_some() {
                self.ic.PSSetShaderResources(0, Some(&[None, None]));
            }
            self.ic.OMSetRenderTargets(None, None);
        }
    }
}
fn sheet(d: &ID3D11Device, size: (u32, u32)) -> Result<(ID3D11Texture2D, ID3D11RenderTargetView)> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: size.0,
        Height: size.1,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
        ..Default::default()
    };
    let (mut tex, mut view) = (None, None);
    let gone = windows::core::Error::from_thread;
    unsafe {
        d.CreateTexture2D(&desc, None, Some(&mut tex))?;
        let tex = tex.ok_or_else(gone)?;
        d.CreateRenderTargetView(&tex, None, Some(&mut view))?;
        Ok((tex, view.ok_or_else(gone)?))
    }
}
/// The pixels of a sheet. Waits until what is being drawn on it is finished.
fn read(d: &ID3D11Device, tex: &ID3D11Texture2D) -> Result<Vec<u8>> {
    let (mut desc, mut copy, mut at) = (D3D11_TEXTURE2D_DESC::default(), None, D3D11_MAPPED_SUBRESOURCE::default());
    unsafe {
        tex.GetDesc(&mut desc);
        (desc.Usage, desc.BindFlags, desc.CPUAccessFlags) = (D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32);
        d.CreateTexture2D(&desc, None, Some(&mut copy))?;
        let (copy, ic) = (copy.ok_or_else(windows::core::Error::from_thread)?, d.GetImmediateContext()?);
        ic.CopyResource(&copy, tex);
        ic.Map(&copy, 0, D3D11_MAP_READ, 0, Some(&mut at))?;
        let row = desc.Width as usize * 4;
        let px = (0..desc.Height as usize).flat_map(|y| std::slice::from_raw_parts((at.pData as *const u8).add(y * at.RowPitch as usize), row).iter().copied()).collect();
        ic.Unmap(&copy, 0);
        Ok(px)
    }
}

/// What the thread that prepares a film has to tell.
enum News {
    /// How many shaders it has, and which of them must be there before it can begin.
    Inks(usize, Vec<usize>),
    /// The driver knows this one now.
    Ink(usize, Vec<u8>),
    /// Where there is no graphics chip: its one picture, with its size.
    Picture(Vec<u8>, (u32, u32)),
    /// That was all.
    Done,
}
/// The film asked for last, and how many are being prepared.
static WANTED: AtomicU64 = AtomicU64::new(0);
static BUSY: AtomicUsize = AtomicUsize::new(0);
struct Turn;
impl Turn {
    /// Somebody who looks through the whole list asks for one after the other: two at a time are enough, and none that is no longer wanted.
    fn wait(mine: u64) -> Option<Turn> {
        while WANTED.load(Ordering::Relaxed) == mine {
            if BUSY.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| (n < 2).then_some(n + 1)).is_ok() {
                return Some(Turn);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        None
    }
}
impl Drop for Turn {
    fn drop(&mut self) {
        BUSY.fetch_sub(1, Ordering::Relaxed);
    }
}
/// Gets a film ready: its shaders one by one, in the order in which the story needs them. Ends early if nobody wants it any more.
fn prepare(f: &Film, mine: u64, soft: bool, still: bool, look: Told, flag: [V3; 3], tell: &mpsc::Sender<News>) -> Option<()> {
    let _turn = Turn::wait(mine)?;
    let inks = unpack(f)?;
    // Windows would do this on its slow cores, because the notch is never the program in front.
    let fast = THREAD_POWER_THROTTLING_STATE { Version: THREAD_POWER_THROTTLING_CURRENT_VERSION, ControlMask: THREAD_POWER_THROTTLING_EXECUTION_SPEED, StateMask: 0 };
    let _ = unsafe { SetThreadInformation(GetCurrentThread(), ThreadPowerThrottling, &fast as *const _ as _, size_of_val(&fast) as u32) };
    let all = places(f, inks.len(), if soft || still { f.still } else { 0.0 });
    // What comes soon is there from the start; the rest comes while it plays.
    let soon = all.iter().filter(|p| p.1 == 0.0 || (!still && p.1 < 20.0)).map(|p| p.0).collect();
    tell.send(News::Inks(inks.len(), soon)).ok()?;
    for (i, _, times) in all {
        let ink = inks.get(i)?;
        match rehearse(f, (i, inks.len()), ink, &times, mine, soft, look, flag)? {
            Some((pixels, size)) => return tell.send(News::Picture(pixels, size)).ok(),
            None => tell.send(News::Ink(i, ink.clone())).ok()?,
        }
    }
    tell.send(News::Done).ok()
}
/// A driver takes seconds over a shader it has never seen: at the first picture it makes a quick version of it, and at one of
/// the next a better one. So every one is rehearsed here first, on a thread and on devices of its own, until nothing about it
/// is slow any more. The notch goes on moving meanwhile, and then finds the work done. Without a graphics chip there is a
/// single picture, and this is it.
#[allow(clippy::too_many_arguments)]
fn rehearse(f: &Film, (i, inks): (usize, usize), ink: &[u8], times: &[f32], mine: u64, soft: bool, look: Told, flag: [V3; 3]) -> Option<Option<(Vec<u8>, (u32, u32))>> {
    let kind = if soft { D3D_DRIVER_TYPE_WARP } else { D3D_DRIVER_TYPE_HARDWARE };
    let (mut smooth, mut new) = (0, false);
    for _ in 0..12 {
        let mut d = None;
        unsafe { D3D11CreateDevice(None, kind, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d), None, None) }.ok()?;
        let d = d?;
        let px = (look.size[0] as u32, look.size[1] as u32);
        let mut pen = Pen::new(&d, f, inks).ok()?;
        pen.learn(&d, i, ink).ok()?;
        let (tex, view) = sheet(&d, px).ok()?;
        let mut worst = Duration::ZERO;
        for t in times {
            let at = Instant::now();
            pen.draw(&view, &Told { t: *t, ..look }, flag, None);
            let seen = read(&d, &tex).ok()?;
            worst = worst.max(at.elapsed());
            if soft {
                return Some(Some((seen, px)));
            }
            if WANTED.load(Ordering::Relaxed) != mine {
                return None;
            }
        }
        smooth = if worst < Duration::from_millis(30) { smooth + 1 } else { 0 };
        new |= smooth == 0;
        if smooth == 2 {
            break;
        }
    }
    if new {
        // The driver may still be tidying up.
        std::thread::sleep(Duration::from_millis(250));
    }
    Some(None)
}

/// Times one picture a second on the graphics chip, so that a weak one is not kept busy.
struct Gauge {
    span: ID3D11Query,
    from: ID3D11Query,
    to: ID3D11Query,
    last: Option<Instant>,
    asked: bool,
    /// Milliseconds for each of the last pictures it timed.
    seen: [f32; 6],
}
impl Gauge {
    fn new(d: &ID3D11Device) -> Option<Gauge> {
        let make = |what| {
            let mut q = None;
            unsafe { d.CreateQuery(&D3D11_QUERY_DESC { Query: what, MiscFlags: 0 }, Some(&mut q)) }.ok()?;
            q
        };
        Some(Gauge { span: make(D3D11_QUERY_TIMESTAMP_DISJOINT)?, from: make(D3D11_QUERY_TIMESTAMP)?, to: make(D3D11_QUERY_TIMESTAMP)?, last: None, asked: false, seen: [0.0; 6] })
    }
    /// What one picture takes. Other programs can only make it look slower than it is, so the quickest one tells.
    fn cost(&self) -> f32 {
        self.seen.iter().copied().filter(|&c| c > 0.0).min_by(f32::total_cmp).unwrap_or(0.0)
    }
    fn around(&mut self, ic: &ID3D11DeviceContext, draw: impl FnOnce()) {
        // What is not there yet stays at zero, and nothing waits for it.
        unsafe fn got<T: Default>(ic: &ID3D11DeviceContext, q: &ID3D11Query) -> T {
            let mut v = T::default();
            let _ = ic.GetData(q, Some(&mut v as *mut T as _), size_of::<T>() as u32, D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32);
            v
        }
        unsafe {
            if self.asked {
                let span: D3D11_QUERY_DATA_TIMESTAMP_DISJOINT = got(ic, &self.span);
                if span.Frequency == 0 {
                    return draw();
                }
                let (a, b): (u64, u64) = (got(ic, &self.from), got(ic, &self.to));
                if !span.Disjoint.as_bool() && a > 0 && b > a {
                    self.seen.rotate_right(1);
                    self.seen[0] = (b - a) as f32 / span.Frequency as f32 * 1000.0;
                }
                self.asked = false;
            }
            if self.last.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
                return draw();
            }
            (self.last, self.asked) = (Some(Instant::now()), true);
            ic.Begin(&self.span);
            ic.End(&self.from);
            draw();
            ic.End(&self.to);
            ic.End(&self.span);
        }
    }
}

enum State {
    /// Nothing to be seen yet; the pen, and the shaders it cannot begin without.
    Coming(Option<(Pen, Vec<usize>)>),
    Playing(Pen),
    /// Without a graphics chip: one picture, and its size.
    Standing(ID2D1Bitmap1, (u32, u32)),
    Failed,
}
struct Sheet {
    size: (u32, u32),
    view: ID3D11RenderTargetView,
    bmp: ID2D1Bitmap1,
    /// What is on it.
    drawn: Option<Told>,
    frame: u64,
}
/// A picture that Direct2D draws and a film's shader reads.
struct Pane {
    size: (u32, u32),
    bmp: ID2D1Bitmap1,
    tex: Option<ID3D11ShaderResourceView>,
}
impl Pane {
    fn new(d: &ID3D11Device, ctx: &ID2D1DeviceContext5, size: (u32, u32)) -> Result<Pane> {
        let (tex, _) = sheet(d, size)?;
        let mut view = None;
        unsafe {
            d.CreateShaderResourceView(&tex, None, Some(&mut view))?;
            let bmp = ctx.CreateBitmapFromDxgiSurface(&tex.cast::<IDXGISurface>()?, Some(&D2D1_BITMAP_PROPERTIES1 { bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET, ..props() }))?;
            Ok(Pane { size, bmp, tex: view })
        }
    }
}
/// What is drawn again for the next picture of a film, while nothing but the film moves.
#[derive(Clone, Copy)]
struct Again {
    look: Told,
    still: bool,
}
pub(super) struct Decor {
    film: &'static Film,
    /// The picture it was asked for.
    first: Told,
    state: State,
    /// Until the last of its shaders has come.
    news: Option<mpsc::Receiver<News>>,
    /// Two, because the settings show the notch while the notch itself may still be closing.
    sheets: Vec<Sheet>,
    /// The words and signs of a notch that is all film, and its outline.
    over: Option<Pane>,
    shape: Option<(Pane, [f32; 7])>,
    /// Drawing goes to `over` now, and the film is put under it at the end of the frame.
    pub(super) under: bool,
    again: Option<Again>,
    gauge: Option<Gauge>,
    /// When it was asked for, and when its story began.
    asked: Instant,
    born: Option<f64>,
    /// When a picture could last be drawn, and which moment of the story it was.
    good: (f64, f32),
    seen: Instant,
}
impl Decor {
    fn new(film: &'static Film, soft: bool, still: bool, look: Told, flag: [V3; 3]) -> Decor {
        let (tx, rx) = mpsc::channel();
        let mine = WANTED.fetch_add(1, Ordering::Relaxed) + 1;
        std::thread::spawn(move || prepare(film, mine, soft, still, look, flag, &tx));
        Decor { film, first: look, state: State::Coming(None), news: Some(rx), sheets: vec![], over: None, shape: None, under: false, again: None, gauge: None, asked: Instant::now(), born: None, good: (0.0, film.still), seen: Instant::now() }
    }
    /// Not seen for a while, so it can go.
    pub(super) fn idle(&self) -> bool {
        self.seen.elapsed() > Duration::from_secs(20)
    }
    /// A frame begins in which more than the film may be new.
    pub(super) fn anew(&mut self) {
        (self.again, self.under) = (None, false);
    }
    /// Takes over what the other thread has made.
    fn arrive(&mut self, d: &ID3D11Device, ctx: &ID2D1DeviceContext5) {
        while let Some(rx) = &self.news {
            match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => break,
                Ok(News::Inks(n, soon)) => self.state = Pen::new(d, self.film, n).map_or(State::Failed, |p| State::Coming(Some((p, soon)))),
                Ok(News::Ink(i, ink)) => {
                    if let State::Coming(Some((p, _))) | State::Playing(p) = &mut self.state {
                        if p.learn(d, i, &ink).is_err() {
                            self.state = State::Failed;
                        }
                    }
                }
                Ok(News::Picture(pixels, px)) => {
                    let bmp = unsafe { ctx.CreateBitmap(D2D_SIZE_U { width: px.0, height: px.1 }, Some(pixels.as_ptr() as _), px.0 * 4, &props()) };
                    (self.state, self.news) = (bmp.map_or(State::Failed, |b| State::Standing(b, px)), None);
                }
                Ok(News::Done) => self.news = None,
                // It gave up before everything was there.
                Err(mpsc::TryRecvError::Disconnected) => (self.state, self.news) = (State::Failed, None),
            }
            if matches!(&self.state, State::Coming(Some((p, soon))) if soon.iter().all(|i| p.inks[*i].is_some())) {
                if let State::Coming(Some((p, _))) = std::mem::replace(&mut self.state, State::Failed) {
                    self.gauge = Gauge::new(d);
                    self.state = State::Playing(p);
                }
            }
        }
    }
    /// The moment of the story at `now`, and how far it has faded in. Whole rounds, so that it starts over where it ends.
    fn when(&mut self, now: f64, still: bool) -> (f32, f32) {
        let (round, hold) = (self.film.round as f64, self.film.still);
        let moment = |born: f64| if still { hold } else { ((now - born).max(0.0) % (round * (7200.0 / round).floor())) as f32 };
        let mut born = *self.born.get_or_insert(now);
        let mut t = moment(born);
        // The place it goes to next may still be on its way: then it waits where it is.
        if self.news.is_some() {
            if let State::Playing(pen) = &self.state {
                let here = |t: f32| {
                    let mut k = [[0.0; 4]; KEPT];
                    (pen.cast)(&mut Stage { t, half: 1.0, flag: Default::default(), k: &mut k });
                    pen.ink(&k).is_some()
                };
                if !here(t) {
                    born += (now - self.good.0).max(0.0);
                    t = moment(born);
                    if !here(t) {
                        t = self.good.1;
                    }
                }
            }
        }
        (self.born, self.good) = (Some(born), (now, t));
        let p = if still { 1.0 } else { ((now - born).max(0.0) as f32 / 0.9).min(1.0) };
        (t, p * p * (3.0 - 2.0 * p))
    }
    /// Draws a picture and returns what it is on. One that is hardly older than `fresh` seconds will do.
    fn paint(&mut self, d: &ID3D11Device, ctx: &ID2D1DeviceContext5, look: Told, flag: [V3; 3], fresh: f32, frame: u64) -> Result<ID2D1Bitmap1> {
        let State::Playing(pen) = &self.state else { return Err(windows::core::Error::from_thread()) };
        let px = (look.size[0] as u32, look.size[1] as u32);
        let fits = |s: &Sheet| s.size.0 >= px.0 && s.size.1 >= px.1 && s.size.0 < px.0 + 96 && s.size.1 < px.1 + 48;
        let same = |s: &Sheet| s.drawn.is_some_and(|d| (d.size, d.mode) == (look.size, look.mode));
        // The sheet it was on before; else one that this frame has not used; else a new one.
        let i = self.sheets.iter().position(same).or_else(|| self.sheets.iter().position(|s| fits(s) && s.frame != frame));
        let i = match i {
            Some(i) => i,
            None => {
                self.sheets.retain(|s| s.frame == frame);
                // A little larger than needed, so that it lasts while the notch changes its width.
                let size = (px.0.next_multiple_of(32), px.1.next_multiple_of(16));
                let (tex, view) = sheet(d, size)?;
                let bmp = unsafe { ctx.CreateBitmapFromDxgiSurface(&tex.cast::<IDXGISurface>()?, Some(&props()))? };
                self.sheets.push(Sheet { size, view, bmp, drawn: None, frame });
                self.sheets.len() - 1
            }
        };
        let s = &mut self.sheets[i];
        // More pictures a second than that would be lost on it, however fast the rest moves.
        if !s.drawn.is_some_and(|d| d.like(&look) && (look.t - d.t).abs() < fresh) {
            match &mut self.gauge {
                Some(g) => g.around(&pen.ic, || pen.draw(&s.view, &look, flag, None)),
                None => pen.draw(&s.view, &look, flag, None),
            }
            s.drawn = Some(look);
        }
        s.frame = frame;
        Ok(s.bmp.clone())
    }
}
fn props() -> D2D1_BITMAP_PROPERTIES1 {
    D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, ..Default::default() }
}

/// How many pixels of a film are worked out at most.
const MOST: f32 = 32_000.0;
/// Beside other things that move, a film is not drawn more often than this many seconds apart.
const FRESH: f32 = 1.0 / 75.0;

impl Gfx {
    /// The film's state, asked for if it is new or looks different on a computer where it stands still.
    fn show(&mut self, f: &'static Film, look: Told, still: bool) -> Option<&mut Decor> {
        let (flag, dev) = (self.flag, &mut self.dev);
        let other = |d: &Decor| !std::ptr::eq(d.film, f) || (d.first.mode != look.mode && matches!(d.state, State::Standing(..)));
        if dev.decor.as_ref().is_none_or(other) {
            dev.decor = Some(Decor::new(f, dev.soft, still, look, flag));
        }
        let d = dev.decor.as_mut()?;
        d.seen = Instant::now();
        d.arrive(&dev.d3d, &dev.ctx);
        Some(d)
    }
    /// Shows a film in `b`, pixel for pixel. Its story begins when it is first seen; `still` holds one moment of it.
    /// `ground` is the colour under it, if it may be painted over.
    pub fn film(&mut self, f: &'static Film, b: R, now: f64, still: bool, ground: Option<Col>) -> Shown {
        if self.away(b) {
            return Shown::Yes;
        }
        let m = *self.stack.last().unwrap();
        let (x, y, w, h) = (b.x * m.M11 + m.M31, b.y * m.M22 + m.M32, b.w * m.M11, b.h * m.M22);
        // Very large ones are drawn with fewer pixels and enlarged; on such a screen nobody can tell.
        let k = (MOST / (w * h).max(1.0)).sqrt().min(1.0);
        let px = ((w * k).round().max(1.0) as u32, (h * k).round().max(1.0) as u32);
        let look = Told::new(px, if self.light { FRAMED } else { STRIP });
        let (flag, glide, frame) = (self.flag, self.glide, self.frame);
        let under = ground.map(|c| self.tone(c));
        let Some(d) = self.show(f, look, still) else { return Shown::No };
        let (size, alpha) = match &d.state {
            State::Coming(..) => return Shown::Soon,
            State::Failed => return Shown::No,
            State::Standing(_, size) => (*size, 1.0),
            State::Playing(_) => (px, d.when(now, still).1),
        };
        // At rest each of its pixels lies on one of the screen; only while the notch moves does it slide between them.
        let (x, y, how) = if glide || size != px || k < 1.0 { (x, y, D2D1_INTERPOLATION_MODE_LINEAR) } else { (x.round(), y.round(), D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR) };
        if let Some(c) = under.filter(|_| how == D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR && !still && matches!(d.state, State::Playing(_))) {
            d.again = Some(Again { look: Told { at: [x, y], ground: [c.0, c.1, c.2, 1.0], ..look }, still });
        }
        let bmp = match &d.state {
            State::Standing(b, _) => b.clone(),
            _ => {
                let look = Told { t: d.when(now, still).0, ..look };
                let dev = &mut self.dev;
                let Some(Ok(b)) = dev.decor.as_mut().map(|d| d.paint(&dev.d3d, &dev.ctx, look, flag, FRESH, frame)) else { return Shown::No };
                b
            }
        };
        let (w, h) = if k < 1.0 { (w, h) } else { (px.0 as f32, px.1 as f32) };
        let to = D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h };
        let from = D2D_RECT_F { left: 0.0, top: 0.0, right: size.0 as f32, bottom: size.1 as f32 };
        unsafe {
            self.dev.ctx.SetTransform(&Matrix3x2::identity());
            self.dev.ctx.DrawBitmap(&bmp, Some(&to), alpha, how, Some(&from), None);
        }
        self.apply();
        Shown::Yes
    }

    /// Fills `b` with a film, enlarged `zoom` times: the closed notch as one picture. `geo` is its outline, unless that
    /// masks everything already.
    pub fn film_all(&mut self, f: &'static Film, b: R, zoom: f32, geo: Option<&ID2D1PathGeometry1>, now: f64, still: bool) -> Shown {
        let m = *self.stack.last().unwrap();
        let (x, y, w, h) = (b.x * m.M11 + m.M31, b.y * m.M22 + m.M32, b.w * m.M11 / zoom, b.h * m.M22 / zoom);
        let k = (MOST / (w * h).max(1.0)).sqrt().min(1.0);
        let px = ((w * k).ceil().max(1.0) as u32, (h * k).ceil().max(1.0) as u32);
        let mut look = Told { ground: self.below(), ..Told::new(px, WHOLE) };
        self.place(&mut look, (x, y), k / zoom);
        let (flag, frame) = (self.flag, self.frame);
        let fresh = if self.part.is_some() { self.film_pace(f) * 0.9 } else { FRESH };
        let Some(d) = self.show(f, look, still) else { return Shown::No };
        let (bmp, size, alpha) = match &d.state {
            State::Coming(..) => return Shown::Soon,
            State::Failed => return Shown::No,
            State::Standing(b, size) => (b.clone(), *size, 1.0),
            State::Playing(_) => {
                let (t, alpha) = d.when(now, still);
                let dev = &mut self.dev;
                let Some(Ok(b)) = dev.decor.as_mut().map(|d| d.paint(&dev.d3d, &dev.ctx, Told { t, ..look }, flag, fresh, frame)) else { return Shown::No };
                (b, px, alpha)
            }
        };
        let (sx, sy) = (w * zoom / size.0 as f32, h * zoom / size.1 as f32);
        let to = D2D_RECT_F { left: x, top: y, right: x + w * zoom, bottom: y + h * zoom };
        let from = D2D_RECT_F { left: 0.0, top: 0.0, right: size.0 as f32, bottom: size.1 as f32 };
        unsafe {
            match geo {
                None => {
                    self.dev.ctx.SetTransform(&Matrix3x2::identity());
                    self.dev.ctx.DrawBitmap(&bmp, Some(&to), alpha, D2D1_INTERPOLATION_MODE_LINEAR, Some(&from), None);
                    self.apply();
                }
                Some(g) => {
                    // From pixels of the picture to the units the outline is in.
                    let t = Matrix3x2 { M11: sx / m.M11, M12: 0.0, M21: 0.0, M22: sy / m.M22, M31: (x - m.M31) / m.M11, M32: (y - m.M32) / m.M22 };
                    let how = D2D1_BITMAP_BRUSH_PROPERTIES1 { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR };
                    if let Ok(b) = self.dev.ctx.CreateBitmapBrush(&bmp, Some(&how), Some(&D2D1_BRUSH_PROPERTIES { opacity: alpha, transform: t })) {
                        self.dev.ctx.FillGeometry(g, &b, None);
                    }
                }
            }
        }
        Shown::Yes
    }
    /// The notch's own colour, weighed with its alpha.
    fn below(&self) -> [f32; 4] {
        let c = self.ground;
        [c.0 * c.3, c.1 * c.3, c.2 * c.3, c.3]
    }
    /// Tells the picture where words and signs are, and where its story plays: between them. `k` of its pixels are one here.
    fn place(&self, look: &mut Told, from: (f32, f32), k: f32) {
        let (v, mid) = &self.quiet[self.spot];
        for (to, z) in look.quiet.iter_mut().zip(v) {
            *to = [(z[0] - from.0) * k, (z[1] - from.1) * k, (z[2] - from.0) * k, (z[3] - from.1) * k];
        }
        if let Some(x) = mid {
            let w = look.size[0];
            look.mid[0] = ((x - from.0) * k).clamp(w * 0.25, w * 0.75);
        }
    }

    /// The same for a notch at rest, which is most of the time: from here on everything is drawn on a pane of its own,
    /// and at the end of the frame the film is put under it. Its next pictures then need nothing else. False if that
    /// cannot be done now; then `film_all` can.
    pub fn film_under(&mut self, f: &'static Film, b: R, geo: &ID2D1PathGeometry1, key: [f32; 7], now: f64, still: bool) -> bool {
        if self.clipped || self.part.is_some() {
            return false;
        }
        // The outline's line reaches a little past it.
        let p = self.pixels(b.inset(-1.5));
        let px = ((p[2] - p[0]).max(1) as u32, (p[3] - p[1]).max(1) as u32);
        if (px.0 * px.1) as f32 > MOST * 1.2 {
            return false;
        }
        let look = Told { at: [p[0] as f32, p[1] as f32], ground: self.below(), ..Told::new(px, ALL) };
        if self.show(f, look, still).is_none_or(|d| !matches!(d.state, State::Playing(_))) {
            return false;
        }
        let dev = &mut self.dev;
        let Some(d) = &mut dev.decor else { return false };
        let size = (px.0.next_multiple_of(32), px.1.next_multiple_of(16));
        let ctx = &dev.ctx;
        let shift = Matrix3x2::translation(-look.at[0], -look.at[1]);
        if d.over.as_ref().is_none_or(|o| o.size != size) {
            (d.over, d.shape) = (Pane::new(&dev.d3d, ctx, size).ok(), None);
        }
        let Some(over) = &d.over else { return false };
        let mut outline = key;
        (outline[0], outline[1]) = (outline[0] - look.at[0], outline[1] - look.at[1]);
        if d.shape.as_ref().is_none_or(|s| s.1 != outline) {
            let Ok(pane) = Pane::new(&dev.d3d, ctx, size) else { return false };
            unsafe {
                ctx.SetTarget(&pane.bmp);
                ctx.Clear(None);
                ctx.SetTransform(&(self.stack[0] * shift));
                dev.brush.SetColor(&hex(0xFFFFFF).d2d());
                ctx.FillGeometry(geo, &dev.brush, None);
            }
            d.shape = Some((pane, outline));
        }
        unsafe {
            ctx.SetTarget(&over.bmp);
            ctx.Clear(None);
        }
        for m in &mut self.stack {
            *m = *m * shift;
        }
        self.shift = (look.at[0], look.at[1]);
        d.again = Some(Again { look, still });
        d.under = true;
        self.film_now = now;
        self.apply();
        true
    }

    /// Puts the film under what was drawn, or draws its next picture. Direct2D must have finished. Gives the area.
    pub(super) fn underlay(&mut self, now: f64) -> Option<[i32; 4]> {
        let Again { mut look, still } = self.dev.decor.as_ref()?.again?;
        if look.mode == ALL {
            let at = (look.at[0], look.at[1]);
            self.place(&mut look, at, 1.0);
        }
        if self.dev.back.is_none() {
            let (mut view, tex) = (None, unsafe { self.dev.swap.GetBuffer::<ID3D11Texture2D>(0) }.ok()?);
            unsafe { self.dev.d3d.CreateRenderTargetView(&tex, None, Some(&mut view)) }.ok()?;
            self.dev.back = view;
        }
        let (flag, dev) = (self.flag, &mut self.dev);
        let (d, back) = (dev.decor.as_mut()?, dev.back.as_ref()?);
        d.seen = Instant::now();
        (look.t, look.fade) = d.when(now, still);
        let over = match (look.mode == ALL, &d.over, &d.shape) {
            (false, ..) => None,
            (true, Some(o), Some(s)) => Some([o.tex.clone(), s.0.tex.clone()]),
            _ => return None,
        };
        let State::Playing(pen) = &d.state else { return None };
        match &mut d.gauge {
            Some(g) => g.around(&pen.ic, || pen.draw(back, &look, flag, over.as_ref())),
            None => pen.draw(back, &look, flag, over.as_ref()),
        }
        let [x, y] = look.at.map(|v| v as i32);
        Some([x, y, x + look.size[0] as i32, y + look.size[1] as i32])
    }
    /// The next picture of a film while nothing else has changed: a frame of its own, without Direct2D. False if that
    /// cannot be done now; then a usual frame can.
    pub fn film_again(&mut self, now: f64, vsync: bool) -> bool {
        if self.lost || self.dev.decor.as_ref().is_none_or(|d| d.again.is_none()) {
            return false;
        }
        self.wait();
        self.frame += 1;
        self.part = self.underlay(now);
        self.part.is_some() && {
            self.present(vsync);
            true
        }
    }

    /// Words and signs are drawn anew: where they are, for the next picture of a film behind them.
    pub fn quiet_from(&mut self) {
        self.quiet_new.clear();
    }
    /// One of them is here.
    pub fn quiet(&mut self, b: R) {
        let m = self.stack.last().unwrap();
        let (x, y) = (b.x * m.M11 + m.M31 + self.shift.0, b.y * m.M22 + m.M32 + self.shift.1);
        let z = [x, y, x + b.w * m.M11, y + b.h * m.M22];
        // Close neighbours share one place.
        match self.quiet_new.iter_mut().find(|o| z[0] < o[2] + 14.0 && o[0] < z[2] + 14.0) {
            Some(o) => *o = [o[0].min(z[0]), o[1].min(z[1]), o[2].max(z[2]), o[3].max(z[3])],
            None => self.quiet_new.push(z),
        }
    }
    /// That was all of them, and the story plays around `mid`.
    pub fn quiet_to(&mut self, mid: f32) {
        let m = self.stack.last().unwrap();
        self.quiet[self.spot] = (std::mem::take(&mut self.quiet_new), Some(mid * m.M11 + m.M31 + self.shift.0));
    }

    /// How many seconds apart the pictures of a film are: closer where much moves, farther on a weak graphics chip.
    /// Nothing for one that stands still.
    pub fn film_pace(&self, f: &Film) -> f32 {
        let d = self.dev.decor.as_ref();
        if d.is_some_and(|d| matches!(d.state, State::Standing(..) | State::Failed)) {
            return 0.0;
        }
        let cost = d.and_then(|d| d.gauge.as_ref()).map_or(0.0, |g| g.cost());
        let pace: f32 = if f.quick { 1.0 / 55.0 } else { 1.0 / 41.0 };
        // At most a third of the chip's time.
        pace.max(cost * 0.003).min(1.0 / 20.0)
    }
    /// How long the film that is on its way has been waited for, in seconds.
    pub fn film_wait(&self) -> f32 {
        self.dev.decor.as_ref().map_or(0.0, |d| d.asked.elapsed().as_secs_f32())
    }
    /// Waits for a film that is on its way (for `--snapshot`).
    pub fn film_ready(&mut self, f: &'static Film, px: (u32, u32), whole: bool) {
        let look = Told::new(px, if whole { WHOLE } else if self.light { FRAMED } else { STRIP });
        let mut d = Decor::new(f, self.dev.soft, false, look, self.flag);
        while d.news.is_some() {
            d.arrive(&self.dev.d3d, &self.dev.ctx);
            std::thread::sleep(Duration::from_millis(5));
        }
        d.born = Some(0.0);
        self.dev.decor = Some(d);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn films_are_whole_and_long() {
        // Every decoration has one, and none is left over.
        assert_eq!(FILMS.len(), crate::world::SCENES.len());
        for f in &FILMS {
            let inks = unpack(f).unwrap_or_else(|| panic!("{} is not whole", f.name));
            // It goes to every place it has a shader for, and to no other.
            let mut there: Vec<_> = places(f, inks.len(), 0.0).iter().map(|p| p.0).collect();
            there.sort();
            assert_eq!(there, (0..inks.len()).collect::<Vec<_>>(), "{}", f.name);
            assert!(f.round >= 120.0 && f.still < f.round, "{}", f.name);
            assert!(crate::world::SCENES.iter().any(|s| std::ptr::eq(film(*s).unwrap_or(&FILMS[0]), f)), "{}", f.name);
        }
    }

    /// Without a graphics chip there is one picture of each, made by the processor.
    #[test]
    #[ignore = "takes the processor a while"]
    fn live_films_without_a_graphics_chip() {
        for f in FILMS.iter().filter(|f| ["koi", "whale", "campfire", "dragon"].contains(&f.name)) {
            let at = Instant::now();
            let mine = WANTED.fetch_add(1, Ordering::Relaxed) + 1;
            let (tx, rx) = mpsc::channel();
            prepare(f, mine, true, false, Told::new((96, 48), STRIP), Default::default(), &tx).unwrap();
            let Some(News::Picture(pixels, size)) = rx.iter().find(|n| matches!(n, News::Picture(..))) else { panic!("{}", f.name) };
            let lit = pixels.chunks(4).filter(|p| p[0].max(p[1]).max(p[2]) > 24).count();
            println!("{}: {} ms, {lit} pixels lit", f.name, at.elapsed().as_millis());
            assert!(size == (96, 48) && pixels.len() == 96 * 48 * 4 && lit > 400);
        }
    }

    /// Only the film asked for last is prepared to the end, and never more than two at a time.
    #[test]
    fn looking_through_the_list() {
        let first = WANTED.fetch_add(1, Ordering::Relaxed) + 1;
        let turn = Turn::wait(first);
        assert!(turn.is_some());
        let second = WANTED.fetch_add(1, Ordering::Relaxed) + 1;
        assert!(Turn::wait(first).is_none());
        let other = Turn::wait(second);
        assert!(other.is_some() && BUSY.load(Ordering::Relaxed) == 2);
        // A third waits until one of them is done.
        let third = WANTED.fetch_add(1, Ordering::Relaxed) + 1;
        let waits = std::thread::spawn(move || Turn::wait(third).is_some());
        std::thread::sleep(Duration::from_millis(60));
        assert!(!waits.is_finished());
        drop(turn);
        assert!(waits.join().unwrap());
        drop(other);
        assert_eq!(BUSY.load(Ordering::Relaxed), 0);
    }

    /// Every film on this computer's graphics chip: how long it takes to come, its first picture here, and each one after.
    #[test]
    #[ignore = "draws with the graphics chip"]
    fn live_films() {
        let mut g = Gfx::new(None, 300, 100, 1.25).unwrap();
        let px = if std::env::var_os("WHOLE").is_some() { (290, 51) } else { (96, 48) };
        let only = std::env::var("FILM").unwrap_or_default();
        for f in FILMS.iter().filter(|f| only.is_empty() || only.contains(&format!("{}", f.name))) {
            let at = Instant::now();
            g.film_ready(f, px, px.0 > 200);
            let came = at.elapsed().as_millis();
            let d = g.dev.decor.as_mut().unwrap();
            let mut time = |t: f32, n: u64| {
                let at = Instant::now();
                let look = Told { t, ..d.first };
                d.paint(&g.dev.d3d, &g.dev.ctx, look, Default::default(), FRESH, n).unwrap();
                if at.elapsed().as_millis() > 20 {
                    println!("   picture {n} was asked for in {} ms", at.elapsed().as_millis());
                }
                let tex: ID3D11Texture2D = unsafe { d.sheets[0].view.GetResource() }.unwrap().cast().unwrap();
                let lit = read(&g.dev.d3d, &tex).unwrap().chunks(4).filter(|p| p[0].max(p[1]).max(p[2]) > 24).count();
                (at.elapsed().as_secs_f32() * 1000.0, lit)
            };
            let (first, lit) = time(f.still, 1);
            let mut rest: Vec<f32> = (0..60).map(|i| time(f.round * i as f32 / 60.0, 2 + i).0).collect();
            let slow: Vec<_> = rest.iter().enumerate().filter(|(_, t)| **t > 12.0).map(|(i, t)| format!("{i}: {t:.0} ms")).collect();
            rest.sort_by(f32::total_cmp);
            println!("{}: came in {came} ms, first {first:.1} ms, then {:.2} ms, {} of {} pixels lit, slow {slow:?}", f.name, rest[30], lit, px.0 * px.1);
            std::thread::sleep(Duration::from_millis(1001));
            time(1.0, 99);
            time(2.0, 100);
            let cost = d.gauge.as_ref().unwrap().cost();
            assert!(cost > 0.01 && cost < 100.0, "{} costs {cost} ms", f.name);
            assert!(lit > 400, "{} is dark", f.name);
        }
    }
}
