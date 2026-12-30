//! The PC section's apps: what is installed, updates through winget, and the time played.
//! The page sends only an id from the list this module made. Programs and arguments come from here, never from the page.
//! A test start, or `LIFEOS_APPS_TEST=<name>`: nothing real is read or started. Entries come from `HKCU\Software\LifeOSTest\<name>`,
//! winget's answers from `%LOCALAPPDATA%\LifeOSDesktop\apps-test\winget\`, and each start is one line in `started.txt` beside it.

pub(crate) mod exe;
pub(crate) mod find;
mod ico;
pub(crate) mod icons;
pub(crate) mod installed;
pub(crate) mod mine;
pub(crate) mod playtime;
pub(crate) mod starts;
pub(crate) mod updates;
pub(crate) mod used;
pub(crate) mod read;
pub(crate) mod win;
mod winget;

use std::path::PathBuf;

/// Where the lists are kept. A test has its own folder, so nothing pretended gets into the real files.
fn home() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(if test().is_some() { r"LifeOSDesktop\apps-test" } else { "LifeOSDesktop" }) }

/// Set by a test window, a debug build and a build with another name (lib.rs).
pub static PRETEND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn test() -> Option<String> {
    let named = std::env::var("LIFEOS_APPS_TEST").ok().or_else(|| PRETEND.load(std::sync::atomic::Ordering::Relaxed).then(|| "build".into()))?;
    let name: String = named.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(32).collect();
    Some(if name.is_empty() { "unnamed".into() } else { name })
}

/// A made-up list: nothing of this computer is looked at.
pub fn pretend() -> bool { test().is_some() }

/// The background process. Each part waits for its own switch.
pub fn start() { updates::start(); playtime::start(); used::start(); }

/// A switch of settings.json that is off until the user turns it on.
fn on(key: &str) -> bool { crate::settings::read().get(key).and_then(|v| v.as_bool()).unwrap_or(false) }

fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) }

#[cfg(test)]
mod tests {
    /// Every command as the page calls it, on made-up apps. `scripts/dev/apps-dry-run.sh` runs it: it needs its own process.
    #[test]
    #[ignore]
    fn a_dry_run_of_every_command() {
        use super::{installed::*, updates::*};
        assert_eq!(super::test().as_deref(), Some("dry"), "run it with scripts/dev/apps-dry-run.sh");
        let json = |v: serde_json::Value| v.to_string();
        // A picked folder with one game in it, that no list knows.
        let games = super::home().join("Games");
        let tiles = super::exe::fake(&games.join("Dry Tiles").join("tiles.exe"), true, 9000);
        super::mine::folder(&games.to_string_lossy(), true).unwrap();
        let started = || std::fs::read_to_string(super::home().join("started.txt")).unwrap_or_default();
        let apps = json(serde_json::to_value(list()).unwrap());
        assert!(apps.contains("Dry Notes") && apps.contains("Dry Game") && !apps.contains("Visual C++") && !apps.contains("unins000"), "{apps}");
        assert!(app_open("m64:Nowhere".into()).is_err() && app_uninstall("m64:DryShell".into()).is_err());
        assert_eq!(started(), "");
        let row = |name: &str| serde_json::to_value(list()).unwrap().as_array().unwrap().iter().find(|a| a["name"] == name).cloned();
        let (hub, tool, tile) = (row("Dry Hub").unwrap(), row("Dry Tool").unwrap(), row("Tiles").or_else(|| row("Dry Tiles")).unwrap());
        assert!(hub["gone"] == true && hub["open"] == false && tool["tool"] == true && tool["open"] == true && tile["game"] == true && tile["from"] == "folder", "{hub} {tool} {tile}");
        // Each choice, and the way back.
        let mark = |id: &str, what: &str| apps_mark(id.into(), what.into());
        assert!(mark("m64:DryTool", "out").is_err() && mark("m64:DryTool", "delete").is_err() && app_uninstall("m64:DryHub".into()).is_err());
        for (id, name, what, back, field) in [("u:DryNotes", "Dry Notes", "game", "not-game", "game"), ("u:DryNotes", "Dry Notes", "hide", "show", "hidden")] {
            mark(id, what).unwrap();
            assert_eq!(row(name).unwrap()[field], true, "{what}");
            mark(id, back).unwrap();
            assert_eq!(row(name).unwrap()[field], false, "{back}");
        }
        mark("m64:DryHub", "out").unwrap();
        assert!(row("Dry Hub").is_none());
        mark("m64:DryHub", "back").unwrap();
        assert!(row("Dry Hub").is_some());
        app_open("m64:DryGame".into()).unwrap();
        app_uninstall("u:DryNotes".into()).unwrap();
        assert_eq!(started(), "steam://rungameid/4242|\nC:\\Dry\\unins000.exe|/LOG\n");
        app_open("m64:DryTool".into()).unwrap();
        app_open(tile["id"].as_str().unwrap().into()).unwrap();
        assert!(started().contains(r"cmd.exe|/d /k") && started().lines().last().is_some_and(|l| l == format!("{}|", tiles.display())), "{}", started());
        assert!(!serde_json::to_string(&apps_folder_remove(games.to_string_lossy().into_owned()).unwrap()).unwrap().contains("Games"));
        assert!(row(tile["name"].as_str().unwrap()).is_none());
        let of = |s: State| serde_json::to_value(s).unwrap()["items"].clone();
        let list = of(updates_check().unwrap());
        assert_eq!((list[0]["id"].as_str(), list[1]["id"].as_str(), list[1]["held"].as_bool()), (Some("Example.Notes"), Some("Example.Zip"), Some(true)), "{list}");
        let by: Vec<String> = serde_json::to_value(updates_last()).unwrap()["apps"].as_array().unwrap().iter().map(|a| format!("{} {}", a["name"].as_str().unwrap(), a["by"].as_str().unwrap())).collect();
        assert!(by.contains(&"Dry Notes winget".into()) && by.contains(&"Dry Game steam".into()) && by.contains(&"Dry Shell ".into()), "{by:?}");
        assert!(updates_run("Example.Other".into()).is_err() && updates_hold("--all".into(), true).is_err());
        assert!(of(updates_run("Example.Zip".into()).unwrap())[1]["ok"].is_null()); // it is on hold
        let done = of(updates_run("Example.Notes".into()).unwrap());
        assert_eq!((done[0]["ok"].as_bool(), done[0]["result"].as_str()), (Some(true), Some("Updated to 1.1")));
        assert_eq!(of(updates_last())[0]["result"], "Updated to 1.1");
        assert_eq!(of(updates_hold("Example.Zip".into(), false).unwrap())[1]["held"], false);
        let all = started();
        assert_eq!(all.lines().filter(|l| l.contains("--id")).count(), 2, "{all}");
        assert!(!all.contains("accept") && !all.contains("--all"), "{all}");
    }
}

/// For fuzz.rs: the files and answers of other programs, and the two files of this page.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let w = g.word();
    g.run("playtime", || drop(playtime::parse(t)));
    g.run("winget", || drop(winget::pins(t)));
    g.run("riot", || drop(find::riot_dir(t)));
    g.run("gaming_root", || drop(find::gaming_root(t.as_bytes())));
    g.run("command", || drop(installed::split(&w)));
    mine::shake(g, t);
}
#[cfg(test)]
pub(crate) fn shake_bytes(g: &mut crate::fuzz::Gen, b: &[u8]) { ico::shake_bytes(g, b); }
