//! Wi-Fi networks and Bluetooth devices nearby, and joining them. Does nothing unless a list is open.
//! Passwords go to Windows, which keeps them with its other networks; this app does not store them.

use crate::state::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{Interface, GUID, HSTRING, PCWSTR};
use windows::Devices::Enumeration::*;
use windows::Foundation::{IPropertyValue, TypedEventHandler};
use windows::Win32::Foundation::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::KernelStreaming::*;
use windows::Win32::NetworkManagement::WiFi::*;
use windows::Win32::System::Com::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Radio {
    Wifi,
    Bluetooth,
}

pub enum Ask {
    /// Which list is on show, if any.
    Look(Option<Radio>),
    /// Join a network, or pair with or connect a device. The password is for a network not joined before.
    Join(String, Option<String>),
    Leave(String),
    /// The answer to "does it show the same number?"
    Same(bool),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    /// Signal strength, 0 to 3.
    Net(u8),
    Audio,
    Mouse,
    Keyboard,
    Phone,
    Computer,
    Other,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Found {
    pub id: String,
    pub name: String,
    pub what: What,
    pub on: bool,
    /// Joined or paired before.
    pub known: bool,
    pub locked: bool,
    /// Needs a name and password or a certificate, which Windows' own page asks for.
    pub office: bool,
    /// In percent, where a connected device tells.
    pub battery: Option<u8>,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Nearby {
    pub list: Vec<Found>,
    /// Still on the first look around.
    pub looking: bool,
    /// The one being joined or left.
    pub busy: Option<String>,
    /// What went wrong, with which one.
    pub note: Option<(String, String)>,
    /// The password was refused, or is missing.
    pub password: Option<String>,
    /// A number to compare with the device's, or to type on it.
    pub pin: Option<(String, bool)>,
    /// Windows shows networks only to apps that may know the location.
    pub blocked: bool,
}

fn set(hub: &Hub, f: impl FnOnce(&mut Nearby)) {
    let mut s = hub.lock();
    let mut n = s.near.clone();
    f(&mut n);
    if n != s.near {
        s.near = n;
        drop(s);
        hub.wake();
    }
}
fn order(l: &mut [Found]) {
    l.sort_by_key(|f| (!f.on, !f.known, match f.what { What::Net(n) => 3 - n, _ => 0 }, f.name.to_lowercase()));
}

/// Keeps rows where they are while someone aims at them; only joining moves one up.
fn steady(old: &[Found], new: &mut [Found]) {
    order(new);
    new.sort_by_key(|f| (!f.on, !f.known, old.iter().position(|o| o.id == f.id).unwrap_or(usize::MAX)));
}

// ---- Wi-Fi ----

/// How the latest attempt ended: Windows' reason, 0 for joined.
static ENDED: Mutex<Option<u32>> = Mutex::new(None);
unsafe extern "system" fn heard(d: *mut L2_NOTIFICATION_DATA, _: *mut std::ffi::c_void) {
    let d = unsafe { &*d };
    if d.NotificationSource == WLAN_NOTIFICATION_SOURCE_ACM
        && [wlan_notification_acm_connection_complete.0, wlan_notification_acm_connection_attempt_fail.0].contains(&(d.NotificationCode as i32))
        && !d.pData.is_null()
        && d.dwDataSize as usize >= size_of::<WLAN_CONNECTION_NOTIFICATION_DATA>()
    {
        let c = unsafe { (d.pData as *const WLAN_CONNECTION_NOTIFICATION_DATA).read_unaligned() };
        *ENDED.lock().unwrap_or_else(|e| e.into_inner()) = Some(c.wlanReasonCode);
    }
}

#[derive(Clone)]
struct Net {
    ssid: Vec<u8>,
    profile: String,
    auth: DOT11_AUTH_ALGORITHM,
    cipher: DOT11_CIPHER_ALGORITHM,
}
struct Wifi {
    h: HANDLE,
    card: GUID,
    nets: HashMap<String, Net>,
    scanned: Instant,
    /// (id, until when to wait, the profile was made just now)
    trying: Option<(String, Instant, bool)>,
}
impl Drop for Wifi {
    fn drop(&mut self) {
        unsafe { WlanCloseHandle(self.h, None) };
    }
}
fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02X}")).collect()
}
fn text(w: &[u16]) -> String {
    String::from_utf16_lossy(&w[..w.iter().position(|c| *c == 0).unwrap_or(w.len())])
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}
/// The names Windows uses for a network's security, or None when it needs more than one password.
fn security(auth: DOT11_AUTH_ALGORITHM, cipher: DOT11_CIPHER_ALGORITHM) -> Option<(&'static str, &'static str)> {
    let wpa = if cipher == DOT11_CIPHER_ALGO_TKIP { "TKIP" } else { "AES" };
    Some(match auth {
        DOT11_AUTH_ALGO_80211_OPEN if cipher == DOT11_CIPHER_ALGO_NONE => ("open", "none"),
        DOT11_AUTH_ALGO_OWE => ("OWE", "AES"),
        DOT11_AUTH_ALGO_WPA_PSK => ("WPAPSK", wpa),
        DOT11_AUTH_ALGO_RSNA_PSK => ("WPA2PSK", wpa),
        DOT11_AUTH_ALGO_WPA3_SAE => ("WPA3SAE", "AES"),
        _ => return None,
    })
}
/// What Windows wants to know about a network before joining it.
fn profile(name: &str, n: &Net, key: Option<&str>) -> Option<String> {
    let (auth, enc) = security(n.auth, n.cipher)?;
    let key = key.map(|k| {
        let raw = k.len() == 64 && k.bytes().all(|b| b.is_ascii_hexdigit());
        format!("<sharedKey><keyType>{}</keyType><protected>false</protected><keyMaterial>{}</keyMaterial></sharedKey>", if raw { "networkKey" } else { "passPhrase" }, escape(k))
    });
    Some(format!(
        r#"<?xml version="1.0"?><WLANProfile xmlns="http://www.microsoft.com/networking/WLAN/profile/v1"><name>{0}</name><SSIDConfig><SSID><hex>{1}</hex></SSID></SSIDConfig><connectionType>ESS</connectionType><connectionMode>auto</connectionMode><MSM><security><authEncryption><authentication>{auth}</authentication><encryption>{enc}</encryption><useOneX>false</useOneX></authEncryption>{2}</security></MSM></WLANProfile>"#,
        escape(name),
        hex(&n.ssid),
        key.unwrap_or_default()
    ))
}

impl Wifi {
    fn open() -> Option<Wifi> {
        unsafe {
            let (mut v, mut h) = (0, HANDLE::default());
            if WlanOpenHandle(2, None, &mut v, &mut h) != 0 {
                return None;
            }
            let mut l = std::ptr::null_mut();
            let card = (WlanEnumInterfaces(h, None, &mut l) == 0 && (*l).dwNumberOfItems > 0).then(|| (*l).InterfaceInfo[0].InterfaceGuid);
            if !l.is_null() {
                WlanFreeMemory(l as _);
            }
            let Some(card) = card else {
                WlanCloseHandle(h, None);
                return None;
            };
            WlanRegisterNotification(h, WLAN_NOTIFICATION_SOURCE_ACM, false, Some(heard), None, None, None);
            let w = Wifi { h, card, nets: HashMap::new(), scanned: Instant::now(), trying: None };
            WlanScan(w.h, &w.card, None, None, None);
            Some(w)
        }
    }

    /// The networks in reach, strongest of each name. Err when Windows will not say.
    fn list(&mut self) -> Result<Vec<Found>, u32> {
        if self.scanned.elapsed() > Duration::from_secs(12) && self.trying.is_none() {
            self.scanned = Instant::now();
            unsafe { WlanScan(self.h, &self.card, None, None, None) };
        }
        let mut out: Vec<Found> = vec![];
        self.nets.clear();
        unsafe {
            let mut l = std::ptr::null_mut();
            let e = WlanGetAvailableNetworkList(self.h, &self.card, 0, None, &mut l);
            if e != 0 {
                return Err(e);
            }
            let all = std::slice::from_raw_parts((&raw const (*l).Network) as *const WLAN_AVAILABLE_NETWORK, (*l).dwNumberOfItems as usize);
            for n in all {
                let ssid = &n.dot11Ssid.ucSSID[..(n.dot11Ssid.uSSIDLength as usize).min(32)];
                if ssid.is_empty() || n.dot11BssType != dot11_BSS_type_infrastructure {
                    continue;
                }
                let id = hex(ssid);
                let safe = security(n.dot11DefaultAuthAlgorithm, n.dot11DefaultCipherAlgorithm);
                let f = Found {
                    id: id.clone(),
                    name: String::from_utf8_lossy(ssid).into_owned(),
                    what: What::Net((n.wlanSignalQuality.min(99) / 25) as u8),
                    on: n.dwFlags & WLAN_AVAILABLE_NETWORK_CONNECTED != 0,
                    known: n.dwFlags & WLAN_AVAILABLE_NETWORK_HAS_PROFILE != 0,
                    locked: n.bSecurityEnabled.as_bool() && !matches!(safe, Some(("OWE", _))),
                    office: safe.is_none(),
                    battery: None,
                };
                // Windows lists a network once for itself and once for each way it was joined before.
                match out.iter_mut().find(|o| o.id == id) {
                    Some(o) if (f.on, f.known) <= (o.on, o.known) => continue,
                    Some(o) => *o = f,
                    None => out.push(f),
                }
                self.nets.insert(id, Net { ssid: ssid.to_vec(), profile: text(&n.strProfileName), auth: n.dot11DefaultAuthAlgorithm, cipher: n.dot11DefaultCipherAlgorithm });
            }
            WlanFreeMemory(l as _);
        }
        Ok(out)
    }

    fn join(&mut self, hub: &Hub, id: String, key: Option<String>) {
        let Some(n) = self.nets.get(&id).cloned() else { return };
        let mut name = n.profile.clone();
        let fresh = name.is_empty();
        let made;
        let e = unsafe {
            let mut e = 0;
            if fresh || key.is_some() {
                if fresh {
                    name = String::from_utf8_lossy(&n.ssid).into_owned();
                }
                let Some(xml) = profile(&name, &n, key.as_deref()).map(HSTRING::from) else { return };
                let mut why = 0;
                // For everyone on this PC, as Windows does it; for this account alone where that is not allowed.
                e = WlanSetProfile(self.h, &self.card, 0, &xml, PCWSTR::null(), !fresh, None, &mut why);
                if e == ERROR_ACCESS_DENIED.0 {
                    e = WlanSetProfile(self.h, &self.card, WLAN_PROFILE_USER, &xml, PCWSTR::null(), !fresh, None, &mut why);
                }
            }
            made = fresh && e == 0;
            if e == 0 {
                *ENDED.lock().unwrap_or_else(|e| e.into_inner()) = None;
                let name = HSTRING::from(&name);
                let p = WLAN_CONNECTION_PARAMETERS { wlanConnectionMode: wlan_connection_mode_profile, strProfile: PCWSTR(name.as_ptr()), dot11BssType: dot11_BSS_type_infrastructure, ..Default::default() };
                e = WlanConnect(self.h, &self.card, &p, None);
            }
            e
        };
        if e != 0 {
            crate::log::fault("asking Windows to join Wi-Fi", e as i64);
            return self.failed(hub, id, made, key.is_some());
        }
        set(hub, |s| (s.busy, s.note, s.password) = (Some(id.clone()), None, None));
        self.trying = Some((id, Instant::now() + Duration::from_secs(25), made));
    }
    fn failed(&mut self, hub: &Hub, id: String, made: bool, key: bool) {
        let locked = self.nets.get(&id).is_some_and(|n| security(n.auth, n.cipher).is_none_or(|s| !matches!(s.0, "open" | "OWE")));
        if let Some(n) = self.nets.get(&id).filter(|_| made) {
            // A network that never worked is not kept, or Windows would go on trying the wrong password.
            unsafe { WlanDeleteProfile(self.h, &self.card, &HSTRING::from(String::from_utf8_lossy(&n.ssid).as_ref()), None) };
        }
        let say = if locked || key { "Could not join. Check the password" } else { "Could not join this network" };
        set(hub, |s| (s.busy, s.note, s.password) = (None, Some((id.clone(), say.into())), locked.then_some(id)));
    }

    fn tick(&mut self, hub: &Hub) {
        if let Some((id, until, fresh)) = self.trying.clone() {
            let ended = ENDED.lock().unwrap_or_else(|e| e.into_inner()).take();
            match ended {
                Some(0) => {
                    crate::log::used("joined a Wi-Fi network");
                    self.trying = None;
                    set(hub, |s| (s.busy, s.note, s.password) = (None, None, None));
                }
                Some(why) => {
                    crate::log::fault("joining Wi-Fi", why as i64);
                    self.trying = None;
                    self.failed(hub, id, fresh, false);
                }
                None if Instant::now() > until => {
                    crate::log::fault("joining Wi-Fi, no answer", 0);
                    self.trying = None;
                    self.failed(hub, id, fresh, false);
                }
                None => {}
            }
        }
        match self.list() {
            Ok(mut l) => {
                let first = self.scanned.elapsed() < Duration::from_secs(4) && l.len() < 2;
                set(hub, |s| {
                    steady(&s.list, &mut l);
                    (s.list, s.blocked, s.looking) = (l, false, first);
                });
            }
            Err(e) => set(hub, |s| (s.blocked, s.looking) = (e == ERROR_ACCESS_DENIED.0, false)),
        }
    }
}

// ---- Bluetooth ----

type Seen = Arc<Mutex<HashMap<String, DeviceInformation>>>;
struct Blue {
    seen: Seen,
    watcher: DeviceWatcher,
    done: Arc<AtomicBool>,
    /// Battery levels by address, and when they were read.
    full: std::cell::RefCell<(Instant, HashMap<String, u8>)>,
}
impl Drop for Blue {
    fn drop(&mut self) {
        let _ = self.watcher.Stop();
    }
}
pub const ADDRESS: &str = "System.Devices.Aep.DeviceAddress";
pub const CONNECTED: &str = "System.Devices.Aep.IsConnected";
const CAN_PAIR: &str = "System.Devices.Aep.CanPair";
pub const CATEGORY: &str = "System.Devices.Aep.Category";
const CONTAINER: &str = "System.Devices.Aep.ContainerId";

pub fn prop(d: &DeviceInformation, name: &str) -> Option<IPropertyValue> {
    d.Properties().ok()?.Lookup(&HSTRING::from(name)).ok()?.cast().ok()
}
pub fn yes(d: &DeviceInformation, name: &str) -> bool {
    prop(d, name).is_some_and(|v| v.GetBoolean().unwrap_or(false))
}
/// Its address as twelve hex digits.
pub fn address(d: &DeviceInformation) -> Option<String> {
    let a = prop(d, ADDRESS)?.GetString().ok()?.to_string().replace(':', "").to_lowercase();
    (a.len() == 12).then_some(a)
}
/// What it calls itself, for `sort_of`.
pub fn category(d: &DeviceInformation) -> String {
    let mut kinds = windows::core::Array::new();
    if let Some(v) = prop(d, CATEGORY) {
        let _ = v.GetStringArray(&mut kinds);
    }
    kinds.iter().map(|k| k.to_string()).collect::<Vec<_>>().join(" ")
}
pub fn sort_of(categories: &str) -> What {
    let c = categories.to_lowercase();
    let has = |l: &[&str]| l.iter().any(|w| c.contains(w));
    if has(&["audio", "headphone", "headset", "speaker"]) {
        What::Audio
    } else if has(&["keyboard"]) {
        What::Keyboard
    } else if has(&["mouse", "pointing"]) {
        What::Mouse
    } else if has(&["phone"]) {
        What::Phone
    } else if has(&["computer", "laptop", "desktop", "tablet"]) {
        What::Computer
    } else {
        What::Other
    }
}

impl Blue {
    fn open() -> windows::core::Result<Blue> {
        // Both kinds of Bluetooth: classic and low energy.
        let q = HSTRING::from(r#"System.Devices.Aep.ProtocolId:="{e0cbf06c-cd8b-4647-bb8a-263b43f0f974}" OR System.Devices.Aep.ProtocolId:="{bb7bb05e-5972-42b5-94fc-76eaa7084d49}""#);
        let names: windows_collections::IIterable<HSTRING> = [ADDRESS, CONNECTED, CAN_PAIR, CATEGORY, CONTAINER].map(HSTRING::from).to_vec().into();
        let watcher = DeviceInformation::CreateWatcherWithKindAqsFilterAndAdditionalProperties(&q, &names, DeviceInformationKind::AssociationEndpoint)?;
        let (seen, done): (Seen, _) = (Default::default(), Arc::new(AtomicBool::new(false)));
        let s = seen.clone();
        watcher.Added(&TypedEventHandler::new(move |_, d: windows::core::Ref<DeviceInformation>| {
            if let Some(d) = d.as_ref() {
                s.lock().unwrap_or_else(|e| e.into_inner()).insert(d.Id()?.to_string(), d.clone());
            }
            Ok(())
        }))?;
        let s = seen.clone();
        watcher.Updated(&TypedEventHandler::new(move |_, u: windows::core::Ref<DeviceInformationUpdate>| {
            if let Some(u) = u.as_ref() {
                if let Some(d) = s.lock().unwrap_or_else(|e| e.into_inner()).get(&u.Id()?.to_string()) {
                    d.Update(u)?;
                }
            }
            Ok(())
        }))?;
        let s = seen.clone();
        watcher.Removed(&TypedEventHandler::new(move |_, u: windows::core::Ref<DeviceInformationUpdate>| {
            if let Some(u) = u.as_ref() {
                s.lock().unwrap_or_else(|e| e.into_inner()).remove(&u.Id()?.to_string());
            }
            Ok(())
        }))?;
        let d = done.clone();
        watcher.EnumerationCompleted(&TypedEventHandler::new(move |_, _| {
            d.store(true, Relaxed);
            Ok(())
        }))?;
        watcher.Start()?;
        Ok(Blue { seen, watcher, done, full: (Instant::now() - Duration::from_secs(3), HashMap::new()).into() })
    }

    fn list(&self) -> Vec<Found> {
        let mut by: HashMap<String, Found> = HashMap::new();
        for (id, d) in self.seen.lock().unwrap_or_else(|e| e.into_inner()).iter() {
            let name = d.Name().unwrap_or_default().to_string();
            let known = d.Pairing().and_then(|p| p.IsPaired()).unwrap_or(false);
            if name.trim().is_empty() || !(known || yes(d, CAN_PAIR)) {
                continue;
            }
            let f = Found { id: id.clone(), name, what: sort_of(&category(d)), on: known && yes(d, CONNECTED), known, locked: false, office: false, battery: None };
            // Some devices speak both kinds of Bluetooth from one address.
            let key = address(d).unwrap_or(id.clone());
            let better = by.get(&key).is_none_or(|o| (f.on, f.known, f.what != What::Other) > (o.on, o.known, o.what != What::Other));
            if better {
                by.insert(key, f);
            }
        }
        // Asking for the levels takes a few milliseconds, so not at every look.
        let mut full = self.full.borrow_mut();
        if full.0.elapsed() > Duration::from_secs(4) {
            *full = (Instant::now(), by.iter().filter(|(_, f)| f.on).filter_map(|(a, _)| Some((a.clone(), crate::battery::of(a)?))).collect());
        }
        by.into_iter().map(|(a, f)| Found { battery: full.1.get(&a).copied().filter(|_| f.on), ..f }).collect()
    }
    fn find(&self, id: &str) -> Option<(DeviceInformation, Seen)> {
        let d = self.seen.lock().unwrap_or_else(|e| e.into_inner()).get(id).cloned()?;
        Some((d, self.seen.clone()))
    }
}

/// Asks the sound drivers of a Bluetooth device to connect or let go. False when it has none.
fn audio(device: &DeviceInformation, on: bool) -> bool {
    let home = prop(device, CONTAINER).and_then(|v| v.GetGuid().ok());
    let address = address(device).unwrap_or_default();
    let mut any = false;
    unsafe {
        let Ok(en) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else { return false };
        let Ok(all) = en.EnumAudioEndpoints(eAll, DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0)) else { return false };
        for i in 0..all.GetCount().unwrap_or(0) {
            let go = || -> windows::core::Result<bool> {
                let end = all.Item(i)?;
                let at = end.Activate::<IDeviceTopology>(CLSCTX_ALL, None)?.GetConnector(0)?.GetDeviceIdConnectedTo()?;
                let path = at.to_string().unwrap_or_default().to_lowercase();
                let ks = en.GetDevice(PCWSTR(at.0));
                CoTaskMemFree(Some(at.0 as _));
                let same = home.is_some_and(|h| container(&end) == Some(h)) || (address.len() == 12 && path.contains(&address));
                if !same || !path.contains("bth") {
                    return Ok(false);
                }
                let what = if on { KSPROPERTY_ONESHOT_RECONNECT } else { KSPROPERTY_ONESHOT_DISCONNECT };
                let mut p = KSIDENTIFIER::default();
                p.Anonymous.Anonymous = KSIDENTIFIER_0_0 { Set: KSPROPSETID_BtAudio, Id: what.0 as u32, Flags: KSPROPERTY_TYPE_GET };
                let mut n = 0;
                ks?.Activate::<IKsControl>(CLSCTX_ALL, None)?.KsProperty(&p, size_of_val(&p) as u32, std::ptr::null_mut(), 0, &mut n)?;
                Ok(true)
            };
            any |= go().unwrap_or(false);
        }
    }
    any
}
/// The physical device a sound output belongs to.
unsafe fn container(d: &IMMDevice) -> Option<GUID> {
    let key = PROPERTYKEY { fmtid: GUID::from_u128(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c), pid: 2 };
    unsafe {
        let v = d.OpenPropertyStore(STGM_READ).ok()?.GetValue(&key).ok()?;
        let v = &v.Anonymous.Anonymous;
        (v.vt == windows::Win32::System::Variant::VT_CLSID && !v.Anonymous.puuid.is_null()).then(|| *v.Anonymous.puuid)
    }
}

/// The person's answer to a number shown by both sides.
static ANSWER: Mutex<Option<bool>> = Mutex::new(None);

fn pair(hub: &Arc<Hub>, d: &DeviceInformation) -> windows::core::Result<bool> {
    let c = d.Pairing()?.Custom()?;
    let h = hub.clone();
    c.PairingRequested(&TypedEventHandler::new(move |_, a: windows::core::Ref<DevicePairingRequestedEventArgs>| {
        let Some(a) = a.as_ref() else { return Ok(()) };
        match a.PairingKind()? {
            DevicePairingKinds::ConfirmPinMatch => {
                let wait = a.GetDeferral()?;
                *ANSWER.lock().unwrap_or_else(|e| e.into_inner()) = None;
                let pin = a.Pin()?.to_string();
                set(&h, |s| s.pin = Some((pin, true)));
                let until = Instant::now() + Duration::from_secs(30);
                let same = loop {
                    if let Some(v) = ANSWER.lock().unwrap_or_else(|e| e.into_inner()).take() {
                        break v;
                    }
                    if Instant::now() > until {
                        break false;
                    }
                    std::thread::sleep(Duration::from_millis(60));
                };
                set(&h, |s| s.pin = None);
                if same {
                    a.Accept()?;
                }
                wait.Complete()?;
            }
            DevicePairingKinds::DisplayPin => {
                let pin = a.Pin()?.to_string();
                set(&h, |s| s.pin = Some((pin, false)));
                a.Accept()?;
            }
            // Older speakers and headsets have a fixed number, nearly always this one.
            DevicePairingKinds::ProvidePin => a.AcceptWithPin(&HSTRING::from("0000"))?,
            _ => a.Accept()?,
        }
        Ok(())
    }))?;
    let r = c.PairAsync(DevicePairingKinds::ConfirmOnly | DevicePairingKinds::ProvidePin | DevicePairingKinds::DisplayPin | DevicePairingKinds::ConfirmPinMatch)?.join()?.Status()?;
    if r == DevicePairingResultStatus::Paired {
        crate::log::used("paired a Bluetooth device");
    } else {
        crate::log::fault("pairing Bluetooth", r.0 as i64);
    }
    Ok(r == DevicePairingResultStatus::Paired || r == DevicePairingResultStatus::AlreadyPaired)
}

/// Pairs if need be, connects or lets go, and says how it went.
fn device(hub: Arc<Hub>, d: DeviceInformation, seen: Seen, on: bool) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let id = d.Id().unwrap_or_default().to_string();
    let known = d.Pairing().and_then(|p| p.IsPaired()).unwrap_or(false);
    let mut say = None;
    if on && !known && !pair(&hub, &d).unwrap_or(false) {
        say = Some("Could not pair. Put it in pairing mode and try again");
    } else {
        let linked = || seen.lock().unwrap_or_else(|e| e.into_inner()).get(&id).is_some_and(|d| yes(d, CONNECTED));
        // Just after pairing, its sound drivers take a few seconds to appear.
        let until = Instant::now() + Duration::from_secs(if known { 9 } else { 14 });
        let (mut sound, mut asked) = (false, Instant::now() - Duration::from_secs(9));
        while linked() != on && Instant::now() < until {
            if asked.elapsed() > Duration::from_secs(4) {
                asked = Instant::now();
                sound |= audio(&d, on);
                if known && !sound {
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        if linked() != on {
            crate::log::fault(if on { "connecting Bluetooth" } else { "disconnecting Bluetooth" }, sound as i64);
            say = match (on, sound) {
                (true, true) => Some("No answer. Is it on and close by?"),
                (true, false) if known => Some("Switch it on: it connects by itself"),
                (false, false) => Some("Switch it off to disconnect it"),
                _ => None,
            };
        }
    }
    set(&hub, |s| (s.busy, s.pin, s.note) = (None, None, say.map(|t| (id, t.into()))));
}

pub fn run(hub: Arc<Hub>, rx: Receiver<Ask>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let (mut wifi, mut blue): (Option<Wifi>, Option<Blue>) = (None, None);
    let mut show = None;
    loop {
        let m = if show.is_some() {
            match rx.recv_timeout(Duration::from_millis(350)) {
                Err(RecvTimeoutError::Disconnected) => return,
                m => m.ok(),
            }
        } else {
            match rx.recv() {
                Err(_) => return,
                m => m.ok(),
            }
        };
        match m {
            Some(Ask::Look(w)) => {
                if w != show {
                    if w.is_some() {
                        set(&hub, |s| *s = Nearby { looking: true, ..Default::default() });
                    }
                    (wifi, blue) = (None, None);
                }
                show = w;
            }
            Some(Ask::Same(v)) => *ANSWER.lock().unwrap_or_else(|e| e.into_inner()) = Some(v),
            Some(Ask::Join(id, key)) => {
                if let Some(w) = &mut wifi {
                    w.join(&hub, id, key);
                } else if let Some((d, seen)) = blue.as_ref().and_then(|b| b.find(&id)) {
                    set(&hub, |s| (s.busy, s.note) = (Some(id), None));
                    let h = hub.clone();
                    std::thread::spawn(move || device(h, d, seen, true));
                }
            }
            Some(Ask::Leave(id)) => {
                if let Some(w) = &wifi {
                    unsafe { WlanDisconnect(w.h, &w.card, None) };
                } else if let Some((d, seen)) = blue.as_ref().and_then(|b| b.find(&id)) {
                    set(&hub, |s| (s.busy, s.note) = (Some(id), None));
                    let h = hub.clone();
                    std::thread::spawn(move || device(h, d, seen, false));
                }
            }
            None => {}
        }
        let on = |r: Option<bool>| r == Some(true);
        let sys = {
            let s = hub.lock();
            (s.sys.wifi, s.sys.bluetooth)
        };
        match show {
            Some(Radio::Wifi) if on(sys.0) => {
                if wifi.is_none() {
                    wifi = Wifi::open();
                }
                match &mut wifi {
                    Some(w) => w.tick(&hub),
                    None => set(&hub, |s| s.looking = false),
                }
            }
            Some(Radio::Bluetooth) if on(sys.1) => {
                if blue.is_none() {
                    blue = Blue::open().ok();
                }
                match &blue {
                    Some(b) => {
                        let mut l = b.list();
                        set(&hub, |s| {
                            steady(&s.list, &mut l);
                            (s.list, s.looking) = (l, !b.done.load(Relaxed));
                        });
                    }
                    None => set(&hub, |s| s.looking = false),
                }
            }
            Some(_) => {
                // Switched off: begin afresh when it is on again.
                (wifi, blue) = (None, None);
                set(&hub, |s| *s = Nearby { looking: true, ..Default::default() });
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_says_what_windows_needs() {
        let n = Net { ssid: "Tom & Jo's".into(), profile: String::new(), auth: DOT11_AUTH_ALGO_RSNA_PSK, cipher: DOT11_CIPHER_ALGO_CCMP };
        let x = profile("Tom & Jo's", &n, Some("a<b>\"c\"&d")).unwrap();
        assert!(x.contains("<name>Tom &amp; Jo&apos;s</name>") && x.contains("<hex>546F6D2026204A6F2773</hex>"), "{x}");
        assert!(x.contains("<keyType>passPhrase</keyType>") && x.contains("<keyMaterial>a&lt;b&gt;&quot;c&quot;&amp;d</keyMaterial>"));
        assert!(profile("x", &n, Some(&"0f".repeat(32))).unwrap().contains("<keyType>networkKey</keyType>"));
        let open = Net { auth: DOT11_AUTH_ALGO_80211_OPEN, cipher: DOT11_CIPHER_ALGO_NONE, ..n.clone() };
        assert!(!profile("x", &open, None).unwrap().contains("sharedKey"));
        assert!(profile("x", &Net { auth: DOT11_AUTH_ALGO_RSNA, ..n }, None).is_none(), "an office network");
    }

    #[test]
    fn the_nearest_come_first() {
        let f = |name: &str, n, on, known| Found { id: name.into(), name: name.into(), what: What::Net(n), on, known, locked: true, office: false, battery: None };
        let mut l = vec![f("weak", 0, false, false), f("strong", 3, false, false), f("mine", 1, true, true), f("saved", 0, false, true)];
        order(&mut l);
        assert_eq!(l.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["mine", "saved", "strong", "weak"]);
        let mut m = vec![f("new", 3, false, false), f("strong", 0, false, false), f("weak", 3, false, false)];
        steady(&l, &mut m);
        assert_eq!(m.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["strong", "weak", "new"], "rows stay put");
        assert_eq!([sort_of("Audio.Headphone"), sort_of("Input.Mouse"), sort_of("Communication.Phone.Smartphone"), sort_of("")], [What::Audio, What::Mouse, What::Phone, What::Other]);
    }

    /// Looks around for real, joining nothing. Prints how many of each kind, not their names.
    #[test]
    #[ignore]
    fn live_look_around() {
        let hub = Hub::new();
        hub.lock().sys.wifi = Some(true);
        hub.lock().sys.bluetooth = Some(true);
        let (tx, rx) = std::sync::mpsc::channel();
        let h = hub.clone();
        let t = std::thread::spawn(move || run(h, rx));
        for (r, secs) in [(Radio::Wifi, 5), (Radio::Bluetooth, 6)] {
            tx.send(Ask::Look(Some(r))).unwrap();
            std::thread::sleep(Duration::from_secs(secs));
            let n = hub.lock().near.clone();
            let c = |f: fn(&&Found) -> bool| n.list.iter().filter(f).count();
            println!("{r:?}: {} found, {} on, {} known, {} office, looking {} blocked {}, kinds {:?}", n.list.len(), c(|f| f.on), c(|f| f.known), c(|f| f.office), n.looking, n.blocked, n.list.iter().map(|f| f.what).collect::<Vec<_>>());
        }
        tx.send(Ask::Look(None)).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        drop(tx);
        t.join().unwrap();
    }
}
