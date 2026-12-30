//! What is installed: the Windows uninstall list, Store apps and Epic games, and the answers for the page. `find.rs` adds the
//! games nobody lists, gives each row its kind and finds what opens it. Parts of Windows, runtimes and drivers are left out.

use super::win::{self, Hive, Key};
use super::{exe::within, find, icons, mine, read};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use windows::ApplicationModel::{Package, PackageSignatureKind};
use windows::Management::Deployment::PackageManager;
use windows::Win32::Foundation as win32;
use windows::core::{HRESULT, HSTRING};

const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";

#[derive(Default, Clone, Debug)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub size: Option<u64>,
    pub dir: String,
    /// The program its icon comes from.
    pub(super) icon: String,
    /// The uninstaller's command line, as the app wrote it.
    pub command: String,
    /// Installed for everyone on this computer: a change needs admin.
    pub all_users: bool,
    /// A Store app: the id that starts it.
    pub(super) store: String,
    /// An Epic game: the name that starts it, `namespace:item:app` when Epic wrote all three.
    pub epic: String,
    /// Who brought it: "steam", "epic", "riot", "xbox", "ea", "gog", "ubisoft", "battlenet", "folder" (a folder with games) or
    /// "seen" (it ran once). Empty: Windows' own list, the Store or a shortcut.
    pub from: &'static str,
    pub game: bool,
    /// A program for the terminal.
    pub(crate) tool: bool,
    /// A leftover: the entry is there, its files are not.
    pub gone: bool,
    pub hidden: bool,
    pub(super) open: Option<Open>,
    /// The program that runs.
    pub(crate) exe: String,
}

/// What starts something: a program, a shortcut or an address.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Open { pub file: String, pub args: String, pub dir: String }

/// What the page gets. No path and no command goes there.
#[derive(Serialize, Debug, PartialEq)]
pub struct App {
    id: String,
    name: String,
    version: String,
    publisher: String,
    size: Option<u64>,
    game: bool,
    /// "app", "store" or "epic": who uninstalls it.
    kind: &'static str,
    open: bool,
    uninstall: bool,
    from: &'static str,
    tool: bool,
    gone: bool,
    hidden: bool,
    /// Its picture on this computer, when it was read already.
    icon: Option<String>,
}

// ---- Reading ----

pub fn registry() -> Vec<Entry> {
    uninstall_lists(match super::test() {
        Some(t) => made_up(&format!(r"Software\LifeOSTest\{t}")),
        None => vec![("m64", Hive::Machine64, UNINSTALL.into()), ("m32", Hive::Machine32, UNINSTALL.into()), ("u", Hive::User, UNINSTALL.into())],
    })
}

pub(super) fn made_up(place: &str) -> Vec<(&'static str, Hive, String)> { vec![("m64", Hive::User, format!(r"{place}\Machine\Uninstall")), ("u", Hive::User, format!(r"{place}\Uninstall"))] }

pub(super) fn uninstall_lists(places: Vec<(&str, Hive, String)>) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for (tag, hive, path) in places {
        for sub in Key::open(hive, &path).map(|k| k.subkeys()).unwrap_or_default() {
            let Some(k) = Key::open(hive, &format!(r"{path}\{sub}")) else { continue };
            let name = k.text("DisplayName");
            if name.is_empty() || !k.text("ParentKeyName").is_empty() || k.number("SystemComponent") == Some(1) { continue; }
            if ["Update", "Hotfix"].iter().any(|w| k.text("ReleaseType").contains(w)) || part(&name, &k.text("Publisher")) { continue; }
            let version = k.text("DisplayVersion");
            if out.iter().any(|e| e.name == name && e.version == version) { continue; }
            let command = k.text("UninstallString");
            let mut dir = k.text("InstallLocation").trim_matches('"').trim_end_matches('\\').to_string();
            if dir.is_empty() { dir = uninstaller_dir(&command); }
            out.push(Entry {
                id: format!("{tag}:{sub}"), version, publisher: k.text("Publisher"),
                size: k.number("EstimatedSize").filter(|n| *n > 0).map(|n| n as u64 * 1024).or_else(|| steam_size(&command, &dir)),
                dir, icon: k.text("DisplayIcon"), command, all_users: tag != "u", name, ..Default::default()
            });
        }
    }
    out
}

/// Common uninstallers sit in the app's own folder. Others, such as msiexec, do not say where the app is.
fn uninstaller_dir(command: &str) -> String {
    let (exe, _) = split(command);
    let p = Path::new(&exe);
    let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    if name.starts_with("unins") { p.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default() } else { String::new() }
}

/// Steam writes a game's size beside its folder, in `steamapps\appmanifest_<id>.acf`.
fn steam_size(command: &str, dir: &str) -> Option<u64> {
    let file = Path::new(dir).parent()?.parent()?.join(format!("appmanifest_{}.acf", find::steam_id(command)?));
    size_on_disk(&std::fs::read_to_string(file).ok()?)
}

fn size_on_disk(acf: &str) -> Option<u64> {
    acf.lines().find_map(|l| l.trim().strip_prefix("\"SizeOnDisk\"")).and_then(|v| v.trim().trim_matches('"').parse().ok()).filter(|n| *n > 0)
}

/// Parts of Windows that Windows itself would let go. By their package names: the name on screen has the language of Windows.
fn needed(package: &str) -> bool {
    ["Microsoft.WindowsStore", "Microsoft.StorePurchaseApp", "Microsoft.DesktopAppInstaller", "Microsoft.Winget.Source", "Microsoft.SecHealthUI"].iter().any(|n| n.eq_ignore_ascii_case(package))
}

/// An app of its own: no framework, no piece of another app and no part of Windows.
fn own(p: &Package) -> windows::core::Result<bool> {
    Ok(!(needed(&p.Id()?.Name()?.to_string()) || p.IsFramework()? || p.IsResourcePackage()? || p.IsBundle()? || p.SignatureKind()? == PackageSignatureKind::System))
}

/// The Store apps with a place in the Start menu.
fn store() -> Vec<Entry> {
    let xbox: Vec<String> = read::xbox().iter().map(|n| n.to_lowercase()).collect();
    crate::pc::startup::com_stays();
    let Ok(all) = PackageManager::new().and_then(|m| m.FindPackagesByUserSecurityId(&HSTRING::new())).and_then(|l| l.First()) else { return vec![] };
    let one = |p: Package| -> windows::core::Result<Option<Entry>> {
        if !own(&p)? { return Ok(None); }
        let start = p.GetAppListEntries()?.GetAt(0)?;
        let (name, publisher) = (start.DisplayInfo()?.DisplayName()?.to_string(), p.PublisherDisplayName()?.to_string());
        if name.is_empty() || name.starts_with("ms-resource:") || part(&name, &publisher) { return Ok(None); }
        let (id, v) = (p.Id()?.FullName()?.to_string(), p.Id()?.Version()?);
        let dir = p.InstalledPath()?.to_string();
        let game = xbox.contains(&id.to_lowercase()) || xbox.contains(&name.to_lowercase()) || Path::new(&dir).join("MicrosoftGame.config").is_file();
        Ok(Some(Entry {
            id: format!("s:{id}"), name, publisher, version: format!("{}.{}.{}.{}", v.Major, v.Minor, v.Build, v.Revision),
            dir, game, from: if game { "xbox" } else { "" }, store: start.AppUserModelId()?.to_string(), ..Default::default()
        }))
    };
    // A broken package costs only that app.
    all.filter_map(|p| one(p).ok().flatten()).collect()
}

/// Epic writes one small JSON file per game, and no entry in the uninstall list.
fn epic() -> Vec<Entry> {
    let dir = PathBuf::from(std::env::var("ProgramData").unwrap_or_default()).join(r"Epic\EpicGamesLauncher\Data\Manifests");
    std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|f| f.path().extension().is_some_and(|x| x == "item"))
        .filter_map(|f| epic_game(&std::fs::read_to_string(f.path()).ok()?)).collect()
}

fn epic_game(json: &str) -> Option<Entry> {
    let (g, v) = crate::games::epic_item(json)?;
    let (text, plain) = (|k: &str| v[k].as_str().unwrap_or_default().trim().to_string(), |s: &str| s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c)));
    let app = text("AppName");
    // The launcher address is made from it.
    if !plain(&g.id) || app.contains([':', '.']) { return None; }
    let epic = if g.id.starts_with(':') || g.id.contains("::") { app.clone() } else { g.id };
    Some(Entry { id: format!("e:{app}"), name: g.name, version: text("AppVersionString"), size: v["InstallSize"].as_u64().filter(|n| *n > 0), dir: text("InstallLocation").replace('/', "\\"), epic, ..Default::default() })
}

/// Windows parts, runtimes and drivers that other apps need. By name, never by publisher alone.
pub(super) fn part(name: &str, publisher: &str) -> bool {
    const STARTS: &[&str] = &["microsoft .net", "microsoft.net", "microsoft asp.net", "microsoft windows desktop runtime", "microsoft.ui.xaml", "microsoft.vclibs", "microsoft store",
        "store purchase app", "windows security", "windows package manager", "app installer", "desktop app installer", "xbox ", "amd software"];
    const HOLDS: &[&str] = &["visual c++", "webview2", "windowsappruntime", "windows app runtime", "vclibs", "directx", "gameinput", "winget.source", "application compatibility", "pawnio",
        "epic online services", "microsoft edge", "chipset", "amd install manager", "audio console", "graphics command center", "nvidia app"];
    const MAKERS: &[&str] = &["nvidia", "amd", "advanced micro devices", "intel", "realtek", "dolby", "nahimic"];
    let (n, p) = (name.to_lowercase(), publisher.to_lowercase());
    STARTS.iter().any(|s| n.starts_with(s)) || HOLDS.iter().any(|s| n.contains(s))
        || n.ends_with(" driver") || n.ends_with(" drivers")
        || n.contains("control panel") && MAKERS.iter().any(|m| n.contains(m) || p.contains(m))
}

/// Everything the finder found, with the user's choices.
pub fn rows(age: Duration) -> Vec<Entry> { let mine = mine::read(); find::choose(&found(age, &mine.folders), &mine) }

/// The same without the choices, at most `age` old and with these folders of games: the window adds one, the background counts it.
/// The program that asks waits for one that is reading already.
fn found(age: Duration, folders: &[String]) -> Arc<Vec<Entry>> {
    let mut kept = ROWS.lock().unwrap_or_else(|e| e.into_inner());
    match &*kept {
        Some((at, with, all)) if at.elapsed() <= age && with == folders => all.clone(),
        _ => {
            // The Store's list takes a second, so it is read beside the others.
            let (mut lists, launchers, world, store) = std::thread::scope(|s| {
                let store = s.spawn(|| if super::pretend() { vec![] } else { store() });
                let world = s.spawn(read::world);
                let mut lists = registry();
                if !super::pretend() { lists.extend(epic()); }
                (lists, read::launchers(), world.join().unwrap_or_default(), store.join().unwrap_or_default())
            });
            lists.extend(store);
            let all = Arc::new(find::rows(lists, launchers, &world));
            *kept = Some((Instant::now(), folders.to_vec(), all.clone()));
            all
        }
    }
}

/// The game on the list that runs now, if one does. The list can be some hours old, as for playtime.
pub(crate) fn game_running() -> Option<String> { find::runs(&super::win::processes(), &rows(Duration::from_secs(6 * 3600))) }

/// What is really here: every row that is no leftover. The start-up entries and the updates read it too.
pub fn entries() -> Vec<Entry> { rows(NOW).into_iter().filter(|e| !e.gone).collect() }

type Kept = Mutex<Option<(Instant, Vec<String>, Arc<Vec<Entry>>)>>;
static ROWS: Kept = Mutex::new(None);

/// Two parts of the page that ask in the same moment get the same answer.
const NOW: Duration = Duration::from_secs(3);

// ---- Open and uninstall ----

/// A command line's program and its arguments: the quoted part, else up to the first ".exe", else the first word.
pub(super) fn split(command: &str) -> (String, String) {
    let c = command.trim();
    let (exe, args) = if let Some((exe, args)) = c.strip_prefix('"').and_then(|r| r.split_once('"')) { (exe, args) }
        else if let Some(i) = c.to_ascii_lowercase().find(".exe") { c.split_at(i + 4) }
        else { c.split_once(' ').unwrap_or((c, "")) };
    (exe.trim().into(), args.trim().into())
}

const SHELL: &str = "Life OS does not start this kind of uninstaller. Windows Settings can.";

/// What makes an uninstaller run with no window and no question of its own.
fn silent(args: &str) -> bool {
    args.to_ascii_lowercase().split_whitespace().any(|a| a.starts_with("/q") || ["/s", "/silent", "/verysilent", "/passive", "-s", "-q", "-quiet", "-silent", "-passive", "--silent", "--quiet"].contains(&a))
}

/// The product of an MSI line, "/I{...}" or "/X{...}" and nothing else.
fn product(args: &str) -> Option<&str> {
    let id = args.get(..2).filter(|a| ["/i", "/x"].contains(&a.to_ascii_lowercase().as_str())).map(|_| args[2..].trim())?;
    (id.len() == 38 && id.starts_with('{') && id.ends_with('}') && id[1..37].bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')).then_some(id)
}

/// The uninstaller to start: exactly what the app wrote, with its own window. MSI's "/I" means change, "/X" uninstalls.
fn uninstaller(command: &str) -> Result<(String, String), String> {
    let (exe, args) = split(command);
    let name = Path::new(&exe).file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let system = |f: &str| format!(r"{}\System32\{f}", std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()));
    match name.as_str() {
        "" => Err("It has no uninstaller.".into()),
        "msiexec" => product(&args).map(|id| (system("msiexec.exe"), format!("/X{id}"))).ok_or(SHELL.into()),
        // ClickOnce apps: "rundll32.exe dfshim.dll,ShArpMaintain <the app>".
        "rundll32" => if args.to_ascii_lowercase().starts_with("dfshim.dll,sharpmaintain ") { Ok((system("rundll32.exe"), args)) } else { Err(SHELL.into()) },
        _ if silent(&args) => Err("Its uninstaller would ask nothing. Uninstall it in Windows Settings.".into()),
        "winget" => Ok((super::winget::exe().to_string_lossy().into_owned(), args)),
        // A shell or a script could run anything: that one is for Windows Settings.
        "cmd" | "powershell" | "pwsh" | "wscript" | "cscript" | "mshta" => Err(SHELL.into()),
        _ if !exe.to_ascii_lowercase().ends_with(".exe") => Err(SHELL.into()),
        _ if Path::new(&exe).is_absolute() && (super::test().is_some() || Path::new(&exe).is_file()) => Ok((exe, args)),
        _ => Err("Its uninstaller is missing. Windows Settings can clear it.".into()),
    }
}

const PART: &str = "It is a part of Windows, and Windows keeps it.";

/// The Store package of a row, `Name_Version_Kind_Region_Maker`. What lies in Windows' own folder is a part of Windows.
fn package(e: &Entry) -> Result<&str, String> {
    let fits = |f: &&str| !e.store.is_empty() && f.matches('_').count() == 4 && f.chars().all(|c| c.is_ascii_alphanumeric() || "_.-~".contains(c));
    let full = e.id.strip_prefix("s:").filter(fits).ok_or("It is no app from the Store.")?;
    if part(&e.name, &e.publisher) || within(&e.dir, &std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())) { return Err(PART.into()); }
    Ok(full)
}

/// Takes a Store app away for this user only. Windows does it without a window and answers when it is done.
fn remove(full: &str) -> Result<(), String> {
    if super::pretend() { return Err("A test uninstalls nothing.".into()); }
    let full = HSTRING::from(full);
    let work = move || -> windows::core::Result<()> {
        crate::pc::startup::com_stays();
        let windows = PackageManager::new()?;
        // No user named is the one who is signed in. Windows is asked again: the list can be some minutes old.
        let app = windows.FindPackageByUserSecurityIdPackageFullName(&HSTRING::new(), &full).map_err(|_| win32::ERROR_INSTALL_PACKAGE_NOT_FOUND.to_hresult())?;
        if !own(&app)? { return Err(win32::ERROR_NOT_SUPPORTED.to_hresult().into()); }
        // A refusal can come as an error, or as a result with a code in it.
        windows.RemovePackageAsync(&full)?.join()?.ExtendedErrorCode()?.ok()
    };
    // Its own thread, so no window's thread waits for Windows.
    std::thread::spawn(work).join().unwrap_or_else(|_| Err(win32::ERROR_REMOVE_FAILED.to_hresult().into())).map_err(|e| refused(e.code()))
}

/// Why Windows did not take a Store app away, in plain words.
fn refused(code: HRESULT) -> String {
    let is = |all: &[win32::WIN32_ERROR]| all.iter().any(|e| e.to_hresult() == code);
    if is(&[win32::ERROR_NOT_SUPPORTED]) { PART.into() }
    else if is(&[win32::ERROR_INSTALL_PACKAGE_NOT_FOUND]) { "It is not installed any more.".into() }
    else if is(&[win32::ERROR_PACKAGES_IN_USE]) { "It is still running. Close it and try again.".into() }
    else if is(&[win32::ERROR_ACCESS_DENIED, win32::ERROR_DEPLOYMENT_BLOCKED_BY_POLICY]) { "Windows does not let you uninstall it on this computer.".into() }
    else { format!("Windows could not uninstall it. Its error is {:#010X}.", code.0) }
}

fn shown(e: &Entry) -> App {
    App {
        id: e.id.clone(), name: e.name.clone(), version: e.version.clone(), publisher: e.publisher.clone(), size: e.size.filter(|_| !e.gone), game: e.game,
        kind: if !e.store.is_empty() { "store" } else if !e.epic.is_empty() { "epic" } else { "app" },
        open: e.open.is_some(), uninstall: !e.gone && (package(e).is_ok() || !e.epic.is_empty() || !e.command.is_empty()),
        from: e.from, tool: e.tool, gone: e.gone, hidden: e.hidden, icon: icons::saved(e),
    }
}

/// The row the page means. The list is at most ten minutes old: one that is not in it is looked for on the computer.
fn find(id: &str) -> Result<Entry, String> {
    let of = |age: u64| rows(Duration::from_secs(age)).into_iter().find(|e| e.id == id);
    of(600).or_else(|| of(3)).ok_or_else(|| "It is not installed any more.".into())
}

pub(super) fn list() -> Vec<App> {
    let sizes = saved_sizes();
    let all = rows(NOW);
    icons::tidy(&all);
    all.iter().map(|e| App { size: e.size.or_else(|| sizes.get(&size_key(e)).copied()), ..shown(e) }).collect()
}

#[tauri::command(async)]
pub fn apps_list(app: tauri::AppHandle) -> Vec<App> {
    use tauri::Manager;
    let _ = app.asset_protocol_scope().allow_directory(icons::dir(), true);
    list()
}

#[tauri::command(async)]
pub fn app_open(id: String) -> Result<(), String> {
    let o = find(&id)?.open.ok_or("Life OS does not know how to open it.")?;
    win::launch(&o.file, &o.args, &o.dir)
}

/// A choice about one row: "game", "not-game", "hide", "show", "out" (a leftover off the list) or "back".
#[tauri::command(async)]
pub fn apps_mark(id: String, what: String) -> Result<(), String> {
    // Also a row that is off the list already: "back" is about that one.
    let folders = mine::read().folders;
    let of = |age: u64| found(Duration::from_secs(age), &folders).iter().find(|e| e.id == id).cloned();
    let e = of(600).or_else(|| of(3)).ok_or("It is not installed any more.")?;
    if what == "out" && !e.gone { return Err("Only an app that is gone can be taken off the list. Hide it instead.".into()); }
    mine::mark(&e.name, &what)
}

/// The folders whose child folders are games. The ones the user added can go again.
#[derive(Serialize, Debug, PartialEq)]
pub struct Folder { path: String, mine: bool }

#[tauri::command(async)]
pub fn apps_folders() -> Vec<Folder> {
    let own = mine::read().folders;
    let fixed = read::games_folders().into_iter().map(|p| p.to_string_lossy().into_owned()).filter(|p| !own.iter().any(|o| o.eq_ignore_ascii_case(p)));
    fixed.map(|path| Folder { path, mine: false }).chain(own.iter().map(|p| Folder { path: p.clone(), mine: true })).collect()
}

/// Opens Windows' own window to choose a folder. Nothing is added when the user cancels.
#[tauri::command(async)]
pub fn apps_folder_add(window: tauri::WebviewWindow) -> Result<Vec<Folder>, String> {
    let picked = crate::picker::pick(&window, crate::picker::Pick { folders: true, many: false, title: "Choose a folder with games", types: &[] })?;
    for p in &picked {
        let p = p.to_string_lossy();
        if shared(&p) { return Err("That folder holds more than games. Choose the folder the games are in.".into()); }
        mine::folder(&p, true)?;
    }
    Ok(apps_folders())
}

#[tauri::command(async)]
pub fn apps_folder_remove(path: String) -> Result<Vec<Folder>, String> {
    mine::folder(&path, false)?;
    Ok(apps_folders())
}

/// The user said yes on the page. The app's own uninstaller opens and asks in its own way. A Store app has none: Windows takes
/// it away, and this ends when it is gone. For Epic's games Epic opens.
#[tauri::command(async)]
pub fn app_uninstall(id: String) -> Result<(), String> {
    let e = find(&id)?;
    if e.gone { return Err("Its files are gone already. Take it off the list.".into()); }
    if !e.store.is_empty() {
        let done = remove(package(&e)?);
        *ROWS.lock().unwrap_or_else(|e| e.into_inner()) = None; // the next list asks Windows again
        return done;
    }
    if !e.epic.is_empty() { return win::launch("com.epicgames.launcher://store/library", "", ""); }
    let (file, args) = uninstaller(&e.command)?;
    win::launch(&file, &args, "")
}

/// Windows' own list of apps.
#[tauri::command(async)]
pub fn apps_settings() -> Result<(), String> { win::launch("ms-settings:appsfeatures", "", "") }

// ---- Sizes nobody wrote down ----

fn size_key(e: &Entry) -> String { format!("{} {}", e.id, e.version) }
fn sizes_file() -> PathBuf { super::home().join("app-sizes.json") }
fn saved_sizes() -> HashMap<String, u64> { std::fs::read_to_string(sizes_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }

/// A folder that is the app's alone. A few apps write "C:\Program Files" there.
pub fn own_folder(dir: &str) -> bool { dir.trim_end_matches('\\').matches('\\').count() >= 2 && !shared(dir) }

/// A folder of Windows or of many apps.
fn shared(dir: &str) -> bool {
    /// Folders that hold many apps, and the one of Windows. Read once: this is asked for each app, program after program.
    static PLACES: LazyLock<(Vec<String>, String)> = LazyLock::new(|| {
        let var = |v: &str| std::env::var(v).ok().map(|p| p.to_lowercase());
        (["ProgramFiles", "ProgramFiles(x86)", "ProgramData", "LOCALAPPDATA", "APPDATA", "USERPROFILE", "SystemRoot"].into_iter().filter_map(var).collect(), var("SystemRoot").unwrap_or_default())
    });
    let (many, windows) = &*PLACES;
    let d = dir.trim_end_matches('\\').to_lowercase();
    // A program that lies alone in Downloads does not own Downloads.
    if ["programs", "desktop", "downloads", "documents", "onedrive", "temp"].contains(&d.rsplit('\\').next().unwrap_or_default()) { return true; }
    !Path::new(dir).is_absolute() || !d.contains('\\') || many.iter().any(|p| p.starts_with(&d)) || d.starts_with(windows)
}

fn folder_size(dir: &Path) -> u64 {
    std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| match f.file_type() {
        Ok(t) if t.is_dir() => folder_size(&f.path()), // a link to another folder is not a folder here
        Ok(t) if t.is_file() => f.metadata().map_or(0, |m| m.len()),
        _ => 0,
    }).sum()
}

/// Measures the folders of the apps with no size, and keeps it until the app's version changes. Can take seconds.
#[tauri::command(async)]
pub fn apps_measure() -> HashMap<String, u64> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let had = saved_sizes();
    let (mut now, mut out) = (HashMap::new(), HashMap::new());
    for e in entries().iter().filter(|e| e.size.is_none() && own_folder(&e.dir)) {
        let n = had.get(&size_key(e)).copied().unwrap_or_else(|| folder_size(Path::new(&e.dir)));
        now.insert(size_key(e), n);
        if n > 0 { out.insert(e.id.clone(), n); }
    }
    if now != had && let Ok(t) = serde_json::to_string(&now) { let _ = crate::notes::write_atomic(&sizes_file(), &t); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_uninstall_command_is_the_apps_own_and_never_silent() {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let msi = uninstaller("MsiExec.exe /I{A23B657D-838B-4C9B-8F9D-386E50C1A76B}").unwrap();
        assert_eq!(msi, (format!(r"{root}\System32\msiexec.exe"), "/X{A23B657D-838B-4C9B-8F9D-386E50C1A76B}".into()));
        assert_eq!(uninstaller("msiexec /x {A23B657D-838B-4C9B-8F9D-386E50C1A76B}").unwrap(), msi);
        assert_eq!(uninstaller("rundll32.exe dfshim.dll,ShArpMaintain Notes.application, Culture=neutral").unwrap().0, format!(r"{root}\System32\rundll32.exe"));
        // A program that is there, quoted with arguments, or with spaces and no quotes.
        let dir = std::env::temp_dir().join(format!("lifeos apps {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("unins000.exe").to_string_lossy().into_owned();
        std::fs::write(&exe, "").unwrap();
        assert_eq!(uninstaller(&format!("\"{exe}\" /InstallType:MACHINE")).unwrap(), (exe.clone(), "/InstallType:MACHINE".into()));
        assert_eq!(uninstaller(&exe).unwrap(), (exe.clone(), String::new()));
        assert_eq!(uninstaller_dir(&format!("\"{exe}\"")), dir.to_string_lossy());
        for quiet in ["/S", "--silent", "/qb!", "/passive", "/VERYSILENT /NORESTART"] { assert!(uninstaller(&format!("\"{exe}\" {quiet}")).is_err(), "{quiet}"); }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn no_shell_no_missing_program_no_bare_name() {
        for bad in ["", "cmd.exe /c del x", r"C:\Windows\System32\cmd.exe /c x", "powershell -c x", r#""C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe" x"#, "mshta http://x", "wscript a.js", "uninstall.exe /x", "MsiExec.exe /X{A-1}", "MsiExec.exe /X{A23B657D-838B-4C9B-8F9D-386E50C1A76B}/qn", "MsiExec.exe /X{A23B657D-838B-4C9B-8F9D-386E50C1A76B} /passive", "MsiExec.exe /i http://x/a.msi", "rundll32 other.dll,Go", r"C:\Windows\win.ini", r#""C:\Example\uninstall.bat" /x"#, r"C:\Nowhere\uninst.exe"] {
            assert!(uninstaller(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_a_store_app_of_its_own_is_taken_away() {
        let app = |id: &str, name: &str, dir: &str| Entry { id: id.into(), name: name.into(), store: "Vendor.Editor_8wekyb3d8bbwe!App".into(), dir: dir.into(), ..Default::default() };
        let (id, there) = ("s:Vendor.Editor_1.2.0.0_x64__8wekyb3d8bbwe", r"C:\Program Files\WindowsApps\Vendor.Editor_1.2.0.0_x64__8wekyb3d8bbwe");
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        assert_eq!(package(&app(id, "Editor", there)).unwrap(), &id[2..]);
        assert!(shown(&app(id, "Editor", there)).uninstall && !shown(&app(id, "Editor", &format!(r"{root}\SystemApps\Editor"))).uninstall);
        // A part of Windows by its place or its name.
        for (name, dir) in [("Editor", format!(r"{root}\SystemApps\Editor")), ("Editor", root.to_uppercase()), ("App Installer", there.into()), ("Microsoft.UI.Xaml.2.8", there.into()), ("Windows Security", there.into())] { assert_eq!(package(&app(id, name, &dir)).unwrap_err(), PART, "{name} {dir}"); }
        for bad in ["", "s:", "s:Editor", "u:Vendor.Editor_1_x64__abc", "m64:Editor", "s:A_1_x64__a b", "s:A_1_x64__a/b", "s:*_1_x64__abc", "s:A_1_x64__a_b"] { assert!(package(&app(bad, "Editor", there)).is_err(), "{bad}"); }
        assert!(package(&Entry { store: String::new(), ..app(id, "Editor", there) }).is_err());
    }

    #[test]
    fn a_refusal_of_windows_is_said_in_plain_words() {
        assert_eq!(refused(win32::ERROR_NOT_SUPPORTED.to_hresult()), PART);
        assert!(refused(win32::ERROR_PACKAGES_IN_USE.to_hresult()).contains("Close it"));
        assert!(refused(win32::ERROR_INSTALL_PACKAGE_NOT_FOUND.to_hresult()).contains("not installed"));
        assert_eq!(refused(win32::ERROR_REMOVE_FAILED.to_hresult()), "Windows could not uninstall it. Its error is 0x80073CFA.");
    }

    #[test]
    fn steam_and_epic_write_their_own_lists() {
        assert_eq!(find::steam_id("\"C:\\Program Files (x86)\\Steam\\steam.exe\" steam://uninstall/892970"), Some("892970"));
        assert_eq!(find::steam_id("steam://uninstall/1&x"), None);
        assert_eq!(size_on_disk("\"AppState\"\n{\n\t\"appid\"\t\t\"1\"\n\t\"SizeOnDisk\"\t\t\"1537204731\"\n}"), Some(1_537_204_731));
        let e = epic_game(r#"{"DisplayName":"Kart Night","AppName":"Sugar_1","InstallLocation":"D:/Epic Games/KartNight","InstallSize":123}"#).unwrap();
        assert_eq!((e.id.as_str(), e.epic.as_str(), e.dir.as_str(), e.size), ("e:Sugar_1", "Sugar_1", r"D:\Epic Games\KartNight", Some(123)));
        assert_eq!(epic_game(r#"{"DisplayName":"X","AppName":"A","CatalogNamespace":"n","CatalogItemId":"i"}"#).unwrap().epic, "n:i:A");
        for bad in [r#"{"DisplayName":"X","AppName":"a?b=c"}"#, r#"{"DisplayName":"X","AppName":"Hat","MainGameAppName":"Sugar_1"}"#, r#"{"DisplayName":"X","AppName":"UE_5","AppCategories":["engines"]}"#] { assert!(epic_game(bad).is_none(), "{bad}"); }
    }

    #[test]
    fn windows_parts_stay_out() {
        for (n, p) in [("Microsoft .NET Runtime - 10.0.16 (x64)", "Microsoft Corporation"), ("Microsoft Visual C++ 2022 X64 Minimum Runtime", ""), ("Microsoft Edge WebView2 Runtime", ""), ("App Installer", ""), ("Realtek Audio Driver", ""), ("NVIDIA Control Panel", "NVIDIA Corp")] { assert!(part(n, p), "{n}"); }
        for n in ["Microsoft Visual Studio Code", "Photos", "Driver Booster", "Xbox", "Control Panel for Lamps"] { assert!(!part(n, "Example"), "{n}"); }
        // by the package too, for a Windows in another language
        assert!(needed("microsoft.windowsstore") && needed("Microsoft.DesktopAppInstaller") && !needed("Microsoft.WindowsCalculator"));
    }

    #[test]
    fn only_an_apps_own_folder_is_measured() {
        for bad in ["", r"C:\", r"C:\Program Files", r"C:\Program Files\", r"C:\Windows\System32\x", r"C:\Users\Someone\Downloads", r"C:\Example", "relative\\a\\b"] { assert!(!own_folder(bad), "{bad}"); }
        assert!(own_folder(r"C:\Program Files\Example"));
    }

    /// Reads this computer's own list and changes nothing: `cargo test the_real_apps_read -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn the_real_apps_read() {
        let t = std::time::Instant::now();
        let all = list();
        println!("{} apps in {:?}: {} games, {} from the Store, {} without a size, {} that do not open", all.len(), t.elapsed(), all.iter().filter(|a| a.game).count(), all.iter().filter(|a| a.kind == "store").count(), all.iter().filter(|a| a.size.is_none()).count(), all.iter().filter(|a| !a.open).count());
        println!("  games: {:?}", all.iter().filter(|a| a.game).map(|a| &a.name).collect::<Vec<_>>());
        for a in all.iter().filter(|a| !a.open || !a.uninstall) { println!("  no open or uninstall: {} [{}]", a.name, a.kind); }
        for e in entries().iter().filter(|e| e.store.is_empty() && e.epic.is_empty()) { if let Err(why) = uninstaller(&e.command) { println!("  {}: {why}", e.name); } }
        let t = std::time::Instant::now();
        let sizes: Vec<_> = entries().into_iter().filter(|e| e.size.is_none() && own_folder(&e.dir)).map(|e| folder_size(Path::new(&e.dir))).collect();
        println!("{} folders measured in {:?}, {} of them empty", sizes.len(), t.elapsed(), sizes.iter().filter(|n| **n == 0).count());
        assert!(all.iter().all(|a| !a.name.is_empty()));
    }
}
