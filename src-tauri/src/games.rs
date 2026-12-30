//! Installed games: every one the finder of `apps` knows, with Steam's covers, and started through their launchers. Nothing is written.
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

#[derive(Serialize, Debug, PartialEq)]
pub struct Installed {
    pub name: String,
    /// "steam" or "epic"
    pub source: &'static str,
    /// What the launcher needs: the Steam app id, or Epic's `namespace:item:app`.
    pub id: String,
    /// Steam's cover picture, when Steam has one cached.
    pub art: Option<String>,
}

/// The value of each `"key" "value"` line in a Valve KeyValues file (libraryfolders.vdf, appmanifest_*.acf).
/// The files nest, but the keys read here are unique enough to read line by line.
fn values<'a>(text: &'a str, key: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| {
            let parts: Vec<&str> = l.trim().split('"').collect();
            // `"key"\t\t"value"` splits into ["", key, "\t\t", value, ""]
            (parts.len() == 5 && parts[1].eq_ignore_ascii_case(key) && parts[2].trim().is_empty()).then(|| parts[3].replace("\\\\", "\\"))
        })
        .collect()
}

/// Steam's library folders: its own folder and each one in `libraryfolders.vdf`.
fn steam_libraries(steam: &Path) -> Vec<PathBuf> {
    let mut libs = vec![steam.to_path_buf()];
    if let Ok(t) = fs::read_to_string(steam.join("steamapps").join("libraryfolders.vdf")) {
        for p in values(&t, "path") {
            let p = PathBuf::from(p);
            if !libs.iter().any(|l| l.to_string_lossy().eq_ignore_ascii_case(&p.to_string_lossy())) { libs.push(p) }
        }
    }
    libs
}

/// Runtimes and tools Steam installs next to games: not games to play.
pub(crate) fn steam_tool(id: &str, name: &str) -> bool {
    ["228980", "1070560", "1391110", "1628350", "250820"].contains(&id)
        || name.starts_with("Proton") || name.starts_with("Steam Linux Runtime") || name.contains("Redistributable") || name.starts_with("Steamworks")
}

/// Steam's own tall cover on this PC: `<id>_library_600x900.jpg` in old versions, then `<id>\library_600x900.jpg`,
/// and now a folder per picture, `<id>\<hash>\library_capsule.jpg` (or the older name).
fn steam_art(cache: &Path, id: &str) -> Option<PathBuf> { steam_picture(cache, id, &["library_600x900_2x.jpg", "library_600x900.jpg", "library_capsule_2x.jpg", "library_capsule.jpg"], "library_600x900.jpg") }

/// The first of `names` in the game's folder or a folder in it, else `<id>_<flat>` of old versions.
fn steam_picture(cache: &Path, id: &str, names: &[&str], flat: &str) -> Option<PathBuf> {
    let home = cache.join(id);
    let mut dirs = vec![home.clone()];
    dirs.extend(fs::read_dir(&home).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()));
    names.iter().flat_map(|n| dirs.iter().map(move |d| d.join(n))).chain([cache.join(format!("{id}_{flat}"))]).find(|p| p.is_file())
}

/// One game in a Steam library.
pub(crate) struct SteamApp { pub id: String, pub name: String, pub dir: PathBuf, pub size: Option<u64> }

fn steam_apps(steam: &Path) -> Vec<SteamApp> {
    let mut out = vec![];
    for lib in steam_libraries(steam) {
        let Ok(dir) = fs::read_dir(lib.join("steamapps")) else { continue };
        for e in dir.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) { continue }
            let Ok(t) = fs::read_to_string(e.path()) else { continue };
            let first = |k: &str| values(&t, k).into_iter().next();
            let (Some(id), Some(name)) = (first("appid"), first("name")) else { continue };
            // StateFlags 4 is "fully installed"; a download in progress is not ready to play.
            let ready = first("StateFlags").and_then(|f| f.parse::<u32>().ok()).is_none_or(|f| f & 4 != 0);
            if !ready || steam_tool(&id, &name) || !id.chars().all(|c| c.is_ascii_digit()) { continue }
            let dir = first("installdir").map(|d| lib.join("steamapps").join("common").join(d)).unwrap_or_default();
            out.push(SteamApp { size: first("SizeOnDisk").and_then(|n| n.parse().ok()).filter(|n| *n > 0), id, name, dir });
        }
    }
    out
}

/// Steam's folder and the games in its libraries, for the finder.
pub(crate) fn steam_list() -> (PathBuf, Vec<SteamApp>) { steam_root().map(|r| { let all = steam_apps(&r); (r, all) }).unwrap_or_default() }

fn art_of(steam: &Path, id: &str) -> Option<String> { steam_art(&steam.join("appcache").join("librarycache"), id).map(|p| p.to_string_lossy().into_owned()) }
/// Steam's wide picture of a game, without its name on it.
fn wide_of(steam: &Path, id: &str) -> Option<String> {
    steam_picture(&steam.join("appcache").join("librarycache"), id, &["library_hero_2x.jpg", "library_hero.jpg"], "library_hero.jpg").map(|p| p.to_string_lossy().into_owned())
}

/// One manifest of Epic's: a finished game, no engine and no add-on.
pub(crate) fn epic_item(json: &str) -> Option<(Installed, serde_json::Value)> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let s = |k: &str| v[k].as_str().unwrap_or("").trim().to_string();
    let (name, ns, item, app, main) = (s("DisplayName"), s("CatalogNamespace"), s("CatalogItemId"), s("AppName"), s("MainGameAppName"));
    let extra = v["AppCategories"].as_array().is_some_and(|c| c.iter().any(|x| matches!(x.as_str(), Some("plugins" | "engines" | "addons")))) || !main.is_empty() && main != app;
    (!name.is_empty() && !app.is_empty() && !extra && v["bIsIncompleteInstall"].as_bool() != Some(true)).then(|| (Installed { name, source: "epic", id: format!("{ns}:{item}:{app}"), art: None }, v))
}

/// Steam's folder. Once found it is kept: the question starts `reg.exe`, and Games asks each time he comes back to it.
fn steam_root() -> Option<PathBuf> {
    static ROOT: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);
    let mut kept = ROOT.lock().unwrap_or_else(|e| e.into_inner());
    if kept.as_ref().is_none_or(|p| !p.is_dir()) { *kept = find_steam(); }
    kept.clone()
}
/// What Steam says about the time in each of its games, by its number: seconds in all, and the last day. It keeps this for each account
/// in `userdata\<account>\config\localconfig.vdf`; the account that played a game most counts.
pub fn steam_times() -> std::collections::HashMap<String, (u64, String)> {
    let mut out = std::collections::HashMap::new();
    for user in steam_root().and_then(|r| fs::read_dir(r.join("userdata")).ok()).into_iter().flatten().flatten() {
        let Ok(text) = fs::read_to_string(user.path().join(r"config\localconfig.vdf")) else { continue };
        for (id, t) in times(&text) { let had: &mut (u64, String) = out.entry(id).or_default(); if t.0 >= had.0 { *had = t; } }
    }
    out
}

/// `"apps" { "70" { "LastPlayed" "1766793600" "Playtime" "125" } }`: minutes, and seconds since 1970.
fn times(text: &str) -> Vec<(String, (u64, String))> {
    let (mut out, mut at, mut key): (Vec<(String, (u64, String))>, Vec<String>, String) = (vec![], vec![], String::new());
    for l in text.lines().map(str::trim) {
        let mut p = l.split('"').skip(1).step_by(2);
        match (l, p.next(), p.next()) {
            ("{", ..) => at.push(std::mem::take(&mut key)),
            ("}", ..) => { at.pop(); }
            (_, Some(k), None) => key = k.to_lowercase(),
            (_, Some(k), Some(v)) => {
                let [.., apps, id] = at.as_slice() else { continue };
                let Some(n) = v.parse::<i64>().ok().filter(|n| *n > 0 && apps == "apps") else { continue };
                if out.last().is_none_or(|o| o.0 != *id) { out.push((id.clone(), Default::default())); }
                let Some((_, t)) = out.last_mut() else { continue };
                if k.eq_ignore_ascii_case("Playtime") { t.0 = n as u64 * 60; }
                if k.eq_ignore_ascii_case("LastPlayed") { t.1 = chrono::DateTime::from_timestamp(n, 0).map(|d| d.with_timezone(&chrono::Local).date_naive().to_string()).unwrap_or_default(); }
            }
            _ => {}
        }
    }
    out
}

fn find_steam() -> Option<PathBuf> {
    let from_reg = crate::settings::reg(&["query", r"HKCU\Software\Valve\Steam", "/v", "SteamPath"])
        .and_then(|o| crate::settings::reg_value(&o)).map(|p| PathBuf::from(p.replace('/', "\\")));
    from_reg.into_iter().chain([PathBuf::from(r"C:\Program Files (x86)\Steam"), PathBuf::from(r"C:\Program Files\Steam")]).find(|p| p.is_dir())
}


/// A game on this computer, from the one finder behind Apps, Games and Playtime.
#[derive(Serialize, Debug)]
pub struct Game {
    #[serde(flatten)]
    game: Installed,
    /// The row it stands in: its shop, "" for the other games, none when its shop is not on this computer.
    shop: Option<&'static str>,
    /// Its own icon, when it was read already.
    icon: Option<String>,
    /// Its row on Apps, and the name its time has on Playtime.
    app: String,
    played: String,
    /// Steam's wide picture, when Steam has one cached.
    wide: Option<String>,
    /// Bytes on the disk as its shop or Windows wrote them, 0 when not known.
    size: u64,
}

/// A row on Apps as a game.
fn as_game(e: &crate::apps::installed::Entry, steam: Option<&Path>) -> Installed {
    // Steam's id and Epic's start through this module, as before. All others open like their row.
    let (source, id) = match crate::apps::find::steam_id(&e.command) { Some(n) => ("steam", n.to_string()), None if e.epic.contains(':') => ("epic", e.epic.clone()), None => (e.from, e.id.clone()) };
    let art = steam.filter(|_| source == "steam").and_then(|s| art_of(s, &id));
    Installed { name: e.name.clone(), source, id, art }
}
/// The rows on Apps that the Games page shows.
fn shown(e: &crate::apps::installed::Entry) -> bool { e.game && !e.hidden && !e.gone }
/// What he owns, so nothing offers it as new: also a game he hid on Apps, and one from Steam or Epic he marked as no game.
fn owned(e: &crate::apps::installed::Entry) -> bool { !e.gone && (e.game || e.epic.contains(':') || crate::apps::find::steam_id(&e.command).is_some()) }
fn rows(age: std::time::Duration, want: impl Fn(&crate::apps::installed::Entry) -> bool) -> Vec<crate::apps::installed::Entry> {
    let mut all: Vec<_> = crate::apps::installed::rows(age).into_iter().filter(want).collect();
    all.dedup_by(|a, b| a.name.eq_ignore_ascii_case(&b.name));
    all
}
/// The Steam app itself. Made-up apps have it.
fn steam_app() -> bool { crate::apps::pretend() || steam_root().is_some_and(|s| s.join("steam.exe").is_file()) }
fn steam_here() -> Option<PathBuf> { if crate::apps::pretend() { None } else { steam_root() } }

#[tauri::command(async)]
pub fn games_installed(app: tauri::AppHandle) -> Vec<Game> {
    use crate::apps::{find, icons};
    use tauri::Manager;
    let steam = steam_here();
    let cache = steam.as_ref().map(|s| s.join("appcache").join("librarycache")).filter(|c| c.is_dir());
    for d in cache.into_iter().chain([icons::dir()]) { let _ = app.asset_protocol_scope().allow_directory(&d, true); }
    let age = std::time::Duration::from_secs(60);
    let mut here = find::shops(&crate::apps::installed::rows(age));
    if !here.contains(&"steam") && steam_app() { here.push("steam"); }
    rows(age, shown).iter().map(|e| {
        let game = as_game(e, steam.as_deref());
        let wide = steam.as_deref().filter(|_| game.source == "steam").and_then(|s| wide_of(s, &game.id));
        Game { wide, size: e.size.unwrap_or(0), shop: find::shelf(game.source, &here), game, icon: icons::saved(e), app: e.id.clone(), played: find::called(e) }
    }).collect()
}

/// The same games for the process with no window (foryou.rs, updates): it knew only Steam's and Epic's, so a game of
/// another shop got no picture and was offered to him as new. It looks once an hour, as the search takes seconds.
pub(crate) fn installed() -> Vec<Installed> {
    let steam = steam_here();
    rows(std::time::Duration::from_secs(3600), owned).iter().map(|e| as_game(e, steam.as_deref())).collect()
}

/// The launcher link for a game. Only ids of the expected shape, so nothing else can be started.
fn launch_url(source: &str, id: &str) -> R<String> {
    match source {
        "steam" if !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()) => Ok(format!("steam://rungameid/{id}")),
        "epic" if id.split(':').count() == 3 && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | '_' | '.')) => {
            Ok(format!("com.epicgames.launcher://apps/{}?action=launch&silent=true", id.replace(':', "%3A")))
        }
        _ => Err(format!("Cannot start that game: {source} {id}")),
    }
}

/// The Steam app at the shop page of a game.
fn store_url(id: &str) -> R<String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) { return Err(format!("Not a number of Steam: {id}")); }
    Ok(format!("steam://store/{id}"))
}

/// Opens the Steam app at a game. False without Steam on this computer: the page then opens the web page and says so.
#[tauri::command(async)]
pub fn games_store(id: String) -> R<bool> {
    let url = store_url(&id)?;
    if !steam_app() { return Ok(false); }
    crate::apps::win::launch(&url, "", "").map(|_| true)
}

#[tauri::command(async)]
pub fn games_launch(source: String, id: String) -> R<()> {
    // A game without a launcher's own number opens like its row on Apps. An old file of Epic's can lack it too.
    let Ok(url) = launch_url(&source, &id) else { return crate::apps::installed::app_open(id) };
    crate::apps::win::launch(&url, "", "")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-games-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn put(d: &Path, rel: &str, text: &str) { let p = d.join(rel); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, text).unwrap(); }

    #[test]
    fn steam_tells_how_long_each_game_was_played() {
        let t = "\"UserLocalConfigStore\"\n{\n\t\"Software\"\n\t{\n\t\t\"apps\"\n\t\t{\n\t\t\t\"70\"\n\t\t\t{\n\t\t\t\t\"LastPlayed\"\t\t\"1766793600\"\n\t\t\t\t\"Playtime2wks\"\t\t\"5\"\n\t\t\t\t\"Playtime\"\t\t\"125\"\n\t\t\t\t\"cloud\"\n\t\t\t\t{\n\t\t\t\t\t\"Playtime\"\t\t\"9\"\n\t\t\t\t}\n\t\t\t}\n\t\t\t\"80\"\n\t\t\t{\n\t\t\t\t\"LastPlayed\"\t\t\"0\"\n\t\t\t}\n\t\t}\n\t}\n}\n";
        let got = times(t);
        assert_eq!(got.len(), 1);
        assert!(got[0].0 == "70" && got[0].1.0 == 125 * 60 && got[0].1.1.starts_with("2025-12-2"), "{got:?}");
        assert!(times("}\n}\n{\n\"a\" \"b\"").is_empty());
    }

    #[test]
    fn reads_valve_key_values() {
        let t = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t\t\"label\"\t\t\"\"\n\t}\n}\n";
        assert_eq!(values(t, "path"), vec![r"D:\SteamLibrary".to_string()]);
        assert!(values(t, "apps").is_empty());
    }

    #[test]
    fn lists_steam_and_epic_games() {
        let d = tmp("list");
        let steam = d.join("Steam");
        let lib2 = d.join("Lib2");
        put(&steam, "steamapps/libraryfolders.vdf", &format!("\"libraryfolders\"\n{{\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n", lib2.to_string_lossy().replace('\\', "\\\\")));
        put(&steam, "steamapps/appmanifest_1145360.acf", "\"AppState\"\n{\n\t\"appid\"\t\t\"1145360\"\n\t\"name\"\t\t\"Hades\"\n\t\"StateFlags\"\t\t\"4\"\n}\n");
        put(&steam, "steamapps/appmanifest_228980.acf", "\"AppState\"\n{\n\t\"appid\"\t\t\"228980\"\n\t\"name\"\t\t\"Steamworks Common Redistributables\"\n}\n");
        put(&lib2, "steamapps/appmanifest_620.acf", "\"AppState\"\n{\n\t\"appid\"\t\t\"620\"\n\t\"name\"\t\t\"Portal 2\"\n\t\"StateFlags\"\t\t\"4\"\n}\n");
        put(&lib2, "steamapps/appmanifest_730.acf", "\"AppState\"\n{\n\t\"appid\"\t\t\"730\"\n\t\"name\"\t\t\"Downloading\"\n\t\"StateFlags\"\t\t\"1026\"\n}\n");
        put(&steam, "appcache/librarycache/620_library_600x900.jpg", "x");
        put(&steam, "appcache/librarycache/1145360/0a1b/library_capsule.jpg", "x");
        put(&steam, "appcache/librarycache/1145360/0a1b/logo.png", "x");
        let epic = d.join("Manifests");
        put(&epic, "a.item", r#"{"DisplayName":"Fortnite","AppName":"Fortnite","CatalogNamespace":"fn","CatalogItemId":"4fe7","bIsIncompleteInstall":false}"#);
        put(&epic, "b.item", r#"{"DisplayName":"Unreal Engine","AppName":"UE_5","CatalogNamespace":"ue","CatalogItemId":"1","AppCategories":["engines"]}"#);
        put(&epic, "c.item", r#"{"DisplayName":"Half done","AppName":"Half","CatalogNamespace":"h","CatalogItemId":"1","bIsIncompleteInstall":true}"#);
        let mut all: Vec<_> = steam_apps(&steam).into_iter().map(|g| (g.name, g.id)).collect();
        all.sort();
        assert_eq!(all, [("Hades".to_string(), "1145360".to_string()), ("Portal 2".into(), "620".into())]);
        assert!(art_of(&steam, "620").is_some_and(|a| a.ends_with("620_library_600x900.jpg")));
        assert!(art_of(&steam, "1145360").is_some_and(|a| a.ends_with("library_capsule.jpg")));
        let epics: Vec<_> = ["a", "b", "c"].iter().filter_map(|n| epic_item(&fs::read_to_string(epic.join(format!("{n}.item"))).unwrap())).map(|g| (g.0.name, g.0.id)).collect();
        assert_eq!(epics, [("Fortnite".to_string(), "fn:4fe7:Fortnite".to_string())]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn finds_the_wide_picture_in_each_layout() {
        let d = tmp("wide");
        for f in ["620_library_hero.jpg", "730/library_hero.jpg", "1145360/0a1b/library_hero.jpg", "1145360/0a1b/library_hero_blur.jpg", "440/0a1b/library_hero_blur.jpg", "440/library_600x900.jpg"] { put(&d, &format!("appcache/librarycache/{f}"), "x"); }
        let at = |id: &str| wide_of(&d, id).map(|p| p.replace('\\', "/").rsplit_once("librarycache/").unwrap().1.to_string());
        assert_eq!(["620", "730", "1145360"].map(|id| at(id).unwrap()), ["620_library_hero.jpg", "730/library_hero.jpg", "1145360/0a1b/library_hero.jpg"]);
        assert_eq!((at("440"), at("1")), (None, None));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_hidden_game_is_still_owned() {
        use crate::apps::installed::Entry;
        let row = |f: fn(&mut Entry)| { let mut e = Entry::default(); f(&mut e); (shown(&e), owned(&e)) };
        assert_eq!(row(|e| e.game = true), (true, true));
        assert_eq!(row(|e| { e.game = true; e.hidden = true; }), (false, true));
        assert_eq!(row(|e| e.command = "steam.exe steam://uninstall/620".into()), (false, true), "he marked it as no game");
        assert_eq!(row(|_| {}), (false, false));
        assert_eq!(row(|e| { e.game = true; e.gone = true; }), (false, false));
    }

    #[test]
    fn launches_only_well_formed_ids() {
        assert_eq!(launch_url("steam", "620").unwrap(), "steam://rungameid/620");
        assert_eq!(launch_url("epic", "fn:4fe7:Fortnite").unwrap(), "com.epicgames.launcher://apps/fn%3A4fe7%3AFortnite?action=launch&silent=true");
        assert!(launch_url("steam", "620 & calc").is_err());
        assert!(launch_url("epic", "a:b").is_err());
        assert!(launch_url("file", "x").is_err());
        assert_eq!(store_url("367520").unwrap(), "steam://store/367520");
        for bad in ["", "620/x", "620 & calc", "-1"] { assert!(store_url(bad).is_err(), "{bad}"); }
    }
}

/// For fuzz.rs: the files of Steam and Epic.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    g.run("steam times", || drop(times(t)));
    g.run("epic_item", || drop(epic_item(t)));
}
