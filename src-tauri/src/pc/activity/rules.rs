//! What the Activity page shows of the running programs, and which of them may be ended. No Windows call is made here.

use crate::apps::exe::within;
use crate::apps::installed::Entry;
use serde::Serialize;
use std::collections::HashMap;

/// A process: Windows uses a number again, so its start belongs to it.
pub type Id = (u32, i64);

/// Whose process it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Who {
    Mine,
    /// Mine, with admin rights.
    Admin,
    Other,
    /// Windows would not say.
    #[default]
    Unknown,
}

/// One process, and what the last second said about it.
#[derive(Clone, Debug, Default)]
pub struct Proc {
    pub id: Id,
    pub parent: u32,
    pub session: u32,
    /// Its file name, such as `chess.exe`.
    pub name: String,
    /// Empty: Windows would not say.
    pub path: String,
    pub who: Who,
    /// Percent of all the processor's cores together.
    pub cpu: f64,
    pub mem: u64,
    /// Bytes read and written in a second.
    pub disk: u64,
    pub gpu: f64,
    /// It has a window that a person can see.
    pub window: bool,
}

/// What a row says about itself in the list.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { App, Windows, Life, Other }

impl Row {
    fn empty(kind: Kind) -> Row {
        Row { real: false, key: String::new(), app: None, icon: None, from: vec![], name: String::new(), kind, part: "", tool: false, cpu: 0.0, mem: 0, disk: 0, gpu: 0.0, count: 0, end: false, kill: false, admin: false, asked: None, ends: 0, window: false, ids: vec![], paths: vec![] }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Row {
    /// A real app: the page shows no other row.
    #[serde(skip)]
    pub real: bool,
    /// The same in each answer, and what the page sends back to end it.
    pub key: String,
    /// Its row on the Apps page.
    #[serde(skip)]
    pub app: Option<String>,
    /// Its picture on this computer, when it was read already. The page asks for one that is not, by `run:` and the key.
    pub icon: Option<String>,
    /// The programs its icon can come from, one with a window first.
    #[serde(skip)]
    pub from: Vec<String>,
    pub name: String,
    pub kind: Kind,
    /// "service" or "admin": a part of the app that Life OS cannot end, so it has a row of its own.
    pub part: &'static str,
    pub tool: bool,
    pub cpu: f64,
    pub mem: u64,
    pub disk: u64,
    pub gpu: f64,
    /// How many processes it is.
    pub count: usize,
    /// It has a button: `rows` says whether it may be ended at all, and `offer` whether there is a window to ask.
    pub end: bool,
    /// It may be ended at once, after a question: it has no window to ask, or it is a tool with work that no window shows.
    pub kill: bool,
    /// The same, but Windows wants an administrator for it.
    pub admin: bool,
    /// It was asked to close so many ms ago, and still runs.
    pub asked: Option<u64>,
    /// So many of its processes were there when it was asked: these end when it is forced.
    pub ends: usize,
    #[serde(skip)]
    pub window: bool,
    #[serde(skip)]
    pub ids: Vec<Id>,
    /// The program of each of `ids`.
    #[serde(skip)]
    pub paths: Vec<String>,
}

/// Where things are on this computer.
#[derive(Clone, Debug, Default)]
pub struct Place {
    /// `C:\Windows`
    pub windows: String,
    pub program_data: String,
    /// The program of Life OS, and the folder with its helpers and lists.
    pub life: String,
    pub life_home: String,
    /// The session of the one who is signed in.
    pub session: u32,
    /// A test may end only programs in this folder.
    pub only: Option<String>,
}

const WEBVIEW: &str = "msedgewebview2.exe";

/// Programs that watch over the computer or belong to a part of it. Whole words, in the name, the maker or a folder.
const KEEPS_WATCH: &[&str] = &[
    "defender", "antivirus", "antimalware", "security", "firewall", "avast", "avg", "avira", "bitdefender", "kaspersky", "eset", "norton", "nortonlifelock", "mcafee", "malwarebytes", "sophos", "crowdstrike", "webroot",
    "f secure", "trend micro", "sentinelone", "g data", "comodo", "nvidia", "amd", "advanced micro devices", "radeon", "intel", "realtek", "synaptics", "elan", "dolby", "nahimic", "conexant", "qualcomm", "mediatek", "driver", "drivers", "easyanticheat", "battleye",
];

/// Tools for the command line and for code. What runs in them is work that no window shows, so it never ends from here. Whole words, in
/// the name of the app or of the program; "exe" is there where the word alone could be the name of another app.
const TOOLS: &[&str] = &[
    "git", "github", "gh exe", "mintty", "bash", "sh exe", "zsh", "cmd exe", "conhost", "openconsole", "powershell", "pwsh", "wsl", "ssh", "terminal", "windowsterminal", "wt exe", "wezterm", "alacritty", "node", "npm", "pnpm", "bun exe", "deno",
    "python", "python3", "pythonw", "py exe", "uv exe", "cargo", "rustc", "rustup", "dotnet", "msbuild", "docker", "claude", "codex", "visual studio", "devenv", "code exe", "vscodium", "cursor exe", "windsurf", "zed exe", "jetbrains", "intellij", "idea64",
    "pycharm", "pycharm64", "webstorm", "webstorm64", "rustrover", "rustrover64", "clion", "clion64", "android studio", "studio64",
];

fn has(text: &str, list: &[&str]) -> bool {
    let words = format!(" {} ", crate::apps::exe::words(text));
    list.iter().any(|w| words.contains(*w) && words.contains(&format!(" {w} ")))
}

fn tool(p: &Proc, app: Option<&Entry>) -> bool { app.is_some_and(|a| a.tool || has(&a.name, TOOLS)) || has(&p.name, TOOLS) }

/// A part of Windows: in its folder, in the folder of its security, or a package that Windows brought and the Apps page does not list.
/// So is what Windows does not say the place of.
fn windows(p: &Proc, listed: bool, at: &Place) -> bool {
    if p.path.is_empty() { return true; }
    let package = p.path.to_lowercase().split_once(r"\windowsapps\").map(|(_, rest)| rest.to_string());
    within(&p.path, &at.windows) || within(&p.path, &format!(r"{}\Microsoft\Windows Defender", at.program_data))
        || !listed && package.is_some_and(|n| n.starts_with("microsoft"))
}

/// The machine that Linux runs in has no program file.
fn linux(p: &Proc) -> bool { p.path.is_empty() && p.name.to_lowercase().starts_with("vmmem") }

fn life(p: &Proc, at: &Place) -> bool { p.path.eq_ignore_ascii_case(&at.life) || within(&p.path, &at.life_home) }

fn shell(p: &Proc) -> bool { p.name.eq_ignore_ascii_case("explorer.exe") || p.path.to_lowercase().ends_with(r"\explorer.exe") }

/// A small program that others start for a job, such as the one that cuts a film: a tool, or one that no list knows.
fn helper(p: &Proc, app: Option<&Entry>) -> bool { !p.path.is_empty() && app.map_or(!shell(p) && !p.name.eq_ignore_ascii_case(WEBVIEW), |a| a.tool) }

/// What started a process, and what started that, the nearest first. A number can be in use again: a parent that is younger than its
/// child is another program. There are never more than all processes, so a ring ends too.
fn above<'a>(p: &'a Proc, by: &HashMap<u32, &'a Proc>) -> impl Iterator<Item = &'a Proc> {
    std::iter::successors(Some(p), move |p| by.get(&p.parent).copied().filter(|q| q.id.1 <= p.id.1 && q.id.0 != p.id.0)).skip(1).take(by.len())
}

/// May this process be ended with the button? Only a program of an app on the Apps page that is no tool, for the one who is signed in,
/// and without admin rights. The web pages inside an app go with it. Any doubt is a no.
pub fn may_end(p: &Proc, app: Option<&Entry>, at: &Place) -> bool {
    let Some(app) = app else { return false };
    p.id.0 > 4 && p.id.1 != 0 && p.who == Who::Mine && p.session != 0 && p.session == at.session
        && !at.windows.is_empty() && !at.life.is_empty()
        && !p.path.is_empty() && p.path.get(1..3) == Some(r":\") && !p.path.contains(r"\..\")
        && !shell(p) && !windows(p, true, at) && !life(p, at) && !tool(p, Some(app))
        && ![&app.name, &app.publisher, &p.path].iter().any(|t| has(t, KEEPS_WATCH))
        && at.only.as_ref().is_none_or(|o| within(&p.path, o))
}

/// May it be ended after a question, with the rights that takes? All but Windows, its security, the drivers, the Explorer and Life OS, which has a way
/// of its own out. The rights are looked at apart (`Row::part`).
pub fn may_kill(p: &Proc, app: Option<&Entry>, at: &Place) -> bool {
    p.id.0 > 4 && p.id.1 != 0 && !at.windows.is_empty() && !at.life.is_empty()
        && p.path.get(1..3) == Some(r":\") && !p.path.contains(r"\..\") && !shell(p) && !windows(p, app.is_some(), at) && !life(p, at)
        && !has(&p.path, KEEPS_WATCH) && app.is_none_or(|a| !has(&a.name, KEEPS_WATCH) && !has(&a.publisher, KEEPS_WATCH))
        && at.only.as_ref().is_none_or(|o| within(&p.path, o))
}

/// Which row a process belongs to: its key, its name, its app, and what kind it is.
struct Home<'a> { key: String, name: String, app: Option<&'a Entry>, kind: Kind }

fn home<'a>(p: &Proc, by: &HashMap<u32, &Proc>, find: &dyn Fn(&str) -> Option<&'a Entry>, at: &Place, called: &dyn Fn(&str) -> String, deep: u8) -> Home<'a> {
    let of = |key: &str, name: &str, kind| Home { key: key.into(), name: name.into(), app: None, kind };
    let parent = above(p, by).next().filter(|_| deep < 8);
    if linux(p) { return of("linux", "Linux", Kind::Other); }
    if life(p, at) { return of("life", "Life OS", Kind::Life); }
    // The web pages inside an app run in a program of their own.
    if p.name.eq_ignore_ascii_case(WEBVIEW) && let Some(q) = parent { return home(q, by, find, at, called, deep + 1); }
    let app = find(&p.path);
    // The helpers of Life OS, and the helpers of those, however deep. An app it opened stays that app, with its own helpers.
    if helper(p, app) && above(p, by).find(|q| life(q, at) || !helper(q, find(&q.path))).is_some_and(|q| life(q, at)) { return of("life", "Life OS", Kind::Life); }
    if windows(p, app.is_some(), at) { return of("windows", "Windows", Kind::Windows); }
    if let Some(a) = app { return Home { key: a.id.clone(), name: a.name.clone(), app, kind: Kind::App }; }
    let name = called(&p.path);
    Home { key: format!("x:{}", name.to_lowercase()), name, app: None, kind: Kind::Other }
}

/// Where the icon of a row comes from that is no program of its own processes: Life OS with all it started, and Linux.
fn source(kind: Kind, name: &str, at: &Place) -> Vec<String> {
    match kind {
        Kind::Life => vec![at.life.clone()],
        Kind::Other if name == "Linux" => vec![format!(r"{}\Program Files\WSL\wsl.exe", at.windows.get(..2).unwrap_or("C:")), format!(r"{}\System32\wsl.exe", at.windows)],
        _ => vec![],
    }
}

/// All processes of one app are one row, and all of Windows is one. `find` gives the app of a path, and `called` the name of a program
/// that no list knows.
pub fn rows<'a>(procs: &[Proc], find: &dyn Fn(&str) -> Option<&'a Entry>, at: &Place, called: &dyn Fn(&str) -> String) -> Vec<Row> {
    let by: HashMap<u32, &Proc> = procs.iter().map(|p| (p.id.0, p)).collect();
    let mut out: Vec<Row> = Vec::new();
    let mut place: HashMap<String, usize> = HashMap::new();
    for p in procs.iter().filter(|p| p.id.0 != 0) {
        let h = home(p, &by, find, at, called, 0);
        // What runs for the whole computer, or with admin rights, cannot be ended from here: a row of its own, so the rest can.
        let part = match (h.kind, p.session, p.who) {
            (Kind::Windows | Kind::Life, ..) => "",
            _ if h.key == "linux" => "",
            (_, 0, _) => "service",
            (_, _, Who::Mine) => "",
            _ => "admin",
        };
        let key = if part.is_empty() { h.key } else { format!("{} ({part})", h.key) };
        // Nor what runs in a tool. What the Explorer or Life OS opened is an app again, whatever started those two.
        let end = h.kind == Kind::App && may_end(p, h.app, at) && !above(p, &by).take_while(|q| !shell(q) && !life(q, at)).any(|q| tool(q, find(&q.path)));
        let kill = matches!(h.kind, Kind::App | Kind::Other) && may_kill(p, h.app, at);
        let i = *place.entry(key.clone()).or_insert_with(|| {
            let linux = key == "linux";
            let keeps = [Some(h.name.as_str()), h.app.map(|a| a.publisher.as_str())].into_iter().flatten().any(|t| has(t, KEEPS_WATCH));
            let real = h.kind == Kind::Life || linux || h.kind == Kind::App && part != "service" && !keeps;
            out.push(Row { real, key, app: h.app.map(|a| a.id.clone()), icon: None, from: source(h.kind, &h.name, at), name: h.name, kind: h.kind, part, tool: h.app.is_some_and(|a| a.tool), cpu: 0.0, mem: 0, disk: 0, gpu: 0.0, count: 0, end, kill: kill && part.is_empty(), admin: kill && !part.is_empty(), asked: None, ends: 0, window: false, ids: vec![], paths: vec![] });
            out.len() - 1
        });
        let r = &mut out[i];
        r.cpu += p.cpu;
        r.mem += p.mem;
        r.disk += p.disk;
        r.gpu += p.gpu;
        r.count += 1;
        r.end &= end;
        r.kill &= kill;
        r.admin &= kill;
        if matches!(h.kind, Kind::App | Kind::Other) && !p.path.is_empty() && !p.name.eq_ignore_ascii_case(WEBVIEW) && !r.from.contains(&p.path) && (r.from.len() < 6 || p.window) {
            if p.window && !r.window { r.from.insert(0, p.path.clone()) } else { r.from.push(p.path.clone()) }
        }
        r.window |= p.window;
        r.real |= p.window && h.kind != Kind::Windows; // what no list knows, or keeps watch, is an app once it has a window
        r.ids.push(p.id);
        r.paths.push(p.path.clone());
    }
    out
}

/// What Windows is made of now, one row for each of its programs.
pub fn parts<'a>(procs: &[Proc], find: &dyn Fn(&str) -> Option<&'a Entry>, at: &Place, called: &dyn Fn(&str) -> String) -> Vec<Row> {
    let by: HashMap<u32, &Proc> = procs.iter().map(|p| (p.id.0, p)).collect();
    let mut all: HashMap<String, Row> = HashMap::new();
    for p in procs.iter().filter(|p| p.id.0 != 0 && home(p, &by, find, at, called, 0).kind == Kind::Windows) {
        let name = if p.path.is_empty() || p.name.eq_ignore_ascii_case(WEBVIEW) { p.name.trim_end_matches(".exe").to_string() } else { called(&p.path) };
        let r = all.entry(name.to_lowercase()).or_insert_with(|| Row { key: format!("w:{}", name.to_lowercase()), name, ..Row::empty(Kind::Windows) });
        (r.cpu, r.mem, r.disk, r.gpu, r.count) = (r.cpu + p.cpu, r.mem + p.mem, r.disk + p.disk, r.gpu + p.gpu, r.count + 1);
    }
    all.into_values().filter(|r| !small(r) || r.mem >= 5 * MB).collect()
}

/// Who uses how much, in three parts: the apps on the page, Windows, and all that runs behind them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Sum { pub cpu: f64, pub mem: u64, pub disk: u64, pub gpu: f64, pub count: usize }
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Sums { pub apps: Sum, pub windows: Sum, pub back: Sum }

/// `used`: all the memory that is taken. What no program says is its own, such as the drivers, counts to Windows.
pub fn sums(rows: &[Row], used: u64) -> Sums {
    let mut s = Sums::default();
    for r in rows {
        let to = if r.kind == Kind::Windows { &mut s.windows } else if r.real { &mut s.apps } else { &mut s.back };
        *to = Sum { cpu: to.cpu + r.cpu, mem: to.mem + r.mem, disk: to.disk + r.disk, gpu: to.gpu + r.gpu, count: to.count + r.count };
    }
    s.windows.mem = s.windows.mem.max(used.saturating_sub(s.apps.mem + s.back.mem));
    s
}

/// What runs behind the apps: services, helpers and drivers.
pub fn back(rows: &[Row]) -> Vec<Row> { rows.iter().filter(|r| !r.real && r.kind != Kind::Windows && (r.mem >= 2 * MB || !small(r))).cloned().collect() }

/// Gives each row its button. Only an app with a window can be asked to close. One that was asked and still runs keeps the button, also
/// when it closed no more than its window. `asked`: how many ms ago, and what was in the row then.
pub fn offer<'a>(rows: &mut [Row], asked: impl Fn(&str) -> Option<(u64, &'a [Id])>) {
    for r in rows {
        let was = asked(&r.key).map(|(ms, ids)| (ms, r.ids.iter().filter(|id| ids.contains(id)).count())).filter(|(_, n)| *n > 0);
        (r.asked, r.ends) = (was.map(|w| w.0), was.map_or(0, |w| w.1));
        r.end &= r.window || was.is_some();
    }
}

const MB: u64 = 1 << 20;

/// Too small to be worth a look.
pub fn small(r: &Row) -> bool { r.cpu < 1.0 && r.gpu < 1.0 && r.mem < 50 * MB && r.disk < MB }

/// The rows the page can need: the first real apps of each way to sort, and those that were asked to close. Windows with its
/// services, drivers and what only runs in the background is not among them: `parts` and `back` have those.
pub fn top(mut all: Vec<Row>) -> Vec<Row> {
    const EACH: usize = 40;
    let mut keep: Vec<bool> = all.iter().map(|r| r.asked.is_some()).collect();
    let ways: [fn(&Row) -> f64; 4] = [|r| r.mem as f64, |r| r.cpu, |r| r.disk as f64, |r| r.gpu];
    for way in ways {
        let mut order: Vec<usize> = (0..all.len()).filter(|&i| all[i].real && !small(&all[i])).collect();
        order.sort_by(|&a, &b| way(&all[b]).total_cmp(&way(&all[a])).then(all[b].mem.cmp(&all[a].mem)));
        for i in order.into_iter().take(EACH) { keep[i] = true; }
    }
    let mut i = 0;
    all.retain(|_| { i += 1; keep[i - 1] });
    all
}

/// `pid_1234_luid_0x0_0xD1B5_phys_0_eng_3_engtype_3D`: the process, and the engine it used.
pub fn engine(instance: &str) -> Option<(u32, &str)> {
    let (pid, rest) = instance.strip_prefix("pid_")?.split_once('_')?;
    Some((pid.parse().ok()?, rest.split("_engtype_").next()?))
}

/// How busy the graphics chip is, whole and for each process: the busiest of its engines, as Windows counts it.
pub fn graphics(used: &[(String, f64)]) -> (f64, HashMap<u32, f64>) {
    let (mut engines, mut each) = (HashMap::<&str, f64>::new(), HashMap::<(u32, &str), f64>::new());
    for (name, v) in used {
        let Some((pid, e)) = engine(name) else { continue };
        if !v.is_finite() { continue; }
        *engines.entry(e).or_default() += v;
        *each.entry((pid, e)).or_default() += v;
    }
    let mut by: HashMap<u32, f64> = HashMap::new();
    for ((pid, _), v) in each { let m = by.entry(pid).or_default(); *m = m.max(v.min(100.0)); }
    (engines.into_values().fold(0.0, f64::max).min(100.0), by)
}

/// The same process again, not another one that got its number: by number and start.
pub fn same(asked: &[Id], now: &[Proc]) -> Vec<Id> { asked.iter().filter(|id| now.iter().any(|p| p.id == **id)).copied().collect() }

/// A name of a chip without its signs: "AMD Ryzen 7 7840U w/ Radeon 780M Graphics" is "AMD Ryzen 7 7840U".
pub fn chip(name: &str) -> String {
    let plain = ["(R)", "(TM)", "(r)", "(tm)", "®", "™"].iter().fold(name.to_string(), |n, s| n.replace(s, ""));
    let cut = [" w/ ", " with ", " @ ", " CPU"].iter().filter_map(|s| plain.find(s)).min().unwrap_or(plain.len());
    plain[..cut].split_whitespace().filter(|w| !w.ends_with("-Core") && *w != "Processor").collect::<Vec<_>>().join(" ")
}

/// The warmest place Windows names, in degrees. It counts in tenths of a kelvin. What no laptop can have is no answer.
pub fn warmest(all: &[(String, f64)]) -> Option<f64> {
    all.iter().map(|(_, v)| v / 10.0 - 273.15).filter(|t| (1.0..=120.0).contains(t)).reduce(f64::max)
}

/// Some laptops give one made-up temperature for ever. It counts only once it was seen to change.
pub struct Heat { pub first: Option<f64>, pub moved: bool }
impl Heat {
    pub fn moves(&mut self, t: f64) -> bool {
        self.moved |= *self.first.get_or_insert(t) != t;
        self.moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::find::row_of;

    fn at() -> Place {
        Place { windows: r"C:\Windows".into(), program_data: r"C:\ProgramData".into(), life: r"C:\Users\test\AppData\Local\Life OS\life-os.exe".into(), life_home: r"C:\Users\test\AppData\Local\LifeOSDesktop".into(), session: 1, only: None }
    }
    fn app(id: &str, name: &str, dir: &str) -> Entry {
        let mut e = Entry::default();
        (e.id, e.name, e.dir) = (id.into(), name.into(), dir.into());
        e
    }
    fn apps() -> Vec<Entry> {
        let mut cut = app("t:cut", "Cutter", r"C:\Program Files\Cutter");
        cut.tool = true;
        vec![
            app("m64:Web", "Webby", r"C:\Program Files\Webby"), app("u:Chat", "Chatter", r"C:\Users\test\AppData\Local\Chatter"), app("s:Notes_1", "Notes", r"C:\Program Files\WindowsApps\Maker.Notes_1.0_x64__abc"),
            app("m64:Lib", "Game Library", r"C:\Games\Library"), app("m64:Tiles", "Tiles", r"C:\Games\Library\steamapps\common\Tiles"), cut,
        ]
    }
    fn proc(pid: u32, parent: u32, path: &str) -> Proc {
        Proc { id: (pid, 1000 + pid as i64), parent, session: 1, name: path.rsplit('\\').next().unwrap().into(), path: path.into(), who: Who::Mine, cpu: 1.0, mem: 100 * MB, disk: 10, gpu: 0.5, window: true }
    }
    const WEB: &str = r"C:\Program Files\Webby\Application\webby.exe";
    const LIFE: &str = r"C:\Users\test\AppData\Local\Life OS\life-os.exe";
    const VIEW: &str = r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\1.0\msedgewebview2.exe";
    fn named(p: &str) -> String { p.rsplit('\\').next().unwrap().trim_end_matches(".exe").to_string() }
    fn all(procs: &[Proc]) -> Vec<Row> { let l = apps(); rows(procs, &|p| row_of(p, &l), &at(), &named) }
    fn keys(r: &[Row]) -> Vec<&str> { r.iter().map(|r| r.key.as_str()).collect() }

    #[test]
    fn a_temperature_counts_once_it_moves() {
        let zone = |v: f64| (r"\_TZ.TZ01".to_string(), v);
        assert_eq!(warmest(&[zone(0.0)]), None);
        assert_eq!(warmest(&[]), None);
        let t = warmest(&[zone(3010.0), zone(3262.0), zone(0.0)]).unwrap();
        assert!((t - 53.05).abs() < 0.01, "{t}");
        let mut h = Heat { first: None, moved: false };
        assert!(!h.moves(27.85) && !h.moves(27.85));
        assert!(h.moves(28.05) && h.moves(27.85));
    }

    #[test]
    fn each_row_knows_where_its_icon_can_come_from() {
        let helper = r"C:\Users\test\AppData\Local\Chatter\bin\crash.exe";
        let mut quiet = proc(11, 10, helper);
        quiet.window = false;
        let mut service = proc(12, 1, r"C:\Program Files\Maker\sync.exe");
        (service.session, service.who, service.window) = (0, Who::Unknown, false);
        let mut linux = proc(13, 1, "vmmemWSL");
        linux.path.clear();
        let r = all(&[quiet, proc(10, 1, r"C:\Users\test\AppData\Local\Chatter\chat.exe"), service, linux, proc(14, 1, LIFE), proc(15, 14, r"C:\Users\test\AppData\Local\LifeOSDesktop\tools\cut.exe"), proc(16, 10, VIEW), proc(17, 1, r"C:\Windows\System32\svchost.exe")]);
        let of = |key: &str| r.iter().find(|r| r.key == key).unwrap().from.clone();
        assert_eq!(of("u:Chat"), [r"C:\Users\test\AppData\Local\Chatter\chat.exe", helper], "the one with a window first, and no web page inside it");
        assert_eq!(of("x:sync (service)"), [r"C:\Program Files\Maker\sync.exe"], "a program no list knows has its own");
        assert_eq!(of("life"), [LIFE], "never one of its helpers");
        assert!(of("linux").iter().all(|p| p.ends_with(r"\wsl.exe")) && of("windows").is_empty());
        assert!(!serde_json::to_string(&r).unwrap().contains(".exe"), "no path goes to the page");
    }

    #[test]
    fn a_browser_with_thirty_processes_is_one_row() {
        let procs: Vec<Proc> = (0..30).map(|i| proc(100 + i, if i == 0 { 9 } else { 100 }, WEB)).collect();
        let got = all(&procs);
        assert_eq!((got.len(), got[0].name.as_str(), got[0].count, got[0].mem, got[0].end), (1, "Webby", 30, 3000 * MB, true));
        assert!((got[0].cpu - 30.0).abs() < 1e-9 && got[0].ids.len() == 30);
    }

    #[test]
    fn windows_is_one_row_with_all_its_parts() {
        let mut quiet = proc(4, 0, "");
        quiet.name = "System".into();
        let got = all(&[
            quiet, proc(20, 4, r"C:\Windows\System32\svchost.exe"), proc(21, 4, r"c:\windows\explorer.exe"), proc(22, 4, r"C:\ProgramData\Microsoft\Windows Defender\Platform\4.18\MsMpEng.exe"),
            proc(23, 21, r"C:\Program Files\WindowsApps\MicrosoftWindows.Client.WebExperience_1_x64__cw5n1h2txyewy\Dashboard\Widgets.exe"), proc(24, 23, VIEW),
        ]);
        assert_eq!((keys(&got), got[0].count, got[0].end), (vec!["windows"], 6, false));
    }

    #[test]
    fn a_program_goes_to_the_app_it_belongs_to() {
        let mut service = proc(40, 4, r"C:\Games\Library\bin\libraryservice.exe");
        (service.session, service.who) = (0, Who::Other);
        let mut admin = proc(41, 30, r"C:\Games\Library\bin\setup.exe");
        admin.who = Who::Unknown;
        let mut vm = proc(42, 4, "");
        vm.name = "vmmemWSL".into();
        let got = all(&[
            proc(30, 9, r"C:\Games\Library\library.exe"), proc(31, 30, r"C:\Games\Library\steamapps\common\Tiles\tiles.exe"), proc(32, 30, VIEW), service, admin, vm,
            proc(50, 9, r"C:\Tools\Plain\plain.exe"), proc(51, 9, r"C:\Program Files\WindowsApps\Maker.Notes_1.0_x64__abc\Notes.exe"),
        ]);
        assert_eq!(keys(&got), ["m64:Lib", "m64:Tiles", "m64:Lib (service)", "m64:Lib (admin)", "linux", "x:plain", "s:Notes_1"]);
        assert_eq!(got.iter().map(|r| r.end).collect::<Vec<_>>(), [true, true, false, false, false, false, true]);
        assert_eq!((got[0].count, got[2].name.as_str(), got[2].part, got[5].name.as_str()), (2, "Game Library", "service", "plain"));
    }

    #[test]
    fn life_os_and_what_it_starts_have_no_button() {
        let got = all(&[proc(60, 9, LIFE), proc(61, 60, LIFE), proc(62, 61, VIEW), proc(63, 62, VIEW), proc(64, 60, r"C:\Program Files\Cutter\bin\cutter.exe"), proc(65, 60, r"C:\Windows\System32\cmd.exe"),
            proc(66, 60, r"C:\Users\test\AppData\Local\LifeOSDesktop\tools\helper.exe"), proc(67, 60, WEB)]);
        assert_eq!(keys(&got), ["life", "m64:Web"]); // an app that Life OS opened stays that app
        assert_eq!((got[0].count, got[0].end, got[0].kind, got[1].end), (7, false, Kind::Life, true));
        // The number of Life OS belongs to an older program now: its child is no helper.
        let mut old = proc(61, 60, r"C:\Program Files\Cutter\bin\cutter.exe");
        old.id.1 = 5;
        assert_eq!(keys(&all(&[proc(60, 9, LIFE), old])), ["life", "t:cut"]);
    }

    #[test]
    fn a_helper_of_a_helper_is_life_os_too() {
        const CUT: &str = r"C:\Program Files\Cutter\bin\cutter.exe";
        let deep = |i: u32| proc(70 + i, if i == 0 { 60 } else { 69 + i }, if i % 2 == 0 { CUT } else { r"C:\Tools\sound.exe" });
        let got = all(&std::iter::once(proc(60, 9, LIFE)).chain((0..20).map(deep)).collect::<Vec<_>>());
        assert_eq!((keys(&got), got[0].count), (vec!["life"], 21));
        // An app in between has its own helpers.
        assert_eq!(keys(&all(&[proc(60, 9, LIFE), proc(67, 60, WEB), proc(68, 67, CUT)])), ["life", "m64:Web", "t:cut"]);
        // Two that say they started each other, in the same moment.
        let (mut a, mut b) = (proc(80, 81, CUT), proc(81, 80, CUT));
        (a.id.1, b.id.1) = (5, 5);
        assert_eq!(keys(&all(&[a, b])), ["t:cut"]);
    }

    #[test]
    fn only_an_own_app_may_be_ended() {
        let (a, l) = (at(), apps());
        let web = Some(&l[0]);
        let ok = proc(100, 9, WEB);
        assert!(may_end(&ok, web, &a));
        assert!(!may_end(&ok, None, &a)); // no list knows it
        let with = |f: &dyn Fn(&mut Proc)| { let mut p = ok.clone(); f(&mut p); may_end(&p, web, &a) };
        assert!(!with(&|p| p.who = Who::Admin) && !with(&|p| p.who = Who::Other) && !with(&|p| p.who = Who::Unknown));
        assert!(!with(&|p| p.session = 0) && !with(&|p| p.session = 2)); // a service, and somebody else
        assert!(!with(&|p| p.id.0 = 4) && !with(&|p| p.id.1 = 0) && !with(&|p| p.path.clear()));
        for bad in [
            r"C:\Windows\explorer.exe", r"c:\WINDOWS\system32\notepad.exe", r"D:\Tools\Explorer.EXE", r"C:\ProgramData\Microsoft\Windows Defender\x.exe", LIFE, r"C:\Users\test\AppData\Local\LifeOSDesktop\tools\x.exe",
            r"C:\Program Files\NVIDIA Corporation\NvContainer\nvcontainer.exe", r"C:\Program Files\AMD\CNext\CNext\RadeonSoftware.exe", r"C:\Program Files\Avast Software\Avast\AvastUI.exe", r"C:\Program Files\Realtek\Audio\x.exe",
            r"C:\Program Files\Webby\..\..\Windows\x.exe", r"\\server\share\x.exe", "webby.exe",
        ] {
            assert!(!with(&|p| { p.path = bad.into(); p.name = bad.rsplit('\\').next().unwrap().into(); }), "{bad}");
        }
        let kept = |name: &str, maker: &str| { let mut e = l[0].clone(); (e.name, e.publisher) = (name.into(), maker.into()); may_end(&ok, Some(&e), &a) };
        assert!(!kept("Malwarebytes", "") && !kept("Total Security", "") && !kept("Sound", "Intel(R) Corporation") && kept("Intelligent Notes", "Maker"));
        for tool in ["Git", "Python 3.13.1 (64-bit)", "Node.js", "Windows Terminal", "Claude", "Microsoft Visual Studio Code (User)", "IntelliJ IDEA"] { assert!(!kept(tool, ""), "{tool}"); }
        for fine in ["Code Vein", "Rust", "QR Code Maker", "Nodes"] { assert!(kept(fine, ""), "{fine}"); }
        for tool in ["git.exe", "git-remote-https.exe", "bash.exe", "node.exe", "python.exe", "pythonw.exe", "cargo.exe", "rustc.exe", "WindowsTerminal.exe", "OpenConsole.exe", "powershell.exe", "pwsh.exe", "cmd.exe", "claude.exe", "Code.exe"] { assert!(!with(&|p| p.name = tool.into()), "{tool}"); }
        let mut e = l[0].clone();
        e.tool = true;
        assert!(!may_end(&ok, Some(&e), &a));
        // A place that is not known yet is a doubt, and a test ends only what it made itself.
        assert!(!may_end(&ok, web, &Place::default()));
        assert!(!may_end(&ok, web, &Place { only: Some(r"C:\Temp\test".into()), ..at() }) && may_end(&ok, web, &Place { only: Some(r"C:\Program Files\Webby".into()), ..at() }));
    }

    #[test]
    fn one_process_that_must_stay_takes_the_button_away() {
        let l = vec![app("m64:Web", "Webby", r"C:\Program Files\Webby")];
        let got = rows(&[proc(100, 9, WEB), proc(101, 100, r"C:\Program Files\Webby\drivers\x.exe")], &|p| row_of(p, &l), &at(), &named);
        assert_eq!((got.len(), got[0].count, got[0].end), (1, 2, false));
    }

    #[test]
    fn what_runs_in_a_tool_has_no_button() {
        const SHELL: &str = r"C:\Program Files\Git\usr\bin\bash.exe";
        let end = |procs: &[Proc]| all(procs).iter().find(|r| r.key == "m64:Web").unwrap().end;
        let plain = r"C:\Tools\Plain\plain.exe";
        assert!(end(&[proc(9, 4, plain), proc(100, 9, WEB)]));
        assert!(!end(&[proc(9, 4, SHELL), proc(100, 9, WEB)]) && !end(&[proc(9, 4, r"C:\Program Files\Cutter\cutter.exe"), proc(100, 9, WEB)]));
        assert!(!end(&[proc(9, 4, SHELL), proc(10, 9, plain), proc(11, 10, plain), proc(100, 11, WEB)])); // however deep
        // A tool started the Explorer again, or Life OS: what these two open is no work of the tool.
        for opens in [r"C:\Windows\explorer.exe", LIFE] { assert!(end(&[proc(9, 4, SHELL), proc(10, 9, opens), proc(100, 10, WEB)]), "{opens}"); }
    }

    #[test]
    fn only_an_app_with_a_window_has_a_button() {
        let (mut front, mut back) = (proc(100, 9, WEB), proc(101, 100, WEB));
        back.window = false;
        let see = |procs: &[Proc], asked: Option<Vec<Id>>| { let mut r = all(procs); offer(&mut r, |_| asked.as_ref().map(|ids| (900, ids.as_slice()))); (r[0].end, r[0].asked, r[0].ends) };
        assert_eq!(see(&[front.clone(), back.clone()], None), (true, None, 0));
        front.window = false;
        let quiet = [front, back];
        assert_eq!(see(&quiet, None), (false, None, 0));
        // It was asked when it had a window, and closed only that: it can be forced, and so many programs end.
        assert_eq!(see(&quiet, Some(vec![(100, 1100), (7, 7)])), (true, Some(900), 1));
        // All that was asked is gone. What runs now was never asked.
        assert_eq!(see(&quiet, Some(vec![(100, 5)])), (false, None, 0));
    }

    #[test]
    fn only_the_large_rows_go_to_the_page() {
        let row = |key: &str, cpu: f64, mb: u64, disk: u64, gpu: f64| Row { real: key != "service", key: key.into(), name: key.into(), cpu, mem: mb * MB, disk, gpu, count: 1, end: true, window: true, ..Row::empty(Kind::App) };
        let mut all = vec![row("quiet", 0.9, 49, 0, 0.9), row("service", 9.0, 900, 0, 0.0), row("cpu", 1.0, 1, 0, 0.0), row("gpu", 0.0, 1, 0, 40.0), row("disk", 0.0, 1, 2 * MB, 0.0), row("closing", 0.0, 1, 0, 0.0)];
        all[5].asked = Some(10);
        assert_eq!(keys(&top(all)), ["cpu", "gpu", "disk", "closing"]);
        let many = top((0..60).map(|i| row(&i.to_string(), 0.0, 200 + i, 0, 0.0)).collect());
        assert_eq!((many.len(), many[0].key.as_str()), (40, "20")); // the largest forty
    }

    #[test]
    fn only_real_apps_are_shown() {
        let hide = |mut p: Proc| { p.window = false; p };
        let mut service = hide(proc(40, 4, r"C:\Games\Library\bin\libraryservice.exe"));
        service.session = 0;
        let mut l = apps();
        let mut sound = app("m64:Snd", "Realtek Audio Console", r"C:\Program Files\Snd");
        sound.publisher = "Realtek".into();
        l.push(sound);
        let shown = |procs: &[Proc]| top(rows(&procs.iter().cloned().map(|mut p| { p.mem = 500 * MB; p }).collect::<Vec<_>>(), &|p| row_of(p, &l), &at(), &named)).into_iter().map(|r| r.key).collect::<Vec<_>>();
        let (plain, snd) = (r"C:\Tools\Plain\plain.exe", r"C:\Program Files\Snd\snd.exe");
        assert_eq!(shown(&[proc(20, 4, r"C:\Windows\System32\svchost.exe"), service, hide(proc(41, 4, plain)), hide(proc(42, 4, snd)), hide(proc(43, 4, WEB))]), ["m64:Web"]); // an app may work without a window
        assert_eq!(shown(&[proc(41, 4, plain), proc(42, 4, snd)]), ["x:plain", "m64:Snd"]);
    }

    #[test]
    fn all_but_windows_its_guards_and_drivers_can_be_ended_after_a_question() {
        let hide = |mut p: Proc| { p.window = false; p };
        let mut service = hide(proc(40, 4, r"C:\Games\Library\bin\libraryservice.exe"));
        (service.session, service.who) = (0, Who::Unknown);
        let mut admin = proc(41, 4, r"C:\Program Files\Webby\up.exe");
        admin.who = Who::Admin;
        let got = all(&[
            hide(proc(30, 9, r"C:\Users\test\AppData\Local\Chatter\chat.exe")), service, admin, proc(31, 9, r"C:\Program Files\Cutter\cutter.exe"), hide(proc(32, 9, r"C:\Tools\Plain\plain.exe")),
            proc(33, 9, r"C:\Windows\System32\notepad.exe"), proc(34, 9, r"C:\Windows\explorer.exe"), hide(proc(35, 9, r"C:\Program Files\NVIDIA Corporation\x.exe")), proc(36, 9, LIFE), proc(37, 9, r"\\server\share\x.exe"),
        ]);
        let of = |key: &str| got.iter().find(|r| r.key == key).map(|r| (r.kill, r.admin)).unwrap_or_else(|| panic!("{key} in {:?}", keys(&got)));
        assert_eq!([of("u:Chat"), of("t:cut"), of("x:plain")], [(true, false); 3], "no window, a tool, and one that no list knows");
        assert_eq!([of("m64:Lib (service)"), of("m64:Web (admin)")], [(false, true); 2], "Windows wants an administrator");
        assert!(got.iter().filter(|r| ["windows", "life"].contains(&r.key.as_str()) || r.from.iter().any(|f| f.contains("NVIDIA") || f.starts_with(r"\\"))).all(|r| !r.kill && !r.admin));
        assert!(got.iter().find(|r| r.key == "m64:Web (admin)").unwrap().real, "an app with admin rights is an app all the same");
    }

    #[test]
    fn the_whole_is_apps_windows_and_the_rest() {
        let mut service = proc(40, 4, r"C:\Games\Library\bin\libraryservice.exe");
        (service.session, service.window) = (0, false);
        let procs = [proc(1, 9, WEB), service, proc(20, 4, r"C:\Windows\System32\svchost.exe"), proc(21, 4, r"C:\Windows\System32\svchost.exe"), proc(22, 4, r"C:\Windows\explorer.exe")];
        let (r, l) = (all(&procs), apps());
        let s = sums(&r, 1000 * MB);
        assert_eq!((s.apps.mem, s.back.mem, s.windows.mem, s.windows.count), (100 * MB, 100 * MB, 800 * MB, 3), "what no program has is Windows'");
        assert_eq!(sums(&r, 0).windows.mem, 300 * MB);
        assert_eq!(keys(&back(&r)), ["m64:Lib (service)"]);
        let mut p = parts(&procs, &|p| row_of(p, &l), &at(), &named);
        p.sort_by(|a, b| a.key.cmp(&b.key));
        assert_eq!(p.iter().map(|r| (r.name.as_str(), r.count, r.kill || r.end || r.admin)).collect::<Vec<_>>(), [("explorer", 1, false), ("svchost", 2, false)]);
    }

    #[test]
    fn graphics_are_the_busiest_engine() {
        let used = [("pid_7_luid_0x0_0xD1_phys_0_eng_0_engtype_3D", 30.0), ("pid_8_luid_0x0_0xD1_phys_0_eng_0_engtype_3D", 20.0), ("pid_7_luid_0x0_0xD1_phys_0_eng_5_engtype_VideoDecode", 40.0), ("pid_8_luid_0x0_0xD1_phys_0_eng_0_engtype_3D", f64::NAN), ("odd", 99.0)];
        let (whole, each) = graphics(&used.map(|(n, v)| (n.to_string(), v)));
        assert_eq!((whole, each[&7], each[&8]), (50.0, 40.0, 20.0));
    }

    #[test]
    fn a_number_in_use_again_is_another_process() {
        let now = [proc(100, 9, WEB), proc(101, 9, WEB)];
        assert_eq!(same(&[(100, 1100), (101, 5), (102, 1102)], &now), [(100, 1100)]);
    }

    #[test]
    fn a_chip_has_a_short_name() {
        assert_eq!(chip("AMD Ryzen 7 7840U w/ Radeon 780M Graphics     "), "AMD Ryzen 7 7840U");
        assert_eq!(chip("Intel(R) Core(TM) i7-9750H CPU @ 2.60GHz"), "Intel Core i7-9750H");
        assert_eq!(chip("AMD Radeon(TM) 780M"), "AMD Radeon 780M");
        assert_eq!(chip("AMD Ryzen 5 5600X 6-Core Processor"), "AMD Ryzen 5 5600X");
    }
}
