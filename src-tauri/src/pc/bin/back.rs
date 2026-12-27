//! Out of the bin of Windows, back to where a thing was. The shell moves it, as Explorer does, so Windows knows of it at once.
//! Afterwards it is looked for in its folder. What is already there is never touched: a taken name becomes `a (2).png`.

use super::read::Row;
use crate::library::{free_name, move_file};
use crate::pc::storage::places::{line, Disk, Folder};
use std::fs;
use std::path::Path;

/// In a day of `_trash` that came back: the day it did. `recycle.rs` counts its 7 days from there, or it would leave again at once.
pub const MARK: &str = ".back";

const STAYS: &str = "Windows did not put it back. It is still in the bin.";

/// Moves it with the shell. Windows asks nothing and shows nothing, and a name that was taken a moment ago is not written over.
fn by_shell(from: &str, dir: &str, name: &str) -> windows::core::Result<()> {
    use windows::core::HSTRING;
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, IBindCtx, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::*;
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let done = (|| {
            let work: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
            work.SetOperationFlags(FOF_NO_UI | FOF_RENAMEONCOLLISION | FOFX_EARLYFAILURE)?;
            let it: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(from), None::<&IBindCtx>)?;
            let to: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(dir), None::<&IBindCtx>)?;
            work.MoveItem(&it, &to, &HSTRING::from(name), None)?;
            work.PerformOperations()
        })();
        if com { CoUninitialize(); }
        done
    }
}

/// The name of the thing with this number in `dir`. Without a number, such as on another disk, the name that was asked for.
fn named(dir: &str, id: u64, name: &str) -> Option<String> {
    let (mut by_id, mut by_name) = (None, None);
    let _ = Folder::open(dir, false).and_then(|f| f.list(&mut Vec::new(), |x| {
        if id != 0 && x.id == id { by_id = Some(x.name); } else if x.name.eq_ignore_ascii_case(name) { by_name = Some(x.name); }
    }));
    by_id.or(by_name)
}

/// Puts one thing back at `want`, its path on `disk`. `free`: another name will do when that one is taken. Gives where it went.
pub fn put(disk: &Disk, row: &Row, want: &str, free: bool) -> Result<String, String> {
    let thing = line(&row.real).ok_or("It is not in the bin any more.")?;
    let real = disk.on(want);
    let (dir, name) = real.rsplit_once('\\').ok_or(STAYS)?;
    let dir = if dir.ends_with(':') { format!("{dir}\\") } else { dir.to_string() };
    fs::create_dir_all(&dir).map_err(|_| "Its folder is gone, and Windows did not let Life OS make it again. It is still in the bin.")?;
    let name = if line(&real).is_none() { name.to_string() } else if free { free_name(Path::new(&dir), name).file_name().ok_or(STAYS)?.to_string_lossy().into_owned() } else { return Err("Something with its name is there already, so it stays in the bin.".into()) };
    let dest = format!("{}\\{name}", dir.trim_end_matches('\\'));
    let shell = crate::recycle::apart(|| by_shell(&row.real, &dir, &name));
    // Still there: the shell said no, as it does for a very long path. Windows moves it for us then, and never onto another file.
    if line(&row.real).is_some() {
        move_file(Path::new(&row.real), Path::new(&dest)).map_err(|e| match e.raw_os_error() {
            Some(32 | 33) => "A program is using it, so it is still in the bin.".to_string(),
            Some(5) => "Windows does not let Life OS write in that folder. It is still in the bin.".into(),
            Some(112) => "The disk is full. It is still in the bin.".into(),
            _ => STAYS.into(),
        })?;
    }
    let went = named(&dir, row.id.max(thing.id), &name);
    if line(&row.real).is_some() { return Err(STAYS.into()); }
    let Some(went) = went else { return Err(if shell.is_ok() { "Windows took it out of the bin, but Life OS does not see it in its folder.".into() } else { STAYS.to_string() }) };
    // Its note says nothing any more. The shell takes it away itself, a plain move leaves it.
    let _ = fs::remove_file(&row.note);
    Ok(disk.back(&format!("{}\\{went}", dir.trim_end_matches('\\'))))
}

#[cfg(test)]
mod tests {
    use super::super::read::tests::{disk, note, put as fill, DAY};
    use super::super::read::{read, Known};
    use super::*;

    fn rows(t: &Disk) -> Vec<Row> { let mut v = read(t, "me", &mut Known::new()).unwrap().0; v.sort_by(|a, b| a.key.cmp(&b.key)); v }

    #[test]
    fn a_thing_goes_back_and_never_over_another() {
        let (d, t, bin) = disk("back");
        fill(&bin, "AAAAAA.png", r"T:\Users\test\Gone folder\deep\a.png", b"old", DAY);
        fill(&bin, "BBBBBB.png", r"T:\Users\test\Gone folder\deep\a.png", b"older", DAY);
        fill(&bin, "CCCCCC", r"T:\noend", b"c", DAY);
        fs::create_dir_all(bin.join("$RDDDDDD/in")).unwrap();
        fs::write(bin.join("$RDDDDDD/in/x.txt"), "x").unwrap();
        fs::write(bin.join("$IDDDDDD"), note(2, r"T:\Trip.old", 1, DAY)).unwrap();
        fs::create_dir_all(d.join("Trip.old")).unwrap();
        let v = rows(&t);
        assert_eq!(put(&t, &v[0], &v[0].info.was, true).unwrap(), r"T:\Users\test\Gone folder\deep\a.png");
        let deep = d.join(r"Users\test\Gone folder\deep");
        assert_eq!(fs::read(deep.join("a.png")).unwrap(), b"old");
        // The place is taken now.
        assert_eq!(put(&t, &v[1], &v[1].info.was, true).unwrap(), r"T:\Users\test\Gone folder\deep\a (2).png");
        assert_eq!((fs::read(deep.join("a.png")).unwrap(), fs::read(deep.join("a (2).png")).unwrap()), (b"old".to_vec(), b"older".to_vec()));
        assert_eq!(put(&t, &v[2], &v[2].info.was, true).unwrap(), r"T:\noend");
        let folder = put(&t, &v[3], &v[3].info.was, true).unwrap();
        assert!(folder.starts_with(r"T:\Trip") && folder != r"T:\Trip.old", "{folder}");
        assert_eq!(fs::read(d.join(&folder[3..]).join("in/x.txt")).unwrap(), b"x");
        assert!(fs::read_dir(d.join("Trip.old")).unwrap().next().is_none());
        // Nothing is left of them in the bin, and a second press finds nothing.
        assert_eq!((rows(&t), fs::read_dir(&bin).unwrap().count()), (vec![], 0));
        assert!(put(&t, &v[0], &v[0].info.was, true).unwrap_err().contains("not in the bin"));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn what_cannot_go_back_stays_in_the_bin() {
        let (d, t, bin) = disk("stays");
        fill(&bin, "AAAAAA.png", r"T:\a.png", b"1", DAY);
        fill(&bin, "BBBBBB.png", r"T:\file.txt\b.png", b"2", DAY);
        for f in ["a.png", "file.txt"] { fs::write(d.join(f), "there").unwrap(); }
        let v = rows(&t);
        assert!(put(&t, &v[0], r"T:\a.png", false).unwrap_err().contains("there already"));
        assert!(put(&t, &v[1], &v[1].info.was, true).unwrap_err().contains("still in the bin"), "its folder is a file now");
        assert_eq!((rows(&t).len(), fs::read(d.join("a.png")).unwrap(), fs::read(d.join("file.txt")).unwrap()), (2, b"there".to_vec(), b"there".to_vec()));
        fs::remove_dir_all(d).unwrap();
    }
}
