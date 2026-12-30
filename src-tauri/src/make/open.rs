//! "Open in": Claude or OpenCode opens with a folder that was chosen for that, and the words of the box typed in. Nothing is sent
//! by itself, nothing runs here, and no shell reads any of it: only the forms in `address` exist, with every part encoded.

use serde_json::Value;
use std::path::{Component, Path, PathBuf};

type R<T> = Result<T, String>;

/// Folders in the list.
const MANY: usize = 12;
/// Windows cuts the address of an app off after 2,083 letters.
const LONGEST: usize = 2_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum App { Claude, OpenCode }
impl App {
    pub fn of(name: &str) -> R<App> { match name { "claude" => Ok(App::Claude), "opencode" => Ok(App::OpenCode), _ => Err("Life OS opens only Claude and OpenCode.".into()) } }
    fn scheme(self) -> &'static str { match self { App::Claude => "claude", App::OpenCode => "opencode" } }
    fn name(self) -> &'static str { match self { App::Claude => "Claude", App::OpenCode => "OpenCode" } }
    /// Windows knows the address of this app: `HKEY_CLASSES_ROOT\claude`.
    pub fn there(self) -> bool {
        use windows_sys::Win32::System::Registry::{RegCloseKey, RegOpenKeyExW, HKEY_CLASSES_ROOT, KEY_READ};
        if crate::apps::win::pretends() { return true; } // a test window opens nothing, it writes the address down
        let (name, mut key): (Vec<u16>, _) = (self.scheme().encode_utf16().chain([0]).collect(), std::ptr::null_mut());
        let there = unsafe { RegOpenKeyExW(HKEY_CLASSES_ROOT, name.as_ptr(), 0, KEY_READ, &mut key) } == 0;
        if there { unsafe { RegCloseKey(key) }; }
        there
    }
}

/// Every letter that is not plain, as `%XX`.
pub fn enc(s: &str) -> String {
    s.bytes().fold(String::with_capacity(s.len()), |mut o, b| { if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { o.push(b as char) } else { o += &format!("%{b:02X}") } o })
}

/// The one address that is opened.
pub fn address(app: App, folder: &str, words: &str) -> R<String> {
    let (f, w) = (enc(folder), enc(words.trim()));
    let a = match app {
        App::Claude => format!("claude://code/new?folder={f}&q={w}"),
        App::OpenCode if w.is_empty() => format!("opencode://open-project?directory={f}"),
        App::OpenCode => format!("opencode://new-session?directory={f}&prompt={w}"),
    };
    if a.len() > LONGEST { return Err(format!("These words are too long to hand over to {}. Copy them, open it with an empty box and paste them there.", app.name())); }
    Ok(a)
}

fn plain(p: &Path) -> String { p.to_string_lossy().trim_start_matches(r"\\?\").replace('/', "\\").trim_end_matches('\\').to_lowercase() }

/// Whether another app may work in this folder. Never inside the data of Life OS, and in no folder that holds it.
pub fn fits(folder: &str, data: &Path) -> R<()> {
    let p = Path::new(folder);
    if folder.len() > 400 || !p.is_absolute() || p.components().any(|c| matches!(c, Component::ParentDir)) { return Err("Choose a folder on this laptop.".into()); }
    // Both ways to write a place count, so a link into the data does not help.
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    for (a, b) in [(plain(p), plain(data)), (plain(&real(p)), plain(&real(data)))] {
        let under = |a: &str, b: &str| a == b || a.starts_with(&format!("{b}\\"));
        if !under(&a, &b) && !under(&b, &a) { continue; }
        let name = p.file_name().map_or_else(|| folder.into(), |n| n.to_string_lossy());
        return Err(if a != b && under(&b, &a) { format!("{name} can't be used, because your Life OS files are inside it. Pick one folder in it that holds only the work, or make a new one.") }
            else { format!("{name} can't be used, because it is part of your Life OS files. Pick a folder outside them.") });
    }
    Ok(())
}

/// The setting `make_folders`, for settings.rs.
pub fn valid(v: &Value) -> bool {
    v.as_array().is_some_and(|a| a.len() <= MANY && a.iter().all(|f| f.as_str().is_some_and(|f| fits(f, &crate::notes::root()).is_ok())))
}

/// The folders that were chosen, as they stand in the settings.
pub fn folders() -> Vec<String> { crate::settings::read()["make_folders"].as_array().into_iter().flatten().filter_map(|f| f.as_str().map(String::from)).collect() }

/// Opens `app` in one of the chosen folders, or in the copy of a tool that is put there first.
pub fn open(app: App, folder: &str, words: &str, tool: Option<&str>) -> R<()> {
    if !folders().iter().any(|f| f == folder) { return Err("Choose that folder in Jarvis, Settings first.".into()); }
    fits(folder, &crate::notes::root())?;
    if !Path::new(folder).is_dir() { return Err(format!("That folder is not there any more: {folder}")); }
    if !app.there() { return Err(format!("{} is not on this laptop.", app.name())); }
    // The address is made before the copy, with the longest name it could get, so no copy is left behind for nothing.
    let at = match tool { None => PathBuf::from(folder), Some(t) => { address(app, &Path::new(folder).join(format!("{t} 99")).to_string_lossy(), words)?; super::files::hand_over(&super::files::home(), t, Path::new(folder))? } };
    crate::apps::win::launch(&address(app, &at.to_string_lossy(), words)?, "", "").map_err(|e| format!("Windows could not open {}: {e}", app.name()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_of_an_address_is_encoded() {
        let folder = r"C:\Users\x\my code & more";
        assert_eq!(address(App::Claude, folder, " fix \"it\" & run?q=1#x\n%20 é ").unwrap(), "claude://code/new?folder=C%3A%5CUsers%5Cx%5Cmy%20code%20%26%20more&q=fix%20%22it%22%20%26%20run%3Fq%3D1%23x%0A%2520%20%C3%A9");
        assert_eq!(address(App::OpenCode, folder, "go").unwrap(), "opencode://new-session?directory=C%3A%5CUsers%5Cx%5Cmy%20code%20%26%20more&prompt=go");
        assert_eq!(address(App::OpenCode, "C:\\a", "  ").unwrap(), "opencode://open-project?directory=C%3A%5Ca");
        assert!(address(App::Claude, folder, &"x".repeat(3000)).unwrap_err().contains("too long"));
        for bad in ["cmd", "Claude", "file", "", "claude:"] { assert!(App::of(bad).is_err(), "{bad}"); }
    }

    #[test]
    fn no_folder_in_the_data_or_around_it() {
        let data = Path::new(r"C:\Users\x\OneDrive\01_Personal\Life OS");
        for ok in [r"C:\code", r"C:\Users\x\OneDrive\00_Code\life-os", r"C:\Users\x\OneDrive\01_Personal\Life OS 2"] { assert!(fits(ok, data).is_ok(), "{ok}"); }
        for bad in [r"C:\", r"C:\Users", r"C:\Users\x\OneDrive\01_Personal", r"c:\users\x\onedrive\01_personal\life os", r"C:/Users/x/OneDrive/01_Personal/Life OS/tools", r"C:\code\..\Users", r"code", ""] { assert!(fits(bad, data).is_err(), "{bad}"); }
        assert!(fits(r"C:\Users\x\OneDrive", data).unwrap_err().starts_with("OneDrive can't be used, because your Life OS files are inside it."));
        assert!(fits(r"C:\Users\x\OneDrive\01_Personal\Life OS\notes", data).unwrap_err().starts_with("notes can't be used, because it is part of"));
        assert!(valid(&serde_json::json!([])) && !valid(&serde_json::json!(["code"])) && !valid(&serde_json::json!([1])) && !valid(&serde_json::json!("C:\\code")));
        assert!(!valid(&vec![r"C:\code"; MANY + 1].into()));
    }
}
