//! Files from one computer to another on the same network, by Wi-Fi or cable, both with Dynamic Notch.
//!
//! Off until somebody switches it on. Then a computer answers others that look for it, by name, and takes files
//! only after its person has said yes, each time. Nothing goes through the internet: other addresses are refused.

use crate::net::{safe_name, token, Move};
use crate::state::*;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Where computers listen for others looking for them.
const PORT: u16 = 47_873;
/// How long somebody has to answer.
const PATIENCE: Duration = Duration::from_secs(60);
/// Things offered at once, files in all their folders together, and how deep those may go.
const MOST: usize = 1000;
const MOST_INSIDE: usize = 50_000;
const DEEPEST: usize = 60;
/// Room for the names of all those.
const LONGEST: usize = 16 * 1024 * 1024;

pub enum Ask {
    On(bool),
    /// Look for other computers, while their list is on screen.
    Look(bool),
    Send(Peer, Vec<PathBuf>),
    /// To the files somebody offers.
    Answer(bool),
    /// Stops what is moving.
    Cancel,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Peer {
    pub id: String,
    pub name: String,
    pub at: SocketAddr,
    seen: Instant,
}
impl Peer {
    pub fn new(id: String, name: String, at: SocketAddr) -> Peer {
        Peer { id, name, at, seen: Instant::now() }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    /// Counts up, so that each is announced once.
    pub n: u64,
    pub from: String,
    /// Files and folders, as they will be called here.
    pub names: Vec<String>,
    /// How many of them are folders.
    pub folders: usize,
    pub size: u64,
}
/// What the notch shows of it.
#[derive(Default)]
pub struct Lan {
    pub me: String,
    pub peers: Vec<Peer>,
    pub offer: Option<Offer>,
    /// The other computer of what moves now or moved last, and the files.
    pub with: String,
    pub moves: Vec<Move>,
    /// Waiting for the other person's answer.
    pub asking: bool,
    /// What went wrong, for a few seconds.
    pub note: Option<(String, Instant)>,
}
impl Lan {
    pub fn progress(&self) -> Option<f32> {
        let (d, t) = self.moves.iter().fold((0, 0), |a, m| (a.0 + m.done, a.1 + m.total));
        self.moves.iter().any(|m| m.ok.is_none()).then(|| d as f32 / t.max(1) as f32)
    }
}

/// What two computers say to each other when one looks around: `DN1`, a question or an answer, the port, an id for
/// this run and the name.
fn hello(ask: bool, port: u16, id: &str, name: &str) -> String {
    format!("DN1 {} {port} {id} {name}", if ask { '?' } else { '!' })
}
fn heard(b: &[u8]) -> Option<(bool, u16, String, String)> {
    let s = std::str::from_utf8(b).ok()?;
    let mut p = s.splitn(5, ' ');
    if p.next()? != "DN1" {
        return None;
    }
    let ask = match p.next()? {
        "?" => true,
        "!" => false,
        _ => return None,
    };
    let port = p.next()?.parse().ok().filter(|p| *p > 0)?;
    let id = p.next().filter(|i| i.len() == 32 && i.bytes().all(|c| c.is_ascii_hexdigit()))?;
    Some((ask, port, id.into(), clean(p.next()?)))
}
/// A name from another computer, made safe to show.
fn clean(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_control() && !('\u{200B}'..='\u{200F}').contains(c) && !('\u{202A}'..='\u{202E}').contains(c) && !('\u{2066}'..='\u{2069}').contains(c)).take(32).collect();
    if s.trim().is_empty() { "A computer".into() } else { s.trim().into() }
}
/// An address on the network at home, not one on the internet.
fn local(a: IpAddr) -> bool {
    matches!(a, IpAddr::V4(a) if a.is_private() || a.is_link_local() || a.is_loopback())
}

/// For trials on one computer: nothing outside it can hear or reach this.
fn alone() -> bool {
    cfg!(debug_assertions) && std::env::var_os("NOTCH_ALONE").is_some()
}

#[derive(Serialize, Deserialize)]
struct Head {
    from: String,
    /// Files and their sizes. One in a folder is called `Folder/inner/file.txt`.
    files: Vec<(String, u64)>,
    /// Every folder, so that empty ones arrive as well.
    #[serde(default)]
    dirs: Vec<String>,
}

/// A file, or a folder with all that is in it, on its way.
#[derive(Debug, PartialEq)]
struct Whole {
    name: String,
    folder: bool,
    /// Files in it, and their size together.
    files: usize,
    size: u64,
}
impl Whole {
    fn shown(&self) -> String {
        match self.files {
            _ if !self.folder => self.name.clone(),
            1 => format!("{} (1 file)", self.name),
            n => format!("{} ({n} files)", self.name),
        }
    }
    fn moves(all: &[Whole], incoming: bool) -> Vec<Move> {
        all.iter().map(|w| Move { name: w.name.clone(), incoming, done: 0, total: w.size, ok: None }).collect()
    }
}

/// What another computer wants to send, with every name made safe: nothing can point outside its own folder.
#[derive(Default)]
struct Plan {
    all: Vec<Whole>,
    /// Which of `all` each file belongs to, and its place in that folder. Empty for a file on its own.
    files: Vec<(usize, PathBuf)>,
    dirs: Vec<(usize, PathBuf)>,
}
impl Plan {
    /// None for more than is allowed.
    fn new(h: &Head) -> Option<Plan> {
        let mut p = Plan::default();
        let mut known = std::collections::HashMap::new();
        if h.files.len() + h.dirs.len() > MOST_INSIDE {
            return None;
        }
        for (name, size) in h.dirs.iter().map(|d| (d, None)).chain(h.files.iter().map(|f| (&f.0, Some(f.1)))) {
            let parts: Vec<String> = name.split('/').filter(|s| !matches!(s.trim(), "" | "." | "..")).map(safe_name).collect();
            if parts.len() > DEEPEST {
                return None;
            }
            let folder = size.is_none() || parts.len() > 1;
            let first = parts.first().cloned().unwrap_or_else(|| "file".into());
            let new = p.all.len();
            // Each file on its own stands for itself; what is in a folder belongs together.
            let at = if folder { *known.entry(first.to_lowercase()).or_insert(new) } else { new };
            if at == new {
                p.all.push(Whole { name: first, folder, files: 0, size: 0 });
            }
            let inner: PathBuf = parts.iter().skip(1).collect();
            match size {
                Some(n) => {
                    p.all[at].files += 1;
                    p.all[at].size = p.all[at].size.checked_add(n)?;
                    p.files.push((at, inner));
                }
                None => p.dirs.push((at, inner)),
            }
        }
        (!p.all.is_empty() && p.all.len() <= MOST).then_some(p)
    }
}
/// A folder that is still arriving. It goes away again unless it was kept.
struct Arriving(PathBuf);
impl Drop for Arriving {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

/// A file to send, and which of the things on the list it belongs to.
struct Part {
    path: PathBuf,
    name: String,
    len: u64,
    of: usize,
}
/// Everything in these files and folders. Links are left out: they could lead anywhere, even round in a circle.
fn gather(files: &[PathBuf]) -> Result<(Vec<Whole>, Vec<Part>, Vec<String>), String> {
    fn walk(path: &Path, name: String, of: usize, deep: usize, parts: &mut Vec<Part>, dirs: &mut Vec<String>) -> Result<(), String> {
        let bad = |_| format!("Could not read everything in {name}.");
        if parts.len() + dirs.len() >= MOST_INSIDE || deep >= DEEPEST {
            return Err(format!("More than {MOST_INSIDE} files. Pack the folder with the box button first."));
        }
        dirs.push(name.clone());
        for f in std::fs::read_dir(path).map_err(bad)? {
            let f = f.map_err(bad)?;
            let m = f.metadata().map_err(bad)?;
            let inner = format!("{name}/{}", f.file_name().to_string_lossy());
            if m.file_type().is_symlink() {
            } else if m.is_dir() {
                walk(&f.path(), inner, of, deep + 1, parts, dirs)?;
            } else {
                parts.push(Part { path: f.path(), name: inner, len: m.len(), of });
            }
        }
        Ok(())
    }
    let (mut all, mut parts, mut dirs) = (vec![], vec![], vec![]);
    let mut taken = std::collections::HashSet::new();
    for p in files.iter().take(MOST) {
        let first = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if p.is_dir() {
            // A whole drive has no name of its own.
            let first = if first.is_empty() { "Drive".into() } else { first };
            // Folders of the same name must not run together over there.
            let mut name = first.clone();
            for n in 2.. {
                if taken.insert(name.to_lowercase()) {
                    break;
                }
                name = format!("{first} ({n})");
            }
            let from = parts.len();
            walk(p, name.clone(), all.len(), 1, &mut parts, &mut dirs)?;
            all.push(Whole { name, folder: true, files: parts.len() - from, size: parts[from..].iter().map(|p| p.len).sum() });
        } else if let Some(len) = File::open(p).and_then(|f| f.metadata()).ok().filter(|m| m.is_file()).map(|m| m.len()) {
            parts.push(Part { path: p.clone(), name: first.clone(), len, of: all.len() });
            all.push(Whole { name: first, folder: false, files: 1, size: len });
        }
    }
    Ok((all, parts, dirs))
}

/// One computer taking part. Runs until `stop`.
struct Node {
    hub: Arc<Hub>,
    id: String,
    name: String,
    port: u16,
    inbox: PathBuf,
    stop: AtomicBool,
    look: AtomicBool,
    /// One transfer at a time.
    busy: AtomicBool,
    cancel: AtomicBool,
    answer: Mutex<Option<Sender<bool>>>,
}
/// Frees the computer for the next transfer, however this one ends.
struct Turn<'a>(&'a Node);
impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.busy.store(false, Relaxed);
    }
}
impl Node {
    fn show(&self, f: impl FnOnce(&mut Lan)) {
        f(&mut self.hub.lock().lan);
        self.hub.wake();
    }
    fn turn(&self) -> Option<Turn<'_>> {
        let free = !self.busy.swap(true, Relaxed);
        free.then(|| {
            self.cancel.store(false, Relaxed);
            Turn(self)
        })
    }
    fn over(&self) -> bool {
        self.stop.load(Relaxed) || self.cancel.load(Relaxed)
    }
}

/// Reads one short line, waiting in small steps so that it can be given up.
fn line(rd: &mut impl BufRead, most: usize, until: Instant, over: impl Fn() -> bool) -> std::io::Result<String> {
    let mut out = vec![];
    loop {
        let (n, end) = match rd.fill_buf() {
            Ok([]) => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(b) => {
                let end = b.iter().position(|c| *c == b'\n');
                let n = end.map_or(b.len(), |i| i + 1);
                out.extend_from_slice(&b[..n]);
                (n, end.is_some())
            }
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => (0, false),
            Err(e) => return Err(e),
        };
        rd.consume(n);
        if end {
            return String::from_utf8(out).map(|s| s.trim_end().into()).map_err(|_| ErrorKind::InvalidData.into());
        }
        if out.len() > most || over() || Instant::now() > until {
            return Err(ErrorKind::TimedOut.into());
        }
    }
}

/// How far the thing numbered `i` is. A folder's files add up.
struct Gauge {
    i: usize,
    done: u64,
    told: Instant,
}
/// Moves exactly `total` bytes, telling the notch how far it is.
fn copy(node: &Node, g: &mut Gauge, from: &mut impl Read, to: &mut impl Write, total: u64) -> std::io::Result<()> {
    let mut buf = vec![0u8; total.clamp(1, 256 * 1024) as usize];
    let (mut done, mut heard) = (0, Instant::now());
    while done < total {
        if node.over() {
            return Err(ErrorKind::Interrupted.into());
        }
        let want = buf.len().min((total - done) as usize);
        match from.read(&mut buf[..want]) {
            Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(n) => {
                to.write_all(&buf[..n])?;
                done += n as u64;
                g.done += n as u64;
                heard = Instant::now();
            }
            // The other one may doze off for a moment.
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) && heard.elapsed() < Duration::from_secs(30) => {}
            Err(e) => return Err(e),
        }
        if g.told.elapsed() > Duration::from_millis(150) {
            g.told = Instant::now();
            node.show(|l| {
                if let Some(m) = l.moves.get_mut(g.i) {
                    m.done = g.done;
                }
            });
        }
    }
    to.flush()
}
/// Marks a file as arrived, or everything that is left as stopped.
fn mark(node: &Node, i: usize, ok: bool) {
    node.show(|l| {
        if ok {
            if let Some(m) = l.moves.get_mut(i) {
                (m.done, m.ok) = (m.total, Some(true));
            }
        } else {
            l.moves.iter_mut().filter(|m| m.ok.is_none()).for_each(|m| m.ok = Some(false));
        }
    });
}

/// Somebody has connected to send files.
fn take(node: &Node, s: TcpStream) -> std::io::Result<()> {
    if !local(s.peer_addr()?.ip()) {
        return Ok(());
    }
    s.set_nonblocking(false)?;
    s.set_read_timeout(Some(Duration::from_millis(250)))?;
    s.set_write_timeout(Some(Duration::from_secs(20)))?;
    let mut out = s.try_clone()?;
    let mut rd = BufReader::with_capacity(256 * 1024, s.try_clone()?);
    let head: Head = serde_json::from_str(&line(&mut rd, LONGEST, Instant::now() + Duration::from_secs(30), || node.stop.load(Relaxed))?)?;
    let Some(plan) = Plan::new(&head) else { return Ok(()) };
    let Some(size) = plan.all.iter().try_fold(0u64, |a, w| a.checked_add(w.size)) else { return Ok(()) };
    let Some(_turn) = node.turn() else { return out.write_all(b"busy\n") };
    let from = clean(&head.from);
    let names: Vec<String> = plan.all.iter().map(Whole::shown).collect();
    let folders = plan.all.iter().filter(|w| w.folder).count();
    let (tx, rx) = std::sync::mpsc::channel();
    *node.answer.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx);
    static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    node.show(|l| l.offer = Some(Offer { n: COUNT.fetch_add(1, Relaxed), from: from.clone(), names, folders, size }));
    let asked = Instant::now();
    let yes = loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(a) => break a,
            Err(RecvTimeoutError::Disconnected) => break false,
            Err(_) if node.stop.load(Relaxed) || asked.elapsed() > PATIENCE => break false,
            Err(_) => {}
        }
        // The sender may have thought better of it.
        if matches!(rd.fill_buf(), Ok([])) || matches!(rd.fill_buf(), Err(e) if !matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut)) {
            break false;
        }
    };
    *node.answer.lock().unwrap_or_else(|e| e.into_inner()) = None;
    node.show(|l| {
        l.offer = None;
        if yes {
            l.with = from.clone();
            l.moves = Whole::moves(&plan.all, true);
        }
    });
    if !yes {
        return out.write_all(b"no\n");
    }
    out.write_all(b"yes\n")?;
    std::fs::create_dir_all(&node.inbox)?;
    let r = receive(node, &mut rd, &head, &plan);
    if r.is_err() {
        mark(node, 0, false);
        return r;
    }
    out.write_all(b"done\n")
}
fn receive(node: &Node, rd: &mut impl Read, head: &Head, plan: &Plan) -> std::io::Result<()> {
    // Folders fill up under a passing name, and get their own once they are whole.
    let mut homes = vec![];
    for w in &plan.all {
        homes.push(Arriving(if w.folder { node.inbox.join(format!("{}.{}.part", w.name, &token()[..8])) } else { PathBuf::new() }));
        if w.folder {
            std::fs::create_dir_all(&homes.last().unwrap().0)?;
        }
    }
    for (at, inner) in &plan.dirs {
        std::fs::create_dir_all(homes[*at].0.join(inner))?;
    }
    let mut left: Vec<usize> = plan.all.iter().map(|w| w.files).collect();
    let mut gauges: Vec<Gauge> = (0..left.len()).map(|i| Gauge { i, done: 0, told: Instant::now() }).collect();
    let arrived = |i: usize, p: PathBuf| {
        mark(node, i, true);
        node.hub.lock().picked.push((Pick::Got, vec![p]));
        node.hub.wake();
    };
    let settle = |i: usize, home: &mut Arriving| -> std::io::Result<()> {
        let to = crate::shell::free_name(&node.inbox, Path::new(&plan.all[i].name));
        // A virus scanner may still be looking at the last file.
        for n in 0.. {
            match std::fs::rename(&home.0, &to) {
                Ok(()) => break,
                Err(e) if n >= 20 => return Err(e),
                Err(_) => std::thread::sleep(Duration::from_millis(150)),
            }
        }
        home.0 = PathBuf::new();
        arrived(i, to);
        Ok(())
    };
    for i in (0..left.len()).filter(|i| plan.all[*i].files == 0) {
        settle(i, &mut homes[i])?;
    }
    for ((at, inner), (_, total)) in plan.files.iter().zip(&head.files) {
        let (at, w) = (*at, &plan.all[*at]);
        if !w.folder {
            arrived(at, save(node, &mut gauges[at], rd, &w.name, *total)?);
            continue;
        }
        let to = homes[at].0.join(inner);
        let dir = to.parent().unwrap_or(&homes[at].0).to_path_buf();
        std::fs::create_dir_all(&dir)?;
        // Two names can become the same once they are made safe.
        let to = crate::shell::free_name(&dir, &to);
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&to)?;
        copy(node, &mut gauges[at], rd, &mut f, *total)?;
        drop(f);
        from_outside(&to);
        left[at] -= 1;
        if left[at] == 0 {
            settle(at, &mut homes[at])?;
        }
    }
    Ok(())
}
/// Windows then asks before it runs a program that came this way, as with a download.
fn from_outside(p: &Path) {
    let mut mark = p.as_os_str().to_owned();
    mark.push(":Zone.Identifier");
    let _ = std::fs::write(mark, "[ZoneTransfer]\r\nZoneId=3\r\n");
}
/// Receives one file under a passing name, then gives it its own.
fn save(node: &Node, g: &mut Gauge, rd: &mut impl Read, name: &str, total: u64) -> std::io::Result<PathBuf> {
    let part = node.inbox.join(format!("{name}.{}.part", &token()[..8]));
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&part)?;
    let r = copy(node, g, rd, &mut f, total).and_then(|_| {
        drop(f);
        let to = crate::shell::free_name(&node.inbox, Path::new(name));
        std::fs::rename(&part, &to)?;
        from_outside(&to);
        Ok(to)
    });
    if r.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    r
}

/// Offers files to another computer, and sends them once its person agrees. `Err` says what went wrong.
fn give(node: &Node, to: &Peer, files: Vec<PathBuf>) -> Result<(), String> {
    let Some(_turn) = node.turn() else { return Err("Another transfer is still running.".into()) };
    let (all, parts, dirs) = gather(&files)?;
    if all.is_empty() {
        return Err("There is nothing on the shelf that could be sent.".into());
    }
    let lost = |_| format!("Could not reach {}. Is it still on the same network?", to.name);
    let s = TcpStream::connect_timeout(&to.at, Duration::from_secs(5)).map_err(lost)?;
    s.set_read_timeout(Some(Duration::from_millis(250))).map_err(lost)?;
    s.set_write_timeout(Some(Duration::from_secs(30))).map_err(lost)?;
    let mut out = s.try_clone().map_err(lost)?;
    let mut rd = BufReader::new(s);
    let head = Head { from: node.name.clone(), files: parts.iter().map(|f| (f.name.clone(), f.len)).collect(), dirs };
    let head = serde_json::to_string(&head).unwrap_or_default();
    if head.len() >= LONGEST {
        return Err("Too many files at once. Pack the folder with the box button first.".into());
    }
    out.write_all(format!("{head}\n").as_bytes()).map_err(lost)?;
    node.show(|l| {
        (l.asking, l.with) = (true, to.name.clone());
        l.moves.clear();
    });
    let said = line(&mut rd, 64, Instant::now() + PATIENCE + Duration::from_secs(10), || node.over());
    node.show(|l| l.asking = false);
    match said.as_deref() {
        Ok("yes") => {}
        Ok("busy") => return Err(format!("{} is busy with another transfer.", to.name)),
        Ok(_) => return Err(format!("{} did not take them.", to.name)),
        Err(_) if node.over() => return Ok(()),
        Err(_) => return Err(format!("{} did not answer.", to.name)),
    }
    node.show(|l| l.moves = Whole::moves(&all, false));
    let n = all.len();
    let mut g = Gauge { i: 0, done: 0, told: Instant::now() };
    for p in &parts {
        if p.of != g.i {
            (g.i..p.of).for_each(|i| mark(node, i, true));
            (g.i, g.done) = (p.of, 0);
        }
        let sent = File::open(&p.path).map_err(|_| true).and_then(|mut f| copy(node, &mut g, &mut f, &mut out, p.len).map_err(|e| e.kind() == ErrorKind::UnexpectedEof));
        if let Err(here) = sent {
            mark(node, 0, false);
            return match here {
                _ if node.over() => Ok(()),
                true => Err(format!("Could not read {}.", p.name)),
                false => Err(format!("The connection to {} broke off.", to.name)),
            };
        }
    }
    // The last one only counts once the other computer has everything.
    (0..n - 1).for_each(|i| mark(node, i, true));
    let whole = line(&mut rd, 64, Instant::now() + Duration::from_secs(60), || node.over()).is_ok_and(|s| s == "done");
    mark(node, n - 1, whole);
    if whole || node.over() { Ok(()) } else { Err(format!("{} could not save everything.", to.name)) }
}

/// This computer's address on every network it is part of, and where all of that network listens. Two computers on a
/// hub without a router give themselves addresses, which count as well.
fn networks() -> Vec<(Ipv4Addr, Ipv4Addr)> {
    use windows::Win32::NetworkManagement::IpHelper::*;
    use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    use windows::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};
    let mut out = vec![];
    // Whole records at the front need this alignment.
    let mut buf = vec![0u64; 4096];
    unsafe {
        let how = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
        for _ in 0..3 {
            let mut size = (buf.len() * 8) as u32;
            let first = buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH;
            match GetAdaptersAddresses(AF_INET.0 as u32, how, None, Some(first), &mut size) {
                0 => {
                    let mut a = first as *const IP_ADAPTER_ADDRESSES_LH;
                    while let Some(n) = a.as_ref() {
                        let mut u = if n.OperStatus == IfOperStatusUp { n.FirstUnicastAddress as *const IP_ADAPTER_UNICAST_ADDRESS_LH } else { std::ptr::null() };
                        while let Some(x) = u.as_ref() {
                            if let Some(s) = (x.Address.lpSockaddr as *const SOCKADDR_IN).as_ref().filter(|s| s.sin_family == AF_INET) {
                                out.push((Ipv4Addr::from(u32::from_be(s.sin_addr.S_un.S_addr)), x.OnLinkPrefixLength));
                            }
                            u = x.Next;
                        }
                        a = n.Next;
                    }
                    break;
                }
                // It says how much room it needs.
                111 => buf = vec![0u64; size as usize / 8 + 512],
                _ => break,
            }
        }
    }
    out.retain(|(a, n)| local((*a).into()) && !a.is_loopback() && *n < 31);
    out.into_iter().map(|(a, n)| (a, everyone(a, n))).collect()
}
/// The address that reaches everybody in a network this large.
fn everyone(a: Ipv4Addr, prefix: u8) -> Ipv4Addr {
    Ipv4Addr::from(u32::from(a) | u32::MAX.checked_shr(prefix as u32).unwrap_or(0))
}

/// Answers others who look for computers, and looks for them while the list is open. One ear for each network.
fn beacon(node: &Node) {
    let mut ears: Vec<(Ipv4Addr, Ipv4Addr, UdpSocket)> = vec![];
    let (mut checked, mut asked) = (None::<Instant>, None::<Instant>);
    while !node.stop.load(Relaxed) {
        // Cables get plugged in, and Wi-Fi changes.
        if checked.is_none_or(|t| t.elapsed() > Duration::from_secs(5)) {
            checked = Some(Instant::now());
            let now = if alone() { vec![(Ipv4Addr::LOCALHOST, Ipv4Addr::LOCALHOST)] } else { networks() };
            ears.retain(|e| now.contains(&(e.0, e.1)));
            for (ip, all) in now {
                if !ears.iter().any(|e| e.0 == ip) {
                    if let Ok(s) = UdpSocket::bind((ip, PORT)) {
                        if s.set_broadcast(true).is_ok() {
                            ears.push((ip, all, s));
                            asked = None;
                        }
                    }
                }
            }
            // They take turns, which wakes the processor no more often than one would.
            let each = Duration::from_millis(400 / ears.len().max(1) as u64).max(Duration::from_millis(40));
            ears.retain(|e| e.2.set_read_timeout(Some(each)).is_ok());
        }
        if ears.is_empty() {
            std::thread::sleep(Duration::from_millis(500));
        }
        if !node.look.load(Relaxed) {
            asked = None;
        } else if asked.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
            asked = Some(Instant::now());
            for (_, all, s) in &ears {
                let _ = s.send_to(hello(true, node.port, &node.id, &node.name).as_bytes(), (*all, PORT));
            }
            node.show(|l| l.peers.retain(|p| p.seen.elapsed() < Duration::from_secs(8)));
        }
        for (_, _, s) in &ears {
            let mut buf = [0u8; 512];
            match s.recv_from(&mut buf) {
                Ok((n, from)) => meet(node, s, &buf[..n], from),
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                Err(_) => std::thread::sleep(Duration::from_millis(100)),
            }
        }
    }
}
fn meet(node: &Node, s: &UdpSocket, said: &[u8], from: SocketAddr) {
    let Some((ask, port, id, name)) = heard(said).filter(|h| h.2 != node.id && local(from.ip())) else { return };
    if ask {
        let _ = s.send_to(hello(false, node.port, &node.id, &node.name).as_bytes(), from);
    }
    let p = Peer::new(id, name, SocketAddr::new(from.ip(), port));
    node.show(|l| match l.peers.iter().position(|o| o.id == p.id) {
        Some(i) => l.peers[i] = p,
        None if l.peers.len() < 40 => {
            l.peers.push(p);
            l.peers.sort_by_key(|p| (p.name.to_lowercase(), p.id.clone()));
        }
        None => {}
    });
}

/// Opens the door for files. The listener needs its port before anybody hears of it.
fn node(hub: Arc<Hub>, name: String, inbox: PathBuf, on: &str) -> std::io::Result<Arc<Node>> {
    let l = TcpListener::bind((on, 0))?;
    l.set_nonblocking(true)?;
    let n = Arc::new(Node { hub, id: token(), name, port: l.local_addr()?.port(), inbox, stop: AtomicBool::new(false), look: AtomicBool::new(false), busy: AtomicBool::new(false), cancel: AtomicBool::new(false), answer: Mutex::new(None) });
    let me = n.clone();
    std::thread::Builder::new().name("lan files".into()).spawn(move || {
        while !me.stop.load(Relaxed) {
            match l.accept() {
                Ok((s, _)) => {
                    let me = me.clone();
                    std::thread::spawn(move || {
                        let _ = take(&me, s);
                    });
                }
                Err(_) => std::thread::sleep(Duration::from_millis(200)),
            }
        }
    })?;
    Ok(n)
}

pub fn run(hub: Arc<Hub>, rx: Receiver<Ask>) {
    let name = clean(&std::env::var("COMPUTERNAME").unwrap_or_default());
    hub.lock().lan.me = name.clone();
    let mut here: Option<Arc<Node>> = None;
    for a in rx {
        match (a, &here) {
            (Ask::On(true), None) => match node(hub.clone(), name.clone(), crate::shell::downloads(), if alone() { "127.0.0.1" } else { "0.0.0.0" }) {
                Ok(n) => {
                    let b = n.clone();
                    let _ = std::thread::Builder::new().name("lan".into()).spawn(move || beacon(&b));
                    here = Some(n);
                }
                Err(_) => hub.lock().lan.note = Some(("Windows did not allow it to listen on the network.".into(), Instant::now())),
            },
            (Ask::On(false), Some(n)) => {
                n.stop.store(true, Relaxed);
                here = None;
                let l = &mut hub.lock().lan;
                l.peers.clear();
                (l.offer, l.asking) = (None, false);
            }
            (Ask::Look(on), Some(n)) => n.look.store(on, Relaxed),
            (Ask::Answer(yes), Some(n)) => {
                if let Some(t) = n.answer.lock().unwrap_or_else(|e| e.into_inner()).take() {
                    let _ = t.send(yes);
                }
            }
            (Ask::Cancel, Some(n)) => n.cancel.store(true, Relaxed),
            (Ask::Send(to, files), Some(n)) => {
                let n = n.clone();
                std::thread::spawn(move || {
                    if let Err(e) = give(&n, &to, files) {
                        n.show(|l| {
                            l.asking = false;
                            l.note = Some((e, Instant::now()));
                        });
                    }
                });
            }
            _ => {}
        }
        hub.wake();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc(name: &str, dir: &Path) -> Arc<Node> {
        node(Hub::new(), name.into(), dir.join(name), "127.0.0.1").unwrap()
    }
    fn peer(n: &Node) -> Peer {
        Peer::new(n.id.clone(), n.name.clone(), ([127, 0, 0, 1], n.port).into())
    }
    /// Waits for the question on that computer and answers it.
    fn answer(n: &Arc<Node>, yes: bool) -> std::thread::JoinHandle<Offer> {
        let n = n.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(10));
            let o = n.hub.lock().lan.offer.clone();
            if let (Some(o), Some(t)) = (o, n.answer.lock().unwrap().take()) {
                t.send(yes).unwrap();
                return o;
            }
        })
    }
    fn folder(s: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("notch-lan-{s}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn files_arrive_whole_after_a_yes() {
        let d = folder("yes");
        let (a, b) = (pc("a", &d), pc("b", &d));
        let big: Vec<u8> = (0..3_000_000u32).map(|i| (i * 7 % 251) as u8).collect();
        for (n, c) in [("one.bin", &big[..]), ("empty.txt", b""), ("żółć.txt", b"hello")] {
            std::fs::write(d.join(n), c).unwrap();
        }
        std::fs::create_dir_all(d.join("b")).unwrap();
        std::fs::write(d.join("b").join("one.bin"), "was here first").unwrap();
        let t = answer(&b, true);
        give(&a, &peer(&b), ["one.bin", "empty.txt", "żółć.txt", "missing"].map(|n| d.join(n)).to_vec()).unwrap();
        let o = t.join().unwrap();
        assert_eq!((o.from.as_str(), o.names.len(), o.size), ("a", 3, 3_000_005));
        let got: Vec<PathBuf> = b.hub.lock().picked.iter().flat_map(|p| p.1.clone()).collect();
        assert_eq!(got.len(), 3);
        assert_eq!(std::fs::read(&got[0]).unwrap(), big);
        assert_eq!(std::fs::read(d.join("b").join("one.bin")).unwrap(), b"was here first", "nothing is overwritten");
        assert_eq!(std::fs::read(&got[2]).unwrap(), b"hello");
        for n in [&a, &b] {
            assert!(n.hub.lock().lan.moves.iter().all(|m| m.ok == Some(true) && m.done == m.total));
            assert!(!n.busy.load(Relaxed) || n.id == b.id, "ready for the next");
        }
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn whole_folders_arrive_as_they_were() {
        let d = folder("dirs");
        let (a, b) = (pc("a", &d), pc("b", &d));
        for p in ["one/Trip/deep/deeper", "one/Trip/nothing here", "two/trip", "Empty", "b/Trip"] {
            std::fs::create_dir_all(d.join(p)).unwrap();
        }
        std::fs::write(d.join("one/Trip/deep/deeper/żółć.txt"), "hello").unwrap();
        std::fs::write(d.join("one/Trip/none.txt"), "").unwrap();
        std::fs::write(d.join("two/trip/x.txt"), "other").unwrap();
        std::fs::write(d.join("solo.txt"), "solo").unwrap();
        for i in 0..300 {
            std::fs::write(d.join(format!("one/Trip/{i}.bin")), vec![i as u8; 500]).unwrap();
        }
        let t = answer(&b, true);
        give(&a, &peer(&b), ["one/Trip", "solo.txt", "Empty", "two/trip"].map(|n| d.join(n)).to_vec()).unwrap();
        let o = t.join().unwrap();
        assert_eq!((o.folders, o.size), (3, 150_014));
        assert_eq!(o.names, ["Trip (302 files)", "Empty (0 files)", "trip (2) (1 file)", "solo.txt"]);
        let at = d.join("b/Trip (2)");
        assert_eq!(std::fs::read(at.join("deep/deeper/żółć.txt")).unwrap(), b"hello", "beside the Trip that was there");
        assert_eq!(std::fs::read(at.join("299.bin")).unwrap(), vec![43u8; 500]);
        assert!(at.join("nothing here").is_dir() && at.join("none.txt").is_file() && d.join("b/Empty").is_dir());
        assert_eq!(std::fs::read_dir(d.join("b/Trip")).unwrap().count(), 0, "nothing is mixed in");
        let left: Vec<_> = std::fs::read_dir(d.join("b")).unwrap().flatten().map(|f| f.file_name().into_string().unwrap()).filter(|n| n.contains(".part")).collect();
        assert!(left.is_empty(), "{left:?}");
        // The shelf gets four things, not every file.
        assert_eq!(b.hub.lock().picked.len(), 4);
        for n in [&a, &b] {
            let l = &n.hub.lock().lan;
            assert!(l.moves.len() == 4 && l.moves.iter().all(|m| m.ok == Some(true) && m.done == m.total), "{:?}", l.moves);
        }
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_folder_cannot_reach_outside_itself() {
        let h = |files: &[&str], dirs: &[&str]| Head { from: "x".into(), files: files.iter().map(|f| (f.to_string(), 1)).collect(), dirs: dirs.iter().map(|d| d.to_string()).collect() };
        let p = Plan::new(&h(&["a/../../evil.exe", "/etc/x", "a/C:\\Windows\\y.dll", "a/b/CON", "../z.txt"], &["a/.. /..", ".."])).unwrap();
        for (_, f) in p.files.iter().chain(&p.dirs) {
            assert!(f.components().all(|c| matches!(c, std::path::Component::Normal(_))), "{f:?}");
        }
        assert_eq!(p.files[0].1, Path::new("evil.exe"));
        assert_eq!(p.files[2].1, Path::new("y.dll"));
        assert_eq!(p.files[3].1, Path::new("b/_CON"));
        assert!(p.all.iter().all(|w| !w.name.contains(['/', '\\', ':'])));
        assert!(Plan::new(&h(&[], &[])).is_none() && Plan::new(&h(&[&"a/".repeat(80)], &[])).is_none());
        // Sizes that do not fit are refused.
        assert!(Plan::new(&Head { from: "x".into(), files: vec![("a/1".into(), u64::MAX), ("a/2".into(), 1)], dirs: vec![] }).is_none());
    }

    #[test]
    fn half_a_folder_is_not_kept() {
        let d = folder("half");
        let b = pc("b", &d);
        let t = answer(&b, true);
        let mut s = TcpStream::connect(("127.0.0.1", b.port)).unwrap();
        s.write_all(b"{\"from\":\"x\",\"files\":[[\"F/1\",3],[\"F/2\",3]],\"dirs\":[\"F\"]}\n").unwrap();
        t.join().unwrap();
        s.write_all(b"abcd").unwrap();
        std::thread::sleep(Duration::from_millis(400));
        drop(s);
        let at = Instant::now();
        while b.hub.lock().lan.moves.first().is_none_or(|m| m.ok.is_none()) {
            assert!(at.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(std::fs::read_dir(d.join("b")).unwrap().count(), 0);
        assert!(b.hub.lock().picked.is_empty());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn nothing_arrives_after_a_no() {
        let d = folder("no");
        let (a, b) = (pc("a", &d), pc("b", &d));
        std::fs::write(d.join("x.txt"), "secret").unwrap();
        let t = answer(&b, false);
        assert!(give(&a, &peer(&b), vec![d.join("x.txt")]).unwrap_err().contains("did not take"));
        t.join().unwrap();
        assert!(!d.join("b").exists() && b.hub.lock().picked.is_empty());
        // Busy with somebody else.
        b.busy.store(true, Relaxed);
        std::thread::sleep(Duration::from_millis(50));
        b.busy.store(true, Relaxed);
        assert!(give(&a, &peer(&b), vec![d.join("x.txt")]).unwrap_err().contains("busy"));
        b.stop.store(true, Relaxed);
        std::thread::sleep(Duration::from_millis(400));
        assert!(give(&a, &peer(&b), vec![d.join("x.txt")]).unwrap_err().contains("Could not reach"));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_sender_that_breaks_off_leaves_nothing_behind() {
        let d = folder("cut");
        let b = pc("b", &d);
        let t = answer(&b, true);
        let mut s = TcpStream::connect(("127.0.0.1", b.port)).unwrap();
        s.write_all(b"{\"from\":\"x\\u202e\",\"files\":[[\"..\\\\..\\\\evil.exe\",1000]]}\n").unwrap();
        let o = t.join().unwrap();
        assert_eq!((o.from.as_str(), o.names[0].as_str()), ("x", "evil.exe"), "names are cleaned");
        s.write_all(&[1; 100]).unwrap();
        drop(s);
        let at = Instant::now();
        while b.hub.lock().lan.moves.first().is_none_or(|m| m.ok.is_none()) {
            assert!(at.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(b.hub.lock().lan.moves[0].ok, Some(false));
        assert_eq!(std::fs::read_dir(d.join("b")).unwrap().count(), 0);
        // A question that is taken back goes away.
        let mut s = TcpStream::connect(("127.0.0.1", b.port)).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        s.write_all(b"{\"from\":\"x\",\"files\":[[\"a\",5]]}\n").unwrap();
        let wait = |some: bool| {
            let at = Instant::now();
            while b.hub.lock().lan.offer.is_some() != some {
                assert!(at.elapsed() < Duration::from_secs(5));
                std::thread::sleep(Duration::from_millis(20));
            }
        };
        wait(true);
        drop(s);
        wait(false);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn computers_find_each_other() {
        let d = folder("find");
        let (a, b) = (pc("a", &d), pc("b", &d));
        let (sa, sb) = (UdpSocket::bind("127.0.0.1:0").unwrap(), UdpSocket::bind("127.0.0.1:0").unwrap());
        let mut buf = [0; 512];
        sa.send_to(hello(true, a.port, &a.id, &a.name).as_bytes(), sb.local_addr().unwrap()).unwrap();
        let (n, from) = sb.recv_from(&mut buf).unwrap();
        meet(&b, &sb, &buf[..n], from);
        let (n, from) = sa.recv_from(&mut buf).unwrap();
        meet(&a, &sa, &buf[..n], from);
        assert_eq!(a.hub.lock().lan.peers[0].at.port(), b.port);
        assert_eq!(b.hub.lock().lan.peers[0].name, "a");
        // Its own voice does not count, nor does nonsense.
        meet(&a, &sa, hello(false, a.port, &a.id, "me").as_bytes(), from);
        for s in ["", "DN1", "DN1 ? 0 x y", "DN2 ? 5 0 a", "DN1 ? 99999 00000000000000000000000000000000 a"] {
            assert!(heard(s.as_bytes()).is_none(), "{s}");
        }
        assert_eq!(a.hub.lock().lan.peers.len(), 1);
        assert!(local([192, 168, 1, 4].into()) && !local([8, 8, 8, 8].into()));
        assert!(local([169, 254, 3, 4].into()), "a hub without a router");
        assert_eq!(everyone([192, 168, 1, 4].into(), 24), Ipv4Addr::new(192, 168, 1, 255));
        assert_eq!(everyone([169, 254, 3, 4].into(), 16), Ipv4Addr::new(169, 254, 255, 255));
        assert_eq!(clean("a\u{202E}\nb"), "ab");
        assert_eq!(clean("  "), "A computer");
        let _ = std::fs::remove_dir_all(d);
    }

    /// Prints what the real network lets through: this computer calls itself.
    #[test]
    #[ignore = "uses the network"]
    fn live_beacon() {
        let d = folder("live");
        let a = pc("a", &d);
        for (ip, all) in networks() {
            let s = UdpSocket::bind((ip, PORT)).unwrap();
            s.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
            let q = UdpSocket::bind((ip, 0)).unwrap();
            q.set_broadcast(true).unwrap();
            q.send_to(hello(true, a.port, &token(), "other").as_bytes(), (all, PORT)).unwrap();
            println!("own address {}, a call to everybody is heard: {}", if ip.is_link_local() { "given by itself" } else { "from a router" }, s.recv_from(&mut [0; 512]).is_ok());
        }
    }
}
