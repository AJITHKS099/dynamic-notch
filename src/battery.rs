//! How full the batteries of Bluetooth devices are, as the devices told Windows, and a word when one connects.

use crate::near::{address, category, sort_of, yes, What, CATEGORY, CONNECTED, ADDRESS};
use crate::notify::{Face, Notice};
use crate::state::*;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::{GUID, HSTRING, PCWSTR};
use windows::Devices::Enumeration::*;
use windows::Foundation::TypedEventHandler;
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Devices::Properties::*;
use windows::Win32::Foundation::DEVPROPKEY;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

/// Battery level in percent, set by the Bluetooth drivers. The value Windows' own settings show.
const LEVEL: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5), pid: 2 };

/// The parts of a Bluetooth device Windows knows, by the enumerator's name.
fn parts(under: &str) -> Vec<String> {
    let under = HSTRING::from(under);
    unsafe {
        let mut n = 0;
        if CM_Get_Device_ID_List_SizeW(&mut n, &under, CM_GETIDLIST_FILTER_ENUMERATOR) != CR_SUCCESS || n == 0 {
            return vec![];
        }
        let mut b = vec![0u16; n as usize + 64];
        if CM_Get_Device_ID_ListW(&under, &mut b, CM_GETIDLIST_FILTER_ENUMERATOR) != CR_SUCCESS {
            return vec![];
        }
        b.split(|c| *c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect()
    }
}
fn level(part: &str) -> Option<u8> {
    let part = HSTRING::from(part);
    unsafe {
        let (mut node, mut kind, mut v, mut n) = (0, DEVPROPTYPE::default(), 0u8, 1u32);
        if CM_Locate_DevNodeW(&mut node, PCWSTR(part.as_ptr()), CM_LOCATE_DEVNODE_PHANTOM) != CR_SUCCESS {
            return None;
        }
        let ok = CM_Get_DevNode_PropertyW(node, &LEVEL, &mut kind, Some(&mut v), &mut n, 0) == CR_SUCCESS;
        (ok && kind == DEVPROP_TYPE_BYTE && v <= 100).then_some(v)
    }
}
/// The level of the device at this address (twelve hex digits). None when it has not told.
pub fn of(address: &str) -> Option<u8> {
    if address.len() != 12 {
        return None;
    }
    let a = address.to_uppercase();
    ["BTHENUM", "BTHLE"].iter().flat_map(|e| parts(e)).filter(|p| p.to_uppercase().contains(&a)).find_map(|p| level(&p))
}

struct Dev {
    d: DeviceInformation,
    on: bool,
}
enum Ev {
    There(DeviceInformation),
    Changed(DeviceInformationUpdate),
    Gone(String),
    Listed,
}

/// Watches the paired devices only, which looks for nothing over the air.
fn watch() -> windows::core::Result<(DeviceWatcher, Receiver<Ev>)> {
    let q = HSTRING::from(r#"(System.Devices.Aep.ProtocolId:="{e0cbf06c-cd8b-4647-bb8a-263b43f0f974}" OR System.Devices.Aep.ProtocolId:="{bb7bb05e-5972-42b5-94fc-76eaa7084d49}") AND System.Devices.Aep.IsPaired:=System.StructuredQueryType.Boolean#True"#);
    let names: windows_collections::IIterable<HSTRING> = [ADDRESS, CONNECTED, CATEGORY].map(HSTRING::from).to_vec().into();
    let w = DeviceInformation::CreateWatcherWithKindAqsFilterAndAdditionalProperties(&q, &names, DeviceInformationKind::AssociationEndpoint)?;
    let (tx, rx) = channel();
    let t = tx.clone();
    w.Added(&TypedEventHandler::new(move |_, d: windows::core::Ref<DeviceInformation>| {
        d.as_ref().map(|d| t.send(Ev::There(d.clone())));
        Ok(())
    }))?;
    let t = tx.clone();
    w.Updated(&TypedEventHandler::new(move |_, d: windows::core::Ref<DeviceInformationUpdate>| {
        d.as_ref().map(|d| t.send(Ev::Changed(d.clone())));
        Ok(())
    }))?;
    let t = tx.clone();
    w.Removed(&TypedEventHandler::new(move |_, d: windows::core::Ref<DeviceInformationUpdate>| {
        if let Some(d) = d.as_ref() {
            let _ = t.send(Ev::Gone(d.Id()?.to_string()));
        }
        Ok(())
    }))?;
    w.EnumerationCompleted(&TypedEventHandler::new(move |_, _| {
        let _ = tx.send(Ev::Listed);
        Ok(())
    }))?;
    w.Start()?;
    Ok((w, rx))
}

/// Says so when a device connects. `rx` carries the setting.
pub fn run(hub: Arc<Hub>, rx: Receiver<bool>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let mut on = false;
    loop {
        while !on {
            match rx.recv() {
                Ok(v) => on = v,
                Err(_) => return,
            }
        }
        let Ok((w, evs)) = watch() else {
            // No Bluetooth service on this PC, or not yet.
            match rx.recv_timeout(Duration::from_secs(600)) {
                Ok(v) => on = v,
                Err(RecvTimeoutError::Disconnected) => return,
                Err(_) => {}
            }
            continue;
        };
        let mut devs: HashMap<String, Dev> = HashMap::new();
        // Devices that connected, by address: a device can be here twice, once for each kind of Bluetooth.
        let mut news: HashMap<String, (Instant, String, What)> = HashMap::new();
        let mut listed = false;
        while on {
            let e = evs.recv_timeout(Duration::from_millis(if news.is_empty() { 2000 } else { 300 }));
            let mut came = |d: &DeviceInformation| {
                if let Some(a) = address(d) {
                    news.entry(a).or_insert((Instant::now(), d.Name().unwrap_or_default().to_string(), sort_of(&category(d))));
                }
            };
            match e {
                Ok(Ev::There(d)) => {
                    let now = yes(&d, CONNECTED);
                    if now && listed {
                        came(&d);
                    }
                    devs.insert(d.Id().unwrap_or_default().to_string(), Dev { d, on: now });
                }
                Ok(Ev::Changed(u)) => {
                    if let Some(v) = u.Id().ok().and_then(|i| devs.get_mut(&i.to_string())) {
                        let _ = v.d.Update(&u);
                        let now = yes(&v.d, CONNECTED);
                        if now && !v.on {
                            came(&v.d);
                        }
                        v.on = now;
                    }
                }
                Ok(Ev::Gone(id)) => {
                    devs.remove(&id);
                }
                Ok(Ev::Listed) => listed = true,
                Err(RecvTimeoutError::Disconnected) => break,
                Err(_) => {}
            }
            // A headset tells its level a moment after connecting; until then Windows still has the last one.
            news.retain(|a, (t, name, what)| {
                if t.elapsed() < Duration::from_millis(2600) {
                    return true;
                }
                let still = devs.values().any(|d| d.on && address(&d.d).as_ref() == Some(a));
                let full = of(a);
                if still && !name.trim().is_empty() && (full.is_some() || *what == What::Audio) {
                    crate::notify::tell(&hub, Notice { face: Face::Device(*what, full), title: crate::notify::tidy(name), text: "Connected".into(), open: None, at: Instant::now() });
                }
                false
            });
            if let Ok(v) = rx.try_recv() {
                on = v;
            }
        }
        let _ = w.Stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrong_address_has_no_level() {
        assert_eq!(of(""), None);
        assert_eq!(of("000000000000"), None);
    }

    #[test]
    #[ignore = "reads this PC's Bluetooth devices"]
    fn live_levels() {
        let all: Vec<_> = ["BTHENUM", "BTHLE"].iter().flat_map(|e| parts(e)).collect();
        let got: Vec<u8> = all.iter().filter_map(|p| level(p)).collect();
        println!("{} parts, levels {got:?}", all.len());
        // Found again by address alone, as the app does it.
        if let Some(p) = all.iter().find(|p| level(p).is_some()) {
            let a = p.split(|c: char| !c.is_ascii_hexdigit()).rfind(|s| s.len() == 12).unwrap();
            let t = Instant::now();
            assert!(of(a).is_some());
            println!("one look takes {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
        }
        let (w, rx) = watch().unwrap();
        let t = Instant::now();
        let mut n = 0;
        while t.elapsed() < Duration::from_secs(6) {
            match rx.recv_timeout(Duration::from_secs(1)) {
                Ok(Ev::There(d)) => (n, _) = (n + 1, assert!(address(&d).is_some())),
                Ok(Ev::Listed) => break,
                _ => {}
            }
        }
        println!("{n} paired devices");
        w.Stop().unwrap();
    }
}
