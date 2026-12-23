//! Whether OBS Studio is recording or live, over its own local WebSocket (obs-websocket 5).

use crate::state::Hub;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Error, ErrorKind, Read, Result, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};

/// One running output: how long it had run at a moment, and whether it is still counting.
#[derive(Clone, PartialEq, Debug)]
pub struct Run {
    ran: f64,
    at: Instant,
    pub paused: bool,
}
impl Run {
    pub fn sample(ran: f64) -> Option<Run> {
        Some(Run { ran, at: Instant::now(), paused: false })
    }
    pub fn secs(&self) -> f64 {
        self.ran + if self.paused { 0.0 } else { self.at.elapsed().as_secs_f64() }
    }
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Obs {
    pub rec: Option<Run>,
    pub live: Option<Run>,
}

fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { T[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    out
}
fn hash(s: &str) -> String {
    let mut out = [0u8; 32];
    let _ = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, s.as_bytes(), &mut out) };
    base64(&out)
}
/// OBS's challenge: proves the password without sending it.
fn answer(password: &str, salt: &str, challenge: &str) -> String {
    hash(&(hash(&format!("{password}{salt}")) + challenge))
}

struct Socket {
    rd: BufReader<TcpStream>,
    wr: TcpStream,
}
impl Socket {
    fn open(port: u16) -> Result<Socket> {
        let to = SocketAddr::from(([127, 0, 0, 1], port));
        let mut wr = TcpStream::connect_timeout(&to, Duration::from_millis(400))?;
        wr.set_read_timeout(Some(Duration::from_secs(5)))?;
        wr.set_write_timeout(Some(Duration::from_secs(5)))?;
        write!(wr, "GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: ZHluYW1pYy1pc2xhbmQhIQ==\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Protocol: obswebsocket.json\r\n\r\n")?;
        let mut rd = BufReader::with_capacity(1024, wr.try_clone()?);
        let mut first = String::new();
        rd.by_ref().take(4096).read_line(&mut first)?;
        if !first.contains(" 101 ") {
            return Err(ErrorKind::InvalidData.into());
        }
        loop {
            let mut l = String::new();
            if rd.by_ref().take(4096).read_line(&mut l)? == 0 {
                return Err(ErrorKind::UnexpectedEof.into());
            }
            if l.trim().is_empty() {
                return Ok(Socket { rd, wr });
            }
        }
    }
    fn send(&mut self, kind: u8, b: &[u8]) -> Result<()> {
        let mut f = vec![0x80 | kind];
        match b.len() {
            n @ 0..=125 => f.push(0x80 | n as u8),
            n => {
                f.push(0x80 | 126);
                f.extend((n as u16).to_be_bytes());
            }
        }
        // Clients must mask; this never leaves the PC, so any key will do.
        let key = [0x37, 0xfa, 0x21, 0x3d];
        f.extend(key);
        f.extend(b.iter().enumerate().map(|(i, b)| b ^ key[i % 4]));
        self.wr.write_all(&f)
    }
    fn say(&mut self, op: u8, d: Value) -> Result<()> {
        self.send(1, json!({ "op": op, "d": d }).to_string().as_bytes())
    }
    /// The next message; `None` when it has been quiet for a while.
    fn hear(&mut self) -> Result<Option<Value>> {
        let mut text = vec![];
        loop {
            match self.rd.fill_buf() {
                Ok([]) => return Err(ErrorKind::UnexpectedEof.into()),
                Ok(_) => {}
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) && text.is_empty() => return Ok(None),
                Err(e) => return Err(e),
            }
            let mut h = [0u8; 2];
            self.rd.read_exact(&mut h)?;
            let n = match h[1] & 127 {
                126 => {
                    let mut b = [0u8; 2];
                    self.rd.read_exact(&mut b)?;
                    u16::from_be_bytes(b) as u64
                }
                127 => {
                    let mut b = [0u8; 8];
                    self.rd.read_exact(&mut b)?;
                    u64::from_be_bytes(b)
                }
                n => n as u64,
            };
            if n + text.len() as u64 > 1 << 20 {
                return Err(Error::from(ErrorKind::InvalidData));
            }
            let mut b = vec![0u8; n as usize];
            self.rd.read_exact(&mut b)?;
            match h[0] & 15 {
                8 => return Err(ErrorKind::ConnectionReset.into()),
                9 => self.send(10, &b)?,
                0 | 1 => {
                    text.extend(b);
                    if h[0] & 0x80 != 0 {
                        return serde_json::from_slice(&text).map(Some).map_err(|_| ErrorKind::InvalidData.into());
                    }
                }
                _ => {}
            }
        }
    }
}

fn status(d: &Value) -> Option<Run> {
    let r = &d["responseData"];
    (r["outputActive"] == true).then(|| Run { ran: r["outputDuration"].as_f64().unwrap_or(0.0) / 1000.0, at: Instant::now(), paused: r["outputPaused"] == true })
}

fn follow(port: u16, password: &str, tell: &mut dyn FnMut(Obs)) -> Result<()> {
    const OUTPUTS: u32 = 1 << 6;
    let mut s = Socket::open(port)?;
    let hello = s.hear()?.ok_or(ErrorKind::TimedOut)?;
    let a = &hello["d"]["authentication"];
    let mut me = json!({ "rpcVersion": 1, "eventSubscriptions": OUTPUTS });
    if let (Some(c), Some(salt)) = (a["challenge"].as_str(), a["salt"].as_str()) {
        me["authentication"] = answer(password, salt, c).into();
    }
    s.say(1, me)?;
    let mut now = Obs::default();
    loop {
        let m = s.hear()?;
        let op = m.as_ref().map_or(0, |m| m["op"].as_u64().unwrap_or(0));
        // Signed in, something started or stopped, or a while has passed: ask how things stand.
        if m.is_none() || op == 2 || op == 5 {
            for r in ["GetRecordStatus", "GetStreamStatus"] {
                s.say(6, json!({ "requestType": r, "requestId": r }))?;
            }
            s.wr.set_read_timeout(Some(Duration::from_secs(30)))?;
        }
        let Some(m) = m.filter(|_| op == 7) else { continue };
        let d = &m["d"];
        match d["requestType"].as_str() {
            Some("GetRecordStatus") => now.rec = status(d),
            Some("GetStreamStatus") => {
                now.live = status(d);
                tell(now.clone());
            }
            _ => {}
        }
    }
}

/// Port and password from OBS's own settings; `None` while its WebSocket server is off.
fn settings(v: &Value) -> Option<(u16, String)> {
    (v["server_enabled"] == true).then(|| (v["server_port"].as_u64().unwrap_or(4455) as u16, v["server_password"].as_str().unwrap_or("").to_string()))
}

pub fn run(hub: Arc<Hub>) {
    let Some(dir) = std::env::var_os("APPDATA") else { return };
    let file = std::path::Path::new(&dir).join(r"obs-studio\plugin_config\obs-websocket\config.json");
    loop {
        let set = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).and_then(|v| settings(&v));
        let Some((port, password)) = set else {
            // No OBS here, or its server is off.
            std::thread::sleep(Duration::from_secs(30));
            continue;
        };
        let _ = follow(port, &password, &mut |o| {
            let mut s = hub.lock();
            let redraw = s.obs.rec.is_some() != o.rec.is_some() || s.obs.live.is_some() != o.live.is_some() || s.obs.rec.as_ref().map(|r| r.paused) != o.rec.as_ref().map(|r| r.paused);
            s.obs = o;
            drop(s);
            if redraw {
                hub.wake();
            }
        });
        // OBS closed, or was not running.
        if std::mem::take(&mut hub.lock().obs) != Obs::default() {
            hub.wake();
        }
        std::thread::sleep(Duration::from_secs(4));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes() {
        assert_eq!([&b""[..], b"f", b"fo", b"foo"].map(base64), ["", "Zg==", "Zm8=", "Zm9v"]);
        assert_eq!(hash("abc"), "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0=");
    }

    #[test]
    fn outputs() {
        let r = status(&json!({ "responseData": { "outputActive": true, "outputPaused": true, "outputDuration": 61500 } })).unwrap();
        assert!(r.paused && r.secs() == 61.5);
        assert_eq!(status(&json!({ "responseData": { "outputActive": false } })), None);
        assert_eq!(status(&json!({})), None);
        assert_eq!(settings(&json!({ "server_enabled": false, "server_port": 4455 })), None);
        assert_eq!(settings(&json!({ "server_enabled": true, "server_port": 4460, "server_password": "p" })), Some((4460, "p".into())));
    }
}
