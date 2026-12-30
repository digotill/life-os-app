//! The Windows calls behind the app list and the updates.

use std::path::{Path, PathBuf};
use windows::core::{HSTRING, PCWSTR};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_MORE_DATA, ERROR_SUCCESS, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Registry::*;

pub struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

#[derive(Clone, Copy, PartialEq)]
pub enum Hive { Machine64, Machine32, User }

impl Key {
    pub fn open(hive: Hive, path: &str) -> Option<Key> {
        let (root, view) = match hive {
            Hive::Machine64 => (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY),
            Hive::Machine32 => (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY),
            Hive::User => (HKEY_CURRENT_USER, 0),
        };
        let mut key = std::ptr::null_mut();
        (unsafe { RegOpenKeyExW(root, wide(path).as_ptr(), 0, KEY_READ | view, &mut key) } == ERROR_SUCCESS).then_some(Key(key))
    }

    pub fn subkeys(&self) -> Vec<String> {
        let mut out = Vec::new();
        for i in 0.. {
            let mut name = [0u16; 256]; // Windows' own limit for a key's name
            let mut len = name.len() as u32;
            if unsafe { RegEnumKeyExW(self.0, i, name.as_mut_ptr(), &mut len, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) } != ERROR_SUCCESS { break; }
            out.push(String::from_utf16_lossy(&name[..len as usize]));
        }
        out
    }

    /// The names of its values.
    pub fn values(&self) -> Vec<String> {
        let mut out = Vec::new();
        for i in 0.. {
            let mut name = vec![0u16; 16384]; // Windows' own limit for a value's name
            let mut len = name.len() as u32;
            if unsafe { RegEnumValueW(self.0, i, name.as_mut_ptr(), &mut len, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) } != ERROR_SUCCESS { break; }
            out.push(String::from_utf16_lossy(&name[..len as usize]));
        }
        out
    }

    /// A text value, trimmed, with its %variables% filled in; empty when there is none.
    pub fn text(&self, name: &str) -> String {
        let (name, mut len) = (wide(name), 0u32);
        let get = |data: *mut u16, len: &mut u32| unsafe { RegGetValueW(self.0, std::ptr::null(), name.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), data.cast(), len) };
        if get(std::ptr::null_mut(), &mut len) != ERROR_SUCCESS { return String::new(); }
        // With a %variable% inside, the first answer is only a guess: Windows says then how much more it needs.
        let mut data = Vec::new();
        for _ in 0..4 {
            data = vec![0u16; len as usize / 2 + 1];
            len = data.len() as u32 * 2;
            match get(data.as_mut_ptr(), &mut len) { ERROR_SUCCESS => break, ERROR_MORE_DATA => data.clear(), _ => return String::new() }
        }
        String::from_utf16_lossy(data.split(|&c| c == 0).next().unwrap_or(&[])).trim().to_string()
    }

    pub fn number(&self, name: &str) -> Option<u32> {
        let (mut n, mut len) = (0u32, 4u32);
        (unsafe { RegGetValueW(self.0, std::ptr::null(), wide(name).as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&raw mut n).cast(), &mut len) } == ERROR_SUCCESS).then_some(n)
    }
}

/// The graphics card with the most memory: how many GB, and its name. None when Windows does not say.
pub fn graphics_card() -> Option<(f64, String)> {
    const ALL: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    (0..16).filter_map(|i| {
        let k = Key::open(Hive::Machine64, &format!(r"{ALL}\{i:04}"))?;
        let (mut n, mut len) = (0u64, 8u32);
        // Some drivers write the number as plain bytes.
        let got = unsafe { RegGetValueW(k.0, std::ptr::null(), wide("HardwareInformation.qwMemorySize").as_ptr(), RRF_RT_QWORD, std::ptr::null_mut(), (&raw mut n).cast(), &mut len) };
        (got == ERROR_SUCCESS && n > 0).then(|| ((n as f64 / (1u64 << 30) as f64).round().max(1.0), k.text("DriverDesc")))
    }).max_by(|a, b| a.0.total_cmp(&b.0))
}

/// The drives that are built in, such as `C:\`. A network drive can take a minute to say that it is not there.
pub fn drives() -> Vec<String> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    const FIXED: u32 = 3;
    let there = unsafe { GetLogicalDrives() };
    (0..26u8).filter(|i| there & (1 << i) != 0).map(|i| format!(r"{}:\", (b'A' + i) as char)).filter(|d| unsafe { GetDriveTypeW(wide(d).as_ptr()) } == FIXED).collect()
}

/// Runs on its own thread, set up the way the shell wants it.
pub fn shell<T: Send>(work: impl FnOnce() -> T + Send) -> Option<T> {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    std::thread::scope(|s| s.spawn(|| {
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        let out = work();
        if com { unsafe { CoUninitialize() }; }
        out
    }).join().ok())
}

/// What each shortcut opens: the file, its program and the arguments. One that does not read is left out.
pub fn shortcuts(files: Vec<PathBuf>) -> Vec<(PathBuf, String, String)> {
    use windows::core::Interface;
    use windows::Win32::System::Com::{CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ};
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    let one = |file: &Path| -> windows::core::Result<(String, String)> {
        let text = |b: &[u16]| String::from_utf16_lossy(b.split(|c| *c == 0).next().unwrap_or(&[]));
        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.cast::<IPersistFile>()?.Load(&HSTRING::from(file), STGM_READ)?;
            let (mut target, mut args) = ([0u16; 1024], [0u16; 1024]);
            link.GetPath(&mut target, std::ptr::null_mut(), 0)?;
            let _ = link.GetArguments(&mut args);
            Ok((text(&target), text(&args)))
        }
    };
    shell(|| files.into_iter().filter_map(|f| one(&f).ok().map(|(t, a)| (f, t, a))).collect()).unwrap_or_default()
}

/// The file a shortcut takes its picture from: the one it names, else its program. "" when it names none.
pub fn icon_of(link: &str) -> String {
    use windows::core::Interface;
    use windows::Win32::System::Com::{CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ};
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    let text = |b: &[u16]| String::from_utf16_lossy(b.split(|c| *c == 0).next().unwrap_or(&[]));
    let read = || -> windows::core::Result<String> {
        unsafe {
            let it: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            it.cast::<IPersistFile>()?.Load(&HSTRING::from(link), STGM_READ)?;
            let (mut own, mut program, mut n) = ([0u16; 1024], [0u16; 1024], 0);
            it.GetIconLocation(&mut own, &mut n)?;
            let _ = it.GetPath(&mut program, std::ptr::null_mut(), 0);
            Ok([text(&own), text(&program)].into_iter().find(|p| !p.is_empty()).unwrap_or_default())
        }
    };
    crate::pc::startup::filled(&read().unwrap_or_default())
}

/// The program has a picture of its own. Without one, Windows would draw the same white sheet for all.
pub fn has_icon(path: &str) -> bool {
    use windows_sys::Win32::UI::Shell::ExtractIconExW;
    unsafe { ExtractIconExW(wide(path).as_ptr(), -1, std::ptr::null_mut(), std::ptr::null_mut(), 0) > 0 }
}

/// The path of each running program, or its file name when Windows will not say more.
pub fn processes() -> Vec<String> {
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
    let mut out = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE { return out; }
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snap, &mut e) != 0;
        while more {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, e.th32ProcessID);
            let (mut path, mut len) = ([0u16; 1024], 1024u32);
            let known = !h.is_null() && QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut len) != 0;
            if !h.is_null() { CloseHandle(h); }
            let name = if known { &path[..len as usize] } else { e.szExeFile.split(|&c| c == 0).next().unwrap_or(&[]) };
            out.push(String::from_utf16_lossy(name));
            more = Process32NextW(snap, &mut e) != 0;
        }
        CloseHandle(snap);
    }
    out
}

/// A test window: what it would open is written down in place of that.
pub fn pretends() -> bool { super::test().is_some() }

/// Opens a program, a shortcut or an address, as a double click does. No shell reads the arguments.
/// Windows shows its admin prompt when the program asks for one.
pub fn launch(file: &str, args: &str, dir: &str) -> Result<(), String> {
    if super::test().is_some() {
        use std::io::Write;
        std::fs::create_dir_all(super::home()).map_err(|e| e.to_string())?;
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(super::home().join("started.txt")).map_err(|e| e.to_string())?;
        return writeln!(f, "{file}|{args}").map_err(|e| e.to_string());
    }
    let (file, args, dir) = (HSTRING::from(file), HSTRING::from(args), HSTRING::from(dir));
    // Its own thread: the shell wants a thread set up its way.
    std::thread::spawn(move || {
        use windows::Win32::Foundation::ERROR_CANCELLED;
        use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
        use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW};
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let mut info = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
            lpFile: PCWSTR(file.as_ptr()), lpParameters: PCWSTR(args.as_ptr()), lpDirectory: PCWSTR(dir.as_ptr()), nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        unsafe {
            let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let done = ShellExecuteExW(&mut info).map_err(|e| if e.code() == ERROR_CANCELLED.to_hresult() { "Windows did not get a yes, so nothing changed.".to_string() } else { e.message() });
            if com { CoUninitialize(); }
            done
        }
    }).join().unwrap_or_else(|_| Err("Windows could not start it.".into()))
}

/// How long nobody touched the keyboard, the mouse or the screen.
pub fn idle() -> std::time::Duration {
    use windows::Win32::{System::SystemInformation::GetTickCount, UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO}};
    let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, ..Default::default() };
    if !unsafe { GetLastInputInfo(&mut last) }.as_bool() { return std::time::Duration::ZERO; }
    std::time::Duration::from_millis(unsafe { GetTickCount() }.wrapping_sub(last.dwTime) as u64)
}

pub fn on_battery() -> bool {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.is_ok() && s.ACLineStatus == 0
}

/// Windows' battery saver is on.
pub fn saver() -> bool {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.is_ok() && s.SystemStatusFlag == 1
}

/// Made-up registry entries for the tests, in the place the dry run uses too.
#[cfg(test)]
pub mod pretend {
    use super::*;
    pub fn put(path: &str, name: &str, value: &str) { set(path, name, REG_SZ, &wide(value).iter().flat_map(|c| c.to_le_bytes()).collect::<Vec<_>>()) }
    fn set(path: &str, name: &str, kind: u32, v: &[u8]) {
        let mut key = std::ptr::null_mut();
        unsafe {
            assert_eq!(RegCreateKeyExW(HKEY_CURRENT_USER, wide(path).as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS, std::ptr::null(), &mut key, std::ptr::null_mut()), ERROR_SUCCESS);
            RegSetValueExW(key, wide(name).as_ptr(), 0, kind, v.as_ptr(), v.len() as u32);
            RegCloseKey(key);
        }
    }
    /// Its own place, gone at the end of the test.
    pub struct Place(pub String);
    impl Place { pub fn new(name: &str) -> Place { Place(format!(r"Software\LifeOSTest\unit-{name}-{}", std::process::id())) } }
    impl Drop for Place { fn drop(&mut self) { unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, wide(&self.0).as_ptr()) }; } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_says_what_it_opens() {
        use windows::core::Interface;
        use windows::Win32::System::Com::{CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER};
        use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
        let d = super::super::exe::tmp("shortcut");
        let (exe, file, bad) = (d.join("My Notes.exe"), d.join("Notes.lnk"), d.join("Bad.lnk"));
        std::fs::write(&bad, "no shortcut").unwrap();
        let (to, at) = (exe.clone(), file.clone());
        shell(move || unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            link.SetPath(&HSTRING::from(to.as_path())).unwrap();
            link.SetArguments(windows::core::w!("--open \"a b\"")).unwrap();
            link.cast::<IPersistFile>().unwrap().Save(&HSTRING::from(at.as_path()), true).unwrap();
        }).unwrap();
        super::super::exe::fake(&exe, true, 9); // only now: Windows saves no shortcut to a broken program
        let got = shortcuts(vec![bad, file.clone(), d.join("none.lnk")]);
        assert_eq!(got.len(), 1);
        assert_eq!((&got[0].0, got[0].2.as_str()), (&file, "--open \"a b\""));
        assert!(got[0].1.to_lowercase().ends_with(r"\my notes.exe"), "{}", got[0].1); // Windows can write the folders before it the short way
        assert!(!has_icon(&exe.to_string_lossy()));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn the_registrys_values_have_names() {
        let place = pretend::Place::new("values");
        for n in ["One_1.0", "Two"] { pretend::put(&place.0, n, "x"); }
        let mut names = Key::open(Hive::User, &place.0).unwrap().values();
        names.sort();
        assert_eq!(names, ["One_1.0", "Two"]);
        assert!(!drives().is_empty());
    }
}
