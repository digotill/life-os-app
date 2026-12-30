//! Things put away: goals, projects, work, trips, lists and notes moved to `<folder>\archive\`.
//! PC > Bin lists them; Restore moves one back to its folder, under a free name if the old one is taken. A goal comes back as a project.

use crate::notes::{read, root};
use serde::Serialize;
use std::{fs, path::Path, time::UNIX_EPOCH};

type R<T> = Result<T, String>;

const KINDS: [(&str, &str); 7] = [("sections", "Section"), ("goals", "Goal"), ("projects", "Project"), ("work", "Project"), ("trips", "Trip"), ("lists", "List"), ("notes", "Note")];

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Shelved { pub file: String, pub kind: String, pub title: String, pub at: u64 }

/// The first `# ` line, else the file name.
fn title_of(text: &str, stem: &str) -> String {
    text.lines().find_map(|l| l.strip_prefix("# ")).map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).unwrap_or_else(|| stem.to_string())
}

/// Everything put away, newest first.
pub fn shelved_in(dir: &Path) -> R<Vec<Shelved>> {
    let mut out = vec![];
    for (folder, kind) in KINDS {
        let Ok(rd) = fs::read_dir(dir.join(folder).join("archive")) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if !p.is_file() || p.extension().is_none_or(|x| !x.eq_ignore_ascii_case("md")) { continue; }
            let stem = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let at = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64);
            let text = read(&p).unwrap_or_default();
            out.push(Shelved { file: format!("{folder}/archive/{stem}.md"), kind: kind.into(), title: title_of(&text, &stem), at });
        }
    }
    out.sort_by(|a, b| b.at.cmp(&a.at).then(a.title.cmp(&b.title)));
    Ok(out)
}

/// Moves `<folder>/archive/<name>.md` back to `<folder>/`. Returns the file it now has.
pub fn restore_in(dir: &Path, file: &str) -> R<String> {
    let bad = || format!("Not a put away file: {file}");
    let (folder, rest) = file.split_once("/archive/").ok_or_else(bad)?;
    if !KINDS.iter().any(|(f, _)| *f == folder) { return Err(bad()); }
    let stem = rest.strip_suffix(".md").ok_or_else(bad)?;
    if stem.trim_matches('.').trim().is_empty() || stem.chars().any(|c| "<>:\"/\\|?*".contains(c) || c.is_control()) { return Err(bad()); }
    let from = dir.join(folder).join("archive").join(format!("{stem}.md"));
    if !from.is_file() { return Err("It is not there any more. Reload.".into()); }
    // With the whole name it has: a number at the end is often its own, as in `Budget 2026`.
    let mut name = stem.to_string();
    let mut n = 1;
    while dir.join(folder).join(format!("{name}.md")).exists() { n += 1; name = format!("{stem} {n}"); }
    let to = dir.join(folder).join(format!("{name}.md"));
    crate::notes::claim(&from, &to).map_err(|e| format!("Could not move {}: {e}", from.display()))?;
    Ok(format!("{folder}/{name}.md"))
}

#[tauri::command(async)]
pub fn shelf_list() -> R<Vec<Shelved>> { shelved_in(&root()) }

#[tauri::command(async)]
pub fn shelf_restore(file: String) -> R<String> { let _saving = crate::notes::saving(); crate::goals::back(&root(), &restore_in(&root(), &file)?) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_away_things_are_listed_and_go_back() {
        let d = std::env::temp_dir().join(format!("life-os-shelf-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        for f in ["goals/archive", "notes/archive", "trips"] { fs::create_dir_all(d.join(f)).unwrap(); }
        fs::write(d.join("goals/archive/Run 10k.md"), "# Run my first 10k\n\n- [ ] Buy shoes\n").unwrap();
        fs::write(d.join("goals/archive/Run 10k 2.md"), "no title\n").unwrap();
        fs::write(d.join("notes/archive/Wifi.md"), "# Wi-Fi\n").unwrap();
        fs::write(d.join("goals/archive/skip.txt"), "x").unwrap();
        let all = shelved_in(&d).unwrap();
        assert_eq!(all.len(), 3);
        assert!(all.iter().any(|s| s.title == "Run my first 10k" && s.kind == "Goal" && s.file == "goals/archive/Run 10k.md"));
        assert!(all.iter().any(|s| s.title == "Run 10k 2"));
        assert_eq!(restore_in(&d, "goals/archive/Run 10k.md").unwrap(), "goals/Run 10k.md");
        // The second copy goes back under a free name, never over the first.
        assert_eq!(restore_in(&d, "goals/archive/Run 10k 2.md").unwrap(), "goals/Run 10k 2.md");
        assert!(fs::read_to_string(d.join("goals/Run 10k.md")).unwrap().contains("Buy shoes"));
        assert!(restore_in(&d, "goals/archive/Run 10k.md").is_err(), "gone already");
        fs::write(d.join("goals/archive/Budget 2026.md"), "# Budget\n").unwrap();
        assert_eq!(restore_in(&d, "goals/archive/Budget 2026.md").unwrap(), "goals/Budget 2026.md");
        for bad in ["money/archive/x.md", "goals/archive/../x.md", "goals/archive/a\\b.md", "goals/x.md", "goals/archive/.md"] {
            assert!(restore_in(&d, bad).is_err(), "{bad}");
        }
        assert_eq!(shelved_in(&d).unwrap().len(), 1);
    }
}
