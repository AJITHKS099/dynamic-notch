//! Volume, microphone mute, levels and the spectrum behind the visualizer.

use crate::state::*;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::{implement, w, Result, GUID, PCWSTR};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::Endpoints::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::{PropVariantToStringAlloc, PropVariantToUInt32};
use windows::Win32::System::Com::*;

pub const N: usize = 1024;

/// In-place radix-2 FFT; returns magnitudes of the first half.
pub fn spectrum(s: &[f32; N]) -> Vec<f32> {
    let mut re: Vec<f32> = (0..N)
        .map(|i| {
            let j = (i as u32).reverse_bits() >> (32 - N.trailing_zeros());
            let j = j as usize;
            s[j] * (0.5 - 0.5 * (std::f32::consts::TAU * j as f32 / N as f32).cos())
        })
        .collect();
    let mut im = vec![0.0f32; N];
    let mut len = 2;
    while len <= N {
        let ang = -std::f32::consts::TAU / len as f32;
        for st in (0..N).step_by(len) {
            for k in 0..len / 2 {
                let (s, c) = (ang * k as f32).sin_cos();
                let (a, b) = (st + k, st + k + len / 2);
                let (tr, ti) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - tr, im[a] - ti);
                (re[a], im[a]) = (re[a] + tr, im[a] + ti);
            }
        }
        len *= 2;
    }
    (0..N / 2).map(|i| re[i].hypot(im[i]) / (N as f32 / 4.0)).collect()
}

/// Five loudness bands, low to high, each 0 to 1.
pub fn bands(mag: &[f32], rate: f32) -> [f32; 5] {
    let edges = [40.0, 140.0, 400.0, 1200.0, 3500.0, 12000.0];
    let hz = rate / N as f32;
    std::array::from_fn(|i| {
        let a = ((edges[i] / hz).round() as usize).max(1);
        let b = ((edges[i + 1] / hz).round() as usize).clamp(a + 1, mag.len());
        let peak = mag[a.min(b - 1)..b].iter().cloned().fold(0.0, f32::max);
        // Highs carry far less energy than lows, so lift them.
        let db = 20.0 * (peak + 1e-6).log10() + i as f32 * 5.0;
        ((db + 52.0) / 44.0).clamp(0.0, 1.0)
    })
}

struct Loopback {
    client: IAudioClient,
    cap: IAudioCaptureClient,
    ch: usize,
    rate: f32,
    ring: Box<[f32; N]>,
    at: usize,
    last: Instant,
}

impl Loopback {
    unsafe fn open(dev: &IMMDevice) -> Result<Loopback> {
        let client: IAudioClient = dev.Activate(CLSCTX_ALL, None)?;
        let f = client.GetMixFormat()?;
        let (ch, rate, bits) = ((*f).nChannels as usize, (*f).nSamplesPerSec as f32, (*f).wBitsPerSample);
        let ok = client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 2_000_000, 0, f, None);
        CoTaskMemFree(Some(f as _));
        ok?;
        if bits != 32 {
            return Err(windows::Win32::Foundation::E_NOTIMPL.into());
        }
        let cap: IAudioCaptureClient = client.GetService()?;
        client.Start()?;
        Ok(Loopback { client, cap, ch, rate, ring: Box::new([0.0; N]), at: 0, last: Instant::now() })
    }
    unsafe fn read(&mut self) -> Result<[f32; 5]> {
        while self.cap.GetNextPacketSize()? > 0 {
            let (mut p, mut n, mut fl) = (std::ptr::null_mut(), 0u32, 0u32);
            self.cap.GetBuffer(&mut p, &mut n, &mut fl, None, None)?;
            let silent = fl & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
            if !silent && !p.is_null() {
                let d = std::slice::from_raw_parts(p as *const f32, n as usize * self.ch);
                for fr in d.chunks_exact(self.ch) {
                    self.ring[self.at] = fr.iter().sum::<f32>() / self.ch as f32;
                    self.at = (self.at + 1) % N;
                }
                self.last = Instant::now();
            }
            self.cap.ReleaseBuffer(n)?;
        }
        if self.last.elapsed() > Duration::from_millis(120) {
            return Ok([0.0; 5]);
        }
        let mut o = [0.0; N];
        for (i, v) in o.iter_mut().enumerate() {
            *v = self.ring[(self.at + i) % N];
        }
        Ok(bands(&spectrum(&o), self.rate))
    }
}
impl Drop for Loopback {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

struct Side {
    id: String,
    name: String,
    dev: IMMDevice,
    vol: IAudioEndpointVolume,
    meter: IAudioMeterInformation,
}

/// Windows' word that the volume was changed, by keys, an app or a headset.
#[implement(IAudioEndpointVolumeCallback)]
struct Ear(Sender<AudioCmd>);
impl IAudioEndpointVolumeCallback_Impl for Ear_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        let _ = self.0.send(AudioCmd::Turned);
        Ok(())
    }
}
/// Keeps listening to one output for as long as it lives.
struct Heard {
    id: String,
    vol: IAudioEndpointVolume,
    ear: IAudioEndpointVolumeCallback,
}
impl Heard {
    fn new(o: &Side, tx: &Sender<AudioCmd>) -> Heard {
        let ear: IAudioEndpointVolumeCallback = Ear(tx.clone()).into();
        let _ = unsafe { o.vol.RegisterControlChangeNotify(&ear) };
        Heard { id: o.id.clone(), vol: o.vol.clone(), ear }
    }
}
impl Drop for Heard {
    fn drop(&mut self) {
        let _ = unsafe { self.vol.UnregisterControlChangeNotify(&self.ear) };
    }
}

/// Windows' word that a sound device came or went.
#[implement(IMMNotificationClient)]
struct Plugs(Sender<AudioCmd>);
impl Plugs_Impl {
    fn say(&self) -> Result<()> {
        let _ = self.0.send(AudioCmd::Plugs);
        Ok(())
    }
}
impl IMMNotificationClient_Impl for Plugs_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        self.say()
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        self.say()
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        self.say()
    }
    fn OnDefaultDeviceChanged(&self, _: EDataFlow, _: ERole, _: &PCWSTR) -> Result<()> {
        self.say()
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

const FORM: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x1da5d803_d492_4edd_8c23_e0c0ffee7f0e), pid: 0 };
const MAKER: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0), pid: 24 };

/// What to call something plugged in, from Windows' name, its form and what it hangs on. None for anything
/// that is not worth a word: built-in speakers, monitors, and Bluetooth, which speaks for itself.
fn plug(name: &str, form: u32, on: &str) -> Option<String> {
    let usb = on.eq_ignore_ascii_case("USB");
    let worn = form == Headphones.0 as u32 || form == Headset.0 as u32;
    if on.to_uppercase().starts_with("BTH") || !(usb || worn) {
        return None;
    }
    // "Headphones (Realtek Audio)": the maker's name says more only when it is the headset's own.
    let (kind, maker) = name.split_once(" (").map_or((name, ""), |(k, m)| (k, m.strip_suffix(')').unwrap_or(m)));
    Some(if usb && !maker.is_empty() { maker } else { kind }.trim().to_string()).filter(|s| !s.is_empty())
}
/// Everything plugged in now: id and name.
unsafe fn plugs(en: &IMMDeviceEnumerator) -> Result<Vec<(String, String)>> {
    let all = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
    let mut out = vec![];
    for i in 0..all.GetCount()? {
        let one = || -> Result<Option<(String, String)>> {
            let d = all.Item(i)?;
            let s = d.OpenPropertyStore(STGM_READ)?;
            let text = |k| -> Result<String> {
                let p = PropVariantToStringAlloc(&s.GetValue(k)?)?;
                let t = p.to_string().unwrap_or_default();
                CoTaskMemFree(Some(p.0 as _));
                Ok(t)
            };
            let form = PropVariantToUInt32(&s.GetValue(&FORM)?).unwrap_or(0);
            let Some(name) = plug(&text(&PKEY_Device_FriendlyName)?, form, &text(&MAKER).unwrap_or_default()) else { return Ok(None) };
            let p = d.GetId()?;
            let id = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as _));
            Ok(Some((id, name)))
        };
        out.extend(one().ok().flatten());
    }
    Ok(out)
}

unsafe fn side(en: &IMMDeviceEnumerator, flow: EDataFlow, old: Option<Side>) -> Option<Side> {
    let dev = en.GetDefaultAudioEndpoint(flow, eConsole).ok()?;
    let idp = dev.GetId().ok()?;
    let id = idp.to_string().unwrap_or_default();
    CoTaskMemFree(Some(idp.0 as _));
    if let Some(o) = old.filter(|o| o.id == id) {
        return Some(o);
    }
    let name = (|| -> Result<String> {
        let v = dev.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?;
        let p = PropVariantToStringAlloc(&v)?;
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as _));
        Ok(s)
    })()
    .unwrap_or_default();
    Some(Side { vol: dev.Activate(CLSCTX_ALL, None).ok()?, meter: dev.Activate(CLSCTX_ALL, None).ok()?, id, name, dev })
}

/// Opens the microphone so its level meter runs. The sound itself is never read.
unsafe fn listen(dev: &IMMDevice) -> Result<IAudioClient> {
    let c: IAudioClient = dev.Activate(CLSCTX_ALL, None)?;
    let f = c.GetMixFormat()?;
    let ok = c.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 2_000_000, 0, f, None);
    CoTaskMemFree(Some(f as _));
    ok?;
    c.Start()?;
    Ok(c)
}

pub fn run(hub: Arc<Hub>, tx: Sender<AudioCmd>, rx: Receiver<AudioCmd>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let Ok(en) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else { return };
        let (mut out, mut mic): (Option<Side>, Option<Side>) = (None, None);
        let mut look = Instant::now() - Duration::from_secs(9);
        let mut lb: Option<(String, Loopback)> = None;
        let mut mic_on: Option<(String, IAudioClient)> = None;
        let mut failed = Instant::now() - Duration::from_secs(9);
        let watch: IMMNotificationClient = Plugs(tx.clone()).into();
        let _ = en.RegisterEndpointNotificationCallback(&watch);
        let mut there = plugs(&en).unwrap_or_default();
        // Drivers come and go in several steps, so it looks once they have settled.
        let mut settle: Option<Instant> = None;
        let mut heard: Option<Heard> = None;
        // The volume last heard of, and until when a change comes from switching devices and not from a person.
        let mut known = (0.0, false);
        let mut own = Instant::now();
        loop {
            let mut turned = false;
            let busy = lb.is_some() || mic_on.is_some();
            // Opening the notch asks at once, so while it is closed this can take its time.
            let wants = &hub.wants;
            let ms = if busy {
                28
            } else if wants.agents.load(Relaxed) || wants.spectrum.load(Relaxed) {
                200
            } else if hub.maximized.load(Relaxed) {
                1000
            } else {
                500
            };
            let ms = settle.map_or(ms, |t| ms.min(t.saturating_duration_since(Instant::now()).as_millis() as u64 + 1));
            match rx.recv_timeout(Duration::from_millis(ms)) {
                Ok(c) => {
                    let null = std::ptr::null();
                    match c {
                        AudioCmd::Look => {}
                        AudioCmd::Turned => turned = true,
                        AudioCmd::Plugs => {
                            settle = Some(Instant::now() + Duration::from_millis(450));
                            look = Instant::now() - Duration::from_secs(9);
                        }
                        AudioCmd::Volume(v) => {
                            if let Some(o) = &out {
                                let _ = o.vol.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), null);
                                if v > 0.0 {
                                    let _ = o.vol.SetMute(false, null);
                                }
                            }
                        }
                        AudioCmd::ToggleMute => {
                            if let Some(o) = &out {
                                let m = o.vol.GetMute().is_ok_and(|m| m.as_bool());
                                let _ = o.vol.SetMute(!m, null);
                            }
                        }
                        AudioCmd::ToggleMic => {
                            // Every input device follows, so no app keeps hearing the user.
                            let muted = mic.as_ref().is_some_and(|m| m.vol.GetMute().is_ok_and(|b| b.as_bool()));
                            if let Ok(all) = en.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE) {
                                for i in 0..all.GetCount().unwrap_or(0) {
                                    if let Ok(v) = all.Item(i).and_then(|d| d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)) {
                                        let _ = v.SetMute(!muted, null);
                                    }
                                }
                            }
                        }
                        AudioCmd::TestSpeakers => {
                            let _ = PlaySoundW(w!("SystemAsterisk"), None, SND_ALIAS | SND_ASYNC);
                        }
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
                Err(_) => {}
            }
            if look.elapsed() > Duration::from_secs(2) {
                look = Instant::now();
                out = side(&en, eRender, out);
                mic = side(&en, eCapture, mic);
                if out.as_ref().map(|o| &o.id) != heard.as_ref().map(|h| &h.id) {
                    heard = out.as_ref().map(|o| Heard::new(o, &tx));
                    own = Instant::now() + Duration::from_millis(2500);
                }
            }
            if settle.is_some_and(|t| t <= Instant::now()) {
                settle = None;
                if let Ok(now) = plugs(&en) {
                    let say = |name: &str, text: &str| {
                        crate::notify::tell(&hub, crate::notify::Notice { face: crate::notify::Face::Device(crate::near::What::Audio, None), title: crate::notify::tidy(name), text: text.into(), open: None, at: Instant::now() });
                    };
                    there.iter().filter(|t| !now.iter().any(|n| n.0 == t.0)).for_each(|t| say(&t.1, "Disconnected"));
                    now.iter().filter(|n| !there.iter().any(|t| n.0 == t.0)).for_each(|n| say(&n.1, "Connected"));
                    there = now;
                }
            }
            let mut a = Audio::default();
            if let Some(o) = &out {
                a.volume = o.vol.GetMasterVolumeLevelScalar().unwrap_or(0.0);
                a.muted = o.vol.GetMute().is_ok_and(|b| b.as_bool());
                a.out_level = o.meter.GetPeakValue().unwrap_or(0.0);
                a.out_name = o.name.clone();
            }
            if Instant::now() < own {
                known = (a.volume, a.muted);
                turned = false;
            }
            if turned {
                crate::osd::touched(Knob::Volume);
            }
            if turned && known != (a.volume, a.muted) {
                known = (a.volume, a.muted);
                hub.lock().knob = Some(Knob::Volume);
            }
            let want = hub.wants.spectrum.load(Relaxed);
            let oid = out.as_ref().map(|o| o.id.as_str()).unwrap_or("");
            if lb.as_ref().is_some_and(|l| !want || l.0 != oid) {
                lb = None;
            }
            if want && lb.is_none() && failed.elapsed() > Duration::from_secs(3) {
                match out.as_ref().map(|o| (o.id.clone(), Loopback::open(&o.dev))) {
                    Some((id, Ok(l))) => lb = Some((id, l)),
                    _ => failed = Instant::now(),
                }
            }
            if let Some((_, l)) = &mut lb {
                match l.read() {
                    Ok(b) => a.bands = b,
                    Err(_) => {
                        lb = None;
                        failed = Instant::now();
                    }
                }
            }
            if let Some(m) = &mic {
                a.has_mic = true;
                a.mic_muted = m.vol.GetMute().is_ok_and(|b| b.as_bool());
                a.mic_name = m.name.clone();
                let want = hub.wants.mic_level.load(Relaxed);
                if mic_on.as_ref().is_some_and(|x| !want || x.0 != m.id) {
                    mic_on = None;
                }
                if want && mic_on.is_none() {
                    mic_on = listen(&m.dev).ok().map(|c| (m.id.clone(), c));
                }
                if mic_on.is_some() {
                    a.mic_level = m.meter.GetPeakValue().unwrap_or(0.0);
                }
            } else {
                mic_on = None;
            }
            let wake = {
                let mut s = hub.lock();
                let o = &s.audio;
                // While levels run, the visualizer draws on its own; wake it only when sound begins.
                let begins = o.bands.iter().all(|v| *v <= 0.0) && a.bands.iter().any(|v| *v > 0.0);
                let w = mic_on.is_some() || begins || (o.volume - a.volume).abs() > 0.001 || o.muted != a.muted || o.mic_muted != a.mic_muted || o.has_mic != a.has_mic || o.out_name != a.out_name;
                s.audio = a;
                w
            };
            if wake {
                hub.wake();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32) -> [f32; N] {
        std::array::from_fn(|i| 0.5 * (std::f32::consts::TAU * hz * i as f32 / 48000.0).sin())
    }

    #[test]
    #[ignore = "moves this PC's volume by two percent"]
    fn live_a_change_from_outside_is_shown() {
        let hub = Hub::new();
        let (tx, rx) = std::sync::mpsc::channel();
        let (h, t) = (hub.clone(), tx.clone());
        std::thread::spawn(move || run(h, t, rx));
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).unwrap();
            println!("plugged in now: {}", plugs(&en).unwrap().len());
            let v: IAudioEndpointVolume = en.GetDefaultAudioEndpoint(eRender, eConsole).unwrap().Activate(CLSCTX_ALL, None).unwrap();
            let was = v.GetMasterVolumeLevelScalar().unwrap();
            std::thread::sleep(Duration::from_millis(3200));
            assert_eq!(hub.lock().knob.take(), None, "nobody has touched it yet");
            let t = Instant::now();
            v.SetMasterVolumeLevelScalar(if was > 0.5 { was - 0.02 } else { was + 0.02 }, std::ptr::null()).unwrap();
            while hub.lock().knob.is_none() && t.elapsed() < Duration::from_secs(2) {
                std::thread::sleep(Duration::from_millis(1));
            }
            let took = t.elapsed();
            v.SetMasterVolumeLevelScalar(was, std::ptr::null()).unwrap();
            println!("heard after {took:?}");
            assert_eq!(hub.lock().knob, Some(Knob::Volume));
            assert!(took < Duration::from_millis(200));
        }
    }

    #[test]
    fn only_things_plugged_in_get_a_word() {
        let (h, s) = (Headphones.0 as u32, Speakers.0 as u32);
        assert_eq!(plug("Headphones (Realtek(R) Audio)", h, "INTELAUDIO").as_deref(), Some("Headphones"));
        assert_eq!(plug("Speakers (Cloud II (2nd))", s, "USB").as_deref(), Some("Cloud II (2nd)"));
        assert_eq!(plug("Headset", Headset.0 as u32, "HDAUDIO").as_deref(), Some("Headset"));
        assert_eq!(plug("Speakers (Realtek(R) Audio)", s, "INTELAUDIO"), None);
        assert_eq!(plug("Headphones (Buds)", h, "BTHENUM"), None, "Bluetooth tells its battery too");
        assert_eq!(plug("LG (NVIDIA High Definition Audio)", DigitalAudioDisplayDevice.0 as u32, "HDAUDIO"), None);
    }

    #[test]
    fn spectrum_peaks_at_the_tone() {
        let m = spectrum(&tone(3000.0));
        let top = m.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap();
        assert_eq!(top.0, 64);
        assert!((top.1 - 0.5).abs() < 0.05, "magnitude {}", top.1);
    }

    #[test]
    fn bands_follow_pitch_and_silence_is_zero() {
        let lit = |hz| {
            // Quiet enough that no band is pinned at the top.
            let b = bands(&spectrum(&tone(hz).map(|v| v * 0.1)), 48000.0);
            b.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0
        };
        assert_eq!(lit(94.0), 0);
        assert_eq!(lit(2000.0), 3);
        assert_eq!(bands(&spectrum(&[0.0; N]), 48000.0), [0.0; 5]);
    }
}
