//! The real `Store`: Windows' registry, the Startup folders, shortcuts and the Task Scheduler. It decides nothing.

use super::{Store, Value};
use std::path::Path;
use windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READ};
use windows::Win32::System::TaskScheduler::{ITaskFolder, ITaskService, TaskScheduler, TASK_CREATE, TASK_LOGON_GROUP, TASK_LOGON_INTERACTIVE_TOKEN, TASK_LOGON_S4U, TASK_LOGON_SERVICE_ACCOUNT};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{IShellLinkW, SHParseDisplayName, ShellLink};
use windows::core::{BSTR, HSTRING, Interface};
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::UI::Shell::SHLoadIndirectString;

pub struct Windows;

/// A file in a Startup folder is a shortcut or a small script. Anything bigger is not read.
const BIGGEST: u64 = 1 << 20;

/// Runs `f` on a thread of its own, set up as the shell's shortcuts want it.
pub fn on_a_shell_thread<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| s.spawn(|| {
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        let done = f();
        if com { unsafe { CoUninitialize() } }
        done
    }).join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
}

/// Windows lets go of its own libraries when the last thread with COM ends, but the `windows` crate keeps calling into them: that
/// was a crash at the end of a run. One hold for the life of the program keeps them there.
pub fn com_stays() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| { if let Err(e) = unsafe { windows::Win32::System::Com::CoIncrementMTAUsage() } { crate::dictation::log(&format!("COM does not stay: {e}")); } });
}
/// Life OS is no packaged app. When Windows says it runs in a package, such an app started it and it got that app's registry.
pub fn in_a_package() -> bool { com_stays(); windows::ApplicationModel::Package::Current().is_ok() }

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn text(data: &[u16]) -> String { String::from_utf16_lossy(data.split(|&c| c == 0).next().unwrap_or(&[])) }
fn registry(key: &str) -> bool { key.starts_with("HK") }

struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

fn split(path: &str) -> (HKEY, Vec<u16>) {
    let (hive, sub) = path.split_once('\\').unwrap_or((path, ""));
    (if hive == "HKLM" { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER }, wide(sub))
}

impl Key {
    fn open(path: &str) -> Option<Key> {
        let ((hive, sub), mut key) = (split(path), std::ptr::null_mut());
        (unsafe { RegOpenKeyExW(hive, sub.as_ptr(), 0, KEY_READ, &mut key) } == ERROR_SUCCESS).then_some(Key(key))
    }

    fn create(path: &str) -> Option<Key> {
        let ((hive, sub), mut key) = (split(path), std::ptr::null_mut());
        let made = unsafe { RegCreateKeyExW(hive, sub.as_ptr(), 0, std::ptr::null(), 0, KEY_READ | KEY_WRITE, std::ptr::null(), &mut key, std::ptr::null_mut()) };
        (made == ERROR_SUCCESS).then_some(Key(key))
    }

    /// The names of the values, or of the subkeys.
    fn list(&self, subkeys: bool) -> Vec<String> {
        let mut out = Vec::new();
        for i in 0.. {
            let mut name = vec![0u16; if subkeys { 256 } else { 16384 }]; // Windows' own limits
            let mut len = name.len() as u32;
            let got = unsafe {
                if subkeys {
                    RegEnumKeyExW(self.0, i, name.as_mut_ptr(), &mut len, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())
                } else {
                    RegEnumValueW(self.0, i, name.as_mut_ptr(), &mut len, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())
                }
            };
            if got != ERROR_SUCCESS && got != ERROR_MORE_DATA { break; }
            out.push(String::from_utf16_lossy(&name[..(len as usize).min(name.len())]));
        }
        out
    }

    fn get(&self, name: &str) -> Option<Value> {
        let (name, mut kind, mut len) = (wide(name), 0u32, 0u32);
        if unsafe { RegQueryValueExW(self.0, name.as_ptr(), std::ptr::null(), &mut kind, std::ptr::null_mut(), &mut len) } != ERROR_SUCCESS { return None; }
        let mut data = vec![0u8; len as usize];
        (unsafe { RegQueryValueExW(self.0, name.as_ptr(), std::ptr::null(), &mut kind, data.as_mut_ptr(), &mut len) } == ERROR_SUCCESS).then(|| { data.truncate(len as usize); Value { kind, data } })
    }
}

impl Store for Windows {
    fn keys(&self, key: &str) -> Vec<String> { Key::open(key).map(|k| k.list(true)).unwrap_or_default() }

    fn names(&self, key: &str) -> Vec<String> {
        if registry(key) { return Key::open(key).map(|k| k.list(false)).unwrap_or_default(); }
        std::fs::read_dir(key).into_iter().flatten().flatten().filter(|f| f.path().is_file()).map(|f| f.file_name().to_string_lossy().into_owned()).collect()
    }

    fn get(&self, key: &str, name: &str) -> Option<Value> {
        if registry(key) { return Key::open(key)?.get(name); }
        let file = Path::new(key).join(name);
        (std::fs::metadata(&file).ok()?.len() <= BIGGEST).then(|| std::fs::read(&file).ok().map(|data| Value { kind: 0, data }))?
    }

    fn put(&self, key: &str, name: &str, value: Option<&Value>) -> bool {
        if registry(key) {
            let n = wide(name);
            return match value {
                Some(v) => Key::create(key).is_some_and(|k| unsafe { RegSetValueExW(k.0, n.as_ptr(), 0, v.kind, v.data.as_ptr(), v.data.len() as u32) } == ERROR_SUCCESS),
                None => Key::create(key).is_some_and(|k| [ERROR_SUCCESS, ERROR_FILE_NOT_FOUND].contains(&unsafe { RegDeleteValueW(k.0, n.as_ptr()) })),
            };
        }
        let file = Path::new(key).join(name);
        match value {
            Some(v) => std::fs::create_dir_all(key).and_then(|_| std::fs::write(&file, &v.data)).is_ok(),
            None => !file.exists() || crate::recycle::to_windows_bin(&file).is_ok(), // the Recycle Bin, never away for good
        }
    }

    /// A program Windows will not let us look at is there.
    fn exists(&self, path: &str) -> bool { Path::new(path).try_exists().unwrap_or(true) }

    fn link(&self, path: &str) -> Option<(String, String, String)> {
        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
            link.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(path), STGM_READ).ok()?;
            let (mut program, mut args, mut dir) = ([0u16; 1024], [0u16; 2048], [0u16; 1024]);
            let mut found = WIN32_FIND_DATAW::default();
            let _ = link.GetPath(&mut program, &mut found, 0); // a shortcut to a Store app has no path: that is fine
            let _ = link.GetArguments(&mut args);
            let _ = link.GetWorkingDirectory(&mut dir);
            Some((text(&program), text(&args), text(&dir)))
        }
    }

    fn about(&self, program: &str) -> Option<(String, String)> {
        use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
        let path = wide(program);
        unsafe {
            let size = GetFileVersionInfoSizeW(path.as_ptr(), std::ptr::null_mut());
            let mut data = vec![0u8; size as usize];
            if size == 0 || GetFileVersionInfoW(path.as_ptr(), 0, size, data.as_mut_ptr().cast()) == 0 { return None; }
            let ask = |what: &str| -> Option<&[u16]> {
                let (mut at, mut len) = (std::ptr::null_mut(), 0u32);
                (VerQueryValueW(data.as_ptr().cast(), wide(what).as_ptr(), &mut at, &mut len) != 0 && !at.is_null() && len > 0).then(|| std::slice::from_raw_parts(at.cast::<u16>(), len as usize))
            };
            // Its first language and the table of its letters: two numbers. The length of these is in bytes, that of a text in letters.
            let lang = ask(r"\VarFileInfo\Translation").filter(|l| l.len() >= 4).map(|l| format!("{:04x}{:04x}", l[0], l[1]))?;
            let word = |w: &str| ask(&format!(r"\StringFileInfo\{lang}\{w}")).map(|t| text(t).trim().to_string()).unwrap_or_default();
            Some((word("FileDescription"), word("CompanyName")))
        }
    }

    /// The same shortcut that dragging the app out of Windows' own Applications folder makes.
    fn app_link(&self, app: &str) -> Option<Vec<u8>> {
        let file = std::env::temp_dir().join(format!("lifeos-link-{}.lnk", std::process::id()));
        let made = unsafe {
            let mut item = std::ptr::null_mut();
            SHParseDisplayName(&HSTRING::from(format!(r"shell:AppsFolder\{app}")), None, &mut item, 0, None).ok()?;
            let save = || -> windows::core::Result<()> {
                let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                link.SetIDList(item)?;
                link.cast::<IPersistFile>()?.Save(&HSTRING::from(file.as_path()), true)
            };
            let saved = save();
            CoTaskMemFree(Some(item as *const _));
            saved
        };
        let data = made.ok().and_then(|_| std::fs::read(&file).ok());
        let _ = std::fs::remove_file(&file);
        data
    }

    fn shown(&self, source: &str) -> Option<String> {
        let mut out = [0u16; 512];
        let ok = unsafe { SHLoadIndirectString(wide(source).as_ptr(), out.as_mut_ptr(), out.len() as u32, std::ptr::null()) } >= 0;
        ok.then(|| text(&out)).filter(|t| !t.is_empty())
    }

    /// Asks for no more than this one change. A test key is no service: there the number is written as it stands.
    fn service(&self, key: &str, start: u32, late: bool) -> bool {
        use windows_sys::Win32::System::Services::*;
        let Some(name) = key.strip_prefix(r"HKLM\SYSTEM\CurrentControlSet\Services\") else { return self.put(key, "Start", Some(&Value { kind: super::NUMBER, data: start.to_le_bytes().to_vec() })) };
        unsafe {
            let all = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT);
            if all.is_null() { return false; }
            let one = OpenServiceW(all, wide(name).as_ptr(), SERVICE_CHANGE_CONFIG);
            let mut done = false;
            if !one.is_null() {
                let same = std::ptr::null;
                done = ChangeServiceConfigW(one, SERVICE_NO_CHANGE, start, SERVICE_NO_CHANGE, same(), same(), std::ptr::null_mut(), same(), same(), same(), same()) != 0;
                if done && late {
                    let after = SERVICE_DELAYED_AUTO_START_INFO { fDelayedAutostart: 1 };
                    ChangeServiceConfig2W(one, SERVICE_CONFIG_DELAYED_AUTO_START_INFO, (&raw const after).cast()); // it starts by itself all the same
                }
                CloseServiceHandle(one);
            }
            CloseServiceHandle(all);
            done
        }
    }

    fn task(&self, path: &str, on: bool) -> bool {
        (|| unsafe {
            let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
            let none = VARIANT::default();
            service.Connect(&none, &none, &none, &none)?;
            service.GetFolder(&BSTR::from(r"\"))?.GetTask(&BSTR::from(path))?.SetEnabled(on.into())
        })().is_ok()
    }

    fn task_out(&self, path: &str) -> bool {
        (|| unsafe {
            let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
            let none = VARIANT::default();
            service.Connect(&none, &none, &none, &none)?;
            service.GetFolder(&BSTR::from(r"\"))?.DeleteTask(&BSTR::from(path), 0)
        })().is_ok()
    }

    fn task_back(&self, path: &str, xml: &str) -> bool {
        // Who it runs as stands in the definition. One of a group or of Windows' own accounts is registered as such.
        let kind = if xml.contains("<GroupId>") { TASK_LOGON_GROUP } else if ["S-1-5-18", "S-1-5-19", "S-1-5-20"].iter().any(|u| xml.contains(&format!("<UserId>{u}</UserId>"))) { TASK_LOGON_SERVICE_ACCOUNT } else if xml.contains("<LogonType>S4U</LogonType>") { TASK_LOGON_S4U } else { TASK_LOGON_INTERACTIVE_TOKEN };
        (|| unsafe {
            let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
            let none = VARIANT::default();
            service.Connect(&none, &none, &none, &none)?;
            service.GetFolder(&BSTR::from(r"\"))?.RegisterTask(&BSTR::from(path), &BSTR::from(xml), TASK_CREATE.0, &none, &none, kind, &none).map(|_| ())
        })().is_ok()
    }

    /// The tasks this user may see, with what Windows wrote about each. Windows' own folder is left out.
    fn tasks(&self) -> Vec<(String, String)> {
        fn read(folder: &ITaskFolder, deep: u8, out: &mut Vec<(String, String)>) -> windows::core::Result<()> {
            unsafe {
                let tasks = folder.GetTasks(0)?;
                for i in 1..=tasks.Count()? {
                    let one = || -> windows::core::Result<(String, String)> { let t = tasks.get_Item(&VARIANT::from(i))?; Ok((t.Path()?.to_string(), t.Xml()?.to_string())) };
                    if let Ok(t) = one() { out.push(t); } // one that cannot be read costs only itself
                }
                if deep == 0 { return Ok(()); }
                let folders = folder.GetFolders(0)?;
                for i in 1..=folders.Count()? {
                    let f = folders.get_Item(&VARIANT::from(i))?;
                    if f.Path()? != r"\Microsoft" { let _ = read(&f, deep - 1, out); }
                }
                Ok(())
            }
        }
        let mut out = Vec::new();
        let _ = (|| unsafe {
            let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
            let none = VARIANT::default();
            service.Connect(&none, &none, &none, &none)?;
            read(&service.GetFolder(&BSTR::from(r"\"))?, 2, &mut out)
        })();
        out
    }
}
