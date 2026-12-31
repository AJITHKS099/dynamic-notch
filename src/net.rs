//! Weather and lyrics lookups, and handing shelf files to a phone on the same network.

use crate::state::*;
use serde_json::Value;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING};
use windows::Win32::Networking::WinHttp::*;

pub fn percent(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
fn html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// HTTPS GET through WinHTTP, with its normal certificate checks.
pub fn download(host: &str, path: &str) -> windows::core::Result<Vec<u8>> {
    ask(host, 443, path, None, 1_000_000, &mut |_| {}).map(|r| r.1)
}
/// The same for something larger: the status and at most about `cap` bytes, telling how many have arrived.
pub fn fetch_file(host: &str, port: u16, path: &str, cap: usize, tell: &mut dyn FnMut(usize)) -> windows::core::Result<(u32, Vec<u8>)> {
    ask(host, port, path, None, cap, tell)
}
/// Sends the text and gives the answer's status. Encrypted, except to this PC itself in tests.
pub fn upload(host: &str, port: u16, path: &str, text: &str) -> windows::core::Result<u32> {
    ask(host, port, path, Some(text.as_bytes()), 1_000_000, &mut |_| {}).map(|r| r.0)
}
fn ask(host: &str, port: u16, path: &str, body: Option<&[u8]>, cap: usize, tell: &mut dyn FnMut(usize)) -> windows::core::Result<(u32, Vec<u8>)> {
    struct Handle(*mut core::ffi::c_void);
    impl Drop for Handle {
        fn drop(&mut self) {
            let _ = unsafe { WinHttpCloseHandle(self.0) };
        }
    }
    let own = |h: *mut core::ffi::c_void| if h.is_null() { Err(windows::core::Error::from_thread()) } else { Ok(Handle(h)) };
    unsafe {
        let ses = own(WinHttpOpen(w!("dynamic-notch"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
        WinHttpSetTimeouts(ses.0, 8000, 8000, 8000, 8000)?;
        let con = own(WinHttpConnect(ses.0, &HSTRING::from(host), port, 0))?;
        let secure = if cfg!(debug_assertions) && host == "127.0.0.1" { WINHTTP_OPEN_REQUEST_FLAGS(0) } else { WINHTTP_FLAG_SECURE };
        let req = own(WinHttpOpenRequest(con.0, if body.is_some() { w!("POST") } else { w!("GET") }, &HSTRING::from(path), None, None, std::ptr::null(), secure))?;
        let n = body.map_or(0, |b| b.len() as u32);
        let kind: Vec<u16> = "Content-Type: text/plain; charset=utf-8".encode_utf16().collect();
        WinHttpSendRequest(req.0, body.map(|_| &kind[..]), body.filter(|b| !b.is_empty()).map(|b| b.as_ptr() as _), n, n, 0)?;
        WinHttpReceiveResponse(req.0, std::ptr::null_mut())?;
        let (mut status, mut size) = (0u32, 4u32);
        WinHttpQueryHeaders(req.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut status as *mut _ as _), &mut size, std::ptr::null_mut())?;
        let mut out = vec![];
        let mut buf = [0u8; 8192];
        loop {
            let mut n = 0;
            WinHttpReadData(req.0, buf.as_mut_ptr() as _, buf.len() as u32, &mut n)?;
            if n == 0 || out.len() > cap {
                return Ok((status, out));
            }
            out.extend(&buf[..n as usize]);
            tell(out.len());
        }
    }
}

fn get(host: &str, path: &str) -> Result<Value, String> {
    let b = download(host, path).map_err(|_| "No connection".to_string())?;
    serde_json::from_slice(&b).map_err(|_| "Weather service error".into())
}

fn fetch(city: &str, at: &mut Option<(f64, f64, String, String)>) -> Result<Weather, String> {
    if at.is_none() {
        let v = get("geocoding-api.open-meteo.com", &format!("/v1/search?count=1&name={}", percent(city)))?;
        let c = &v["results"][0];
        *at = c["latitude"].as_f64().zip(c["longitude"].as_f64()).map(|(a, b)| (a, b, c["name"].as_str().unwrap_or(city).to_string(), c["country_code"].as_str().unwrap_or("").to_uppercase()));
    }
    let (la, lo, place, country) = at.clone().ok_or("City not found")?;
    let v = get("api.open-meteo.com", &format!("/v1/forecast?latitude={la}&longitude={lo}&current=temperature_2m,weather_code,is_day&daily=temperature_2m_max,temperature_2m_min,sunrise,sunset&timezone=auto&forecast_days=1"))?;
    weather(&v, place, country).ok_or("Weather service error".into())
}
fn weather(v: &Value, place: String, country: String) -> Option<Weather> {
    let f = |v: &Value| v.as_f64().map(|x| x as f32);
    Some(Weather {
        temp: f(&v["current"]["temperature_2m"])?,
        code: v["current"]["weather_code"].as_u64()? as u32,
        day: v["current"]["is_day"] != 0,
        hi: f(&v["daily"]["temperature_2m_max"][0])?,
        lo: f(&v["daily"]["temperature_2m_min"][0])?,
        place,
        country,
        offset: v["utc_offset_seconds"].as_i64().unwrap_or(0),
        sun: sun(&v["daily"], v["current"]["is_day"] != 0),
    })
}
/// Sunrise and sunset from "2026-12-23T08:04". Near the poles the sun may stay up, or down, all day.
fn sun(d: &Value, day: bool) -> (i32, i32) {
    let at = |v: &Value| {
        let (h, m) = v.as_str()?.split_once('T')?.1.split_once(':')?;
        Some(h.parse::<i32>().ok()? * 60 + m.get(..2)?.parse::<i32>().ok()?)
    };
    match at(&d["sunrise"][0]).zip(at(&d["sunset"][0])) {
        Some((a, b)) if b > a => (a, b),
        _ if day => (-9000, 9000),
        _ => (9000, 9001),
    }
}
pub fn sky(code: u32) -> &'static str {
    match code {
        0 | 1 => "Clear",
        2 => "Partly cloudy",
        3 => "Cloudy",
        45 | 48 => "Fog",
        51..=67 | 80..=82 => "Rain",
        71..=77 | 85 | 86 => "Snow",
        95..=99 => "Storm",
        _ => "Weather",
    }
}

/// Looks things up when asked, and refreshes the weather every 15 minutes. Contacts nobody until then.
pub fn run(hub: Arc<Hub>, rx: Receiver<Ask>) {
    const LONG: Duration = Duration::from_secs(900);
    let (mut city, mut at) = (String::new(), None);
    let mut sky_due = Instant::now() + LONG;
    // The song wanted, tries left, and when to try.
    let mut song: Option<(crate::lyrics::Song, bool, u8, Instant)> = None;
    loop {
        let due = song.as_ref().map_or(sky_due, |s| s.3.min(sky_due));
        match rx.recv_timeout(due.saturating_duration_since(Instant::now())) {
            Ok(Ask::City(c)) => (city, at, sky_due) = (c, None, Instant::now()),
            // Someone skipping through songs should not cause a request for each.
            Ok(Ask::Lyrics(s, latin)) => {
                song = Some((s, latin, 3, Instant::now() + Duration::from_millis(700)));
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(_) => {}
        }
        if let Some((s, latin, tries, _)) = song.take_if(|s| s.3 <= Instant::now()) {
            match crate::lyrics::find(&s, latin) {
                Ok(lines) => {
                    hub.lock().lyrics = Some(crate::lyrics::Lyrics { song: s, lines });
                    hub.wake();
                }
                Err(()) if tries > 1 => song = Some((s, latin, tries - 1, Instant::now() + Duration::from_secs(12))),
                Err(()) => crate::log::fault("lyrics", 0),
            }
        }
        if sky_due <= Instant::now() {
            let w = (!city.is_empty()).then(|| fetch(&city, &mut at));
            sky_due = Instant::now() + if matches!(w, Some(Err(_))) { Duration::from_secs(60) } else { LONG };
            if let Some(Err(e)) = &w {
                crate::log::fault(if e == "No connection" { "weather, no connection" } else if e == "City not found" { "weather, city not found" } else { "weather service" }, 0);
            }
            hub.lock().weather = w;
            hub.wake();
        }
    }
}

/// One file on its way to or from the phone.
#[derive(Clone, Debug)]
pub struct Move {
    pub name: String,
    pub incoming: bool,
    pub done: u64,
    pub total: u64,
    /// None while running, then whether it arrived whole.
    pub ok: Option<bool>,
}
pub struct Flow {
    /// The phone has opened the page.
    pub seen: bool,
    last: Instant,
    pub moves: Vec<Move>,
}
/// Called when there is something new to show, with the file that just arrived, if any.
type Notify = Box<dyn Fn(Option<PathBuf>) + Send + Sync>;

struct Server {
    files: Mutex<Vec<PathBuf>>,
    tok: String,
    inbox: PathBuf,
    flow: Mutex<Flow>,
    stop: AtomicBool,
    notify: Notify,
}
impl Server {
    fn flow(&self) -> MutexGuard<'_, Flow> {
        self.flow.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

/// A running phone share. Dropping it stops the server and anything still moving.
pub struct Share {
    #[cfg_attr(not(test), allow(dead_code))]
    pub url: String,
    pub qr: Vec<Vec<bool>>,
    made: Instant,
    srv: Arc<Server>,
}
impl Drop for Share {
    fn drop(&mut self) {
        self.srv.stop.store(true, Ordering::Relaxed);
    }
}
impl Share {
    /// Offers more files. Earlier ones keep their place, so an open page stays right.
    pub fn add(&self, files: Vec<PathBuf>) {
        let mut f = self.srv.files.lock().unwrap_or_else(|e| e.into_inner());
        for p in files {
            if !f.contains(&p) {
                f.push(p);
            }
        }
    }
    pub fn seen(&self) -> bool {
        self.srv.flow().seen
    }
    pub fn moves(&self) -> Vec<Move> {
        self.srv.flow().moves.clone()
    }
    /// How far along everything still moving is, 0 to 1.
    pub fn progress(&self) -> Option<f32> {
        let f = self.srv.flow();
        let (d, t) = f.moves.iter().filter(|m| m.ok.is_none()).fold((0, 0), |a, m| (a.0 + m.done, a.1 + m.total));
        f.moves.iter().any(|m| m.ok.is_none()).then(|| d as f32 / t.max(1) as f32)
    }
    /// The code must stay in view until the phone has read it.
    pub fn waiting(&self) -> bool {
        !self.seen() && self.made.elapsed() < Duration::from_secs(45)
    }
    /// Unused for ten minutes, so it has closed itself.
    pub fn over(&self) -> bool {
        self.srv.stopped()
    }
}

pub fn token() -> String {
    // RandomState is seeded by the operating system.
    (0..2).map(|_| format!("{:016x}", RandomState::new().build_hasher().finish())).collect()
}

/// The address other devices on the network see. No packet is sent.
fn lan_ip() -> Option<std::net::IpAddr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    s.local_addr().ok().map(|a| a.ip()).filter(|i| !i.is_unspecified() && !i.is_loopback())
}

pub fn share(files: Vec<PathBuf>, inbox: PathBuf, notify: Notify) -> Option<Share> {
    let ip = lan_ip()?;
    let l = TcpListener::bind((ip, 0)).ok()?;
    let tok = token();
    let url = format!("http://{}:{}/{tok}/", ip, l.local_addr().ok()?.port());
    #[cfg(debug_assertions)]
    println!("sharing at {url}");
    let q = qrcodegen::QrCode::encode_text(&url, qrcodegen::QrCodeEcc::Medium).ok()?;
    let qr = (0..q.size()).map(|y| (0..q.size()).map(|x| q.get_module(x, y)).collect()).collect();
    l.set_nonblocking(true).ok()?;
    let flow = Mutex::new(Flow { seen: false, last: Instant::now(), moves: vec![] });
    let srv = Arc::new(Server { files: Mutex::new(files), tok, inbox, flow, stop: AtomicBool::new(false), notify });
    let sv = srv.clone();
    std::thread::spawn(move || {
        while !sv.stopped() {
            match l.accept() {
                Ok((s, _)) => {
                    let sv = sv.clone();
                    std::thread::spawn(move || {
                        let _ = s.set_nonblocking(false);
                        let _ = serve(s, &sv);
                    });
                }
                Err(_) => std::thread::sleep(Duration::from_millis(120)),
            }
            let f = sv.flow();
            if f.last.elapsed() > Duration::from_secs(600) && f.moves.iter().all(|m| m.ok.is_some()) {
                drop(f);
                sv.stop.store(true, Ordering::Relaxed);
                (sv.notify)(None);
            }
        }
    });
    Some(Share { url, qr, made: Instant::now(), srv })
}

#[derive(Debug, PartialEq)]
pub enum Route {
    List,
    File(usize),
    /// A file from the phone, by its cleaned name.
    Take(String),
    No,
}
pub fn route(line: &str, tok: &str, n: usize) -> Route {
    let mut p = line.split(' ');
    let how = p.next();
    let Some(rest) = p.next().and_then(|u| u.strip_prefix('/')).and_then(|u| u.strip_prefix(tok)) else { return Route::No };
    match (how, rest) {
        (Some("GET"), "" | "/") => Route::List,
        (Some("GET"), r) => r.strip_prefix('/').and_then(|i| i.parse().ok()).filter(|i| *i < n).map_or(Route::No, Route::File),
        (Some("PUT"), r) => r.strip_prefix("/up/").filter(|r| !r.is_empty()).map_or(Route::No, |r| Route::Take(safe_name(&unpercent(r)))),
        _ => Route::No,
    }
}

fn unpercent(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        match (b[i], b.get(i + 1).copied().and_then(hex), b.get(i + 2).copied().and_then(hex)) {
            (b'%', Some(a), Some(c)) => {
                out.push((a * 16 + c) as u8);
                i += 3;
            }
            _ => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A plain file name that Windows accepts and that cannot point into another folder.
pub fn safe_name(s: &str) -> String {
    let s = s.rsplit(['/', '\\']).next().unwrap_or("");
    let s: String = s.chars().map(|c| if c.is_control() || "<>:\"|?*".contains(c) { '_' } else { c }).collect();
    let s = s.trim().trim_end_matches(['.', ' ']);
    let (stem, ext) = match s.rsplit_once('.') {
        Some((a, b)) if !a.is_empty() && b.chars().count() <= 12 => (a, format!(".{b}")),
        _ => (s, String::new()),
    };
    let stem: String = stem.chars().take(120).collect();
    let dev = stem.split('.').next().unwrap_or("").trim().to_uppercase();
    let numbered = dev.len() == 4 && (dev.starts_with("COM") || dev.starts_with("LPT")) && dev.as_bytes()[3].is_ascii_digit();
    let reserved = numbered || ["CON", "PRN", "AUX", "NUL"].contains(&dev.as_str());
    match stem.as_str() {
        "" => format!("file{ext}"),
        _ if reserved => format!("_{stem}{ext}"),
        _ => format!("{stem}{ext}"),
    }
}

pub fn page(names: &[String]) -> String {
    let rows: String = names.iter().enumerate().map(|(i, n)| format!("<a href=\"{i}\" download>{}<b>Download</b></a>", html(n))).collect();
    let list = if rows.is_empty() { String::new() } else { format!("<h2>From your PC</h2>{rows}") };
    PAGE.replace("{list}", &list)
}
const PAGE: &str = r##"<!doctype html><html lang=en><meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1"><title>Dynamic Notch</title><style>
body{margin:0 auto;max-width:560px;padding:24px;background:#0c0c0c;color:#f2f0ec;font:17px system-ui}
h1{font-size:26px;margin:4px 0 18px}h2{font-size:15px;font-weight:500;color:#9a9895;margin:28px 0 4px}
a,.r{display:flex;justify-content:space-between;gap:16px;align-items:center;padding:16px;margin:10px 0;border-radius:18px;background:#1c1c1c;color:inherit;text-decoration:none;overflow-wrap:anywhere;position:relative;overflow:hidden}
b{font-size:14px;flex:none;background:#f2f0ec;color:#111;padding:8px 14px;border-radius:99px}
.r b{background:none;color:#9a9895;padding:8px 0}.r.ok b{color:#35e065}.r.no b{color:#ff453a}
.r i{position:absolute;left:0;bottom:0;height:3px;width:0;background:#35e065}
label{display:block;text-align:center;padding:19px;border-radius:20px;background:#f2f0ec;color:#111;font-weight:600}
label:focus-within{outline:3px solid #1e8bf5}input{position:absolute;opacity:0;width:1px;height:1px}
p{color:#9a9895;font-size:15px}</style>
<h1>Your PC</h1><label>Send files to your PC<input id=f type=file multiple></label>
<p>They go to your Downloads folder. Keep this page open until they are sent.</p><div id=l aria-live=polite></div>{list}
<script>
const f=document.getElementById('f'),l=document.getElementById('l'),q=[];let busy=false;
f.onchange=()=>{for(const x of [...f.files]){const d=document.createElement('div'),n=document.createElement('span'),b=document.createElement('b'),i=document.createElement('i');d.className='r';n.textContent=x.name;b.textContent='Waiting';d.append(n,b,i);l.append(d);q.push([x,d,b,i])}f.value='';go()};
function go(){if(busy||!q.length)return;busy=true;const [x,d,b,i]=q.shift(),r=new XMLHttpRequest();
r.open('PUT',location.pathname.replace(/\/?$/,'/')+'up/'+encodeURIComponent(x.name));
r.upload.onprogress=e=>{const p=e.total?Math.round(100*e.loaded/e.total):0;b.textContent=p+'%';i.style.width=p+'%'};
const end=ok=>{d.classList.add(ok?'ok':'no');b.textContent=ok?'Sent':'Not sent';i.style.width=ok?'100%':'0';busy=false;go()};
r.onload=()=>end(r.status==200);r.onerror=r.onabort=()=>end(false);r.send(x)}
</script>"##;

/// Copies `total` bytes, keeping the shared progress up to date. Stops when sharing does.
fn pump(from: &mut impl Read, to: &mut impl Write, sv: &Server, name: String, incoming: bool, total: u64) -> std::io::Result<()> {
    let id = {
        let mut f = sv.flow();
        f.moves.push(Move { name, incoming, done: 0, total, ok: None });
        f.moves.len() - 1
    };
    (sv.notify)(None);
    let mut told = Instant::now();
    let mut buf = vec![0u8; 128 * 1024];
    let mut done = 0;
    let mut run = || -> std::io::Result<()> {
        while done < total {
            if sv.stopped() {
                return Err(std::io::ErrorKind::Interrupted.into());
            }
            let want = buf.len().min((total - done) as usize);
            let n = match from.read(&mut buf[..want]) {
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                n => n?,
            };
            if n == 0 {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            to.write_all(&buf[..n])?;
            done += n as u64;
            if told.elapsed() > Duration::from_millis(200) {
                told = Instant::now();
                let mut f = sv.flow();
                f.moves[id].done = done;
                f.last = told;
                drop(f);
                (sv.notify)(None);
            }
        }
        to.flush()
    };
    let r = run();
    let mut f = sv.flow();
    f.moves[id].done = done;
    // An arriving file only counts once it has its final name.
    if !incoming || r.is_err() {
        f.moves[id].ok = Some(r.is_ok());
    }
    f.last = Instant::now();
    drop(f);
    (sv.notify)(None);
    r
}

/// Receives a file under a temporary name, then gives it its own.
fn take(rd: &mut impl Read, sv: &Server, name: &str, total: u64) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(&sv.inbox)?;
    let part = sv.inbox.join(format!("{name}.{}.part", &token()[..8]));
    let mut out = std::fs::OpenOptions::new().write(true).create_new(true).open(&part)?;
    let r = pump(rd, &mut out, sv, name.into(), true, total).and_then(|_| {
        drop(out);
        let to = crate::shell::free_name(&sv.inbox, std::path::Path::new(name));
        std::fs::rename(&part, &to).map(|_| to)
    });
    if r.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    if let Some(m) = sv.flow().moves.iter_mut().rev().find(|m| m.incoming && m.name == name && m.ok.is_none()) {
        m.ok = Some(r.is_ok());
    }
    r
}

fn serve(mut s: TcpStream, sv: &Server) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut rd = BufReader::with_capacity(64 * 1024, s.try_clone()?);
    let mut line = String::new();
    let mut size = None;
    {
        let mut head = rd.by_ref().take(16_384);
        head.read_line(&mut line)?;
        loop {
            let mut h = String::new();
            if head.read_line(&mut h)? == 0 || h.trim().is_empty() {
                break;
            }
            if let Some((k, v)) = h.split_once(':') {
                if k.eq_ignore_ascii_case("content-length") {
                    size = v.trim().parse::<u64>().ok();
                }
            }
        }
    }
    let files = sv.files.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let name = |p: &PathBuf| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let plain = |s: &mut TcpStream, code: &str| write!(s, "HTTP/1.1 {code}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let r = route(line.trim_end(), &sv.tok, files.len());
    if r != Route::No {
        let mut f = sv.flow();
        (f.seen, f.last) = (true, Instant::now());
        drop(f);
        (sv.notify)(None);
    }
    match r {
        Route::List => {
            let b = page(&files.iter().map(name).collect::<Vec<_>>());
            write!(s, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}", b.len())
        }
        Route::File(i) => match std::fs::File::open(&files[i]) {
            Ok(mut f) => {
                let len = f.metadata()?.len();
                write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {len}\r\nContent-Disposition: attachment; filename*=UTF-8''{}\r\nConnection: close\r\n\r\n", percent(&name(&files[i])))?;
                pump(&mut f, &mut s, sv, name(&files[i]), false, len)
            }
            Err(_) => plain(&mut s, "410 Gone"),
        },
        Route::Take(n) => {
            let Some(total) = size else { return plain(&mut s, "411 Length Required") };
            // A phone may doze off for a moment.
            s.set_read_timeout(Some(Duration::from_secs(60)))?;
            match take(&mut rd, sv, &n, total) {
                Ok(p) => {
                    (sv.notify)(Some(p));
                    plain(&mut s, "200 OK")
                }
                Err(_) => {
                    (sv.notify)(None);
                    plain(&mut s, "500 Not Saved")
                }
            }
        }
        Route::No => plain(&mut s, "404 Not Found"),
    }
}

/// Turns what the user typed into a web address.
pub fn tidy_url(s: &str) -> Option<String> {
    let s = s.trim();
    let u = if s.contains("://") { s.to_string() } else { format!("https://{s}") };
    let host = u.strip_prefix("https://").or(u.strip_prefix("http://"))?.split(['/', '?', '#']).next()?;
    (host.contains('.') && !host.contains(char::is_whitespace) && host.len() > 3).then_some(u)
}
pub fn site_name(u: &str) -> String {
    let host = u.split("://").nth(1).unwrap_or(u).split(['/', '?', '#']).next().unwrap_or(u);
    let host = host.strip_prefix("www.").unwrap_or(host);
    let mut c = host.split('.').next().unwrap_or(host).chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_secret_path_and_listed_files_are_served() {
        assert_eq!(route("GET /abc/ HTTP/1.1", "abc", 2), Route::List);
        assert_eq!(route("GET /abc/1 HTTP/1.1", "abc", 2), Route::File(1));
        for l in ["GET / HTTP/1.1", "GET /abc/2 HTTP/1.1", "GET /abc/../x HTTP/1.1", "GET /abcd HTTP/1.1", "POST /abc/ HTTP/1.1", "PUT /abc/ HTTP/1.1", "PUT /abc/up/ HTTP/1.1", "PUT /abd/up/x HTTP/1.1", ""] {
            assert_eq!(route(l, "abc", 2), Route::No, "{l}");
        }
    }

    #[test]
    fn hostile_names_are_escaped() {
        let p = page(&["<img src=x onerror=\"a\">&.png".into()]);
        assert!(p.contains("&lt;img src=x onerror=&quot;a&quot;&gt;&amp;.png"));
        assert_eq!(percent("a\r\nb é.png"), "a%0D%0Ab%20%C3%A9.png");
    }

    #[test]
    fn names_from_a_phone_stay_in_the_folder() {
        for (a, b) in [
            ("IMG_1.HEIC", "IMG_1.HEIC"),
            ("../../Windows/evil.exe", "evil.exe"),
            (r"..\..\evil.exe", "evil.exe"),
            ("C:x.txt", "C_x.txt"),
            ("a.txt:hidden", "a.txt_hidden"),
            ("con.txt", "_con.txt"),
            ("COM1", "_COM1"),
            ("..", "file"),
            ("", "file"),
            ("name. . ", "name"),
            ("a\r\nb.png", "a__b.png"),
            ("zdjęcie 1.jpg", "zdjęcie 1.jpg"),
        ] {
            assert_eq!(safe_name(a), b, "{a:?}");
        }
        assert_eq!(safe_name(&format!("{}.jpg", "ą".repeat(400))).chars().count(), 124);
        assert_eq!(route("PUT /abc/up/..%2F..%5Ca%20b.txt HTTP/1.1", "abc", 0), Route::Take("a b.txt".into()));
        assert_eq!(unpercent("100%.txt%4"), "100%.txt%4");
    }

    /// Sends a request and returns the whole reply.
    fn ask(addr: &str, head: String, body: &[u8]) -> String {
        let mut c = TcpStream::connect(addr).unwrap();
        c.write_all(head.as_bytes()).unwrap();
        c.write_all(body).unwrap();
        let mut o = vec![];
        let _ = c.read_to_end(&mut o);
        String::from_utf8_lossy(&o).into_owned()
    }

    #[test]
    fn share_works_both_ways_then_stops() {
        let dir = std::env::temp_dir().join(format!("island-share-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("out.txt");
        std::fs::write(&f, "hello phone").unwrap();
        let got = Arc::new(Mutex::new(vec![]));
        let g = got.clone();
        let Some(s) = share(vec![f], dir.join("in"), Box::new(move |p| g.lock().unwrap().extend(p))) else { return };
        let addr = s.url.split('/').nth(2).unwrap().to_string();
        let path = s.url.split_once(&addr).unwrap().1.to_string();
        assert_eq!(path.len(), 34);
        assert!(s.waiting() && !s.seen());
        assert!(ask(&addr, "GET / HTTP/1.1\r\n\r\n".into(), b"").starts_with("HTTP/1.1 404"));
        assert!(!s.seen(), "a stranger does not count as the phone");
        assert!(ask(&addr, format!("GET {path} HTTP/1.1\r\n\r\n"), b"").contains("out.txt"));
        assert!(s.seen() && !s.waiting());
        assert!(ask(&addr, format!("GET {path}0 HTTP/1.1\r\n\r\n"), b"").ends_with("\r\n\r\nhello phone"));

        // The same name twice keeps both files. Bigger than any buffer on the way.
        let big: Vec<u8> = (0..700_000u32).map(|i| (i * 31 >> 3) as u8).collect();
        for _ in 0..2 {
            let head = format!("PUT {path}up/photo%201.jpg HTTP/1.1\r\ncontent-length: {}\r\n\r\n", big.len());
            assert!(ask(&addr, head, &big).starts_with("HTTP/1.1 200"));
        }
        let got = got.lock().unwrap().clone();
        assert_eq!(got.len(), 2);
        assert_ne!(got[0], got[1]);
        assert!(got.iter().all(|p| std::fs::read(p).unwrap() == big));

        // Cut off half way: nothing is left behind.
        {
            let mut c = TcpStream::connect(&addr).unwrap();
            write!(c, "PUT {path}up/half.bin HTTP/1.1\r\nContent-Length: 1000\r\n\r\nabc").unwrap();
        }
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(std::fs::read_dir(dir.join("in")).unwrap().count(), 2);
        assert_eq!(s.moves().iter().map(|m| m.ok).collect::<Vec<_>>(), [Some(true), Some(true), Some(true), Some(false)]);
        assert_eq!(s.progress(), None);
        assert!(ask(&addr, format!("PUT {path}up/x HTTP/1.1\r\n\r\n"), b"").starts_with("HTTP/1.1 411"));

        drop(s);
        std::thread::sleep(Duration::from_millis(400));
        assert!(TcpStream::connect_timeout(&addr.parse().unwrap(), Duration::from_millis(500)).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn addresses() {
        assert_eq!(tidy_url("news.ycombinator.com").as_deref(), Some("https://news.ycombinator.com"));
        assert_eq!(tidy_url("hello"), None);
        assert_eq!(tidy_url("file:///C:/x.y"), None);
        assert_eq!(tidy_url("javascript://a.b"), None);
        assert_eq!(site_name("https://www.youtube.com/x"), "Youtube");
    }


    #[test]
    fn weather_reply() {
        let v: Value = serde_json::from_str(r#"{"current":{"temperature_2m":19.6,"weather_code":0,"is_day":1},"daily":{"temperature_2m_max":[20.4],"temperature_2m_min":[15.0],"sunrise":["2026-12-23T08:04"],"sunset":["2026-12-23T15:53"]},"utc_offset_seconds":3600}"#).unwrap();
        assert_eq!(weather(&v, "London".into(), "GB".into()), Some(Weather { temp: 19.6, hi: 20.4, lo: 15.0, code: 0, day: true, place: "London".into(), country: "GB".into(), offset: 3600, sun: (484, 953) }));
        assert_eq!(sun(&Value::Null, true), (-9000, 9000));
        assert_eq!(weather(&Value::Null, "x".into(), String::new()), None);
    }

    /// Needs the internet: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn live_weather() {
        let w = fetch("São Paulo", &mut None).unwrap();
        assert_eq!(w.country, "BR");
        assert!(w.temp > -90.0 && w.lo <= w.hi && !w.place.is_empty(), "{w:?}");
        assert_eq!(fetch("zzqqxxyy", &mut None), Err("City not found".into()));
    }
}
