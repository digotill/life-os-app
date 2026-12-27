//! What starts at sign-in, and every installed app that could. Windows starts everything. Life OS starts nothing here and
//! does not run first: a switch writes only what Windows' own Settings writes, so both show the same.
//! - On, for an app that never registered: one line in the user's Run key. A Store app without a start-up entry of its own,
//!   and an app whose line would be too long, get a shortcut in the user's Startup folder.
//! - Off: the mark Task Manager sets in `StartupApproved` (a Store app: its `State`). The line stays.
//! - Entries for everyone, parts of Windows, tasks and services are shown with the reason, and never written. The list holds all
//!   that Task Manager shows: also Windows Security and the helpers of the sound and the graphics card, on or off.
//!
//! Every write goes through `write()`: only the user's own places, and read back. `change()` keeps what was there before in
//! `%LOCALAPPDATA%\LifeOSDesktop\startup-undo.json`, before it writes. Windows itself is behind `Store`, so the tests use a made-up one.
//! A packaged app gives the programs it starts a private copy of the registry. There the page says so and changes nothing.
//! `LIFEOS_STARTUP_TEST=<name>` moves every read and write under `HKCU\Software\LifeOSTest\<name>`.

mod real;

use crate::apps::{icons, starts::{self, App, How}};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

/// A registry value, or a file in a Startup folder (kind 0).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Value {
    pub kind: u32,
    pub data: Vec<u8>,
}

const TEXT: u32 = 1;
const BINARY: u32 = 3;
const NUMBER: u32 = 4;

/// Windows, as this page needs it. A key that starts with "HK" is a registry key. Any other is a folder: its names are files.
pub trait Store {
    fn keys(&self, key: &str) -> Vec<String>;
    fn names(&self, key: &str) -> Vec<String>;
    fn get(&self, key: &str, name: &str) -> Option<Value>;
    /// None takes the value out.
    fn put(&self, key: &str, name: &str, value: Option<&Value>) -> bool;
    fn exists(&self, path: &str) -> bool;
    /// A shortcut's program, "" when it opens something else, its arguments, and the folder it starts in.
    fn link(&self, path: &str) -> Option<(String, String, String)>;
    /// A new shortcut to a Store app.
    fn app_link(&self, app: &str) -> Option<Vec<u8>>;
    /// What a program calls itself, and its maker: the name Task Manager shows for an entry.
    fn about(&self, program: &str) -> Option<(String, String)>;
    /// The words behind a name such as "@app.dll,-101".
    fn shown(&self, source: &str) -> Option<String>;
    /// Path and definition of each task that is not Windows' own.
    fn tasks(&self) -> Vec<(String, String)>;
}

#[derive(Serialize, Debug, Default, Clone, PartialEq)]
pub struct Row {
    id: String,
    /// The same before and after a switch, so the page keeps the row in its place: the app, or the entry itself.
    key: String,
    /// Its app in the list of PC > Apps, also when nobody here can switch it. "": it belongs to none.
    app: String,
    name: String,
    maker: String,
    /// "user", "folder" or "app": the user's own. "all", "all-folder", "task" or "service": needs admin. "none": not registered.
    place: &'static str,
    on: bool,
    /// Why there is no switch, or "".
    locked: &'static str,
    /// Its program is not on this computer any more.
    gone: bool,
    /// A part of Windows itself: without an icon of its own it has the mark of Windows.
    windows: bool,
    /// Its program, or the folder of its Store package. The page does not get it, and asks for the icon by `start:` and the id.
    #[serde(skip)]
    program: String,
}

/// The installed app's identifier in `tauri.conf.json`. A test build changes it.
pub const APP: &str = "app.lifeos.desktop";
const ADMIN: &str = "Needs admin";
const POLICY: &str = "Set by a policy";
/// A driver's helper or Windows' own guard among the user's entries: Task Manager shows it, Life OS changes nothing there.
const PART: &str = "Part of Windows";
const NOTHING: &str = "No window to open";
const GONE: &str = "That entry is gone";
/// Microsoft's limit for a line in the Run key.
pub const LONGEST: usize = 260;

pub struct Places {
    real: bool,
    run: [String; 3],
    approved: [String; 2],
    folders: [String; 2],
    apps: String,
    packages: String,
    services: String,
    undo: PathBuf,
}

impl Places {
    /// The real entries only for the installed app. Any other build works in a test key of its own.
    fn of(identifier: &str) -> Places {
        match std::env::var("LIFEOS_STARTUP_TEST") {
            Ok(name) => Places::test(&name),
            Err(_) if identifier == APP && !crate::apps::PRETEND.load(std::sync::atomic::Ordering::Relaxed) => Places::real(),
            Err(_) => Places::test("build"),
        }
    }

    fn real() -> Places {
        let current = r"Software\Microsoft\Windows\CurrentVersion";
        let classes = r"HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel";
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let folder = r"Microsoft\Windows\Start Menu\Programs\Startup";
        Places {
            real: true,
            run: [format!(r"HKCU\{current}\Run"), format!(r"HKLM\{current}\Run"), r"HKLM\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run".into()],
            approved: [format!(r"HKCU\{current}\Explorer\StartupApproved"), format!(r"HKLM\{current}\Explorer\StartupApproved")],
            folders: [format!(r"{}\{folder}", env("APPDATA")), format!(r"{}\{folder}", env("ProgramData"))],
            apps: format!(r"{classes}\SystemAppData"),
            packages: format!(r"{classes}\Repository\Packages"),
            services: r"HKLM\SYSTEM\CurrentControlSet\Services".into(),
            undo: PathBuf::from(env("LOCALAPPDATA")).join(r"LifeOSDesktop\startup-undo.json"),
        }
    }

    /// Every place under one test key. A bad name still points into the test key, never at the real entries.
    fn test(name: &str) -> Places {
        let name: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(32).collect();
        let name = if name.is_empty() { "unnamed".into() } else { name };
        let k = |sub: &str| format!(r"HKCU\Software\LifeOSTest\{name}\{sub}");
        let dir = std::env::temp_dir().join(format!("lifeos-startup-{name}"));
        let folder = |sub: &str| dir.join(sub).to_string_lossy().into_owned();
        Places {
            real: false,
            run: [k("Run"), k(r"Machine\Run"), k(r"Machine\Run32")],
            approved: [k("Approved"), k(r"Machine\Approved")],
            folders: [folder("user"), folder("all")],
            apps: k("Apps"),
            packages: k("Packages"),
            services: k(r"Machine\Services"),
            undo: dir.join("undo.json"),
        }
    }

    /// The only places a write may go: the user's own Run key, their marks, their Startup folder, and the state of a Store app.
    fn mine(&self, key: &str, name: &str) -> bool {
        let state = || key.strip_prefix(&self.apps).and_then(|k| k.strip_prefix('\\')).is_some_and(|k| name == "State" && k.split('\\').count() == 2 && k.split('\\').all(|p| !p.is_empty() && p != ".."));
        !name.is_empty() && (key == self.run[0] || key == format!(r"{}\Run", self.approved[0]) || key == format!(r"{}\StartupFolder", self.approved[0])
            || key == self.folders[0] && !name.contains(['\\', '/', ':']) || state())
    }
}

// ---- Reading ----

fn utf16(data: &[u8]) -> String {
    String::from_utf16_lossy(&data.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).take_while(|c| *c != 0).collect::<Vec<_>>())
}
fn words(s: &dyn Store, key: &str, name: &str) -> String { s.get(key, name).map(|v| utf16(&v.data)).unwrap_or_default() }
fn number(s: &dyn Store, key: &str, name: &str) -> Option<u32> { s.get(key, name).and_then(|v| Some(u32::from_le_bytes(v.data.get(..4)?.try_into().ok()?))) }

/// Windows' own mark: no value or an even first byte is on, an odd one is off.
fn approved(s: &dyn Store, key: &str, name: &str) -> bool { s.get(key, name).and_then(|v| v.data.first().copied()).is_none_or(|b| b & 1 == 0) }

/// %variables% filled in. One that Windows does not know stays as it is.
pub(crate) fn filled(text: &str) -> String {
    let (mut out, mut rest) = (String::new(), text);
    while let Some((before, after)) = rest.split_once('%') {
        out.push_str(before);
        match after.split_once('%').and_then(|(name, r)| Some((std::env::var(name).ok()?, r))) {
            Some((value, r)) => { out.push_str(&value); rest = r; }
            None => { out.push('%'); rest = after; }
        }
    }
    out + rest
}

/// The program of a command line, with %variables% filled in.
pub(crate) fn program(command: &str) -> String {
    let c = command.trim();
    filled(match c.strip_prefix('"') {
        Some(rest) => rest.split('"').next().unwrap_or(""),
        None => c.to_ascii_lowercase().find(".exe").map_or(c, |i| &c[..i + 4]),
    })
}

/// What stands after the program of a command line.
fn options(command: &str) -> &str {
    let c = command.trim();
    match c.strip_prefix('"') {
        Some(rest) => rest.split_once('"').map_or("", |(_, r)| r),
        None => c.to_ascii_lowercase().find(".exe").map_or("", |i| &c[i + 4..]),
    }.trim()
}

/// Sure that the program of this command line is gone: a full path, on a drive that is there, and nothing at any of the
/// places Windows would try. Without quotes Windows tries the line up to each space. In doubt it is not gone.
fn gone(s: &dyn Store, command: &str) -> bool {
    let c = filled(command.trim());
    let tries: Vec<&str> = match c.strip_prefix('"') {
        Some(rest) => vec![rest.split('"').next().unwrap_or("")],
        None => c.match_indices(' ').map(|(i, _)| &c[..i]).chain([c.as_str()]).collect(),
    };
    let full = c.trim_start_matches('"').as_bytes().get(..3).is_some_and(|b| b[0].is_ascii_alphabetic() && &b[1..] == br":\");
    full && s.exists(&c.trim_start_matches('"')[..3]) && !tries.iter().any(|t| s.exists(t) || s.exists(&format!("{t}.exe")))
}

/// Windows and drivers: their entries are left alone.
fn essential(program: &str, all_users: bool) -> bool {
    let (low, windows) = (program.to_lowercase(), std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()).to_lowercase());
    low.contains(r"\driverstore\") || low.contains(r"\windows defender") || all_users && low.starts_with(&format!(r"{}\", windows.trim_end_matches('\\')))
}

fn shown_name(value: &str) -> String {
    if value.starts_with("MicrosoftEdgeAutoLaunch") { return "Microsoft Edge".into(); }
    if value == "LifeOSDesktop" { return "Life OS".into(); }
    if value == "SecurityHealth" { return "Windows Security".into(); }
    value.trim_start_matches("electron.app.").to_string()
}

/// A program of Windows itself, not one that a driver put there.
fn of_windows(program: &str) -> bool {
    let (low, windows) = (program.to_lowercase(), std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()).to_lowercase());
    low.contains(r"\windows defender") || !low.contains(r"\driverstore\") && low.starts_with(&format!(r"{}\", windows.trim_end_matches('\\'))) || low.contains(r"\windowsapps\microsoft") && low.contains("windows.")
}

/// Windows parts and driver helpers among the packaged apps.
fn system_package(family: &str, task: &str) -> bool {
    const STARTS: [&str; 8] = ["Microsoft.Windows.", "MicrosoftWindows.", "Windows.", "AdvancedMicroDevices", "RealtekSemiconductor", "NVIDIACorp", "AppUp.Intel", "DolbyLaboratories"];
    STARTS.iter().any(|s| family.starts_with(s)) || task.eq_ignore_ascii_case("microsoftdefender")
}

/// A packaged app's name as Windows shows it, and its folder. None when the app is not installed for this user.
fn package(s: &dyn Store, packages: &str, family: &str) -> Option<(String, String)> {
    let (name, hash) = family.rsplit_once('_')?;
    let full = s.keys(packages).into_iter().find(|f| f.starts_with(&format!("{name}_")) && f.ends_with(&format!("_{hash}")))?;
    let stored = words(s, &format!(r"{packages}\{full}"), "DisplayName");
    let shown = match stored.strip_prefix("ms-resource:") {
        Some(r) if r.starts_with("//") => s.shown(&format!("@{{{full}?{stored}}}")),
        Some(r) => s.shown(&format!("@{{{full}?ms-resource://{name}/resources/{r}}}")),
        None if stored.starts_with('@') => s.shown(&stored),
        None => Some(stored),
    };
    Some((shown.filter(|n| !n.is_empty()).unwrap_or_else(|| name.rsplit('.').next().unwrap_or(name).to_string()), words(s, &format!(r"{packages}\{full}"), "PackageRootFolder")))
}

/// One entry of Windows, and what it starts.
#[derive(Default)]
struct Found {
    row: Row,
    program: String,
    options: String,
    family: String,
    /// A part of Windows. It has a switch only when the list has its app.
    part: bool,
}

fn entries(s: &dyn Store, p: &Places) -> Vec<Found> {
    let mut out = Vec::new();
    let row = |id: String, name: String, place: &'static str, on: bool, locked: &'static str, gone: bool| Row { key: id.clone(), id, app: String::new(), name, maker: String::new(), place, on, locked, gone, windows: false, program: String::new() };
    for (i, (kind, place, sub)) in [("run", "user", "Run"), ("all", "all", "Run"), ("all32", "all", "Run32")].into_iter().enumerate() {
        for value in s.names(&p.run[i]) {
            let command = words(s, &p.run[i], &value);
            let exe = program(&command);
            if value.is_empty() || value == "HubTestEntry" { continue; }
            let locked = if i > 0 { ADMIN } else if essential(&exe, false) { PART } else { "" };
            let on = approved(s, &format!(r"{}\{sub}", p.approved[(i > 0) as usize]), &value);
            out.push(Found { row: row(format!("{kind}:{value}"), shown_name(&value), place, on, locked, gone(s, &command)), program: exe, options: options(&command).into(), ..Default::default() });
        }
    }
    for (i, (kind, place)) in [("dir", "folder"), ("alldir", "all-folder")].into_iter().enumerate() {
        for file in s.names(&p.folders[i]) {
            if file.eq_ignore_ascii_case("desktop.ini") { continue; }
            let path = format!(r"{}\{file}", p.folders[i]);
            let (exe, options, _) = if file.to_lowercase().ends_with(".lnk") { s.link(&path).unwrap_or_default() } else { Default::default() };
            let on = approved(s, &format!(r"{}\StartupFolder", p.approved[i]), &file);
            let name = file.rsplit_once('.').map_or(file.as_str(), |(n, _)| n).to_string();
            out.push(Found { row: row(format!("{kind}:{file}"), name, place, on, if i > 0 { ADMIN } else { "" }, !exe.is_empty() && gone(s, &format!("\"{exe}\""))), program: exe, options, ..Default::default() });
        }
    }
    for family in s.keys(&p.apps) {
        for task in s.keys(&format!(r"{}\{family}", p.apps)) {
            let Some(state) = number(s, &format!(r"{}\{family}\{task}", p.apps), "State") else { continue };
            let Some((name, home)) = package(s, &p.packages, &family) else { continue };
            let row = Row { program: home, ..row(format!(r"app:{family}\{task}"), name, "app", state == 2 || state == 4, if state >= 3 { POLICY } else { "" }, false) };
            out.push(Found { row, part: system_package(&family, &task), family: family.clone(), ..Default::default() });
        }
    }
    // Only a package has its folder there already.
    for f in &mut out {
        if !f.program.is_empty() { f.row.program = f.program.clone(); }
        f.row.windows = of_windows(&f.row.program);
    }
    out
}

/// The services of other makers that start by themselves. Read only.
fn services(s: &dyn Store, p: &Places) -> Vec<Row> {
    s.keys(&p.services).into_iter().filter_map(|key| {
        let path = format!(r"{}\{key}", p.services);
        // 2 starts by itself; 0x10 and 0x20 are programs, not drivers; 0x40 is Windows' own kind for each user.
        if number(s, &path, "Start")? != 2 || number(s, &path, "Type").is_none_or(|t| t & 0x30 == 0 || t & 0x40 != 0) { return None; }
        let command = words(s, &path, "ImagePath");
        let exe = program(command.trim_start_matches(r"\??\"));
        // Windows' own begin with "\SystemRoot" or "system32", with no drive.
        if exe.as_bytes().get(1) != Some(&b':') || essential(&exe, true) { return None; }
        let name = words(s, &path, "DisplayName");
        let name = if name.starts_with('@') { s.shown(&name).unwrap_or_default() } else { name };
        Some(Row { id: format!("svc:{key}"), key: format!("svc:{key}"), app: String::new(), name: if name.is_empty() { key } else { name }, maker: String::new(), place: "service", on: true, locked: ADMIN, gone: gone(s, command.trim_start_matches(r"\??\")), windows: false, program: exe })
    }).collect()
}

/// What stands inside each <tag> of a task's definition: nothing in a <tag />. A tag can have an id.
fn inside<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    xml.split(&open).skip(1).filter(|r| r.starts_with(|c: char| c == '>' || c == '/' || c.is_whitespace())).filter_map(|r| r.split_once('>'))
        .map(|(head, r)| if head.ends_with('/') { "" } else { r.split(&close).next().unwrap_or("") }).collect()
}

/// A task that runs at sign-in or when the PC starts, and whether it is on. None for any other task.
fn at_sign_in(xml: &str) -> Option<bool> {
    let off = |text: &&str| text.contains("<Enabled>false</Enabled>");
    let triggers = inside(xml, "Triggers").concat();
    let mine = [inside(&triggers, "LogonTrigger"), inside(&triggers, "BootTrigger")].concat();
    (!mine.is_empty()).then(|| !mine.iter().all(off) && !inside(xml, "Settings").iter().any(off))
}

/// The tasks of other makers that run at sign-in. Read only.
fn tasks(s: &dyn Store) -> Vec<Row> {
    s.tasks().into_iter().filter_map(|(path, xml)| {
        let on = at_sign_in(&xml)?;
        let name = path.rsplit('\\').next().unwrap_or(&path);
        let name = name.split("-S-1-").next().unwrap_or(name).trim_end_matches(['-', ' ']); // the user's own number says nothing
        let command = inside(&xml, "Command").first().copied().unwrap_or("").replace("&quot;", "\"").replace("&amp;", "&");
        let exe = program(&if command.starts_with('"') { command.clone() } else { format!("\"{command}\"") });
        Some(Row { id: format!("task:{path}"), key: format!("task:{path}"), app: String::new(), name: name.to_string(), maker: String::new(), place: "task", on, locked: ADMIN, gone: gone(s, &if command.starts_with('"') { command } else { format!("\"{command}\"") }), windows: of_windows(&exe), program: exe })
    }).collect()
}

/// The app an entry belongs to: by its Store package, by the line that starts it, by the folder its program is in. The name comes
/// last, since two apps can share one: there an entry with no program is the app from the Store.
fn owner<'a>(f: &Found, apps: &'a [App]) -> Option<&'a App> {
    if !f.family.is_empty() { return apps.iter().find(|a| matches!(&a.how, How::Store(id) if id.split('!').next() == Some(f.family.as_str()))); }
    let (name, low) = (starts::letters(&f.row.name), f.program.to_lowercase());
    let named = |a: &&App| starts::names(a).contains(&name);
    let line = |a: &'a App| match &a.how { How::Line(l) => Some((program(l).to_lowercase(), options(l))), _ => None };
    // One program can start many apps: Steam starts its games. The app whose own options the entry has is the one.
    let same = |a: &'a App| line(a).filter(|(exe, o)| !low.is_empty() && *exe == low && f.options.strip_prefix(*o).is_some_and(|more| !more.contains("://"))).map(|(_, o)| o.len());
    // How long the path of the app's folder is, when the program is in it.
    let holds = |a: &'a App| {
        let home = if a.dir.is_empty() { line(a).filter(|(_, o)| o.is_empty()).and_then(|(exe, _)| Some(exe.rsplit_once('\\')?.0.to_string())).unwrap_or_default() } else { a.dir.to_lowercase() };
        (!home.is_empty() && low.starts_with(&format!(r"{home}\"))).then_some(home.len())
    };
    let best = |by: &dyn Fn(&'a App) -> Option<usize>| apps.iter().filter_map(|a| Some(((by(a)?, named(&a)), a))).max_by_key(|(n, _)| *n).map(|(_, a)| a);
    best(&same).or_else(|| best(&holds)).or_else(|| apps.iter().filter(named).min_by_key(|a| line(a).is_some() == low.is_empty()))
}

/// Every entry of Windows, then every installed app without one. What is on comes first, what has no switch last.
pub fn list(s: &dyn Store, p: &Places, apps: &[App]) -> Vec<Row> {
    let (found, owners): (Vec<Found>, Vec<Option<&App>>) = entries(s, p).into_iter().map(|mut f| {
        let o = owner(&f, apps);
        if o.is_none() {
            if f.part && f.row.locked.is_empty() { f.row.locked = PART; }
            // The registry's own word says little, such as "RtkAudUService".
            if !f.row.locked.is_empty() && !f.program.is_empty() && let Some((name, maker)) = s.about(&f.program) {
                if !name.is_empty() && f.row.name != "Windows Security" { f.row.name = name; }
                f.row.maker = maker;
            }
        }
        (f, o)
    }).unzip();
    // An app that starts already needs no second line. One that is only there for everyone and off may get a line of its own.
    let has = |a: &App| found.iter().zip(&owners).any(|(f, o)| o.is_some_and(|o| o.id == a.id) && (f.row.locked.is_empty() || f.row.on || f.row.locked == POLICY));
    let left: Vec<Row> = apps.iter().filter(|a| !a.hidden && !has(a)).map(|a| Row {
        id: format!("new:{}", a.id), key: format!("app {}", a.id), app: a.row.clone(), name: a.name.clone(), maker: a.maker.clone(), place: "none", on: false, locked: if matches!(a.how, How::Nothing) { NOTHING } else { "" }, gone: false, windows: false, program: String::new(),
    }).collect();
    let mut out: Vec<Row> = found.iter().zip(&owners).map(|(f, o)| {
        // Two entries of one app keep their own names, or nobody could tell them apart.
        let alone = o.is_some_and(|o| owners.iter().zip(&found).filter(|(x, y)| x.is_some_and(|x| x.id == o.id) && y.row.locked == f.row.locked).count() == 1);
        let one = o.filter(|_| alone);
        Row { key: one.filter(|_| f.row.locked.is_empty()).map_or_else(|| f.row.id.clone(), |o| format!("app {}", o.id)), app: o.map(|o| o.row.clone()).unwrap_or_default(), name: one.map_or_else(|| f.row.name.clone(), |o| o.name.clone()), maker: o.map_or_else(|| f.row.maker.clone(), |o| o.maker.clone()), ..f.row.clone() }
    }).chain(left).chain(services(s, p)).chain(tasks(s)).collect();
    out.sort_by_key(|r| (!r.locked.is_empty(), !r.on, r.name.to_lowercase()));
    out
}

// ---- Writing ----

/// One value: what was there before, and what is there now.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Step {
    key: String,
    name: String,
    before: Option<Value>,
    after: Option<Value>,
}

/// One press on the page.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Change {
    at: u64,
    id: String,
    steps: Vec<Step>,
}

/// The one place that writes. Only the user's own places, and then it looks whether Windows has it.
fn write(s: &dyn Store, p: &Places, key: &str, name: &str, value: Option<&Value>) -> Result<(), String> {
    if !p.mine(key, name) { return Err("Life OS does not write there".into()); }
    if s.put(key, name, value) && s.get(key, name).as_ref() == value { Ok(()) } else { Err("Windows would not save the switch".into()) }
}

fn changes(p: &Places) -> Vec<Change> { std::fs::read_to_string(&p.undo).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }

fn keep(p: &Places, all: &[Change]) -> Result<(), String> {
    let last = &all[all.len().saturating_sub(40)..];
    crate::notes::write_atomic(&p.undo, &serde_json::to_string(last).map_err(|e| e.to_string())?)
}

/// All steps or none. What was there is on the disk before anything is written.
fn change(s: &dyn Store, p: &Places, id: &str, steps: Vec<(String, String, Option<Value>)>) -> Result<(), String> {
    let steps: Vec<Step> = steps.into_iter().map(|(key, name, after)| Step { before: s.get(&key, &name), key, name, after }).filter(|x| x.before != x.after).collect();
    if steps.is_empty() { return Ok(()); }
    let mut all = changes(p);
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    all.push(Change { at, id: id.into(), steps: steps.clone() });
    keep(p, &all)?;
    for (i, x) in steps.iter().enumerate() {
        if let Err(e) = write(s, p, &x.key, &x.name, x.after.as_ref()) {
            for back in steps[..=i].iter().rev() { let _ = write(s, p, &back.key, &back.name, back.before.as_ref()); }
            all.pop();
            let _ = keep(p, &all);
            return Err(e);
        }
    }
    Ok(())
}

/// Takes the last change back, only when it is the one of this entry and nobody changed it since.
pub fn undo(s: &dyn Store, p: &Places, id: &str) -> Result<(), String> {
    let mut all = changes(p);
    let last = all.pop().filter(|c| c.id == id).ok_or("There is nothing to take back")?;
    if last.steps.iter().any(|x| s.get(&x.key, &x.name) != x.after) { return Err("Windows changed it since, so it stays as it is".into()); }
    for (i, x) in last.steps.iter().enumerate().rev() {
        if let Err(e) = write(s, p, &x.key, &x.name, x.before.as_ref()) {
            for back in &last.steps[i..] { let _ = write(s, p, &back.key, &back.name, back.after.as_ref()); }
            return Err(e);
        }
    }
    keep(p, &all)
}

/// What Windows writes: 2 and zeros for on, 3 and the time of the switch for off.
fn mark(on: bool) -> Value {
    let mut data = vec![0u8; 12];
    data[0] = if on { 2 } else { 3 };
    if !on {
        let since_1601 = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() + 11_644_473_600;
        data[4..].copy_from_slice(&(since_1601 * 10_000_000).to_le_bytes());
    }
    Value { kind: BINARY, data }
}

fn text_value(text: &str) -> Value { Value { kind: TEXT, data: text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect() } }

/// Registers an app that never did. An old mark that says off would keep it off, so that one changes too.
fn register(s: &dyn Store, p: &Places, app: &App) -> Result<(), String> {
    let clean: String = app.name.chars().filter(|c| !c.is_control() && !r#"\/:*?"<>|%"#.contains(*c)).take(80).collect();
    let clean = if app.id == LIFE_OS { "LifeOSDesktop" } else { clean.trim().trim_end_matches('.') };
    if clean.is_empty() { return Err("Windows cannot keep an entry with that name".into()); }
    let file = |data: Option<Vec<u8>>, end: &str| data.map(|data| (&p.folders[0], "StartupFolder", end.to_string(), Value { kind: 0, data })).ok_or_else(|| "Life OS could not make its shortcut".to_string());
    let (key, sub, end, value) = match &app.how {
        How::Line(line) => (&p.run[0], "Run", String::new(), text_value(line)),
        How::Copy(link) => { let (dir, name) = link.rsplit_once('\\').unwrap_or_default(); file(s.get(dir, name).map(|v| v.data), ".lnk")? }
        How::Store(id) => file(s.app_link(id), ".lnk")?,
        How::Address(url) => file(Some(format!("[InternetShortcut]\r\nURL={url}\r\n").into_bytes()), ".url")?,
        How::Nothing => return Err(format!("{NOTHING}, so Windows cannot start it")),
    };
    // An entry of the same name may be another program's: it is never written over. A file can be there that Life OS cannot read.
    let name = (1..10).map(|n| if n == 1 { format!("{clean}{end}") } else { format!("{clean} {n}{end}") }).find(|n| s.get(key, n).is_none() && (sub == "Run" || !s.exists(&format!(r"{key}\{n}")))).ok_or("There are too many entries with that name")?;
    let approved_key = format!(r"{}\{sub}", p.approved[0]);
    let mut steps = vec![(key.clone(), name.clone(), Some(value))];
    if !approved(s, &approved_key, &name) { steps.push((approved_key, name, Some(mark(true)))); }
    change(s, p, &format!("new:{}", app.id), steps)
}

/// Switches the entry with this id, which has to be one the list holds right now.
pub fn set(s: &dyn Store, p: &Places, apps: &[App], id: &str, on: bool) -> Result<(), String> {
    let row = list(s, p, apps).into_iter().find(|r| r.id == id).ok_or(GONE)?;
    if !row.locked.is_empty() { return Err(row.locked.into()); }
    let (kind, value) = id.split_once(':').ok_or(GONE)?;
    match kind {
        "new" if on => register(s, p, apps.iter().find(|a| a.id == value).ok_or(GONE)?),
        "new" => Ok(()),
        "app" => change(s, p, id, vec![(format!(r"{}\{value}", p.apps), "State".into(), Some(Value { kind: NUMBER, data: (if on { 2u32 } else { 1 }).to_le_bytes().to_vec() }))]),
        "run" | "dir" => change(s, p, id, vec![(format!(r"{}\{}", p.approved[0], if kind == "dir" { "StartupFolder" } else { "Run" }), value.into(), Some(mark(on)))]),
        _ => Err(ADMIN.into()),
    }
}

/// Takes out an entry of the user whose program is gone, and its mark.
pub fn take_out(s: &dyn Store, p: &Places, apps: &[App], id: &str) -> Result<(), String> {
    let row = list(s, p, apps).into_iter().find(|r| r.id == id).ok_or(GONE)?;
    if !row.locked.is_empty() { return Err(row.locked.into()); }
    if !row.gone { return Err("Its program is there, so the entry stays".into()); }
    let (key, sub, value) = match id.split_once(':') { Some(("run", v)) => (&p.run[0], "Run", v), Some(("dir", v)) => (&p.folders[0], "StartupFolder", v), _ => return Err(GONE.into()) };
    change(s, p, id, vec![(key.clone(), value.into(), None), (format!(r"{}\{sub}", p.approved[0]), value.into(), None)])
}

// ---- Commands ----

const LIFE_OS: &str = "life-os";

/// One at a time. It holds the apps as the page last read them: that takes a second, a switch should not.
static APPS: Mutex<Vec<App>> = Mutex::new(Vec::new());

/// Life OS writes no uninstall entry, so it is not in the app list. The same line as Settings > Startup writes.
fn myself() -> Option<App> {
    let exe = std::env::current_exe().ok()?;
    Some(App { id: LIFE_OS.into(), row: LIFE_OS.into(), name: "Life OS".into(), maker: String::new(), dir: String::new(), hidden: false, how: How::Line(format!("\"{}\" --background", exe.display())) })
}

/// Its shortcut in the Start menu makes it one of the installed apps too, and there with another line. It is one app, in the row of
/// that one.
fn with_me(mut apps: Vec<App>, me: Option<App>) -> Vec<App> {
    if let Some(mut me) = me {
        apps.retain(|a| { let same = starts::letters(&a.name) == starts::letters(&me.name); if same { me.row = a.row.clone(); } !same });
        apps.push(me);
    }
    apps
}

const COPY: &str = "Another app started Life OS, so it cannot see what starts with Windows. Quit Life OS from the icon near the clock and start it from Explorer, or sign in again.";

/// A test key may be in the copy: nobody else reads it.
fn sees_windows(real_entries: bool, in_a_package: bool) -> Result<(), String> {
    if real_entries && in_a_package { Err(COPY.into()) } else { Ok(()) }
}

fn run(app: &tauri::AppHandle, again: bool, act: impl FnOnce(&dyn Store, &Places, &[App]) -> Result<(), String> + Send) -> Result<Vec<Row>, String> {
    let p = Places::of(&app.config().identifier);
    sees_windows(p.real, real::in_a_package())?;
    let mut kept = APPS.lock().unwrap_or_else(|e| e.into_inner());
    let apps: &mut Vec<App> = &mut kept;
    let installed = if again || apps.is_empty() { Some(starts::installed()) } else { None };
    real::on_a_shell_thread(|| {
        let s = &real::Windows;
        if let Some(all) = installed { *apps = with_me(starts::apps(s, all), p.real.then(myself).flatten()); }
        act(s, &p, apps)?;
        let all = list(s, &p, apps);
        // One in the row of an app shows that app's icon.
        for r in all.iter().filter(|r| r.place != "none") { let _ = icons::want(format!("start:{}", r.id), icons::Wanted { app: Some(r.app.clone()).filter(|a| !a.is_empty()), from: Some(r.program.clone()).filter(|p| !p.is_empty()).into_iter().collect() }); }
        Ok(all)
    })
}

#[tauri::command(async)]
pub fn startup_list(app: tauri::AppHandle) -> Result<Vec<Row>, String> { run(&app, true, |_, _, _| Ok(())) }

#[tauri::command(async)]
pub fn startup_set(app: tauri::AppHandle, id: String, on: bool) -> Result<Vec<Row>, String> { run(&app, false, |s, p, apps| set(s, p, apps, &id, on)) }

#[tauri::command(async)]
pub fn startup_take_out(app: tauri::AppHandle, id: String) -> Result<Vec<Row>, String> { run(&app, false, |s, p, apps| take_out(s, p, apps, &id)) }

#[tauri::command(async)]
pub fn startup_undo(app: tauri::AppHandle, id: String) -> Result<Vec<Row>, String> { run(&app, false, |s, p, _| undo(s, p, &id)) }

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;

    /// A made-up Windows: keys with values, files that are there, shortcuts. No test touches a registry.
    #[derive(Default)]
    struct Made {
        values: RefCell<BTreeMap<(String, String), Value>>,
        files: Vec<&'static str>,
        links: BTreeMap<String, (String, String, String)>,
        tasks: Vec<(&'static str, &'static str)>,
        /// From this write on Windows says no.
        full: Cell<Option<usize>>,
        /// Windows says yes and keeps nothing.
        deaf: Cell<bool>,
        writes: RefCell<Vec<(String, String)>>,
    }

    impl Store for Made {
        fn keys(&self, key: &str) -> Vec<String> {
            let mut all: Vec<String> = self.values.borrow().keys().filter_map(|(k, _)| k.strip_prefix(key)?.strip_prefix('\\')?.split('\\').next().map(String::from)).collect();
            all.dedup();
            all
        }
        fn names(&self, key: &str) -> Vec<String> { self.values.borrow().keys().filter(|(k, _)| k == key).map(|(_, n)| n.clone()).collect() }
        fn get(&self, key: &str, name: &str) -> Option<Value> { self.values.borrow().get(&(key.into(), name.into())).cloned() }
        fn put(&self, key: &str, name: &str, value: Option<&Value>) -> bool {
            self.writes.borrow_mut().push((key.into(), name.into()));
            if self.full.get().is_some_and(|n| self.writes.borrow().len() == n) { return false; }
            if self.deaf.get() { return true; }
            let at = (key.to_string(), name.to_string());
            match value { Some(v) => { self.values.borrow_mut().insert(at, v.clone()); } None => { self.values.borrow_mut().remove(&at); } }
            true
        }
        fn exists(&self, path: &str) -> bool { path == r"C:\" || self.files.contains(&path) }
        fn link(&self, path: &str) -> Option<(String, String, String)> { self.links.get(path).cloned() }
        fn app_link(&self, app: &str) -> Option<Vec<u8>> { Some(format!("link to {app}").into_bytes()) }
        fn about(&self, program: &str) -> Option<(String, String)> { program.ends_with("audio.exe").then(|| ("Sample Audio Service".into(), "Sample Sound".into())) }
        fn shown(&self, _: &str) -> Option<String> { Some("From a file".into()) }
        fn tasks(&self) -> Vec<(String, String)> { self.tasks.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }
    }

    impl Made {
        fn text(self, key: &str, name: &str, text: &str) -> Made { self.values.borrow_mut().insert((key.into(), name.into()), text_value(text)); self }
        fn num(self, key: &str, name: &str, n: u32) -> Made { self.values.borrow_mut().insert((key.into(), name.into()), Value { kind: NUMBER, data: n.to_le_bytes().to_vec() }); self }
        fn seen(&self, p: &Places, apps: &[App]) -> Vec<String> {
            list(self, p, apps).iter().map(|r| format!("{}|{}|{}{}{}", r.id, r.name, if r.on { "on" } else { "off" }, if r.gone { " gone" } else { "" }, if r.locked.is_empty() { String::new() } else { format!(" ({})", r.locked) })).collect()
        }
    }

    /// Places of its own for each test: only the undo file is on the disk.
    fn places(name: &str) -> Places {
        let p = Places::test(&format!("cargo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_file(&p.undo);
        std::fs::create_dir_all(p.undo.parent().unwrap()).unwrap();
        p
    }
    fn done(p: &Places) { std::fs::remove_dir_all(p.undo.parent().unwrap()).unwrap(); }
    fn app(id: &str, name: &str, maker: &str, dir: &str, how: How) -> App { App { id: id.into(), row: id.into(), name: name.into(), maker: maker.into(), dir: dir.into(), hidden: false, how } }

    #[test]
    fn a_private_copy_of_the_registry_is_not_shown_as_windows() {
        assert!(sees_windows(true, true).is_err());
        assert!(sees_windows(true, false).is_ok() && sees_windows(false, true).is_ok());
    }

    #[test]
    fn every_app_is_listed_once_and_on_comes_first() {
        let p = places("list");
        let s = Made { files: vec![r"C:\Notes\notes.exe", r"C:\Sync\sync.exe", r"C:\Chat\Update.exe"], ..Default::default() }
            .text(&p.run[0], "Notes", r#""C:\Notes\notes.exe" --quiet"#).text(&p.run[0], "com.chat", r"C:\Chat\Update.exe --start chat")
            .text(&p.run[0], "Cursor", r#""C:\Old Cursor\cursor.exe" /s"#).text(&p.run[0], "HubTestEntry", "notepad.exe")
            .text(&p.run[1], "Sync", r"C:\Sync\sync.exe").text(&p.run[1], "SecurityHealth", r"C:\Windows\system32\SecurityHealthSystray.exe")
            .text(&p.run[2], "Audio", r#""C:\Windows\System32\DriverStore\FileRepository\a\audio.exe""#)
            .text(&format!(r"{}\Vendor.Editor_1.0_x64__abc", p.packages), "DisplayName", "Editor").num(&format!(r"{}\Vendor.Editor_abc\Start", p.apps), "State", 1)
            .num(&format!(r"{}\Microsoft.Windows.Thing_x\Start", p.apps), "State", 2) // its app is not there
            .text(&p.run[0], "Tablet", r"C:\Windows\System32\DriverStore\FileRepository\t\tablet.exe")
            .text(&format!(r"{}\Sample.Guard_1.0_x64__abc", p.packages), "DisplayName", "Microsoft Defender").num(&format!(r"{}\Sample.Guard_abc\MicrosoftDefender", p.apps), "State", 0);
        s.values.borrow_mut().insert((format!(r"{}\Run32", p.approved[1]), "Audio".into()), mark(false)); // off in Task Manager
        let apps = [
            app("a", "Notes", "Example", "", How::Nothing), app("b", "Chat", "", r"C:\Chat", How::Nothing), app("c", "Sync", "", "", How::Line("x".into())), app("d", "Editor", "Vendor", "", How::Store("Vendor.Editor_abc!App".into())),
            app("e", "Paint", "", "", How::Line(r#""C:\Paint\paint.exe""#.into())), app("f", "Tool", "", "", How::Nothing),
        ];
        assert_eq!(s.seen(&p, &apps), [
            "run:com.chat|Chat|on", "run:Cursor|Cursor|on gone", "run:Notes|Notes|on", r"app:Vendor.Editor_abc\Start|Editor|off", "new:e|Paint|off", "all:Sync|Sync|on (Needs admin)", "run:Tablet|Tablet|on gone (Part of Windows)", "all:SecurityHealth|Windows Security|on gone (Needs admin)",
            r"app:Sample.Guard_abc\MicrosoftDefender|Microsoft Defender|off (Part of Windows)", "all32:Audio|Sample Audio Service|off gone (Needs admin)", "new:f|Tool|off (No window to open)",
        ]);
        // The page puts each on the row of its app, also one for everyone. What belongs to none stands apart.
        let of = |id: &str| list(&s, &p, &apps).into_iter().find(|r| r.id == id).unwrap().app;
        assert_eq!([of("run:Notes"), of("all:Sync"), of("new:e"), of("run:Cursor"), of("all:SecurityHealth")], ["a", "c", "e", "", ""]);
        // Its icon comes from its program, and only a part of Windows itself has the mark of Windows.
        let of = |id: &str| { let r = list(&s, &p, &apps).into_iter().find(|r| r.id == id).unwrap(); (r.program, r.windows) };
        assert_eq!(of("run:Notes"), (r"C:\Notes\notes.exe".into(), false));
        assert_eq!(of("all:SecurityHealth"), (r"C:\Windows\system32\SecurityHealthSystray.exe".into(), true));
        assert!(!of("run:Tablet").1, "a driver of another maker in the folder of Windows");
        assert!(!serde_json::to_string(&list(&s, &p, &apps)).unwrap().contains("notes.exe"), "no path goes to the page");
        for id in ["run:Tablet", r"app:Sample.Guard_abc\MicrosoftDefender", "all:SecurityHealth"] { assert!(set(&s, &p, &apps, id, true).is_err() && take_out(&s, &p, &apps, id).is_err(), "{id} is read only"); }
        assert!(s.writes.borrow().is_empty());
        done(&p);
    }

    #[test]
    fn a_switch_writes_windows_own_mark_and_the_line_stays() {
        let p = places("mark");
        let s = Made::default().text(&p.run[0], "Notes", "notes.exe").text(&p.folders[0], "Backup.cmd", "rem").text(&format!(r"{}\Vendor.Editor_1.0_x64__abc", p.packages), "DisplayName", "Editor").num(&format!(r"{}\Vendor.Editor_abc\Start", p.apps), "State", 1);
        let marks = [format!(r"{}\Run", p.approved[0]), format!(r"{}\StartupFolder", p.approved[0])];
        for id in ["run:Notes", "dir:Backup.cmd"] { set(&s, &p, &[], id, false).unwrap(); }
        set(&s, &p, &[], r"app:Vendor.Editor_abc\Start", true).unwrap();
        for (key, name) in [(&marks[0], "Notes"), (&marks[1], "Backup.cmd")] {
            let m = s.get(key, name).unwrap();
            assert_eq!((m.kind, m.data.len(), m.data[0]), (BINARY, 12, 3));
            assert!(m.data[4..].iter().any(|b| *b != 0), "no time");
        }
        assert_eq!(number(&s, &format!(r"{}\Vendor.Editor_abc\Start", p.apps), "State"), Some(2));
        assert_eq!(words(&s, &p.run[0], "Notes"), "notes.exe");
        assert_eq!(s.seen(&p, &[]), [r"app:Vendor.Editor_abc\Start|Editor|on", "dir:Backup.cmd|Backup|off", "run:Notes|Notes|off"]);
        set(&s, &p, &[], "run:Notes", true).unwrap();
        assert_eq!(s.get(&marks[0], "Notes").unwrap().data, [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        done(&p);
    }

    #[test]
    fn an_app_that_never_registered_gets_a_line_or_a_shortcut() {
        let p = places("new");
        let menu = r"C:\Menu\Long.lnk";
        let s = Made { files: vec![r"C:\Paint\paint.exe"], ..Default::default() }.text(&p.run[0], "Two", "other.exe").text(r"C:\Menu", "Long.lnk", "the link");
        s.values.borrow_mut().insert((format!(r"{}\Run", p.approved[0]), "Paint".into()), mark(false)); // from an old install
        let apps = [
            app("a", "Paint", "", "", How::Line(r#""C:\Paint\paint.exe""#.into())), app("b", "Long", "", "", How::Copy(menu.into())), app("c", "Pictures: A/B", "", "", How::Store("V.P_x!App".into())),
            app("d", "Kart", "", "", How::Address("steam://rungameid/7".into())), app("e", "Tool", "", "", How::Nothing), app(LIFE_OS, "Life OS", "", "", How::Line("life".into())),
        ];
        let key = |id: &str| list(&s, &p, &apps).into_iter().find(|r| r.id == id).unwrap().key;
        let was = key("new:a");
        for id in ["new:a", "new:b", "new:c", "new:d", "new:life-os"] { set(&s, &p, &apps, id, true).unwrap(); }
        assert_eq!(key("run:Paint"), was); // the row stays in its place on the page
        assert_eq!(words(&s, &p.run[0], "Paint"), r#""C:\Paint\paint.exe""#);
        assert_eq!(s.get(&p.run[0], "Paint").unwrap().kind, TEXT);
        assert_eq!(s.names(&p.folders[0]), ["Kart.url", "Long.lnk", "Pictures AB.lnk"]);
        assert_eq!(s.get(&p.folders[0], "Kart.url").unwrap().data, b"[InternetShortcut]\r\nURL=steam://rungameid/7\r\n");
        assert_eq!(s.get(&p.folders[0], "Pictures AB.lnk").unwrap().data, b"link to V.P_x!App");
        assert!(s.get(&p.run[0], "LifeOSDesktop").is_some());
        // Each is on now, and is not offered a second time.
        let seen = s.seen(&p, &apps);
        for line in ["run:Paint|Paint|on", "dir:Long.lnk|Long|on", "dir:Pictures AB.lnk|Pictures: A/B|on", "dir:Kart.url|Kart|on", "run:LifeOSDesktop|Life OS|on"] { assert!(seen.iter().any(|x| x == line), "{line} in {seen:?}"); }
        assert_eq!(seen.iter().filter(|x| x.starts_with("new:")).count(), 1);
        assert_eq!(set(&s, &p, &apps, "new:e", true), Err(NOTHING.into()));
        done(&p);
    }

    #[test]
    fn life_os_is_one_row_also_with_a_shortcut_of_its_own() {
        let p = places("me");
        let me = || Some(app(LIFE_OS, "Life OS", "", "", How::Line("life --background".into())));
        let apps = with_me(vec![app("l:1", "Life OS", "", "", How::Line("life".into())), app("a", "Paint", "", "", How::Nothing)], me());
        let s = Made::default().text(&p.run[0], "LifeOSDesktop", "life --background");
        assert_eq!(s.seen(&p, &apps), ["run:LifeOSDesktop|Life OS|on", "new:a|Paint|off (No window to open)"]);
        assert_eq!(list(&s, &p, &apps)[0].app, "l:1"); // the row it has in the list of apps
        assert_eq!(with_me(vec![app("l:1", "Life OS", "", "", How::Nothing)], None).len(), 1);
        done(&p);
    }

    #[test]
    fn an_entry_goes_to_the_app_it_starts_and_not_to_a_namesake() {
        let p = places("namesake");
        let steam = r#""C:\Steam\steam.exe""#;
        let mut link = Made::default();
        link.links.insert(format!(r"{}\Album.lnk", p.folders[0]), (r"C:\Album\album.exe".into(), String::new(), String::new()));
        let s = link.text(&p.run[0], "Steam", &format!("{steam} -silent")).text(&p.run[0], "Kart 2", &format!("{steam} steam://rungameid/7")).text(&p.run[0], "Photos", r"C:\Pix\pix.exe --tray")
            .text(&p.folders[0], "Photos.lnk", "from the Store").text(&p.folders[0], "Album.lnk", "x").text(&p.run[0], "Helper", r"C:\Suite\Mail\helper.exe");
        let line = |l: &str| How::Line(l.into());
        let apps = [
            app("kart", "Kart", "", r"C:\Steam\steamapps\common\Kart", line(&format!("{steam} steam://rungameid/7"))), app("steam", "Steam", "Valve", r"C:\Steam", line(steam)),
            app("store", "Photos", "", "", How::Store("V.P_x!App".into())), app("pix", "Photos", "", "", line(r#""C:\Pix\pix.exe""#)), app("album", "My Album", "", r"C:\Album", line("x.exe")),
            app("suite", "Suite", "", r"C:\Suite", How::Nothing), app("mail", "Mail", "", "", line(r"C:\Suite\Mail\mail.exe")),
        ];
        let of = |id: &str| list(&s, &p, &apps).into_iter().find(|r| r.id == id).unwrap().key;
        for (id, key) in [("run:Steam", "app steam"), ("run:Kart 2", "app kart"), ("run:Photos", "app pix"), ("dir:Photos.lnk", "app store"), ("dir:Album.lnk", "app album"), ("run:Helper", "app mail")] { assert_eq!(of(id), key, "{id}"); }
        assert_eq!(s.seen(&p, &apps).iter().filter(|x| x.starts_with("new:")).collect::<Vec<_>>(), ["new:suite|Suite|off (No window to open)"]);
        done(&p);
    }

    #[test]
    fn a_part_of_windows_has_a_switch_only_when_it_is_an_app_of_the_list() {
        let p = places("quiet");
        let family = |s: Made, f: &str, n: &str| s.text(&format!(r"{}\{f}_1.0_x64__x", p.packages), "DisplayName", n).num(&format!(r"{}\{f}_x\Start", p.apps), "State", 1);
        let s = family(family(Made::default(), "Microsoft.Windows.Photos", "Photos"), "Microsoft.Windows.Thing", "Thing").text(&p.run[0], "Chat", "chat.exe");
        let hidden = |id: &str, name: &str| App { hidden: true, ..app(id, name, "", "", How::Line(format!("{name}.exe"))) };
        let apps = [app("p", "Photos", "", "", How::Store("Microsoft.Windows.Photos_x!App".into())), hidden("c", "Chat"), hidden("o", "Old")];
        assert_eq!(s.seen(&p, &apps), ["run:Chat|Chat|on", r"app:Microsoft.Windows.Photos_x\Start|Photos|off", r"app:Microsoft.Windows.Thing_x\Start|Thing|off (Part of Windows)"]); // no second row for Photos
        done(&p);
    }

    #[test]
    fn a_name_that_is_taken_is_never_written_over() {
        let p = places("taken");
        let s = Made::default().text(&p.run[0], "Two", "other.exe");
        let two = app("m64:two", "Two", "", "", How::Line("two.exe".into()));
        register(&s, &p, &two).unwrap();
        assert_eq!((words(&s, &p.run[0], "Two"), words(&s, &p.run[0], "Two 2")), ("other.exe".into(), "two.exe".into()));
        // A file that is there but cannot be read, too big or not allowed, is taken as well.
        let there: &'static str = format!(r"{}\Kart.url", p.folders[0]).leak();
        let s = Made { files: vec![there], ..Default::default() };
        register(&s, &p, &app("d", "Kart", "", "", How::Address("steam://rungameid/7".into()))).unwrap();
        assert_eq!(s.names(&p.folders[0]), ["Kart 2.url"]);
        done(&p);
    }

    #[test]
    fn undo_puts_back_what_was_there_and_never_over_a_newer_change() {
        let p = places("undo");
        let s = Made::default().text(&p.run[0], "Notes", "notes.exe").text(&p.run[0], "Old", r#""C:\Old\old.exe""#);
        let approved_key = format!(r"{}\Run", p.approved[0]);
        s.values.borrow_mut().insert((approved_key.clone(), "Old".into()), mark(false));
        let apps = [app("a", "Paint", "", "", How::Line("paint.exe".into()))];
        let before = s.values.borrow().clone();
        // Off had no mark at all, a new line had nothing, "Take out" had a line and a mark.
        for id in ["run:Notes", "new:a", "run:Old"] {
            match id { "run:Old" => take_out(&s, &p, &apps, id), _ => set(&s, &p, &apps, id, id == "new:a") }.unwrap();
            assert_ne!(*s.values.borrow(), before);
            assert!(undo(&s, &p, "run:Other").is_err());
            undo(&s, &p, id).unwrap();
            assert_eq!(*s.values.borrow(), before, "{id}");
        }
        assert!(undo(&s, &p, "run:Old").is_err());
        set(&s, &p, &apps, "run:Notes", false).unwrap();
        s.values.borrow_mut().insert((approved_key.clone(), "Notes".into()), mark(true)); // Task Manager
        assert!(undo(&s, &p, "run:Notes").is_err());
        assert_eq!(s.get(&approved_key, "Notes"), Some(mark(true)));
        done(&p);
    }

    #[test]
    fn a_write_windows_refuses_or_loses_leaves_nothing_behind() {
        let p = places("refused");
        let s = Made::default().text(&p.run[0], "Old", r#""C:\Old\old.exe""#);
        s.values.borrow_mut().insert((format!(r"{}\Run", p.approved[0]), "Old".into()), mark(false));
        let before = s.values.borrow().clone();
        s.full.set(Some(2)); // the line goes, its mark does not
        assert!(take_out(&s, &p, &[], "run:Old").is_err());
        assert_eq!(*s.values.borrow(), before);
        s.full.set(None);
        // The same when it is "Undo" that Windows stops halfway.
        take_out(&s, &p, &[], "run:Old").unwrap();
        let out = s.values.borrow().clone();
        s.full.set(Some(s.writes.borrow().len() + 2));
        assert!(undo(&s, &p, "run:Old").is_err());
        s.full.set(None);
        assert_eq!(*s.values.borrow(), out);
        undo(&s, &p, "run:Old").unwrap();
        s.deaf.set(true);
        assert!(set(&s, &p, &[], "run:Old", true).is_err());
        s.deaf.set(false);
        assert_eq!((s.values.borrow().clone() == before, changes(&p).len()), (true, 0));
        // The same for a change that is taken back: it stays whole, and can be taken back later.
        take_out(&s, &p, &[], "run:Old").unwrap();
        let out = s.values.borrow().clone();
        s.full.set(Some(s.writes.borrow().len() + 2));
        assert!(undo(&s, &p, "run:Old").is_err());
        assert_eq!(*s.values.borrow(), out);
        s.full.set(None);
        undo(&s, &p, "run:Old").unwrap();
        assert_eq!(*s.values.borrow(), before);
        done(&p);
    }

    #[test]
    fn only_the_users_own_places_are_written() {
        let p = places("mine");
        let s = Made::default().text(&p.run[1], "Shared", r#""C:\Gone\x.exe""#).text(&p.folders[1], "Shared.cmd", "rem").num(&format!(r"{}\V.App_abc\Start", p.apps), "State", 4).text(&format!(r"{}\V.App_1_x64__abc", p.packages), "DisplayName", "Managed")
            .text(&p.run[0], "Here", r#""C:\Here\here.exe""#).num(&format!(r"{}\Svc", p.services), "Start", 2).num(&format!(r"{}\Svc", p.services), "Type", 16).text(&format!(r"{}\Svc", p.services), "ImagePath", r"C:\Svc\svc.exe");
        let s = Made { files: vec![r"C:\Here\here.exe"], tasks: vec![(r"\Update", "<Triggers><LogonTrigger></LogonTrigger></Triggers>")], ..s };
        for id in ["all:Shared", "alldir:Shared.cmd", r"app:V.App_abc\Start", "svc:Svc", r"task:\Update"] {
            assert!(list(&s, &p, &[]).iter().any(|r| r.id == id), "{id}");
            for on in [true, false] { assert!(set(&s, &p, &[], id, on).is_err(), "{id}"); }
            assert!(take_out(&s, &p, &[], id).is_err(), "{id}");
        }
        assert!(take_out(&s, &p, &[], "run:Here").is_err()); // its program is there
        for bad in ["run:HubTestEntry", "run:Nope", r"app:..\..\Run", "Here", "new:none", ""] { assert!(set(&s, &p, &[], bad, true).is_err() && take_out(&s, &p, &[], bad).is_err(), "{bad}"); }
        let real = Places::real();
        for (key, name) in [
            (real.run[1].clone(), "X"), (real.run[0].clone(), ""), (format!(r"{}\Run", real.approved[1]), "X"), (real.folders[1].clone(), "X.lnk"), (real.folders[0].clone(), r"..\X.lnk"), (real.services.clone(), "X"),
            (real.apps.clone(), "State"), (format!(r"{}\F\T", real.apps), "Other"), (format!(r"{}\F\..", real.apps), "State"), (format!(r"{}\F\T\More", real.apps), "State"), (r"HKCU\Software".into(), "X"),
        ] { assert!(write(&s, &real, &key, name, Some(&mark(true))).is_err(), "{key} {name}"); }
        assert!(s.writes.borrow().is_empty());
        done(&p);
    }

    #[test]
    fn gone_is_said_only_when_it_is_sure() {
        let s = Made { files: vec![r"C:\Program Files\App\app.exe", r"C:\Run Me\go.bat"], ..Default::default() };
        for c in [r#""C:\Gone\x.exe" -a"#, r"C:\Gone\x.exe -a", r"C:\Gone dir\x.exe"] { assert!(gone(&s, c), "{c}"); }
        // There, no full path, a drive that is not plugged in, a share, a variable nobody knows, a tool with something to run.
        for c in [r#""C:\Program Files\App\app.exe" -a"#, r"C:\Program Files\App\app.exe -a", r"C:\Program Files\App\app -a", r"C:\Run Me\go.bat now", "notes.exe", r"E:\x.exe", r"\\pc\share\x.exe", r"%NOPE%\x.exe", ""] { assert!(!gone(&s, c), "{c}"); }
        assert_eq!(filled("100% %NOPE% a%"), "100% %NOPE% a%");
        assert_eq!(program(r"C:\Some Dir\App.exe -x"), r"C:\Some Dir\App.exe");
    }

    #[test]
    fn services_and_tasks_of_others_show_and_windows_own_do_not() {
        let p = places("others");
        let svc = |s: Made, name: &str, start: u32, kind: u32, image: &str, shown: &str| { let k = format!(r"{}\{name}", p.services); s.num(&k, "Start", start).num(&k, "Type", kind).text(&k, "ImagePath", image).text(&k, "DisplayName", shown) };
        let mut s = Made { files: vec![r"C:\Box\box.exe"], ..Default::default() };
        for (name, start, kind, image, shown) in [
            ("Box", 2, 16, r#""C:\Box\box.exe" /svc"#, "Box Service"), ("Named", 2, 32, r"C:\Gone\named.exe", "@C:\\x.dll,-1"), ("ByHand", 3, 16, r"C:\Box\box.exe", "x"), ("Driver", 2, 1, r"\??\C:\Box\box.sys", "x"),
            ("Own", 2, 32, r"C:\Windows\system32\svchost.exe -k x", "x"), ("Short", 2, 16, r"system32\x.exe", "x"), ("Each", 2, 0x50, r"C:\Box\box.exe", "x"),
        ] { s = svc(s, name, start, kind, image, shown); }
        assert_eq!(services(&s, &p).iter().map(|r| (r.name.as_str(), r.gone)).collect::<Vec<_>>(), [("Box Service", false), ("From a file", true)]);

        let at = |triggers: &str, more: &str| at_sign_in(&format!("<Task><Triggers>{triggers}</Triggers><Settings>{more}</Settings></Task>"));
        assert_eq!(at("<LogonTrigger><Enabled>true</Enabled></LogonTrigger>", "<Enabled>true</Enabled>"), Some(true));
        assert_eq!(at("<LogonTrigger><Enabled>false</Enabled></LogonTrigger>", ""), Some(false));
        assert_eq!(at("<LogonTrigger></LogonTrigger>", "<Enabled>false</Enabled>"), Some(false));
        assert_eq!(at(r#"<LogonTrigger id="one"><Enabled>false</Enabled></LogonTrigger>"#, ""), Some(false));
        assert_eq!(at(r#"<LogonTrigger id="one"><Delay>PT1M</Delay></LogonTrigger><BootTriggerOther/>"#, ""), Some(true));
        assert_eq!((at("<BootTrigger />", ""), at("<BootTrigger/>", "")), (Some(true), Some(true)));
        assert_eq!(at("<LogonTrigger id=\"At sign-in\">\r\n<Enabled>false</Enabled></LogonTrigger>", ""), Some(false));
        assert_eq!((at("<LogonTrigger id=\"x\" />", ""), at("<LogonTriggers></LogonTriggers>", "")), (Some(true), None));
        // Only what is in the Windows folder is Windows' own, not a folder that begins the same.
        assert!(essential(r"C:\Windows\x.exe", true) && !essential(r"C:\Windows Cleaner\x.exe", true) && !essential(r"C:\Windows\x.exe", false));
        assert_eq!(at("<CalendarTrigger><Enabled>true</Enabled></CalendarTrigger>", ""), None);
        let s = Made { tasks: vec![(r"\Cloud Reporting Task-S-1-5-21-7-1001", r"<Triggers><LogonTrigger></LogonTrigger></Triggers><Command>C:\Gone\c.exe</Command>")], ..Default::default() };
        assert_eq!(tasks(&s).iter().map(|r| (r.name.as_str(), r.on, r.gone, r.locked)).collect::<Vec<_>>(), [("Cloud Reporting Task", true, true, ADMIN)]);
        done(&p);
    }

    /// Reads this computer's own list, and changes nothing: `cargo test the_real_list -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn the_real_list_reads() {
        let t = std::time::Instant::now();
        let all = starts::installed();
        let found = real::on_a_shell_thread(|| list(&real::Windows, &Places::real(), &starts::apps(&real::Windows, all)));
        assert!(found.iter().all(|r| !r.name.is_empty() && !r.name.starts_with("ms-resource")), "{found:?}");
        println!("{} rows in {:?}", found.len(), t.elapsed());
        for r in &found { println!("{} [{}] {}{} {}", r.name, r.place, if r.on { "on" } else { "off" }, if r.gone { " GONE" } else { "" }, r.locked); }
    }

    /// The real registry and a real shortcut, under a test key and a temp folder: `cargo test the_real_store -- --ignored`.
    #[test]
    #[ignore]
    fn the_real_store_keeps_and_gives_back() {
        let p = places("real");
        let program = std::env::current_exe().unwrap().to_string_lossy().into_owned();
        let apps = [app("a", "Paint", "", "", How::Line(format!("\"{program}\" --quiet"))), app("b", "Kart", "", "", How::Address("steam://rungameid/7".into()))];
        real::on_a_shell_thread(|| {
            let s = &real::Windows;
            let seen = || list(s, &p, &apps).into_iter().filter(|r| !r.id.starts_with("task:")).map(|r| format!("{} {} {}", r.id, r.on, r.gone)).collect::<Vec<_>>();
            assert_eq!(seen(), ["new:b false false", "new:a false false"]);
            for id in ["new:a", "new:b"] { set(s, &p, &apps, id, true).unwrap(); }
            assert_eq!(seen(), ["dir:Kart.url true false", "run:Paint true false"]);
            set(s, &p, &apps, "run:Paint", false).unwrap();
            assert_eq!(seen(), ["dir:Kart.url true false", "run:Paint false false"]);
            undo(s, &p, "run:Paint").unwrap(); // there was no mark, so it goes again
            assert!(s.names(&format!(r"{}\Run", p.approved[0])).is_empty());
            write(s, &p, &p.run[0], "Old", Some(&text_value(r"C:\Gone away\old.exe"))).unwrap();
            assert_eq!(seen(), ["dir:Kart.url true false", "run:Old true true", "run:Paint true false"]);
            take_out(s, &p, &apps, "run:Old").unwrap();
            assert_eq!(s.names(&p.run[0]), ["Paint"]);
            assert_eq!(s.keys(p.run[0].rsplit_once('\\').unwrap().0), ["Approved", "Run"]);
            assert_eq!(s.link(&format!(r"{}\none.lnk", p.folders[0])), None);
        });
        crate::settings::reg(&["delete", p.run[0].rsplit_once('\\').unwrap().0, "/f"]).unwrap();
        done(&p);
    }

    #[test]
    fn a_bad_test_name_never_reaches_the_real_keys() {
        for name in ["", r"..\..\Microsoft", r"\"] { assert!(Places::test(name).run[0].starts_with(r"HKCU\Software\LifeOSTest\"), "{name}"); }
        assert!(Places::of("com.lifeos.e2e").run[0].starts_with(r"HKCU\Software\LifeOSTest\"));
    }
}
