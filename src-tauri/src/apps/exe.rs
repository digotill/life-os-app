//! What a program file is, read from the file and its folder: with a window or for a terminal, a helper, the main one of a
//! folder, a game by the engine beside it. Nothing is started.

use crate::pc::files::{game_of, DESKTOP};
use std::path::{Path, PathBuf};

/// The words of a name, in small letters.
pub fn words(name: &str) -> String {
    name.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// A name without its version and its bits, so "Python 3.13.1 (64-bit)" stays the same app after an update. "Portal 2" keeps its 2.
pub fn key(name: &str) -> String {
    let plain: Vec<_> = name.to_lowercase().split_whitespace().filter(|w| {
        let w = w.trim_matches(|c: char| "()[]-,".contains(c)).trim_start_matches('v');
        !(w.contains('.') && w.chars().all(|c| c.is_ascii_digit() || c == '.')) && !["x64", "x86", "64-bit", "32-bit", "amd64", "version"].contains(&w)
    }).map(String::from).collect();
    let k = words(&plain.join(" "));
    if k.is_empty() { words(name) } else { k }
}

/// The version in a name: "3.13.1" of "Python 3.13.1 (64-bit)".
pub fn version(name: &str) -> Option<String> {
    name.split_whitespace().map(|w| w.trim_matches(|c: char| "()[]-,v".contains(c))).find(|w| w.contains('.') && w.chars().all(|c| c.is_ascii_digit() || c == '.') && w.len() > 1).map(String::from)
}

/// The name begins with these whole words.
pub fn begins(name: &str, start: &str) -> bool { start.len() >= 3 && (name == start || name.starts_with(&format!("{start} "))) }

/// The program has the name of the app, or a part of it: `chess.exe` of "Chess Club".
pub fn fits(program: &Path, name: &str) -> bool {
    let (s, want) = (squeezed(&stem(&program.to_string_lossy())), squeezed(name));
    s.len() >= 3 && want.len() >= 3 && (want.contains(&s) || s.contains(&want))
}

fn squeezed(s: &str) -> String { s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect() }

/// The same folder, or one inside it.
pub fn within(path: &str, dir: &str) -> bool {
    let (p, d) = (path.replace('/', "\\").to_lowercase(), dir.replace('/', "\\").to_lowercase());
    let (p, d) = (p.trim_end_matches('\\'), d.trim_end_matches('\\'));
    !d.is_empty() && (p == d || p.strip_prefix(d).is_some_and(|r| r.starts_with('\\')))
}

/// Some(true): a program with a window. Some(false): one for a terminal. None: no program, or it cannot be read.
pub fn window(path: &Path) -> Option<bool> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let mut dos = [0u8; 64];
    f.read_exact(&mut dos).ok()?;
    if &dos[..2] != b"MZ" { return None; }
    f.seek(SeekFrom::Start(u32::from_le_bytes(dos[60..64].try_into().ok()?) as u64)).ok()?;
    let mut pe = [0u8; 94];
    f.read_exact(&mut pe).ok()?;
    let word = |at: usize| u16::from_le_bytes([pe[at], pe[at + 1]]);
    if &pe[..4] != b"PE\0\0" || word(22) & 0x2000 != 0 { return None; } // 0x2000: a library
    match word(24 + 68) { 2 => Some(true), 3 => Some(false), _ => None }
}

fn stem(path: &str) -> String { path.rsplit(['\\', '/']).next().unwrap_or_default().to_lowercase().trim_end_matches(".exe").to_string() }

/// Setup, uninstall, update, crash and service programs: never what opens an app. An uninstaller that is the app itself counts.
pub fn helper(path: &str, app: &str) -> bool {
    let (s, app, low) = (stem(path), app.to_lowercase(), path.to_lowercase());
    if s == "riotclientservices" { return false; } // the Riot Client itself
    let named = |w: &str| app.contains(w);
    ["setup", "redist", "crash", "bugreport", "subprocess", "helper", "service", "elevat", "easyanticheat", "battleye", "prereq", "webhelper"].iter().any(|w| s.contains(w) && (["setup", "service"].contains(w) || !named(w)))
        || (s.contains("install") || s.starts_with("unins")) && !named("uninstaller")
        || (s.starts_with("update") || s.contains("updater")) && !named("update")
        || low.contains(r"\package cache\") || low.contains(r"\windows\installer\")
}

#[derive(Debug, Clone)]
pub struct Program { pub path: PathBuf, pub window: bool, depth: usize, size: u64 }

const SKIP: &[&str] = &["_commonredist", "commonredist", "redist", "redistributables", "directx", "dotnet", "vcredist", "__installer", "installer", "easyanticheat", "battleye", "node_modules", "jre", "engine", "__pycache__", "$recycle.bin"];

/// The programs in a folder, `deep` folders down. It stops after 4000 files: a games folder can hold millions.
pub fn programs(dir: &Path, deep: usize) -> Vec<Program> {
    fn walk(dir: &Path, depth: usize, deep: usize, left: &mut usize, out: &mut Vec<Program>) {
        let mut below = Vec::new();
        for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if *left == 0 { return; }
            *left -= 1;
            let (p, name) = (f.path(), f.file_name().to_string_lossy().to_lowercase());
            match f.file_type() {
                Ok(t) if t.is_dir() => if depth < deep && !SKIP.contains(&name.as_str()) { below.push(p); },
                Ok(_) if name.ends_with(".exe") => if let Some(window) = window(&p) { out.push(Program { window, depth, size: f.metadata().map_or(0, |m| m.len()), path: p }); },
                _ => {}
            }
        }
        for p in below { walk(&p, depth + 1, deep, left, out); } // the files near the top first
    }
    let mut out = Vec::new();
    walk(dir, 0, deep, &mut 4000, &mut out);
    out
}

/// What a game leaves beside its program: its engine, or its store's library.
pub fn engine(exe: &Path) -> bool {
    const FILES: &[&str] = &["unityplayer.dll", "gameassembly.dll", "steam_api.dll", "steam_api64.dll", "steam_appid.txt", "data.win", "bink2w64.dll", "binkw32.dll", "binkw64.dll", "fmod.dll", "fmodex.dll", "fmodex64.dll", "eossdk-win64-shipping.dll"];
    let s = stem(&exe.to_string_lossy());
    if s.contains("-win64-shipping") || s.contains("-wingdk-shipping") || s.contains("-win32-shipping") { return true; }
    let Some(dir) = exe.parent() else { return false };
    let own = [format!("{s}.pck"), format!("{s}_data"), "renpy".into()]; // Godot, Unity, Ren'Py
    std::fs::read_dir(dir).into_iter().flatten().flatten().take(2000).any(|f| {
        let n = f.file_name().to_string_lossy().to_lowercase();
        FILES.contains(&n.as_str()) || own.contains(&n)
    })
}

/// The program of a folder that opens what the folder is: its name fits, it is near the top and it is big. Helpers never count.
pub fn main(all: &[Program], name: &str, window: bool) -> Option<PathBuf> {
    let want = squeezed(name);
    let most = all.iter().map(|p| p.size).max().unwrap_or(1).max(1);
    let score = |p: &Program| {
        let text = p.path.to_string_lossy();
        let s = squeezed(&stem(&text));
        let fits = if s == want { 60 } else if fits(&p.path, name) { 30 } else { 0 };
        let known = if game_of(&stem(&text)) != DESKTOP { 50 } else { 0 };
        let data = if p.path.with_file_name(format!("{}_Data", p.path.file_stem().unwrap_or_default().to_string_lossy())).is_dir() { 40 } else { 0 };
        let side = if ["config", "settings", "server", "editor", "benchmark", "report", "tool"].iter().any(|w| s.contains(w) && !want.contains(w)) { 40 } else if s.contains("launcher") && !want.contains("launcher") { 15 } else { 0 };
        fits + known + data - side - 8 * p.depth as i64 + (p.size * 15 / most) as i64
    };
    all.iter().filter(|p| p.window == window && !helper(&p.path.to_string_lossy(), name)).max_by(|a, b| score(a).cmp(&score(b)).then_with(|| b.path.cmp(&a.path))).map(|p| p.path.clone())
}

/// The uninstaller a game brought along, for one that wrote no uninstall entry.
pub fn uninstaller(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir).ok()?.flatten().map(|f| f.path()).find(|p| { let s = stem(&p.to_string_lossy()); s.starts_with("unins") && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")) && window(p).is_some() })
}

/// Made-up program files for the tests: only the parts of a head that are read, then `size` bytes.
#[cfg(test)]
pub fn fake(path: &Path, window: bool, size: usize) -> PathBuf {
    let mut b = vec![0u8; 64 + 94 + size];
    b[..2].copy_from_slice(b"MZ");
    b[60] = 64;
    b[64..68].copy_from_slice(b"PE\0\0");
    b[64 + 92] = if window { 2 } else { 3 };
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b).unwrap();
    path.to_path_buf()
}

#[cfg(test)]
pub fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("life-os-apps-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_says_if_it_has_a_window() {
        let d = tmp("window");
        assert_eq!(window(&fake(&d.join("a.exe"), true, 0)), Some(true));
        assert_eq!(window(&fake(&d.join("b.exe"), false, 0)), Some(false));
        std::fs::write(d.join("c.exe"), "MZ").unwrap();
        std::fs::write(d.join("d.exe"), [b'x'; 400]).unwrap();
        for bad in ["c.exe", "d.exe", "none.exe"] { assert_eq!(window(&d.join(bad)), None, "{bad}"); }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn helpers_never_open_an_app() {
        for (p, app) in [(r"C:\A\unins000.exe", "A"), (r"C:\A\Uninstall.exe", "A"), (r"C:\A\setup.exe", "Visual Studio Installer"), (r"C:\A\winsdksetup.exe", "Windows SDK"), (r"C:\A\Update.exe", "A"), (r"C:\A\UnityCrashHandler64.exe", "A"),
            (r"C:\A\Lenovo.VantageService.exe", "Lenovo Vantage Service"), (r"C:\ProgramData\Package Cache\{1}\app.exe", "A"), (r"C:\Windows\Installer\{1}\icon.exe", "A"), (r"C:\A\vs_installer.exe", "Visual Studio Installer")] { assert!(helper(p, app), "{p}"); }
        for (p, app) in [(r"C:\A\playclient.exe", "Erakantos"), (r"C:\A\RevoUninstaller.exe", "Revo Uninstaller"), (r"C:\A\Notes.exe", "Notes"), (r"C:\A\RiotClientServices.exe", "Riot Client"), (r"C:\A\UpdateHub.exe", "Update Hub")] { assert!(!helper(p, app), "{p}"); }
    }

    #[test]
    fn a_name_keeps_its_key_after_an_update() {
        assert_eq!(key("Python 3.13.1 (64-bit)"), key("Python 3.14.0 (64-bit)"));
        assert_eq!(key("7-Zip 24.08 (x64)"), "7 zip");
        assert_eq!(key("Portal 2"), "portal 2");
        assert_eq!((version("Python 3.13.1 (64-bit)").as_deref(), version("Portal 2"), version("Notes v1.2").as_deref()), (Some("3.13.1"), None, Some("1.2")));
        assert_eq!(key("1.5"), "1 5"); // nothing else is left of it
        assert!(begins("git bash", "git") && !begins("github desktop", "git") && !begins("go", "go"));
        assert!(within(r"C:\Games\Tiles\bin", r"c:\games\tiles\") && within(r"C:/Games/Tiles", r"C:\Games\Tiles") && !within(r"C:\Games\Tiles 2", r"C:\Games\Tiles") && !within(r"C:\x", ""));
    }

    #[test]
    fn the_main_program_of_a_game_folder() {
        let d = tmp("main");
        // Erakantos: its program has another name, beside its uninstaller.
        let own = fake(&d.join(r"Erakantos\playclient.exe"), true, 900);
        fake(&d.join(r"Erakantos\unins000.exe"), true, 9000);
        fake(&d.join(r"Erakantos\tools\packer.exe"), false, 9000);
        let of = |n: &str| main(&programs(&d.join(n), 3), n, true);
        assert_eq!(of("Erakantos"), Some(own));
        assert!(uninstaller(&d.join("Erakantos")).is_some_and(|p| p.ends_with("unins000.exe")));
        // Unity: the program with its _Data folder, not the crash handler. Unreal: the small starter at the top.
        let unity = fake(&d.join(r"Kart\Racer.exe"), true, 10);
        std::fs::create_dir_all(d.join(r"Kart\Racer_Data")).unwrap();
        std::fs::write(d.join(r"Kart\UnityPlayer.dll"), "x").unwrap();
        fake(&d.join(r"Kart\UnityCrashHandler64.exe"), true, 5000);
        fake(&d.join(r"Kart\ServerConfig.exe"), true, 5000);
        assert_eq!(of("Kart"), Some(unity.clone()));
        let top = fake(&d.join(r"Sky Boat\SkyBoat.exe"), true, 10);
        let real = fake(&d.join(r"Sky Boat\SkyBoat\Binaries\Win64\SkyBoat-Win64-Shipping.exe"), true, 9000);
        assert_eq!(of("Sky Boat"), Some(top.clone()));
        assert!(engine(&unity) && engine(&real) && !engine(&top));
        // Only files, or only setup programs: no game.
        fake(&d.join(r"Downloads\setup.exe"), true, 10);
        assert_eq!(of("Downloads"), None);
        std::fs::remove_dir_all(d).unwrap();
    }
}
