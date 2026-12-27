//! The owner's own wallpapers for the tab Wallpapers of Settings: read only, from two places in `02_Files\Pictures`.
//!   Wallpapers   pictures and moving ones (.mp4)
//!   loose files of Wallpaper Engine, `WallpaperEngineOverride_random*.jpg` for the desktop and `WallpaperEngineLockOverride_random*.jpg`
//!   for the lock screen. It saves both within a second, and the random part never matches, so the two are paired by their time.
//! The one in use is a copy as large as the screen, `%LOCALAPPDATA%\LifeOSDesktop\wall\own-<time>.jpg`, so the original can move or stay in the cloud.

use crate::library::{allow, clip, files, is_image, onedrive, stem, thumbs_dir, with_thumbs, Clip, Kid};
use std::{fs, path::{Path, PathBuf}};
use tauri::Manager;

/// The desktop and the lock picture of one change are saved this close to each other, in ms.
const PAIR: u64 = 3000;

fn pictures() -> PathBuf { onedrive().join(r"02_Files\Pictures") }
fn dir() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\wall") }
fn ok(p: &Path) -> bool { is_image(p) || p.extension().is_some_and(|x| x.eq_ignore_ascii_case("mp4")) }

/// Before the first page: the window asks for the picture in use at once.
pub fn ready(app: &tauri::AppHandle) { allow(app, &dir()); }

/// Newest first. `game` says where it comes from: "Wallpapers" or "Wallpaper Engine".
fn list(pictures: &Path) -> Vec<Clip> {
    let mut own: Vec<Kid> = vec![];
    files(&pictures.join("Wallpapers"), 2, ok, &mut own);
    let mut loose: Vec<Kid> = vec![];
    files(pictures, 0, |p| is_image(p) && stem(p).starts_with("WallpaperEngine") && stem(p).contains("Override"), &mut loose);
    let mut all: Vec<Clip> = own.iter().map(|k| clip("Wallpapers".into(), k)).collect();
    let (mut lock, desk): (Vec<Clip>, Vec<Clip>) = loose.iter().map(|k| clip("Wallpaper Engine".into(), k)).partition(|c| c.name.starts_with("WallpaperEngineLock"));
    // Each desktop picture takes the lock picture next to it in time. One with no partner is shown as well.
    for d in &desk {
        if let Some(i) = (0..lock.len()).filter(|&i| lock[i].mtime.abs_diff(d.mtime) <= PAIR).min_by_key(|&i| lock[i].mtime.abs_diff(d.mtime)) { lock.remove(i); }
    }
    all.extend(desk.into_iter().chain(lock));
    all.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| a.name.cmp(&b.name)));
    all
}

#[tauri::command(async)]
pub fn walls_list(app: tauri::AppHandle) -> Vec<Clip> {
    let p = pictures();
    allow(&app, &p.join("Wallpapers"));
    let all = list(&p);
    for c in all.iter().filter(|c| c.game != "Wallpapers") { let _ = app.asset_protocol_scope().allow_file(&c.path); }
    let t = thumbs_dir();
    let _ = fs::create_dir_all(&t);
    allow(&app, &t);
    with_thumbs(all, &t, &crate::previews::there(&t))
}

/// Keeps the picture in use (JPEG bytes in the body) and gives its path. The older ones go once the new one stands.
#[tauri::command(async)]
pub fn wall_save(app: tauri::AppHandle, req: tauri::ipc::Request<'_>) -> Result<String, String> {
    let tauri::ipc::InvokeBody::Raw(bytes) = req.body() else { return Err("No picture came.".into()) };
    let f = save_in(&dir(), bytes, crate::settings::read()["wall_own"].as_str().unwrap_or_default())?;
    allow(&app, &dir());
    Ok(crate::library::text(&f))
}

/// `named`: the picture the settings name. It stays until the next one: the settings can still fail to take the new name.
fn save_in(dir: &Path, bytes: &[u8], named: &str) -> Result<PathBuf, String> {
    if !bytes.starts_with(&[0xff, 0xd8]) || bytes.len() > 40 << 20 { return Err("This is not a picture Life OS can keep.".into()); }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let old: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    let mut at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    while dir.join(format!("own-{at}.jpg")).exists() { at += 1; }
    let (f, part) = (dir.join(format!("own-{at}.jpg")), dir.join(format!("own-{at}.part")));
    fs::write(&part, bytes).and_then(|_| fs::rename(&part, &f)).map_err(|e| e.to_string())?;
    for o in old.iter().filter(|o| o.file_name().is_some_and(|n| { let n = n.to_string_lossy(); n.starts_with("own-") && !named.ends_with(&*n) })) { let _ = fs::remove_file(o); }
    Ok(f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn put(p: PathBuf, ago: u64) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, b"x").unwrap();
        fs::File::options().write(true).open(&p).unwrap().set_modified(SystemTime::now() - Duration::from_millis(ago)).unwrap();
    }

    #[test]
    fn a_wallpaper_saved_twice_shows_once_and_other_pictures_stay_out() {
        let d = std::env::temp_dir().join(format!("life-os-walls-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        put(d.join("Wallpapers/hill.png"), 500_000);
        put(d.join("Wallpapers/rain.mp4"), 400_000);
        put(d.join("Wallpapers/notes.txt"), 1);
        put(d.join("WallpaperEngineOverride_randomAAA.jpg"), 60_000);
        put(d.join("WallpaperEngineLockOverride_randomBBB.jpg"), 59_300);
        put(d.join("WallpaperEngineOverride_randomCCC.jpg"), 30_000);
        put(d.join("WallpaperEngineLockOverride_randomDDD.jpg"), 10_000); // its partner is gone
        put(d.join("me.jpg"), 5);
        let names: Vec<String> = list(&d).into_iter().map(|c| c.name).collect();
        assert_eq!(names, ["WallpaperEngineLockOverride_randomDDD", "WallpaperEngineOverride_randomCCC", "WallpaperEngineOverride_randomAAA", "rain", "hill"]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn the_picture_in_the_settings_is_kept_and_only_a_picture() {
        let d = std::env::temp_dir().join(format!("life-os-wall-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        assert!(save_in(&d, b"GIF89a", "").is_err() && !d.exists());
        let a = save_in(&d, &[0xff, 0xd8, 1], "").unwrap();
        fs::write(d.join("other.txt"), "stays").unwrap();
        // The settings could not be saved, twice: they still name the first.
        let named = crate::library::text(&a);
        let b = save_in(&d, &[0xff, 0xd8, 2], &named).unwrap();
        let c = save_in(&d, &[0xff, 0xd8, 3], &named).unwrap();
        assert!(a != b && a.is_file() && !b.exists() && c.is_file());
        let e = save_in(&d, &[0xff, 0xd8, 4], &crate::library::text(&c)).unwrap();
        assert!(!a.exists() && c.is_file() && e.is_file() && d.join("other.txt").is_file());
        assert!(save_in(&d, b"no", "").is_err() && e.is_file(), "a bad one leaves the old one");
        let _ = fs::remove_dir_all(&d);
    }
}
