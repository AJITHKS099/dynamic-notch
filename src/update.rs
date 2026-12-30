//! New versions from the project's releases on GitHub. Looks once a day and, unless switched off, installs what
//! it finds while nobody is using the PC. The setup program closes the notch and starts the new one.

use crate::state::*;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};

const REPO: &str = "AJITHKS099/dynamic-notch";
const FILE: &str = "Dynamic-Notch-Setup.exe";
/// Far above the real size, to stop a wrong answer from filling the memory.
const CAP: usize = 60_000_000;

pub enum Ask {
    /// Whether to look and install by itself.
    Auto(bool),
    Check,
    /// The person wants it now.
    Get,
    /// Nobody would notice the restart now.
    Quietly,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub enum State {
    #[default]
    Unknown,
    Looking,
    Newest,
    /// This version can be had.
    Ready(String),
    Getting(f32),
    /// The setup program is about to take over.
    Starting,
    /// The new version could not be had. The old one goes on.
    Broken(&'static str),
    /// Looking failed.
    Failed(&'static str),
}
impl State {
    /// Something for the person to act on or follow.
    pub fn news(&self) -> bool {
        matches!(self, State::Ready(_) | State::Getting(_) | State::Starting | State::Broken(_))
    }
}

#[derive(Clone, PartialEq, Debug)]
struct Release {
    version: String,
    size: usize,
    sha256: String,
    path: String,
}

fn number(v: &str) -> Option<[u32; 3]> {
    let mut p = v.trim_start_matches('v').split('.').map(|n| n.parse().ok());
    let out = [p.next()??, p.next()??, p.next()??];
    p.next().is_none().then_some(out)
}

/// The release in GitHub's answer, if it is newer than `mine`. An error when the answer is not as expected.
fn newer(v: &Value, mine: &str) -> Result<Option<Release>, ()> {
    let version = v["tag_name"].as_str().ok_or(())?.trim_start_matches('v').to_string();
    if number(&version).ok_or(())? <= number(mine).ok_or(())? {
        return Ok(None);
    }
    let a = v["assets"].as_array().and_then(|a| a.iter().find(|a| a["name"] == FILE)).ok_or(())?;
    let path = a["browser_download_url"].as_str().and_then(|u| u.strip_prefix("https://github.com")).ok_or(())?;
    // Only a file of this project's own releases, and only one that can be checked.
    let sha256 = a["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).filter(|d| d.len() == 64).ok_or(())?;
    let size = a["size"].as_u64().ok_or(())? as usize;
    if !path.starts_with(&format!("/{REPO}/releases/download/")) || size == 0 || size > CAP {
        return Err(());
    }
    Ok(Some(Release { version, size, sha256: sha256.to_lowercase(), path: path.into() }))
}

fn sha256(b: &[u8]) -> String {
    let mut out = [0u8; 32];
    let _ = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut out) };
    out.iter().map(|b| format!("{b:02x}")).collect()
}

/// GitHub, or a stand-in on this PC in tests.
fn from(host: &'static str) -> (&'static str, u16) {
    #[cfg(debug_assertions)]
    if let Some(p) = std::env::var("ISLAND_UPDATE_PORT").ok().and_then(|p| p.parse().ok()) {
        return ("127.0.0.1", p);
    }
    (host, 443)
}

fn look() -> Result<Option<Release>, &'static str> {
    let (host, port) = from("api.github.com");
    let (status, b) = crate::net::fetch_file(host, port, &format!("/repos/{REPO}/releases/latest"), 1_000_000, &mut |_| {}).map_err(|_| "No connection to GitHub.")?;
    match status {
        200 => {}
        403 | 429 => return Err("GitHub is busy. Try again in an hour."),
        _ => return Err("GitHub did not answer as expected."),
    }
    let v = serde_json::from_slice(&b).map_err(|_| "GitHub did not answer as expected.")?;
    newer(&v, env!("CARGO_PKG_VERSION")).map_err(|_| "GitHub did not answer as expected.")
}

fn folder() -> PathBuf {
    std::env::temp_dir().join("dynamic-notch-update")
}

fn notes() -> PathBuf {
    crate::store::dir().join("update.txt")
}
/// How often this version was tried without anyone asking, from the note about it.
fn tries(note: &str, version: &str) -> u32 {
    note.trim().split_once(' ').filter(|(v, _)| *v == version).and_then(|(_, n)| n.parse().ok()).unwrap_or(0)
}
/// A version that will not install must not restart the notch over and over: once a day, three times in all.
fn worth_trying(note: &str, age: Option<Duration>, version: &str) -> bool {
    let n = tries(note, version);
    n == 0 || (n < 3 && age.is_some_and(|a| a > Duration::from_secs(23 * 3600)))
}

/// Downloads and checks the setup file, then hands over to it. It closes this program and starts the new one.
/// `quietly` when nobody asked: then it gives up if someone came back meanwhile, which is Ok(false).
fn get(hub: &Hub, r: &Release, quietly: bool) -> Result<bool, &'static str> {
    let (host, port) = from("github.com");
    let mut shown = 0;
    let (status, b) = crate::net::fetch_file(host, port, &r.path, r.size + 1, &mut |n| {
        let p = n * 100 / r.size;
        if p != shown {
            shown = p;
            set(hub, State::Getting(n as f32 / r.size as f32));
        }
    })
    .map_err(|_| "The download was interrupted.")?;
    if status != 200 {
        return Err("GitHub did not give the file.");
    }
    if b.len() != r.size || sha256(&b) != r.sha256 {
        return Err("The download was damaged, so it was not used.");
    }
    if quietly {
        if !hub.calm.load(std::sync::atomic::Ordering::Relaxed) {
            return Ok(false);
        }
        let n = tries(&std::fs::read_to_string(notes()).unwrap_or_default(), &r.version) + 1;
        // Without the note nothing would stop it from trying for ever.
        std::fs::write(notes(), format!("{} {n}", r.version)).map_err(|_| "The settings folder cannot be written to.")?;
    }
    set(hub, State::Starting);
    let dir = folder();
    let exe = dir.join(FILE);
    let run = || {
        std::fs::create_dir_all(&dir)?;
        std::fs::write(&exe, &b)?;
        let mut c = std::process::Command::new(&exe);
        c.arg("--update");
        if quietly {
            c.arg("--silent");
        }
        // What to go back to should it fail.
        c.arg("--from").arg(std::env::current_exe()?).current_dir(&dir).spawn()
    };
    run().map(|_| true).map_err(|_| "Windows did not start the new version's setup.")
}

fn set(hub: &Hub, s: State) {
    hub.lock().update = s;
    hub.wake();
}

pub fn run(hub: Arc<Hub>, rx: Receiver<Ask>) {
    const DAY: Duration = Duration::from_secs(24 * 3600);
    // What is left of the last update.
    let _ = std::fs::remove_file(folder().join(FILE));
    let _ = std::fs::remove_dir(folder());
    let mut auto = false;
    // Not in the rush of signing in.
    let mut due = Instant::now() + Duration::from_secs(if cfg!(debug_assertions) { 3 } else { 90 });
    let mut found: Option<Release> = None;
    loop {
        // A PC that sleeps stops this clock, so it looks at the time at least once an hour.
        let wait = if auto { due.saturating_duration_since(Instant::now()).min(Duration::from_secs(3600)) } else { DAY };
        let quiet = match rx.recv_timeout(wait) {
            Ok(Ask::Auto(on)) => {
                auto = on;
                continue;
            }
            Ok(Ask::Check) => false,
            Ok(Ask::Get) => {
                if let Some(r) = &found {
                    set(&hub, State::Getting(0.0));
                    if let Err(e) = get(&hub, r, false) {
                        crate::log::fault("update", 0);
                        set(&hub, State::Broken(e));
                    }
                }
                continue;
            }
            Ok(Ask::Quietly) => {
                if let Some(r) = found.as_ref().filter(|_| auto) {
                    let note = std::fs::read_to_string(notes()).unwrap_or_default();
                    let age = std::fs::metadata(notes()).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
                    if worth_trying(&note, age, &r.version) {
                        // Nobody asked, so a failure only leaves the button to press.
                        match get(&hub, r, true) {
                            Ok(true) => crate::log::used("updated by itself"),
                            Ok(false) => set(&hub, State::Ready(r.version.clone())),
                            Err(_) => {
                                crate::log::fault("update", 1);
                                set(&hub, State::Ready(r.version.clone()));
                            }
                        }
                    }
                }
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(_) if auto && due <= Instant::now() => true,
            Err(_) => continue,
        };
        if !quiet {
            set(&hub, State::Looking);
        }
        let r = look();
        due = Instant::now() + if r.is_err() { Duration::from_secs(3 * 3600) } else { DAY };
        match r {
            Ok(r) => {
                set(&hub, r.as_ref().map_or(State::Newest, |r| State::Ready(r.version.clone())));
                found = r;
            }
            // Nobody asked, so nobody needs to hear that it failed.
            Err(_) if quiet => {}
            Err(e) => set(&hub, State::Failed(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn answer(tag: &str, url: &str, digest: Value) -> Value {
        json!({ "tag_name": tag, "assets": [{ "name": "notes.txt" }, { "name": FILE, "size": 3_000_000, "digest": digest, "browser_download_url": url }] })
    }

    #[test]
    fn only_a_newer_and_checkable_file_of_this_project_counts() {
        let ok = format!("https://github.com/{REPO}/releases/download/v1.10.0/{FILE}");
        let sum = json!(format!("sha256:{}", "a".repeat(64)));
        assert_eq!(newer(&answer("v1.10.0", &ok, sum.clone()), "1.9.9").unwrap().unwrap().version, "1.10.0", "ten is more than nine");
        assert_eq!(newer(&answer("v1.3.0", &ok, sum.clone()), "1.3.0"), Ok(None));
        assert_eq!(newer(&answer("v1.2.9", &ok, sum.clone()), "1.3.0"), Ok(None), "never back to an older one");
        assert!(newer(&answer("v2.0.0", &ok, Value::Null), "1.3.0").is_err(), "no checksum");
        assert!(newer(&answer("v2.0.0", "https://github.com/someone/else/releases/download/v2/x.exe", sum.clone()), "1.3.0").is_err());
        assert!(newer(&answer("v2.0.0", "https://example.com/x.exe", sum.clone()), "1.3.0").is_err());
        assert!(newer(&answer("nightly", &ok, sum), "1.3.0").is_err());
        assert!(newer(&json!({ "message": "Not Found" }), "1.3.0").is_err());
    }

    #[test]
    fn a_version_that_fails_is_not_tried_for_ever() {
        let h = |n: u64| Some(Duration::from_secs(n * 3600));
        assert!(worth_trying("", None, "1.6.0"), "never tried");
        assert!(worth_trying("1.5.0 3", h(1), "1.6.0"), "another version");
        assert!(!worth_trying("1.6.0 1", h(1), "1.6.0"), "just tried");
        assert!(!worth_trying("1.6.0 1", None, "1.6.0"), "the clock went backwards");
        assert!(worth_trying("1.6.0 1", h(24), "1.6.0"), "the next day");
        assert!(!worth_trying("1.6.0 3", h(500), "1.6.0"), "enough");
        assert_eq!((tries("1.6.0 2\n", "1.6.0"), tries("rubbish", "1.6.0")), (2, 0));
    }

    #[test]
    fn the_checksum_is_the_usual_one() {
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    #[ignore = "downloads the newest release from GitHub"]
    fn live_download_matches_its_checksum() {
        let (_, b) = crate::net::fetch_file("api.github.com", 443, &format!("/repos/{REPO}/releases/latest"), 1_000_000, &mut |_| {}).unwrap();
        let r = newer(&serde_json::from_slice(&b).unwrap(), "0.0.1").unwrap().unwrap();
        let mut told = 0;
        let (status, b) = crate::net::fetch_file("github.com", 443, &r.path, r.size + 1, &mut |n| told = n).unwrap();
        assert_eq!((status, b.len(), told), (200, r.size, r.size));
        assert_eq!(sha256(&b), r.sha256);
    }
}
