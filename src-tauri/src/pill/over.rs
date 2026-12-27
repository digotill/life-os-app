//! The pill above Start. Windows keeps Start, Search and the message panel above every normal program. Only a program with "UI access" may lie
//! over them, and Windows gives that to a file that asks for it in its manifest, is signed by someone this PC trusts, and lies in Program Files.
//! So a press in Settings asks for administrator rights once, and puts a copy of Life OS there, with such a manifest and a signature made on
//! this PC. The key of that signature is thrown away at once, so nothing else can ever be signed with it.
//! The copy runs beside Life OS (`--pill-over`), shows a level while Start is open, and nothing else. It takes no notes and opens nothing.

use super::{PillEvent, levels, window};
use serde_json::{Value, json};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::{BeginUpdateResourceW, EndUpdateResourceW, UpdateResourceW};
use windows::Win32::System::Threading::{INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

/// This program is the copy.
pub static OVER: AtomicBool = AtomicBool::new(false);
pub const CLASS: PCWSTR = w!("LifeOSDesktop.PillOver");
/// Marks a level, and how old the words are that the two programs speak: a copy of another age is not asked.
const MARK: usize = 0x4c69_0001;
/// The copy keeps the pill this long after its last level, so Start closing does not put a second one in its place.
const HOLDS: Duration = Duration::from_millis(1700);
static LAST: Mutex<Option<Instant>> = Mutex::new(None);

const SUBJECT: &str = "CN=Life OS Desktop pill on this PC";
const MANIFEST: &str = r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency>
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="true"/></requestedPrivileges></security></trustInfo>
</assembly>"#;

fn dir() -> PathBuf { PathBuf::from(std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into())).join("Life OS Desktop Pill") }
fn exe() -> PathBuf { dir().join("life-os-pill.exe") }

fn copy() -> Option<HWND> { unsafe { FindWindowW(CLASS, None) }.ok() }

/// The copy runs, and can lie over what is in front.
pub fn reaches() -> bool { !OVER.load(Relaxed) && copy().is_some() }

/// Gives a level to the copy while Start is open. True when the copy shows it.
pub fn takes(e: &PillEvent) -> bool {
    if OVER.load(Relaxed) || cfg!(test) { return false; }
    let words = match e { PillEvent::Volume { percent, muted } => [1, *percent, u8::from(*muted)], PillEvent::Brightness { percent } => [2, *percent, 0], _ => return false };
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if !levels::under() && last.is_none_or(|t| t.elapsed() > HOLDS) { return false; }
    let Some(w) = copy() else { return false };
    let data = COPYDATASTRUCT { dwData: MARK, cbData: 3, lpData: words.as_ptr() as _ };
    let mut took = 0;
    let sent = unsafe { SendMessageTimeoutW(w, WM_COPYDATA, WPARAM(0), LPARAM(&raw const data as isize), SMTO_ABORTIFHUNG, 100, Some(&mut took)) };
    let took = sent.0 != 0 && took == 1;
    *last = took.then(Instant::now);
    took
}

/// What came to the window of the copy. Nothing but a level gets through.
fn read(mark: usize, bytes: &[u8]) -> Option<PillEvent> {
    match bytes {
        _ if mark != MARK => None,
        [1, percent @ 0..=100, muted @ 0..=1] => Some(PillEvent::Volume { percent: *percent, muted: *muted == 1 }),
        [2, percent @ 0..=100, 0] => Some(PillEvent::Brightness { percent: *percent }),
        _ => None,
    }
}
pub fn receive(mark: usize, bytes: &[u8]) -> bool { read(mark, bytes).map(super::send).is_some() }

/// `--pill-over <process>`: the copy itself. It ends with the Life OS that it serves, and when a newer one starts.
pub fn run(serves: Option<String>) {
    let Some(pid) = serves.and_then(|p| p.parse().ok()) else { return };
    let Ok(life) = (unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) }) else { return };
    if let Some(old) = copy() {
        let _ = unsafe { PostMessageW(Some(old), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        std::thread::sleep(Duration::from_millis(500));
    }
    OVER.store(true, Relaxed);
    super::start();
    // The program that sends the levels has fewer rights than this one, and Windows would keep its message out.
    if let Some(w) = copy() { let _ = unsafe { ChangeWindowMessageFilterEx(w, WM_COPYDATA, MSGFLT_ALLOW, None) }; }
    unsafe { WaitForSingleObject(life, INFINITE) };
}

/// Starts the copy, when there is one, for the Life OS with this process number.
pub fn begin(pid: u32) {
    let exe = exe();
    // A test build leaves the one of the installed app alone.
    if !exe.is_file() || crate::apps::PRETEND.load(Relaxed) { return; }
    // Only the shell may start a program with UI access.
    let (file, words) = (HSTRING::from(exe.as_os_str()), HSTRING::from(format!("--pill-over {pid}")));
    unsafe { ShellExecuteW(None, w!("open"), &file, &words, None, SW_HIDE) };
}

/// Run as administrator: makes the copy.
pub fn install() -> Result<(), String> {
    let (dir, exe) = (dir(), exe());
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // Windows lets the file of a running program be moved, not overwritten.
    let old = dir.join("old.exe");
    let _ = std::fs::remove_file(&old);
    if exe.exists() { std::fs::rename(&exe, &old).map_err(|e| format!("Could not replace the copy: {e}"))?; }
    let new = dir.join("new.exe");
    let made = std::env::current_exe().and_then(|me| std::fs::copy(me, &new)).map_err(|e| e.to_string())
        .and_then(|_| ask_in_manifest(&new)).and_then(|_| powershell(&sign(&new)))
        .and_then(|_| std::fs::rename(&new, &exe).map_err(|e| e.to_string()));
    if made.is_err() { let _ = (std::fs::remove_file(&new), std::fs::rename(&old, &exe)); }
    made
}

/// Run as administrator: takes the copy and its signature off this PC.
pub fn remove() -> Result<(), String> {
    if let Some(w) = copy() { let _ = unsafe { PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0)) }; std::thread::sleep(Duration::from_millis(500)); }
    powershell(&forget(""))?;
    let dir = dir();
    if dir.exists() { std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?; }
    Ok(())
}

/// Puts the manifest that asks for UI access in the place of everything else the file carries with it.
fn ask_in_manifest(exe: &Path) -> Result<(), String> {
    let id = |n: usize| PCWSTR(n as *const u16);
    unsafe {
        let h = BeginUpdateResourceW(&HSTRING::from(exe.as_os_str()), true).map_err(|e| e.message())?;
        let put = UpdateResourceW(h, id(24), id(1), 0x409, Some(MANIFEST.as_ptr() as _), MANIFEST.len() as u32); // 24: a manifest
        EndUpdateResourceW(h, put.is_err()).and(put).map_err(|e| e.message())
    }
}

/// Takes older signatures of ours out of the list this PC trusts, but not the one with the mark `keep`.
fn forget(keep: &str) -> String { format!("Get-ChildItem Cert:\\LocalMachine\\Root, Cert:\\LocalMachine\\My | Where-Object {{ $_.Subject -eq '{SUBJECT}' -and $_.Thumbprint -ne '{keep}' }} | Remove-Item -Force\n") }

fn sign(exe: &Path) -> String {
    let file = exe.display().to_string().replace('\'', "''");
    format!(r#"$c = New-SelfSignedCertificate -Type CodeSigningCert -Subject '{SUBJECT}' -CertStoreLocation Cert:\LocalMachine\My -KeyExportPolicy NonExportable -HashAlgorithm SHA256 -NotAfter (Get-Date).AddYears(20)
try {{
  $s = New-Object System.Security.Cryptography.X509Certificates.X509Store 'Root', 'LocalMachine'
  $s.Open('ReadWrite'); $s.Add((New-Object System.Security.Cryptography.X509Certificates.X509Certificate2 (,$c.RawData))); $s.Close()
  $r = Set-AuthenticodeSignature -LiteralPath '{file}' -Certificate $c -HashAlgorithm SHA256
}} finally {{ Remove-Item -LiteralPath "Cert:\LocalMachine\My\$($c.Thumbprint)" -DeleteKey -Force }}
if ($r.Status -ne 'Valid') {{ Remove-Item -LiteralPath "Cert:\LocalMachine\Root\$($c.Thumbprint)" -Force; throw "The signature is not good: $($r.StatusMessage)" }}
{}"#, forget("KEEP").replace("'KEEP'", "$c.Thumbprint"))
}

fn powershell(script: &str) -> Result<(), String> {
    let at = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let o = std::process::Command::new(at).env_remove("PSModulePath").args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &format!("$ErrorActionPreference = 'Stop'\n{script}")])
        .creation_flags(0x0800_0000).output().map_err(|e| e.to_string())?; // no window
    if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().to_string()) }
}

/// For Settings: `set`, the copy is there. `runs`: it runs and speaks with us.
#[tauri::command(async)]
pub fn pill_over() -> Value { json!({ "set": exe().is_file(), "runs": copy().is_some() }) }

/// Turns the pill above Start on or off. Windows asks him for administrator rights.
#[tauri::command(async)]
pub fn pill_over_set(on: bool) -> Result<Value, String> {
    match crate::tasks::elevated(if on { "--pill-over-set" } else { "--pill-over-drop" })? {
        0 => {}
        c => return Err(format!("Windows did not finish it (code {c}). Nothing else changed. Try again.")),
    }
    if on && let Some(pid) = super::post::background() {
        begin(pid);
        for _ in 0..30 { if copy().is_some() { break; } std::thread::sleep(Duration::from_millis(100)); }
    }
    Ok(pill_over())
}

/// The window of the copy closed: so does the program.
pub fn closed() { if OVER.load(Relaxed) { std::process::exit(0); } }

/// The class of this program's own pill.
pub fn class() -> PCWSTR { if OVER.load(Relaxed) { CLASS } else { window::CLASS } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_takes_levels_and_nothing_else() {
        assert!(matches!(read(MARK, &[1, 40, 1]), Some(PillEvent::Volume { percent: 40, muted: true })));
        assert!(matches!(read(MARK, &[2, 100, 0]), Some(PillEvent::Brightness { percent: 100 })));
        for bad in [&[1, 101, 0][..], &[1, 40, 2], &[3, 40, 0], &[1, 40], b"{\"kind\":\"timer\"}", &[]] { assert!(read(MARK, bad).is_none(), "{bad:?}"); }
        assert!(read(MARK + 1, &[1, 40, 0]).is_none(), "of another age");
    }

    #[test]
    fn the_manifest_of_a_copy_asks_for_ui_access() {
        let to = std::env::temp_dir().join(format!("life-os-over-{}.exe", std::process::id()));
        std::fs::copy(PathBuf::from(std::env::var("SystemRoot").unwrap()).join(r"System32\cmd.exe"), &to).unwrap();
        ask_in_manifest(&to).unwrap();
        let there = std::fs::read(&to).unwrap().windows(16).any(|w| w == b"uiAccess=\"true\"/");
        std::fs::remove_file(&to).unwrap();
        assert!(there);
    }

    #[test]
    fn the_key_of_the_signature_is_thrown_away_and_only_ours_is_taken_out() {
        let s = sign(Path::new(r"C:\Program Files\Life OS Desktop Pill\it's.exe"));
        assert!(s.contains("finally { Remove-Item -LiteralPath \"Cert:\\LocalMachine\\My\\$($c.Thumbprint)\" -DeleteKey") && s.contains("it''s.exe"));
        assert!(s.contains("$_.Subject -eq 'CN=Life OS Desktop pill on this PC' -and $_.Thumbprint -ne $c.Thumbprint }"), "{s}");
    }
}
