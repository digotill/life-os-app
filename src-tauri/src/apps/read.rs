//! Reads this computer for the finder: the shortcuts, the terminal's folders, the folders with games, and the list each
//! launcher keeps beside Windows' own. A game is in one of these even when it wrote no uninstall entry.

use super::exe::within;
use super::find::{self, address, home, id_of, riot_dir, Link, World};
use super::installed::{Entry, Open};
use super::win::{self, Hive, Key};
use super::mine;
use std::path::{Path, PathBuf};

fn var(name: &str) -> PathBuf { PathBuf::from(std::env::var(name).unwrap_or_default()) }

/// The folders with games that are always looked at: `Games` on each drive.
pub fn games_folders() -> Vec<PathBuf> {
    if super::test().is_some() { return vec![]; }
    win::drives().iter().map(|d| Path::new(d).join("Games")).filter(|d| d.is_dir()).collect()
}

/// The programs Windows' Game Bar knows as games here. Windows writes this list by itself, one entry for each game that ran.
pub fn game_bar() -> Vec<String> {
    if super::test().is_some() { return vec![]; }
    bar(r"System\GameConfigStore\Children")
}

fn bar(path: &str) -> Vec<String> {
    Key::open(Hive::User, path).map(|k| k.subkeys()).unwrap_or_default().iter()
        .filter_map(|s| Key::open(Hive::User, &format!(r"{path}\{s}"))).map(|k| k.text("MatchedExeFullPath")).filter(|p| Path::new(p).is_absolute()).collect()
}

/// The `.lnk` files of a folder. What only starts something at sign-in says nothing about an app.
fn links(dir: &Path, deep: bool, out: &mut Vec<PathBuf>) {
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = f.path();
        if f.file_type().is_ok_and(|t| t.is_dir()) { if deep && !p.ends_with(r"Programs\Startup") { links(&p, deep, out); } }
        else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) { out.push(p); }
    }
}

/// The shortcuts of the Start menu.
fn menu() -> Vec<PathBuf> {
    let mut files = Vec::new();
    for v in ["APPDATA", "ProgramData"] { links(&var(v).join(r"Microsoft\Windows\Start Menu\Programs"), true, &mut files); }
    files
}

pub fn world() -> World {
    let mine = mine::read();
    let mut folders: Vec<(PathBuf, bool)> = games_folders().into_iter().map(|f| (f, false)).collect();
    folders.extend(mine.folders.iter().map(|f| (PathBuf::from(f), true)));
    if super::test().is_some() { return World { folders, pretend: true, ..Default::default() }; }
    let mut files = menu();
    for v in ["USERPROFILE", "OneDrive", "PUBLIC"] { links(&var(v).join("Desktop"), false, &mut files); }
    let windows = var("SystemRoot").to_string_lossy().into_owned();
    let mut path: Vec<PathBuf> = std::env::split_paths(&var("PATH")).filter(|p| p.is_absolute() && !within(&p.to_string_lossy(), &windows) && !p.to_string_lossy().to_lowercase().contains("windowsapps")).collect();
    let mut once = std::collections::HashSet::new();
    path.retain(|p| once.insert(p.to_string_lossy().trim_end_matches('\\').to_lowercase()));
    World {
        links: win::shortcuts(files).iter().filter_map(|(file, target, args)| Link::new(file, target, args)).collect(),
        path, folders, seen: mine::seen(), bar: game_bar(), pretend: false,
    }
}

/// The packages the Xbox app installed, by their full names, and the names of its games folders.
pub fn xbox() -> Vec<String> {
    let mut all = Key::open(Hive::Machine64, r"SOFTWARE\Microsoft\GamingServices\PackageRepository\Package").map(|k| k.values()).unwrap_or_default();
    for d in win::drives() {
        for folder in std::fs::read(Path::new(&d).join(".GamingRoot")).map(|raw| find::gaming_root(&raw)).unwrap_or_default() {
            all.extend(std::fs::read_dir(Path::new(&d).join(folder)).into_iter().flatten().flatten().map(|f| f.file_name().to_string_lossy().into_owned()));
        }
    }
    all
}

/// What the launchers know. A game with an uninstall entry is in both lists: the finder keeps the first.
pub fn launchers() -> Vec<Entry> {
    if super::test().is_some() { return vec![]; }
    let mut all = steam(crate::games::steam_list());
    all.extend(ubisoft(Hive::Machine32, r"SOFTWARE\Ubisoft\Launcher\Installs"));
    all.extend(gog(Hive::Machine32, r"SOFTWARE\GOG.com\Games"));
    for hive in [Hive::Machine32, Hive::Machine64] { all.extend(ea(hive, r"SOFTWARE\EA Games")); }
    all.extend(riot(&var("ProgramData").join("Riot Games")));
    all
}

fn steam((root, games): (PathBuf, Vec<crate::games::SteamApp>)) -> Vec<Entry> {
    games.into_iter().map(|g| Entry {
        id: format!("steam:{}", g.id), name: g.name, size: g.size, dir: g.dir.to_string_lossy().into_owned(),
        command: format!("\"{}\" steam://uninstall/{}", root.join("steam.exe").display(), g.id), ..Default::default()
    }).collect()
}

fn number(s: &str) -> bool { !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) }
fn last(dir: &str) -> String { Path::new(dir).file_name().unwrap_or_default().to_string_lossy().into_owned() }
fn tidy(dir: String) -> String { dir.replace('/', "\\").trim_end_matches('\\').to_string() }

/// `Installs\<number>`, with the game's folder and no name: the folder has it.
fn ubisoft(hive: Hive, path: &str) -> Vec<Entry> {
    Key::open(hive, path).map(|k| k.subkeys()).unwrap_or_default().into_iter().filter(|n| number(n)).filter_map(|n| {
        let dir = tidy(Key::open(hive, &format!(r"{path}\{n}"))?.text("InstallDir"));
        (!last(&dir).is_empty()).then(|| Entry { id: format!("ubisoft:{n}"), name: last(&dir), dir, from: "ubisoft", open: Some(address(format!("uplay://launch/{n}/0"))), ..Default::default() })
    }).collect()
}

/// `Games\<number>`. An add-on names the game it needs.
fn gog(hive: Hive, path: &str) -> Vec<Entry> {
    Key::open(hive, path).map(|k| k.subkeys()).unwrap_or_default().into_iter().filter(|n| number(n)).filter_map(|n| {
        let k = Key::open(hive, &format!(r"{path}\{n}"))?;
        let (name, dir, exe) = (k.text("gameName"), tidy(k.text("path")), k.text("exe"));
        if name.is_empty() || dir.is_empty() || !k.text("dependsOn").is_empty() || !within(&exe, &dir) { return None; }
        let folder = Some(tidy(k.text("workingDir"))).filter(|d| !d.is_empty()).unwrap_or_else(|| dir.clone());
        Some(Entry { id: format!("gog:{n}"), name, publisher: "GOG.com".into(), command: k.text("uninstallCommand"), open: Some(Open { file: exe.clone(), args: k.text("launchParam"), dir: folder }), exe, dir, from: "gog", ..Default::default() })
    }).collect()
}

/// `EA Games\<name>` with the folder. What starts it stands in the game's own file.
fn ea(hive: Hive, path: &str) -> Vec<Entry> {
    Key::open(hive, path).map(|k| k.subkeys()).unwrap_or_default().into_iter().filter_map(|n| {
        let dir = tidy(Key::open(hive, &format!(r"{path}\{n}"))?.text("Install Dir"));
        let open = find::ea_task(Path::new(&dir))?;
        Some(Entry { id: id_of('a', &dir), name: n, exe: open.file.clone(), open: Some(open), dir, from: "ea", ..Default::default() })
    }).collect()
}

/// `Metadata\<product>.<line>\*.product_settings.yaml` for each game, and `RiotClientInstalls.json` for the program that starts them.
fn riot(data: &Path) -> Vec<Entry> {
    let json: serde_json::Value = std::fs::read_to_string(data.join("RiotClientInstalls.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let Some(client) = ["rc_live", "rc_default"].iter().find_map(|k| json[k].as_str()).map(|p| p.replace('/', "\\")).filter(|p| Path::new(p).is_file()) else { return vec![] };
    std::fs::read_dir(data.join("Metadata")).into_iter().flatten().flatten().filter_map(|f| {
        let folder = f.file_name().to_string_lossy().into_owned();
        let (product, line) = folder.split_once('.')?;
        let plain = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "_-".contains(c));
        if !plain(product) || !plain(line) || product.starts_with("riot") { return None; }
        let dir = riot_dir(&std::fs::read_to_string(f.path().join(format!("{folder}.product_settings.yaml"))).ok()?)?;
        Some(Entry {
            id: format!("riot:{folder}"), name: last(&home(&Path::new(&dir).join("x"))?.to_string_lossy()), publisher: "Riot Games".into(), dir, from: "riot",
            command: format!("\"{client}\" --uninstall-product={product} --uninstall-patchline={line}"), ..Default::default()
        })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{exe::{fake, tmp}, win::pretend::{put, Place}};

    #[test]
    fn each_launchers_own_list_reads() {
        let (place, d) = (Place::new("own-lists"), tmp("own-lists"));
        let at = |s: &str| format!(r"{}\{s}", place.0);
        put(&at(r"Ubi\635"), "InstallDir", "C:/Ubi/games/Snow Siege/");
        put(&at(r"Ubi\x"), "InstallDir", "C:/Ubi/games/Other/");
        let u = ubisoft(Hive::User, &at("Ubi"));
        assert_eq!(u.iter().map(|e| (e.name.as_str(), e.dir.as_str(), e.open.as_ref().unwrap().file.as_str())).collect::<Vec<_>>(), [("Snow Siege", r"C:\Ubi\games\Snow Siege", "uplay://launch/635/0")]);

        for (n, dep) in [("1207", ""), ("1208", "1207")] {
            let k = at(&format!(r"Gog\{n}"));
            for (v, t) in [("gameName", "Old Keep"), ("path", r"C:\GOG\Old Keep"), ("exe", r"C:\GOG\Old Keep\keep.exe"), ("launchParam", "-full"), ("dependsOn", dep)] { put(&k, v, t); }
        }
        let g = gog(Hive::User, &at("Gog"));
        assert_eq!((g.len(), g[0].open.as_ref().unwrap().args.as_str(), g[0].exe.as_str()), (1, "-full", r"C:\GOG\Old Keep\keep.exe"));

        let race = d.join("Race");
        fake(&race.join("Race.exe"), true, 10);
        std::fs::create_dir_all(race.join("__Installer")).unwrap();
        std::fs::write(race.join(r"__Installer\installerdata.xml"), r"<runtime><launcher><filePath>[HKEY_LOCAL_MACHINE\SOFTWARE\EA Games\Race\Install Dir]Race.exe</filePath></launcher></runtime>").unwrap();
        put(&at(r"Ea\Race"), "Install Dir", &format!(r"{}\", race.display()));
        put(&at(r"Ea\Left"), "Install Dir", r"C:\Nowhere\Left\");
        let e = ea(Hive::User, &at("Ea"));
        assert_eq!((e.len(), e[0].name.as_str()), (1, "Race"));
        assert!(e[0].exe.ends_with("Race.exe"));

        put(&at(r"Bar\1"), "MatchedExeFullPath", r"C:\Stuff\play.exe");
        put(&at(r"Bar\2"), "Type", "1");
        assert_eq!(bar(&at("Bar")), [r"C:\Stuff\play.exe"]);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn riots_own_files_read() {
        let d = tmp("riot");
        let client = fake(&d.join(r"Client\RiotClientServices.exe"), true, 10);
        std::fs::write(d.join("RiotClientInstalls.json"), serde_json::json!({ "rc_live": client.to_string_lossy().replace('\\', "/") }).to_string()).unwrap();
        for f in ["valorant.live", "riot_client."] {
            std::fs::create_dir_all(d.join("Metadata").join(f.trim_end_matches('.'))).unwrap();
            std::fs::write(d.join("Metadata").join(f.trim_end_matches('.')).join(format!("{f}.product_settings.yaml")), "locale: x\nproduct_install_full_path: \"C:/Riot Games/VALORANT/live\"\n").unwrap();
        }
        let r = riot(&d);
        assert_eq!(r.iter().map(|e| (e.id.as_str(), e.name.as_str(), e.dir.as_str())).collect::<Vec<_>>(), [("riot:valorant.live", "VALORANT", r"C:\Riot Games\VALORANT\live")]);
        assert!(r[0].command.ends_with("--uninstall-product=valorant --uninstall-patchline=live"));
        std::fs::remove_dir_all(d).unwrap();
    }
}
