//! The Windows file and folder picker, over the window, on a thread of its own (single-threaded COM).

use std::path::PathBuf;

type R<T> = Result<T, String>;

pub struct Pick<'a> { pub folders: bool, pub many: bool, pub title: &'a str, pub types: &'a [&'a str] }

/// The chosen files or folders; empty when you cancel.
pub fn pick(window: &tauri::WebviewWindow, p: Pick) -> R<Vec<PathBuf>> {
    // Nobody presses in the picker of a test window (scripts/e2e): what stands in this file is what was picked.
    if std::env::var_os("LIFEOS_CALENDAR_MOCK").is_some() && let Ok(t) = std::fs::read_to_string(std::env::temp_dir().join("lifeos-e2e-pick.txt")) { return Ok(t.lines().map(PathBuf::from).collect()); }
    let owner = window.hwnd().ok().map(|h| h.0 as isize);
    let (folders, many, title) = (p.folders, p.many, p.title.to_string());
    let types: Vec<String> = p.types.iter().map(|t| format!("*.{t}")).collect();
    std::thread::spawn(move || show(owner, folders, many, &title, &types)).join().map_err(|_| "The picker stopped".to_string())?
}

fn show(owner: Option<isize>, folders: bool, many: bool, title: &str, types: &[String]) -> R<Vec<PathBuf>> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_ALLOWMULTISELECT, FOS_DONTADDTORECENT, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH};
    use windows::core::{HSTRING, PCWSTR};
    let owner = owner.map(|h| HWND(h as _));
    let e = |e: windows::core::Error| e.to_string();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).map_err(e)?;
        let mut o = d.GetOptions().map_err(e)? | FOS_FORCEFILESYSTEM | FOS_DONTADDTORECENT; // a picked paper does not show in the lists of Windows
        if folders { o |= FOS_PICKFOLDERS; }
        if many { o |= FOS_ALLOWMULTISELECT; }
        d.SetOptions(o).map_err(e)?;
        let t = HSTRING::from(title);
        let _ = d.SetTitle(PCWSTR(t.as_ptr()));
        let (name, spec) = (HSTRING::from("Files to choose from"), HSTRING::from(types.join(";")));
        if !folders && !types.is_empty() {
            let f = [COMDLG_FILTERSPEC { pszName: PCWSTR(name.as_ptr()), pszSpec: PCWSTR(spec.as_ptr()) }];
            d.SetFileTypes(&f).map_err(e)?;
        }
        if d.Show(owner).is_err() { return Ok(vec![]); } // cancelled
        let all = d.GetResults().map_err(e)?;
        let mut out = vec![];
        for i in 0..all.GetCount().map_err(e)? {
            let p = all.GetItemAt(i).map_err(e)?.GetDisplayName(SIGDN_FILESYSPATH).map_err(e)?;
            let s = p.to_string().map_err(|e| e.to_string());
            CoTaskMemFree(Some(p.0 as _));
            out.push(PathBuf::from(s?));
        }
        Ok(out)
    }
}
