//! Documents: photos and PDFs of important papers, behind the PIN of the private photos. Those are only hidden; these are locked
//! for real, because a passport is in them.
//!
//! - `_documents\<id>.card` is the name, the kind, the last day and the small picture of one, `<id>.file` is the paper itself. Both
//!   are sealed (lock.rs), and the id is made up, so OneDrive, a backup and File Explorer show no word and no picture.
//! - One key opens them all. It lies sealed in `%LOCALAPPDATA%\LifeOSDesktop\documents.key`, by the PIN and by this Windows user. So the
//!   PIN alone opens nothing on a new PC or a new Windows. A code does, and after the PIN is forgotten: `_documents\code.key`.
//! - That code waits in `documents.code` beside the key until you have written it down. Only then `code.key` is made, and papers go in.
//! - Two PCs that began at the same time have a key each. No key is ever written over: each file keeps a line for each key, OneDrive
//!   keeps a copy of `code.key` with the name of the PC, and all keys here are tried. With both keys here, all goes under the first.
//! - The keys are in memory only while the private photos are open, and go with them (private.rs).
//! - `%LOCALAPPDATA%\LifeOSDesktop\documents.due` holds days and nothing else, for the bell while all is locked.
//!
//! Nothing outside this folder reads any of it (tests/documents.test.mjs): not Search, Ask, For you, Jarvis or another call to a
//! model, no log and no phone. An error here never says a name.

mod lock;
pub(crate) mod pdf;

use crate::notes::{hidden, saving, write_atomic, write_whole};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::{Days, Months, NaiveDate};
use lock::Key;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

type R<T> = Result<T, String>;

const LOCKED: &str = "Locked. Enter the PIN.";
const NEEDS_CODE: &str = "This PC needs the code of your documents first.";
const WRITE_DOWN: &str = "Write the code down first. Then papers can go in.";
const DAMAGED: &str = "The key file of your documents is damaged. OneDrive can bring back an older one.";
/// What was deleted waits this long for Undo and second thoughts, sealed as before.
const GONE_DAYS: u64 = 7;
const BIGGEST: u64 = 50 << 20;

/// Where the pieces are.
struct Place { dir: PathBuf, local: PathBuf }
impl Place {
    /// `key` is the file of the PIN: a test window has its own, so its key of the documents is another one too.
    fn here() -> Self { Place { dir: crate::notes::root().join("_documents"), local: crate::private::key_file() } }
    fn key(&self) -> PathBuf { self.local.with_file_name(self.name("key")) }
    fn due(&self) -> PathBuf { self.local.with_file_name(self.name("due")) }
    /// The code, until you have written it down. It stays here after that, in case `code.key` is ever lost.
    fn waits(&self) -> PathBuf { self.local.with_file_name(self.name("code")) }
    fn name(&self, ext: &str) -> String { format!("{}.{ext}", self.local.file_stem().unwrap_or_default().to_string_lossy().replace("private", "documents")) }
    fn code(&self) -> PathBuf { self.dir.join("code.key") }
    fn card(&self, id: &str) -> PathBuf { self.dir.join(format!("{id}.card")) }
    /// The paper of a card. A second copy of a card shares it, unless OneDrive made a copy of the paper as well.
    fn file(&self, id: &str) -> PathBuf {
        let own = self.dir.join(format!("{id}.file"));
        if own.is_file() { own } else { self.dir.join(format!("{}.file", first(id))) }
    }
    /// The deleted ones, in the same order as here.
    fn gone(&self) -> Place { Place { dir: self.dir.join("_gone"), local: self.local.clone() } }
    fn ids(&self) -> Vec<String> { self.named(".card") }
    fn named(&self, end: &str) -> Vec<String> {
        fs::read_dir(&self.dir).into_iter().flatten().flatten()
            .filter_map(|e| e.file_name().to_string_lossy().strip_suffix(end).filter(|i| is_id(i)).map(String::from)).collect()
    }
}
/// 16 made-up signs. In a second copy that OneDrive made, the name of a PC stands behind them: `0123456789abcdef-LAPTOP`.
fn is_id(s: &str) -> bool {
    let (id, pc) = s.split_at_checked(16).unwrap_or((s, ""));
    id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        && (pc.is_empty() || pc.len() <= 80 && pc.starts_with(['-', '_', ' ', '(']) && pc.chars().all(|c| c.is_alphanumeric() || "-_ ()".contains(c)))
}
/// The id without the name of a PC. Both copies are sealed with it.
fn first(id: &str) -> &str { id.get(..16).unwrap_or(id) }

/// All in this folder is sealed. The health check, which moves files to the bin, leaves it alone.
pub(crate) fn owns(p: &Path) -> bool { p.components().any(|c| c.as_os_str().to_string_lossy().to_lowercase().starts_with("_documents")) }

/// How large each paper was before it was sealed, the deleted ones too. The bin of the PC (pc/bin) keeps files of these sizes shut:
/// the photo a paper came from has a name that tells. It opens nothing, so it works while all is locked.
pub(crate) fn sizes() -> std::collections::HashSet<u64> { sizes_at(&Place::here()) }
fn sizes_at(at: &Place) -> std::collections::HashSet<u64> {
    [at.dir.clone(), at.gone().dir].iter().flat_map(|d| fs::read_dir(d).into_iter().flatten().flatten()).filter(|e| e.file_name().to_string_lossy().ends_with(".file"))
        .filter_map(|e| before(e.metadata().ok()?.len())).collect()
}
/// The size of a paper, from the size of its sealed file.
pub(crate) fn before(sealed: u64) -> Option<u64> { sealed.checked_sub(lock::MORE).filter(|n| *n > 0) }

// ---- The key ----

/// What the right PIN left in memory: every key that it opens here, and the PIN itself, which has to lock a key that comes later.
#[derive(Clone)]
struct Held { pin: String, keys: Vec<Key> }
impl Drop for Held {
    /// Written over, not only let go.
    fn drop(&mut self) {
        // SAFETY: zeros are good text, and each byte is its own.
        for b in self.keys.iter_mut().flatten().chain(unsafe { self.pin.as_bytes_mut() }) { unsafe { std::ptr::write_volatile(b, 0) }; }
    }
}
static HELD: Mutex<Option<Held>> = Mutex::new(None);
fn held<T>(f: impl FnOnce(&mut Option<Held>) -> T) -> T { f(&mut HELD.lock().unwrap_or_else(|e| e.into_inner())) }

/// Says which key it is and nothing of the key itself, so a line that another PIN locked can be told from the others.
fn mark(key: &Key) -> String { STANDARD.encode(&Sha256::new().chain_update("documents").chain_update(key).finalize()[..9]) }

/// `v1$<salt>$<sealed>$<mark>`, one line for each key and each PIN that opens it.
fn line_for(pin: &str, key: &Key) -> R<String> {
    let salt = lock::random::<16>()?;
    let inner = lock::seal(&crate::private::stretch(&salt, pin), "key", key)?;
    Ok(format!("v1${}${}${}", STANDARD.encode(salt), STANDARD.encode(crate::calendar::dpapi(&inner, true)?), mark(key)))
}
fn open_line(line: &str, pin: &str) -> Option<Key> {
    let mut p = line.trim().split('$');
    let (Some("v1"), Some(salt), Some(sealed)) = (p.next(), p.next(), p.next()) else { return None };
    let inner = crate::calendar::dpapi(&STANDARD.decode(sealed).ok()?, false).ok()?;
    lock::open(&crate::private::stretch(&STANDARD.decode(salt).ok()?, pin), "key", &inner).ok()?.try_into().ok()
}
/// Writes keys to this PC for a PIN, below every line that is there.
fn add_lines(at: &Place, pin: &str, keys: &[Key]) -> R<()> {
    if keys.is_empty() { return Ok(()); }
    let mut text = crate::notes::raw(&at.key())?.trim().to_string();
    for k in keys { text = format!("{text}\n{}", line_for(pin, k)?); }
    write_atomic(&at.key(), &format!("{}\n", text.trim()))
}

/// The PIN was right: every key that it opens comes into memory. A line of another PIN goes only when its key is here with this one,
/// as after a new PIN. So the old PIN opens nothing any more, and no key is lost.
fn unlock_at(at: &Place, pin: &str) -> Held {
    let text = crate::notes::raw(&at.key()).unwrap_or_default();
    let (mut keys, mut mine, mut others) = (vec![], vec![], vec![]);
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match open_line(l, pin) {
            Some(k) => if !keys.contains(&k) { keys.push(k); mine.push(l); },
            None => others.push(l),
        }
    }
    let marks: Vec<String> = keys.iter().map(mark).collect();
    others.retain(|l| !l.split('$').nth(3).is_some_and(|m| marks.iter().any(|x| x == m)));
    let now = [mine, others].concat();
    if now.len() < text.lines().filter(|l| !l.trim().is_empty()).count() { let _ = write_atomic(&at.key(), &format!("{}\n", now.join("\n"))); }
    Held { pin: pin.into(), keys }
}

// ---- The code ----

/// One line of a code file, `v1$<salt>$<the key, sealed by the code>$<the code, sealed by the key>`: salt, key and code.
/// The last part shows the code again while it is open.
type Code = [Vec<u8>; 3];
fn code_line(code: &str, key: &Key) -> R<String> {
    let salt = lock::random::<16>()?;
    let by_code = lock::seal(&crate::private::stretch(&salt, code), "key", key)?;
    Ok(format!("v1${}${}${}", STANDARD.encode(salt), STANDARD.encode(by_code), STANDARD.encode(lock::seal(key, "code", code.as_bytes())?)))
}
fn code_parts(line: &str) -> Option<Code> {
    let mut p = line.trim().strip_prefix("v1$")?.split('$').map(|x| STANDARD.decode(x).ok());
    Some([p.next()??, p.next()??, p.next()??])
}
/// The key among these that the code belongs to, and the code.
fn fits(c: &Code, keys: &[Key]) -> Option<(Key, String)> { keys.iter().find_map(|k| Some((*k, String::from_utf8(lock::open(k, "code", &c[2]).ok()?).ok()?))) }

/// Every code in the folder: `code.key` first, then the copies that OneDrive made of it. An error when files are there and none can
/// be read, so that nobody takes the folder for an empty one.
fn codes(at: &Place) -> R<Vec<Code>> {
    let mut files: Vec<PathBuf> = fs::read_dir(&at.dir).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| { let n = n.to_string_lossy(); n.starts_with("code") && n.ends_with(".key") })).collect();
    files.sort_by_key(|p| (*p != at.code(), p.clone()));
    let mut all = vec![];
    for f in &files { all.extend(crate::notes::raw(f)?.lines().filter_map(code_parts)); }
    if all.is_empty() && !files.is_empty() { Err(DAMAGED.into()) } else { Ok(all) }
}
/// The key of this folder, for all that goes in: the one of the first code that a key here belongs to. The same on every PC.
fn main_key(at: &Place, keys: &[Key]) -> R<Option<Key>> { Ok(codes(at)?.iter().find_map(|c| fits(c, keys)).map(|(k, _)| k)) }
/// The key of the papers here, by the first card that opens.
fn paper_key(at: &Place, keys: &[Key]) -> Option<Key> { at.ids().iter().find_map(|id| read_card(at, keys, id).ok()).map(|(_, k)| k) }
/// Papers or a code are here, and no key of this PC belongs to them: a new PC, a new Windows, a forgotten PIN or a restored folder.
fn foreign(at: &Place, keys: &[Key]) -> bool {
    match codes(at) {
        Ok(c) if !c.is_empty() => !c.iter().any(|c| fits(c, keys).is_some()),
        _ => !at.ids().is_empty() && paper_key(at, keys).is_none(),
    }
}

/// The code of this folder. When none is here yet it is made now, with the first key if there is none, and waits on this PC. Never
/// beside papers or a code of another key. The same code is shown until you have written it down, also after a lock.
fn code_for(at: &Place, h: &mut Held) -> R<String> {
    if let Some((_, code)) = codes(at)?.iter().find_map(|c| fits(c, &h.keys)) { return Ok(code); }
    if foreign(at, &h.keys) { return Err(NEEDS_CODE.into()); }
    let old = crate::notes::raw(&at.waits())?;
    let key = paper_key(at, &h.keys);
    if let Some((_, code)) = old.lines().filter_map(code_parts).find_map(|c| fits(&c, key.as_ref().map_or(&h.keys, std::slice::from_ref))) { return Ok(code); }
    let key = match key.or(h.keys.first().copied()) {
        Some(k) => k,
        None => { let k = lock::random::<32>()?; add_lines(at, &h.pin, &[k])?; h.keys.push(k); k }
    };
    let code = lock::new_code()?;
    write_atomic(&at.waits(), &format!("{}\n{}\n", old.trim(), code_line(&code, &key)?))?;
    Ok(code)
}

/// You know the last four signs, so the code is written down. Now it goes into the folder for every PC, and papers can go in.
fn keep_code(at: &Place, h: &mut Held, last: &str) -> R<()> {
    let (code, last) = (code_for(at, h)?, lock::clean(last));
    if last.len() != 4 || !lock::clean(&code).ends_with(&last) { return Err("Those are not the last four signs of the code. Look at what you wrote down.".into()); }
    if !codes(at)?.is_empty() { return Ok(()); }
    let text = crate::notes::raw(&at.waits())?;
    let line = text.lines().find(|l| code_parts(l).and_then(|c| fits(&c, &h.keys)).is_some_and(|(_, c)| c == code)).ok_or(DAMAGED)?;
    write_atomic(&at.code(), &format!("{line}\n"))
}

/// A code that was written down brings its key to this PC, beside the ones that are here.
fn use_code(at: &Place, h: &mut Held, code: &str) -> R<()> {
    let code = lock::typed(code).ok_or("The code has 20 letters and digits. Look at it again.")?;
    let here = codes(at);
    let mut all = here.clone().unwrap_or_default();
    all.extend(crate::notes::raw(&at.waits())?.lines().filter_map(code_parts));
    if all.is_empty() { here?; return Err("The key file of your documents is not in the Life OS folder. OneDrive may still bring it.".into()); }
    let key: Key = all.iter().find_map(|[salt, by_code, _]| lock::open(&crate::private::stretch(salt, &code), "key", by_code).ok()?.try_into().ok()).ok_or("That is not the code of these documents.")?;
    if h.keys.contains(&key) { return Err("This PC has the key of that code already. Type the code of the other PC.".into()); }
    add_lines(at, &h.pin, &[key])?;
    h.keys.push(key);
    Ok(())
}

// ---- What private.rs tells ----

/// The right PIN was typed.
pub(crate) fn unlocked(pin: &str) { let h = unlock_at(&Place::here(), pin); held(|x| *x = Some(h)); }
/// The PIN is about to become `new`; the old one was right a moment ago. It asks the file and not the memory: a lock in between
/// (Win+L) would leave the keys behind.
pub(crate) fn new_pin(old: &str, new: &str) -> R<()> { renew(&Place::here(), old, new) }
fn renew(at: &Place, old: &str, new: &str) -> R<()> {
    crate::notes::raw(&at.key())?; // a file that cannot be read now must not count as no keys
    add_lines(at, new, &unlock_at(at, old).keys)
}
/// The private photos lock, and so do these.
pub(crate) fn forget() { held(|x| *x = None); }

/// The keys, while the private photos are open.
fn keys() -> R<Held> {
    if !crate::private::is_open() { forget(); return Err(LOCKED.into()); }
    held(|x| x.clone()).ok_or(LOCKED.into())
}
/// Work on the keys themselves.
fn with_keys<T>(f: impl FnOnce(&Place, &mut Held) -> R<T>) -> R<T> {
    if !crate::private::is_open() { forget(); return Err(LOCKED.into()); }
    let _saving = saving();
    held(|x| f(&Place::here(), x.as_mut().ok_or(LOCKED)?))
}
/// The key that a new paper goes under. There is none before the code is written down.
fn key_for_new() -> R<Key> {
    let (at, h) = (Place::here(), keys()?);
    main_key(&at, &h.keys)?.ok_or(if foreign(&at, &h.keys) { NEEDS_CODE } else { WRITE_DOWN }.into())
}

// ---- The papers ----

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
struct Card {
    name: String,
    #[serde(default)] kind: String,
    /// The last day it counts, `YYYY-MM-DD`, or "".
    #[serde(default)] ends: String,
    /// `jpg`, `png`, `webp` or `pdf`, by what is in the file and not by its name.
    what: String,
    size: u64,
    #[serde(default)] added: String,
    /// A small picture, as a data address.
    #[serde(default)] small: String,
}

/// One paper as the page gets it. `from` is the day the bell starts to say that something ends.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Doc { pub id: String, pub name: String, pub kind: String, pub ends: String, pub from: String, pub what: String, pub size: u64, pub added: String, pub small: String, /** OneDrive made it, because two PCs changed one paper at once. */ pub copy: bool }

/// A passport takes long to renew, and many countries want half a year left on it.
const SLOW: &str = "Passport or ID";
fn from(kind: &str, ends: &str) -> String {
    day(ends).and_then(|d| d.checked_sub_months(Months::new(if kind == SLOW { 9 } else { 2 }))).map(|d| d.to_string()).unwrap_or_default()
}
fn day(s: &str) -> Option<NaiveDate> { NaiveDate::parse_from_str(s, "%Y-%m-%d").ok() }

fn put(p: &Path, bytes: &[u8]) -> R<()> { write_whole(p, |f| f.write_all(bytes).map_err(|e| e.to_string())).map_err(|_| "This could not be saved. Try it again.".to_string()) }
const GONE: &str = "That one is not there any more.";
/// A piece, opened by the first key that fits, and which key that was.
fn get(p: &Path, keys: &[Key], what: &str) -> R<(Vec<u8>, Key)> {
    let b = fs::read(p).map_err(|e| if p.is_file() { format!("This cannot be read right now. {}", e.kind()) } else { GONE.to_string() })?;
    keys.iter().find_map(|k| Some((lock::open(k, what, &b).ok()?, *k))).ok_or("This one does not open with a key of this PC.".into())
}

fn read_card(at: &Place, keys: &[Key], id: &str) -> R<(Card, Key)> {
    if !is_id(id) { return Err(GONE.into()); }
    let (text, key) = get(&at.card(id), keys, &format!("card {}", first(id)))?;
    Ok((serde_json::from_slice(&text).map_err(|_| "This one is damaged.")?, key))
}
fn write_card(at: &Place, key: &Key, id: &str, c: &Card) -> R<()> {
    put(&at.card(id), &lock::seal(key, &format!("card {}", first(id)), &serde_json::to_vec(c).map_err(|e| e.to_string())?)?)
}
fn read_paper(at: &Place, keys: &[Key], id: &str) -> R<(Vec<u8>, Key)> { get(&at.file(id), keys, &format!("file {}", first(id))) }

/// Every paper by name, how many do not open with a key of this PC, and how many miss a piece: the paper, or the card with its name.
fn list_at(at: &Place, keys: &[Key]) -> (Vec<Doc>, usize, usize) {
    let ids = at.ids();
    let mut alone: Vec<String> = at.named(".file").iter().map(|f| first(f).to_string()).filter(|f| !ids.iter().any(|i| first(i) == f)).collect();
    alone.sort();
    alone.dedup();
    let (mut v, mut shut, mut lost) = (vec![], 0, alone.len());
    for id in ids {
        let Ok((c, _)) = read_card(at, keys, &id) else { shut += 1; continue };
        if !at.file(&id).is_file() { lost += 1; }
        v.push(Doc { from: from(&c.kind, &c.ends), copy: first(&id) != id, id, name: c.name, kind: c.kind, ends: c.ends, what: c.what, size: c.size, added: c.added, small: c.small });
    }
    v.sort_by_cached_key(|d| (d.name.to_lowercase(), d.id.clone()));
    (v, shut, lost)
}

/// Puts every paper of another key under `main`, the deleted ones too. The paper goes first and its card last, so a card under `main`
/// says that all of it is. What does not open stays as it is, and the other key stays on this PC.
fn join(at: &Place, keys: &[Key], main: &Key) {
    let again = |p: &Path, what: &str, plain: &[u8]| -> R<()> {
        let sealed = lock::seal(main, what, plain)?;
        if lock::open(main, what, &sealed)? != plain { return Err(DAMAGED.into()); }
        put(p, &sealed)
    };
    for at in [at, &at.gone()] {
        for id in at.ids() {
            let (card, file) = (format!("card {}", first(&id)), format!("file {}", first(&id)));
            let Ok((text, k)) = get(&at.card(&id), keys, &card) else { continue };
            if k == *main { continue; }
            let Ok((paper, k)) = read_paper(at, keys, &id) else { continue };
            if k != *main && again(&at.file(&id), &file, &paper).is_err() { continue; }
            let _ = again(&at.card(&id), &card, &text);
        }
    }
}

/// What is in the file, by its first bytes.
fn what_is(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(&[0xff, 0xd8, 0xff]) { return Some("jpg"); }
    if b.starts_with(b"\x89PNG\r\n\x1a\n") { return Some("png"); }
    if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP") { return Some("webp"); }
    b[..b.len().min(1024)].windows(5).any(|w| w == b"%PDF-").then_some("pdf")
}

/// One line, no blanks round it, 80 letters at most.
fn tidy(name: &str) -> String {
    let s = name.split_whitespace().collect::<Vec<_>>().join(" ");
    s.chars().filter(|c| !c.is_control()).take(80).collect::<String>().trim().to_string()
}

fn add_at(at: &Place, key: &Key, from: &Path, today: &str) -> R<String> {
    if fs::metadata(from).is_ok_and(|m| m.len() > BIGGEST) { return Err("That file is too big. 50 MB is the most.".into()); }
    let bytes = fs::read(from).map_err(|e| format!("That file cannot be read right now. {}", e.kind()))?;
    let what = what_is(&bytes).ok_or("Only photos (JPG, PNG, WebP) and PDFs can go in.")?;
    let id: String = lock::random::<8>()?.iter().map(|b| format!("{b:02x}")).collect();
    let name = Some(tidy(&from.file_stem().unwrap_or_default().to_string_lossy())).filter(|n| !n.is_empty()).unwrap_or("Document".into());
    // The paper first: with its card it is there, without it nobody sees half of one.
    put(&at.file(&id), &lock::seal(key, &format!("file {id}"), &bytes)?)?;
    let card = Card { name, what: what.into(), size: bytes.len() as u64, added: today.into(), ..Card::default() };
    // Your own file is still where it was, so the half that is here is no loss, and it would be told as a paper that misses a piece.
    if let Err(e) = write_card(at, key, &id, &card) { let _ = fs::remove_file(at.file(&id)); return Err(e); }
    Ok(id)
}

fn set_at(at: &Place, keys: &[Key], id: &str, name: &str, kind: &str, ends: &str) -> R<()> {
    let (was, key) = read_card(at, keys, id)?;
    let name = tidy(name);
    if name.is_empty() { return Err("Give it a name.".into()); }
    if !ends.is_empty() && day(ends).is_none() { return Err("The end date does not read as a day.".into()); }
    let now = Card { name, kind: tidy(kind), ends: day(ends).map(|d| d.to_string()).unwrap_or_default(), ..was.clone() };
    if now == was { Ok(()) } else { write_card(at, &key, id, &now) }
}

/// Both pieces, still sealed, into `_gone` or back. The card goes last when it comes back, and first when it goes. A paper that a
/// second copy of the card needs as well is copied, so each of the two is whole.
fn move_at(at: &Place, id: &str, away: bool) -> R<()> {
    if !is_id(id) { return Err(GONE.into()); }
    let gone = at.gone();
    fs::create_dir_all(&gone.dir).map_err(|e| e.to_string())?;
    let (a, b) = if away { (at, &gone) } else { (&gone, at) };
    let (card, file) = (a.card(id), a.file(id));
    if !card.is_file() { return Err(GONE.into()); }
    if !away && b.card(id).is_file() { return Err("That one is back already.".into()); }
    let shared = a.ids().iter().any(|i| i != id && a.file(i) == file);
    let to = |p: &Path| b.dir.join(p.file_name().unwrap_or_default());
    let steps = if away { [&card, &file] } else { [&file, &card] };
    for (n, p) in steps.into_iter().enumerate() {
        // From now on its days in `_gone` count.
        if away && let Ok(f) = fs::File::options().write(true).open(p) { let _ = f.set_modified(SystemTime::now()); }
        if !p.is_file() || !away && to(p).is_file() { continue; }
        let done = if shared && *p == file { fs::copy(p, to(p)).map(|_| ()) } else { fs::rename(p, to(p)) };
        if let Err(e) = done {
            if n == 1 && !steps[0].is_file() { let _ = fs::rename(to(steps[0]), steps[0]); }
            return Err(format!("It could not be moved. {}", e.kind()));
        }
    }
    Ok(())
}

/// A deleted paper that can still come back, and for how many days.
#[derive(Serialize, Debug, PartialEq)]
pub struct Gone { pub id: String, pub name: String, pub left: u64 }
fn gone_at(at: &Place, keys: &[Key], now: SystemTime) -> Vec<Gone> {
    let gone = at.gone();
    list_at(&gone, keys).0.into_iter().map(|d| {
        let age = fs::metadata(gone.card(&d.id)).and_then(|m| m.modified()).ok().and_then(|t| now.duration_since(t).ok()).unwrap_or_default();
        Gone { left: (GONE_DAYS * 86_400).saturating_sub(age.as_secs()).div_ceil(86_400), id: d.id, name: d.name }
    }).collect()
}

/// What was deleted a week ago goes to the bin of Windows, sealed as it is.
fn sweep(at: &Place, now: SystemTime) {
    for e in fs::read_dir(at.gone().dir).into_iter().flatten().flatten() {
        let old = e.metadata().and_then(|m| m.modified()).is_ok_and(|t| now.duration_since(t).is_ok_and(|d| d > Duration::from_secs(GONE_DAYS * 86_400)));
        if old { let _ = crate::recycle::to_windows_bin(&e.path()); }
    }
}

// ---- The bell ----

/// The days of one paper and no more: from when to say it, and its last day.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Due { pub from: String, pub ends: String }

/// `all` is false while some papers cannot be read: the days that were known stay as well then.
fn keep_due(at: &Place, list: &[Doc], all: bool) -> R<()> {
    let mut v: Vec<Due> = list.iter().filter(|d| !d.ends.is_empty()).map(|d| Due { from: d.from.clone(), ends: d.ends.clone() }).collect();
    if !all { for d in read_due(at) { if !v.contains(&d) { v.push(d); } } }
    v.sort_by(|a, b| (&a.ends, &a.from).cmp(&(&b.ends, &b.from))); // the order of the names would say something too
    write_due(at, &v)
}
fn write_due(at: &Place, v: &[Due]) -> R<()> {
    let new = serde_json::to_vec(v).map_err(|e| e.to_string())?;
    if read_due(at) == v { return Ok(()); }
    put(&at.due(), &crate::calendar::dpapi(&new, true)?)
}
fn read_due(at: &Place) -> Vec<Due> {
    fs::read(at.due()).ok().and_then(|b| crate::calendar::dpapi(&b, false).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
/// The days that count now: from the day of the reminder until a month after the end.
fn due_now(all: Vec<Due>, today: NaiveDate) -> Vec<Due> {
    all.into_iter().filter(|d| day(&d.from).is_some_and(|f| f <= today) && day(&d.ends).is_some_and(|e| today <= e + Days::new(30))).collect()
}

// ---- The commands, for the window on the laptop only (link/table.rs refuses each of them) ----

#[derive(Serialize)]
pub struct State { pub has_pin: bool, pub open: bool, /** The papers here were locked on another PC, or with a PIN that is gone. */ pub needs_code: bool, /** The code is written down, so papers can go in. */ pub kept: bool }

#[tauri::command(async)]
pub fn documents_state() -> State {
    let (p, at) = (crate::private::private_state(), Place::here());
    let Some(h) = held(|x| x.clone()).filter(|_| p.open) else { return State { has_pin: p.has_pin, open: p.open, needs_code: false, kept: false } };
    State { has_pin: p.has_pin, open: true, needs_code: foreign(&at, &h.keys), kept: main_key(&at, &h.keys).is_ok_and(|k| k.is_some()) }
}

#[derive(Serialize)]
pub struct List { pub list: Vec<Doc>, /** So many do not open with a key of this PC. */ pub shut: usize, /** So many miss a piece. */ pub lost: usize, pub gone: Vec<Gone> }

#[tauri::command(async)]
pub fn documents_list() -> R<List> {
    let (at, h) = (Place::here(), keys()?);
    if foreign(&at, &h.keys) { return Err(NEEDS_CODE.into()); }
    let _saving = saving();
    sweep(&at, SystemTime::now());
    if h.keys.len() > 1 && let Ok(Some(main)) = main_key(&at, &h.keys) { join(&at, &h.keys, &main); }
    Ok(look(&at, &h))
}
/// Reads all of it, and keeps the days for the bell.
fn look(at: &Place, h: &Held) -> List {
    let (list, shut, lost) = list_at(at, &h.keys);
    let _ = keep_due(at, &list, shut + lost == 0);
    List { list, shut, lost, gone: gone_at(at, &h.keys, SystemTime::now()) }
}

/// Opens the file picker and locks a copy of what is picked. The files themselves stay where they are. Gives the ids of the new ones.
#[tauri::command(async)]
pub fn documents_add(window: tauri::WebviewWindow) -> R<Vec<String>> {
    key_for_new()?;
    let files = crate::picker::pick(&window, crate::picker::Pick { folders: false, many: true, title: "Choose photos or PDFs of your papers", types: &["jpg", "jpeg", "png", "webp", "pdf"] })?;
    if files.is_empty() { return Ok(vec![]); }
    add_all(&files)
}
fn add_all(files: &[PathBuf]) -> R<Vec<String>> {
    let (at, key) = (Place::here(), key_for_new()?);
    let _saving = saving();
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let (mut ids, mut wrong) = (vec![], None);
    for f in files { match add_at(&at, &key, f, &today) { Ok(id) => ids.push(id), Err(e) => wrong = Some(e) } }
    match wrong { Some(e) if ids.is_empty() => Err(e), _ => Ok(ids) }
}

/// It also works in the moment after a lock (private.rs, `shut`): the last word you typed is saved, and nothing is read out.
/// What is not given stays as it is.
#[tauri::command(async)]
pub fn documents_set(id: String, name: Option<String>, kind: Option<String>, ends: Option<String>) -> R<()> {
    let h = held(|x| x.clone()).ok_or(LOCKED)?;
    let _saving = saving();
    let at = Place::here();
    let was = read_card(&at, &h.keys, &id)?.0;
    set_at(&at, &h.keys, &id, &name.unwrap_or(was.name), &kind.unwrap_or(was.kind), &ends.unwrap_or(was.ends))?;
    look(&at, &h);
    Ok(())
}

/// The small picture the page made. It is locked into the card.
#[tauri::command(async)]
pub fn documents_small(id: String, small: String) -> R<()> {
    let h = keys()?;
    let ok = small.strip_prefix("data:image/jpeg;base64,").is_some_and(|b| b.len() < 400_000 && STANDARD.decode(b).is_ok_and(|b| what_is(&b) == Some("jpg")));
    if !ok { return Err("That is no small picture".into()); }
    let _saving = saving();
    let at = Place::here();
    let (c, key) = read_card(&at, &h.keys, &id)?;
    write_card(&at, &key, &id, &Card { small, ..c })
}

fn whole(id: &str) -> R<(Card, Vec<u8>)> {
    let (at, h) = (Place::here(), keys()?);
    Ok((read_card(&at, &h.keys, id)?.0, read_paper(&at, &h.keys, id)?.0))
}

/// The photo itself, or page `page` of a PDF as a picture. It goes to the page from memory, and no file is made.
#[tauri::command(async)]
pub fn documents_picture(id: String, page: u32, width: u32) -> R<tauri::ipc::Response> {
    let (c, bytes) = whole(&id)?;
    Ok(tauri::ipc::Response::new(if c.what == "pdf" { pdf::page(&bytes, page, width)? } else { bytes }))
}

#[tauri::command(async)]
pub fn documents_pages(id: String) -> R<u32> { let (c, bytes) = whole(&id)?; if c.what == "pdf" { pdf::pages(&bytes) } else { Ok(1) } }

/// An open copy in Downloads, for a form or an email. Only this press makes one.
#[tauri::command(async)]
pub fn documents_copy_out(id: String) -> R<()> {
    let (c, bytes) = whole(&id)?;
    let dir = crate::tasks::known(&windows::Win32::UI::Shell::FOLDERID_Downloads).ok_or("Windows names no Downloads folder")?;
    let stem = Some(crate::plan::file_stem(&c.name)).filter(|s| !s.is_empty() && !hidden(s)).unwrap_or("Document".into());
    put(&crate::library::free_name(&dir, &format!("{stem}.{}", c.what)), &bytes)
}

/// The days of the bell from before a delete, for an Undo that comes when all is locked again.
static BEFORE: Mutex<Option<Vec<Due>>> = Mutex::new(None);

#[tauri::command(async)]
pub fn documents_delete(id: String) -> R<()> {
    let h = keys()?;
    let _saving = saving();
    let at = Place::here();
    let before = read_due(&at);
    move_at(&at, &id, true)?;
    *BEFORE.lock().unwrap_or_else(|e| e.into_inner()) = Some(before);
    look(&at, &h);
    Ok(())
}

/// Undo of a delete, or "Bring back" within the 7 days. It needs no PIN: two sealed files go back to their place, and nothing is opened.
#[tauri::command(async)]
pub fn documents_undelete(id: String) -> R<()> {
    let _saving = saving();
    let at = Place::here();
    move_at(&at, &id, false)?;
    let before = BEFORE.lock().unwrap_or_else(|e| e.into_inner()).take();
    match (keys(), before) { (Ok(h), _) => { look(&at, &h); Ok(()) } (_, Some(b)) => write_due(&at, &b), _ => Ok(()) }
}

/// The code to write down. The first time it makes one, with the first key: before a paper goes in, you have it.
#[tauri::command(async)]
pub fn documents_code() -> R<String> { with_keys(code_for) }

/// The last four signs of the code, as you read them from your paper. From now on papers can go in.
#[tauri::command(async)]
pub fn documents_code_kept(last: String) -> R<()> { with_keys(|at, h| keep_code(at, h, &last)) }

/// The code as a text file, in a folder you pick. None when you cancel, true when that folder is in OneDrive, beside the papers.
#[tauri::command(async)]
pub fn documents_code_save(window: tauri::WebviewWindow) -> R<Option<bool>> {
    keys()?;
    let picked = crate::picker::pick(&window, crate::picker::Pick { folders: true, many: false, title: "Where should the code go? A USB stick is a good place", types: &[] })?;
    let Some(dir) = picked.into_iter().next() else { return Ok(None) };
    save_code(&dir, &crate::notes::root(), &with_keys(code_for)?)?;
    Ok(Some(dir.starts_with(crate::library::onedrive())))
}
/// Never inside the Life OS folder: Search and Jarvis read the text files there.
fn save_code(dir: &Path, life: &Path, code: &str) -> R<()> {
    let low = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    if low(dir).starts_with(low(life)) { return Err("Pick a folder outside the Life OS folder.".into()); }
    put(&crate::library::free_name(dir, "Life OS documents code.txt"), format!("The code of your documents in Life OS:\r\n\r\n{code}\r\n\r\nA new PC or a new Windows needs this code. The PIN alone is not enough.\r\nKeep it away from the PC.\r\n").as_bytes())
}

/// The code from the other PC opens the documents here from now on, with this PC's PIN.
#[tauri::command(async)]
pub fn documents_code_use(code: String) -> R<()> { with_keys(|at, h| use_code(at, h, &code)) }

/// For the bell, also while all is locked: days, and nothing about which paper.
#[tauri::command(async)]
pub fn documents_due() -> Vec<Due> { due_now(read_due(&Place::here()), chrono::Local::now().date_naive()) }

/// While the papers are on the screen, a screenshot, a clip and a shared screen show the window black.
#[tauri::command]
pub fn documents_screen(window: tauri::WebviewWindow, on: bool) { let _ = window.set_content_protected(on); }

#[cfg(test)]
mod tests;
