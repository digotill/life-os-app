//! What a folder belongs to in the picture of the disk, and what may go to the Recycle Bin. No Windows call is made here:
//! `places.rs` says where things are on this computer.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The big blocks. The page has their names, their order and their colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Block { Apps, Games, Clips, Photos, Videos, Music, Documents, Downloads, Life, Caches, Windows, Rest }

pub const BLOCKS: [Block; 12] = [
    Block::Apps, Block::Games, Block::Clips, Block::Photos, Block::Videos, Block::Music, Block::Documents, Block::Downloads, Block::Life, Block::Caches, Block::Windows, Block::Rest,
];

/// Where things are on this computer. Full paths without a "\" at the end; an empty one is not there.
#[derive(Clone, Debug, Default)]
pub struct Known {
    pub windows: String,
    /// `Program Files` and its sisters, and `ProgramData`.
    pub programs: Vec<String>,
    pub program_data: String,
    /// `C:\Users`
    pub users: String,
    pub public: String,
    pub profile: String,
    /// `AppData`, with `Local`, `LocalLow` and `Roaming` in it.
    pub app_data: String,
    pub temp: String,
    pub onedrive: String,
    /// The folder with the data of Life OS, and what the app keeps beside Windows' own app data.
    pub life: String,
    pub life_home: String,
    pub life_app: String,
    pub downloads: String,
    pub documents: String,
    pub desktop: String,
    pub pictures: String,
    pub videos: String,
    pub music: String,
    pub photos: String,
    pub clips: String,
    pub shots: String,
    pub media: String,
    /// The other folders that Windows makes for a user, such as Saved Games, where they are now.
    pub folders: Vec<String>,
    /// One for each account of it.
    pub dropbox: Vec<String>,
}

/// An app of the Apps page, by the folder it lies in.
#[derive(Clone, Debug)]
pub struct Installed { pub id: String, pub name: String, pub dir: String, pub game: bool }

/// A path as it is compared: small letters, "\" only, nothing at the end.
pub fn low(path: &str) -> String { path.replace('/', "\\").trim_end_matches('\\').to_lowercase() }
/// The same folder, or one in it. Both as `low` gives them.
pub fn within(path: &str, dir: &str) -> bool { !dir.is_empty() && path.strip_prefix(dir).is_some_and(|r| r.is_empty() || r.starts_with('\\')) }
fn last(path: &str) -> &str { path.rsplit('\\').next().unwrap_or(path) }

// ---- Which block ----

/// A folder that starts something of its own in the picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub block: Block,
    /// What it is called there; its own name when there is none.
    pub name: Option<String>,
    pub app: Option<String>,
}

/// What the folder above says about the ones in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At {
    pub block: Block,
    /// Only its size shows: no name in it goes to the page or into the kept look.
    pub closed: bool,
    /// Programs keep their own files here, so a folder with the name of a cache is one.
    pub data: bool,
    /// In a folder of Life OS a name with "_" in front is private, or the app's own.
    pub life: bool,
    /// OneDrive has it on the other computers too.
    pub cloud: bool,
}

/// Where a folder goes that is not simply in the one above it.
pub struct Goes { pub at: At, pub spot: Option<Spot>, /** a part of its block that holds it together with others */ pub group: Option<String> }

pub struct Map { spots: HashMap<String, Spot>, data: Vec<String>, life: Vec<String>, onedrive: String, /** other computers see it too */ synced: bool }

/// The names programs give to what they can make again.
fn cache(name: &str) -> bool {
    let n = name.to_lowercase();
    ["temp", "tmp", "inetcache", "_cacache", "packages-cache"].contains(&n.as_str()) || n.split(|c: char| !c.is_alphanumeric()).any(|w| ["cache", "caches", "cache2"].contains(&w))
        || ["gpucache", "shadercache", "dxcache", "glcache", "dxccache", "cacheddata", "cachedextensions", "cachestorage", "webcache", "nv_cache", "d3dscache"].contains(&n.as_str())
}

impl Map {
    pub fn new(k: &Known, apps: &[Installed]) -> Map {
        let mut spots: HashMap<String, Spot> = HashMap::new();
        let mut put = |path: &str, block: Block, name: Option<&str>| {
            if !path.is_empty() { spots.insert(low(path), Spot { block, name: name.map(String::from), app: None }); }
        };
        put(&k.windows, Block::Windows, None);
        for (name, block) in [("Windows.old", Block::Windows), ("Recovery", Block::Windows), ("$WinREAgent", Block::Windows), ("$Windows.~BT", Block::Windows), ("$Windows.~WS", Block::Windows)] {
            if let Some((disk, _)) = k.windows.split_once('\\') { put(&format!(r"{disk}\{name}"), block, None); }
        }
        for p in &k.programs { put(p, Block::Apps, None); }
        put(&k.program_data, Block::Apps, Some("Data for all users"));
        if !k.program_data.is_empty() { put(&format!(r"{}\Microsoft", k.program_data), Block::Windows, Some("Windows data")); }
        if !k.app_data.is_empty() {
            for (sub, name) in [("Local", "App data"), ("Roaming", "App settings"), ("LocalLow", "App data of web parts")] { put(&format!(r"{}\{sub}", k.app_data), Block::Apps, Some(name)); }
        }
        put(&k.temp, Block::Caches, Some("Temp"));
        if !k.windows.is_empty() {
            put(&format!(r"{}\Temp", k.windows), Block::Caches, Some("Temp of Windows"));
            put(&format!(r"{}\SoftwareDistribution\Download", k.windows), Block::Caches, Some("Windows updates"));
        }
        if !k.profile.is_empty() {
            for (sub, name) in [(".cache", "Caches of tools"), (r".gradle\caches", "Gradle"), (r".nuget\packages", "NuGet"), (r".cargo\registry", "Cargo"), (".npm", "npm")] { put(&format!(r"{}\{sub}", k.profile), Block::Caches, Some(name)); }
            put(&format!(r"{}\Life OS Desktop backups", k.profile), Block::Life, Some("Backups"));
            put(&format!(r"{}\{}", k.profile, crate::review::FOLDER), Block::Photos, Some("Photos to look at"));
        }
        // OneDrive first: the folders in it that have a block of their own come after it.
        put(&k.onedrive, Block::Documents, None);
        put(&k.documents, Block::Documents, None);
        put(&k.desktop, Block::Documents, None);
        put(&k.downloads, Block::Downloads, None);
        put(&k.pictures, Block::Photos, None);
        put(&k.videos, Block::Videos, None);
        put(&k.music, Block::Music, None);
        put(&k.media, Block::Videos, None);
        put(&k.photos, Block::Photos, None);
        put(&k.shots, Block::Photos, None);
        put(&k.clips, Block::Clips, None);
        put(&k.life, Block::Life, Some("Your data"));
        put(&k.life_home, Block::Life, Some("Kept by the app"));
        put(&k.life_app, Block::Life, Some("The app"));
        if !k.onedrive.is_empty() { put(&format!(r"{}\_trash", k.onedrive), Block::Life, Some("Bin of Life OS")); }
        for a in apps {
            let dir = low(&a.dir);
            // Life OS has its own block, and a folder of yours never becomes an app.
            if dir.is_empty() || spots.contains_key(&dir) { continue; }
            spots.insert(dir, Spot { block: if a.game { Block::Games } else { Block::Apps }, name: Some(a.name.clone()), app: Some(a.id.clone()) });
        }
        let mut data = vec![low(&k.app_data), low(&k.program_data)];
        data.extend(k.programs.iter().map(|p| low(p)));
        data.retain(|p| !p.is_empty());
        let life = [&k.life, &k.photos, &k.clips, &k.shots].iter().map(|p| low(p)).filter(|p| !p.is_empty()).collect();
        Map { spots, data, life, onedrive: low(&k.onedrive), synced: crate::homedir::synced(std::path::Path::new(&k.onedrive)) }
    }

    /// What is at the top of a disk.
    pub fn top(&self) -> At { At { block: Block::Rest, closed: false, data: false, life: false, cloud: false } }

    /// Where the folder `name` in a folder that is `up` goes. `path` is its whole path as `low` gives it.
    pub fn goes(&self, up: At, path: &str, name: &str) -> Goes {
        let stay = |at| Goes { at, spot: None, group: None };
        if up.closed { return stay(up); }
        // The names in the bin of Windows are its own, and say nothing.
        if name.eq_ignore_ascii_case("$recycle.bin") { return Goes { at: At { closed: true, ..up }, spot: None, group: None }; }
        let mut at = up;
        at.data |= self.data.iter().any(|d| d == path);
        at.life |= self.life.iter().any(|d| d == path);
        at.cloud |= self.synced && path == self.onedrive;
        if name.starts_with('_') && (up.life || path.rsplit_once('\\').is_some_and(|(dir, _)| dir == self.onedrive)) {
            let spot = self.spots.get(path).cloned();
            at.closed = true;
            if let Some(s) = &spot { at.block = s.block; }
            return Goes { at, spot: spot.or(Some(Spot { block: at.block, name: Some("Private".into()), app: None })).filter(|s| s.block != up.block), group: None };
        }
        if let Some(s) = self.spots.get(path) {
            at.block = s.block;
            at.closed = name.eq_ignore_ascii_case(crate::review::FOLDER); // no name of a photo that waits for a look
            return Goes { at, spot: Some(s.clone()), group: None };
        }
        if up.data && up.block != Block::Caches && up.block != Block::Life && cache(name) {
            at.block = Block::Caches;
            // `...\AppData\Local\Maker\App\Cache` stands under "Maker".
            let maker = self.data.iter().filter_map(|d| path.strip_prefix(d.as_str())).next().map(|rest| {
                let mut parts = rest.trim_start_matches('\\').split('\\');
                let first = parts.next().unwrap_or_default();
                if ["local", "locallow", "roaming"].contains(&first) { parts.next().unwrap_or_default() } else { first }.to_string()
            });
            return Goes { at, spot: Some(Spot { block: Block::Caches, name: None, app: None }), group: maker.filter(|m| !m.is_empty() && m != &name.to_lowercase()) };
        }
        stay(at)
    }
}

/// Files at the top of the disk that Windows makes for itself.
pub fn of_windows(file: &str) -> bool { ["pagefile.sys", "hiberfil.sys", "swapfile.sys", "dumpstack.log", "dumpstack.log.tmp", "bootmgr", "bootnxt"].contains(&file.to_lowercase().as_str()) }

// ---- What may go to the Recycle Bin ----

const WHERE: &str = "Life OS cannot tell where that really is, so it leaves it alone.";
const DISK: &str = "A whole disk stays where it is.";
const WINDOWS: &str = "It belongs to Windows.";
const PROGRAMS: &str = "Programs keep their parts there.";
const LIFE: &str = "It belongs to Life OS.";
pub const BACKUPS: &str = "A trash or a backup folder is in it or around it.";
const APPS: &str = "It belongs to an app. Apps go through the Apps page.";
const WHOLE: &str = "It is a whole folder of yours, or it holds one.";
const OTHERS: &str = "It belongs to another user of this computer.";
const RIGHT: &str = "It stands right in your user folder, and what stands there stays.";
const GIT: &str = "A project with a history (.git) is in it or around it.";

/// Parts of Windows and of drivers at the top of a disk, and folders of programs wherever they are.
const TOP: &[&str] = &["system volume information", "recovery", "boot", "efi", "documents and settings", "perflogs", "msocache", "config.msi", "windows", "windows.old", "onedrivetemp", "intel", "amd", "nvidia", "drivers", "swsetup", "esd", "bootmgr"];
const ANYWHERE: &[&str] = &["program files", "program files (x86)", "programdata", "appdata", "windowsapps", "steamapps", "xboxgames", "$recycle.bin"];
/// A folder with what was thrown away, or with backups.
pub fn kept(name: &str) -> bool { ["_trash", "life os backups", "life os desktop backups"].contains(&name.to_lowercase().as_str()) }

/// A plain path with a letter in front, as `C:\Users\test\a.txt`, or nothing. `\\?\` in front says the same place. A network
/// place, a stream of a file, "..", and names that Windows reads in another way do not pass.
pub fn plain(path: &str) -> Option<String> {
    let p = path.strip_prefix(r"\\?\").unwrap_or(path).replace('/', "\\");
    let b = p.as_bytes();
    if b.len() < 2 || !b[0].is_ascii_alphabetic() || b[1] != b':' || p[2..].contains(':') || p.len() > 2 && b[2] != b'\\' { return None; }
    let rest = p[2..].trim_matches('\\');
    let odd = |s: &str| s.is_empty() || s == "." || s == ".." || s.ends_with(['.', ' ']) || s.contains(['"', '<', '>', '|', '?', '*']) || s.chars().any(char::is_control);
    if !rest.is_empty() && rest.split('\\').any(odd) { return None; }
    Some(if rest.is_empty() { format!("{}\\", &p[..2]) } else { format!("{}\\{rest}", &p[..2]) })
}

/// May this file or folder go to the Recycle Bin? `asked` is the path the page's picture has, `truth` is where Windows says that
/// the same thing really is, with its long names, and `git`: a `.git` is in it or in a folder around it. A link or a short name
/// makes the two differ, and then nothing happens. The error says why not, in words for the page.
pub fn may_bin(asked: &str, truth: &str, git: bool, k: &Known, apps: &[Installed]) -> Result<(), &'static str> {
    let (Some(a), Some(t)) = (plain(asked), plain(truth)) else { return Err(WHERE) };
    if low(&a) != low(&t) { return Err(WHERE); }
    let p = low(&t);
    let Some((disk, rest)) = p.split_once('\\') else { return Err(DISK) };
    // Without these it cannot be sure of anything.
    if k.windows.is_empty() || k.profile.is_empty() || k.life.is_empty() || k.app_data.is_empty() { return Err(WHERE); }
    let inside = |place: &str| within(&p, &low(place));
    let holds = |place: &str| { let d = low(place); !d.is_empty() && within(&d, &p) };
    let parts: Vec<&str> = rest.split('\\').collect();
    if inside(&k.windows) || parts.len() == 1 && (of_windows(rest) || rest.starts_with('$')) || TOP.contains(&parts[0]) { return Err(WINDOWS); }
    if [&k.life, &k.life_home, &k.life_app].iter().any(|d| inside(d)) || inside(&format!(r"{}\{}", k.profile, crate::review::FOLDER)) { return Err(LIFE); }
    // What was thrown away can be wanted back, and a backup is the last copy: on each disk, in Dropbox too.
    if parts.iter().any(|s| kept(s)) { return Err(BACKUPS); }
    // The folders with "_" in front are the app's trash, documents and private photos.
    let own = [&k.onedrive, &k.photos, &k.clips, &k.shots, &k.media];
    if own.iter().filter_map(|d| p.strip_prefix(&low(d)).filter(|_| !d.is_empty())).any(|r| r.split('\\').any(|s| s.starts_with('_'))) { return Err(LIFE); }
    if inside(&k.app_data) || inside(&k.program_data) || k.programs.iter().any(|d| inside(d)) || parts.iter().any(|s| ANYWHERE.contains(s)) { return Err(PROGRAMS); }
    if apps.iter().any(|a| inside(&a.dir)) { return Err(APPS); }
    let whole = [&k.windows, &k.app_data, &k.program_data, &k.life, &k.life_home, &k.life_app, &k.users, &k.public, &k.profile, &k.onedrive, &k.downloads, &k.documents, &k.desktop, &k.pictures, &k.videos, &k.music, &k.photos, &k.clips, &k.shots, &k.media];
    if whole.into_iter().chain(&k.programs).chain(&k.folders).chain(&k.dropbox).any(|d| holds(d)) { return Err(WHOLE); }
    if apps.iter().any(|a| holds(&a.dir)) { return Err(APPS); }
    // `01_Personal`, `02_Files` and `03_Gaming` hold the folders of the app and of most else.
    if !k.onedrive.is_empty() && p.rsplit_once('\\').is_some_and(|(dir, _)| dir == low(&k.onedrive)) && last(&p).as_bytes().first().is_some_and(u8::is_ascii_digit) { return Err(WHOLE); }
    let profile = low(&k.profile);
    if within(&p, &low(&k.users)) && !within(&p, &profile) && !within(&p, &low(&k.public)) { return Err(OTHERS); }
    // `.ssh`, `.config` and the user's own registry: settings of programs, right in the user's folder.
    if let Some(r) = p.strip_prefix(&format!("{profile}\\")) {
        if r.starts_with('.') || r.starts_with("ntuser") { return Err(PROGRAMS); }
        // Windows' own folders for a user that were not moved, and the old ones of those that were.
        if !r.contains('\\') { return Err(RIGHT); }
    }
    if git || parts.contains(&".git") { return Err(GIT); }
    debug_assert!(!disk.is_empty());
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn known() -> Known {
        let s = String::from;
        Known {
            windows: s(r"C:\Windows"), programs: vec![s(r"C:\Program Files"), s(r"C:\Program Files (x86)")], program_data: s(r"C:\ProgramData"), users: s(r"C:\Users"), public: s(r"C:\Users\Public"), profile: s(r"C:\Users\test"),
            app_data: s(r"C:\Users\test\AppData"), temp: s(r"C:\Users\test\AppData\Local\Temp"), onedrive: s(r"C:\Users\test\OneDrive"), life: s(r"C:\Users\test\OneDrive\01_Personal\Life OS"),
            life_home: s(r"C:\Users\test\AppData\Local\LifeOSDesktop"), life_app: s(r"C:\Users\test\AppData\Local\Life OS"), downloads: s(r"C:\Users\test\Downloads"), documents: s(r"C:\Users\test\Documents"), desktop: s(r"C:\Users\test\Desktop"),
            pictures: s(r"C:\Users\test\Pictures"), videos: s(r"C:\Users\test\Videos"), music: s(r"C:\Users\test\Music"), photos: s(r"C:\Users\test\OneDrive\02_Files\Pictures\Photos"),
            clips: s(r"C:\Users\test\OneDrive\03_Gaming\Clips"), shots: s(r"C:\Users\test\OneDrive\03_Gaming\Screenshots"), media: s(r"C:\Users\test\OneDrive\02_Files\Media"),
            folders: vec![s(r"C:\Users\test\OneDrive\02_Files\Saved Games"), s(r"D:\Mine\Contacts")], dropbox: vec![s(r"D:\Shared\Dropbox")],
        }
    }
    fn apps() -> Vec<Installed> {
        let one = |id: &str, name: &str, dir: &str, game| Installed { id: id.into(), name: name.into(), dir: dir.into(), game };
        vec![one("m:web", "Webby", r"C:\Program Files\Webby", false), one("m:tiles", "Tiles", r"D:\Play\Tiles", true), one("u:life", "Life OS", r"C:\Users\test\AppData\Local\Life OS", false)]
    }
    fn bin(p: &str) -> Result<(), &'static str> { may_bin(p, p, false, &known(), &apps()) }

    #[test]
    fn own_files_and_folders_may_go() {
        for p in [
            r"C:\Users\test\Downloads\film.mkv", r"C:\Users\test\Downloads\Old things", r"c:\users\TEST\documents\Notes\a.txt", r"C:\Users\test\OneDrive\02_Files\Media\Films\Example", r"C:\Users\test\OneDrive\03_Gaming\Clips\Tiles\a.mp4",
            r"D:\Films", r"D:\Play\old.zip", r"C:\Things of mine", r"C:\Users\test\Saved Games\Tiles\old.sav", r"C:\Users\test\OneDrive\02_Files\Saved Games\Tiles", r"D:\Mine\old.zip", r"C:\Users\test\OneDrive\Trips", r"C:\Users\Public\Videos\x.mp4", r"D:\My_trash\a.txt", r"D:\Life OS backups of old\a.zip", r"\\?\C:\Users\test\Downloads\film.mkv", "C:/Users/test/Downloads/film.mkv",
        ] { assert_eq!(bin(p), Ok(()), "{p}"); }
    }

    #[test]
    fn what_must_stay_stays() {
        for (why, paths) in [
            (DISK, &["C:", r"C:\", r"D:\", r"\\?\D:\"][..]),
            (WINDOWS, &[r"C:\Windows", r"c:\WINDOWS\System32\x.dll", r"C:\pagefile.sys", r"C:\$WinREAgent", r"D:\System Volume Information", r"C:\Windows.old\a", r"C:\Recovery", r"C:\AMD\driver.exe"]),
            (PROGRAMS, &[r"C:\Program Files", r"C:\program files (X86)\Thing\x.exe", r"C:\ProgramData\Thing", r"C:\Users\test\AppData", r"C:\Users\test\AppData\Roaming\Thing\settings.json", r"D:\Program Files\x", r"D:\SteamApps\common\x", r"C:\Users\test\.ssh", r"C:\Users\test\.ssh\key", r"C:\Users\test\NTUSER.DAT"]),
            (LIFE, &[r"C:\Users\test\OneDrive\01_Personal\Life OS", r"C:\Users\test\OneDrive\01_Personal\life os\todo.md", r"C:\Users\test\AppData\Local\LifeOSDesktop\settings.json", r"C:\Users\test\OneDrive\02_Files\Pictures\Photos\_private\2024\a.jpg", r"C:\Users\test\Life OS Desktop review", r"C:\Users\test\life os desktop review\2024\2024-08\a.jpg"]),
            (BACKUPS, &[r"C:\Users\test\OneDrive\_trash", r"C:\Users\test\OneDrive\_trash\2026-12-01\a.txt", r"C:\Users\test\Life OS Desktop backups\a.zip", r"C:\Users\test\Dropbox\_Trash\a.txt", r"C:\Users\test\Dropbox\Life OS Backups", r"C:\Users\test\_trash", r"D:\_TRASH",
                r"D:\Old\LIFE OS BACKUPS\2026\a.zip", r"D:\Work\_trash\x\y.txt"]),
            (APPS, &[r"D:\Play\Tiles", r"D:\Play\Tiles\data.pak", r"D:\Play"]),
            (WHOLE, &[r"C:\Users\test\OneDrive\01_Personal", r"C:\Users\test", r"C:\Users", r"C:\Users\test\Downloads", r"C:\Users\test\documents", r"C:\Users\test\OneDrive\02_Files", r"C:\Users\test\OneDrive\03_Gaming\Clips", r"C:\Users\test\OneDrive\04_More", r"C:\Users\Public", r"C:\Users\test\OneDrive\02_Files\Saved Games", r"D:\Mine\contacts", r"D:\Mine", r"D:\Shared\Dropbox"]),
            (RIGHT, &[r"C:\Users\test\Saved Games", r"C:\Users\test\3D Objects", r"c:\users\TEST\favorites", r"C:\Users\test\Things of mine", r"C:\Users\test\film.mkv"]),
            (OTHERS, &[r"C:\Users\other", r"C:\Users\other\Documents\a.txt"]),
        ] { for p in paths { assert_eq!(bin(p), Err(why), "{p}"); } }
    }

    #[test]
    fn a_path_that_hides_its_place_is_refused() {
        for p in [
            r"C:\Users\test\Downloads\..\..\..\Windows", r"C:\Users\test\Downloads\.\a", r"C:\Users\test\Downloads\a.", r"C:\Windows \x", r"C:\Users\test\Downloads\a.txt:hidden", r"\\server\share\a", r"\\.\C:\a", r"\\?\UNC\server\share\a",
            r"\\?\GLOBALROOT\Device\x", r"C:a.txt", r"Users\test\a", "", r"C:\a\\b", r"C:\Users\test\Downloads\*",
        ] { assert_eq!(bin(p), Err(WHERE), "{p}"); }
        // A link in the way, a short name, and a thing that is really elsewhere: Windows says another place than the page.
        let two = |a: &str, t: &str| may_bin(a, t, false, &known(), &apps());
        assert_eq!(two(r"C:\Users\test\Downloads\link\a.txt", r"C:\Windows\a.txt"), Err(WHERE));
        assert_eq!(two(r"C:\Users\test\Downloads\link\a.txt", r"D:\Films\a.txt"), Err(WHERE));
        assert_eq!(two(r"C:\PROGRA~1\Webby", r"C:\Program Files\Webby"), Err(WHERE));
        assert_eq!(two(r"C:\Program Files\Webby", r"C:\PROGRA~1\Webby"), Err(WHERE));
        assert_eq!(two(r"C:\USERS\TEST\DOWNLOADS\A.TXT", r"\\?\C:\Users\test\Downloads\a.txt"), Ok(()));
        // What it does not know it does not touch.
        assert_eq!(may_bin(r"D:\Films", r"D:\Films", false, &Known::default(), &[]), Err(WHERE));
    }

    #[test]
    fn a_project_with_a_history_stays() {
        assert_eq!(may_bin(r"D:\Code\app\src", r"D:\Code\app\src", true, &known(), &apps()), Err(GIT));
        assert_eq!(bin(r"D:\Code\app\.git\config"), Err(GIT));
    }

    #[test]
    fn a_folder_goes_to_its_block() {
        let m = Map::new(&known(), &apps());
        // Walks down as the look does.
        let to = |path: &str| {
            let (mut at, mut so_far, mut last) = (m.top(), path[..2].to_lowercase(), None);
            for name in path[3..].split('\\') {
                so_far = format!("{so_far}\\{}", name.to_lowercase());
                let i = m.goes(at, &so_far, name);
                at = i.at;
                last = Some((i.spot, i.group));
            }
            (at, last.unwrap())
        };
        for (path, block) in [
            (r"C:\Windows\System32", Block::Windows), (r"C:\Program Files\Other\bin", Block::Apps), (r"C:\Program Files\Webby", Block::Apps), (r"D:\Play\Tiles\data", Block::Games), (r"D:\Play", Block::Rest), (r"C:\Users\test\Downloads\a", Block::Downloads),
            (r"C:\Users\test\OneDrive\Trips", Block::Documents), (r"C:\Users\test\OneDrive\02_Files\Media\Films", Block::Videos), (r"C:\Users\test\OneDrive\03_Gaming\Clips\Tiles", Block::Clips), (r"C:\Users\test\OneDrive\03_Gaming\Screenshots", Block::Photos),
            (r"C:\Users\test\OneDrive\01_Personal\Life OS\notes", Block::Life), (r"C:\Users\test\AppData\Local\Maker\App", Block::Apps), (r"C:\Users\test\AppData\Local\Maker\App\Code Cache\js", Block::Caches), (r"C:\Users\test\AppData\Local\Temp\x", Block::Caches),
            (r"C:\Users\test\AppData\Local\LifeOSDesktop\cache", Block::Life), (r"C:\Windows\SoftwareDistribution\Download\x", Block::Caches), (r"C:\Users\test\Documents\cache", Block::Documents), (r"C:\Users\test\Saved Games", Block::Rest),
        ] { assert_eq!(to(path).0.block, block, "{path}"); }
        assert_eq!(to(r"C:\Program Files\Webby").1.0.unwrap().app.as_deref(), Some("m:web"));
        assert_eq!(to(r"C:\Users\test\AppData\Local\Maker\App\GPUCache").1.1.as_deref(), Some("maker"));
        // OneDrive's own things are on the other computers, and what is private shows only its size.
        assert!(to(r"C:\Users\test\OneDrive\Trips").0.cloud && !to(r"C:\Users\test\Downloads").0.cloud);
        let private = to(r"C:\Users\test\OneDrive\02_Files\Pictures\Photos\_private\2024");
        assert!(private.0.closed && private.0.block == Block::Photos);
        let trash = to(r"C:\Users\test\OneDrive\_trash");
        assert!(trash.0.closed && trash.0.block == Block::Life && trash.1.0.unwrap().name.as_deref() == Some("Bin of Life OS"));
        let waits = to(r"C:\Users\test\Life OS Desktop review\2024\2024-08");
        assert!(waits.0.closed && !waits.0.cloud && waits.0.block == Block::Photos);
        assert!(!to(r"C:\Users\test\OneDrive\Trips\_old").0.closed && !to(r"D:\_x").0.closed);
    }

    #[test]
    fn a_cache_is_known_by_its_name() {
        for n in ["Cache", "GPUCache", "Code Cache", "npm-cache", "temp", "cache2", "Cache_Data", "ShaderCache"] { assert!(cache(n), "{n}"); }
        for n in ["Cached photos of me", "Templates", "Cachet", "User Data"] { assert!(!cache(n), "{n}"); }
    }
}
