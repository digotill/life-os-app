//! The Recycle Bin of Windows as it lies on a disk: `X:\$Recycle.Bin\<own user>\`. Each deleted thing is two files there. `$I…` is
//! small and says the name, the size and the day, `$R…` beside it is the thing itself. The list of the folder and the `$I` files are
//! all that is read, so 20,000 things take a second and no program of another maker runs. The shell would ask each of them again.

use crate::pc::storage::places::{Disk, Folder, Found};
use crate::pc::storage::rules::plain;
use std::collections::HashMap;
use std::io::Read;

/// What one `$I` file says.
#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    /// Where the thing was, `C:\…\name`.
    pub was: String,
    pub size: u64,
    /// When it was deleted, in milliseconds since 1970.
    pub at: i64,
}

/// The longest path Windows knows has 32,767 letters.
const LONGEST: usize = 32_768;
/// So long can an `$I` file be, and no longer one is read.
pub const MOST: u64 = 28 + 2 * LONGEST as u64;
/// Version 1, before Windows 10: the name always has room for 260 letters.
const OLD: usize = 260;

/// Reads an `$I` file. Version, size and time are 8 bytes each. Then version 1 has 260 letters, version 2 says how many come.
/// None when a part is missing or odd: such a thing is counted, and never shown with half a name.
pub fn info(b: &[u8]) -> Option<Info> {
    if b.len() as u64 > MOST { return None; }
    let eight = |at: usize| Some(i64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?));
    let (size, time) = (u64::try_from(eight(8)?).ok()?, eight(16)?);
    let (from, letters) = match eight(0)? {
        1 => (24, OLD),
        2 => (28, u32::from_le_bytes(b.get(24..28)?.try_into().ok()?) as usize),
        _ => return None,
    };
    if !(4..=LONGEST).contains(&letters) { return None; }
    let name: Vec<u16> = b.get(from..from + letters * 2)?.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let end = name.iter().position(|c| *c == 0)?; // Windows always ends it with a 0
    let was = plain(&String::from_utf16(&name[..end]).ok()?)?;
    if was.len() < 4 { return None; } // the disk itself
    // From 1601, in steps of 100 nanoseconds. A day before 1980 or after 2200 is no day.
    let at = time / 10_000 - 11_644_473_600_000;
    (315_532_800_000..7_258_118_400_000).contains(&at).then_some(Info { was, size, at })
}

/// One thing in the bin.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// `C-ABC123.png`: the disk, and what stands behind `$I`. The page knows a thing by this and by nothing else.
    pub key: String,
    pub info: Info,
    pub disk: String,
    /// The `$R` file and the `$I` file, as Windows knows them.
    pub real: String,
    pub note: String,
    pub folder: bool,
    /// It only stands for another place, so nothing behind it is looked at.
    pub link: bool,
    /// The number of the thing on its disk, which it keeps when it moves.
    pub id: u64,
}

/// What was read before, by the key: the number of the `$I` file, and what it said.
pub type Known = HashMap<String, (u64, Option<Info>)>;

/// The bin of `user` on this disk, and how many things in it cannot be read. A disk without a bin is empty.
pub fn read(disk: &Disk, user: &str, known: &mut Known) -> Result<(Vec<Row>, usize), String> {
    let dir = disk.on(&format!(r"{}\$Recycle.Bin\{user}", disk.id));
    let (mut notes, mut things): (Vec<Found>, HashMap<String, Found>) = Default::default();
    let mut buf = Vec::new();
    match Folder::open(&dir, true) {
        Err(2 | 3) => { known.clear(); return Ok((vec![], 0)); } // not there
        Err(e) => return Err(format!("Windows does not let Life OS read the bin of {} (error {e}).", disk.id)),
        Ok(f) => f.list(&mut buf, |x| {
            if let Some(r) = x.name.strip_prefix("$R") { things.insert(r.to_string(), x); } else if x.name.starts_with("$I") && !x.folder() && !x.link() { notes.push(x); }
        }).map_err(|e| format!("Windows did not say all of the bin of {} (error {e}).", disk.id))?,
    }
    // A note without its thing is what is left of one that is gone. Explorer does not show it either.
    notes.retain(|n| things.contains_key(&n.name[2..]));
    let letter = disk.id.trim_end_matches(':');
    let key = |n: &Found| format!("{letter}-{}", &n.name[2..]);
    let new: Vec<&Found> = notes.iter().filter(|n| known.get(&key(n)).is_none_or(|k| k.0 != n.id || n.id == 0)).collect();
    let one = |n: &Found| {
        if n.end > MOST { return None; }
        let mut b = vec![];
        std::fs::File::open(format!(r"{dir}\{}", n.name)).ok()?.take(MOST + 1).read_to_end(&mut b).ok()?;
        info(&b)
    };
    // Eight at once: with 20,000 notes that is one second and not six.
    let part = new.len().div_ceil(8).max(64);
    let read: Vec<(String, (u64, Option<Info>))> = std::thread::scope(|s| {
        let all: Vec<_> = new.chunks(part).map(|c| s.spawn(move || c.iter().map(|n| (key(n), (n.id, one(n)))).collect::<Vec<_>>())).collect();
        all.into_iter().flat_map(|t| t.join().unwrap_or_default()).collect()
    });
    known.extend(read);
    let there: std::collections::HashSet<String> = notes.iter().map(key).collect();
    known.retain(|k, _| there.contains(k));
    let mut odd = 0;
    let rows = notes.iter().filter_map(|n| {
        let key = key(n);
        let Some(info) = known.get(&key).and_then(|k| k.1.clone()) else { odd += 1; return None };
        let thing = &things[&n.name[2..]];
        Some(Row { real: format!(r"{dir}\{}", thing.name), note: format!(r"{dir}\{}", n.name), folder: thing.folder(), link: thing.link(), id: thing.id, disk: disk.id.clone(), info, key })
    }).collect();
    Ok((rows, odd))
}

/// The user's own number, as the folder in the bin has it: `S-1-5-21-…`. The bins of others on this PC are never opened.
pub fn user(id: &[u8]) -> Option<String> {
    let (count, first) = (*id.get(1)? as usize, id.get(2..8)?);
    if id[0] != 1 || id.len() != 8 + count * 4 { return None; }
    let head = first.iter().fold(0u64, |n, b| n << 8 | *b as u64);
    Some(id[8..].chunks_exact(4).fold(format!("S-1-{head}"), |s, c| format!("{s}-{}", u32::from_le_bytes([c[0], c[1], c[2], c[3]]))))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// 2026-12-20 10:00 UTC.
    pub const DAY: i64 = 1_797_760_800_000;
    fn time(at: i64) -> i64 { (at + 11_644_473_600_000) * 10_000 }

    pub fn note(version: i64, was: &str, size: i64, at: i64) -> Vec<u8> {
        let mut name: Vec<u16> = was.encode_utf16().chain([0]).collect();
        let mut b = [version, size, time(at)].map(i64::to_le_bytes).concat();
        if version == 1 { name.resize(OLD, 0); } else { b.extend((name.len() as u32).to_le_bytes()); }
        b.extend(name.iter().flat_map(|c| c.to_le_bytes()));
        b
    }

    /// A made-up disk with an empty bin.
    pub fn disk(name: &str) -> (PathBuf, Disk, PathBuf) {
        let d = std::env::temp_dir().join(format!("life-os-wbin-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let bin = d.join(r"$Recycle.Bin\me");
        fs::create_dir_all(&bin).unwrap();
        let t = Disk::test(&d.to_string_lossy());
        (d, t, bin)
    }
    /// Puts a file into the made-up bin.
    pub fn put(bin: &Path, name: &str, was: &str, bytes: &[u8], at: i64) {
        fs::write(bin.join(format!("$R{name}")), bytes).unwrap();
        fs::write(bin.join(format!("$I{name}")), note(2, was, bytes.len() as i64, at)).unwrap();
    }

    #[test]
    fn both_kinds_of_note_are_read() {
        for v in [1, 2] {
            let b = note(v, r"C:\Users\test\Downloads\Été 夏 🌊.png", 5_000_000_000, DAY);
            assert_eq!(info(&b), Some(Info { was: r"C:\Users\test\Downloads\Été 夏 🌊.png".into(), size: 5_000_000_000, at: DAY }), "{v}");
        }
        assert_eq!(note(1, r"C:\a.txt", 1, DAY).len(), 544);
        let long = format!(r"C:\{}\a.txt", vec!["folder"; 4000].join(r"\"));
        assert_eq!(info(&note(2, &long, 1, DAY)).unwrap().was, long);
        assert_eq!(info(&note(2, r"\\?\C:\a.txt", 1, DAY)).unwrap().was, r"C:\a.txt");
    }

    #[test]
    fn a_broken_note_is_no_thing() {
        let good = note(2, r"C:\Users\test\a.png", 10, DAY);
        for n in 0..good.len() { assert_eq!(info(&good[..n]), None, "cut at {n}"); }
        let with = |at: usize, new: &[u8]| { let mut b = good.clone(); b[at..at + new.len()].copy_from_slice(new); b };
        for (why, b) in [
            ("version 3", with(0, &3i64.to_le_bytes())), ("version 0", with(0, &0i64.to_le_bytes())), ("size below 0", with(8, &(-1i64).to_le_bytes())),
            ("no day", with(16, &0i64.to_le_bytes())), ("a day far away", with(16, &i64::MAX.to_le_bytes())), ("a day below 0", with(16, &i64::MIN.to_le_bytes())),
            ("more letters than there are", with(24, &5000u32.to_le_bytes())), ("four billion letters", with(24, &u32::MAX.to_le_bytes())), ("no letters", with(24, &0u32.to_le_bytes())),
            ("no end", with(24, &19u32.to_le_bytes())), ("half a letter", with(34, &0xD800u16.to_le_bytes())),
        ] { assert_eq!(info(&b), None, "{why}"); }
        for odd in [r"\\server\share\a.png", r"a.png", r"C:\a\..\b.png", "C:\\a\nb.png", r"C:\a.png:stream", r"C:\", "C:", r"C:\a|b.png", "", r"C:\a \b"] { assert_eq!(info(&note(2, odd, 1, DAY)), None, "{odd}"); }
        assert_eq!(info(&vec![2; MOST as usize + 1]), None);
        assert_eq!(info(&[]), None);
    }

    #[test]
    fn a_bin_is_read_and_the_odd_ones_are_counted() {
        let (d, t, bin) = disk("read");
        put(&bin, "AAAAAA.png", r"T:\Users\test\a.png", b"123", DAY);
        fs::create_dir_all(bin.join("$RBBBBBB/in")).unwrap();
        fs::write(bin.join("$IBBBBBB"), note(1, r"T:\Users\test\Trip", 40, DAY + 5)).unwrap();
        fs::write(bin.join("$ICCCCCC.txt"), note(2, r"T:\gone.txt", 1, DAY)).unwrap(); // its thing is gone
        fs::write(bin.join("$RDDDDDD.txt"), "no note").unwrap();
        fs::write(bin.join("$REEEEEE.txt"), "x").unwrap();
        fs::write(bin.join("$IEEEEEE.txt"), "half").unwrap();
        fs::write(bin.join("$RFFFFFF.txt"), "x").unwrap();
        fs::write(bin.join("$IFFFFFF.txt"), vec![2; MOST as usize + 9]).unwrap();
        fs::write(bin.join("desktop.ini"), "x").unwrap();
        // Somebody else on this PC.
        fs::create_dir_all(d.join(r"$Recycle.Bin\other")).unwrap();
        put(&d.join(r"$Recycle.Bin\other"), "GGGGGG.png", r"T:\Users\other\secret.png", b"1", DAY);
        let mut known = Known::new();
        let (mut rows, odd) = read(&t, "me", &mut known).unwrap();
        rows.sort_by(|a, b| a.key.cmp(&b.key));
        assert_eq!(odd, 2);
        assert_eq!(rows.iter().map(|r| (r.key.as_str(), r.folder, r.info.size)).collect::<Vec<_>>(), [("T-AAAAAA.png", false, 3), ("T-BBBBBB", true, 40)]);
        assert!(rows[0].real.ends_with(r"$RAAAAAA.png") && rows[0].note.ends_with(r"$IAAAAAA.png") && !rows[0].link);
        // The second time only what is new is opened, and what is gone is forgotten.
        assert_eq!(known.len(), 4);
        fs::remove_file(bin.join("$RAAAAAA.png")).unwrap();
        put(&bin, "HHHHHH.txt", r"T:\b.txt", b"12", DAY);
        let (rows, odd) = read(&t, "me", &mut known).unwrap();
        assert_eq!((rows.len(), odd, known.contains_key("T-AAAAAA.png")), (2, 2, false));
        assert_eq!(read(&t, "nobody", &mut known).unwrap(), (vec![], 0));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn many_things_are_all_read() {
        let (d, t, bin) = disk("many");
        for n in 0..3000 { put(&bin, &format!("{n:06}.png"), &format!(r"T:\Users\test\Pictures\{n}.png"), b"1", DAY + n); }
        let mut known = Known::new();
        let start = std::time::Instant::now();
        let (rows, odd) = read(&t, "me", &mut known).unwrap();
        println!("3000 things: {} ms", start.elapsed().as_millis());
        assert_eq!((rows.len(), odd), (3000, 0));
        assert!(rows.iter().all(|r| r.info.was.ends_with(&format!(r"\{}.png", (r.info.at - DAY)))));
        let start = std::time::Instant::now();
        assert_eq!(read(&t, "me", &mut known).unwrap().0, rows);
        println!("again: {} ms", start.elapsed().as_millis());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_user_has_one_folder() {
        let id = [&[1, 5, 0, 0, 0, 0, 0, 5][..], &21u32.to_le_bytes(), &1_004_336_348u32.to_le_bytes(), &1_177_238_915u32.to_le_bytes(), &682_003_330u32.to_le_bytes(), &1001u32.to_le_bytes()].concat();
        assert_eq!(user(&id).as_deref(), Some("S-1-5-21-1004336348-1177238915-682003330-1001"));
        for bad in [&id[..27], &[][..], &[1], &[2, 0, 0, 0, 0, 0, 0, 5]] { assert_eq!(user(bad), None); }
    }
}
