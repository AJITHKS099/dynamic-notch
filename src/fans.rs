//! Fan modes. Windows has no common way to set fans, so each maker's own interface is used, and only where it is found.
//!
//! Nothing here sets a low fixed speed: every choice leaves the cooling to the PC itself, or runs it at full.

use crate::state::*;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::{w, BSTR, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::Wmi::*;
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Maker {
    /// The PredatorRS service, which has the rights already.
    Predator,
    Acer,
    Asus,
    Lenovo,
    Hp,
}
use Maker::*;

impl Maker {
    pub fn modes(self) -> &'static [&'static str] {
        match self {
            Predator => &["Auto", "Curve", "Max"],
            Acer | Hp => &["Auto", "Max"],
            Asus | Lenovo => &["Quiet", "Normal", "Fast"],
        }
    }
    fn word(self) -> &'static str {
        match self {
            Predator => "predator",
            Acer => "acer",
            Asus => "asus",
            Lenovo => "lenovo",
            Hp => "hp",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Fans {
    pub maker: Maker,
    /// The mode in use, as an index into `modes`. None when it cannot be told.
    pub mode: Option<usize>,
    /// The fastest fan, in turns per minute.
    pub rpm: Option<u32>,
    pub busy: bool,
    pub failed: Option<Instant>,
}

/// Looks while the PC stats are open, and carries out what is chosen there.
pub fn run(hub: Arc<Hub>, rx: Receiver<usize>) {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut own: Option<Option<Maker>> = None;
    loop {
        hub.rest(|| !hub.wants.stats.load(Relaxed));
        let now = predator().or_else(|| {
            let maker = (*own.get_or_insert_with(find))?;
            let mode = if maker == Asus { asus_mode() } else { hub.lock().fans.as_ref().filter(|f| f.maker == maker).and_then(|f| f.mode) };
            Some((maker, mode, None))
        });
        {
            let mut s = hub.lock();
            let failed = s.fans.as_ref().and_then(|f| f.failed).filter(|t| t.elapsed() < Duration::from_secs(6));
            s.fans = now.map(|(maker, mode, rpm)| Fans { maker, mode, rpm, busy: false, failed });
        }
        hub.wake();
        let i = match rx.recv_timeout(Duration::from_millis(1500)) {
            Ok(i) => i,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let Some(maker) = hub.lock().fans.as_ref().map(|f| f.maker) else { continue };
        if let Some(f) = &mut hub.lock().fans {
            f.busy = true;
        }
        hub.wake();
        let ok = i < maker.modes().len() && set(maker, i);
        if let Some(f) = &mut hub.lock().fans {
            (f.busy, f.failed) = (false, (!ok).then(Instant::now));
            if ok {
                f.mode = Some(i);
            }
        }
        hub.wake();
    }
}

/// The interface this PC offers, if any.
fn find() -> Option<Maker> {
    let maker = bios(w!("SystemManufacturer")).to_lowercase();
    let model = bios(w!("SystemProductName")).to_lowercase();
    if maker.contains("acer") {
        return has_class("AcerGamingFunction").then_some(Acer);
    }
    if maker.contains("asus") {
        return asus_mode().is_some().then_some(Asus);
    }
    if maker.contains("lenovo") {
        return has_class("LENOVO_GAMEZONE_DATA").then_some(Lenovo);
    }
    // Other HP models have the interface too, but not the switch for full speed.
    let gaming = model.contains("omen") || model.contains("victus");
    ((maker == "hp" || maker.contains("hewlett")) && gaming && has_class("hpqBIntM")).then_some(Hp)
}
fn bios(name: PCWSTR) -> String {
    let (mut b, mut n) = ([0u16; 256], 512u32);
    let r = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, w!(r"HARDWARE\DESCRIPTION\System\BIOS"), name, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
    if r.is_err() {
        return String::new();
    }
    String::from_utf16_lossy(&b).trim_end_matches('\0').trim().to_string()
}
/// Any account may see which classes exist; only an administrator may use these.
fn has_class(name: &str) -> bool {
    unsafe {
        let go = || -> windows::core::Result<()> {
            let l: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
            let s = l.ConnectServer(&BSTR::from(r"ROOT\WMI"), &BSTR::new(), &BSTR::new(), &BSTR::new(), 0, &BSTR::new(), None)?;
            let mut c = None;
            s.GetObject(&BSTR::from(name), WBEM_FLAG_RETURN_WBEM_COMPLETE, None, Some(&mut c), None)
        };
        go().is_ok()
    }
}

fn set(maker: Maker, i: usize) -> bool {
    match maker {
        Predator => predator_set(i),
        // Some ASUS models let any program do this.
        Asus if asus_set(i) => true,
        _ => elevated(maker, i),
    }
}

/// Runs this app once more for the change alone. Windows asks for permission first.
fn elevated(maker: Maker, i: usize) -> bool {
    let exe = HSTRING::from(std::env::current_exe().unwrap_or_default().as_os_str());
    let args = HSTRING::from(format!("--fans {} {i}", maker.word()));
    let mut x = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOCLOSEPROCESS, lpVerb: w!("runas"), lpFile: PCWSTR(exe.as_ptr()), lpParameters: PCWSTR(args.as_ptr()), ..Default::default() };
    unsafe {
        ShellExecuteExW(&mut x).is_ok() && {
            WaitForSingleObject(x.hProcess, 30_000);
            let mut code = 1;
            let _ = GetExitCodeProcess(x.hProcess, &mut code);
            let _ = CloseHandle(x.hProcess);
            code == 0
        }
    }
}

/// The part that runs with permission: `--fans <maker> <mode>`. True when the PC accepted it.
pub fn switch_here(maker: &str, mode: &str) -> bool {
    let Some(m) = [Acer, Asus, Lenovo, Hp].into_iter().find(|m| m.word() == maker) else { return false };
    let Some(i) = mode.parse().ok().filter(|i| *i < m.modes().len()) else { return false };
    // Never talks to another maker's hardware, whatever it is asked.
    if find() != Some(m) {
        return false;
    }
    if m == Asus {
        return asus_set(i);
    }
    let Some(s) = script(m, i) else { return false };
    const NO_WINDOW: u32 = 0x0800_0000;
    let shell = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    std::process::Command::new(shell).args(["-NoProfile", "-NonInteractive", "-Command", &s]).creation_flags(NO_WINDOW).status().is_ok_and(|s| s.success())
}

/// The call to the maker's interface. It ends with 0 only when the PC says it was carried out.
fn script(m: Maker, i: usize) -> Option<String> {
    let body = match m {
        // Which fans (processor 1, graphics 8), then two bits of mode for each: 1 automatic, 2 full speed.
        Acer => {
            let mode = [1u64, 2][i];
            let v = 9 | mode << 16 | mode << 22;
            format!("$o = Get-WmiObject -Namespace root\\WMI -Class AcerGamingFunction | Select-Object -First 1; $r = $o.SetGamingFanBehavior([uint64]{v}); if (([uint64]$r.gmOutput -band 0xFF) -ne 0) {{ exit 1 }}")
        }
        Lenovo => {
            let v = i + 1;
            format!("$o = Get-WmiObject -Namespace root\\WMI -Class LENOVO_GAMEZONE_DATA | Select-Object -First 1; if ($o.IsSupportSmartFan().Data -lt 1) {{ exit 1 }}; [void]$o.SetSmartFanMode({v}); Start-Sleep -Milliseconds 300; if ($o.GetSmartFanMode().Data -ne {v}) {{ exit 1 }}")
        }
        Hp => format!(
            "$d = ([wmiclass]'root\\wmi:hpqBDataIn').CreateInstance(); $d.Sign = [byte[]](0x53,0x45,0x43,0x55); $d.Command = 0x20008; $d.CommandType = 0x27; $d.Size = 4; $d.hpqBData = [byte[]]({i},0,0,0); $o = Get-WmiObject -Namespace root\\wmi -Class hpqBIntM | Select-Object -First 1; $r = $o.hpqBIOSInt0($d); if ($r.OutData.rwReturnCode -ne 0) {{ exit 1 }}"
        ),
        Predator | Asus => return None,
    };
    Some(format!("$ErrorActionPreference = 'Stop'; try {{ {body} }} catch {{ exit 1 }}; exit 0"))
}

/// Asks the PredatorRS service one thing.
fn ask(q: &Value) -> Option<Value> {
    let mut f = std::fs::OpenOptions::new().read(true).write(true).open(r"\\.\pipe\predator-rs").ok()?;
    f.write_all(format!("{q}\n").as_bytes()).ok()?;
    let mut line = String::new();
    BufReader::new(f).read_line(&mut line).ok()?;
    serde_json::from_str(&line).ok()
}
fn predator() -> Option<(Maker, Option<usize>, Option<u32>)> {
    let (mode, rpm) = read_status(&ask(&json!({"cmd": "status"}))?)?;
    Some((Predator, mode, rpm))
}
/// Which mode the service is in, and the fastest fan.
fn read_status(v: &Value) -> Option<(Option<usize>, Option<u32>)> {
    if v["result"] != "status" {
        return None;
    }
    let set = &v["settings"];
    let both = |s: &str| set["fans"].as_array().is_some_and(|a| !a.is_empty() && a.iter().all(|f| f == s));
    let mode = if set["fan_curve"]["enabled"] == true {
        Some(1)
    } else if both("Auto") {
        Some(0)
    } else if both("Max") {
        Some(2)
    } else {
        None
    };
    let rpm = ["cpu_fan", "gpu_fan"].iter().filter_map(|f| v[f]["rpm"].as_u64()).max().map(|r| r as u32);
    Some((mode, rpm))
}
fn predator_set(i: usize) -> bool {
    let Some(now) = ask(&json!({"cmd": "status"})) else { return false };
    let mut curve = now["settings"]["fan_curve"].clone();
    let ok = |v: Option<Value>| v.is_some_and(|v| v["result"] != "error");
    if curve.is_object() && curve["enabled"] != (i == 1) {
        curve["enabled"] = (i == 1).into();
        if !ok(ask(&json!({"cmd": "set_fan_curve", "curve": curve}))) {
            return false;
        }
    }
    let to = if i == 0 { "Auto" } else { "Max" };
    let done = i == 1 || ok(ask(&json!({"cmd": "set_fans", "cpu": to, "gpu": to})));
    // Only what it reports afterwards counts.
    done && predator().is_some_and(|p| p.1 == Some(i))
}

/// ASUS' own driver: ("DSTS", id) reads a setting, ("DEVS", id, value) changes it.
fn asus(method: &[u8; 4], args: &[u32]) -> Option<i32> {
    unsafe {
        let h = CreateFileW(w!(r"\\.\ATKACPI"), (GENERIC_READ | GENERIC_WRITE).0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, None).ok()?;
        let mut q = method.to_vec();
        q.extend((args.len() as u32 * 4).to_le_bytes());
        q.extend(args.iter().flat_map(|a| a.to_le_bytes()));
        let (mut out, mut n) = ([0u8; 16], 0u32);
        let r = DeviceIoControl(h, 0x0022_240C, Some(q.as_ptr() as _), q.len() as u32, Some(out.as_mut_ptr() as _), 16, Some(&mut n), None);
        let _ = CloseHandle(h);
        r.ok()?;
        Some(i32::from_le_bytes(out[..4].try_into().unwrap()))
    }
}
/// The setting this model has, with the values for quiet, normal and fast.
fn asus_kind() -> Option<(u32, [u32; 3], i32)> {
    [(0x0012_0075, [2, 0, 1]), (0x0011_0019, [1, 0, 2])].into_iter().find_map(|(id, v)| {
        // Settings that exist answer with this bit set, and their value below it.
        let now = asus(b"DSTS", &[id])? - 0x1_0000;
        (now >= 0).then_some((id, v, now))
    })
}
fn asus_mode() -> Option<usize> {
    let (_, v, now) = asus_kind()?;
    Some(v.iter().position(|x| *x as i32 == now).unwrap_or(1))
}
fn asus_set(i: usize) -> bool {
    asus_kind().is_some_and(|(id, v, _)| asus(b"DEVS", &[id, v[i]]) == Some(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_service_says() {
        let v = |fans: Value, on: bool| json!({"result": "status", "cpu_fan": {"rpm": 4845}, "gpu_fan": {"rpm": 4373}, "settings": {"fans": fans, "fan_curve": {"enabled": on}}});
        assert_eq!(read_status(&v(json!([{"Custom": 65}, {"Custom": 50}]), true)), Some((Some(1), Some(4845))));
        assert_eq!(read_status(&v(json!(["Auto", "Auto"]), false)), Some((Some(0), Some(4845))));
        assert_eq!(read_status(&v(json!(["Max", "Max"]), false)), Some((Some(2), Some(4845))));
        assert_eq!(read_status(&v(json!([{"Custom": 65}, "Auto"]), false)), Some((None, Some(4845))), "neither of ours");
        assert_eq!(read_status(&json!({"result": "error"})), None);
    }

    #[test]
    fn asks_the_firmware_for_the_documented_values() {
        assert!(script(Acer, 0).unwrap().contains(&format!("[uint64]{}", 0x41_0009)), "automatic");
        assert!(script(Acer, 1).unwrap().contains(&format!("[uint64]{}", 0x82_0009)), "full speed");
        assert!(script(Lenovo, 0).unwrap().contains("SetSmartFanMode(1)"));
        assert!(script(Hp, 1).unwrap().contains("(1,0,0,0)"));
        assert!(!switch_here("dell", "0") && !switch_here("acer", "7") && !switch_here("acer", "x"));
    }

    /// Prints what this PC offers. Changes nothing.
    #[test]
    #[ignore]
    fn live_fans_are_found() {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        println!("service {:?}, own interface {:?}", predator(), find());
    }

    /// Full speed, automatic and the curve, a few seconds each. Puts everything back as it was.
    #[test]
    #[ignore]
    fn live_predator_modes() {
        let was = ask(&json!({"cmd": "status"})).expect("PredatorRS runs here")["settings"].clone();
        let all: Vec<bool> = [2, 0, 1].into_iter().map(|i| predator_set(i) && { std::thread::sleep(Duration::from_secs(2)); println!("{i}: {:?}", predator()); true }).collect();
        println!("{:?}", ask(&json!({"cmd": "set_fans", "cpu": was["fans"][0], "gpu": was["fans"][1]})).map(|v| v["result"].clone()));
        println!("{:?}", ask(&json!({"cmd": "set_fan_curve", "curve": was["fan_curve"]})).map(|v| v["result"].clone()));
        let now = ask(&json!({"cmd": "status"})).unwrap()["settings"].clone();
        assert_eq!(now, was, "everything is back");
        assert_eq!(all, [true; 3]);
    }
}
