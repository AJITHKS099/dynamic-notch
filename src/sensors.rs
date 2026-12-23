//! Graphics use and temperatures from Windows itself, without administrator rights or other programs.

use std::collections::HashMap;
use windows::core::{w, PCWSTR};
use windows::Wdk::Graphics::Direct3D::*;
use windows::Win32::System::Performance::*;

/// A graphics chip, by the number Windows gives it.
type Chip = (i32, u32);

/// Counters to read now and then. Kept open only while someone is looking.
pub struct Sensors {
    q: PDH_HQUERY,
    gpu: Option<PDH_HCOUNTER>,
    zone: Option<PDH_HCOUNTER>,
    first: std::cell::Cell<Option<f32>>,
}
impl Sensors {
    pub fn open() -> Option<Sensors> {
        unsafe {
            let mut q = PDH_HQUERY::default();
            if PdhOpenQueryW(None, 0, &mut q) != 0 {
                return None;
            }
            let add = |path: PCWSTR| {
                let mut c = PDH_HCOUNTER::default();
                (PdhAddEnglishCounterW(q, path, 0, &mut c) == 0).then_some(c)
            };
            let s = Sensors { q, gpu: add(w!(r"\GPU Engine(*)\Utilization Percentage")), zone: add(w!(r"\Thermal Zone Information(*)\High Precision Temperature")), first: Default::default() };
            PdhCollectQueryData(q);
            Some(s)
        }
    }

    /// Graphics use in percent, graphics temperature, processor temperature.
    pub fn read(&self) -> (Option<f32>, Option<f32>, Option<f32>) {
        unsafe { PdhCollectQueryData(self.q) };
        let busy = self.gpu.and_then(|c| busiest(&values(c)));
        let hot = busy.and_then(|(chip, _)| degrees(chip));
        let zones: Vec<f32> = self.zone.map(values).unwrap_or_default().into_iter().map(|(_, v)| v as f32 / 10.0 - 273.15).collect();
        (busy.map(|b| b.1), hot, zones.into_iter().filter(|t| likely(*t)).max_by(f32::total_cmp).filter(|t| self.real(*t)))
    }

    /// Without a sensor some PCs always give the same mild value. So a low one counts only after it has moved.
    fn real(&self, t: f32) -> bool {
        let first = self.first.get().unwrap_or(t);
        self.first.set(Some(if t == first { t } else { f32::MIN }));
        t >= 35.0 || first != t
    }
}
impl Drop for Sensors {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.q) };
    }
}

/// Some PCs report nonsense where they have no sensor.
fn likely(t: f32) -> bool {
    (10.0..115.0).contains(&t)
}

/// What each instance of a counter shows.
fn values(c: PDH_HCOUNTER) -> Vec<(String, f64)> {
    // Not cut off at 100 (PDH_FMT_NOCAP100).
    const DOUBLE: PDH_FMT = PDH_FMT(PDH_FMT_DOUBLE.0 | 0x8000);
    unsafe {
        let (mut size, mut n) = (0, 0);
        PdhGetFormattedCounterArrayW(c, DOUBLE, &mut size, &mut n, None);
        if size == 0 {
            return vec![];
        }
        // Programs may start in between, hence the spare room. The names lie behind the items.
        size += 16_384;
        let mut b = vec![0u64; size as usize / 8 + 1];
        if PdhGetFormattedCounterArrayW(c, DOUBLE, &mut size, &mut n, Some(b.as_mut_ptr() as _)) != 0 {
            return vec![];
        }
        let items = std::slice::from_raw_parts(b.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W, n as usize);
        items.iter().filter(|i| i.FmtValue.CStatus <= 1).map(|i| (i.szName.to_string().unwrap_or_default(), i.FmtValue.Anonymous.doubleValue)).collect()
    }
}

/// The busiest chip and how busy it is. As in Task Manager, that is its busiest part, over all programs.
fn busiest(v: &[(String, f64)]) -> Option<(Chip, f32)> {
    let mut parts: HashMap<(Chip, &str), f64> = HashMap::new();
    for (name, x) in v {
        // pid_4711_luid_0x00000000_0x0001200F_phys_0_eng_0_engtype_3D
        let Some((_, s)) = name.split_once("_luid_0x") else { continue };
        let Some((id, part)) = s.split_once("_phys_") else { continue };
        let Some((hi, lo)) = id.split_once("_0x") else { continue };
        let (Ok(hi), Ok(lo)) = (u32::from_str_radix(hi, 16), u32::from_str_radix(lo, 16)) else { continue };
        *parts.entry(((hi as i32, lo), part)).or_default() += x;
    }
    parts.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|((chip, _), x)| (chip, x.clamp(0.0, 100.0) as f32))
}

/// The chip's temperature, if its driver tells.
fn degrees(chip: Chip) -> Option<f32> {
    unsafe {
        let mut a = D3DKMT_OPENADAPTERFROMLUID::default();
        (a.AdapterLuid.HighPart, a.AdapterLuid.LowPart) = chip;
        if D3DKMTOpenAdapterFromLuid(&mut a).is_err() {
            return None;
        }
        let mut d = D3DKMT_ADAPTER_PERFDATA::default();
        let mut q = D3DKMT_QUERYADAPTERINFO { hAdapter: a.hAdapter, Type: KMTQAITYPE_ADAPTERPERFDATA, pPrivateDriverData: &mut d as *mut _ as _, PrivateDriverDataSize: size_of_val(&d) as u32 };
        let ok = D3DKMTQueryAdapterInfo(&mut q).is_ok();
        let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: a.hAdapter });
        Some(d.Temperature as f32 / 10.0).filter(|t| ok && likely(*t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_busiest_part_of_the_busiest_chip_counts() {
        let v = [
            ("pid_1_luid_0x00000000_0x0001200F_phys_0_eng_0_engtype_3D", 20.0),
            ("pid_2_luid_0x00000000_0x0001200F_phys_0_eng_0_engtype_3D", 15.0),
            ("pid_2_luid_0x00000000_0x0001200F_phys_0_eng_1_engtype_Copy", 30.0),
            ("pid_2_luid_0x00000001_0x00000ABC_phys_0_eng_0_engtype_3D", 34.0),
            ("odd", 99.0),
        ]
        .map(|(a, b)| (a.to_string(), b));
        assert_eq!(busiest(&v), Some(((0, 0x1200F), 35.0)));
        assert_eq!(busiest(&[]), None);
        assert_eq!(busiest(&[(v[0].0.clone(), 180.0)]).unwrap().1, 100.0);
    }

    #[test]
    fn a_mild_temperature_that_never_moves_is_not_shown() {
        let s = || Sensors { q: PDH_HQUERY::default(), gpu: None, zone: None, first: Default::default() };
        let a = s();
        assert!(!a.real(27.85) && !a.real(27.85) && a.real(28.85) && a.real(28.85) && a.real(27.85), "moved once, so it is real");
        assert!(s().real(52.0));
    }

    #[test]
    #[ignore]
    fn live_sensors_answer() {
        let s = Sensors::open().unwrap();
        for _ in 0..4 {
            std::thread::sleep(std::time::Duration::from_millis(1000));
            let t = std::time::Instant::now();
            let r = s.read();
            println!("{r:?} in {:?}", t.elapsed());
        }
        for (c, _) in values(s.gpu.unwrap()).iter().filter_map(|v| busiest(std::slice::from_ref(v))).collect::<HashMap<_, _>>() {
            println!("chip {c:x?}: {:?}", degrees(c));
        }
        assert!(s.read().0.is_some_and(|g| (0.0..=100.0).contains(&g)));
    }
}
