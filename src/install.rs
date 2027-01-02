//! Installing and removing. The setup file is this same program under a name containing "setup":
//! it copies itself into the user's own programs folder, so no administrator is needed.

use crate::shell::{autostart, set_autostart_for};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::time::Duration;
use windows::core::{w, Interface, BOOL, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const TITLE: PCWSTR = w!("Dynamic Notch");
const EXE: &str = "dynamic-notch.exe";
const ENTRY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\DynamicNotch");

#[derive(PartialEq, Debug)]
pub enum Job {
    Run,
    Install,
    Remove,
}
/// What to do, from the file's own name and the first argument.
pub fn job(exe: &Path, arg: Option<&str>) -> Job {
    let name = exe.file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
    match arg {
        Some("--uninstall") => Job::Remove,
        _ if name.contains("setup") => Job::Install,
        _ => Job::Run,
    }
}

fn known(id: &windows::core::GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_CREATE, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s.map(PathBuf::from)
    }
}
/// A folder to install into for a trial that leaves Windows' own lists alone.
#[cfg(debug_assertions)]
fn trial() -> Option<PathBuf> {
    std::env::var_os("ISLAND_HOME").map(PathBuf::from)
}
#[cfg(not(debug_assertions))]
fn trial() -> Option<PathBuf> {
    None
}
fn home() -> Option<PathBuf> {
    if let Some(d) = trial() {
        return Some(d);
    }
    Some(known(&FOLDERID_UserProgramFiles)?.join("Dynamic Notch"))
}
fn shortcut() -> Option<PathBuf> {
    Some(known(&FOLDERID_Programs)?.join("Dynamic Notch.lnk"))
}

pub fn alert(text: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(text), TITLE, MB_OK | MB_ICONWARNING) };
}

/// A question with one tick box: whether to go ahead, and whether the box was ticked.
fn ask(head: &str, text: &str, go: &str, tick: &str, on: bool) -> (bool, bool) {
    let (head, text, go, tick) = (HSTRING::from(head), HSTRING::from(text), HSTRING::from(go), HSTRING::from(tick));
    let b = [TASKDIALOG_BUTTON { nButtonID: 100, pszButtonText: PCWSTR(go.as_ptr()) }];
    let mut c = TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        dwFlags: TDF_ALLOW_DIALOG_CANCELLATION | if on { TDF_VERIFICATION_FLAG_CHECKED } else { TASKDIALOG_FLAGS(0) },
        dwCommonButtons: TDCBF_CANCEL_BUTTON,
        pszWindowTitle: TITLE,
        pszMainInstruction: PCWSTR(head.as_ptr()),
        pszContent: PCWSTR(text.as_ptr()),
        cButtons: 1,
        pButtons: b.as_ptr(),
        nDefaultButton: 100,
        pszVerificationText: PCWSTR(tick.as_ptr()),
        ..Default::default()
    };
    let (mut hit, mut ticked) = (0, BOOL(0));
    unsafe {
        // The program's own icon.
        c.hInstance = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).map(|h| h.into()).unwrap_or_default();
        c.Anonymous1.pszMainIcon = PCWSTR(1 as _);
        let _ = TaskDialogIndirect(&c, Some(&mut hit), None, Some(&mut ticked));
    }
    (hit == 100, ticked.as_bool())
}

/// Closes a running island, letting it save first.
fn stop() {
    unsafe {
        let Ok(h) = FindWindowW(w!("DynamicIsland"), None) else { return };
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, false, pid) else { return };
        let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
        if WaitForSingleObject(p, 5000) != WAIT_OBJECT_0 {
            let _ = TerminateProcess(p, 0);
            WaitForSingleObject(p, 3000);
        }
        let _ = CloseHandle(p);
    }
}

fn set(name: PCWSTR, v: &str) -> windows::core::Result<()> {
    let v: Vec<u16> = v.encode_utf16().chain([0]).collect();
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, ENTRY, name, REG_SZ.0, Some(v.as_ptr() as _), v.len() as u32 * 2).ok() }
}
fn set_num(name: PCWSTR, v: u32) -> windows::core::Result<()> {
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, ENTRY, name, REG_DWORD.0, Some(&v as *const u32 as _), 4).ok() }
}

fn put(me: &Path, dir: &Path, start: bool) -> Result<PathBuf, String> {
    let say = |what: &str, e: String| format!("{what}\n\n{e}");
    let bytes = std::fs::read(me).map_err(|e| say("The setup file could not be read.", e.to_string()))?;
    let exe = dir.join(EXE);
    let tmp = dir.join("new.tmp");
    let write = || {
        std::fs::create_dir_all(dir)?;
        std::fs::write(&tmp, &bytes)?;
        // Windows can hold on to a program's file for a moment after it closes.
        for _ in 0..20 {
            if std::fs::rename(&tmp, &exe).is_ok() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        std::fs::rename(&tmp, &exe)
    };
    write().map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        say(&format!("Could not write to {}", dir.display()), e.to_string())
    })?;
    if trial().is_some() {
        return Ok(exe);
    }
    let rest = || -> windows::core::Result<()> {
        let path = HSTRING::from(exe.as_path());
        unsafe {
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            l.SetPath(&path)?;
            l.SetWorkingDirectory(&HSTRING::from(dir))?;
            l.SetDescription(TITLE)?;
            if let Some(s) = shortcut() {
                l.cast::<IPersistFile>()?.Save(&HSTRING::from(s.as_path()), true)?;
            }
        }
        let (exe, version) = (exe.display(), env!("CARGO_PKG_VERSION"));
        set(w!("DisplayName"), "Dynamic Notch")?;
        set(w!("DisplayVersion"), version)?;
        set(w!("Publisher"), "Dynamic Notch")?;
        set(w!("DisplayIcon"), &exe.to_string())?;
        set(w!("InstallLocation"), &dir.display().to_string())?;
        set(w!("UninstallString"), &format!("\"{exe}\" --uninstall"))?;
        set(w!("QuietUninstallString"), &format!("\"{exe}\" --uninstall --silent"))?;
        set_num(w!("EstimatedSize"), (bytes.len() / 1024) as u32)?;
        set_num(w!("NoModify"), 1)?;
        set_num(w!("NoRepair"), 1)
    };
    rest().map_err(|e| say("The program was copied, but Windows did not accept the shortcut or the uninstall entry.", e.message()))?;
    set_autostart_for(start.then_some(exe.as_path()));
    Ok(exe)
}

/// Installs. An update started by the app itself asks nothing and leaves everything else as it was.
pub fn install(silent: bool, by_app: bool) {
    let (Ok(me), Some(dir)) = (std::env::current_exe(), home()) else { return alert("Windows did not say where programs go.") };
    let update = dir.join(EXE).exists();
    let mut start = (!update && !by_app) || autostart();
    if !silent && !by_app {
        let head = if update { "Update Dynamic Notch?" } else { "Install Dynamic Notch?" };
        let text = if update {
            format!("This replaces the installed copy with version {}. Your settings stay.", env!("CARGO_PKG_VERSION"))
        } else {
            "It sits at the top centre of your screen. Rest the mouse on it to open it.\n\nIt installs just for you and needs no administrator.".to_string()
        };
        let (go, on) = ask(head, &text, if update { "Update" } else { "Install" }, "Start with Windows", start);
        if !go {
            return;
        }
        start = on;
    }
    stop();
    match put(&me, &dir, start) {
        Ok(exe) => {
            let mut c = std::process::Command::new(&exe);
            if by_app {
                c.arg("--updated");
            }
            let _ = c.current_dir(&dir).spawn();
        }
        Err(e) if by_app => {
            // The old version is still whole, so it goes on.
            let from = std::env::args_os().skip_while(|a| a != "--from").nth(1).map(PathBuf::from).filter(|p| p.exists());
            let old = from.unwrap_or(dir.join(EXE));
            // Not from the install folder: that may be the very thing that is missing.
            let _ = std::process::Command::new(&old).current_dir(old.parent().unwrap_or(&dir)).spawn();
            if !silent {
                alert(&format!("Dynamic Notch could not be updated.\n\n{e}"));
            }
        }
        Err(_) if silent => std::process::exit(1),
        Err(e) => alert(&e),
    }
}

pub fn remove(silent: bool) {
    let Some(dir) = home() else { return };
    let mut wipe = false;
    if !silent {
        let (go, all) = ask("Remove Dynamic Notch?", "Files on your shelf and in Downloads are not touched.", "Remove", "Also delete my settings, reminders and to-dos", false);
        if !go {
            return;
        }
        wipe = all;
    }
    // A camera this app switched off must not stay off without it.
    if crate::store::load(&crate::store::file()).camera_off && crate::system::camera_on() == Some(false) {
        crate::camera::switch(true);
    }
    stop();
    crate::rings::give_back();
    // Nor stay Windows' notifications as this app had set them. Installed again, it asks again.
    let mut c = crate::store::load(&crate::store::file());
    if c.banners != (false, false) {
        crate::banners::put_back(std::mem::take(&mut c.banners));
        (c.notices, c.chats_asked) = (0, false);
        let _ = crate::store::save(&crate::store::file(), &c);
    }
    set_autostart_for(None);
    if let Some(s) = shortcut() {
        let _ = std::fs::remove_file(s);
    }
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, ENTRY);
    }
    // The log goes in any case.
    let _ = std::fs::remove_dir_all(crate::store::dir().join("log"));
    if wipe {
        let _ = std::fs::remove_dir_all(crate::store::dir());
    }
    // A running program cannot delete its own file, so a hidden command does it just after this one ends.
    let line = format!("/d /c \"ping -n 3 127.0.0.1 >nul & del /f /q \"{}\" & rd \"{}\"\"", dir.join(EXE).display(), dir.display());
    let _ = std::process::Command::new("cmd.exe").raw_arg(line).current_dir(std::env::temp_dir()).creation_flags(CREATE_NO_WINDOW.0).spawn();
    if !silent {
        unsafe { MessageBoxW(None, w!("Dynamic Notch has been removed."), TITLE, MB_OK | MB_ICONINFORMATION) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_name_decides() {
        let p = |s: &str| PathBuf::from(format!(r"C:\Users\setup\{s}"));
        assert_eq!(job(&p("Dynamic-Notch-Setup.exe"), None), Job::Install);
        assert_eq!(job(&p("dynamic-notch-setup (1).exe"), Some("--silent")), Job::Install);
        assert_eq!(job(&p(EXE), None), Job::Run, "a folder called setup does not count");
        assert_eq!(job(&p(EXE), Some("--uninstall")), Job::Remove);
        assert_eq!(job(&p(EXE), Some("--snapshot")), Job::Run);
        assert_eq!(job(&p("Dynamic-Notch-Setup.exe"), Some("--update")), Job::Install);
        assert_eq!(job(&p(EXE), Some("--updated")), Job::Run);
    }
}
