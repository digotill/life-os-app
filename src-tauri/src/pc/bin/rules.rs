//! What stays shut in the bin. A thing is private when it was behind the PIN before it was deleted, or when Search does not see it
//! either. Such a thing has no name, no picture and no path on the page before the PIN, only a number (`bin.rs`).

use std::collections::HashSet;

/// Where the folders are that this asks for, in small letters.
#[derive(Clone, Debug)]
pub struct Places { onedrive: String, /** what that folder is called on the page: "OneDrive", or the name of the one he chose */ pub label: String, life: String, home: String, profile: String, users: String }

/// These lie behind the PIN, wherever they are.
const SHUT: [&str; 2] = ["_private", "_documents"];

fn low(p: &str) -> String { p.replace('/', "\\").trim_end_matches('\\').to_lowercase() }
/// `path` below `dir`, or None. `C:\ab` is not below `C:\a`.
fn below<'a>(path: &'a str, dir: &str) -> Option<&'a str> {
    if dir.len() < 3 || !path.get(..dir.len())?.eq_ignore_ascii_case(dir) && low(path.get(..dir.len())?) != dir { return None; }
    path[dir.len()..].strip_prefix('\\')
}

impl Places {
    pub fn new(onedrive: &str, life: &str, home: &str, profile: &str) -> Places {
        let profile = low(profile);
        Places { onedrive: low(onedrive), label: onedrive.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or("").to_string(), life: low(life.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or("")), home: low(home), users: profile.rsplit_once('\\').map(|p| p.0.to_string()).unwrap_or_default(), profile }
    }
    pub fn here() -> Places {
        let var = |n: &str| std::env::var(n).unwrap_or_default();
        Places::new(&crate::library::onedrive().to_string_lossy(), &crate::notes::root().to_string_lossy(), &format!(r"{}\LifeOSDesktop", var("LOCALAPPDATA")), &var("USERPROFILE"))
    }

    /// Was this path behind the PIN, or out of Search?
    pub fn private(&self, was: &str) -> bool {
        let was = low(was);
        let parts: Vec<&str> = was.split('\\').filter(|p| !p.is_empty()).collect();
        let Some(name) = parts.last() else { return false };
        if parts.iter().any(|p| SHUT.iter().any(|s| p.starts_with(s))) { return true; }
        // The folder of the app itself: keys, the clipboard, chats. And the code of Documents, which has this name when it is saved.
        if was == self.home || below(&was, &self.home).is_some() || name.starts_with("life os documents code") { return true; }
        // The log of the app's bin has every name in it.
        if name.starts_with("manifest") && name.ends_with(".md") && parts.contains(&"_trash") { return true; }
        // In the data folder, "_" and "." in front keep a name out of Search (notes::hidden), such as notes on health. The same under `_trash`.
        parts.iter().position(|p| *p == self.life).is_some_and(|i| parts[i + 1..].iter().any(|p| p.starts_with(['_', '.'])))
    }

    /// The folder of a thing as the page says it: from your own folder on, with "/". A folder of someone else on this PC has no name.
    pub fn shown(&self, folder: &str) -> String {
        if low(folder) == self.profile { return "Your folder".into(); }
        if let Some(d) = below(folder, &self.onedrive) { return format!("{}/{}", self.label, d.replace('\\', "/")); }
        if low(folder) == self.onedrive { return self.label.clone(); }
        if let Some(d) = below(folder, &self.profile) { return d.replace('\\', "/"); }
        if below(folder, &self.users).is_some_and(|d| !low(d).starts_with("public")) { return "A folder of another user".into(); }
        folder.to_string()
    }

    /// The day in `<OneDrive>\_trash\<day>`, or in the same folder of the review of new photos, when this is such a day or lies in one, and
    /// whether it is the whole day.
    pub fn day(&self, was: &str) -> Option<(String, bool)> {
        let rest = below(was, &format!(r"{}\_trash", self.onedrive)).or_else(|| below(was, &format!(r"{}\{}\_trash", self.profile, low(crate::review::FOLDER))))?;
        let (day, more) = rest.split_once('\\').map_or((rest, false), |(d, _)| (d, true));
        chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").is_ok().then(|| (day.to_string(), !more))
    }

    /// The 16 signs of a paper of Documents and which half this is, `card` or `file`, for one that Life OS put into the bin.
    pub fn paper<'a>(&self, was: &'a str) -> Option<(&'a str, &'a str)> {
        let (dir, name) = was.rsplit_once('\\')?;
        let (id, half) = name.split_once('.')?;
        let dir = low(dir);
        (matches!(half, "card" | "file") && id.len() >= 16 && (dir.ends_with(r"\_documents") || dir.ends_with(r"\_documents\_gone"))).then_some((id, half))
    }
}

/// A photo or a PDF with exactly the size of a paper in Documents: the file that the paper came from, or a copy that was taken out.
/// Its name would tell what the locked paper is.
pub fn like_a_paper(name: &str, size: u64, papers: &HashSet<u64>) -> bool {
    let end = name.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
    matches!(end.as_str(), "jpg" | "jpeg" | "png" | "webp" | "pdf") && papers.contains(&size)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The made-up user of the tests, on disk T.
    pub fn places() -> Places { Places::new(r"T:\Users\test\OneDrive", r"T:\Users\test\OneDrive\01_Personal\Life OS", r"T:\Users\test\AppData\Local\LifeOSDesktop", r"T:\Users\test") }

    #[test]
    fn what_was_behind_the_pin_is_private() {
        let p = places();
        for shut in [
            r"T:\Users\test\OneDrive\02_Files\Pictures\Photos\_private\2026\beach.jpg", r"T:\Users\test\OneDrive\02_Files\Pictures\Photos\_PRIVATE", r"t:\users\TEST\onedrive\02_files\pictures\photos\_Private.\a.png",
            r"T:\Users\test\OneDrive\03_Gaming\Clips\_private\a.mp4", r"T:\Users\test\OneDrive\_trash\2026-12-01\02_Files\Pictures\Photos\_private\a.jpg",
            r"T:\Users\test\OneDrive\01_Personal\Life OS\_documents\0123456789abcdef.card", r"T:\Users\test\OneDrive\01_Personal\Life OS\_documents\_gone\0123456789abcdef.file", r"T:\Users\test\OneDrive\01_Personal\Life OS\_documents",
            r"T:\Users\test\OneDrive\01_Personal\Life OS\_body\body.md", r"T:\Users\test\OneDrive\01_Personal\Life OS\_body-LAPTOP\body.md", r"T:\Users\test\OneDrive\01_Personal\Life OS\_app-settings.json", r"T:\Users\test\OneDrive\01_Personal\Life OS\notes\_secret.md",
            r"T:\Users\test\OneDrive\01_Personal\Life OS\notes\.secret.md", r"T:\Users\test\OneDrive\_trash\2026-12-01\01_Personal\Life OS\_body\body.lines.json", r"T:\Users\test\OneDrive\_trash\manifest.md", r"T:\Users\test\OneDrive\_trash\manifest-LAPTOP.md",
            r"T:\Users\test\AppData\Local\LifeOSDesktop\private.key", r"T:\Users\test\AppData\Local\LifeOSDesktop", r"T:\Users\test\Desktop\Life OS documents code.txt", r"T:\Users\test\Downloads\Life OS documents code (2).txt",
            "T:/Users/test/OneDrive/01_Personal/Life OS/_body/body.md", r"D:\Old\Life OS\_body\body.md",
        ] { assert!(p.private(shut), "{shut}"); }
        for open in [
            r"T:\Users\test\OneDrive\02_Files\Pictures\Photos\_review\blurry.jpg", r"T:\Users\test\OneDrive\02_Files\Pictures\Photos\2026\private beach.jpg", r"T:\Users\test\OneDrive\01_Personal\Life OS\todo.md", r"T:\Users\test\OneDrive\01_Personal\Life OS",
            r"T:\Users\test\OneDrive\_trash\2026-12-01", r"T:\Users\test\Downloads\_export\a.png", r"T:\Users\test\Downloads\health.pdf", r"T:\Users\test\Downloads\manifest.md", r"T:\Users\test\AppData\Local\LifeOS2\a.txt", r"T:\Users\test\Documents\documents.pdf",
        ] { assert!(!p.private(open), "{open}"); }
    }

    #[test]
    fn a_copy_of_a_paper_is_private_by_its_size() {
        let papers = HashSet::from([481_202, 77]);
        assert!(like_a_paper("Scan 12.JPG", 481_202, &papers) && like_a_paper("passport.pdf", 77, &papers));
        assert!(!like_a_paper("Scan 12.jpg", 481_203, &papers) && !like_a_paper("song.mp3", 77, &papers) && !like_a_paper("pdf", 77, &papers));
    }

    #[test]
    fn a_folder_has_a_short_name_and_no_other_user_in_it() {
        let p = places();
        for (folder, says) in [
            (r"T:\Users\test\Downloads", "Downloads"), (r"T:\users\Test\OneDrive\03_Gaming\Clips", "OneDrive/03_Gaming/Clips"), (r"T:\Users\test\OneDrive", "OneDrive"), (r"T:\Users\test", "Your folder"),
            (r"T:\Users\sam\Desktop", "A folder of another user"), (r"T:\Users\sam", "A folder of another user"), (r"T:\Users\Public\Music", r"T:\Users\Public\Music"), (r"D:\Games\Old", r"D:\Games\Old"), (r"T:\", r"T:\"), (r"T:\Users\test2\a", "A folder of another user"),
        ] { assert_eq!(p.shown(folder), says, "{folder}"); }
    }

    #[test]
    fn a_day_of_the_apps_bin_and_a_paper_are_known() {
        let p = places();
        assert_eq!(p.day(r"T:\Users\test\OneDrive\_trash\2026-12-01"), Some(("2026-12-01".into(), true)));
        assert_eq!(p.day(r"T:\Users\test\OneDrive\_trash\2026-12-01\02_Files\a.jpg"), Some(("2026-12-01".into(), false)));
        assert_eq!(p.day(r"T:\Users\test\Life OS Desktop review\_trash\2026-12-01\2019\2019-07\a.jpg"), Some(("2026-12-01".into(), false)), "the bin of the review is on this computer");
        for no in [r"T:\Users\test\Life OS Desktop review\2026-12-01", r"T:\Users\test\OneDrive\_trash", r"T:\Users\test\OneDrive\_trash\notes", r"T:\Users\test\2026-12-01", r"T:\Users\test\OneDrive\_trash\2026-13-01"] { assert_eq!(p.day(no), None, "{no}"); }
        assert_eq!(p.paper(r"T:\x\_documents\_gone\0123456789abcdef.card"), Some(("0123456789abcdef", "card")));
        assert_eq!((p.paper(r"T:\x\_documents\code.key"), p.paper(r"T:\x\0123456789abcdef.card")), (None, None));
    }
}
