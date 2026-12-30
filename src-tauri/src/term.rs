//! The terminal on the Jarvis page: Claude Code or OpenCode, as they were installed, in a real terminal of Windows (ConPTY).
//!
//! It can run anything with his rights, so the way in is narrow. Only two programs start, by a name from here and never with words
//! from the page. They start only in a folder that he chose under Set up, and never under `01_Personal`. The key to type into
//! it goes to the one who opened it (src/lib/term/term.svelte.ts) and to nobody else. A tool of Make runs in a frame without the bridge,
//! and a paired phone finds none of this in link/table.rs. The sign-in is the program's own: nothing here reads or changes it.

use std::ffi::OsStr;
use std::fs::File;
use std::io::{Read, Write};
use std::os::windows::{ffi::OsStrExt, io::{FromRawHandle, OwnedHandle, AsRawHandle}};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::ipc::{Channel, InvokeResponseBody};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE};
use windows_sys::Win32::System::Console::{ClosePseudoConsole, CreatePseudoConsole, ResizePseudoConsole, COORD, HPCON};
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::Threading::*;

type R<T> = Result<T, String>;
const GONE: &str = "This terminal has ended.";

#[derive(Clone, Copy, Debug, PartialEq)]
enum App { Claude, OpenCode }
impl App {
    fn of(name: &str) -> R<App> { match name { "claude" => Ok(App::Claude), "opencode" => Ok(App::OpenCode), _ => Err("Only Claude Code and OpenCode open here.".into()) } }
    fn name(self) -> &'static str { match self { App::Claude => "Claude Code", App::OpenCode => "OpenCode" } }
    /// Where its installers put it: its own one, WinGet, npm, Scoop and Chocolatey. PATH comes last.
    fn places(self, var: &dyn Fn(&str) -> Option<PathBuf>) -> Vec<PathBuf> {
        let (home, local, roaming, all) = (var("USERPROFILE"), var("LOCALAPPDATA"), var("APPDATA"), var("ProgramData"));
        let name = match self { App::Claude => "claude", App::OpenCode => "opencode" };
        let exe = format!("{name}.exe");
        let own = home.as_ref().map(|h| match self { App::Claude => h.join(".local\\bin"), App::OpenCode => h.join(".opencode\\bin") });
        let mut v: Vec<PathBuf> = [own, local.map(|l| l.join("Microsoft\\WinGet\\Links"))].into_iter().flatten().map(|d| d.join(&exe)).collect();
        v.extend(roaming.map(|r| r.join("npm").join(format!("{name}.cmd"))));
        v.extend(home.map(|h| h.join("scoop\\shims").join(&exe)));
        if self == App::OpenCode { v.extend(all.map(|a| a.join("chocolatey\\bin").join(&exe))); }
        // Only whole paths: "." in PATH would run what lies in the folder.
        for d in var("PATH").iter().flat_map(std::env::split_paths).filter(|d| d.is_absolute()) { v.extend([d.join(&exe), d.join(format!("{name}.cmd"))]); }
        v
    }
    fn find(self) -> Option<PathBuf> { self.places(&|k| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from)).into_iter().find(|p| p.is_file()) }
}

/// The folder is one of the chosen ones, it is there, and neither way to write it leads under `01_Personal`.
fn allowed(folder: &str, chosen: &[String], data: &Path) -> R<PathBuf> {
    if !chosen.iter().any(|f| f == folder) { return Err("Choose that folder in Jarvis, Settings first.".into()); }
    crate::make::open::fits(folder, data)?;
    let p = PathBuf::from(folder);
    if !p.is_dir() { return Err(format!("That folder is not there any more: {folder}")); }
    let personal = |p: &Path| p.components().any(|c| c.as_os_str().eq_ignore_ascii_case("01_Personal"));
    if personal(&p) || std::fs::canonicalize(&p).is_ok_and(|r| personal(&r)) { return Err("No terminal opens in 01_Personal. Choose a folder with code.".into()); }
    Ok(p)
}

// ---- the terminal of Windows ----

enum Said<'a> { Bytes(&'a [u8]), End }

struct Pty { console: Mutex<Option<HPCON>>, input: Mutex<File> }
impl Pty {
    fn size(cols: u16, rows: u16) -> COORD { COORD { X: cols.clamp(2, 500) as i16, Y: rows.clamp(2, 300) as i16 } }
    fn console(&self) -> MutexGuard<'_, Option<HPCON>> { self.console.lock().unwrap_or_else(|e| e.into_inner()) }
    fn resize(&self, cols: u16, rows: u16) { if let Some(c) = *self.console() { unsafe { ResizePseudoConsole(c, Self::size(cols, rows)); } } }
    fn write(&self, text: &str) -> R<()> { self.input.lock().unwrap_or_else(|e| e.into_inner()).write_all(text.as_bytes()).map_err(|_| GONE.into()) }
    /// Ends all that runs in it. A browser that the program opened is not in it, and stays.
    fn close(&self) {
        let c = self.console().take(); // on its own line: Windows may wait here for the reader, and nobody should wait for the lock
        if let Some(c) = c { unsafe { ClosePseudoConsole(c) } }
    }
}

fn pipe() -> R<(OwnedHandle, OwnedHandle)> {
    let (mut r, mut w): (HANDLE, HANDLE) = (std::ptr::null_mut(), std::ptr::null_mut());
    if unsafe { CreatePipe(&mut r, &mut w, std::ptr::null(), 0) } == 0 { return Err(failed()); }
    Ok(unsafe { (OwnedHandle::from_raw_handle(r), OwnedHandle::from_raw_handle(w)) })
}
fn failed() -> String { format!("Windows could not start the terminal (error {}).", unsafe { GetLastError() }) }
fn wide(s: &OsStr) -> Vec<u16> { s.encode_wide().chain([0]).collect() }

/// A `.cmd` runs through cmd.exe. The path is one from `places`. `again`: the last talk in that folder goes on; both programs know the word.
fn line(program: &Path, again: bool) -> String {
    let (p, more) = (program.display(), if again { " --continue" } else { "" });
    if program.extension().is_some_and(|e| e.eq_ignore_ascii_case("cmd")) { format!("cmd.exe /d /s /c \"\"{p}\"{more}\"") } else { format!("\"{p}\"{more}") }
}

/// Names that a Claude Code around Life OS sets. With them a new one takes itself for a part of the other.
fn passes(name: &OsStr) -> bool {
    let n = name.to_string_lossy().to_uppercase();
    !["TERM", "COLORTERM", "CLAUDECODE"].contains(&n.as_str()) && !["CLAUDE_CODE_ENTRYPOINT", "CLAUDE_CODE_SESSION", "CLAUDE_CODE_CHILD", "CLAUDE_CODE_SSE_PORT", "WT_"].iter().any(|p| n.starts_with(p))
}

/// What Life OS itself was started with, and what kind of terminal this is. Sorted, as Windows wants it.
fn block() -> Vec<u16> {
    let mut all: Vec<_> = std::env::vars_os().filter(|(k, _)| passes(k)).collect();
    all.extend([("TERM".into(), "xterm-256color".into()), ("COLORTERM".into(), "truecolor".into())]);
    all.sort_by_key(|(k, _)| k.to_ascii_uppercase());
    let mut b: Vec<u16> = all.iter().flat_map(|(k, v)| k.encode_wide().chain([b'=' as u16]).chain(v.encode_wide()).chain([0])).collect();
    b.push(0);
    b
}

/// Starts it and returns at once. `say` gets what it writes, and `End` once, last.
fn start(command: &str, folder: &Path, cols: u16, rows: u16, mut say: impl FnMut(Said) + Send + 'static) -> R<Arc<Pty>> {
    let ((theirs_in, input), (output, theirs_out)) = (pipe()?, pipe()?);
    let mut console: HPCON = 0;
    if unsafe { CreatePseudoConsole(Pty::size(cols, rows), theirs_in.as_raw_handle(), theirs_out.as_raw_handle(), 0, &mut console) } != 0 { return Err(failed()); }
    let pty = Arc::new(Pty { console: Mutex::new(Some(console)), input: Mutex::new(File::from(input)) });

    // Its own thread reads until Windows closes the pipe: closing waits for a reader on older Windows.
    let mut out = File::from(output);
    std::thread::spawn(move || {
        let mut buf = vec![0u8; 32 * 1024];
        while let Ok(n) = out.read(&mut buf) { if n == 0 { break; } say(Said::Bytes(&buf[..n])); }
        say(Said::End);
    });

    let (mut cmd, dir, env) = (wide(OsStr::new(command)), wide(folder.as_os_str()), block());
    let made = unsafe {
        let mut need = 0;
        InitializeProcThreadAttributeList(std::ptr::null_mut(), 1, 0, &mut need);
        let mut room = vec![0usize; need.div_ceil(size_of::<usize>())];
        let list = room.as_mut_ptr().cast();
        let mut si: STARTUPINFOEXW = std::mem::zeroed();
        si.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        // With none named, as Windows Terminal does it. Else it could write to the handles of Life OS itself, past the terminal.
        si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        si.lpAttributeList = list;
        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
        let ok = InitializeProcThreadAttributeList(list, 1, 0, &mut need) != 0
            && UpdateProcThreadAttribute(list, 0, PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize, console as *const _, size_of::<HPCON>(), std::ptr::null_mut(), std::ptr::null()) != 0
            && CreateProcessW(std::ptr::null(), cmd.as_mut_ptr(), std::ptr::null(), std::ptr::null(), 0, EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT, env.as_ptr().cast(), dir.as_ptr(), &si.StartupInfo, &mut pi) != 0;
        let why = failed();
        DeleteProcThreadAttributeList(list);
        if ok { CloseHandle(pi.hThread); Ok(pi.hProcess as usize) } else { Err(why) }
    };
    drop((theirs_in, theirs_out)); // the terminal has its own by now, and the end shows only when no other is open
    match made {
        Err(why) => { pty.close(); Err(why) }
        Ok(process) => {
            let p = pty.clone();
            std::thread::spawn(move || { unsafe { WaitForSingleObject(process as HANDLE, INFINITE); CloseHandle(process as HANDLE); } p.close(); });
            Ok(pty)
        }
    }
}

// ---- the one that runs ----

struct Now { key: String, pty: Arc<Pty> }
/// One at a time: each costs a few hundred MB.
static NOW: Mutex<Option<Now>> = Mutex::new(None);
fn now() -> MutexGuard<'static, Option<Now>> { NOW.lock().unwrap_or_else(|e| e.into_inner()) }
fn with(key: &str) -> R<Arc<Pty>> { now().as_ref().filter(|n| n.key == key).map(|n| n.pty.clone()).ok_or_else(|| GONE.into()) }

/// Which of the two are on this laptop.
#[tauri::command(async)]
pub fn term_apps() -> serde_json::Value { serde_json::json!({ "claude": App::Claude.find().is_some(), "opencode": App::OpenCode.find().is_some() }) }

/// Opens it and returns its key. What it writes comes as bytes on `out`; an empty message is its end. One that a page left behind
/// when it was loaded again ends first: nobody has its key any more.
#[tauri::command(async)]
pub fn term_open(window: tauri::WebviewWindow, app: String, folder: String, again: bool, cols: u16, rows: u16, out: Channel<InvokeResponseBody>) -> R<String> {
    if window.label() != "main" { return Err("Only on the Jarvis page.".into()); }
    let app = App::of(&app)?;
    let at = allowed(&folder, &crate::make::open::folders(), &crate::notes::root())?;
    let program = app.find().ok_or_else(|| format!("{} is not on this laptop.", app.name()))?;
    let mut secret = [0u8; 16];
    getrandom::fill(&mut secret).map_err(|e| e.to_string())?;
    let key: String = secret.iter().map(|b| format!("{b:02x}")).collect();
    let mut n = now(); // held until it stands there, so two presses give one
    let old = n.take();
    if let Some(o) = old { std::thread::spawn(move || o.pty.close()); }
    let pty = start(&line(&program, again), &at, cols, rows, move |s| { let _ = out.send(InvokeResponseBody::Raw(match s { Said::Bytes(b) => b.to_vec(), Said::End => vec![] })); })?;
    *n = Some(Now { key: key.clone(), pty });
    Ok(key)
}
#[tauri::command(async)]
pub fn term_write(key: String, text: String) -> R<()> { with(&key)?.write(&text) }
#[tauri::command(async)]
pub fn term_size(key: String, cols: u16, rows: u16) -> R<()> { with(&key)?.resize(cols, rows); Ok(()) }
#[tauri::command(async)]
pub fn term_end(key: String) -> R<()> {
    let pty = with(&key)?;
    now().take_if(|n| n.key == key);
    pty.close();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn only_two_programs_and_only_whole_paths() {
        for bad in ["cmd", "claude.exe", "Claude", "", "claude --help"] { assert!(App::of(bad).is_err(), "{bad}"); }
        let var = |k: &str| Some(PathBuf::from(match k { "USERPROFILE" => r"C:\Users\x", "LOCALAPPDATA" => r"C:\l", "APPDATA" => r"C:\r", "PATH" => r".;C:\tools;bin", _ => return None }));
        let all = App::Claude.places(&var);
        assert_eq!(all[0], Path::new(r"C:\Users\x\.local\bin\claude.exe"));
        assert!(all.contains(&r"C:\tools\claude.exe".into()) && all.iter().all(|p| p.is_absolute()), "{all:?}");
        assert_eq!(line(Path::new(r"C:\a b\claude.exe"), false), r#""C:\a b\claude.exe""#);
        assert_eq!(line(Path::new(r"C:\a b\claude.exe"), true), r#""C:\a b\claude.exe" --continue"#);
        assert_eq!(line(Path::new(r"C:\a b\opencode.cmd"), true), r#"cmd.exe /d /s /c ""C:\a b\opencode.cmd" --continue""#);
        for (name, goes) in [("ClaudeCode", false), ("CLAUDE_CODE_SESSION_ID", false), ("WT_SESSION", false), ("PATH", true), ("CLAUDE_CODE_GIT_BASH_PATH", true)] { assert_eq!(passes(OsStr::new(name)), goes, "{name}"); }
    }

    #[test]
    fn it_starts_in_a_chosen_folder_and_never_in_01_personal() {
        let base = std::env::temp_dir().join(format!("life-os-term-{}", std::process::id()));
        let (code, private) = (base.join("code"), base.join("01_Personal").join("code"));
        for d in [&code, &private] { std::fs::create_dir_all(d).unwrap(); }
        let s = |p: &Path| p.to_string_lossy().into_owned();
        let (data, chosen) = (base.join("01_Personal").join("Life OS"), [s(&code), s(&private), s(&base.join("gone"))]);
        assert!(allowed(&chosen[0], &chosen, &data).is_ok());
        assert!(allowed(&chosen[0], &[], &data).unwrap_err().contains("Settings"), "not chosen");
        assert!(allowed(&chosen[1], &chosen, &data).unwrap_err().contains("01_Personal"));
        assert!(allowed(&chosen[2], &chosen, &data).unwrap_err().contains("not there"));
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Wine gives a program no handles of the terminal by itself, so there this one takes them by name. On Windows that loses letters.
    fn shell() -> &'static str {
        if Path::new(r"C:\windows\system32\winecfg.exe").exists() { r#"cmd.exe /d /q /c "cmd.exe /d /q <CON >CON""# } else { "cmd.exe /d /q" }
    }

    /// A real one: it hears what is typed, stands in its folder, and tells its end once.
    #[test]
    fn a_program_runs_in_it_until_it_ends() {
        let dir = std::env::temp_dir().join(format!("life-os-pty-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (tx, rx) = mpsc::channel::<Option<Vec<u8>>>();
        let run = |tx: mpsc::Sender<Option<Vec<u8>>>| start(shell(), &dir, 100, 30, move |s| { let _ = tx.send(match s { Said::Bytes(b) => Some(b.to_vec()), Said::End => None }); }).unwrap();
        let pty = run(tx);
        pty.resize(120, 40);
        pty.write("echo forty> here.txt\r").unwrap();
        pty.write("exit\r").unwrap();
        let mut seen = vec![];
        while let Some(b) = rx.recv_timeout(Duration::from_secs(30)).expect("it ends") { seen.extend(b); }
        let seen = String::from_utf8_lossy(&seen);
        assert_eq!(std::fs::read_to_string(dir.join("here.txt")).unwrap_or_default().trim(), "forty", "{seen:?}");
        assert!(seen.contains("echo forty"), "it draws what is typed: {seen:?}");

        let (tx, rx) = mpsc::channel();
        let pty = run(tx);
        std::thread::sleep(Duration::from_millis(500));
        pty.close();
        pty.close();
        while rx.recv_timeout(Duration::from_secs(30)).expect("closing ends it").is_some() {}
        let _ = std::fs::remove_dir_all(&dir);
    }
}
