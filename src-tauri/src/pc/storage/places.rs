//! Where things are on this computer: Windows' own folders, the user's, and those of Life OS. And its disks.

use super::rules::{Installed, Known};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Storage::FileSystem::*;

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
pub fn text(b: &[u16]) -> String { String::from_utf16_lossy(b.split(|c| *c == 0).next().unwrap_or(&[])) }

/// The long names of a path: `%TEMP%` often has a short one in it.
pub fn long(path: &str) -> String {
    let mut to = vec![0u16; 1024];
    let n = unsafe { GetLongPathNameW(wide(path).as_ptr(), to.as_mut_ptr(), 1024) };
    if n == 0 || n >= 1024 { path.to_string() } else { text(&to) }
}

/// A folder of the user, wherever it was moved to.
pub(crate) fn folder(id: &windows_sys::core::GUID) -> String {
    let mut p = null_mut();
    // SAFETY: Windows gives a text that ends with 0, and it is freed with the call that belongs to it.
    unsafe {
        let ok = windows_sys::Win32::UI::Shell::SHGetKnownFolderPath(id, 0, null_mut(), &mut p) >= 0 && !p.is_null();
        let path = if ok { windows::core::PCWSTR(p).to_string().unwrap_or_default() } else { String::new() };
        windows_sys::Win32::System::Com::CoTaskMemFree(p.cast());
        path
    }
}

/// Where Dropbox is: its own file `info.json` says it for each account. Without that file it is where Dropbox puts it.
fn dropbox(info: &str, profile: &str) -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(info).unwrap_or_default();
    let all: Vec<String> = v.as_object().into_iter().flat_map(|o| o.values()).filter_map(|a| a["path"].as_str()).map(String::from).collect();
    if all.is_empty() { vec![format!(r"{profile}\Dropbox")] } else { all }
}

/// The Dropbox folders of this laptop.
pub(crate) fn dropboxes() -> Vec<String> {
    let var = |n: &str| std::env::var(n).unwrap_or_default();
    let info = ["LOCALAPPDATA", "APPDATA"].into_iter().find_map(|d| std::fs::read_to_string(format!(r"{}\Dropbox\info.json", var(d))).ok()).unwrap_or_default();
    dropbox(&info, &var("USERPROFILE"))
}

pub fn known() -> Known {
    use windows_sys::Win32::UI::Shell::*;
    let var = |n: &str| std::env::var(n).unwrap_or_default();
    let s = |p: PathBuf| p.to_string_lossy().into_owned();
    let (profile, local) = (var("USERPROFILE"), var("LOCALAPPDATA"));
    let mut programs = vec![var("ProgramFiles"), var("ProgramFiles(x86)"), var("ProgramW6432"), format!(r"{local}\Programs")];
    programs.sort();
    programs.dedup();
    programs.retain(|p| p.len() > 9);
    // Only a folder of its own: a program that lies in Downloads does not make Downloads a part of Life OS.
    let app = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).filter(|p| crate::apps::installed::own_folder(&p.to_string_lossy())).unwrap_or_default();
    Known {
        windows: var("SystemRoot"), programs, program_data: var("ProgramData"), public: var("PUBLIC"), temp: long(&std::env::temp_dir().to_string_lossy()),
        users: Path::new(&profile).parent().map(|p| s(p.into())).unwrap_or_default(),
        app_data: Path::new(&local).parent().map(|p| s(p.into())).unwrap_or_default(),
        // A OneDrive that is not the place of his files is one more folder that other computers see.
        dropbox: dropboxes().into_iter().chain(crate::homedir::other_onedrive().map(s)).collect(),
        profile, onedrive: s(crate::library::onedrive()), life: s(crate::notes::root()), life_home: format!(r"{local}\LifeOSDesktop"), life_app: s(app),
        downloads: folder(&FOLDERID_Downloads), documents: folder(&FOLDERID_Documents), desktop: folder(&FOLDERID_Desktop), pictures: folder(&FOLDERID_Pictures), videos: folder(&FOLDERID_Videos), music: folder(&FOLDERID_Music),
        photos: s(crate::photos::photos_dir()), clips: crate::library::gaming("clips").map(s).unwrap_or_default(), shots: crate::library::gaming("shots").map(s).unwrap_or_default(), media: s(crate::library::media_dir()),
        folders: [
            &FOLDERID_SavedGames, &FOLDERID_Contacts, &FOLDERID_Favorites, &FOLDERID_Links, &FOLDERID_SavedSearches, &FOLDERID_Objects3D, &FOLDERID_Screenshots, &FOLDERID_AppCaptures, &FOLDERID_CameraRoll, &FOLDERID_SavedPictures, &FOLDERID_PhotoAlbums,
            &FOLDERID_Playlists,
        ].into_iter().map(folder).chain(["clips", "shots"].iter().flat_map(|k| crate::captures::all(k).unwrap_or_default()).filter(|f| f.head.contains('~')).map(|f| s(f.dir))).filter(|p| !p.is_empty()).collect(),
    }
}

/// A disk as the page names it, and the folder it really is. They differ only in a test, whose disk "T:" is a folder of its own.
#[derive(Clone, Debug)]
pub struct Disk { pub id: String, base: String }
impl Disk {
    pub fn real(letter: &str) -> Disk { Disk { id: letter.into(), base: letter.into() } }
    /// No disk of this computer, but a folder that a test filled.
    pub fn made_up(&self) -> bool { self.id != self.base }
    pub fn test(folder: &str) -> Disk { Disk { id: "T:".into(), base: folder.trim_end_matches('\\').into() } }
    /// Where a path of the picture is for Windows.
    pub fn on(&self, path: &str) -> String { let p = if path.get(..2).is_some_and(|d| d.eq_ignore_ascii_case(&self.id)) { &path[2..] } else { path }; if p.is_empty() { format!("{}\\", self.base) } else { format!("{}{p}", self.base) } }
    /// The other way round: what a path of Windows is in the picture.
    pub fn back(&self, path: &str) -> String {
        if self.id == self.base { return path.into(); }
        match path.get(..self.base.len()) { Some(b) if b.eq_ignore_ascii_case(&self.base) => format!("{}{}", self.id, &path[self.base.len()..]), _ => path.into() }
    }
}

/// A made-up computer on the disk of a test.
pub fn made_up(disk: &str) -> Known {
    let at = |p: &str| format!(r"{disk}\{p}");
    Known {
        windows: at("Windows"), programs: vec![at("Program Files")], program_data: at("ProgramData"), users: at("Users"), public: at(r"Users\Public"), profile: at(r"Users\test"), app_data: at(r"Users\test\AppData"), temp: at(r"Users\test\AppData\Local\Temp"),
        onedrive: at(r"Users\test\OneDrive"), life: at(r"Users\test\OneDrive\01_Personal\Life OS"), life_home: at(r"Users\test\AppData\Local\LifeOSDesktop"), life_app: String::new(), downloads: at(r"Users\test\Downloads"), documents: at(r"Users\test\Documents"),
        desktop: at(r"Users\test\Desktop"), pictures: at(r"Users\test\Pictures"), videos: at(r"Users\test\Videos"), music: at(r"Users\test\Music"), photos: at(r"Users\test\OneDrive\02_Files\Pictures\Photos"), clips: at(r"Users\test\OneDrive\03_Gaming\Clips"),
        shots: at(r"Users\test\OneDrive\03_Gaming\Screenshots"), media: at(r"Users\test\OneDrive\02_Files\Media"), folders: vec![at(r"Users\test\OneDrive\02_Files\Saved Games")], dropbox: vec![at(r"Users\test\Dropbox")],
    }
}

/// The apps of the Apps page that have a folder of their own.
pub fn apps() -> Vec<Installed> {
    use crate::apps::installed::{own_folder, rows};
    rows(std::time::Duration::from_secs(600)).into_iter().filter(|e| !e.gone && own_folder(&e.dir)).map(|e| Installed { id: e.id, name: e.name, dir: e.dir, game: e.game }).collect()
}

/// How large a disk is, and how much of it is free.
pub fn space(root: &str) -> Option<(u64, u64)> {
    let (mut mine, mut total, mut free) = (0u64, 0u64, 0u64);
    (unsafe { GetDiskFreeSpaceExW(wide(root).as_ptr(), &mut mine, &mut total, &mut free) } != 0 && total > 0).then_some((total, free))
}

/// The name a person gave to a disk, and whether one file can have several names on it.
pub fn volume(root: &str) -> (String, bool) {
    const HARD_LINKS: u32 = 0x0040_0000;
    let (mut name, mut flags) = ([0u16; 261], 0u32);
    let ok = unsafe { GetVolumeInformationW(wide(root).as_ptr(), name.as_mut_ptr(), 261, null_mut(), null_mut(), &mut flags, null_mut(), 0) } != 0;
    if ok { (text(&name), flags & HARD_LINKS != 0) } else { (String::new(), true) }
}

/// An open folder, closed at the end.
pub struct Folder(windows_sys::Win32::Foundation::HANDLE);
impl Drop for Folder { fn drop(&mut self) { unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) }; } }

/// `\\?\` in front, so a path may be longer than 260 letters.
fn far(path: &str) -> String { if path.starts_with(r"\\") { path.into() } else { format!(r"\\?\{path}") } }

impl Folder {
    /// Opens a folder to read its list. `itself`: a link is not followed. A file is never opened.
    pub fn open(path: &str, itself: bool) -> Result<Folder, u32> {
        let how = FILE_FLAG_BACKUP_SEMANTICS | if itself { FILE_FLAG_OPEN_REPARSE_POINT } else { 0 };
        let h = unsafe { CreateFileW(wide(&far(path)).as_ptr(), FILE_LIST_DIRECTORY, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, null(), OPEN_EXISTING, how, null_mut()) };
        if h == windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE { Err(unsafe { windows_sys::Win32::Foundation::GetLastError() }) } else { Ok(Folder(h)) }
    }

    /// Where it really is, after every link and with its long names.
    pub fn real(&self) -> Option<String> {
        let mut to = vec![0u16; 32768];
        let n = unsafe { GetFinalPathNameByHandleW(self.0, to.as_mut_ptr(), to.len() as u32, FILE_NAME_NORMALIZED) } as usize;
        (n > 0 && n < to.len()).then(|| { let p = String::from_utf16_lossy(&to[..n]); p.strip_prefix(r"\\?\").map(String::from).unwrap_or(p) })
    }

    /// Everything in it, as Windows' list of the folder says it: no file is opened, so nothing comes down from the cloud.
    pub fn list(&self, buf: &mut Vec<u64>, mut each: impl FnMut(Found)) -> Result<(), u32> {
        if buf.is_empty() { buf.resize(8192, 0); }
        let mut first = true;
        loop {
            let how = if first { FileIdBothDirectoryRestartInfo } else { FileIdBothDirectoryInfo };
            first = false;
            if unsafe { GetFileInformationByHandleEx(self.0, how, buf.as_mut_ptr().cast(), (buf.len() * 8) as u32) } == 0 {
                let e = unsafe { windows_sys::Win32::Foundation::GetLastError() };
                return if e == windows_sys::Win32::Foundation::ERROR_NO_MORE_FILES { Ok(()) } else { Err(e) };
            }
            let mut at = 0usize;
            loop {
                let head = std::mem::offset_of!(FILE_ID_BOTH_DIR_INFO, FileName);
                if at + head > buf.len() * 8 { break; }
                // SAFETY: Windows wrote an entry here, and it begins inside the buffer.
                let base = unsafe { buf.as_ptr().cast::<u8>().add(at) };
                let i = unsafe { base.cast::<FILE_ID_BOTH_DIR_INFO>().read_unaligned() };
                let len = (i.FileNameLength as usize / 2).min((buf.len() * 8 - at - head) / 2);
                let name = String::from_utf16_lossy(&(0..len).map(|n| unsafe { base.add(head).cast::<u16>().add(n).read_unaligned() }).collect::<Vec<_>>());
                if name != "." && name != ".." { each(Found { name, attributes: i.FileAttributes, room: i.AllocationSize.max(0) as u64, end: i.EndOfFile.max(0) as u64, tag: if i.FileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 { i.EaSize } else { 0 }, id: i.FileId as u64 }); }
                if i.NextEntryOffset == 0 { break; }
                at += i.NextEntryOffset as usize;
            }
        }
    }
}

/// One line of a folder's list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub name: String,
    pub attributes: u32,
    /// What it takes on the disk, and how long it is.
    pub room: u64,
    pub end: u64,
    /// What kind of link or stand-in it is; 0 for a plain one.
    pub tag: u32,
    pub id: u64,
}

impl Found {
    pub fn folder(&self) -> bool { self.attributes & FILE_ATTRIBUTE_DIRECTORY != 0 }
    /// It stands for another place: a junction or a symbolic link.
    pub fn link(&self) -> bool { self.tag & 0x2000_0000 != 0 }
    /// Its contents are only in the cloud. To open it would bring it down.
    pub fn away(&self) -> bool { self.attributes & (FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS) != 0 }
    /// Bytes on the disk. A very small file lives in the table of the disk itself, with no room of its own.
    pub fn size(&self) -> u64 { if self.away() { 0 } else if self.room == 0 && self.end <= 4096 { self.end } else { self.room } }
}

/// This one line of its folder's list, with its long name: found without opening it.
pub fn line(path: &str) -> Option<Found> {
    let mut d: WIN32_FIND_DATAW = unsafe { std::mem::zeroed() };
    let h = unsafe { FindFirstFileW(wide(&far(path)).as_ptr(), &mut d) };
    if h == windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE { return None; }
    unsafe { FindClose(h) };
    let end = ((d.nFileSizeHigh as u64) << 32) | d.nFileSizeLow as u64;
    Some(Found { name: text(&d.cFileName), attributes: d.dwFileAttributes, room: end, end, tag: if d.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 { d.dwReserved0 } else { 0 }, id: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_in_the_cloud_takes_no_room() {
        let f = |attributes, room, end, tag| Found { attributes, room, end, tag, ..Default::default() };
        assert_eq!(f(FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS, 4096, 9_000_000, 0).size(), 0);
        assert_eq!((f(0, 8192, 5000, 0).size(), f(0, 0, 300, 0).size(), f(0, 0, 9_000_000, 0).size()), (8192, 300, 0)); // the last one is sparse
        let junction = f(FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT, 0, 0, 0xA000_0003);
        let onedrive = f(FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT, 0, 0, 0x9000_301A);
        assert!(junction.link() && !onedrive.link() && onedrive.folder() && !onedrive.away());
    }

    #[test]
    fn a_disk_says_where_a_path_is() {
        let (c, t) = (Disk::real("C:"), Disk::test(r"C:\Temp\disk"));
        assert_eq!((c.on(r"c:\a\b"), c.on("C:"), c.back(r"C:\a\b")), (r"C:\a\b".into(), r"C:\".into(), r"C:\a\b".into()));
        assert_eq!((t.on(r"t:\a"), t.on("T:"), t.back(r"c:\temp\DISK\a")), (r"C:\Temp\disk\a".into(), r"C:\Temp\disk\".into(), r"T:\a".into()));
    }

    #[test]
    fn dropbox_says_where_it_is() {
        let info = r#"{"personal": {"path": "D:\\Shared\\Dropbox", "host": 1, "is_team": false}, "business": {"path": "C:\\Users\\test\\Dropbox (Work)"}}"#;
        let mut two = dropbox(info, r"C:\Users\test");
        two.sort();
        assert_eq!(two, [r"C:\Users\test\Dropbox (Work)", r"D:\Shared\Dropbox"]);
        for none in ["", "{}", "[1]", r#"{"personal": 4}"#, "half of a fi"] { assert_eq!(dropbox(none, r"C:\Users\test"), [r"C:\Users\test\Dropbox"], "{none}"); }
    }

    #[test]
    fn this_computer_has_places_and_a_disk() {
        let k = known();
        assert!(k.windows.to_lowercase().ends_with(r"\windows") && !k.profile.is_empty() && k.app_data.to_lowercase().ends_with("appdata"), "{k:?}");
        let (total, free) = space(&format!("{}\\", &k.windows[..2])).unwrap();
        assert!(free <= total);
    }
}
