//! Where the room on a disk goes. A look reads the list of each folder and opens no file, so nothing comes down from the cloud
//! (`look.rs`). The last look of each disk is kept in `%LOCALAPPDATA%\LifeOSDesktop\storage\C.json` and shows at once. It looks on a press,
//! and by itself only while the page is seen, the last look is older than 7 days and the laptop is on the charger.
//!
//! An own file or folder can go to the Recycle Bin of Windows. `rules::may_bin` decides which, on the page and again when the call
//! comes, with the true path of the moment (`bin.rs`). Nothing is ever cleaned up by itself.
//! A phone may see the last look. It may not start one, stop one, or move anything (link/table.rs).

mod bin;
mod look;
pub(crate) mod places;
pub(super) mod rules;

use look::{File, Look, Sums, Tree};
use places::Disk;
use rules::{may_bin, Block, Installed, Known, Map, BLOCKS};
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

type R<T> = Result<T, String>;

const WEEK: u64 = 7 * 24 * 3600 * 1000;
/// Nobody asked for so long: the picture leaves the memory. It is still in its file.
const LEFT: Duration = Duration::from_secs(120);
/// Nobody saw the page for so long: a look that began by itself stops.
const UNSEEN: Duration = Duration::from_secs(10);
/// So many blocks have a place of their own. The smaller ones are one block together.
const PARTS: usize = 24;

struct Kept { tree: Tree, sums: Sums }
struct Busy { look: Arc<Look>, /** the last picture stays until this one is done */ quiet: bool }

#[derive(Default)]
struct Store { kept: HashMap<String, Option<Arc<Kept>>>, busy: HashMap<String, Busy>, error: HashMap<String, String>, last: Option<Instant>, minded: bool }
static STORE: Mutex<Option<Store>> = Mutex::new(None);

/// The store, and the one who forgets it later.
fn store() -> MutexGuard<'static, Option<Store>> {
    let mut s = STORE.lock().unwrap_or_else(|e| e.into_inner());
    let one = s.get_or_insert_default();
    one.last = Some(Instant::now());
    if !one.minded {
        one.minded = true;
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_secs(5));
            let (off, battery) = (off(), crate::apps::win::on_battery());
            let mut s = STORE.lock().unwrap_or_else(|e| e.into_inner());
            let Some(one) = s.as_mut() else { return };
            // While a look goes on, a page that is seen asks more than once a second.
            let unseen = one.last.map_or(LEFT, |l| l.elapsed());
            for b in one.busy.values().filter(|b| !goes_on(b.quiet, off, unseen, battery)) { b.look.stop.store(true, Relaxed); }
            if one.busy.is_empty() && one.last.is_none_or(|l| l.elapsed() > LEFT) { *s = None; return; }
        });
    }
    s
}
fn with<T>(f: impl FnOnce(&mut Store) -> T) -> T { f(store().get_or_insert_default()) }

fn off() -> bool { crate::settings::read().get("hidden_pages").and_then(|v| v.as_array()).is_some_and(|a| a.iter().any(|p| p == "/pc/storage")) }
fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) }

// ---- This computer, or the made-up one of a test build ----

/// In a test build the only disk is a folder that the test filled.
fn test_disk() -> Option<Disk> {
    crate::apps::pretend().then(|| Disk::test(&format!(r"{}\LifeOSDesktop\apps-test\disk", places::long(&std::env::var("LOCALAPPDATA").unwrap_or_default()))))
}
pub(super) fn disks() -> Vec<Disk> { test_disk().map(|d| vec![d]).unwrap_or_else(|| crate::apps::win::drives().iter().map(|d| Disk::real(&d[..2])).collect()) }
fn disk(id: &str) -> R<Disk> { disks().into_iter().find(|d| d.id.eq_ignore_ascii_case(id)).ok_or("This disk is not there any more.".into()) }
/// The disk a path is on.
fn disk_of(path: &str) -> R<Disk> { rules::plain(path).ok_or("Life OS cannot tell where that really is.".to_string()).and_then(|p| disk(&p[..2])) }
fn known() -> Known { if test_disk().is_some() { places::made_up("T:") } else { places::known() } }
fn apps() -> Vec<Installed> { if test_disk().is_some() { vec![] } else { places::apps() } }
fn space(d: &Disk) -> Option<(u64, u64)> { if d.id == "T:" && test_disk().is_some() { Some((1 << 30, 1 << 29)) } else { places::space(&d.on(&d.id)) } }

fn file(disk: &str) -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\storage").join(format!("{}.json", disk.trim_end_matches(':')))
}
fn load(disk: &str) -> Option<Arc<Kept>> {
    let tree: Tree = serde_json::from_str(&std::fs::read_to_string(file(disk)).ok()?).ok()?;
    // A file that something changed must not break a page.
    let sound = tree.nodes.len() > BLOCKS.len() && tree.nodes.iter().enumerate().skip(1).all(|(i, n)| (n.up as usize) < i) && tree.disk == disk;
    sound.then(|| Arc::new(Kept { sums: tree.sums(), tree }))
}
fn kept(s: &mut Store, disk: &str) -> Option<Arc<Kept>> { s.kept.entry(disk.into()).or_insert_with(|| load(disk)).clone() }

// ---- What the page asks ----

#[derive(Serialize)]
pub struct DiskNow { id: String, name: String, total: u64, free: u64 }
#[derive(Serialize)]
pub struct Share { block: Block, size: u64 }
#[derive(Serialize)]
pub struct Looking { bytes: u64, files: u64, quiet: bool }

#[derive(Serialize)]
pub struct State {
    disks: Vec<DiskNow>,
    disk: String,
    /// When the picture was made. 0: there is none, or only a part of one.
    at: u64,
    part: bool,
    looking: Option<Looking>,
    blocks: Vec<Share>,
    /// Bytes on the disk that the look could not see, and how many folders were shut.
    unseen: u64,
    shut: u64,
    charger: bool,
    error: Option<String>,
}

#[derive(Serialize)]
pub struct Item {
    /// The way to it for `storage_open`; a file has none.
    chain: Option<String>,
    key: String,
    name: String,
    size: u64,
    files: u32,
    block: Block,
    path: Option<String>,
    app: Option<String>,
    /// OneDrive has it on the other computers too.
    cloud: bool,
    /// Only its size shows.
    closed: bool,
    /// Why it cannot go to the bin. None: it may, as far as the picture knows.
    why: Option<&'static str>,
}

#[derive(Serialize)]
pub struct Crumb { chain: String, name: String, block: Option<Block> }

#[derive(Serialize)]
pub struct Open {
    way: Vec<Crumb>,
    path: Option<String>,
    size: u64,
    files: u32,
    parts: Vec<Item>,
    /// What is too small for a block of its own: bytes, and how many things.
    small: (u64, u32),
}

/// The picture of one folder.
fn open(t: &Tree, sums: &Sums, chain: &str, known: &Known, apps: &[Installed]) -> Open {
    // A block with one folder in it opens into that folder: "Downloads" holds only Downloads.
    let mut only = vec![0u32; BLOCKS.len() + 1];
    let mut kids = vec![0u32; BLOCKS.len() + 1];
    for (i, (n, sum)) in t.nodes.iter().zip(sums).enumerate().skip(1) { let up = n.up as usize; if up > 0 && up <= BLOCKS.len() && sum.0 > 0 { kids[up] += 1; only[up] = i as u32; } }
    for i in 1..=BLOCKS.len() { let n = &t.nodes[i]; if kids[i] != 1 || !n.files.is_empty() || n.rest.1 > 0 || t.nodes[only[i] as usize].closed { only[i] = 0; } }
    let down = |i: u32| only.get(i as usize).copied().filter(|&o| o != 0).unwrap_or(i);
    let at = down(t.find(chain));
    let gits = t.gits();
    let here = &t.nodes[at as usize];
    let around = |i: u32| {
        let mut i = i;
        loop {
            let n = &t.nodes[i as usize];
            if n.git { return true; }
            if n.path.is_some() || n.made || i == 0 { return false; }
            i = n.up;
        }
    };
    let why = |path: &str, git: bool| may_bin(path, path, git, known, apps).err();
    let folder = |i: u32| {
        let n = &t.nodes[i as usize];
        let path = t.path(i);
        let why = match &path { Some(_) if n.closed => Some("Only its size shows here."), Some(p) => why(p, gits[i as usize] || around(i)), None => Some("It is a sum of several places.") };
        Item { key: t.chain(i), chain: Some(t.chain(down(i))), name: n.name.clone(), size: sums[i as usize].0, files: sums[i as usize].1, block: n.block, path: path.filter(|_| !n.closed), app: n.app.clone(), cloud: n.cloud, closed: n.closed, why }
    };
    let one = |i: u32, f: &File| {
        let n = &t.nodes[i as usize];
        // The files of Windows at the top of the disk stand in its block, which has no path.
        let dir = t.path(i).or_else(|| (i as usize <= BLOCKS.len()).then(|| t.disk.clone()));
        let path = dir.map(|d| format!("{d}\\{}", f.name));
        let why = path.as_deref().map_or(Some("It is not known where it is."), |p| why(p, around(i)));
        Item { key: format!("{}-f-{}", t.chain(i), f.name), chain: None, name: f.name.clone(), size: f.size, files: 1, block: n.block, path, app: None, cloud: n.cloud, closed: false, why }
    };

    let mut parts: Vec<(u64, Result<u32, &File>)> = (at + 1..t.nodes.len() as u32).filter(|&i| t.nodes[i as usize].up == at && sums[i as usize].0 > 0).map(|i| (sums[i as usize].0, Ok(i))).collect();
    parts.extend(here.files.iter().filter(|f| f.size > 0).map(|f| (f.size, Err(f))));
    parts.sort_by_key(|p| std::cmp::Reverse(p.0));
    let more = parts.split_off(parts.len().min(PARTS));
    let small = more.iter().fold(here.rest, |a, p| (a.0 + p.0, a.1 + 1));

    let mut way = vec![];
    let mut i = at;
    loop {
        let n = &t.nodes[i as usize];
        if way.is_empty() || down(i) == i { way.push(Crumb { chain: t.chain(i), name: n.name.clone(), block: (i != 0).then_some(n.block) }); }
        if i == 0 { break; }
        i = n.up;
    }
    way.reverse();
    Open {
        way, path: t.path(at).filter(|_| !here.closed), size: sums[at as usize].0, files: sums[at as usize].1,
        parts: parts.into_iter().map(|(_, p)| match p { Ok(i) => folder(i), Err(f) => one(at, f) }).collect(), small,
    }
}

fn shares(sums: &Sums) -> Vec<Share> { BLOCKS.iter().enumerate().map(|(i, b)| Share { block: *b, size: sums[i + 1].0 }).collect() }

/// The disks, and how the picture of one of them stands. Without a name: the disk with Windows.
#[tauri::command(async)]
pub fn storage_state(disk: Option<String>) -> R<State> {
    let all = disks();
    let home = known().windows.get(..2).unwrap_or("C:").to_string();
    let one = all.iter().find(|d| disk.as_ref().is_some_and(|x| d.id.eq_ignore_ascii_case(x))).or_else(|| all.iter().find(|d| d.id.eq_ignore_ascii_case(&home))).or(all.first()).ok_or("Life OS cannot see a disk.")?;
    let (kept, looking, error) = with(|s| (kept(s, &one.id), s.busy.get(&one.id).map(|b| (b.look.clone(), b.quiet)), s.error.get(&one.id).cloned()));
    let growing = looking.as_ref().filter(|(_, quiet)| !quiet || kept.is_none()).map(|(l, _)| l.see(|t| shares(&t.sums())));
    Ok(State {
        disks: all.iter().filter_map(|d| space(d).map(|(total, free)| DiskNow { id: d.id.clone(), name: if d.id == "T:" { "Test".into() } else { places::volume(&d.on(&d.id)).0 }, total, free })).collect(),
        disk: one.id.clone(), at: kept.as_ref().map_or(0, |k| k.tree.at), part: kept.as_ref().is_some_and(|k| k.tree.at == 0),
        looking: looking.map(|(l, quiet)| Looking { bytes: l.bytes.load(Relaxed), files: l.files.load(Relaxed), quiet: quiet && kept.is_some() }),
        blocks: growing.unwrap_or_else(|| kept.as_ref().map(|k| shares(&k.sums)).unwrap_or_default()),
        unseen: kept.as_ref().map_or(0, |k| k.tree.unseen), shut: kept.as_ref().map_or(0, |k| k.tree.shut),
        charger: !crate::apps::win::on_battery(), error,
    })
}

/// What is in one folder of the picture. Nothing in the chain: the whole disk. None: there is no picture yet.
#[tauri::command(async)]
pub fn storage_open(disk: String, at: String) -> R<Option<Open>> {
    let (kept, busy) = with(|s| (kept(s, &disk), s.busy.get(&disk).filter(|b| !b.quiet || !s.kept.get(&disk).is_some_and(Option::is_some)).map(|b| b.look.clone())));
    let (k, a) = (known(), apps());
    Ok(match (busy, kept) {
        (Some(l), _) => Some(l.see(|t| open(t, &t.sums(), &at, &k, &a))),
        (None, Some(x)) => Some(open(&x.tree, &x.sums, &at, &k, &a)),
        _ => None,
    })
}

/// Looks at a disk. `alone`: the page asks by itself, and then only an old picture and a charger are a reason. Says whether it looks.
#[tauri::command(async)]
pub fn storage_look(disk: String, alone: bool) -> R<bool> {
    let d = self::disk(&disk)?;
    let id = d.id.clone();
    let old = with(|s| kept(s, &id).map(|k| k.tree.at));
    if alone && !due(old, now(), crate::apps::win::on_battery()) || off() { return Ok(false); }
    let links = places::volume(&d.on(&id)).1;
    let look = Look::new(d.clone(), Map::new(&known(), &apps()), links);
    if with(|s| begin(s, &id, &look, alone)) { std::thread::spawn(move || finish(&d, &look)); }
    Ok(true)
}

/// Gives a look its place, when no other one looks at that disk. One that is told to stop still has its place until it has ended: a press
/// in that moment counts, and starts the new one. A press on one that began by itself makes it one that is waited for.
fn begin(s: &mut Store, id: &str, look: &Arc<Look>, alone: bool) -> bool {
    if let Some(b) = s.busy.get_mut(id).filter(|b| !b.look.stop.load(Relaxed)) { b.quiet &= alone; return false; }
    s.error.remove(id);
    s.busy.insert(id.into(), Busy { look: look.clone(), quiet: alone });
    true
}

/// Is it time to look without being asked? `old`: when the last look was, 0 for a part of one.
fn due(old: Option<u64>, now: u64, battery: bool) -> bool { !battery && old.is_none_or(|at| now.abs_diff(at) > WEEK) }

/// One that was pressed is there to be waited for, so only the switch of the page stops it.
fn goes_on(alone: bool, off: bool, unseen: Duration, battery: bool) -> bool { !off && (!alone || unseen <= UNSEEN && !battery) }

fn finish(d: &Disk, look: &Arc<Look>) {
    let mut tree = look.run(true);
    let id = d.id.clone();
    let stopped = look.stop.load(Relaxed);
    let sums = tree.sums();
    let nothing = sums[0].1 == 0;
    if !stopped {
        tree.at = now();
        tree.unseen = space(d).map_or(0, |(total, free)| (total - free).saturating_sub(sums[0].0));
    }
    let saved = if stopped || nothing { Ok(()) } else { serde_json::to_string(&tree).map_err(|e| e.to_string()).and_then(|t| crate::notes::write_atomic(&file(&id), &t)) };
    let k = Arc::new(Kept { sums, tree });
    with(|s| {
        // A newer look has its place: what this one saw no longer counts.
        let Some(alone) = s.busy.get(&id).filter(|b| Arc::ptr_eq(&b.look, look)).map(|b| b.quiet) else { return };
        s.busy.remove(&id);
        if nothing && !stopped { s.error.insert(id, "Life OS could not read this disk.".into()); return; }
        if let Err(e) = saved { s.error.insert(id.clone(), format!("The picture could not be kept: {e}")); }
        // Half a picture is better than none, and worse than an old one.
        if !stopped || !alone && s.kept.get(&id).is_none_or(|k| k.as_ref().is_none_or(|k| k.tree.at == 0)) { s.kept.insert(id, Some(k)); }
    });
}

#[tauri::command(async)]
pub fn storage_stop(disk: String) {
    with(|s| if let Some(b) = s.busy.get(&disk) { b.look.stop.store(true, Relaxed); });
}

/// What the question says before something goes to the Recycle Bin, or why it stays.
#[tauri::command(async)]
pub fn storage_ask(path: String) -> R<bin::Ask> { bin::check(&disk_of(&path)?, &path, &known(), &apps()) }

/// Moves a file or folder to the Recycle Bin of Windows. `ask`: the question that the user said yes to. False: it went, but it is not to be
/// seen there.
#[tauri::command(async)]
pub fn storage_bin(path: String, ask: bin::Ask) -> R<bool> {
    let d = disk_of(&path)?;
    let seen = bin::send(&d, &path, &ask, &known(), &apps())?;
    let new = with(|s| {
        let k = kept(s, &d.id)?;
        let mut tree = k.tree.clone();
        if !tree.binned(&rules::plain(&path)?) { return None; }
        let k = Arc::new(Kept { sums: tree.sums(), tree });
        s.kept.insert(d.id.clone(), Some(k.clone()));
        Some(k)
    });
    // The picture on the disk may be late by one thing. The next look is right again.
    if let Some(k) = new.filter(|k| k.tree.at > 0) && let Ok(t) = serde_json::to_string(&k.tree) { let _ = crate::notes::write_atomic(&file(&d.id), &t); }
    Ok(seen)
}

/// Shows a file or folder in the Explorer.
#[tauri::command(async)]
pub fn storage_show(path: String) -> R<()> {
    use std::os::windows::process::CommandExt;
    let d = disk_of(&path)?;
    let p = d.on(&rules::plain(&path).ok_or("Life OS cannot tell where that really is.")?);
    if !p.ends_with('\\') && places::line(&p).is_none() { return Err("It is not there any more.".into()); }
    // A path has no quote in it, `plain` saw to that.
    if crate::apps::pretend() { return crate::apps::win::launch("explorer", &format!("/select,\"{p}\""), ""); }
    std::process::Command::new("explorer").raw_arg(format!("/select,\"{p}\"")).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::look::tests::{disk, map, put};
    use super::places::made_up;
    use super::*;

    #[test]
    fn it_looks_by_itself_only_on_the_charger_after_a_week() {
        let day = 24 * 3600 * 1000;
        assert!(due(None, 100 * day, false) && due(Some(92 * day), 100 * day, false) && due(Some(0), 100 * day, false) && due(Some(465 * day), 100 * day, false));
        assert!(!due(None, 100 * day, true) && !due(Some(94 * day), 100 * day, false) && !due(Some(101 * day), 100 * day, false));
    }

    #[test]
    fn a_look_that_began_by_itself_stops_when_nobody_sees_it() {
        let s = Duration::from_secs;
        assert!(goes_on(true, false, s(1), false) && goes_on(true, false, s(10), false));
        assert!(!goes_on(true, false, s(11), false) && !goes_on(true, false, s(1), true) && !goes_on(true, true, s(1), false));
        // One that was pressed may finish, unless the page is switched off.
        assert!(goes_on(false, false, s(900), true) && !goes_on(false, true, s(1), false));
    }

    #[test]
    fn a_press_while_the_last_look_ends_counts() {
        let (d, t) = disk("press");
        let (mut s, look) = (Store::default(), || Look::new(t.clone(), map(), false));
        let (first, second, third) = (look(), look(), look());
        assert!(begin(&mut s, "T:", &first, true) && !begin(&mut s, "T:", &second, true) && s.busy["T:"].quiet);
        assert!(!begin(&mut s, "T:", &second, false) && !s.busy["T:"].quiet, "it is waited for now, so it does not stop by itself");
        first.stop.store(true, Relaxed);
        assert!(begin(&mut s, "T:", &third, false) && Arc::ptr_eq(&s.busy["T:"].look, &third));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_folder_opens_into_what_is_in_it() {
        let (d, t) = disk("open");
        for i in 0..30 { put(&d, &format!(r"Users\test\Downloads\Films\{i:02}.mkv"), 40 + i * 4); }
        for (f, kb) in [(r"Users\test\Downloads\a.zip", 300), (r"Users\test\Documents\app\.git\x", 4), (r"Users\test\Documents\app\big.bin", 100), (r"Users\test\OneDrive\_trash\x.bin", 60), (r"Windows\big.dll", 400), ("pagefile.sys", 500), (r"Users\test\OneDrive\Trips\t.txt", 8)] { put(&d, f, kb); }
        let tree = Look::new(t, map(), false).run(false);
        let (k, sums) = (made_up("T:"), tree.sums());
        let see = |chain: &str| open(&tree, &sums, chain, &k, &[]);
        let top = see("");
        assert_eq!((top.way.len(), top.parts[0].block, top.size), (1, Block::Downloads, sums[0].0));
        assert!(top.parts.iter().all(|p| p.why.is_some()));
        let inside = |o: Open, name: &str| o.parts.into_iter().find(|p| p.name == name).unwrap();
        assert_eq!(inside(see(&tree.chain(Tree::block(Block::Windows))), "pagefile.sys").why, Some("It belongs to Windows."));
        // The block has one folder in it, so it opens into that one, whichever way it is asked for.
        let down = see(top.parts[0].chain.as_ref().unwrap());
        assert_eq!((down.way.len(), down.way[1].block, down.way[1].name.as_str(), down.parts[0].name.as_str()), (2, Some(Block::Downloads), "Downloads", "Films"));
        assert_eq!(see(&tree.chain(Tree::block(Block::Downloads))).path.as_deref(), Some(r"T:\Users\test\Downloads"));
        let films = inside(down, "Films");
        assert_eq!((films.files, films.why, films.path.as_deref()), (30, None, Some(r"T:\Users\test\Downloads\Films")));
        // Ten files have a name, the other twenty are one sum, and all of it is the folder.
        let films = see(films.chain.as_ref().unwrap());
        assert_eq!((films.parts.len(), films.small.1, films.parts.iter().map(|p| p.size).sum::<u64>() + films.small.0), (10, 20, films.size));
        assert!(films.way.iter().map(|c| c.name.as_str()).eq(["T:", "Downloads", "Films"]));
        // A project stays, all of it. What is private is a size.
        let deep = |way: [&str; 3]| way.iter().fold((tree.chain(Tree::block(Block::Documents)), None), |(chain, _), name| { let i = inside(see(&chain), name); (i.chain.clone().unwrap_or_default(), Some(i)) }).1.unwrap();
        assert!(deep(["Documents", "app", "big.bin"]).why.unwrap().contains(".git"));
        let trip = deep(["OneDrive", "Trips", "t.txt"]);
        assert!(trip.cloud && trip.why.is_none());
        let life = see(&tree.chain(Tree::block(Block::Life)));
        assert!(life.parts[0].closed && life.parts[0].path.is_none() && life.size == 60 << 10);
        std::fs::remove_dir_all(d).unwrap();
    }
}
