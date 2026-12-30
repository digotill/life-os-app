//! Where screenshots and clips go: `03_Gaming\<Screenshots|Clips>\<Game>\<Game> YYYY-MM-DD HH-MM-SS.ext`, as the
//! Clips page sorts them (a folder is a game). Outside a game: the `Desktop` folder. Nothing is ever overwritten.

use std::path::{Path, PathBuf};

pub const DESKTOP: &str = "Desktop";

/// A game's folder or exe name, and the name its files already have.
const NAMES: &[(&str, &str)] = &[
    ("Tom Clancy's Rainbow Six Siege", "Siege"), ("RainbowSix", "Siege"), ("RainbowSix_Vulkan", "Siege"),
    ("Counter-Strike Global Offensive", "CSGO"), ("cs2", "CSGO"), ("Destiny 2", "Destiny"), ("destiny2", "Destiny"),
    ("RobloxPlayerBeta", "Roblox"), ("javaw", "Minecraft"), ("FortniteClient-Win64-Shipping", "Fortnite"),
    ("VALORANT-Win64-Shipping", "Valorant"), ("r5apex", "Apex Legends"), ("r5apex_dx12", "Apex Legends"),
    ("playclient", "Erakantos"), ("pzgme", "PuneXGames"), ("Overwatch", "Overwatch"),
];

/// Folders whose child folders are games.
const LIBRARIES: &[&str] = &[r"\steamapps\common\", r"\epic games\", r"\riot games\", r":\games\", r"\xboxgames\", r"\ea games\"];

fn named(key: &str) -> Option<&'static str> {
    NAMES.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| *v)
}

/// The game the program at `exe` belongs to, or `Desktop`.
pub fn game_of(exe: &str) -> String {
    let stem = Path::new(exe).file_stem().and_then(|s| s.to_str()).unwrap_or_default();
    if let Some(n) = named(stem) { return n.into(); }
    let low = exe.to_ascii_lowercase();
    for lib in LIBRARIES {
        let Some(at) = low.find(lib) else { continue };
        let rest = &exe[at + lib.len()..];
        // The launcher's own folder is not a game.
        if let Some((folder, _)) = rest.split_once('\\') && !["Launcher", "Riot Client", "Epic Online Services"].contains(&folder) {
            return named(folder).map_or_else(|| folder.to_string(), Into::into);
        }
    }
    DESKTOP.into()
}

/// An open handle to a running program.
pub struct Program(usize);

impl Drop for Program {
    fn drop(&mut self) { unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0 as _) }; }
}

impl Program {
    /// The program of the window in front.
    fn front() -> Option<Program> { Program::of(unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() }) }

    /// The program of a window.
    pub fn of(window: windows_sys::Win32::Foundation::HWND) -> Option<Program> {
        use windows_sys::Win32::{System::Threading::*, UI::WindowsAndMessaging::GetWindowThreadProcessId};
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(window, &mut pid);
            // "Limited information" works on a game that runs as admin or under an anti-cheat.
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            (!h.is_null()).then_some(Program(h as usize))
        }
    }

    pub fn exe(&self) -> String {
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = unsafe { windows_sys::Win32::System::Threading::QueryFullProcessImageNameW(self.0 as _, 0, buf.as_mut_ptr(), &mut len) };
        if ok == 0 { String::new() } else { String::from_utf16_lossy(&buf[..len as usize]) }
    }

    pub fn runs(&self) -> bool {
        const STILL_ACTIVE: u32 = 259;
        let mut code = 0;
        unsafe { windows_sys::Win32::System::Threading::GetExitCodeProcess(self.0 as _, &mut code) != 0 && code == STILL_ACTIVE }
    }
}

/// The exe of the window in front; empty when Windows will not say.
pub fn front_exe() -> String { Program::front().map(|p| p.exe()).unwrap_or_default() }

/// The exe of the app in front. The window of an older Store app belongs to a program of Windows, and the app sits inside it.
pub fn front_app() -> String {
    use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::{EnumChildWindows, GetForegroundWindow}};
    const HOST: &str = r"\applicationframehost.exe";
    unsafe extern "system" fn look(w: HWND, found: isize) -> i32 {
        let exe = Program::of(w).map(|p| p.exe()).unwrap_or_default();
        if exe.is_empty() || exe.to_lowercase().ends_with(HOST) { return 1; }
        // SAFETY: the address of `inside` below, which lives until EnumChildWindows is back.
        unsafe { *(found as *mut String) = exe };
        0
    }
    // SAFETY: Windows answers for a window that is gone too, and calls `look` only during this call.
    unsafe {
        let w = GetForegroundWindow();
        let exe = Program::of(w).map(|p| p.exe()).unwrap_or_default();
        if !exe.to_lowercase().ends_with(HOST) { return exe; }
        let mut inside = String::new();
        EnumChildWindows(w, Some(look), &raw mut inside as isize);
        inside
    }
}

/// The program in front, when it is a game.
pub fn front_game() -> Option<Program> { Program::front().filter(|p| game_of(&p.exe()) != DESKTOP) }

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Shot, Clip, Recording }

/// `<root>\<Game>` (an existing folder keeps its own letters) and the start of the file's name. "Recording" right before
/// the date is how the Clips page tells a recording from a clip (`isRecording` in names.ts).
fn place(root: &Path, game: &str, kind: Kind) -> (PathBuf, String) {
    let have = std::fs::read_dir(root).into_iter().flatten().flatten()
        .filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|n| n.eq_ignore_ascii_case(game));
    let folder = have.unwrap_or_else(|| game.to_string());
    let stem = match kind {
        Kind::Recording if game == DESKTOP => "Screen Recording".into(),
        Kind::Recording => format!("{folder} Recording"),
        _ if game != DESKTOP => folder.clone(),
        Kind::Clip => "Clip".into(),
        Kind::Shot => "Screenshot".into(),
    };
    (root.join(folder), stem)
}

fn wide(p: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    p.as_os_str().encode_wide().chain([0]).collect()
}

/// Moves a finished file into `<root>\<game>` under the first free name. Windows itself refuses to replace a file.
pub fn keep(from: &Path, root: &Path, game: &str, kind: Kind, when: chrono::NaiveDateTime) -> Result<PathBuf, String> {
    use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_COPY_ALLOWED};
    let ext = from.extension().and_then(|e| e.to_str()).unwrap_or_default();
    let (dir, stem) = place(root, game, kind);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not make {}: {e}", dir.display()))?;
    let name = format!("{stem} {}", when.format("%Y-%m-%d %H-%M-%S"));
    let mut busy = 0;
    for n in 0..100 {
        let file = if n == 0 { format!("{name}.{ext}") } else { format!("{name} {n:02}.{ext}") };
        let to = dir.join(file);
        if to.exists() { continue; }
        let e = loop {
            if unsafe { MoveFileExW(wide(from).as_ptr(), wide(&to).as_ptr(), MOVEFILE_COPY_ALLOWED) } != 0 { return Ok(to); }
            let e = std::io::Error::last_os_error();
            // Refused, or in use: a virus scanner or OneDrive looks at every new file for a moment.
            if !matches!(e.raw_os_error(), Some(5 | 32 | 33)) || busy == 6 { break e; }
            busy += 1;
            std::thread::sleep(std::time::Duration::from_millis(250));
        };
        if e.kind() != std::io::ErrorKind::AlreadyExists { return Err(format!("Could not save {}: {e}", to.display())); }
    }
    Err("Too many files from the same second".into())
}

/// Bytes free for this user on the drive of `dir`.
pub fn free(dir: &Path) -> Option<u64> {
    let mut free = 0u64;
    let ok = unsafe { windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(wide(dir).as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
    (ok != 0).then_some(free)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_is_named_by_its_library_folder() {
        assert_eq!(game_of(r"C:\Program Files (x86)\Steam\steamapps\common\Valheim\valheim.exe"), "Valheim");
        assert_eq!(game_of(r"D:\SteamLibrary\steamapps\common\Counter-Strike Global Offensive\game\bin\cs2.exe"), "CSGO");
        assert_eq!(game_of(r"C:\Program Files\Epic Games\RocketLeague\Binaries\RocketLeague.exe"), "RocketLeague");
        assert_eq!(game_of(r"C:\Users\x\AppData\Local\Roblox\Versions\v1\RobloxPlayerBeta.exe"), "Roblox");
        assert_eq!(game_of(r"C:\Program Files\Epic Games\Launcher\Portal\EpicGamesLauncher.exe"), DESKTOP);
        assert_eq!(game_of(r"C:\Windows\explorer.exe"), DESKTOP);
        assert_eq!(game_of(""), DESKTOP);
    }

    #[test]
    fn saved_files_never_replace_each_other() {
        let dir = std::env::temp_dir().join(format!("lifeos-pc-files-{}", std::process::id()));
        let root = dir.join("Clips");
        std::fs::create_dir_all(root.join("REPO")).unwrap();
        let when = chrono::NaiveDate::from_ymd_opt(2026, 7, 1).unwrap().and_hms_opt(9, 8, 7).unwrap();
        let make = |name: &str| { let f = dir.join(name); std::fs::write(&f, name).unwrap(); f };
        let a = keep(&make("a.mp4"), &root, "repo", Kind::Clip, when).unwrap();
        let b = keep(&make("b.mp4"), &root, "repo", Kind::Clip, when).unwrap();
        let c = keep(&make("c.png"), &root, DESKTOP, Kind::Shot, when).unwrap();
        let of = |game, kind| place(&root, game, kind).1;
        assert_eq!((of("repo", Kind::Recording), of(DESKTOP, Kind::Recording), of(DESKTOP, Kind::Clip)), ("REPO Recording".into(), "Screen Recording".into(), "Clip".into()));
        assert_eq!(a, root.join(r"REPO\REPO 2026-07-01 09-08-07.mp4"));
        assert_eq!(b, root.join(r"REPO\REPO 2026-07-01 09-08-07 01.mp4"));
        assert_eq!(c, root.join(r"Desktop\Screenshot 2026-07-01 09-08-07.png"));
        assert_eq!(std::fs::read_to_string(&a).unwrap(), "a.mp4");
        // A scanner holds the new file for a moment: it is tried again.
        use std::os::windows::fs::OpenOptionsExt;
        let held = make("d.mp4");
        let hold = std::fs::OpenOptions::new().read(true).share_mode(1).open(&held).unwrap();
        let let_go = std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(400)); drop(hold) });
        assert!(keep(&held, &root, "repo", Kind::Clip, when).is_ok_and(|p| p.exists()) && !held.exists());
        let_go.join().unwrap();
        assert!(free(&root).is_some_and(|n| n > 0));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
