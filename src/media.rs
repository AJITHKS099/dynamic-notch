//! Whatever is playing, from any app, through the Windows media controls.

use crate::gfx::hex;
use crate::shell::decode_image;
use crate::state::*;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Media::Control::*;
use windows::Storage::Streams::DataReader;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;

type Session = GlobalSystemMediaTransportControlsSession;
type Manager = GlobalSystemMediaTransportControlsSessionManager;

pub fn clock(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

fn filetime_now() -> i64 {
    let f = unsafe { GetSystemTimeAsFileTime() };
    ((f.dwHighDateTime as i64) << 32) | f.dwLowDateTime as i64
}

fn artwork(s: &Session) -> Result<Vec<u8>> {
    let st = s.TryGetMediaPropertiesAsync()?.join()?.Thumbnail()?.OpenReadAsync()?.join()?;
    let n = st.Size()?.min(20_000_000) as u32;
    let rd = DataReader::CreateDataReader(&st)?;
    rd.LoadAsync(n)?.join()?;
    let mut v = vec![0u8; rd.UnconsumedBufferLength()? as usize];
    rd.ReadBytes(&mut v)?;
    Ok(v)
}

fn read(s: &Session) -> Result<Media> {
    let p = s.TryGetMediaPropertiesAsync()?.join()?;
    let t = s.GetTimelineProperties()?;
    let playing = s.GetPlaybackInfo()?.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
    let sec = |d: windows::Foundation::TimeSpan| d.Duration as f64 / 1e7;
    let start = sec(t.StartTime()?);
    let mut pos = sec(t.Position()?) - start;
    let updated = t.LastUpdatedTime()?.UniversalTime;
    if playing && updated > 0 {
        let age = (filetime_now() - updated) as f64 / 1e7;
        if (0.0..86_400.0).contains(&age) {
            pos += age;
        }
    }
    Ok(Media { title: p.Title()?.to_string(), artist: p.Artist()?.to_string(), playing, pos, at: Instant::now(), len: sec(t.EndTime()?) - start, art: None, soft: None, accent: hex(0xDADADA) })
}

/// The session in charge, or any other that is actually playing.
fn pick(m: &Manager) -> Option<Session> {
    let cur = m.GetCurrentSession().ok();
    let is_playing = |s: &Session| s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|s| s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing);
    if cur.as_ref().is_some_and(is_playing) {
        return cur;
    }
    let all = m.GetSessions().ok()?;
    let n = all.Size().unwrap_or(0);
    (0..n).filter_map(|i| all.GetAt(i).ok()).find(is_playing).or(cur)
}

pub fn run(hub: Arc<Hub>, rx: Receiver<MediaCmd>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let mut mgr: Option<Manager> = None;
    let mut key = String::new();
    let mut tries = 0;
    loop {
        if mgr.is_none() {
            mgr = Manager::RequestAsync().and_then(|o| o.join()).ok();
        }
        let ses = mgr.as_ref().and_then(pick);
        match rx.recv_timeout(Duration::from_millis(350)) {
            Ok(c) => {
                if let Some(s) = &ses {
                    let _ = match c {
                        MediaCmd::Toggle => s.TryTogglePlayPauseAsync(),
                        MediaCmd::Next => s.TrySkipNextAsync(),
                        MediaCmd::Prev => s.TrySkipPreviousAsync(),
                        MediaCmd::Seek(t) => s.TryChangePlaybackPositionAsync((t * 1e7) as i64),
                    }
                    .and_then(|o| o.join());
                    std::thread::sleep(Duration::from_millis(60));
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(_) => {}
        }
        let new = ses.as_ref().and_then(|s| read(s).ok()).filter(|m| !m.title.is_empty());
        let Some(mut new) = new else {
            key.clear();
            if hub.lock().media.take().is_some() {
                hub.wake();
            }
            continue;
        };
        let k = format!("{}\0{}", new.title, new.artist);
        let changed = k != key;
        if changed {
            key = k;
            tries = 0;
        }
        let old = hub.lock().media.clone();
        let have = !changed && old.as_ref().is_some_and(|o| o.art.is_some());
        if have {
            let o = old.as_ref().unwrap();
            (new.art, new.soft, new.accent) = (o.art.clone(), o.soft.clone(), o.accent);
        } else if tries < 8 {
            // Players often publish the picture a moment after the title.
            tries += 1;
            if let Some(img) = artwork(ses.as_ref().unwrap()).ok().and_then(|b| decode_image(&b, 480)) {
                new.accent = img.accent();
                new.soft = Some(img.shrink(10, 5));
                new.art = Some(img);
            }
        }
        // Many players report their position only now and then: keep our own clock unless it really moved.
        if let Some(o) = old.as_ref().filter(|o| !changed && o.playing == new.playing && (o.now() - new.now()).abs() < 1.2) {
            if new.playing {
                (new.pos, new.at) = (o.pos, o.at);
            }
        }
        let redraw = old.as_ref().is_none_or(|o| changed || o.playing != new.playing || o.art.is_some() != new.art.is_some() || (o.now() - new.now()).abs() > 0.3);
        hub.lock().media = Some(new);
        if redraw {
            hub.wake();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::clock;
    #[test]
    fn clock_formats() {
        assert_eq!(clock(98.9), "1:38");
        assert_eq!(clock(-3.0), "0:00");
        assert_eq!(clock(3725.0), "1:02:05");
    }
}
