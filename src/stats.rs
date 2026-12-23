//! PC stats. From Argus over its local MCP interface where that is open, otherwise from Windows itself.

use crate::state::*;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;
use std::time::Duration;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

struct Argus {
    child: Child,
    tx: ChildStdin,
    rx: BufReader<ChildStdout>,
    id: u64,
}

pub fn exe() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("ProgramFiles").unwrap_or_default()).join(r"Argus\argus.exe")
}

impl Argus {
    fn start() -> Option<Argus> {
        const NO_WINDOW: u32 = 0x0800_0000;
        let mut child = Command::new(exe()).arg("--mcp").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(NO_WINDOW).spawn().ok()?;
        let (tx, rx) = (child.stdin.take()?, BufReader::new(child.stdout.take()?));
        let mut a = Argus { child, tx, rx, id: 0 };
        a.call("initialize", json!({"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "dynamic-notch", "version": "0.1"}}))?;
        writeln!(a.tx, "{}", json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).ok()?;
        Some(a)
    }
    fn call(&mut self, method: &str, params: Value) -> Option<Value> {
        self.id += 1;
        writeln!(self.tx, "{}", json!({"jsonrpc": "2.0", "id": self.id, "method": method, "params": params})).ok()?;
        for _ in 0..20 {
            let mut line = String::new();
            if self.rx.read_line(&mut line).ok()? == 0 {
                return None;
            }
            let v: Value = serde_json::from_str(&line).ok()?;
            if v["id"] == self.id {
                return Some(v);
            }
        }
        None
    }
}
impl Drop for Argus {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Reads a `get_overview` reply. None when Argus says it is not running.
pub fn parse(reply: &Value) -> Option<Stats> {
    let res = &reply["result"];
    if res["isError"] == true {
        return None;
    }
    let v: Value = serde_json::from_str(res["content"][0]["text"].as_str()?).ok()?;
    let f = |v: &Value| v.as_f64().map(|x| x as f32);
    // With two graphics chips, show the busier one. Its temperature stays blank if it has no sensor.
    let gpus = v["gpus"].as_array().cloned().unwrap_or_default();
    let busy = gpus.iter().max_by(|a, b| f(&a["usagePercent"]).unwrap_or(0.0).total_cmp(&f(&b["usagePercent"]).unwrap_or(0.0)));
    Some(Stats {
        cpu: f(&v["cpu"]["usagePercent"]),
        cpu_temp: f(&v["cpu"]["packageCelsius"]),
        gpu: busy.and_then(|g| f(&g["usagePercent"])),
        gpu_temp: busy.and_then(|g| f(&g["celsius"])),
        ram: f(&v["memory"]["usedPercent"]),
        argus: true,
        has_argus: true,
    })
}

fn times() -> (u64, u64) {
    let (mut i, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    let _ = unsafe { GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)) };
    let n = |f: FILETIME| ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64;
    (n(i), n(k) + n(u))
}

pub fn run(hub: Arc<Hub>) {
    let mut argus: Option<Argus> = None;
    let mut last = times();
    let mut own: Option<crate::sensors::Sensors> = None;
    loop {
        if !hub.wants.stats.load(Relaxed) {
            argus = None;
            own = None;
            hub.rest(|| !hub.wants.stats.load(Relaxed));
            // The first value then covers only a moment, not the whole time asleep.
            last = times();
            std::thread::sleep(Duration::from_millis(150));
            continue;
        }
        if argus.is_none() {
            argus = Argus::start();
        }
        let reply = argus.as_mut().and_then(|a| a.call("tools/call", json!({"name": "get_overview", "arguments": {}})));
        if reply.is_none() {
            argus = None;
        }
        let now = times();
        let st = reply.as_ref().and_then(parse).unwrap_or_else(|| {
            let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
            let ram = unsafe { GlobalMemoryStatusEx(&mut m) }.ok().map(|_| m.dwMemoryLoad as f32);
            let all = now.1.saturating_sub(last.1) as f32;
            let cpu = (all > 0.0).then(|| 100.0 * (1.0 - now.0.saturating_sub(last.0) as f32 / all));
            if own.is_none() {
                own = crate::sensors::Sensors::open();
            }
            let (gpu, gpu_temp, cpu_temp) = own.as_ref().map(|o| o.read()).unwrap_or_default();
            Stats { cpu, cpu_temp, gpu, gpu_temp, ram, argus: false, has_argus: exe().exists() }
        });
        last = now;
        hub.lock().stats = st;
        hub.wake();
        hub.nap(1500, || hub.wants.stats.load(Relaxed));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reply(text: &str, err: bool) -> Value {
        json!({"id": 2, "result": {"content": [{"type": "text", "text": text}], "isError": err}})
    }

    #[test]
    fn reads_overview_with_missing_temperatures() {
        let t = r#"{"cpu":{"usagePercent":14.8,"packageCelsius":55.0},"memory":{"usedPercent":63.4},
          "gpus":[{"usagePercent":19.6,"celsius":null},{"usagePercent":0.0,"celsius":51.9}]}"#;
        let s = parse(&reply(t, false)).unwrap();
        assert_eq!(s, Stats { cpu: Some(14.8), cpu_temp: Some(55.0), gpu: Some(19.6), gpu_temp: None, ram: Some(63.4), argus: true, has_argus: true });
    }

    #[test]
    fn closed_argus_and_nonsense_give_none() {
        assert_eq!(parse(&reply("Argus is not running. Start Argus, then try again.", true)), None);
        assert_eq!(parse(&reply("not json", false)), None);
        assert_eq!(parse(&json!({})), None);
    }
}
