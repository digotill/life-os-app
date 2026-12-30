//! The lock on what is private: photos, clips, screenshots and albums under `Photos\_private`, and the papers in `_documents`.
//!
//! - Each file is locked by itself as `<name>.age`, the open format of age-encryption.org (the crate `age`, ML-KEM-768 with X25519, then
//!   ChaCha20-Poly1305). No cipher and no format of our own: the program `age` opens each of them with the rescue file.
//! - Two keys. The open one locks and opens nothing, so hiding works without the PIN. The secret one opens. It lies in
//!   `%LOCALAPPDATA%\LifeOSDesktop\vault.key`, never in OneDrive, locked by the PIN (scrypt) and by this Windows user (DPAPI), and is in memory only
//!   while the PIN is open.
//! - The rescue file is the secret key as text. The user saves it once, where they like. Nothing is locked before it was saved and read back.
//! - All other code knows a locked file by the name it had, `a.jpg`. `there`, `disk`, `len` and `open` find `a.jpg.age` behind it.
//! - An open file goes only after its locked copy is on the disk, was read again from its first byte to its last, and held the same.
//!   A stop at any point leaves the open file, the locked one, or both: `sweep` goes on from each of them.
//!
//! What stays readable in OneDrive: the month and name of a photo, the game of a clip, how large it is and when it was taken. Not the
//! names of private albums and nothing about papers. What was there before a file was locked waits in OneDrive's own bin for a month.

use crate::library::{claim, free_name, move_file, stem, text};
use crate::notes::{plain, raw, saving, write_atomic, write_bytes};
use age::pq::{Identity, Recipient};
use age::secrecy::{ExposeSecret, SecretString};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

type R<T> = Result<T, String>;

const LOCKED: &str = "Locked. Enter the PIN.";
const PART: &str = ".locking";
const OPENING: &str = ".opening";

// ---- Names ----

fn more(p: &Path, end: &str) -> PathBuf { let mut s = p.as_os_str().to_owned(); s.push(end); s.into() }
/// Where the locked one of `a.jpg` stands.
pub(crate) fn sealed(p: &Path) -> PathBuf { more(p, ".age") }
/// The name before it was locked, None for a file that is open.
pub(crate) fn bare(p: &Path) -> Option<PathBuf> { p.extension().is_some_and(|e| e == "age").then(|| p.with_extension("")) }
/// Only under `_private` a locked file stands for the open one. The names of papers are looked up by documents/.
pub(crate) fn secret(p: &Path) -> bool { p.components().any(|c| c.as_os_str().eq_ignore_ascii_case("_private")) }
fn ours(p: &Path) -> bool { secret(p) || p.components().any(|c| c.as_os_str().eq_ignore_ascii_case("_documents")) }
/// The open file or the locked one.
pub(crate) fn there(p: &Path) -> bool { p.is_file() || sealed(p).is_file() }
/// The name is in use, open or locked.
pub(crate) fn taken(p: &Path) -> bool { p.exists() || sealed(p).exists() }
/// The file that is on the disk for this name. With both the locked one counts: what is saved goes there first.
pub(crate) fn disk(p: &Path) -> PathBuf { let s = sealed(p); if s.is_file() { s } else { p.into() } }

// ---- The keys ----

/// `to`: the open key. `keys`: the secret one, once for each PIN that opens it: two only while the PIN changes. `saved`: the day of the rescue file.
#[derive(Serialize, Deserialize, Default, Clone)]
struct Book { to: String, keys: Vec<String>, #[serde(default)] saved: String }

#[cfg(not(test))]
static HELD: std::sync::Mutex<Option<Identity>> = std::sync::Mutex::new(None);
#[cfg(not(test))]
fn held<T>(f: impl FnOnce(&mut Option<Identity>) -> T) -> T { f(&mut HELD.lock().unwrap_or_else(|e| e.into_inner())) }
#[cfg(not(test))]
fn book_file() -> PathBuf {
    let k = crate::private::key_file();
    k.with_file_name(k.file_name().unwrap_or_default().to_string_lossy().replace("private", "vault"))
}
// Each test has a vault of its own: they run side by side.
#[cfg(test)]
thread_local! { static TEST: std::cell::RefCell<(PathBuf, Option<Identity>)> = std::cell::RefCell::new((std::env::temp_dir().join(format!("life-os-no-vault-{:?}.key", std::thread::current().id())), None)); }
#[cfg(test)]
fn held<T>(f: impl FnOnce(&mut Option<Identity>) -> T) -> T { TEST.with_borrow_mut(|t| f(&mut t.1)) }
#[cfg(test)]
fn book_file() -> PathBuf { TEST.with_borrow(|t| t.0.clone()) }

fn key() -> Option<Identity> { held(|h| h.clone()) }
/// The secret key is in memory.
pub(crate) fn is_open() -> bool { held(|h| h.is_some()) }
pub(crate) fn forget() { held(|h| *h = None); }

/// None when there is none. One that is there and does not read is an error, never "none": a new key would open nothing that is locked.
fn book() -> R<Option<Book>> {
    let t = raw(&book_file())?;
    if t.trim().is_empty() { return if book_file().is_file() { Err(BROKEN.into()) } else { Ok(None) }; }
    serde_json::from_str(&t).map(Some).map_err(|_| BROKEN.into())
}
const BROKEN: &str = "The key file of what is private is damaged. Use the rescue file.";
fn keep(b: &Book) -> R<()> {
    let f = book_file();
    if let Some(d) = f.parent() { fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    write_atomic(&f, &serde_json::to_string_pretty(b).map_err(|e| e.to_string())?)
}

fn by_windows(b: &[u8]) -> R<String> { Ok(STANDARD.encode(crate::calendar::dpapi(b, true)?)) }
fn from_windows(s: &str) -> Option<Vec<u8>> { crate::calendar::dpapi(&STANDARD.decode(s).ok()?, false).ok() }

/// 64 MB and about a fifth of a second for each guess, on top of Windows' own lock.
const WORK: u8 = 16;
fn by_pin(pin: &str, id: &Identity) -> R<String> {
    let mut to = age::scrypt::Recipient::new(SecretString::from(pin.to_string()));
    to.set_work_factor(WORK);
    by_windows(&lock_bytes(&to, id.to_string().expose_secret().as_bytes()).map_err(|e| e.to_string())?)
}
fn with_pin(pin: &str, line: &str) -> Option<Identity> {
    let mut by = age::scrypt::Identity::new(SecretString::from(pin.to_string()));
    by.set_max_work_factor(WORK + 2);
    String::from_utf8(open_bytes(&by, &from_windows(line)?).ok()?).ok()?.parse().ok()
}
fn open_key(b: &Book) -> Option<Recipient> { String::from_utf8(from_windows(&b.to)?).ok()?.parse().ok() }

/// The key that locks. None until the rescue file was saved: then everything stays as it is.
fn to() -> Option<Recipient> { book().ok()?.filter(|b| !b.saved.is_empty()).and_then(|b| open_key(&b)) }
pub(crate) fn on() -> bool { to().is_some() }
/// Something can be locked with this key, so a PIN belongs to it, also when the file of the PIN itself is gone.
pub(crate) fn has_book() -> bool { match book() { Ok(b) => b.is_some_and(|b| !b.saved.is_empty()), Err(_) => true } }

/// The PIN was right: the secret key comes into memory. The first time it is made here. False: this PIN does not open it, or there
/// are locked files and no key, as on a new laptop. Then only the rescue file helps, and no other key is made.
pub(crate) fn unlock(pin: &str, lost: &dyn Fn() -> bool) -> R<bool> {
    let b = book()?;
    let id = b.as_ref().and_then(|b| b.keys.iter().find_map(|k| with_pin(pin, k)).filter(|id| open_key(b).is_some_and(|to| to == id.to_public())));
    let id = match (id, b) {
        (Some(id), _) => id,
        (None, Some(b)) if !b.saved.is_empty() => return Ok(false),
        (None, None) if lost() => return Ok(false),
        // The first PIN, or a new one after a forgotten one, while nothing was ever locked.
        _ => {
            let id = Identity::generate();
            keep(&Book { to: by_windows(id.to_public().to_string().as_bytes())?, keys: vec![by_pin(pin, &id)?], saved: String::new() })?;
            id
        }
    };
    held(|h| *h = Some(id));
    Ok(true)
}
/// A new PIN, in two steps with the file of the PIN between them: a stop anywhere leaves a PIN that opens both.
pub(crate) fn also(pin: &str) -> R<()> {
    let (Some(mut b), Some(id)) = (book()?, key()) else { return Err("Only the rescue file opens what is locked.".into()) };
    b.keys.push(by_pin(pin, &id)?);
    keep(&b)
}
pub(crate) fn only(pin: &str) -> R<()> {
    let Some(mut b) = book()? else { return Ok(()) };
    if b.keys.len() < 2 { return Ok(()); } // the usual case: no second slow look at the same PIN
    let mine: Vec<String> = b.keys.iter().filter(|k| with_pin(pin, k).is_some()).take(1).cloned().collect();
    if mine.is_empty() || mine.len() == b.keys.len() { return Ok(()); }
    b.keys = mine;
    keep(&b)
}

// ---- The rescue file ----

const WORDS: &str = "# Rescue file of Life OS\r\n#\r\n# It opens your private photos and documents when the laptop is gone or the PIN is forgotten.\r\n# Anyone who has it can open them, so keep it where only you look.\r\n#\r\n# In Life OS: Photos, Albums, Private, \"Use the rescue file\".\r\n# Without Life OS: get the program age from age-encryption.org, then\r\n#   age -d -i \"Life OS rescue.txt\" -o photo.jpg photo.jpg.age\r\n\r\n";
const RESCUE: &str = "Life OS rescue.txt";

fn rescue_key(text: &str) -> Option<Identity> { plain(text).lines().map(str::trim).find(|l| l.starts_with("AGE-SECRET-KEY-PQ-"))?.parse().ok() }

/// Writes the rescue file into `dir`, reads it back, and opens something with it. From then on things are locked.
/// `away`: folders that go to the cloud beside the locked files, where it would open them for anyone who gets in there.
pub(crate) fn save_rescue(dir: &Path, away: &[PathBuf], today: &str) -> R<PathBuf> {
    let (Some(id), Some(mut b)) = (key(), book()?) else { return Err(LOCKED.into()) };
    let real = |p: &Path| fs::canonicalize(p).map(|p| text(&p).trim_end_matches('/').to_lowercase() + "/").unwrap_or_default();
    let at = real(dir);
    if at.is_empty() { return Err("That folder is not there.".into()); }
    if away.iter().map(|a| real(a)).any(|a| !a.is_empty() && at.starts_with(&a)) { return Err("That folder is in OneDrive, beside the locked files. Choose another one, such as Downloads.".into()); }
    let f = free_name(dir, RESCUE);
    write_atomic(&f, &format!("{WORDS}{}\r\n", id.to_string().expose_secret()))?;
    let good = || -> Option<()> {
        let (back, to) = (rescue_key(&fs::read_to_string(&f).ok()?)?, open_key(&b)?);
        (back.to_public() == to && open_bytes(&back, &lock_bytes(&to, b"Life OS").ok()?).ok()? == b"Life OS").then_some(())
    };
    if good().is_none() { let _ = fs::remove_file(&f); return Err("The file did not read back right, so nothing is locked. Try another folder.".into()); }
    b.saved = today.into();
    keep(&b)?;
    Ok(f)
}

/// A new PIN by the rescue file: the PIN is forgotten, or this is another laptop. `some`: a locked file, which it has to open.
pub(crate) fn use_rescue(file: &Path, pin: &str, some: Option<&Path>, today: &str) -> R<()> {
    let no = || "That is not the rescue file of these photos.".to_string();
    if fs::metadata(file).map_err(|e| format!("It cannot be read. {}", e.kind()))?.len() > 64 << 10 { return Err(no()); }
    let id = rescue_key(&fs::read_to_string(file).map_err(|_| no())?).ok_or_else(no)?;
    let known = book().ok().flatten().and_then(|b| open_key(&b)).map(|to| to == id.to_public());
    let opens = some.map(|s| File::open(s).and_then(|f| reader(f, &id)).is_ok());
    if known == Some(false) || opens == Some(false) || known.is_none() && opens.is_none() { return Err(no()); }
    // The old key file stays beside the new one: should this go wrong, nothing is lost.
    let old = book_file();
    if old.is_file() { fs::copy(&old, free_name(old.parent().unwrap_or(Path::new("")), "vault-before.key")).map_err(|e| e.to_string())?; }
    crate::notes::put_over(&old);
    keep(&Book { to: by_windows(id.to_public().to_string().as_bytes())?, keys: vec![by_pin(pin, &id)?], saved: today.into() })?;
    held(|h| *h = Some(id));
    Ok(())
}

/// What the pages need to know.
#[derive(Serialize, Debug, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Lock { /** nothing is locked: the rescue file is not saved */ Off, On, /** only the rescue file opens it */ Lost }
/// While nothing is locked it is "off" also before the key is ready (private.rs, make_ready).
pub(crate) fn state(open: bool, lost: &dyn Fn() -> bool) -> Lock {
    match book() {
        Ok(None) => if lost() { Lock::Lost } else { Lock::Off },
        Ok(Some(b)) if open_key(&b).is_some() && !(open && !is_open() && !b.saved.is_empty()) => if b.saved.is_empty() { Lock::Off } else { Lock::On },
        _ => Lock::Lost,
    }
}

// ---- One at a time ----

/// Whoever holds this works on private files, and nobody else does: not the round, in this program or in the one without a window, while
/// a thing comes back, is hidden or gets another day. It is taken before the save lock, never after it.
pub(crate) struct Hands(*mut std::ffi::c_void);
impl Drop for Hands { fn drop(&mut self) { unsafe { windows_sys::Win32::System::Threading::ReleaseMutex(self.0) }; } }
fn take(name: &str, ms: u32) -> Option<Hands> {
    use windows_sys::Win32::Foundation::{WAIT_ABANDONED, WAIT_OBJECT_0};
    #[cfg(test)] // the tests run side by side, each with a vault of its own: one that waits must not end the round of another
    let name = &format!("{name}-{}", text(&book_file()).replace('/', "-"));
    let lock = crate::notes::lock_here(name);
    let got = unsafe { windows_sys::Win32::System::Threading::WaitForSingleObject(lock, ms) };
    (got == WAIT_OBJECT_0 || got == WAIT_ABANDONED).then(|| Hands(lock))
}
const HANDS: &str = "LifeOSDesktop-private-files";
const WAITS: &str = "LifeOSDesktop-private-waits";
/// For what the owner asked for. The round sees that someone waits and lets go after the piece it is at, also in a long film.
pub(crate) fn hands() -> R<Hands> {
    const LONG: u32 = 5 * 60_000; // another film that comes back
    let busy = || "Life OS is still busy with other private files. Try again in a moment.".to_string();
    let _waits = take(WAITS, LONG).ok_or_else(busy)?;
    take(HANDS, LONG).ok_or_else(busy)
}
fn waited_for() -> bool { take(WAITS, 0).is_none() }
/// The round's turn. None when it is told to end.
fn turn(go: &dyn Fn() -> bool) -> Option<Hands> { loop { if !go() { return None; } if let Some(h) = take(HANDS, 200) { return Some(h); } } }

// ---- Reading ----

pub(crate) trait Both: Read + Seek + Send {}
impl<T: Read + Seek + Send> Both for T {}

fn bad(e: impl std::fmt::Display) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, e.to_string()) }
fn reader(f: File, id: &dyn age::Identity) -> io::Result<age::stream::StreamReader<BufReader<File>>> {
    age::Decryptor::new_buffered(BufReader::with_capacity(1 << 16, f)).map_err(bad)?.decrypt(std::iter::once(id)).map_err(bad)
}
/// The file `p`, open or locked, and how long it is. Each piece of a locked one proves itself as it is read, so no changed byte gets out.
pub(crate) fn open(p: &Path) -> io::Result<(Box<dyn Both>, u64)> {
    // It can be locked, or come back, between the two looks: then a second time finds it.
    open_now(p).or_else(|e| if e.kind() == io::ErrorKind::NotFound && ours(p) && there(p) { open_now(p) } else { Err(e) })
}
fn open_now(p: &Path) -> io::Result<(Box<dyn Both>, u64)> {
    let locked = if ours(p) { File::open(sealed(p)) } else { Err(io::ErrorKind::NotFound.into()) };
    match locked {
        Ok(f) => {
            let mut r = reader(f, &key().ok_or_else(|| io::Error::new(io::ErrorKind::PermissionDenied, LOCKED))?)?;
            let n = r.seek(SeekFrom::End(0))?;
            r.seek(SeekFrom::Start(0))?;
            Ok((Box::new(r), n))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => { let f = File::open(p)?; let n = f.metadata()?.len(); Ok((Box::new(f), n)) }
        Err(e) => Err(e),
    }
}
pub(crate) fn read(p: &Path) -> io::Result<Vec<u8>> {
    let (mut r, n) = open(p)?;
    let mut b = Vec::with_capacity(n as usize);
    r.read_to_end(&mut b)?;
    Ok(b)
}
/// The locked one, also when an open one stands beside it. None when it does not open.
pub(crate) fn read_locked(p: &Path) -> Option<Vec<u8>> { open_bytes(&key()?, &fs::read(sealed(p)).ok()?).ok() }
/// How long the file is when it is open. It needs no key: the format says how much it adds.
pub(crate) fn len(p: &Path) -> Option<u64> {
    let Ok(mut f) = File::open(sealed(p)) else { return fs::metadata(p).ok().map(|m| m.len()) };
    let all = f.metadata().ok()?.len();
    let mut b = vec![];
    Read::take(&mut f, 1 << 15).read_to_end(&mut b).ok()?;
    let last = b.windows(5).position(|w| w == b"\n--- ")? + 5;
    let head = last + b[last..].iter().position(|c| *c == b'\n')? + 1 + 16;
    let body = all.checked_sub(head as u64)?;
    body.checked_sub(16 * body.div_ceil((1 << 16) + 16))
}

/// Both hold the same, byte for byte.
fn same(mut a: &mut dyn Read, mut b: &mut dyn Read, go: &dyn Fn() -> bool) -> io::Result<bool> {
    let (mut x, mut y) = (vec![], vec![]);
    loop {
        if !go() { return Err(io::ErrorKind::Interrupted.into()); }
        x.clear();
        y.clear();
        Read::take(&mut a, 1 << 20).read_to_end(&mut x)?;
        Read::take(&mut b, 1 << 20).read_to_end(&mut y)?;
        if x != y { return Ok(false); }
        if x.is_empty() { return Ok(true); }
    }
}
fn pour(from: &mut dyn Read, to: &mut dyn Write, go: &dyn Fn() -> bool) -> io::Result<()> {
    let mut b = vec![0u8; 1 << 20];
    loop {
        if !go() { return Err(io::ErrorKind::Interrupted.into()); }
        match from.read(&mut b)? { 0 => return Ok(()), n => to.write_all(&b[..n])? }
    }
}

// ---- Locking ----

fn lock_bytes(to: &dyn age::Recipient, b: &[u8]) -> io::Result<Vec<u8>> {
    let mut out = vec![];
    let mut w = age::Encryptor::with_recipients(std::iter::once(to)).map_err(bad)?.wrap_output(&mut out)?;
    w.write_all(b)?;
    w.finish()?;
    Ok(out)
}
fn open_bytes(id: &dyn age::Identity, b: &[u8]) -> io::Result<Vec<u8>> {
    let mut out = vec![];
    age::Decryptor::new_buffered(b).map_err(bad)?.decrypt(std::iter::once(id)).map_err(bad)?.read_to_end(&mut out)?;
    Ok(out)
}

fn times(from: &fs::Metadata) -> fs::FileTimes {
    use std::os::windows::fs::FileTimesExt;
    let mut t = fs::FileTimes::new();
    if let Ok(m) = from.modified() { t = t.set_modified(m); }
    if let Ok(c) = from.created() { t = t.set_created(c); }
    t
}

/// Locks `from` into the new file `part` and reads it back. The PIN may be shut then: each file is also locked for a key that is made here
/// and gone at the end, and that one opens it for the proof. With the PIN open the real one does it.
/// `dress` gives the new file its times.
pub(crate) fn lock_into(from: &Path, part: &Path, go: &dyn Fn() -> bool, dress: &dyn Fn(&File) -> io::Result<()>) -> io::Result<()> {
    let (to, once) = (to().ok_or_else(|| io::Error::other("there is no key"))?, Identity::generate());
    let run = || -> io::Result<()> {
        let mut f = File::open(from)?;
        let new = age::Encryptor::with_recipients([&to as &dyn age::Recipient, &once.to_public()].into_iter()).map_err(bad)?;
        let mut w = new.wrap_output(BufWriter::with_capacity(1 << 20, File::create(part)?))?;
        pour(&mut f, &mut w, go)?;
        let file = w.finish()?.into_inner().map_err(|e| e.into_error())?;
        dress(&file)?;
        file.sync_all()?;
        drop(file);
        let mut back = reader(File::open(part)?, &key().unwrap_or(once.clone()))?;
        if same(&mut File::open(from)?, &mut back, go)? { Ok(()) } else { Err(io::Error::other("it changed meanwhile")) }
    };
    run().inspect_err(|_| { let _ = fs::remove_file(part); })
}

/// Windows deletes no file that is marked read-only.
fn gone(p: &Path) -> io::Result<()> {
    fs::remove_file(p).or_else(|e| {
        let mut m = fs::metadata(p).map_err(|_| e)?.permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        m.set_readonly(false);
        fs::set_permissions(p, m)?;
        fs::remove_file(p)
    })
}

/// A place where the app can stop. A test stops at each.
fn step() { #[cfg(test)] crate::hide::tests::stop(); }

type Looks = Option<(SystemTime, u64)>;
fn looks(p: &Path) -> Looks { let m = fs::metadata(p).ok()?; Some((m.modified().ok()?, m.len())) }

/// `p` becomes `p.age`. `may` is asked at the end, under the save lock: it can have been brought back meanwhile. True: it is locked now.
fn lock(p: &Path, go: &dyn Fn() -> bool, may: &dyn Fn(&Path) -> bool) -> io::Result<bool> {
    let (part, was, md) = (more(p, PART), looks(p), fs::metadata(p)?);
    lock_into(p, &part, go, &|f| f.set_times(times(&md)))?;
    step();
    let _saving = saving();
    if !may(p) || looks(p) != was { let _ = fs::remove_file(&part); return Ok(false); }
    claim(&part, &sealed(p)).inspect_err(|_| { let _ = fs::remove_file(&part); })?;
    step();
    // Another program may hold it open. Then the open one stays alone, and its turn comes again.
    gone(p).inspect_err(|_| { let _ = fs::remove_file(sealed(p)); })?;
    step();
    Ok(true)
}

/// Makes `p` again from `p.age`, which stays until `let_go`. The save lock is not needed, but `hands` is: a round would take the part, or the
/// open one that stands beside its locked one, for something that a stop left.
pub(crate) fn unlock_file(p: &Path) -> io::Result<()> {
    if !sealed(p).is_file() { return Ok(()); }
    if p.is_file() { return if same(&mut open(p)?.0, &mut File::open(p)?, &|| true)? { Ok(()) } else { Err(io::Error::other("another file has its name")) }; }
    let (part, md) = (more(p, OPENING), fs::metadata(sealed(p))?);
    let run = || -> io::Result<()> {
        use std::os::windows::fs::OpenOptionsExt;
        // Nobody else gets at it while it is made.
        let mut to = fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).share_mode(0).open(&part)?;
        pour(&mut open(p)?.0, &mut to, &|| true)?;
        to.set_times(times(&md))?;
        to.sync_all()?;
        to.seek(SeekFrom::Start(0))?;
        if !same(&mut open(p)?.0, &mut to, &|| true)? { return Err(io::Error::other("it did not read back right")); }
        step();
        drop(to);
        claim(&part, p)
    };
    run().inspect_err(|_| { let _ = fs::remove_file(&part); })?;
    step();
    Ok(())
}
/// The thing that was at `p` stands open at `now`: its locked file goes. Only when it is as long as what is there.
pub(crate) fn let_go(p: &Path, now: &Path) {
    if p.is_file() || !sealed(p).is_file() { return; }
    let n = len(p);
    if n.is_some() && n == fs::metadata(now).ok().map(|m| m.len()) { let _ = fs::remove_file(sealed(p)); }
}

/// Saves a small file, locked when there is a key. The words are read back from the disk before an open one with this name goes.
pub(crate) fn write(p: &Path, b: &[u8]) -> R<()> {
    let Some(to) = to() else { return write_bytes(p, b) };
    write_locked(&sealed(p), &to, b)?;
    if p.is_file() { gone(p).map_err(|e| e.to_string())?; }
    Ok(())
}
fn write_locked(real: &Path, to: &Recipient, b: &[u8]) -> R<()> {
    let once = Identity::generate();
    let run = || -> io::Result<Vec<u8>> {
        let mut out = vec![];
        let mut w = age::Encryptor::with_recipients([to as &dyn age::Recipient, &once.to_public()].into_iter()).map_err(bad)?.wrap_output(&mut out)?;
        w.write_all(b)?;
        w.finish()?;
        Ok(out)
    };
    let new = run().map_err(|e| e.to_string())?;
    if open_bytes(&once, &new).ok().as_deref() != Some(b) { return Err("This could not be locked. Try it again.".into()); }
    write_bytes(real, &new)?;
    if fs::read(real).ok().as_deref() != Some(&new[..]) { return Err("This could not be saved. Try it again.".into()); }
    step();
    Ok(())
}

// ---- Private albums: their names are private too, so the file is `<made-up>.age`, with the name as its first line ----

fn made_up() -> R<String> { let mut b = [0u8; 8]; getrandom::fill(&mut b).map_err(|e| e.to_string())?; Ok(b.iter().map(|b| format!("{b:02x}")).collect()) }

/// The locked albums of a folder while the PIN is open: the name each stands for, its file, its text.
fn shut_albums(dir: &Path) -> Vec<(PathBuf, PathBuf, String)> {
    let Some(id) = key().filter(|_| secret(dir)) else { return vec![] };
    let mut files: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| bare(p).is_some()).collect();
    files.sort();
    let mut out: Vec<(PathBuf, PathBuf, String)> = vec![];
    for f in files {
        let Some(t) = fs::read(&f).ok().and_then(|b| open_bytes(&id, &b).ok()).and_then(|b| String::from_utf8(b).ok()) else { continue };
        let (name, md) = t.split_once('\n').unwrap_or((&t, ""));
        // Two can have one name: one was made private while the PIN was shut.
        let at = (1..).map(|n| dir.join(if n == 1 { format!("{name}.md") } else { format!("{name} ({n}).md") }))
            .find(|p| !p.exists() && !out.iter().any(|o| text(&o.0).eq_ignore_ascii_case(&text(p)))).unwrap_or_default();
        out.push((at, f, md.to_string()));
    }
    out
}
fn shut_album(p: &Path) -> Option<(PathBuf, PathBuf, String)> { shut_albums(p.parent()?).into_iter().find(|a| text(&a.0).eq_ignore_ascii_case(&text(p))) }

pub(crate) fn album_files(dir: &Path) -> Vec<PathBuf> { shut_albums(dir).into_iter().map(|a| a.0).collect() }
pub(crate) fn album_there(p: &Path) -> bool { p.is_file() || shut_album(p).is_some() }
/// Like `notes::read`: no file is an empty text.
pub(crate) fn album_read(p: &Path) -> R<String> {
    if !p.is_file() && let Some(a) = shut_album(p) { return Ok(plain(&a.2)); }
    crate::notes::read(p)
}
pub(crate) fn album_write(p: &Path, md: &str) -> R<()> {
    let Some(to) = to().filter(|_| secret(p) && !p.is_file()) else { return write_atomic(p, md) };
    let real = match shut_album(p) { Some(a) => a.1, None => p.with_file_name(format!("{}.age", made_up()?)) };
    write_locked(&real, &to, format!("{}\n{md}", stem(p)).as_bytes())
}
pub(crate) fn album_free(dir: &Path, name: &str) -> PathBuf {
    let s = stem(Path::new(name));
    (1..).map(|n| dir.join(if n == 1 { format!("{s}.md") } else { format!("{s} ({n}).md") })).find(|p| !p.exists() && shut_album(p).is_none()).unwrap_or_default()
}
/// A locked album goes under its new name first, open when it leaves the private folder. Then the old file goes.
pub(crate) fn album_move(from: &Path, to: &Path) -> io::Result<()> {
    let Some(a) = shut_album(from).filter(|_| !from.is_file()) else { return move_file(from, to) };
    if let Some(d) = to.parent() { fs::create_dir_all(d)?; }
    if to.exists() { return Err(io::ErrorKind::AlreadyExists.into()); }
    album_write(to, &a.2).map_err(io::Error::other)?;
    step();
    fs::remove_file(&a.1)
}

// ---- The round: all that is still open ----

/// `left`: so many are still open. `why`: what stands in the way of the first of them, without its name.
#[derive(Serialize, Default, Debug, Clone, PartialEq)]
pub struct Swept { pub done: usize, pub left: usize, pub why: String }

/// Files of ours that wait for something else, and what Windows puts into folders.
fn not_ours(p: &Path) -> bool {
    let n = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    [".age", ".part", ".tmp", PART, OPENING].iter().any(|e| n.ends_with(e)) || n.starts_with("moving-") || n.starts_with("not-ended") || n == "desktop.ini" || n == "thumbs.db"
}
fn all_in(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(t) = e.file_type() else { continue };
        if t.is_dir() { all_in(&e.path(), out) } else if t.is_file() { out.push(e.path()) }
    }
}
/// What is open in the private folder.
pub(crate) fn still_open(private: &Path) -> Vec<PathBuf> {
    let mut v = vec![];
    all_in(private, &mut v);
    v.retain(|p| !not_ours(p));
    v.sort();
    v
}
/// The first locked file there is, for a rescue file that has to show what it can do.
pub(crate) fn any_locked(dirs: &[PathBuf]) -> Option<PathBuf> {
    fn first(d: &Path) -> Option<PathBuf> {
        let all: Vec<_> = fs::read_dir(d).into_iter().flatten().flatten().collect();
        all.iter().map(|e| e.path()).find(|p| bare(p).is_some() && p.is_file()).or_else(|| all.iter().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).find_map(|e| first(&e.path())))
    }
    dirs.iter().find_map(|d| first(d))
}

/// Free room that stays beside a copy.
const ROOM: u64 = 1 << 30;
fn room(p: &Path) -> io::Result<()> {
    let need = fs::metadata(p)?.len();
    if need < 1 << 20 || p.parent().and_then(crate::link::upload::free_space).is_none_or(|f| f > need + ROOM) { Ok(()) } else { Err(io::ErrorKind::StorageFull.into()) }
}
pub(crate) fn why(e: &io::Error) -> String {
    match e.kind() { io::ErrorKind::StorageFull => "The disk is nearly full.".into(), io::ErrorKind::PermissionDenied if e.raw_os_error().is_none() => LOCKED.into(), _ => crate::hide::why(e, 1) }
}

/// Locks what is open in the private folder. `may` says which, `go` is asked at each piece. It never starts beside another round.
pub(crate) fn sweep(private: &Path, may: &dyn Fn(&Path) -> bool, go: &dyn Fn() -> bool) -> Swept {
    let mut out = Swept::default();
    let Some(_one) = Some(on()).filter(|on| *on).and_then(|_| crate::notes::take(crate::notes::lock_here("LifeOSDesktop-locking"), if cfg!(test) { 60_000 } else { 0 })) else { return out };
    {
        // Halves that a stop left. Nobody makes one now.
        let Some(_hands) = turn(go) else { out.left = still_open(private).len(); return out };
        let mut every = vec![];
        all_in(private, &mut every);
        for p in every.iter().filter(|p| [PART, OPENING].iter().any(|e| text(p).ends_with(e))) { let _ = fs::remove_file(p); }
    }
    let albums = private.join("albums");
    let (mut all, mine) = (still_open(private).into_iter().peekable(), || go() && !waited_for());
    while let Some(p) = all.peek().cloned() {
        let Some(_hands) = turn(go) else { break };
        if !p.is_file() || !may(&p) { all.next(); continue; } // it came back meanwhile
        let album = p.starts_with(&albums) && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("md"));
        let r = if album { lock_album(&p, may) } else { room(&p).and_then(|()| one(&p, may, &mine)) };
        if go() && r.as_ref().is_err_and(|e| e.kind() == io::ErrorKind::Interrupted) { continue; } // someone waits: this one again after that
        all.next();
        match r {
            Ok(true) => out.done += 1,
            Ok(false) => {}
            Err(e) if e.kind() == io::ErrorKind::Interrupted => break,
            Err(e) => { if out.why.is_empty() { out.why = why(&e); } if e.kind() == io::ErrorKind::StorageFull { break; } }
        }
    }
    out.left = still_open(private).len();
    out
}

fn one(p: &Path, may: &dyn Fn(&Path) -> bool, go: &dyn Fn() -> bool) -> io::Result<bool> {
    let s = sealed(p);
    if !s.exists() { return lock(p, go, may); }
    // Both are there: an unhide was cut off, or somebody put another file here by hand. Only the PIN can tell which.
    let Some(id) = key() else { return Ok(false) };
    let was = looks(p);
    if same(&mut File::open(p)?, &mut reader(File::open(&s)?, &id)?, go).inspect_err(|_| {}).or_else(|e| if e.kind() == io::ErrorKind::InvalidData { Ok(false) } else { Err(e) })? {
        let _saving = saving();
        if may(p) && looks(p) == was && s.is_file() { gone(p)?; return Ok(true); }
        return Ok(false);
    }
    let _saving = saving();
    if !may(p) { return Ok(false); }
    let to = free_name(p.parent().unwrap_or(Path::new("")), &p.file_name().unwrap_or_default().to_string_lossy());
    move_file(p, &to)?;
    lock(&to, go, may)
}

fn lock_album(p: &Path, may: &dyn Fn(&Path) -> bool) -> io::Result<bool> {
    let Some(to) = to() else { return Ok(false) };
    let _saving = saving();
    if !may(p) || !p.is_file() { return Ok(false); }
    let t = raw(p).map_err(io::Error::other)?;
    let real = p.with_file_name(format!("{}.age", made_up().map_err(io::Error::other)?));
    write_locked(&real, &to, format!("{}\n{t}", stem(p)).as_bytes()).map_err(io::Error::other)?;
    gone(p).inspect_err(|_| { let _ = fs::remove_file(&real); })?;
    step();
    Ok(true)
}

#[cfg(test)]
#[path = "vault_tests.rs"]
pub(crate) mod tests;
