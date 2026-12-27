//! Add files buttons: pick films, clips or screenshots, or show and manga folders, and copy them into the
//! folder the page reads. Your originals stay where they are. A folder that is already there gets the new
//! files only, so a new season joins its show; nothing that is there is ever replaced.

use crate::captures::new_files;
use crate::library::{claim, free_name, media_dir, same_file, text, IMAGE, VIDEO};
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}};

type R<T> = Result<T, String>;

#[derive(Serialize, Debug, PartialEq, Default)]
pub struct Added { pub copied: u32, pub skipped: u32, pub into: String }

/// Temp name, then rename, so a half-copied film never shows on the page.
fn copy_file(from: &Path, to: &Path) -> R<()> {
    if let Some(d) = to.parent() { fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    let part = PathBuf::from(format!("{}.part", to.display()));
    if let Err(e) = fs::copy(from, &part).and_then(|_| claim(&part, to)) {
        let _ = fs::remove_file(&part);
        return Err(format!("Could not copy {}: {e}", from.display()));
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path, n: &mut Added) -> R<()> {
    for e in fs::read_dir(from).map_err(|e| format!("Could not read {}: {e}", from.display()))?.flatten() {
        let (p, t) = (e.path(), to.join(e.file_name()));
        if p.is_dir() { copy_tree(&p, &t, n)?; }
        else if t.exists() { n.skipped += 1; }
        else { copy_file(&p, &t)?; n.copied += 1; }
    }
    Ok(())
}

/// Copies each picked file or folder into `into`. The same file under the same name counts as there already.
pub fn copy_in(sources: &[PathBuf], into: &Path) -> R<Added> {
    let mut n = Added { into: into.to_string_lossy().into_owned(), ..Default::default() };
    // A folder around the library would be copied into itself without end.
    let low = |p: &Path| text(p).trim_end_matches('/').to_lowercase() + "/";
    if let Some(s) = sources.iter().find(|s| s.is_dir() && low(into).starts_with(&low(s))) {
        return Err(format!("{} holds your library itself. Choose the folder of one title.", s.file_name().map_or(s.to_string_lossy(), |n| n.to_string_lossy())));
    }
    for s in sources {
        let Some(name) = s.file_name() else { continue };
        if low(s).starts_with(&low(into)) { n.skipped += 1; continue; } // already in the folder
        if s.is_dir() { copy_tree(s, &into.join(name), &mut n)?; continue; }
        if same_file(s, &into.join(name)) { n.skipped += 1; continue; }
        copy_file(s, &free_name(into, &name.to_string_lossy()))?;
        n.copied += 1;
    }
    Ok(n)
}

/// Where each kind goes and what the picker offers.
fn target(kind: &str, game: &str) -> R<(PathBuf, bool, &'static [&'static str], &'static str)> {
    let game = crate::plan::file_stem(game);
    let per_game = |base: PathBuf| if game.is_empty() { base } else { base.join(&game) };
    Ok(match kind {
        "movies" => (media_dir().join("Movies"), false, VIDEO, "Choose films to add"),
        "series" => (media_dir().join("Series"), true, &[], "Choose show folders to add"),
        "anime" => (media_dir().join("Anime"), true, &[], "Choose anime folders to add"),
        "manga" => (media_dir().join("Manga"), true, &[], "Choose manga folders to add"),
        "comics" => (media_dir().join("Comics"), true, &[], "Choose comic folders to add"),
        "clips" => (per_game(new_files("clips")?), false, VIDEO, "Choose clips to add"),
        "shots" => (per_game(new_files("shots")?), false, IMAGE, "Choose screenshots to add"),
        _ => return Err(format!("Unknown kind: {kind}")),
    })
}

/// Opens the picker, then copies. None when you cancel.
#[tauri::command(async)]
pub fn media_add_files(window: tauri::WebviewWindow, kind: String, game: String) -> R<Option<Added>> {
    let (into, folders, types, title) = target(&kind, &game)?;
    let got = crate::picker::pick(&window, crate::picker::Pick { folders, many: true, title, types })?;
    if got.is_empty() { return Ok(None); }
    copy_in(&got, &into).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_and_folders_are_copied_in_and_nothing_is_replaced() {
        let d = std::env::temp_dir().join(format!("life-os-add-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let (src, lib) = (d.join("Downloads"), d.join("Media").join("Series"));
        for p in ["Show/Season 1", "Show/Season 2"] { fs::create_dir_all(src.join(p)).unwrap(); }
        fs::create_dir_all(lib.join("Show/Season 1")).unwrap();
        fs::write(src.join("Show/Season 1/e1.mkv"), "new e1").unwrap();
        fs::write(lib.join("Show/Season 1/e1.mkv"), "mine").unwrap();
        fs::write(src.join("Show/Season 2/e1.mkv"), "s2").unwrap();
        fs::write(src.join("Film.mp4"), "film").unwrap();
        assert!(copy_in(&[d.join("Media")], &lib).is_err() && copy_in(std::slice::from_ref(&lib), &lib).is_err() && !lib.join("Media").exists(), "a folder around the library is refused");
        let n = copy_in(&[src.join("Show"), src.join("Film.mp4")], &lib).unwrap();
        assert_eq!((n.copied, n.skipped), (2, 1));
        assert_eq!(fs::read_to_string(lib.join("Show/Season 1/e1.mkv")).unwrap(), "mine", "never replaced");
        assert_eq!(fs::read_to_string(lib.join("Show/Season 2/e1.mkv")).unwrap(), "s2");
        assert!(src.join("Film.mp4").exists(), "the original stays");
        // The same film again counts as there; a different one with the same name gets a free name.
        assert_eq!(copy_in(&[src.join("Film.mp4")], &lib).unwrap().skipped, 1);
        fs::write(src.join("Film.mp4"), "other cut").unwrap();
        copy_in(&[src.join("Film.mp4")], &lib).unwrap();
        assert_eq!(fs::read_to_string(lib.join("Film (2).mp4")).unwrap(), "other cut");
        assert_eq!(copy_in(&[lib.join("Film.mp4")], &lib).unwrap().skipped, 1, "a file already inside is left alone");
        fs::write(src.join("Film.mp4"), "FILM").unwrap();
        assert_eq!(copy_in(&[src.join("Film.mp4")], &lib).unwrap().copied, 1, "as long as the first one, but another film");
        assert!(copy_in(&[d.join("Media")], &lib).is_err(), "a folder cannot go into itself");
        assert!(!lib.join("Media").exists());
        assert!(!fs::read_dir(&lib).unwrap().flatten().any(|e| e.file_name().to_string_lossy().ends_with(".part")));
    }
}
