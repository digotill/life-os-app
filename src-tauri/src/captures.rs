//! The folders that clips and screenshots stand in. The two of `03_Gaming` are always shown, and so are those that Windows and Clipchamp
//! save to. In Settings, Capture he can choose another one for new files: the ones from before stay where they are and still show.
//!
//! Each file has one name for the albums, for hiding and for Undo. One of `03_Gaming` is `clips/<Game>/a.mp4`, as it always was. One of
//! another folder says which: `clips/~Clipchamp/<project>/Exports/a.mp4`. Under that name it also waits in `Photos\_private`.

use crate::library::{gaming, inside, media_dir, onedrive, rel, text, thumb_key};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

/// Folders that a program of Windows saves to, under OneDrive: the kind, the folder, its name in an album, and the only folder inside
/// of it that counts. A project of Clipchamp also holds the pieces that its film was made of.
const SAVED: &[(&str, &str, &str, &str)] = &[
    ("shots", r"02_Files\Pictures\Screenshots", "Windows", ""),
    ("clips", r"02_Files\Videos\Screen Recordings", "Screen Recordings", ""),
    ("clips", r"02_Files\Videos\Clipchamp", "Clipchamp", "Exports"),
];

/// `head` is what its files begin with in an album: `clips/` or `clips/~Clipchamp/`. `own`: he chose it himself.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Folder { pub dir: PathBuf, pub head: String, only: &'static str, own: bool }

impl Folder {
    /// The part after `clips/`, as the scan needs it.
    fn mark(&self) -> &str { self.head.split_once('/').map_or("", |x| x.1) }
    fn holds(&self, file: &Path) -> bool { file.strip_prefix(&self.dir).is_ok_and(|r| self.only.is_empty() || r.components().any(|c| c.as_os_str() == self.only)) }
    /// Its files as the pages know them.
    pub fn scan(&self, shots: bool) -> Vec<crate::library::Clip> {
        let mut v = crate::library::scan_under(&self.dir, self.mark(), shots);
        v.retain(|c| self.holds(Path::new(&c.path)));
        v
    }
}

fn low(p: &Path) -> String { text(p).trim_end_matches('/').to_lowercase() }
fn same(a: &Path, b: &Path) -> bool { low(a) == low(b) }
pub(crate) fn within(a: &Path, b: &Path) -> bool { format!("{}/", low(a)).starts_with(&format!("{}/", low(b))) }

fn chosen(kind: &str) -> Vec<PathBuf> { list(&crate::settings::read()["media_folders"], kind) }
fn list(all: &Value, kind: &str) -> Vec<PathBuf> { all[kind].as_array().into_iter().flatten().filter_map(Value::as_str).map(PathBuf::from).collect() }

/// The check for the settings file.
pub(crate) fn valid(v: &Value) -> bool {
    v.as_object().is_some_and(|o| o.iter().all(|(k, l)| ["clips", "shots"].contains(&k.as_str()) && l.as_array().is_some_and(|l| l.len() <= 20 && l.iter().all(|p| p.as_str().is_some_and(|p| p.len() < 400 && !p.starts_with(r"\\") && Path::new(p).is_absolute())))))
}

/// All folders of a kind. New files go to the first one.
fn all_in(od: &Path, kind: &str, chosen: &[PathBuf]) -> Vec<Folder> {
    let mut fixed = vec![Folder { dir: od.join(if kind == "clips" { r"03_Gaming\Clips" } else { r"03_Gaming\Screenshots" }), head: format!("{kind}/"), only: "", own: false }];
    fixed.extend(SAVED.iter().filter(|s| s.0 == kind).map(|(_, dir, name, only)| Folder { dir: od.join(dir), head: format!("{kind}/~{name}/"), only, own: false }));
    let mut all: Vec<Folder> = vec![];
    for dir in chosen.iter().filter(|d| within(d, od)) {
        if all.iter().any(|f| same(&f.dir, dir)) { continue; }
        // The same folder has the same name on both computers, where OneDrive may have another path.
        let own = || Folder { dir: dir.clone(), head: format!("{kind}/~{} {}/", dir.file_name().unwrap_or_default().to_string_lossy(), &thumb_key(&low(dir)[low(od).len()..], 0, 0)[..6]), only: "", own: true };
        match fixed.iter().position(|f| same(&f.dir, dir)) { Some(i) => all.push(fixed.remove(i)), None => all.push(own()) }
    }
    all.extend(fixed);
    if let Some(i) = all.iter().position(|f| f.only.is_empty()) { all[..=i].rotate_right(1); } // a part of Clipchamp takes no new files
    all
}
pub(crate) fn all(kind: &str) -> R<Vec<Folder>> { gaming(kind)?; Ok(all_in(&onedrive(), kind, &chosen(kind))) }
/// Where new files of this kind go.
pub(crate) fn new_files(kind: &str) -> R<PathBuf> { Ok(all(kind)?.swap_remove(0).dir) }

/// Every path must be a file in one of the folders of its kind. Gives each with its folder.
pub(crate) fn find(kind: &str, paths: &[String]) -> R<Vec<(Folder, PathBuf)>> {
    let all = all(kind)?;
    paths.iter().map(|p| find_in(&all, p).ok_or_else(|| format!("Not a file in the library: {p}"))).collect()
}
fn find_in(all: &[Folder], path: &str) -> Option<(Folder, PathBuf)> {
    all.iter().filter(|f| f.holds(Path::new(path))).find_map(|f| Some((f.clone(), inside(&f.dir, &[path.to_string()]).ok()?.pop()?)))
}

/// What a folder may not be, in words. `taken` are the folders that are shown already, `never` those with something else in them.
fn fits(od: &Path, dir: &Path, taken: &[&Folder], never: &[PathBuf]) -> R<()> {
    if !within(dir, od) || same(dir, od) { return Err(format!("Choose a folder inside {}. What you delete can only come back from there.", if crate::homedir::synced(od) { "OneDrive".into() } else { od.to_string_lossy() })); }
    if never.iter().any(|n| within(dir, n) || within(n, dir)) { return Err("That folder holds other things of Life OS. Choose one that is only for these files.".into()); }
    if let Some(f) = taken.iter().find(|f| within(dir, &f.dir) || within(&f.dir, dir)) { return Err(format!("That folder belongs to one that is shown already: {}. Choose another one.", rel(od, &f.dir))); }
    Ok(())
}

fn choose(kind: &str, dir: &Path) -> R<()> {
    let (od, mine, was) = (onedrive(), all(kind)?, chosen(kind));
    let known = mine.iter().find(|f| same(&f.dir, dir));
    if known.is_some_and(|f| !f.only.is_empty()) { return Err("Clipchamp keeps its own files there. Choose another one.".into()); }
    if known.is_none() {
        let other = all(if kind == "clips" { "shots" } else { "clips" })?;
        fits(&od, dir, &mine.iter().chain(&other).collect::<Vec<_>>(), &[crate::photos::photos_dir(), crate::notes::root(), media_dir(), od.join("_trash"), crate::review::roll()])?;
    }
    save(kind, std::iter::once(dir.to_path_buf()).chain(was.into_iter().filter(|d| !same(d, dir))).collect())
}
fn save(kind: &str, list: Vec<PathBuf>) -> R<()> {
    let mut v = crate::settings::read()["media_folders"].take();
    if !v.is_object() { v = json!({}); }
    v[kind] = json!(list.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>());
    crate::settings::put("media_folders", v).map(|_| ())
}

/// For Settings: every folder of a kind, the one for new files first, and whether he chose it.
pub(crate) fn told(kind: &str) -> Value { json!(all(kind).unwrap_or_default().iter().map(|f| json!({ "path": f.dir, "own": f.own })).collect::<Vec<_>>()) }

/// Asks for a folder. New screenshots or clips go there from now on. False when he cancels.
#[tauri::command(async)]
pub fn capture_folder(window: tauri::WebviewWindow, kind: String) -> R<bool> {
    let title = if kind == "clips" { "Where should new clips go?" } else { "Where should new screenshots go?" };
    let got = crate::picker::pick(&window, crate::picker::Pick { folders: true, many: false, title, types: &[] })?;
    let Some(dir) = got.first() else { return Ok(false) };
    if !dir.is_dir() { return Err("That folder is not there.".into()); }
    choose(&kind, dir).map(|()| true)
}

/// A folder that he chose before shows no longer. Nothing in it changes.
#[tauri::command(async)]
pub fn capture_folder_drop(kind: String, path: String) -> R<()> {
    let first = new_files(&kind)?;
    if same(&first, Path::new(&path)) { return Err("New files go there. Choose another folder first.".into()); }
    save(&kind, chosen(&kind).into_iter().filter(|d| !same(d, Path::new(&path))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn heads(all: &[Folder]) -> Vec<&str> { all.iter().map(|f| f.head.as_str()).collect() }

    #[test]
    fn new_files_go_to_the_first_and_all_others_still_show() {
        let od = Path::new(r"C:\Users\test\OneDrive");
        assert_eq!(heads(&all_in(od, "shots", &[])), ["shots/", "shots/~Windows/"]);
        assert_eq!(heads(&all_in(od, "clips", &[])), ["clips/", "clips/~Screen Recordings/", "clips/~Clipchamp/"]);
        let mine = all_in(od, "shots", &[od.join("Mine"), od.join(r"02_files\pictures\screenshots"), PathBuf::from(r"D:\Mine")]);
        assert!(mine[0].dir == od.join("Mine") && mine[0].own && mine[0].head.starts_with("shots/~Mine ") && mine.len() == 3, "{mine:?}");
        // The other computer has OneDrive somewhere else, and the album still finds it.
        assert_eq!(all_in(Path::new(r"D:\OneDrive"), "shots", &[PathBuf::from(r"D:\OneDrive\mine")])[0].head.to_lowercase(), mine[0].head.to_lowercase());
        assert_eq!(all_in(od, "clips", &[od.join(r"02_Files\Videos\Clipchamp")])[0].head, "clips/", "nothing new goes into Clipchamp");
        assert_eq!(all_in(od, "shots", &[od.join(r"02_Files\Pictures\Screenshots")])[0].head, "shots/~Windows/");
    }

    #[test]
    fn a_folder_with_other_things_is_refused() {
        let od = Path::new(r"C:\Users\test\OneDrive");
        let (all, never) = (all_in(od, "clips", &[]), [od.join(r"02_Files\Pictures\Photos")]);
        let ok = |p: &str| fits(od, Path::new(p), &all.iter().collect::<Vec<_>>(), &never).is_ok();
        assert!(ok(r"C:\Users\test\OneDrive\My clips") && ok(r"C:\Users\test\OneDrive\02_Files\Videos\Mine"));
        for bad in [r"D:\Clips", r"C:\Users\test\OneDrive", r"C:\Users\test\OneDrive2\Clips", r"C:\Users\test\OneDrive\02_Files\Pictures", r"C:\Users\test\OneDrive\02_files\pictures\photos\_private", r"C:\Users\test\OneDrive\02_Files\Videos", r"C:\Users\test\OneDrive\03_Gaming\Clips\Tiles"] { assert!(!ok(bad), "{bad}"); }
        assert!(valid(&json!({ "clips": [r"C:\a"] })) && !valid(&json!({ "clips": ["a"] })) && !valid(&json!({ "photos": [] })) && !valid(&json!([])));
    }

    #[test]
    fn what_other_programs_save_is_found_with_its_game() {
        let od = std::env::temp_dir().join(format!("life-os-captures-{}", std::process::id()));
        let _ = fs::remove_dir_all(&od);
        for f in [r"02_Files\Pictures\Screenshots\Screenshot 2026-11-02 101112.png", r"02_Files\Pictures\Screenshots\2026-09\Screenshot 2026-09-02 101112.png", r"02_Files\Pictures\Screenshots\Tiles\Tiles 2026-11-02 10-11-12.png",
            r"02_Files\Videos\Clipchamp\Trip\Exports\Trip.mp4", r"02_Files\Videos\Clipchamp\Trip\raw.mp4", r"02_Files\Videos\Screen Recordings\Screen Recording 2026-11-26 101112.mp4", r"03_Gaming\Clips\Tiles\a.mp4"] {
            let p = od.join(f);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, "x").unwrap();
        }
        let of = |kind: &str| { let mut v: Vec<(String, String)> = all_in(&od, kind, &[]).iter().flat_map(|f| f.scan(kind == "shots")).map(|c| (c.name, c.game)).collect(); v.sort(); v };
        let is = |l: &[(&str, &str)]| l.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
        assert_eq!(of("shots"), is(&[("Screenshot 2026-09-02 101112", "Desktop"), ("Screenshot 2026-11-02 101112", "Desktop"), ("Tiles 2026-11-02 10-11-12", "Tiles")]));
        assert_eq!(of("clips"), is(&[("Screen Recording 2026-11-26 101112", "Desktop"), ("Trip", "Desktop"), ("a", "Tiles")]));
        let all = all_in(&od, "clips", &[]);
        assert_eq!(find_in(&all, &text(&od.join(r"02_Files\Videos\Clipchamp\Trip\Exports\Trip.mp4"))).unwrap().0.head, "clips/~Clipchamp/");
        assert!(find_in(&all, &text(&od.join(r"02_Files\Videos\Clipchamp\Trip\raw.mp4"))).is_none() && find_in(&all, &text(&od.join(r"02_Files\Pictures\Screenshots\Tiles\Tiles 2026-11-02 10-11-12.png"))).is_none());
        fs::remove_dir_all(&od).unwrap();
    }
}
