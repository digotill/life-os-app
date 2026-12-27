//! Machine-task runner: runs the scripts in OneDrive\.claude\machine-tasks and
//! Dropbox\.claude\machine-tasks, with the rules in OneDrive\.claude\README.md.
//! Runs at start, a few seconds after a task file changes, and every hour.
//! A script runs only once you approve it in Settings; any change asks again.
//! The admin half lives in %ProgramData%\LifeOSDesktop, which only administrators can change: the copy of
//! Life OS the elevated task starts, its own approvals (each one given through the Windows admin
//! prompt) and the exact approved text it runs. So nothing running as you can make something run as admin.

use std::collections::BTreeMap;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime};

const NO_WINDOW: u32 = 0x0800_0000;
const TIMEOUT: Duration = Duration::from_secs(15 * 60);
pub const ADMIN_TASK: &str = r"\LifeOSDesktop\MachineTask";

struct Space {
    key: &'static str,
    prefix: &'static str,
    root: PathBuf,
    done_name: &'static str,
    /// While this hook exists, Claude runs the folder's tasks itself.
    guard: Option<PathBuf>,
}

impl Space {
    fn dir(&self) -> PathBuf { self.root.join(r".claude\machine-tasks") }
    fn me(&self) -> String {
        let map = read_json(&self.root.join(r".claude\machines.json"));
        map.get(&std::env::var("USERNAME").unwrap_or_default()).and_then(|v| v.as_str()).unwrap_or("").to_string()
    }
}

fn spaces() -> Vec<Space> {
    if crate::homedir::OWN_FOLDER { return vec![]; } // the public copy runs no script of another Life OS on this PC
    let home = PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default());
    vec![
        Space { key: "onedrive", prefix: "", root: home.join("OneDrive"), done_name: "done.json", guard: None },
        Space {
            key: "dropbox",
            prefix: "Dropbox: ",
            root: home.join("Dropbox"),
            done_name: "dropbox-done.json",
            guard: Some(home.join(r"Dropbox\.claude\hooks\machine_tasks.py")),
        },
    ]
}

pub fn state_dir() -> PathBuf {
    let d = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\tasks");
    let _ = fs::create_dir_all(&d);
    // First run: carry old Hub's done lists over, so finished once-tasks never run again.
    let old = d.parent().unwrap().parent().unwrap().join(r"Hub\tasks");
    for f in ["done.json", "dropbox-done.json"] {
        if !d.join(f).exists() && old.join(f).exists() {
            let _ = fs::copy(old.join(f), d.join(f));
        }
    }
    d
}

#[derive(Debug, PartialEq)]
struct Header { machines: String, kind: String, admin: bool, remind: String }

fn header(text: &str) -> Header {
    let mut h = Header { machines: "all".into(), kind: "once".into(), admin: false, remind: String::new() };
    for line in text.lines().take(15) {
        let Some(rest) = line.trim().strip_prefix('#') else { continue };
        let Some((k, v)) = rest.split_once(':') else { continue };
        let v = v.trim().to_string();
        match k.trim().to_ascii_lowercase().as_str() {
            "machines" => h.machines = v,
            "kind" => h.kind = v.to_ascii_lowercase(),
            "admin" => h.admin = v.eq_ignore_ascii_case("yes"),
            "remind" => h.remind = v,
            _ => {}
        }
    }
    h
}

/// What a script does, in its own words: its first comment that is no setting, up to the end of the sentence. Empty when it has none.
fn says(text: &str) -> String {
    let (mut out, mut block) = (String::new(), "");
    for line in text.trim_start_matches('\u{feff}').lines().take(40).map(str::trim) {
        let mut l = line;
        if block.is_empty() {
            if l.is_empty() || l.starts_with("#!") || l.starts_with("# -*-") { if out.is_empty() { continue; } break; }
            if let Some((open, close)) = [("\"\"\"", "\"\"\""), ("'''", "'''"), ("<#", "#>")].into_iter().find(|b| l.starts_with(b.0)) { block = close; l = &l[open.len()..]; }
            else if let Some(rest) = l.strip_prefix('#') { l = rest; }
            else { break; }
        }
        let last = !block.is_empty() && l.contains(block);
        if last { l = l.split(block).next().unwrap_or_default(); }
        l = l.trim_start_matches('#').trim();
        if l.split_once(':').is_some_and(|(k, _)| ["machines", "kind", "admin", "remind"].contains(&k.trim().to_ascii_lowercase().as_str())) || out.is_empty() && l.starts_with('.') { l = ""; }
        if l.is_empty() && !out.is_empty() { break; }
        if !l.is_empty() { if !out.is_empty() { out.push(' '); } out.push_str(l); }
        if last || out.ends_with(['.', '!', '?']) || out.len() > 160 { break; }
    }
    if out.chars().count() > 160 { out = out.chars().take(159).chain(['…']).collect(); }
    out
}

fn mine(h: &Header, me: &str) -> bool {
    (h.kind == "once" || h.kind == "every")
        && h.machines.split(',').map(|m| m.trim().to_ascii_lowercase()).any(|m| m == "all" || m == me)
}

fn is_task(name: &str) -> bool {
    let ok_ext = name.ends_with(".ps1") || name.ends_with(".py");
    let first = name.chars().next().is_some_and(|c| c.is_ascii_digit() || c.is_ascii_lowercase());
    ok_ext && first && name.chars().all(|c| c.is_ascii_digit() || c.is_ascii_lowercase() || "._-".contains(c))
}

/// Like read_json, but a file that exists and cannot be read stops the caller: a write would wipe it.
fn read_json_strict(p: &Path) -> Result<serde_json::Map<String, serde_json::Value>, String> {
    match fs::read_to_string(p) {
        Ok(s) => serde_json::from_str(s.trim_start_matches('\u{feff}')).map_err(|e| format!("Could not read {}: {e}", p.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Default::default()),
        Err(e) => Err(format!("Could not read {}: {e}", p.display())),
    }
}

fn read_json(p: &Path) -> serde_json::Map<String, serde_json::Value> {
    fs::read_to_string(p).ok().and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok()).unwrap_or_default()
}

fn write_json(p: &Path, v: &serde_json::Value) -> Result<(), String> { crate::notes::write_atomic(p, &v.to_string()).inspect_err(|e| log(&state_dir(), e)) }

/// Approvals live on this PC only, never in the synced folder, so a new or
/// changed script in OneDrive or Dropbox cannot approve itself.
fn approvals_path() -> PathBuf { state_dir().join("approved.json") }

pub(crate) fn known(id: &windows::core::GUID) -> Option<PathBuf> {
    use windows::Win32::UI::Shell::{SHGetKnownFolderPath, KF_FLAG_DEFAULT};
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _));
        s.map(PathBuf::from)
    }
}

/// From Windows itself, not from environment variables, which anything running as you can change.
pub fn admin_dir() -> PathBuf {
    known(&windows::Win32::UI::Shell::FOLDERID_ProgramData).unwrap_or_else(|| PathBuf::from(r"C:\ProgramData")).join("LifeOSDesktop")
}
fn admin_exe() -> PathBuf { admin_dir().join("life-os-admin.exe") }
fn admin_approvals() -> PathBuf { admin_dir().join("approved-admin.json") }
fn system(exe: &str) -> PathBuf {
    known(&windows::Win32::UI::Shell::FOLDERID_System).unwrap_or_else(|| PathBuf::from(r"C:\Windows\System32")).join(exe)
}

/// A script's fingerprint: any change to the file asks again.
fn fingerprint(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Debug, PartialEq)]
enum Okay { Yes, No, Ask }

/// What you said about this exact script: run it, never run it, or not asked yet.
fn okay(approved: &serde_json::Map<String, serde_json::Value>, key: &str, print: &str) -> Okay {
    match approved.get(key).and_then(|v| v.as_str()) {
        Some(v) if v == print => Okay::Yes,
        Some(v) if v.strip_prefix("no:") == Some(print) => Okay::No,
        _ => Okay::Ask,
    }
}

fn now() -> String { chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string() }

fn log(state: &Path, line: &str) {
    use std::io::Write;
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(state.join("tasks.log")) {
        let _ = writeln!(f, "{} {}", now(), line);
    }
}

fn python() -> Vec<String> {
    let out = Command::new("where").arg("python").creation_flags(NO_WINDOW).output();
    let real = out.ok().and_then(|o| {
        String::from_utf8_lossy(&o.stdout).lines().find(|l| !l.contains("WindowsApps")).map(str::to_string)
    });
    match real { Some(p) => vec![p], None => vec!["py".into(), "-3".into()] }
}

/// Runs one script with no window, 15 minutes at most. Returns the exit code and its output on one line.
fn run_script(path: &Path) -> (i32, String) {
    let cmd = if path.extension().is_some_and(|e| e == "ps1") {
        let mut c = Command::new(system(r"WindowsPowerShell\v1.0\powershell.exe"));
        c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(path);
        c
    } else {
        let py = python();
        let mut c = Command::new(&py[0]);
        c.args(&py[1..]).arg(path);
        c
    };
    run_to_end(cmd)
}

fn run_to_end(mut cmd: Command) -> (i32, String) {
    let child = cmd.creation_flags(NO_WINDOW).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    match child.map_err(|e| e.to_string()).and_then(|c| crate::code::run_child(c, TIMEOUT)) {
        Ok((_, true, _)) => (1, "timed out after 15 minutes".into()),
        Ok((s, _, code)) => (code.unwrap_or(1), s.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" / ")),
        Err(e) => (1, e),
    }
}

/// Runs this machine's due tasks. `admin` picks which half: the elevated
/// scheduled task runs the admin ones, the app runs the rest.
/// Returns the result lines per space key.
pub fn run_all(admin: bool) -> BTreeMap<&'static str, Vec<String>> {
    let state = state_dir();
    let mut lines = BTreeMap::new();
    let mut admin_due = false;
    for s in spaces() {
        let dir = s.dir();
        if !dir.is_dir() || s.guard.as_ref().is_some_and(|g| g.exists()) { continue; }
        let me = s.me();
        let mut got = Vec::new();
        if me.is_empty() {
            got.push(format!("this machine's user is not in {}", s.root.join(r".claude\machines.json").display()));
            lines.insert(s.key, got);
            continue;
        }
        let done_path = state.join(s.done_name);
        // An unreadable done list would run every once-task again, so this space waits.
        let mut done = match read_json_strict(&done_path) {
            Ok(d) => d,
            Err(e) => { lines.insert(s.key, vec![e]); continue; }
        };
        // The admin pass trusts only the approvals in the protected folder.
        let approved = read_json(&if admin { admin_approvals() } else { approvals_path() });
        let admin_ok = read_json(&admin_approvals());
        let mut names: Vec<String> = fs::read_dir(&dir).into_iter().flatten().flatten()
            .filter_map(|e| e.file_name().into_string().ok()).filter(|n| is_task(n)).collect();
        names.sort();
        for name in names {
            let path = dir.join(&name);
            let Ok(text) = fs::read_to_string(&path) else { continue };
            let h = header(text.trim_start_matches('\u{feff}'));
            if !mine(&h, &me) || (h.kind == "once" && done.contains_key(&name)) { continue; }
            let (key, print) = (format!("{}/{name}", s.key), fingerprint(text.as_bytes()));
            match okay(&approved, &key, &print) {
                Okay::Yes => {}
                Okay::No => continue,
                Okay::Ask => { if !admin { got.push(format!("waiting for you: {name}")); } continue; }
            }
            if h.admin && !admin && okay(&admin_ok, &key, &print) != Okay::Yes { got.push(format!("waiting for you: {name}")); continue; }
            if h.admin != admin { admin_due |= h.admin; continue; }
            // As admin, run a copy of the exact text checked above, from the folder only admins can change.
            let run = if admin { match protected_copy(&key, &path, text.as_bytes()) { Ok(p) => p, Err(e) => { got.push(format!("failed {name}: {e}")); continue; } } } else { path.clone() };
            let (code, out) = run_script(&run);
            log(&state, &format!("{}{}{} -> {}{}", s.prefix, name, if admin { " (admin)" } else { "" }, code,
                if out.is_empty() { String::new() } else { format!(" | {out}") }));
            if code == 0 {
                if h.kind == "once" {
                    done.insert(name.clone(), now().into());
                    got.push(format!("done {name}"));
                    // At once: the next script can take 15 minutes, and this one must not run again when the power goes.
                    if let Err(e) = write_json(&done_path, &serde_json::Value::Object(done.clone())) { got.push(format!("it may run again: {e}")); }
                }
            } else if !h.remind.is_empty() {
                got.push(format!("needs you: {}", h.remind));
            } else {
                got.push(format!("failed {name}: {}", if out.is_empty() { format!("exit {code}") } else { out }));
            }
        }
        lines.insert(s.key, got);
    }
    if admin_due && !admin {
        for (k, l) in run_admin(&state) { lines.entry(k).or_default().extend(l); }
    }
    lines
}

fn protected_copy(key: &str, path: &Path, bytes: &[u8]) -> Result<PathBuf, String> {
    let d = admin_dir().join("run");
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let p = d.join(format!("{}.{}", key.replace('/', "-"), path.extension().and_then(|e| e.to_str()).unwrap_or("txt")));
    fs::write(&p, bytes).map_err(|e| format!("could not copy it to run: {e}"))?;
    Ok(p)
}

/// Starts the elevated scheduled task and waits for its lines.
fn run_admin(state: &Path) -> BTreeMap<&'static str, Vec<String>> {
    let out = state.join("admin-lines.json");
    let asked = SystemTime::now();
    let ran = Command::new("schtasks").args(["/run", "/tn", ADMIN_TASK]).creation_flags(NO_WINDOW).output();
    let mut res = BTreeMap::new();
    if !ran.is_ok_and(|o| o.status.success()) {
        res.insert("onedrive", vec!["jobs that need Windows permission wait: set them up in Settings, This PC, Small jobs".into()]);
        return res;
    }
    let start = Instant::now();
    while start.elapsed() < TIMEOUT + Duration::from_secs(60) {
        std::thread::sleep(Duration::from_secs(1));
        let fresh = fs::metadata(&out).and_then(|m| m.modified()).is_ok_and(|t| t > asked);
        if fresh {
            for s in spaces() {
                if let Some(a) = read_json(&out).get(s.key).and_then(|v| v.as_array()) {
                    res.insert(s.key, a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect());
                }
            }
            return res;
        }
    }
    res.insert("onedrive", vec!["admin tasks timed out".into()]);
    res
}

/// Entry for the elevated scheduled task: run the admin tasks, hand the lines back.
pub fn admin_main() {
    let lines = run_all(true);
    let _ = write_json(&state_dir().join("admin-lines.json"), &serde_json::to_value(&lines).unwrap_or_default());
}

/// Saves results\<me>.json for each space, synced, so either machine's Claude can read both.
fn save_results(lines: &BTreeMap<&'static str, Vec<String>>) {
    let computer = std::env::var("COMPUTERNAME").unwrap_or_default();
    for s in spaces() {
        let Some(l) = lines.get(s.key) else { continue };
        let me = s.me();
        if me.is_empty() { continue; }
        let dir = s.dir().join("results");
        let _ = fs::create_dir_all(&dir);
        let _ = write_json(&dir.join(format!("{me}.json")), &serde_json::json!({ "at": now(), "lines": l, "computer": computer }));
    }
}

/// For the Settings page, read only: each space's last saved results, the
/// scripts waiting for you with their text, and the log path.
pub fn status() -> serde_json::Value {
    let approved = read_json(&approvals_path());
    let admin_ok = read_json(&admin_approvals());
    let mut waiting = Vec::new();
    // Without the folder of such scripts there is nothing to say of it.
    let spaces: Vec<_> = spaces().into_iter().filter(|s| s.dir().is_dir()).filter(|s| s.guard.as_ref().is_none_or(|g| !g.exists())).map(|s| {
        let me = s.me();
        let r = if me.is_empty() { Default::default() } else { read_json(&s.dir().join(format!(r"results\{me}.json"))) };
        let done = read_json(&state_dir().join(s.done_name));
        let mut names: Vec<String> = fs::read_dir(s.dir()).into_iter().flatten().flatten()
            .filter_map(|e| e.file_name().into_string().ok()).filter(|n| !me.is_empty() && is_task(n)).collect();
        names.sort();
        for name in names {
            let Ok(text) = fs::read_to_string(s.dir().join(&name)) else { continue };
            let h = header(text.trim_start_matches('\u{feff}'));
            if !mine(&h, &me) || (h.kind == "once" && done.contains_key(&name)) { continue; }
            let (key, print) = (format!("{}/{name}", s.key), fingerprint(text.as_bytes()));
            let mine_ok = okay(&approved, &key, &print);
            // An admin script you said yes to still waits for the Windows admin prompt.
            let admin_wait = h.admin && mine_ok == Okay::Yes && okay(&admin_ok, &key, &print) != Okay::Yes;
            if mine_ok != Okay::Ask && !admin_wait { continue; }
            let shown: String = text.chars().take(20_000).collect();
            waiting.push(serde_json::json!({
                "space": s.key, "name": name, "what": says(&text), "hash": print, "admin": h.admin, "kind": h.kind,
                "text": shown, "cut": shown.len() < text.len(), "admin_wait": admin_wait,
            }));
        }
        serde_json::json!({ "key": s.key, "me": me, "at": r.get("at"), "lines": r.get("lines") })
    }).collect();
    serde_json::json!({ "spaces": spaces, "waiting": waiting, "log": log_path() })
}

/// How many scripts wait for you, for the line on Overview.
#[tauri::command(async)]
pub fn tasks_waiting() -> usize { status()["waiting"].as_array().map_or(0, Vec::len) }

/// Your answer for one script, from Settings. `hash` is the text you read:
/// if the file changed since, nothing is saved and you look again. No `run`: the answer is taken back, and it asks again.
#[tauri::command(async)]
pub fn task_decide(space: String, name: String, hash: String, run: Option<bool>) -> Result<(), String> {
    let _saving = crate::notes::saving();
    let s = spaces().into_iter().find(|s| s.key == space).ok_or("Unknown task folder")?;
    if !is_task(&name) { return Err("Not a task script".into()); }
    let bytes = fs::read(s.dir().join(&name)).map_err(|e| format!("Could not read {name}: {e}"))?;
    if fingerprint(&bytes) != hash { return Err(format!("{name} changed since you opened it. Look again.")); }
    let path = approvals_path();
    let mut approved = read_json_strict(&path)?;
    let key = format!("{space}/{name}");
    match run { Some(yes) => { approved.insert(key, (if yes { hash } else { format!("no:{hash}") }).into()); } None => { approved.remove(&key); } }
    write_json(&path, &serde_json::Value::Object(approved))
}

/// No create_dir here, unlike state_dir: the window only reads.
pub fn log_path() -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\tasks\tasks.log")
}

/// Says each script that waits for your yes once on the pill, at the next of the three calls, and takes back one that no longer waits.
fn say_waiting(told: &mut Vec<String>) {
    use crate::pill::{self, Kind, Note, Open};
    let (status, said) = (status(), pill::said::topics());
    let word = |t: &serde_json::Value, k: &str| t[k].as_str().unwrap_or_default().to_string();
    let now: Vec<(String, String)> = status["waiting"].as_array().into_iter().flatten().map(|t| (format!("script {} {}", word(t, "name"), word(t, "hash")), if word(t, "what").is_empty() { word(t, "name") } else { word(t, "what") })).collect();
    for old in told.iter().filter(|t| !now.iter().any(|(n, _)| n == *t)) { pill::unsay(old.clone()); }
    for (topic, name) in now.iter().filter(|(t, _)| !told.contains(t) && !said.contains(t)) {
        pill::note(Note { line: name.clone(), open: Open::Page("bell".into()), at: crate::remind::next_call(chrono::Local::now()), ..Note::new(Kind::Script, topic.clone(), "A script waits for your yes") });
    }
    *told = now.into_iter().map(|(t, _)| t).collect();
}

/// Runs forever on its own thread: at start, after file changes, and every hour.
pub fn start() {
    std::thread::spawn(|| {
        use notify::{RecursiveMode, Watcher};
        let (tx, rx) = mpsc::channel();
        // Our own writes to results\ and the state folder must not wake the loop, or it never rests.
        // An approval from Settings does, so the script runs at once.
        let (state, admin) = (state_dir(), admin_dir());
        let mut watcher = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
            let wakes = |p: &PathBuf| if p.starts_with(&state) { p.file_name().is_some_and(|n| n == "approved.json") }
                else if p.starts_with(&admin) { p.file_name().is_some_and(|n| n == "approved-admin.json") }
                else { !p.components().any(|c| c.as_os_str() == "results") };
            if e.is_ok_and(|e| e.paths.iter().any(wakes)) {
                let _ = tx.send(());
            }
        }).ok();
        for s in spaces() {
            if let Some(w) = watcher.as_mut() { let _ = w.watch(&s.dir(), RecursiveMode::NonRecursive); }
        }
        if let Some(w) = watcher.as_mut() { let _ = w.watch(&state_dir(), RecursiveMode::NonRecursive); }
        // An admin yes, given through the Windows prompt, lands here. Set up later, it is seen at the hourly run.
        if let Some(w) = watcher.as_mut() { let _ = w.watch(&admin_dir(), RecursiveMode::NonRecursive); }
        let mut told = vec![];
        loop {
            save_results(&run_all(false));
            say_waiting(&mut told);
            // Wait for a change or the hourly run; settle 3 s so a burst of saves is one run.
            match rx.recv_timeout(Duration::from_secs(3600)) {
                Ok(()) => { std::thread::sleep(Duration::from_secs(3)); while rx.try_recv().is_ok() {} }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => std::thread::sleep(Duration::from_secs(3600)),
            }
        }
    });
}

/// The elevated task: it starts only when Life OS asks, for this person, on battery too.
fn admin_plan(user: &str, exe: &str) -> String {
    let safe = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    format!(r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers />
  <Principals><Principal id="Author"><UserId>{}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author"><Exec><Command>{}</Command><Arguments>--admin-tasks</Arguments></Exec></Actions>
</Task>
"#, safe(user), safe(exe))
}

/// Run elevated (from the Settings button, through the Windows admin prompt). Locks %ProgramData%\LifeOSDesktop
/// to administrators, copies this Life OS there and points the elevated task at the copy.
pub fn install_admin() -> Result<(), String> {
    let d = admin_dir();
    let first = !admin_exe().exists();
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let icacls = |args: &[&str]| Command::new(system("icacls.exe")).arg(&d).args(args).creation_flags(NO_WINDOW).output()
        .map_err(|e| e.to_string()).and_then(|o| if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stdout).to_string()) });
    // Administrators own it; only they and Windows can write; everyone else can only read.
    icacls(&["/setowner", "*S-1-5-32-544", "/T", "/C", "/Q"])?;
    icacls(&["/inheritance:r", "/grant:r", "*S-1-5-32-544:(OI)(CI)F", "*S-1-5-18:(OI)(CI)F", "*S-1-5-32-545:(OI)(CI)RX", "/T", "/C", "/Q"])?;
    // A folder someone else made before the first set-up starts empty, so nothing of theirs is trusted.
    if first {
        for e in fs::read_dir(&d).map_err(|e| e.to_string())?.flatten() {
            let p = e.path();
            let _ = if p.is_dir() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) };
        }
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    fs::copy(&exe, admin_exe()).map_err(|e| format!("Could not copy Life OS: {e}"))?;
    let user = std::env::var("USERNAME").unwrap_or_default();
    // From a file, as the words of schtasks have none for the battery. It lies in the folder that only administrators can write to.
    let plan = d.join("task.xml");
    let xml: Vec<u8> = std::iter::once(0xfeff).chain(admin_plan(&match std::env::var("USERDOMAIN") { Ok(d) if !d.is_empty() => format!("{d}\\{user}"), _ => user }, &admin_exe().display().to_string()).encode_utf16()).flat_map(u16::to_le_bytes).collect();
    fs::write(&plan, xml).map_err(|e| e.to_string())?;
    let o = Command::new(system("schtasks.exe")).args(["/create", "/f", "/tn", ADMIN_TASK, "/xml"]).arg(&plan).creation_flags(NO_WINDOW).output();
    let _ = fs::remove_file(&plan);
    let o = o.map_err(|e| e.to_string())?;
    if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).to_string()) }
}

/// Run elevated: saves your yes for one admin script, if its text is still the text you read.
/// Exit 2 means it changed.
pub fn approve_admin(space: &str, name: &str, hash: &str) -> i32 {
    let Some(s) = spaces().into_iter().find(|s| s.key == space) else { return 1 };
    if !is_task(name) || !admin_exe().exists() { return 1; }
    match fs::read(s.dir().join(name)) { Ok(b) if fingerprint(&b) == hash => {} Ok(_) => return 2, Err(_) => return 1 }
    let Ok(mut approved) = read_json_strict(&admin_approvals()) else { return 1 };
    approved.insert(format!("{space}/{name}"), hash.into());
    i32::from(write_json(&admin_approvals(), &serde_json::Value::Object(approved)).is_err())
}

/// Starts this Life OS again as administrator, which shows the Windows prompt, and waits for it.
pub(crate) fn elevated(args: &str) -> Result<i32, String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SEE_MASK_NO_CONSOLE, SHELLEXECUTEINFOW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
    use windows::core::{w, HSTRING, PCWSTR};
    let exe = HSTRING::from(std::env::current_exe().map_err(|e| e.to_string())?.as_os_str());
    let params = HSTRING::from(args);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NO_CONSOLE,
        lpVerb: w!("runas"), lpFile: PCWSTR(exe.as_ptr()), lpParameters: PCWSTR(params.as_ptr()), nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        if ShellExecuteExW(&mut info).is_err() { return Err("Windows did not get a yes, so nothing changed.".into()); }
        WaitForSingleObject(info.hProcess, 120_000);
        let mut code = 1u32;
        let _ = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        Ok(code as i32)
    }
}

/// For Settings: is the admin task set up, and is its copy this version of Life OS?
#[tauri::command(async)]
pub fn tasks_admin_info() -> serde_json::Value {
    let set = admin_exe().is_file() && Command::new(system("schtasks.exe")).args(["/query", "/tn", ADMIN_TASK]).creation_flags(NO_WINDOW).output().is_ok_and(|o| o.status.success());
    let same = || -> Option<bool> { Some(fingerprint(&fs::read(admin_exe()).ok()?) == fingerprint(&fs::read(std::env::current_exe().ok()?).ok()?)) };
    serde_json::json!({ "set": set, "current": set && same().unwrap_or(false) })
}

#[tauri::command(async)]
pub fn tasks_admin_setup() -> Result<(), String> {
    match elevated("--install-admin")? { 0 => Ok(()), c => Err(format!("The set-up did not finish (code {c}). Try again.")) }
}

#[tauri::command(async)]
pub fn task_admin_approve(space: String, name: String, hash: String) -> Result<(), String> {
    if !spaces().iter().any(|s| s.key == space) || !is_task(&name) || hash.len() != 64 || !hash.chars().all(|c| c.is_ascii_hexdigit()) { return Err("Not a task script".into()); }
    if !admin_exe().exists() { return Err("Set it up first: Small jobs, just below.".into()); }
    match elevated(&format!("--approve-admin {space} {name} {hash}"))? {
        0 => Ok(()),
        2 => Err(format!("{name} changed since you opened it. Look again.")),
        c => Err(format!("Could not save the admin yes (code {c}). Try again.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_says_what_it_does() {
        for (text, want) in [
            ("#!/usr/bin/env python\n# machines: all\n# kind: every\n# Keeps the notes the same\n# on both computers. And more.\nimport os", "Keeps the notes the same on both computers. And more."),
            ("# kind: every\n\"\"\"Copies the mods.\n\nLong words.\"\"\"\nimport os\n# not this", "Copies the mods."),
            ("\u{feff}<#\n.SYNOPSIS\n  Tidies Downloads\n#>\nRemove-Item x", "Tidies Downloads"),
            ("'''\nInstalls the plugins\n'''", "Installs the plugins"),
            ("# machines: pc\nimport os\n# later", ""), ("", ""),
        ] { assert_eq!(says(text), want, "{text}"); }
        assert_eq!(says(&format!("# {}", "a".repeat(300))).chars().count(), 160);
    }

    #[test]
    fn admin_jobs_start_on_battery_too() {
        let x = admin_plan(r"PC\Tom & Co", r"C:\ProgramData\LifeOSDesktop\life-os-admin.exe");
        for s in ["<DisallowStartIfOnBatteries>false<", "<StopIfGoingOnBatteries>false<", "<RunLevel>HighestAvailable<", r"<UserId>PC\Tom &amp; Co<", r"<Command>C:\ProgramData\LifeOSDesktop\life-os-admin.exe</Command><Arguments>--admin-tasks<"] { assert!(x.contains(s), "{s}"); }
    }

    #[test]
    fn reads_headers() {
        let h = header("# machines: pc, laptop\n# kind: Every\n# admin: yes\n# remind: sign in\nrest");
        assert_eq!(h, Header { machines: "pc, laptop".into(), kind: "every".into(), admin: true, remind: "sign in".into() });
        assert!(mine(&h, "laptop") && !mine(&h, "other"));
        assert!(mine(&header("x"), "pc"), "no header means all machines, once");
        assert!(!mine(&header("# kind: never"), "pc"));
    }

    #[test]
    fn a_script_runs_only_as_approved() {
        let print = fingerprint(b"Write-Host hi");
        assert_eq!(print.len(), 64);
        let mut a = serde_json::Map::new();
        assert_eq!(okay(&a, "onedrive/a.ps1", &print), Okay::Ask);
        a.insert("onedrive/a.ps1".into(), print.clone().into());
        assert_eq!(okay(&a, "onedrive/a.ps1", &print), Okay::Yes);
        assert_eq!(okay(&a, "dropbox/a.ps1", &print), Okay::Ask, "each folder asks on its own");
        assert_eq!(okay(&a, "onedrive/a.ps1", &fingerprint(b"Write-Host bye")), Okay::Ask, "a change asks again");
        a.insert("onedrive/a.ps1".into(), format!("no:{print}").into());
        assert_eq!(okay(&a, "onedrive/a.ps1", &print), Okay::No);
    }

    /// More than the 64 KB a pipe holds: such a script stood still until its 15 minutes were over.
    #[test]
    fn a_script_that_prints_much_ends() {
        let mut c = Command::new("cmd");
        c.args(["/c", &format!("for /L %i in (1,1,2000) do @echo {}", "x".repeat(60))]);
        let from = Instant::now();
        let (code, out) = run_to_end(c);
        assert!(code == 0 && out.len() > 100_000 && from.elapsed() < Duration::from_secs(60), "{code} {}", out.len());
    }

    #[test]
    fn task_names() {
        assert!(is_task("2026-12-17-stop-old-hub.ps1") && is_task("a.py"));
        assert!(!is_task("README.md") && !is_task("Big.ps1") && !is_task("results") && !is_task("x y.ps1"));
    }

    #[test]
    fn unreadable_done_list_stops_instead_of_reading_empty() {
        let d = std::env::temp_dir().join(format!("life-os-done-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        assert!(read_json_strict(&d.join("missing.json")).unwrap().is_empty());
        let bad = d.join("bad.json");
        fs::write(&bad, "{ not json").unwrap();
        assert!(read_json_strict(&bad).is_err());
        fs::write(&bad, "{\"a.ps1\":\"x\"}").unwrap();
        assert_eq!(read_json_strict(&bad).unwrap().len(), 1);
    }
}
