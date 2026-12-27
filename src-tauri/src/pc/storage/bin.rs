//! To the Recycle Bin of Windows, and never past it. Before: where the thing truly is, how large, and whether the bin of its disk
//! takes it. Then `recycle::to_windows_bin`, which can only recycle: what does not fit stays where it is. After: is it in the bin?

use super::places::{line, wide, Disk, Folder};
use super::rules::{kept, low, may_bin, plain, within, Installed, Known, BACKUPS};
use crate::apps::win::{Hive, Key};
use serde::{Deserialize, Serialize};

/// More than this is not gone through for one question.
const MOST: u32 = 300_000;

/// What the question on the page says. It comes back with the yes, so the yes is for this and nothing else.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ask {
    pub name: String,
    pub folder: bool,
    pub size: u64,
    pub files: u32,
    /// OneDrive or Dropbox takes it away on the other computers too.
    pub cloud: bool,
    /// The bin is so full that Windows lets the oldest things in it go to make room.
    pub crowded: bool,
}

impl Ask {
    /// Is a yes to this one also a yes to what is there `now`? Not when it is another thing, holds more, or needs a warning that was not
    /// there. A folder may hold less than before, a file with another size is another file.
    fn covers(&self, now: &Ask) -> bool {
        let size = if now.folder { now.size <= self.size && now.files <= self.files } else { now.size == self.size };
        size && self.folder == now.folder && self.name == now.name && (self.cloud || !now.cloud) && (self.crowded || !now.crowded)
    }
}

/// The path as Windows says it is, after every link and with long names, and its line in the folder.
fn truth(disk: &Disk, path: &str) -> Option<(String, super::places::Found)> {
    let real = disk.on(path);
    let (dir, _) = real.rsplit_once('\\')?;
    let there = line(&real)?;
    let dir = Folder::open(&if dir.ends_with(':') { format!("{dir}\\") } else { dir.into() }, false).ok()?.real()?;
    Some((disk.back(&format!("{}\\{}", dir.trim_end_matches('\\'), there.name)), there))
}

/// Looks at one file or folder as it is now. The error says why it stays.
pub fn check(disk: &Disk, path: &str, known: &Known, apps: &[Installed]) -> Result<Ask, String> {
    let path = plain(path).ok_or("Life OS cannot tell where that really is, so it leaves it alone.")?;
    // First by its name alone, so nothing of Windows is even looked into.
    may_bin(&path, &path, false, known, apps)?;
    let (real, it) = truth(disk, &path).ok_or("It is not there any more.")?;
    if it.link() { return Err("It is only a link to another place.".into()); }
    if it.away() { return Err("It is only in the cloud, so it would not go to the bin of this PC.".into()); }
    let mut a = Ask { name: it.name.clone(), folder: it.folder(), size: it.size(), files: 1, ..Default::default() };
    let mut git = around(&disk.on(&path));
    if it.folder() {
        (a.size, a.files) = (0, 0);
        let (mut left, mut buf) = (vec![disk.on(&path)], Vec::new());
        let (mut away, mut holds) = (false, false);
        while let Some(dir) = left.pop() {
            Folder::open(&dir, true).and_then(|f| f.list(&mut buf, |x| {
                git |= x.name.eq_ignore_ascii_case(".git");
                if x.link() { return; }
                holds |= x.folder() && kept(&x.name);
                away |= x.away();
                if x.folder() { left.push(format!("{dir}\\{}", x.name)); } else { a.size += x.size(); a.files += 1; }
            })).map_err(|_| "Life OS may not see all that is in it, so it leaves it alone.")?;
            if a.files > MOST || left.len() > MOST as usize { return Err("There is too much in it to go through. Open it, and move its parts.".into()); }
            if holds { return Err(BACKUPS.into()); }
            if away { return Err("Some of it is only in the cloud, so it would not all go to the bin of this PC.".into()); }
        }
    }
    may_bin(&path, &real, git, known, apps)?;
    a.cloud = std::iter::once(&known.onedrive).filter(|d| crate::homedir::synced(std::path::Path::new(d))).chain(&known.dropbox).any(|d| within(&low(&path), &low(d)));
    a.crowded = takes(&disk.on(&disk.id.clone()), a.size)?;
    Ok(a)
}

fn around(path: &str) -> bool {
    let mut dir = path;
    while let Some((up, _)) = dir.rsplit_once('\\') {
        if line(&format!("{up}\\.git")).is_some() { return true; }
        dir = up;
    }
    false
}

/// What the settings of the bin say, in one place for the test. `size` and `used` in bytes, `most` as Windows keeps it, in MB.
pub fn fits(fixed: bool, off: bool, most: Option<u32>, total: u64, used: u64, size: u64) -> Result<bool, &'static str> {
    if !fixed { return Err("This disk has no Recycle Bin."); }
    if off { return Err("The Recycle Bin is switched off for this disk, so it would be gone for good."); }
    // Without a setting Windows takes a tenth of the first 40 GB and a twentieth of the rest.
    let most = most.map(|m| (m as u64) << 20).unwrap_or_else(|| total.min(40 << 30) / 10 + total.saturating_sub(40 << 30) / 20);
    if size >= most { return Err("It is too large for the Recycle Bin, so it would be gone for good."); }
    Ok(used + size > most)
}

/// Does the bin of this disk take so many bytes? True: only when its oldest things make room.
fn takes(root: &str, size: u64) -> Result<bool, &'static str> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetVolumeNameForVolumeMountPointW};
    let letter = format!("{}\\", &root[..2]);
    let mut name = [0u16; 64];
    let id = if unsafe { GetVolumeNameForVolumeMountPointW(wide(&letter).as_ptr(), name.as_mut_ptr(), 64) } != 0 { super::places::text(&name) } else { String::new() };
    let id = id.find('{').and_then(|a| id.find('}').map(|b| id[a..=b].to_string())).unwrap_or_default();
    let set = |path: &str, value: &str, hives: &[Hive]| hives.iter().filter_map(|h| Key::open(*h, path)).any(|k| k.number(value) == Some(1));
    let mine = format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\{id}");
    let policy = r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer";
    let off = set(policy, "NoRecycleFiles", &[Hive::User, Hive::Machine64]) || !id.is_empty() && set(&mine, "NukeOnDelete", &[Hive::User]);
    let most = Key::open(Hive::User, &mine).filter(|_| !id.is_empty()).and_then(|k| k.number("MaxCapacity"));
    let (total, _) = super::places::space(&letter).ok_or("Life OS cannot see this disk.")?;
    fits(unsafe { GetDriveTypeW(wide(&letter).as_ptr()) } == 3, off, most, total, count(&letter).map_or(0, |c| c.0), size)
}

/// Bytes and things in the bin of a disk.
fn count(letter: &str) -> Option<(u64, u64)> {
    use windows_sys::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};
    let mut i = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, i64Size: 0, i64NumItems: 0 };
    (unsafe { SHQueryRecycleBinW(wide(letter).as_ptr(), &mut i) } >= 0).then_some((i.i64Size.max(0) as u64, i.i64NumItems.max(0) as u64))
}

/// Moves it. Everything is checked again first, also that it is still what the yes was for. Ok(false): it went, but it is not to be
/// seen in the bin.
pub fn send(disk: &Disk, path: &str, asked: &Ask, known: &Known, apps: &[Installed]) -> Result<bool, String> {
    if !asked.covers(&check(disk, path, known, apps)?) { return Err("It changed since the question, so it stays where it is. Ask again.".into()); }
    let real = disk.on(&plain(path).unwrap_or_default());
    let (letter, p) = (format!("{}\\", &real[..2]), std::path::Path::new(&real));
    let before = count(&letter);
    crate::recycle::to_windows_bin(p)?;
    if line(&real).is_some() { return Err("Windows left it where it is. A program may be using it.".into()); }
    let more = matches!((before, count(&letter)), (Some(b), Some(a)) if a.1 > b.1);
    Ok(more || listed(p))
}

fn listed(p: &std::path::Path) -> bool {
    crate::recycle::apart(trash::os_limited::list).is_ok_and(|v| v.iter().any(|t| t.original_path().to_string_lossy().eq_ignore_ascii_case(&p.to_string_lossy())))
}

#[cfg(test)]
mod tests {
    use super::super::look::tests::{disk, put};
    use super::super::places::made_up;
    use super::*;

    #[test]
    fn the_bin_takes_only_what_it_can_give_back() {
        let gb = |n: u64| n << 30;
        assert_eq!(fits(true, false, Some(10 << 10), gb(500), gb(1), gb(2)), Ok(false));
        assert_eq!(fits(true, false, Some(10 << 10), gb(500), gb(9), gb(2)), Ok(true)); // the oldest go
        assert!(fits(true, false, Some(10 << 10), gb(500), 0, gb(10)).unwrap_err().contains("too large"));
        assert!(fits(true, true, Some(10 << 10), gb(500), 0, 1).unwrap_err().contains("switched off"));
        assert!(fits(false, false, None, gb(500), 0, 1).unwrap_err().contains("no Recycle Bin"));
        assert_eq!((fits(true, false, None, gb(500), 0, gb(26)), fits(true, false, None, gb(500), 0, gb(28)).is_err()), (Ok(false), true));
    }

    #[test]
    fn a_question_knows_what_is_there_now() {
        let (d, t) = disk("ask");
        let k = made_up("T:");
        for (f, kb) in [(r"Users\test\Downloads\Bag\deep\_Trash\a.txt", 4), (r"Users\test\Downloads\Old\a.zip", 200), (r"Users\test\Downloads\Old\b\c.txt", 40), (r"Users\test\OneDrive\Trips\plan.txt", 8), (r"Users\test\Dropbox\Games\plan.txt", 8), (r"Users\test\Dropbox old\plan.txt", 8), (r"Users\test\Documents\app\.git\config", 4), (r"Users\test\Documents\app\src\main.rs", 4), (r"Windows\x.dll", 4)] { put(&d, f, kb); }
        let ask = |p: &str| check(&t, p, &k, &[]);
        let old = ask(r"T:\Users\test\Downloads\Old").unwrap();
        assert_eq!((old.name.as_str(), old.folder, old.size, old.files, old.cloud), ("Old", true, 240 << 10, 2, false));
        let plan = ask(r"t:\users\TEST\onedrive\trips\PLAN.txt");
        assert!(plan.as_ref().is_ok_and(|a| a.cloud && !a.folder && a.name.eq_ignore_ascii_case("plan.txt")), "{plan:?}");
        assert!(ask(r"T:\Users\test\dropbox\Games\plan.txt").unwrap().cloud && !ask(r"T:\Users\test\Dropbox old\plan.txt").unwrap().cloud);
        assert!(ask(r"T:\Users\test\Downloads\none.zip").unwrap_err().contains("not there"));
        assert_eq!(ask(r"T:\Users\test\Downloads\Bag").unwrap_err(), BACKUPS); // the trash in it would go too
        for p in [r"T:\Users\test\Documents\app", r"T:\Users\test\Documents\app\src\main.rs"] { assert!(ask(p).unwrap_err().contains(".git"), "{p}"); }
        for p in [r"T:\Windows\x.dll", r"T:\Users\test\Downloads", "T:", r"T:\Users\test\Downloads\..\..\..\Windows\x.dll"] { assert!(ask(p).is_err(), "{p}"); }
        // Through a link the same file is somewhere else, and the link itself is not the folder.
        if std::os::windows::fs::symlink_dir(d.join(r"Users\test\Downloads\Old"), d.join(r"Users\test\Documents\Link")).is_ok() && line(&t.on(r"T:\Users\test\Documents\Link")).is_some_and(|l| l.link()) {
            assert!(ask(r"T:\Users\test\Documents\Link\a.zip").is_err() && ask(r"T:\Users\test\Documents\Link").is_err());
        }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn it_goes_to_the_bin_or_it_stays() {
        let (d, t) = disk("send");
        put(&d, r"Users\test\Downloads\a.bin", 8);
        let (file, path, k) = (d.join(r"Users\test\Downloads\a.bin"), r"T:\Users\test\Downloads\a.bin", made_up("T:"));
        // A disk without a bin has no question either.
        if let Ok(a) = check(&t, path, &k, &[]) {
            assert_eq!(a.size, 8 << 10);
            put(&d, r"Users\test\Downloads\a.bin", 16);
            assert!(send(&t, path, &a, &k, &[]).unwrap_err().contains("changed since") && file.exists());
            put(&d, r"Users\test\Downloads\a.bin", 8);
            match send(&t, path, &a, &k, &[]) {
                Ok(seen) => assert!(seen && !file.exists()),
                Err(e) => assert!(file.exists(), "gone, and {e}"),
            }
        }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_yes_is_only_for_what_was_asked() {
        let file = Ask { name: "a.zip".into(), size: 100, files: 1, ..Default::default() };
        let folder = Ask { folder: true, files: 5, ..file.clone() };
        assert!(file.covers(&file) && folder.covers(&folder) && folder.covers(&Ask { size: 90, files: 4, ..folder.clone() }));
        // Another file, more in it, or another kind of thing.
        for size in [99, 101] { assert!(!file.covers(&Ask { size, ..file.clone() }), "{size}"); }
        assert!(!folder.covers(&Ask { size: 101, ..folder.clone() }) && !folder.covers(&Ask { files: 6, ..folder.clone() }));
        assert!(!file.covers(&Ask { folder: true, ..file.clone() }) && !folder.covers(&Ask { folder: false, ..folder.clone() }) && !file.covers(&Ask { name: "b.zip".into(), ..file.clone() }));
        // A warning that the question did not have. One that is no longer true is no harm.
        for one in [&file, &folder] {
            let (full, cloud) = (Ask { crowded: true, ..one.clone() }, Ask { cloud: true, ..one.clone() });
            assert!(!one.covers(&full) && full.covers(one) && full.covers(&full) && !one.covers(&cloud) && cloud.covers(one));
        }
    }
}
