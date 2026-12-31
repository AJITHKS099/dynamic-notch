//! Windows' own mobile hotspot: reading it and switching it. Its name and password stay as set in Windows.

use crate::state::{Hotspot, Hub};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::AgileReference;
use windows::Networking::Connectivity::NetworkInformation;
use windows::Networking::NetworkOperators::{NetworkOperatorTetheringManager as Manager, TetheringCapability as Can, TetheringOperationStatus as Said, TetheringOperationalState as Is};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

/// The one last used, so that a hotspot can still be switched off after the internet went away.
static LAST: Mutex<Option<AgileReference<Manager>>> = Mutex::new(None);
static BUSY: AtomicBool = AtomicBool::new(false);
/// Why the last try failed. Shown on the tile for a moment.
static WHY: Mutex<Option<(Instant, &'static str)>> = Mutex::new(None);

/// What can be shared at the moment: the connection to the internet. The error is why not; none where the PC has no hotspot.
fn manager() -> Result<Manager, Option<Hotspot>> {
    let on = |m: &Manager| m.TetheringOperationalState().is_ok_and(|s| s == Is::On);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(m) = last.as_ref().and_then(|m| m.resolve().ok()).filter(on) {
        return Ok(m);
    }
    *last = None;
    let p = NetworkInformation::GetInternetConnectionProfile().map_err(|_| Some(Hotspot::Offline))?;
    match Manager::GetTetheringCapabilityFromConnectionProfile(&p) {
        Ok(Can::Enabled) => {}
        Ok(Can::DisabledByGroupPolicy | Can::DisabledByOperator) => return Err(Some(Hotspot::Failed("Not allowed"))),
        _ => return Err(None),
    }
    let m = Manager::CreateFromConnectionProfile(&p).map_err(|_| None)?;
    *last = AgileReference::new(&m).ok();
    Ok(m)
}

pub fn read() -> Option<Hotspot> {
    if BUSY.load(SeqCst) {
        return Some(Hotspot::Busy);
    }
    let why = *WHY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, w)) = why.filter(|w| w.0.elapsed() < Duration::from_secs(6)) {
        return Some(Hotspot::Failed(w));
    }
    match manager() {
        Err(e) => e,
        Ok(m) => Some(match m.TetheringOperationalState() {
            Ok(Is::On) => Hotspot::On(m.ClientCount().unwrap_or(0)),
            Ok(Is::InTransition) => Hotspot::Busy,
            _ => Hotspot::Off,
        }),
    }
}

/// Windows' answer in a few words; none when it worked.
fn trouble(s: Said) -> Option<&'static str> {
    match s {
        Said::Success | Said::AlreadyOn => None,
        Said::WiFiDeviceOff | Said::RadioRestriction => Some("Wi-Fi is off"),
        Said::NetworkLimitedConnectivity => Some("No internet"),
        Said::OperationInProgress => Some("Try again"),
        _ => Some("Didn't work"),
    }
}

fn set(on: bool) -> Option<&'static str> {
    let m = match manager() {
        Ok(m) => m,
        Err(Some(Hotspot::Offline)) => return Some("No internet"),
        Err(_) => return Some("Not allowed"),
    };
    let r = if on { m.StartTetheringAsync() } else { m.StopTetheringAsync() };
    match r.and_then(|o| o.join()).and_then(|r| r.Status()) {
        Ok(s) => trouble(s),
        Err(_) => Some("Didn't work"),
    }
}

/// Takes some seconds, so on a thread of its own.
pub fn switch(hub: &Arc<Hub>, on: bool) {
    if BUSY.swap(true, SeqCst) {
        return;
    }
    let hub = hub.clone();
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let why = set(on);
        *WHY.lock().unwrap_or_else(|e| e.into_inner()) = why.map(|w| (Instant::now(), w));
        BUSY.store(false, SeqCst);
        let now = read();
        hub.lock().sys.hotspot = now;
        hub.wake();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trouble_is_told_and_success_is_not() {
        assert_eq!([Said::Success, Said::AlreadyOn].map(trouble), [None, None]);
        assert_eq!(trouble(Said::WiFiDeviceOff), Some("Wi-Fi is off"));
        assert!((1..=11).filter(|n| *n != 9).all(|n| trouble(Said(n)).is_some()));
    }

    /// Only looks, switches nothing.
    #[test]
    #[ignore = "reads this PC's hotspot"]
    fn live_hotspot_is_read() {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        for _ in 0..3 {
            let t = Instant::now();
            println!("{:?} in {:.2} ms", read(), t.elapsed().as_secs_f64() * 1000.0);
        }
    }
}
