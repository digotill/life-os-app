//! The one finder behind Apps, Games and Playtime. It takes what Windows and the launchers list, adds the games nobody lists,
//! and gives each row its kind from what the row has, not from its name: a game, an app, a command line tool, a leftover, or a
//! part of something else, which does not show.
//!
//! Games nobody lists are found in three ways: a folder with games (`C:\Games` and the ones the user adds), a shortcut to a
//! program with a game engine beside it, and a game that ran once (`mine::seen`, and the list Windows' Game Bar keeps).
//!

use super::exe::{self, begins, key, within, words};
use super::installed::{own_folder, part, split, Entry, Open};
use super::mine::{Mine, Seen};
use crate::pc::files::{game_of, DESKTOP};
use std::path::{Path, PathBuf};

/// A shortcut of the Start menu or the desktop, and the program it opens.
#[derive(Debug, Clone)]
pub struct Link { words: String, name: String, pub file: PathBuf, target: String, window: bool, /** Windows Installer hides the program behind the app's product code */ product: String, /** it opens a script or a part of Windows: only the app with this very name has it */ odd: bool }

impl Link {
    /// None when it opens a page or a text.
    pub fn new(file: &Path, target: &str, args: &str) -> Option<Link> {
        let name = file.file_stem()?.to_string_lossy().into_owned();
        let low = target.to_lowercase();
        let script = [".bat", ".cmd", ".jar"].iter().any(|x| low.ends_with(x));
        if !low.ends_with(".exe") && !script || words(&name).contains("uninstall") { return None; }
        let odd = |odd: bool, target: String, window: bool, product: &str| Some(Link { words: key(&name), name: name.clone(), file: file.into(), target, window, product: product.into(), odd });
        let link = |target: String, window: bool, product: &str| odd(false, target, window, product);
        if let Some(at) = low.find(r"\windows\installer\{") { return link(target.into(), true, low[at + 19..].split('\\').next()?); }
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        if script || within(target, &root) { return odd(true, target.into(), true, ""); }
        // Discord and others start through their updater, which knows the newest version.
        if low.ends_with(r"\update.exe") && let Some(real) = args.split("--processStart").nth(1).and_then(|a| a.trim().trim_matches('"').split(['"', ' ']).next()) {
            return link(Path::new(target).with_file_name(real).to_string_lossy().into_owned(), true, "");
        }
        link(target.into(), exe::window(Path::new(target))?, "")
    }
}

/// What the finder looks at beside the lists. A test makes its own.
#[derive(Default)]
pub struct World {
    pub links: Vec<Link>,
    /// The folders the terminal looks in for a program.
    pub path: Vec<PathBuf>,
    /// Folders whose child folders are games. The flag: the user added it, so it may be one game itself.
    pub folders: Vec<(PathBuf, bool)>,
    pub seen: Vec<Seen>,
    /// The programs Windows' Game Bar knows as games on this computer.
    pub bar: Vec<String>,
    /// A made-up list: its programs are not on the disk, so they count as there.
    pub pretend: bool,
}

impl World {
    /// A made-up program is there unless its path says "Gone", and has a window unless it says "Console".
    fn there(&self, p: &str) -> bool { if self.pretend { !p.is_empty() && !p.contains("Gone") } else { Path::new(p).exists() } }
    fn window(&self, p: &str) -> Option<bool> { if self.pretend { self.there(p).then_some(!p.contains("Console")) } else { exe::window(Path::new(p)) } }
}

fn system(file: &str) -> String { format!(r"{}\System32\{file}", std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())) }

/// A tool runs in a terminal that stays open. The path is from this list, never from the page.
fn terminal(exe: &str) -> Option<Open> {
    (!exe.contains(['%', '"'])).then(|| Open { file: system("cmd.exe"), args: format!("/d /k \"\"{exe}\"\""), dir: std::env::var("USERPROFILE").unwrap_or_default() })
}

fn run(exe: &str) -> Open { Open { file: exe.into(), args: String::new(), dir: Path::new(exe).parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default() } }
pub fn address(url: String) -> Open { Open { file: url, ..Default::default() } }

/// A name for the row, the same after each start, without the path in it.
pub fn id_of(kind: char, path: &str) -> String {
    use sha2::Digest;
    let h = sha2::Sha256::digest(path.to_lowercase().as_bytes());
    format!("{kind}:{}", h[..8].iter().map(|b| format!("{b:02x}")).collect::<String>())
}

// ---- Launchers ----

pub fn steam_id(command: &str) -> Option<&str> {
    let n = command.split("steam://uninstall/").nth(1)?.trim_end_matches('"').trim();
    (!n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).then_some(n)
}

/// Programs that Steam sells and that are no games: Wallpaper Engine, Blender, OBS Studio, Lossless Scaling, Aseprite, SteamVR, Soundpad.
const STEAM_APPS: &[&str] = &["431960", "365670", "1905180", "993090", "431730", "250820", "629520"];
fn steam_app(e: &Entry) -> bool { steam_id(&e.command).is_some_and(|n| STEAM_APPS.contains(&n)) }

/// The Battle.net name of a game in its uninstall line, and the one that starts it.
const BLIZZARD: &[(&str, &str)] = &[
    ("s1", "S1"), ("s2", "S2"), ("wow", "WoW"), ("wow_classic", "WoWC"), ("prometheus", "Pro"), ("w3", "W3"), ("hs_beta", "WTCG"), ("heroes", "Hero"), ("diablo3", "D3"), ("osi", "OSI"), ("fenris", "Fen"),
    ("viper", "VIPR"), ("odin", "ODIN"), ("lazarus", "LAZR"), ("zeus", "ZEUS"), ("rtro", "RTRO"), ("wlby", "WLBY"), ("fore", "FORE"), ("auks", "AUKS"),
];

/// The value of `--name=value` in a command line, when it is only letters, digits, `_`, `-` and `.`.
fn option<'a>(command: &'a str, name: &str) -> Option<&'a str> {
    let v = command.split(&format!("--{name}=")).nth(1)?.split([' ', '"']).next()?;
    (!v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c))).then_some(v)
}

/// A game of a launcher: which one, and what starts it. `None` for the opener: its own program does.
fn launcher(e: &Entry, w: &World) -> Option<(&'static str, Option<Open>)> {
    if let Some(n) = steam_id(&e.command) { return Some(("steam", Some(address(format!("steam://rungameid/{n}"))))); }
    if !e.epic.is_empty() { return Some(("epic", Some(address(format!("com.epicgames.launcher://apps/{}?action=launch&silent=true", e.epic.replace(':', "%3A")))))); }
    if !e.from.is_empty() { return Some((e.from, e.open.clone())); } // read from the launcher's own list
    let sub = e.id.split_once(':').map_or("", |(_, s)| s);
    if let (Some(product), Some(line)) = (option(&e.command, "uninstall-product"), option(&e.command, "uninstall-patchline")) && !product.starts_with("riot") {
        return Some(("riot", Some(Open { file: split(&e.command).0, args: format!("--launch-product={product} --launch-patchline={line}"), dir: String::new() })));
    }
    if e.command.to_lowercase().contains("battle.net") && let Some(uid) = option(&e.command, "uid") && !["battle.net", "agent", "bna"].contains(&uid) {
        let code = BLIZZARD.iter().find(|(u, _)| uid.eq_ignore_ascii_case(u)).map(|(_, c)| c);
        return Some(("battlenet", code.map(|c| address(format!("battlenet://{c}")))));
    }
    if let Some(n) = sub.strip_prefix("Uplay Install ") && !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) { return Some(("ubisoft", Some(address(format!("uplay://launch/{n}/0"))))); }
    if e.publisher == "GOG.com" && let Some(n) = sub.strip_suffix("_is1") && n.bytes().all(|b| b.is_ascii_digit()) { return Some(("gog", gog_task(Path::new(&e.dir), n))); }
    if !e.dir.is_empty() && !w.pretend && Path::new(&e.dir).join(EA).is_file() { return Some(("ea", ea_task(Path::new(&e.dir)))); }
    None
}

/// GOG writes what starts a game beside it. GOG's games need no launcher.
fn gog_task(dir: &Path, id: &str) -> Option<Open> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join(format!("goggame-{id}.info"))).ok()?).ok()?;
    let t = v["playTasks"].as_array()?.iter().find(|t| t["isPrimary"].as_bool() == Some(true))?;
    let program = inside(dir, t["path"].as_str()?)?;
    let folder = t["workingDir"].as_str().filter(|d| !d.is_empty()).and_then(|d| inside(dir, d)).unwrap_or_else(|| program.parent().unwrap_or(dir).into());
    Some(Open { file: program.to_string_lossy().into_owned(), args: t["arguments"].as_str().unwrap_or_default().into(), dir: folder.to_string_lossy().into_owned() })
}

/// An add-on of a GOG game has an uninstall entry of its own.
fn gog_part(e: &Entry) -> bool {
    let Some(n) = e.id.split_once(':').and_then(|(_, s)| s.strip_suffix("_is1")) else { return false };
    let v: Option<serde_json::Value> = std::fs::read_to_string(Path::new(&e.dir).join(format!("goggame-{n}.info"))).ok().and_then(|t| serde_json::from_str(&t).ok());
    e.publisher == "GOG.com" && v.is_some_and(|v| v["rootGameId"].as_str().is_some_and(|r| r != n))
}

const EA: &str = r"__Installer\installerdata.xml";

/// `<filePath>[HKEY_LOCAL_MACHINE\...\Install Dir]game.exe</filePath>` of EA's file: the program, which asks for EA's app itself.
pub fn ea_task(dir: &Path) -> Option<Open> {
    let raw = std::fs::read(dir.join(EA)).ok()?;
    let text = if raw.starts_with(&[0xff, 0xfe]) { String::from_utf16_lossy(&raw[2..].chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>()) } else { String::from_utf8_lossy(&raw).into_owned() };
    text.split("<filePath>").skip(1).filter_map(|p| inside(dir, p.split("</filePath>").next()?.rsplit(']').next()?.trim())).find(|p| p.is_file() && !exe::helper(&p.to_string_lossy(), "")).map(|p| run(&p.to_string_lossy()))
}

/// A path written in a game's own file, only when it stays in the game's folder.
fn inside(dir: &Path, rel: &str) -> Option<PathBuf> {
    let rel = rel.replace('/', "\\");
    (!rel.is_empty() && !rel.contains("..") && !rel.contains(':') && !rel.starts_with('\\')).then(|| dir.join(rel))
}

/// `product_install_full_path: "C:/Riot Games/VALORANT/live"` of Riot's own file.
pub fn riot_dir(yaml: &str) -> Option<String> {
    let v = yaml.lines().find_map(|l| l.trim().strip_prefix("product_install_full_path:"))?.trim().trim_matches(['"', '\'']);
    (!v.is_empty()).then(|| v.replace('/', "\\"))
}

/// The folders of `X:\.GamingRoot`, where the Xbox app keeps its games: "RGBX", how many, then each name in UTF-16 with a zero at its end.
pub fn gaming_root(raw: &[u8]) -> Vec<String> {
    if raw.len() < 8 || &raw[..4] != b"RGBX" { return vec![]; }
    let many = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]).min(32) as usize;
    let text: Vec<u16> = raw[8..].chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
    text.split(|c| *c == 0).take(many).map(String::from_utf16_lossy).filter(|s| !s.is_empty() && !s.contains("..") && !s.contains(':')).collect()
}

// ---- Kinds ----

/// The folders in a program's path that are not its name: `bin`, `app-1.2.3`, `x64`.
pub fn home(path: &Path) -> Option<&Path> {
    path.ancestors().skip(1).find(|d| {
        let n = d.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
        !["bin", "cmd", "x64", "x86", "win64", "win32", "binaries", "scripts", "application", "current", "live", "shipping", "release"].contains(&n.as_str()) && !n.starts_with("app-") && !n.chars().all(|c| c.is_ascii_digit() || c == '.')
    })
}
fn folder_name(d: &Path) -> String { d.file_name().unwrap_or_default().to_string_lossy().into_owned() }

/// How well a shortcut belongs to an app, 0 for not at all. By its target first, so its name does not matter.
/// `names`: a shortcut with another app's exact name is that app's, so "Python 3.13" does not open "Python Launcher".
fn belongs(l: &Link, e: &Entry, own: bool, names: &[String]) -> i64 {
    let name = key(&e.name);
    let short = name.split_once(' ').filter(|(first, _)| words(&e.publisher).split(' ').next() == Some(*first)).map_or("", |(_, rest)| rest); // "OneDrive" for "Microsoft OneDrive"
    let same = l.words == name || l.words == short;
    if l.odd && !same { return 0; }
    let like = same || (begins(&name, &l.words) || begins(short, &l.words)) && !names.contains(&l.words);
    let mine = own && within(&l.target, &e.dir) || !l.product.is_empty() && e.id.to_lowercase().ends_with(&l.product)
        || !own && home(Path::new(&l.target)).is_some_and(|d| begins(&name, &key(&folder_name(d))));
    if !mine && !like { return 0; }
    if l.product.is_empty() && exe::helper(&l.target, &e.name) { return 0; }
    let side = ["readme", "help", "manual", "documentation", "website", "support", "settings", "config", "configuration", "console", "debug", "report", "safe mode", "cmd", "command prompt", "faq", "release notes"].iter().any(|s| l.words.contains(s) && !name.contains(s));
    let depth = if own && mine { l.target.trim_start_matches(&e.dir).matches('\\').count() as i64 } else { 1 };
    1000 + if l.window { 400 } else { 0 } + if same { 200 } else if like { 100 } else { 0 } + if mine { 150 } else { 0 } - if side { 250 } else { 0 } - 10 * depth.min(9)
}

/// The program an icon comes from, when it is the app itself.
fn icon_program(e: &Entry) -> Option<String> {
    let path = icon_file(&e.icon);
    (path.to_lowercase().ends_with(".exe") && !exe::helper(&path, &e.name)).then_some(path)
}
/// `"C:\x\app.exe",0` without its number.
pub fn icon_file(icon: &str) -> String { icon.rsplit_once(',').filter(|(_, n)| n.trim().parse::<i32>().is_ok()).map_or(icon, |(p, _)| p).trim().trim_matches('"').to_string() }

/// The program of a command line tool: a winget package, one the terminal finds, or one that uninstalls itself.
fn tool(e: &Entry, w: &World) -> Option<(PathBuf, bool)> {
    let name = key(&e.name);
    let package = e.dir.to_lowercase().contains(r"\winget\packages\");
    if package {
        let all = exe::programs(Path::new(&e.dir), 3);
        let best = [exe::main(&all, &e.name, false), exe::main(&all, &e.name, true)];
        let fits = |p: &PathBuf| key(&p.file_stem().unwrap_or_default().to_string_lossy()) == name;
        let [console, window] = best;
        return match (console, window) { (Some(c), Some(g)) if fits(&g) && !fits(&c) => Some((g, true)), (Some(c), _) => Some((c, false)), (None, g) => g.map(|g| (g, true)) };
    }
    let (un, own) = (split(&e.command).0, own_folder(&e.dir));
    w.path.iter().find_map(|p| {
        let text = p.to_string_lossy();
        let self_removes = || (within(&un, &text) && exe::window(Path::new(&un)) == Some(false) && !exe::helper(&un, &e.name)).then(|| PathBuf::from(&un));
        let exact = || Some(p.join(format!("{}.exe", name.replace(' ', "-")))).filter(|f| !name.is_empty() && exe::window(f) == Some(false));
        let whole = || (own && within(&text, &e.dir) || home(&p.join("x")).is_some_and(|d| begins(&name, &key(&folder_name(d))))).then(|| exe::main(&exe::programs(p, 0), &e.name, false)).flatten();
        self_removes().or_else(exact).or_else(whole)
    }).map(|p| (p, false))
}

/// Its uninstaller and its folder are both gone, the drive they were on is here, and no shortcut of it still opens.
fn gone(e: &Entry, w: &World, names: &[String]) -> bool {
    let un = split(&e.command).0;
    let here = |p: &str| w.pretend || Path::new(p).ancestors().last().is_some_and(|root| root.is_dir());
    let (dir, own) = (!e.dir.is_empty() && !w.there(&e.dir), Path::new(&un).is_absolute() && !within(&un, &std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())));
    // Steam and winget take away more than one app: there the folder alone says it.
    if steam_id(&e.command).is_some() || e.command.to_lowercase().starts_with("winget") { return dir && here(&e.dir); }
    let opens = || w.links.iter().any(|l| !l.odd && belongs(l, e, own_folder(&e.dir), names) > 0 && w.there(&l.target));
    own && !w.there(&un) && here(&un) && (dir && here(&e.dir) || e.dir.is_empty()) && !w.there(&icon_file(&e.icon)) && !opens()
}

/// Gives a row its kind and what opens it. False: a part of something else, which does not show.
fn sort(e: &mut Entry, w: &World, names: &[String]) -> bool {
    if !e.store.is_empty() {
        e.open = Some(Open { file: format!(r"{}\explorer.exe", std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())), args: format!(r"shell:AppsFolder\{}", e.store), dir: String::new() });
        return true;
    }
    if !w.pretend && gog_part(e) || steam_id(&e.command).is_some_and(|n| crate::games::steam_tool(n, &e.name)) { return false; }
    e.gone = gone(e, w, names);
    if e.gone { (e.open, e.game) = (None, launcher(e, w).is_some()); return true; }
    if let Some((from, open)) = launcher(e, w) {
        (e.from, e.game) = (from, !steam_app(e));
        if e.exe.is_empty() { e.exe = match &open { Some(o) if Path::new(&o.file).is_absolute() && from != "riot" => o.file.clone(), _ => program(e).unwrap_or_default() }; }
        e.open = open.or_else(|| (!e.exe.is_empty()).then(|| run(&e.exe)));
        return true;
    }
    let own = own_folder(&e.dir);
    let best = w.links.iter().map(|l| (belongs(l, e, own, names), l)).filter(|(n, _)| *n > 0).min_by(|(a, x), (b, y)| b.cmp(a).then_with(|| x.name.len().cmp(&y.name.len())).then_with(|| x.name.cmp(&y.name))).map(|(_, l)| l);
    let through = |l: &Link| Open { file: l.file.to_string_lossy().into_owned(), ..Default::default() };
    let icon = icon_program(e);
    if let Some(l) = best.filter(|l| l.window) { (e.open, e.exe) = (Some(through(l)), if l.odd { String::new() } else { l.target.clone() }); }
    else if let Some(p) = icon.clone().filter(|p| w.window(p) == Some(true)) { (e.open, e.exe) = (Some(run(&p)), p); }
    else if own && let Some(p) = exe::programs(Path::new(&e.dir), 0).iter().find(|p| p.window && !exe::helper(&p.path.to_string_lossy(), &e.name) && key(&p.path.file_stem().unwrap_or_default().to_string_lossy()).replace(' ', "") == key(&e.name).replace(' ', "")) { (e.open, e.exe) = (Some(run(&p.path.to_string_lossy())), p.path.to_string_lossy().into_owned()); }
    else if library(&e.dir) && let Some(p) = program(e) { (e.open, e.exe) = (Some(run(&p)), p); }
    else if let Some((p, window)) = best.map(|l| (PathBuf::from(&l.target), false)).or_else(|| icon.filter(|p| w.window(p) == Some(false)).map(|p| (p.into(), false))).or_else(|| tool(e, w)) {
        let p = p.to_string_lossy().into_owned();
        (e.tool, e.open, e.exe) = (!window, if window { Some(run(&p)) } else { terminal(&p) }, p);
    }
    if e.open.is_none() && !e.tool { return library(&e.dir); }
    e.game = library(&e.dir) || !e.tool && (played(&e.exe) || own && holds(&e.dir, w));
    true
}

/// The same folders that sort a screenshot under its game.
fn library(dir: &str) -> bool { !dir.is_empty() && game_of(&format!(r"{dir}\x.exe")) != DESKTOP }

/// A program that is a game by its name or by the engine beside it. Java alone is no game.
fn played(exe: &str) -> bool {
    !exe.is_empty() && !exe.to_lowercase().ends_with("javaw.exe") && (game_of(exe) != DESKTOP || exe::engine(Path::new(exe)))
}

/// What opens it is a launcher, and the game lies beside it: a program with a game's name, or one that ran and has an engine.
fn holds(dir: &str, w: &World) -> bool {
    let known = |f: &std::fs::DirEntry| { let n = f.file_name().to_string_lossy().to_lowercase(); n.strip_suffix(".exe").is_some_and(|s| s != "javaw" && game_of(s) != DESKTOP) };
    let files = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().take(400).collect::<Vec<_>>();
    files(Path::new(dir)).iter().any(|f| known(f) || f.file_type().is_ok_and(|t| t.is_dir()) && files(&f.path()).iter().any(known))
        || w.bar.iter().chain(w.seen.iter().map(|s| &s.exe)).any(|b| within(b, dir) && played(b))
}

fn program(e: &Entry) -> Option<String> { exe::main(&exe::programs(Path::new(&e.dir), 3), &e.name, true).map(|p| p.to_string_lossy().into_owned()) }

// ---- Games nobody lists ----

/// A row has this folder already, or one around it or in it.
fn taken<'a>(rows: impl IntoIterator<Item = &'a Entry>, dir: &str) -> bool { rows.into_iter().any(|r| !r.gone && !r.dir.is_empty() && own_folder(&r.dir) && (within(dir, &r.dir) || within(&r.dir, dir))) }

fn found(kind: char, from: &'static str, name: String, dir: &Path, program: &Path) -> Entry {
    let exe = program.to_string_lossy().into_owned();
    Entry {
        id: id_of(kind, &dir.to_string_lossy()), name, dir: dir.to_string_lossy().into_owned(), from, game: true, open: Some(run(&exe)),
        command: exe::uninstaller(dir).map(|p| format!("\"{}\"", p.display())).unwrap_or_default(), exe, ..Default::default()
    }
}

/// The name clips and playtime already use for it, else the folder's.
fn name_of(program: &Path, dir: &Path) -> String { let n = game_of(&program.to_string_lossy()); if n == DESKTOP { folder_name(dir) } else { n } }

/// The folder of a game and its name. A program that lies in Downloads or on the desktop has no folder of its own.
fn place(program: &Path) -> (Option<&Path>, String) {
    match home(program).filter(|d| own_folder(&d.to_string_lossy())) {
        Some(d) => (Some(d), name_of(program, d)),
        None => (None, program.file_stem().unwrap_or_default().to_string_lossy().into_owned()),
    }
}

fn in_folder(rows: &mut Vec<Entry>, folder: &Path, picked: bool) {
    for r in rows.iter_mut().filter(|r| !r.gone && !r.dir.is_empty() && within(&r.dir, &folder.to_string_lossy())) { r.game = true; }
    let mut below: Vec<PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().filter(|f| f.file_type().is_ok_and(|t| t.is_dir())).map(|f| f.path()).collect();
    below.sort();
    // A picked folder can be one game. A small program that lies beside the folders of games makes it none.
    if picked && let Some(p) = exe::main(&exe::programs(folder, 0), &folder_name(folder), true) {
        let sure = |p: &Path, d: &Path| played(&p.to_string_lossy()) || exe::fits(p, &folder_name(d));
        if sure(&p, folder) || !below.iter().any(|d| exe::main(&exe::programs(d, 3), &folder_name(d), true).is_some_and(|p| sure(&p, d))) {
            if !taken(&*rows, &folder.to_string_lossy()) { rows.push(found('f', "folder", name_of(&p, folder), folder, &p)); }
            return;
        }
    }
    for d in below {
        if taken(&*rows, &d.to_string_lossy()) { continue; }
        let Some(p) = exe::main(&exe::programs(&d, 3), &folder_name(&d), true) else { continue };
        let name = name_of(&p, &d);
        // Its entry is there but does not say where it is.
        if let Some(r) = rows.iter_mut().find(|r| r.dir.is_empty() && r.store.is_empty() && key(&r.name) == key(&name)) { (r.dir, r.game) = (d.to_string_lossy().into_owned(), true); continue; }
        rows.push(found('f', "folder", name, &d, &p));
    }
}

/// A game that ran, with its folder.
fn ran(rows: &mut Vec<Entry>, exe: &str, name: &str) {
    let p = Path::new(exe);
    if exe::window(p) != Some(true) || exe::helper(exe, name) || rows.iter().any(|r| r.exe.eq_ignore_ascii_case(exe)) { return; }
    let (dir, own) = place(p);
    if taken(&*rows, exe) || dir.is_some_and(|d| taken(&*rows, &d.to_string_lossy())) { return; }
    let name = if name.is_empty() { own } else { name.into() };
    rows.push(match dir { Some(d) => found('r', "seen", name, d, p), None => Entry { id: id_of('r', exe), name, from: "seen", game: true, exe: exe.into(), open: Some(run(exe)), ..Default::default() } });
}

/// Folders of Windows itself, and tools for people who write programs for it.
fn windows_own(target: &str) -> bool { let t = target.to_lowercase(); [r"\windows kits\", r"\program files\windows ", r"\program files (x86)\windows ", r"\internet explorer\", r"\common files\"].iter().any(|w| t.contains(w)) }

/// They start games and are none, also when they are in a folder with games.
const LAUNCHERS: &[&str] = &["steam", "epic games launcher", "battle net", "gog galaxy", "ubisoft connect", "ea app", "riot client", "rockstar games launcher", "itch", "playnite", "heroic"];
fn starts_games(e: &Entry) -> bool { LAUNCHERS.contains(&key(&e.name).as_str()) }

/// The shops whose own program is on this computer, in the words of `Entry::from`. Riot's has no row, but each of its games starts with it.
pub fn shops(rows: &[Entry]) -> Vec<&'static str> {
    const NAMES: &[(&str, &str)] = &[("steam", "steam"), ("epic", "epic games launcher"), ("gog", "gog galaxy"), ("ubisoft", "ubisoft connect"), ("ea", "ea app"), ("battlenet", "battle net"), ("xbox", "xbox")];
    let mut here: Vec<_> = NAMES.iter().filter(|(_, n)| rows.iter().any(|e| !e.gone && key(&e.name) == *n)).map(|(s, _)| *s).collect();
    if rows.iter().any(|e| e.from == "riot" && e.open.as_ref().is_some_and(|o| Path::new(&o.file).is_file())) { here.push("riot"); }
    here
}
/// The row of a game on the Games page: its shop, or "" for the other games. None when only a shop can start it and that shop is not here.
pub fn shelf(from: &'static str, here: &[&'static str]) -> Option<&'static str> {
    if here.contains(&from) { return Some(from); }
    matches!(from, "" | "folder" | "seen" | "gog" | "ea" | "xbox").then_some("") // these start without a shop's program
}

/// Every row. `lists` is what Windows, the Store and Epic say, `launchers` what the others know beside it.
pub fn rows(lists: Vec<Entry>, launchers: Vec<Entry>, w: &World) -> Vec<Entry> {
    let names: Vec<String> = lists.iter().map(|e| key(&e.name)).collect();
    let mut all: Vec<Entry> = lists.into_iter().filter_map(|mut e| sort(&mut e, w, &names).then_some(e)).collect();
    for mut e in launchers {
        // The launcher's own row has the folder its games are in, and owns none of them.
        let twice = all.iter().any(|r| !r.gone && steam_id(&r.command).is_some() && steam_id(&r.command) == steam_id(&e.command)) || taken(all.iter().filter(|r| !starts_games(r)), &e.dir);
        if !twice && sort(&mut e, w, &names) && !e.gone { all.push(e); }
    }
    for (f, picked) in &w.folders { in_folder(&mut all, f, *picked); }
    for s in &w.seen { ran(&mut all, &s.exe, &s.name); }
    for b in &w.bar { if !windows_own(b) { ran(&mut all, b, ""); } }
    // A program with a shortcut and no entry anywhere, such as Life OS itself.
    for l in &w.links {
        let Some(dir) = Path::new(&l.target).parent().map(|d| d.to_string_lossy().into_owned()) else { continue };
        if !l.window || l.odd || !l.product.is_empty() || exe::helper(&l.target, &l.name) || windows_own(&l.target) || part(&l.name, "") { continue; }
        // One that lies beside a listed program belongs to that app, such as IDLE to Python.
        let beside = |r: &Entry| own_folder(&dir) && Path::new(&r.exe).parent().is_some_and(|p| p.to_string_lossy().eq_ignore_ascii_case(&dir));
        if all.iter().any(|r| beside(r) || r.exe.eq_ignore_ascii_case(&l.target) || within(&l.target, &r.dir) && own_folder(&r.dir) || key(&r.name) == l.words) || !Path::new(&l.target).is_file() { continue; }
        all.push(Entry { id: id_of('l', &l.target), name: l.name.clone(), game: played(&l.target), exe: l.target.clone(), open: Some(Open { file: l.file.to_string_lossy().into_owned(), ..Default::default() }), dir: if own_folder(&dir) { dir } else { String::new() }, ..Default::default() });
    }
    // An app that is there twice, from the Store and with an entry of its own: the Store's is the one that updates.
    // "Python 3.12" and "Python 3.14.0 (64-bit)" are two apps.
    let store: Vec<String> = all.iter().filter(|e| !e.store.is_empty()).map(|e| e.name.clone()).collect();
    let twin = |a: &str, b: &str| key(a) == key(b) && match (exe::version(a), exe::version(b)) { (Some(a), Some(b)) => a == b, _ => true };
    all.retain(|e| !e.store.is_empty() || !store.iter().any(|s| twin(s, &e.name)));
    for e in &mut all { e.game &= !starts_games(e) && !steam_app(e); }
    all.sort_by_key(|e| e.name.to_lowercase());
    let mut once = std::collections::HashSet::new();
    all.retain(|e| once.insert(e.id.clone())); // the page needs each id once
    all
}

/// The rows with the user's choices: a game or not, hidden, taken out. They apply at once, without reading the computer again.
pub fn choose(rows: &[Entry], mine: &Mine) -> Vec<Entry> {
    rows.iter().filter(|e| !(e.gone && mine.out.contains(&key(&e.name)))).map(|e| {
        let k = key(&e.name);
        Entry { game: mine.games.contains(&k) || e.game && !mine.not.contains(&k), hidden: mine.hidden.contains(&k), ..e.clone() }
    }).collect()
}

// ---- The game in front ----

/// What playtime calls a row: the name its lines have had so far, the same as the clips.
pub fn called(e: &Entry) -> String {
    [format!(r"{}\x.exe", e.dir), e.exe.clone()].iter().map(|p| game_of(p)).find(|n| n != DESKTOP).unwrap_or_else(|| e.name.clone())
}

/// The row a running program belongs to: its own, or the one with the deepest folder around it.
pub fn row_of<'a>(exe: &str, rows: &'a [Entry]) -> Option<&'a Entry> {
    if exe.is_empty() { return None; } // a row can have no program
    rows.iter().filter(|r| r.exe.eq_ignore_ascii_case(exe) || own_folder(&r.dir) && within(exe, &r.dir)).max_by_key(|r| r.dir.len())
}

/// The first of the running programs that is a game on the list, in front or not. A helper in a game's folder may run all day.
pub fn runs(exes: &[String], rows: &[Entry]) -> Option<String> {
    exes.iter().filter(|e| !exe::helper(e, "")).find_map(|e| row_of(e, rows).filter(|r| r.game).map(called))
}

/// The game a running program belongs to, None when it is none. `rows` come from `choose`, `bar` from the Game Bar, `full`: it
/// fills the screen. The second value: nobody listed it, so remember it.
pub fn playing(exe: &str, rows: &[Entry], mine: &Mine, bar: &[String], full: bool) -> Option<(String, bool)> {
    if exe.is_empty() { return None; }
    let row = row_of(exe, rows);
    let known = game_of(exe);
    if mine.not.contains(&key(&known)) || row.is_some_and(|r| mine.not.contains(&key(&r.name))) { return None; }
    if known != DESKTOP { return Some((known, false)); }
    if let Some(r) = row { return r.game.then(|| (called(r), false)); }
    let new = exe::engine(Path::new(exe)) || full && bar.iter().any(|b| b.eq_ignore_ascii_case(exe)) && !windows_own(exe);
    let (_, name) = place(Path::new(exe));
    (new && !name.is_empty() && !exe::helper(exe, "") && !mine.not.contains(&key(&name))).then_some((name, true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::exe::{fake, tmp};
    use super::super::installed::{made_up, uninstall_lists};
    use super::super::win::pretend::{put, Place};
    use std::fs;

    /// A made-up computer: programs in a folder, entries in a registry place of their own.
    struct Pc { d: PathBuf, place: Place, world: World }

    impl Pc {
        fn new(name: &str) -> Pc { Pc { d: tmp(name), place: Place::new(name), world: World::default() } }
        fn at(&self, rel: &str) -> String { self.d.join(rel).to_string_lossy().into_owned() }
        fn exe(&self, rel: &str, window: bool) -> String { fake(&self.d.join(rel), window, 50).to_string_lossy().into_owned() }
        /// An uninstall entry: name, maker, folder, icon and uninstaller, as the app wrote them.
        fn entry(&self, sub: &str, name: &str, v: [&str; 4]) {
            let key = format!(r"{}\Machine\Uninstall\{sub}", self.place.0);
            put(&key, "DisplayName", name);
            for (n, v) in ["Publisher", "InstallLocation", "DisplayIcon", "UninstallString"].iter().zip(v) { if !v.is_empty() { put(&key, n, v); } }
        }
        fn link(&mut self, name: &str, target: &str, args: &str) { self.world.links.extend(Link::new(Path::new(&format!(r"C:\Start\{name}.lnk")), target, args)); }
        fn lists(&self) -> Vec<Entry> { uninstall_lists(made_up(&self.place.0)) }
        fn rows(&self) -> Vec<Entry> { rows(self.lists(), vec![], &self.world) }
    }
    impl Drop for Pc { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.d); } }

    fn row<'a>(all: &'a [Entry], name: &str) -> &'a Entry { all.iter().find(|e| e.name == name).unwrap_or_else(|| panic!("no {name} in {:?}", all.iter().map(|e| &e.name).collect::<Vec<_>>())) }
    fn file(e: &Entry) -> &str { &e.open.as_ref().unwrap_or_else(|| panic!("{} has nothing to open", e.name)).file }

    /// The list of the laptop, made up again: each row gets the kind it should have.
    #[test]
    fn each_row_gets_its_kind_from_what_it_has() {
        let mut pc = Pc::new("kinds");
        let msi = |n: u8| format!("MsiExec.exe /X{{A23B657D-838B-4C9B-8F9D-386E50C1A7{n:02}}}");
        // Apps.
        let (bash, gui, prompt, un) = (pc.exe(r"Git\git-bash.exe", true), pc.exe(r"Git\cmd\git-gui.exe", true), pc.exe(r"Git\git-cmd.exe", true), pc.exe(r"Git\unins001.exe", true));
        pc.exe(r"Git\cmd\git.exe", false);
        pc.entry("Git_is1", "Git", ["The Git Development Community", &pc.at("Git"), &pc.at(r"Git\git.ico"), &format!("\"{un}\"")]);
        for (n, t) in [("Git GUI", &gui), ("Git CMD", &prompt), ("Git Bash", &bash)] { pc.link(n, t, ""); }
        let updater = pc.exe(r"Discord\Update.exe", true);
        pc.exe(r"Discord\app-1.0.9\Discord.exe", true);
        pc.entry("Discord", "Discord", ["Discord Inc.", &pc.at("Discord"), &pc.at(r"Discord\app.ico"), &format!("{updater} --uninstall")]);
        pc.link("Discord", &updater, "--processStart Discord.exe");
        let (drive, setup) = (pc.exe(r"OneDrive\OneDrive.exe", true), pc.exe(r"OneDrive\24.1\OneDriveSetup.exe", true));
        pc.entry("OneDriveSetup.exe", "Microsoft OneDrive", ["Microsoft Corporation", "", &format!("{setup},-101"), &format!("{setup} /uninstall")]);
        pc.link("OneDrive", &drive, "");
        let zip = pc.exe(r"7-Zip\7zFM.exe", true);
        pc.entry("7-Zip", "7-Zip 24.08 (x64)", ["Igor Pavlov", &pc.at("7-Zip"), &zip, &pc.at(r"7-Zip\Uninstall.exe")]);
        pc.link("7-Zip File Manager", &zip, "");
        pc.entry("{A23B657D-838B-4C9B-8F9D-386E50C1A701}", "Colour Desk", ["Example", "", "", &msi(1)]);
        pc.link("Desk for colours", r"C:\Windows\Installer\{A23B657D-838B-4C9B-8F9D-386E50C1A701}\Icon.exe", ""); // its name does not fit, its product does
        let plain = pc.exe(r"Plain\plain.exe", true);
        pc.entry("Plain", "Plain", ["", "", &format!("\"{plain}\",0"), &pc.at(r"Plain\remove.exe")]); // no shortcut: its icon is the program
        // Command line tools.
        let (python, idle, bundle) = (pc.exe(r"Python313\python.exe", false), pc.exe(r"Python313\pythonw.exe", true), pc.exe(r"Package Cache\{1}\python-3.13.1.exe", true));
        pc.entry("{1}", "Python 3.13.1 (64-bit)", ["Python Software Foundation", "", &bundle, &format!("\"{bundle}\" /uninstall")]);
        pc.link("Python 3.13 (64-bit)", &python, "");
        pc.link("IDLE (Python 3.13 64-bit)", &idle, "idle.pyw");
        let node = pc.exe(r"nodejs\node.exe", false);
        pc.entry("{2}", "Node.js", ["Node.js Foundation", "", "", &msi(2)]);
        pc.link("Node.js", &node, "");
        pc.link("Node.js command prompt", r"C:\Windows\System32\cmd.exe", "/k x");
        let rustup = pc.exe(r".cargo\bin\rustup.exe", false);
        for t in ["cargo", "rustc"] { pc.exe(&format!(r".cargo\bin\{t}.exe"), false); }
        pc.entry("Rustup", "Rustup: the Rust toolchain installer", ["", "", "", &format!("\"{rustup}\" self uninstall")]);
        let gh = pc.exe(r"GitHub CLI\gh.exe", false);
        pc.entry("{3}", "GitHub CLI", ["GitHub, Inc.", "", "", &msi(3)]);
        let mut packages = vec![];
        for (name, files, want) in [("uv", &["uvx.exe", "uv.exe"][..], "uv.exe"), ("yt-dlp", &["yt-dlp.exe"], "yt-dlp.exe"), ("Deno", &["deno.exe"], "deno.exe"), ("Claude Code", &["claude.exe"], "claude.exe"),
            ("FFmpeg", &[r"ffmpeg-8\bin\ffplay.exe", r"ffmpeg-8\bin\ffprobe.exe", r"ffmpeg-8\bin\ffmpeg.exe"], "ffmpeg.exe")] {
            for f in files { pc.exe(&format!(r"WinGet\Packages\{name}_x\{f}"), false); }
            pc.entry(name, name, ["", &pc.at(&format!(r"WinGet\Packages\{name}_x")), "", &format!("winget uninstall --product-code {name}")]);
            packages.push((name, want));
        }
        pc.world.path = ["Git\\cmd", "Python313", "Python313\\Scripts", "nodejs", ".cargo\\bin", "GitHub CLI"].iter().map(|p| pc.d.join(p)).collect();
        // Parts: a service, setup programs, runtimes and kits.
        let service = pc.exe(r"Vantage\Lenovo.VantageService.exe", true);
        pc.entry("Vantage", "Lenovo Vantage Service", ["Lenovo", &pc.at("Vantage"), &service, &pc.at(r"Vantage\Uninstall.exe")]);
        let vs = pc.exe(r"VS\Installer\setup.exe", true);
        pc.entry("{4}", "Microsoft Visual Studio Installer", ["Microsoft Corporation", &pc.at(r"VS\Installer"), &vs, &format!("\"{vs}\" /uninstall")]);
        pc.link("Visual Studio Installer", &vs, "");
        pc.exe(r"VS\BuildTools\Common7\Tools\vsdevcmd.exe", false);
        pc.entry("a1b2", "Visual Studio Build Tools 2022", ["Microsoft Corporation", &pc.at(r"VS\BuildTools"), &vs, &format!("\"{vs}\" uninstall --installPath x")]);
        pc.entry("{5}", "Python Launcher", ["Python Software Foundation", "", "", &msi(5)]);
        let kit = pc.exe(r"Package Cache\{6}\winsdksetup.exe", true);
        pc.entry("{6}", "Windows Software Development Kit - Windows 10.0.26100.1", ["Microsoft Corporation", "", &kit, &format!("\"{kit}\" /uninstall")]);
        pc.entry("{7}", "Windows SDK AddOn", ["Microsoft Corporation", "", "", &msi(7)]);
        // A leftover: the entry is all there is.
        pc.entry("Hub", "Hub", ["", &pc.at("Hub"), &pc.at(r"Hub\hub.exe"), &format!("\"{}\"", pc.at(r"Hub\uninstall.exe"))]);

        let all = pc.rows();
        let of = |test: fn(&Entry) -> bool| all.iter().filter(|e| test(e)).map(|e| e.name.as_str()).collect::<Vec<_>>();
        assert_eq!(of(|e| !e.tool && !e.gone), ["7-Zip 24.08 (x64)", "Colour Desk", "Discord", "Git", "Microsoft OneDrive", "Plain"]);
        assert_eq!(of(|e| e.tool), ["Claude Code", "Deno", "FFmpeg", "GitHub CLI", "Node.js", "Python 3.13.1 (64-bit)", "Rustup: the Rust toolchain installer", "uv", "yt-dlp"]);
        assert_eq!(of(|e| e.gone), ["Hub"]);
        assert!(all.iter().all(|e| e.gone != e.open.is_some() && !e.game), "{all:?}");
        assert_eq!((file(row(&all, "Git")), file(row(&all, "Microsoft OneDrive")), file(row(&all, "Discord"))), (r"C:\Start\Git Bash.lnk", r"C:\Start\OneDrive.lnk", r"C:\Start\Discord.lnk"));
        assert_eq!((file(row(&all, "Colour Desk")), file(row(&all, "Plain"))), (r"C:\Start\Desk for colours.lnk", plain.as_str()));
        // A tool stays open in a terminal, with its own program.
        for (name, exe) in packages.iter().map(|(n, w)| (*n, w.to_string())).chain([("Python 3.13.1 (64-bit)", python), ("Node.js", node), ("GitHub CLI", gh), ("Rustup: the Rust toolchain installer", rustup)]) {
            let e = row(&all, name);
            assert!(e.exe.ends_with(&exe) && file(e).ends_with("cmd.exe") && e.open.as_ref().unwrap().args == format!("/d /k \"\"{}\"\"", e.exe), "{e:?}");
        }
    }

    /// `C:\Games` with a game that no list knows, one with an entry, and things that are no games.
    #[test]
    fn games_nobody_lists_are_found() {
        let mut pc = Pc::new("games");
        let (own, un) = (pc.exe(r"Games\Erakantos\playclient.exe", true), pc.exe(r"Games\Erakantos\unins000.exe", true));
        let tibia = pc.exe(r"Games\PuneXGames\pzgme.exe", true);
        pc.entry("PuneXGames", "PuneXGames", ["", &pc.at(r"Games\PuneXGames"), &tibia, &pc.at(r"Games\PuneXGames\unins000.exe")]);
        let tiles = pc.exe(r"Games\Tiles\tiles.exe", true);
        pc.entry("Tiles", "Tiles 1.2", ["", &pc.at(r"Games\Tiles"), &tiles, &pc.at(r"Games\Tiles\unins000.exe")]);
        pc.exe(r"Games\Steam\steam.exe", true);
        fs::create_dir_all(pc.d.join(r"Games\Saves")).unwrap();
        pc.exe(r"Games\Drivers\setup.exe", true);
        // Ran once, or in Windows' own list.
        let (golf, chess, moon) = (pc.exe(r"Stuff\Moon Golf\bin\golf.exe", true), pc.exe(r"Stuff\Chess Club\chess.exe", true), pc.exe(r"Downloads\moonrace.exe", true));
        let kit = pc.exe(r"Windows Kits\10\viewer.exe", true);
        pc.world.seen = vec![Seen { exe: golf.clone(), name: "Moon Golf".into() }, Seen { exe: pc.at(r"Stuff\Away\away.exe"), name: "Away".into() }];
        pc.world.bar = vec![chess.clone(), golf.clone(), moon.clone(), kit, own.clone()];
        // A shortcut to a program with an engine beside it, one without, and one to a program that is listed.
        let (racer, life) = (pc.exe(r"Kart\Racer.exe", true), pc.exe(r"Life\life.exe", true));
        fs::write(pc.d.join(r"Kart\UnityPlayer.dll"), "x").unwrap();
        for (n, t) in [("Kart Night", &racer), ("Life", &life), ("Tiles", &tiles)] { pc.link(n, t, ""); }
        pc.world.folders = vec![(pc.d.join("Games"), false)];

        let all = pc.rows();
        assert_eq!(all.iter().map(|e| (e.name.as_str(), e.from, e.game)).collect::<Vec<_>>(), [("Chess Club", "seen", true), ("Erakantos", "folder", true), ("Kart Night", "", true), ("Life", "", false),
            ("Moon Golf", "seen", true), ("moonrace", "seen", true), ("PuneXGames", "", true), ("Steam", "folder", false), ("Tiles 1.2", "", true)]);
        assert_eq!((file(row(&all, "Erakantos")), row(&all, "Erakantos").command.as_str()), (own.as_str(), format!("\"{un}\"").as_str()));
        assert!(row(&all, "moonrace").dir.is_empty()); // it does not own the Downloads folder
        assert_eq!(rows(pc.lists(), vec![], &pc.world).iter().map(|e| e.id.clone()).collect::<Vec<_>>(), all.iter().map(|e| e.id.clone()).collect::<Vec<_>>()); // the same after each start

        // A launcher opens it, and the game lies beside it. Java alone makes no game.
        for (name, dir, game) in [("PZG", "PZG", r"bin\pzgme.exe"), ("Star Trail", "Trail", r"a\b\trail.exe"), ("Java Notes", "Notes", r"jre\javaw.exe")] {
            let start = pc.exe(&format!(r"Apps\{dir}\start.exe"), true);
            pc.exe(&format!(r"Apps\{dir}\{game}"), true);
            pc.entry(dir, name, ["", &pc.at(&format!(r"Apps\{dir}")), &start, &pc.at(&format!(r"Apps\{dir}\unins000.exe"))]);
        }
        fs::write(pc.d.join(r"Apps\Trail\a\b\UnityPlayer.dll"), "x").unwrap();
        assert_eq!(["PZG", "Star Trail", "Java Notes"].map(|n| row(&pc.rows(), n).game), [true, false, false]);
        pc.world.bar.push(pc.at(r"Apps\Trail\a\b\trail.exe"));
        assert_eq!(["PZG", "Star Trail", "Java Notes"].map(|n| row(&pc.rows(), n).game), [true, true, false]);

        // A folder the user added that is one game itself, and one whose child folders are games.
        pc.world.folders = vec![(pc.d.join(r"Games\Tiles"), true), (pc.d.join("Stuff"), true)];
        (pc.world.seen, pc.world.bar) = (vec![], vec![]);
        let all = pc.rows();
        assert_eq!(all.iter().filter(|e| e.game).map(|e| (e.name.as_str(), e.from)).collect::<Vec<_>>(), [("Chess Club", "folder"), ("Kart Night", ""), ("Moon Golf", "folder"), ("PuneXGames", ""), ("PZG", ""), ("Tiles 1.2", "")]);
    }

    #[test]
    fn launchers_start_their_own_games() {
        let mut pc = Pc::new("launchers");
        let un = |t: &str| format!("\"{}\" {t}", pc.exe(r"Launchers\RiotClientServices.exe", true));
        for n in ["Valley", "Old Keep", "Snow Siege", "Star Wars Racer", "VALORANT", "Night Shift"] { pc.exe(&format!(r"G\{n}\{}.exe", n.replace(' ', "")), true); }
        let dir = |n: &str| pc.at(&format!(r"G\{n}"));
        pc.entry("Steam App 892970", "Valley", ["", &dir("Valley"), "", "\"C:\\Steam\\steam.exe\" steam://uninstall/892970"]);
        pc.entry("Steam App 228980", "Steamworks Common Redistributables", ["", &dir("Valley"), "", "\"C:\\Steam\\steam.exe\" steam://uninstall/228980"]);
        pc.entry("Steam App 431960", "Wallpaper Engine", ["", &dir("Valley"), "", "\"C:\\Steam\\steam.exe\" steam://uninstall/431960"]);
        pc.entry("Uplay Install 635", "Snow Siege", ["Ubisoft", &dir("Snow Siege"), "", "\"C:\\Ubi\\upc.exe\" uplay://uninstall/635"]);
        pc.entry("Riot Game valorant.live", "VALORANT", ["Riot Games, Inc", &dir("VALORANT"), "", &un("--uninstall-product=valorant --uninstall-patchline=live")]);
        pc.entry("Riot Game Riot_Client.", "Riot Client", ["Riot Games, Inc", "", "", &un("--uninstall-product=riot_client --uninstall-patchline=")]);
        pc.entry("Night Shift", "Night Shift", ["Blizzard Entertainment", &dir("Night Shift"), "", "\"C:\\ProgramData\\Battle.net\\Agent\\Blizzard Uninstaller.exe\" --lang=enUS --uid=prometheus --displayname=\"Night Shift\""]);
        fs::write(pc.d.join(r"G\Old Keep\goggame-1207.info"), r#"{"gameId":"1207","rootGameId":"1207","playTasks":[{"isPrimary":false,"path":"tool.exe"},{"isPrimary":true,"path":"OldKeep.exe","arguments":"-full"}]}"#).unwrap();
        fs::write(pc.d.join(r"G\Old Keep\goggame-1300.info"), r#"{"gameId":"1300","rootGameId":"1207"}"#).unwrap();
        pc.entry("1207_is1", "Old Keep", ["GOG.com", &dir("Old Keep"), "", &format!("\"{}\"", pc.at(r"G\Old Keep\unins000.exe"))]);
        pc.entry("1300_is1", "Old Keep - Music", ["GOG.com", &dir("Old Keep"), "", &format!("\"{}\"", pc.at(r"G\Old Keep\unins001.exe"))]);
        fs::create_dir_all(pc.d.join(r"G\Star Wars Racer\__Installer")).unwrap();
        let xml: Vec<u8> = [0xff, 0xfe].into_iter().chain(r"<a><filePath>[HKEY_LOCAL_MACHINE\SOFTWARE\X\Install Dir]..\evil.exe</filePath><filePath>[HKEY_LOCAL_MACHINE\SOFTWARE\X\Install Dir]StarWarsRacer.exe</filePath></a>".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        fs::write(pc.d.join(r"G\Star Wars Racer").join(EA), xml).unwrap();
        pc.entry("{8}", "Star Wars Racer", ["Electronic Arts", &dir("Star Wars Racer"), "", "\"C:\\EA\\Cleanup.exe\" uninstall_game"]);
        // What the launchers list too, and one that only they know.
        let mine = |id: &str, name: &str, dir: String, command: &str| Entry { id: id.into(), name: name.into(), dir, command: command.into(), ..Default::default() };
        let launchers = vec![mine("steam:892970", "Valley", dir("Valley"), "\"C:\\Steam\\steam.exe\" steam://uninstall/892970"), mine("steam:77", "Hill", dir("Hill"), "\"C:\\Steam\\steam.exe\" steam://uninstall/77"),
            Entry { from: "ubisoft", ..mine("ubisoft:635", "Snow Siege", dir("Snow Siege"), "") }, Entry { epic: "n:i:App".into(), ..mine("e:App", "Night Bus", pc.at(r"G\Valley\x"), "") }];
        fs::create_dir_all(pc.d.join(r"G\Hill")).unwrap();

        let all = rows(pc.lists(), launchers, &pc.world);
        let of = |n: &str| { let e = row(&all, n); let o = e.open.clone().unwrap(); (e.from, e.game, format!("{} {}", o.file.rsplit('\\').next().unwrap(), o.args).trim().to_string()) };
        assert_eq!(all.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["Hill", "Night Shift", "Old Keep", "Snow Siege", "Star Wars Racer", "Valley", "VALORANT", "Wallpaper Engine"]);
        assert_eq!(of("Valley"), ("steam", true, "steam://rungameid/892970".into()));
        assert_eq!(of("Hill"), ("steam", true, "steam://rungameid/77".into()));
        assert_eq!(of("Wallpaper Engine"), ("steam", false, "steam://rungameid/431960".into()));
        assert_eq!(of("Snow Siege"), ("ubisoft", true, "uplay://launch/635/0".into()));
        assert_eq!(of("VALORANT"), ("riot", true, "RiotClientServices.exe --launch-product=valorant --launch-patchline=live".into()));
        assert_eq!(of("Night Shift"), ("battlenet", true, "battlenet://Pro".into()));
        assert_eq!(of("Old Keep"), ("gog", true, "OldKeep.exe -full".into()));
        assert_eq!(of("Star Wars Racer"), ("ea", true, "StarWarsRacer.exe".into()));
        // The Games page has no row for a shop that is not here. What starts without its shop is with the other games.
        let mut all = all;
        assert_eq!(shops(&all), ["riot"]);
        all.push(mine("a:steam", "Steam", String::new(), "")); all.push(Entry { gone: true, ..mine("a:ubi", "Ubisoft Connect", String::new(), "") });
        let here = shops(&all);
        assert_eq!(["Valley", "Snow Siege", "VALORANT", "Night Shift", "Old Keep", "Star Wars Racer"].map(|n| shelf(row(&all, n).from, &here)), [Some("steam"), None, Some("riot"), None, Some(""), Some("")]);
        all.truncate(all.len() - 2);
        assert!(all.iter().filter(|e| e.name != "Hill").all(|e| e.exe.ends_with(".exe")), "{all:?}"); // for the icon
        // Steam's library can lie in a folder with games: that makes no game of Wallpaper Engine.
        pc.world.folders = vec![(pc.d.join("G"), false)];
        assert_eq!(["Valley", "Wallpaper Engine"].map(|n| row(&pc.rows(), n).game), [true, false]);
    }

    #[test]
    fn a_launcher_owns_none_of_the_games_in_its_folder() {
        let mut pc = Pc::new("clients");
        let (steam, riot) = (pc.exe(r"Steam\steam.exe", true), pc.exe(r"Riot\RiotClientServices.exe", true));
        pc.entry("Steam", "Steam", ["Valve", &pc.at("Steam"), &steam, &pc.at(r"Steam\uninstall.exe")]);
        pc.entry("Riot Game Riot_Client.", "Riot Client", ["Riot Games, Inc", &pc.at("Riot"), "", &format!("\"{riot}\" --uninstall-product=riot_client --uninstall-patchline=")]);
        pc.link("Riot Client", &riot, "");
        pc.exe(r"Steam\steamapps\common\Peak\peak.exe", true);
        let peak = Entry { id: "steam:9".into(), name: "Peak".into(), dir: pc.at(r"Steam\steamapps\common\Peak"), command: "\"C:\\Steam\\steam.exe\" steam://uninstall/9".into(), ..Default::default() };
        let all = rows(pc.lists(), vec![peak.clone(), Entry { id: "steam:9b".into(), ..peak }], &pc.world);
        assert_eq!(all.iter().map(|e| (e.name.as_str(), e.game)).collect::<Vec<_>>(), [("Peak", true), ("Riot Client", false), ("Steam", false)]);
    }

    #[test]
    fn a_picked_folder_with_a_stray_program_is_still_a_folder_of_games() {
        let mut pc = Pc::new("stray");
        for f in [r"Stuff\notes.exe", r"Stuff\Chess Club\chess.exe", r"Stuff\Moon Golf\golf.exe", r"One\play.exe", r"One\Bin\wizard.exe"] { pc.exe(f, true); }
        pc.world.folders = vec![(pc.d.join("Stuff"), true), (pc.d.join("One"), true)];
        assert_eq!(pc.rows().iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["Chess Club", "Moon Golf", "One"]);
    }

    #[test]
    fn an_app_that_still_opens_keeps_its_row() {
        let mut pc = Pc::new("opens");
        // Windows' cache was cleaned: the uninstaller and the icon lay there, the app did not.
        let pad = pc.exe(r"Pad\pad.exe", true);
        let cache = pc.at(r"Package Cache\{1}\setup.exe");
        pc.entry("{1}", "Pad 2.0", ["", "", &cache, &format!("\"{cache}\" /uninstall")]);
        pc.link("Pad", &pad, "");
        // A script, or a program of Windows with a file of the app, opens it. One with another name is not the app's.
        for n in ["Board", "Rules", "Node"] { pc.entry(n, n, ["", &pc.at(n), "", &pc.at(&format!(r"{n}\remove.exe"))]); fs::create_dir_all(pc.d.join(n)).unwrap(); }
        pc.link("Board", &pc.at(r"Board\start.bat"), "");
        pc.link("Rules", r"C:\Windows\System32\mmc.exe", "rules.msc");
        pc.link("Install more for Node", &pc.at(r"Node\more.bat"), "");
        // Two versions of one app are two apps when both names say which.
        let python = pc.exe(r"Python314\python.exe", true);
        pc.entry("{2}", "Python 3.14.0 (64-bit)", ["", &pc.at("Python314"), &python, &pc.at(r"Python314\remove.exe")]);
        let mut lists = pc.lists();
        lists.push(Entry { id: "s:P".into(), name: "Python 3.12".into(), store: "P!App".into(), ..Default::default() });
        let all = rows(lists, vec![], &pc.world);
        assert_eq!(all.iter().map(|e| (e.name.as_str(), e.gone)).collect::<Vec<_>>(), [("Board", false), ("Pad 2.0", false), ("Python 3.12", false), ("Python 3.14.0 (64-bit)", false), ("Rules", false)]);
        assert_eq!((file(row(&all, "Board")), file(row(&all, "Rules")), row(&all, "Rules").exe.as_str()), (r"C:\Start\Board.lnk", r"C:\Start\Rules.lnk", ""));
    }

    #[test]
    fn the_store_keeps_its_app_and_a_choice_counts_at_once() {
        let mut pc = Pc::new("choices");
        let (photos, notes) = (pc.exe(r"Photos\Photos.exe", true), pc.exe(r"Notes\Notes.exe", true));
        for (n, e) in [("Photos", &photos), ("Notes", &notes)] { pc.entry(n, n, ["", &pc.at(n), e, &pc.at(&format!(r"{n}\remove.exe"))]); pc.link(n, e, ""); }
        pc.entry("Old", "Old App", ["", &pc.at("Old"), "", &pc.at(r"Old\un.exe")]);
        let mut lists = pc.lists();
        lists.push(Entry { id: "s:P".into(), name: "Photos".into(), store: "P!App".into(), ..Default::default() });
        let all = rows(lists, vec![], &pc.world);
        assert_eq!(all.iter().map(|e| (e.id.as_str(), e.gone)).collect::<Vec<_>>(), [("m64:Notes", false), ("m64:Old", true), ("s:P", false)]);
        assert_eq!(row(&all, "Photos").open.as_ref().unwrap().args, r"shell:AppsFolder\P!App");
        let mine = Mine { games: vec!["notes".into()], hidden: vec!["photos".into()], out: vec!["old app".into(), "notes".into()], ..Default::default() };
        let got = choose(&all, &mine);
        assert_eq!(got.iter().map(|e| (e.name.as_str(), e.game, e.hidden)).collect::<Vec<_>>(), [("Notes", true, false), ("Photos", false, true)]); // only a leftover is taken out
        assert!(!choose(&got, &Mine { not: vec!["notes".into()], ..Default::default() })[0].game);
    }

    #[test]
    fn the_game_in_front_is_the_one_on_the_list() {
        let pc = Pc::new("front");
        let (own, unity, app, bare) = (pc.exe(r"Games\Erakantos\playclient.exe", true), pc.exe(r"Kart Night\bin\Racer.exe", true), pc.exe(r"Notes\Notes.exe", true), pc.exe(r"Moon Golf\golf.exe", true));
        fs::write(pc.d.join(r"Kart Night\bin\UnityPlayer.dll"), "x").unwrap();
        pc.entry("Notes", "Notes", ["", &pc.at("Notes"), &app, &pc.at(r"Notes\remove.exe")]);
        let all = pc.rows();
        let none = Mine::default();
        let front = |exe: &str, mine: &Mine, bar: &[String], full: bool| playing(exe, &choose(&all, mine), mine, bar, full);
        let game = |n: &str, new: bool| Some((n.to_string(), new));
        assert_eq!(front(&own, &none, &[], false), game("Erakantos", false)); // the name its clips have
        assert_eq!(front(&unity, &none, &[], false), game("Kart Night", true)); // nobody lists it: its engine says so
        assert_eq!(front(&app, &none, &[app.clone()], true), None); // a listed app is no game, also when it fills the screen
        assert_eq!((front(&bare, &none, &[], true), front(&bare, &none, &[bare.clone()], false), front(&bare, &none, &[bare.clone()], true)), (None, None, game("Moon Golf", true)));
        assert_eq!(front(&app, &Mine { games: vec!["notes".into()], ..Default::default() }, &[], false), game("Notes", false));
        for (exe, name) in [(&own, "erakantos"), (&unity, "kart night")] { assert_eq!(front(exe, &Mine { not: vec![name.into()], ..Default::default() }, &[], true), None); }
        assert_eq!(front("", &none, &[], true), None);
        // One that runs behind another window: only a game on the list, and not a helper in its folder.
        let mine = Mine { games: vec!["notes".into()], ..Default::default() };
        let runs = |mine: &Mine, exes: &[String]| runs(exes, &choose(&all, mine));
        assert_eq!((runs(&none, &[bare.clone(), app.clone()]), runs(&mine, &[pc.at(r"Notes\CrashHandler.exe")])), (None, None));
        assert_eq!(runs(&mine, &[bare.clone(), pc.at(r"Notes\bin\play.exe")]).as_deref(), Some("Notes"));
    }

    #[test]
    fn small_files_of_launchers_read() {
        let raw: Vec<u8> = b"RGBX\x02\0\0\0".iter().copied().chain("XboxGames\0..\\x\0Third\0".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        assert_eq!(gaming_root(&raw), ["XboxGames"]); // two are said, the second leaves the drive
        assert!(gaming_root(b"RGBX").is_empty() && gaming_root(b"nothing to see").is_empty());
        assert_eq!(riot_dir("a: b\n  product_install_full_path: \"C:/Riot Games/League of Legends\"\n").as_deref(), Some(r"C:\Riot Games\League of Legends"));
        assert_eq!(option("x.exe --uid=fenris --lang=enUS", "uid"), Some("fenris"));
        assert_eq!(option("x.exe --uid=\"a b\"", "uid"), None);
        for bad in [r"..\x.exe", r"C:\x.exe", r"\x.exe", ""] { assert_eq!(inside(Path::new(r"C:\G"), bad), None, "{bad}"); }
        assert_eq!(icon_file(r"C:\a, b\x.exe,-3"), r"C:\a, b\x.exe");
    }
}
