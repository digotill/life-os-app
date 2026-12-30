//! The cat and the pill above Start. Windows keeps Start, Search and the message panel above every normal program. Only a program with "UI
//! access" may lie over them, and Windows gives that to a file that asks for it in its manifest, is signed by someone this PC trusts, and lies
//! in Program Files. Life OS itself never gets it. A press in Settings asks for administrator rights once, and puts a small helper there
//! (over/main.rs, 200 lines that only show pictures), with such a manifest and a signature made on this PC. The key of that signature is
//! thrown away at once, so nothing else can ever be signed with it. The same press off takes all of it away: helper, folder and certificate.
//! Life OS draws, and the helper shows it: the cat as pixels in shared memory, the pill as a surface of the graphics chip. When the helper
//! does not run, both show in windows of Life OS itself, as before.

#[path = "../../over/words.rs"]
mod words;
use crate::apps::win::{Hive, Key};
use serde_json::{Value, json};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering::Relaxed};
use std::time::Duration;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::{BeginUpdateResourceW, EndUpdateResourceW, UpdateResourceW};
use windows::Win32::System::Memory::{CreateFileMappingW, FILE_MAP_ALL_ACCESS, MapViewOfFile, PAGE_READWRITE};
use windows::Win32::System::Threading::{CreateEventW, GetExitCodeProcess, SetEvent, WaitForSingleObject};
use windows::Win32::UI::Shell::{SEE_MASK_NO_CONSOLE, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};
use words::Words;

const HELPER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/life-os-over.exe"));
const SUBJECT: &str = "CN=Life OS Desktop above Start on this PC";
/// Before, a copy of Life OS itself lay there for the pill alone. It goes with the first press of the new switch.
const BEFORE: (&str, &str) = ("Life OS Desktop Pill", "CN=Life OS Desktop pill on this PC");
const MANIFEST: &str = r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency>
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="true"/></requestedPrivileges></security></trustInfo>
</assembly>"#;

fn programs() -> PathBuf { PathBuf::from(std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into())) }
fn dir() -> PathBuf { programs().join("Life OS Desktop above Start") }
fn exe() -> PathBuf { dir().join("life-os-over.exe") }

// ---- What Life OS tells the helper ----

/// The memory that both see, and the bell that wakes the helper.
struct Link { words: &'static Words, pictures: *mut u8, bell: HANDLE }
// SAFETY: the memory stays until Life OS ends. Its numbers are atomic, and only the thread of the cat writes the pictures.
unsafe impl Send for Link {}
unsafe impl Sync for Link {}
static LINK: OnceLock<Option<Link>> = OnceLock::new();
/// The window of the helper, 0 before it is ready.
static HELPS: AtomicIsize = AtomicIsize::new(0);

impl Link {
    fn new() -> Option<Link> {
        let [memory, bell] = words::names(std::process::id()).map(HSTRING::from);
        unsafe {
            let map = CreateFileMappingW(INVALID_HANDLE_VALUE, None, PAGE_READWRITE, 0, words::ALL as u32, &memory).ok()?;
            let at = MapViewOfFile(map, FILE_MAP_ALL_ACCESS, 0, 0, words::ALL).Value;
            if at.is_null() { return None; }
            let bell = CreateEventW(None, false, false, &bell).ok()?;
            // New memory is all zeros, which is "nothing said yet".
            Some(Link { words: &*(at as *const Words), pictures: at as *mut u8, bell })
        }
    }
    fn ring(&self) { let _ = unsafe { SetEvent(self.bell) }; }
}

/// The helper, while it runs.
fn helper() -> Option<&'static Link> {
    let w = HELPS.load(Relaxed);
    if w == 0 { return None; }
    if !unsafe { IsWindow(Some(HWND(w as _))) }.as_bool() { HELPS.store(0, Relaxed); return None; }
    LINK.get()?.as_ref()
}

/// The helper runs.
pub fn runs() -> bool { helper().is_some() }
/// The pill can lie over what is in front.
pub fn reaches() -> bool { helper().is_some_and(|l| pill_of(l).is_some()) }
/// Some when the helper can show a pill: true when Windows leaves it out of screen copies.
fn pill_of(l: &Link) -> Option<bool> { l.words.ready.hear(&mut 0).filter(|r| r[2] == 1).map(|r| r[1] == 1) }
pub fn pill_hidden() -> Option<bool> { pill_of(helper()?) }

/// Shows a picture of the cat there. False: the helper does not run, or the picture is too big for it.
pub fn cat(px: &[u8], (w, h): (usize, usize), at: POINT) -> bool {
    static WHICH: AtomicU32 = AtomicU32::new(0);
    let Some(l) = helper().filter(|_| px.len() == w * h * 4 && px.len() <= words::PICTURE) else { return false };
    let which = WHICH.fetch_xor(1, Relaxed) ^ 1;
    // SAFETY: both pictures lie inside the memory, and only the thread of the cat comes here.
    unsafe { std::ptr::copy_nonoverlapping(px.as_ptr(), l.pictures.add(words::HEAD + which as usize * words::PICTURE), px.len()) };
    l.words.cat.say([1, at.x, at.y, w as i32, h as i32, which as i32]);
    l.ring();
    true
}
pub fn cat_gone() { if let Some(l) = helper() { l.words.cat.say([0; 6]); l.ring(); } }

/// Shows the pill there: its place and size, and the surface it is drawn on. `made` is another number for each new surface.
pub fn pill(r: RECT, surface: HANDLE, made: i32) -> bool {
    let Some(l) = helper() else { return false };
    l.words.pill.say([1, r.left, r.top, r.right - r.left, r.bottom - r.top, surface.0 as usize as i32, made]);
    l.ring();
    true
}
pub fn pill_gone() { if let Some(l) = helper() { l.words.pill.say([0; 7]); l.ring(); } }
/// Where the pill takes clicks: see `Words::click`.
pub fn click(n: [i32; 7]) { if let Some(l) = helper() { l.words.click.say(n); l.ring(); } }

/// Starts the helper, when there is one. Called by the background process at its start, and after the switch.
pub fn begin() {
    // A test build leaves the one of the installed app alone.
    if exe().is_file() && !crate::apps::PRETEND.load(Relaxed) { serve(&exe()); }
}
fn serve(exe: &Path) -> bool {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    if helper().is_some() { return true; }
    let Some(l) = LINK.get_or_init(Link::new) else { return false };
    // What an earlier one was told counts no more.
    l.words.ready.say([0; 3]);
    l.words.cat.say([0; 6]);
    l.words.pill.say([0; 7]);
    l.words.click.say([0; 7]);
    if shell(exe, &std::process::id().to_string()).is_err() { return false; }
    for _ in 0..50 {
        if let Some([w, ..]) = l.words.ready.hear(&mut 0).filter(|r| r[0] != 0) {
            HELPS.store(w as isize, Relaxed);
            super::send(super::PillEvent::Settings); // the pill makes itself ready for its new place
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

/// Only the shell may start a program with UI access.
fn shell(exe: &Path, words: &str) -> Result<HANDLE, String> {
    let (file, words) = (HSTRING::from(exe.as_os_str()), HSTRING::from(words));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NO_CONSOLE | SEE_MASK_NOASYNC | 0x400, // no message box of Windows when it can't
        lpVerb: w!("open"), lpFile: PCWSTR(file.as_ptr()), lpParameters: PCWSTR(words.as_ptr()), nShow: SW_HIDE.0, ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }.map_err(|e| e.message())?;
    Ok(info.hProcess)
}

// ---- Putting it on this PC and taking it away ----

/// Run as administrator: puts the helper there and asks it whether Windows gave it the right. If not, nothing of it stays.
pub fn install() -> Result<(), String> {
    let done = put();
    if done.is_err() { let _ = remove(); }
    done
}
fn put() -> Result<(), String> {
    close();
    let (dir, exe) = (dir(), exe());
    std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&exe, HELPER)).map_err(|e| e.to_string())?;
    ask_in_manifest(&exe)?;
    powershell(&sign(&exe))?;
    let asked = shell(&exe, "--check")?;
    let mut code = 1;
    unsafe { WaitForSingleObject(asked, 10_000); let _ = GetExitCodeProcess(asked, &mut code); let _ = CloseHandle(asked); }
    if code == 0 { let _ = std::fs::remove_dir_all(programs().join(BEFORE.0)); Ok(()) } else { Err("Windows did not give it the right.".into()) }
}

/// Run as administrator: takes the helper and its certificate off this PC, and what was there before it.
pub fn remove() -> Result<(), String> {
    close();
    powershell(&forget(""))?;
    for dir in [dir(), programs().join(BEFORE.0)] { if dir.exists() { std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?; } }
    Ok(())
}

/// Asks the helper to end, and waits until its file is free. Windows lets only an administrator do this.
fn close() {
    for class in [words::CAT, "LifeOSDesktop.PillOver"].map(HSTRING::from) {
        for _ in 0..30 {
            let Ok(w) = (unsafe { FindWindowW(&class, None) }) else { break };
            let _ = unsafe { PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0)) };
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    std::thread::sleep(Duration::from_millis(200));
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

/// Takes older certificates of ours out of the list this PC trusts, but not the one with the mark `keep`.
fn forget(keep: &str) -> String { format!("Get-ChildItem Cert:\\LocalMachine\\Root, Cert:\\LocalMachine\\My, Cert:\\LocalMachine\\CA | Where-Object {{ $_.Subject -in '{SUBJECT}', '{}' -and $_.Thumbprint -ne '{keep}' }} | Remove-Item -Force\n", BEFORE.1) }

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

/// The switch in Settings. `set`: the helper is on this PC. `runs`: it runs and speaks with us.
#[tauri::command(async)]
pub fn pill_over() -> Value { json!({ "set": exe().is_file(), "runs": unsafe { FindWindowW(&HSTRING::from(words::CAT), None) }.is_ok() }) }

/// Turns it on or off. Windows asks him for administrator rights.
#[tauri::command(async)]
pub fn pill_over_set(on: bool) -> Result<Value, String> {
    if on && smart() { return Err("Smart App Control in Windows Security is on, and it lets no such helper run. Nothing changed.".into()); }
    match crate::tasks::elevated(if on { "--pill-over-set" } else { "--pill-over-drop" })? {
        0 => {}
        _ if on => return Err("Windows did not let the helper lie over Start. All of it is taken away again.".into()),
        c => return Err(format!("Windows did not finish it (code {c}). Try again.")),
    }
    super::post::post(&json!({ "over": true })); // the background process starts it, or shows the pill in its own window again
    if on {
        for _ in 0..50 { if pill_over()["runs"] == true { break; } std::thread::sleep(Duration::from_millis(100)); }
    }
    Ok(pill_over())
}

/// Smart App Control starts only programs that Microsoft knows.
fn smart() -> bool {
    // 1: on, 2: it only watches, 0: off.
    Key::open(Hive::Machine64, r"SYSTEM\CurrentControlSet\Control\CI\Policy").and_then(|k| k.number("VerifiedAndReputablePolicyState")) == Some(1)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let s = sign(Path::new(r"C:\Program Files\Life OS Desktop above Start\it's.exe"));
        assert!(s.contains("finally { Remove-Item -LiteralPath \"Cert:\\LocalMachine\\My\\$($c.Thumbprint)\" -DeleteKey") && s.contains("it''s.exe"));
        assert!(s.contains("-in 'CN=Life OS Desktop above Start on this PC', 'CN=Life OS Desktop pill on this PC' -and $_.Thumbprint -ne $c.Thumbprint }"), "{s}");
    }
}
