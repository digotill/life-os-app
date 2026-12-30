//! Documents: photos and PDFs of important papers, an album in Photos that only the PIN of the private photos opens.
//!
//! - `_documents\<id>.card` is the name, the kind, the last day and the small picture of one, as JSON. `<id>.file` is the paper itself,
//!   byte for byte. Once the rescue file is saved both are locked, as `<id>.card.age` and `<id>.file.age` (vault.rs). Until then the PIN
//!   keeps the page shut, not the files.
//! - `documents.due`, beside the file of the PIN and not in OneDrive, holds days and nothing else: the bell knows them while all is locked.
//! - The id is made up and the paper has no `.jpg` or `.pdf` behind its name. So the photo apps of Windows, OneDrive and a phone do
//!   not take it for a picture and show it among the others.
//! - Up to 18.1 both files were encrypted. Such a card does not read as JSON: it is never locked again, only counted, said on the page, and left as it is.
//!
//! Nothing outside this folder reads any of it (tests/documents.test.mjs): not Search, Ask, For you, Jarvis or another call to a
//! model, no log and no phone. An error here never says a name.

pub(crate) mod pdf;

use crate::notes::{hidden, saving};
use crate::vault::{self, disk, there};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::{Days, Months, NaiveDate};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, SystemTime};

type R<T> = Result<T, String>;

const LOCKED: &str = "Locked. Enter the PIN.";
/// What was deleted waits this long for Undo and second thoughts.
const GONE_DAYS: u64 = 7;
const BIGGEST: u64 = 50 << 20;

/// Where the pieces are.
struct Place { dir: PathBuf }
impl Place {
    fn here() -> Self { Place { dir: crate::notes::root().join("_documents") } }
    fn card(&self, id: &str) -> PathBuf { self.dir.join(format!("{id}.card")) }
    /// The paper of a card. A second copy of a card shares it, unless OneDrive made a copy of the paper as well.
    fn file(&self, id: &str) -> PathBuf {
        let own = self.dir.join(format!("{id}.file"));
        if there(&own) { own } else { self.dir.join(format!("{}.file", first(id))) }
    }
    /// The deleted ones, in the same order as here.
    fn gone(&self) -> Place { Place { dir: self.dir.join("_gone") } }
    fn ids(&self) -> Vec<String> { self.named(".card") }
    fn named(&self, end: &str) -> Vec<String> {
        fs::read_dir(&self.dir).into_iter().flatten().flatten()
            .filter_map(|e| { let n = e.file_name().to_string_lossy().into_owned(); n.strip_suffix(".age").unwrap_or(&n).strip_suffix(end).filter(|i| is_id(i)).map(String::from) })
            .collect::<std::collections::BTreeSet<_>>().into_iter().collect()
    }
}
/// 16 made-up signs. In a second copy that OneDrive made, the name of a PC stands behind them: `0123456789abcdef-LAPTOP`.
fn is_id(s: &str) -> bool {
    let (id, pc) = s.split_at_checked(16).unwrap_or((s, ""));
    id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        && (pc.is_empty() || pc.len() <= 80 && pc.starts_with(['-', '_', ' ', '(']) && pc.chars().all(|c| c.is_alphanumeric() || "-_ ()".contains(c)))
}
/// The id without the name of a PC.
fn first(id: &str) -> &str { id.get(..16).unwrap_or(id) }

/// The health check, which moves files to the bin, leaves this folder alone.
pub(crate) fn owns(p: &Path) -> bool { p.components().any(|c| c.as_os_str().to_string_lossy().to_lowercase().starts_with("_documents")) }

/// How large each paper is, the deleted ones too. The bin of the PC (pc/bin) keeps files of these sizes shut: the photo a paper came
/// from has a name that tells. It works while all is locked.
pub(crate) fn dir() -> PathBuf { Place::here().dir }
pub(crate) fn sizes() -> std::collections::HashSet<u64> { sizes_at(&Place::here()) }
fn sizes_at(at: &Place) -> std::collections::HashSet<u64> {
    [&at.dir, &at.gone().dir].into_iter().flat_map(|d| { let p = Place { dir: d.clone() }; p.named(".file").into_iter().map(move |id| p.dir.join(format!("{id}.file"))) }).filter_map(|p| vault::len(&p).filter(|n| *n > 0)).collect()
}

// ---- What private.rs tells ----

/// The right PIN was typed, and `forget` was not called since. That comes a moment after a lock, so the last word you typed is saved.
static MAY_SAVE: AtomicBool = AtomicBool::new(false);
pub(crate) fn unlocked() { MAY_SAVE.store(true, Relaxed); }
pub(crate) fn forget() { MAY_SAVE.store(false, Relaxed); vault::forget(); }

fn need_open() -> R<()> { if crate::private::is_open() { Ok(()) } else { forget(); Err(LOCKED.into()) } }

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
fn day(s: &str) -> Option<NaiveDate> { NaiveDate::parse_from_str(s, "%Y-%m-%d").ok().filter(crate::notes::real) }

fn put(p: &Path, bytes: &[u8]) -> R<()> { vault::write(p, bytes).map_err(|_| "This could not be saved. Try it again.".to_string()) }
const GONE: &str = "That one is not there any more.";
fn get(p: &Path) -> R<Vec<u8>> { vault::read(p).map_err(|e| if there(p) { format!("This cannot be read right now. {}", e.kind()) } else { GONE.to_string() }) }

fn read_card(at: &Place, id: &str) -> R<Card> {
    if !is_id(id) { return Err(GONE.into()); }
    serde_json::from_slice(&get(&at.card(id))?).map_err(|_| "This one cannot be read.".into())
}
fn write_card(at: &Place, id: &str, c: &Card) -> R<()> { put(&at.card(id), &serde_json::to_vec(c).map_err(|e| e.to_string())?) }

/// Every paper by name, how many cards cannot be read, such as an encrypted one, and how many miss a piece: the paper, or the card with its name.
fn list_at(at: &Place) -> (Vec<Doc>, usize, usize) {
    let ids = at.ids();
    let mut alone: Vec<String> = at.named(".file").iter().map(|f| first(f).to_string()).filter(|f| !ids.iter().any(|i| first(i) == f)).collect();
    alone.sort();
    alone.dedup();
    let (mut v, mut shut, mut lost) = (vec![], 0, alone.len());
    for id in ids {
        let Ok(c) = read_card(at, &id) else { shut += 1; continue };
        if !there(&at.file(&id)) { lost += 1; }
        v.push(Doc { from: from(&c.kind, &c.ends), copy: first(&id) != id, id, name: c.name, kind: c.kind, ends: c.ends, what: c.what, size: c.size, added: c.added, small: c.small });
    }
    v.sort_by_cached_key(|d| (d.name.to_lowercase(), d.id.clone()));
    (v, shut, lost)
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

fn add_at(at: &Place, from: &Path, today: &str) -> R<String> {
    if fs::metadata(from).is_ok_and(|m| m.len() > BIGGEST) { return Err("That file is too big. 50 MB is the most.".into()); }
    let bytes = fs::read(from).map_err(|e| format!("That file cannot be read right now. {}", e.kind()))?;
    let what = what_is(&bytes).ok_or("Only photos (JPG, PNG, WebP) and PDFs can go in.")?;
    let mut made = [0u8; 8];
    getrandom::fill(&mut made).map_err(|e| e.to_string())?;
    let id: String = made.iter().map(|b| format!("{b:02x}")).collect();
    let name = Some(tidy(&from.file_stem().unwrap_or_default().to_string_lossy())).filter(|n| !n.is_empty()).unwrap_or("Document".into());
    // The paper first: with its card it is there, without it nobody sees half of one.
    put(&at.file(&id), &bytes)?;
    let card = Card { name, what: what.into(), size: bytes.len() as u64, added: today.into(), ..Card::default() };
    // Your own file is still where it was, so the half that is here is no loss, and it would be told as a paper that misses a piece.
    if let Err(e) = write_card(at, &id, &card) { let _ = fs::remove_file(disk(&at.file(&id))); return Err(e); }
    Ok(id)
}

fn set_at(at: &Place, id: &str, name: &str, kind: &str, ends: &str) -> R<()> {
    let was = read_card(at, id)?;
    let name = tidy(name);
    if name.is_empty() { return Err("Give it a name.".into()); }
    if !ends.is_empty() && day(ends).is_none() { return Err("The end date does not read as a day.".into()); }
    let now = Card { name, kind: tidy(kind), ends: day(ends).map(|d| d.to_string()).unwrap_or_default(), ..was.clone() };
    if now == was { Ok(()) } else { write_card(at, id, &now) }
}

/// Both pieces into `_gone` or back. The card goes last when it comes back, and first when it goes. A paper that a
/// second copy of the card needs as well is copied, so each of the two is whole.
fn move_at(at: &Place, id: &str, away: bool) -> R<()> {
    if !is_id(id) { return Err(GONE.into()); }
    let gone = at.gone();
    fs::create_dir_all(&gone.dir).map_err(|e| e.to_string())?;
    let (a, b) = if away { (at, &gone) } else { (&gone, at) };
    let (card, file) = (a.card(id), a.file(id));
    if !there(&card) { return Err(GONE.into()); }
    if !away && there(&b.card(id)) { return Err("That one is back already.".into()); }
    let shared = a.ids().iter().any(|i| i != id && a.file(i) == file);
    let to = |p: &Path| b.dir.join(p.file_name().unwrap_or_default());
    let (card, file) = (disk(&card), disk(&file)); // locked ones move as they are, without the PIN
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
fn gone_at(at: &Place, now: SystemTime) -> Vec<Gone> {
    let gone = at.gone();
    list_at(&gone).0.into_iter().map(|d| {
        let age = fs::metadata(disk(&gone.card(&d.id))).and_then(|m| m.modified()).ok().and_then(|t| now.duration_since(t).ok()).unwrap_or_default();
        Gone { left: (GONE_DAYS * 86_400).saturating_sub(age.as_secs()).div_ceil(86_400), id: d.id, name: d.name }
    }).collect()
}

/// What was deleted a week ago goes to the bin of Windows, the card with its paper. One that cannot be read stays.
fn sweep(at: &Place, now: SystemTime) {
    let gone = at.gone();
    let old = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| now.duration_since(t).is_ok_and(|d| d > Duration::from_secs(GONE_DAYS * 86_400)));
    for id in gone.ids().into_iter().filter(|id| read_card(&gone, id).is_ok() && old(&disk(&gone.card(id)))) {
        let (card, file) = (gone.card(&id), gone.file(&id));
        // A second copy of a card may need the paper still.
        if !gone.ids().iter().any(|i| *i != id && gone.file(i) == file) { let _ = crate::recycle::to_windows_bin(&disk(&file)); }
        let _ = crate::recycle::to_windows_bin(&disk(&card));
    }
}

// ---- The bell ----

/// The days of one paper and no more: from when to say it, and its last day.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Due { pub from: String, pub ends: String }

/// In the order of the days: the order of the names would say something too.
fn read_due(at: &Place) -> Vec<Due> {
    let mut v: Vec<Due> = list_at(at).0.into_iter().filter(|d| !d.ends.is_empty()).map(|d| Due { from: d.from, ends: d.ends }).collect();
    v.sort_by(|a, b| (&a.ends, &a.from).cmp(&(&b.ends, &b.from)));
    v
}
fn due_file() -> PathBuf { let k = crate::private::key_file(); k.with_file_name(k.file_name().unwrap_or_default().to_string_lossy().replace("private", "documents")).with_extension("due") }
/// While the cards can be read their days are kept for the bell. While they are locked it gets those.
fn days(at: &Place, kept: &Path) -> Vec<Due> {
    let locked = at.ids().iter().any(|id| !at.card(id).is_file());
    if locked && !vault::is_open() {
        return crate::notes::raw(kept).unwrap_or_default().lines().filter_map(|l| l.split_once(' ')).filter(|(f, e)| day(f).is_some() && day(e).is_some()).map(|(f, e)| Due { from: f.into(), ends: e.into() }).collect();
    }
    let all = read_due(at);
    let text: String = all.iter().map(|d| format!("{} {}\n", d.from, d.ends)).collect();
    if locked && crate::notes::raw(kept).is_ok_and(|t| t != text) { let _ = crate::notes::write_atomic(kept, &text); }
    all
}
fn keep_days(at: &Place) { days(at, &due_file()); }

// ---- The lock ----

/// The papers and cards that are still open. What 18.1 encrypted is not among them: it stays as it is.
fn open_ones(at: &Place) -> Vec<PathBuf> {
    [Place { dir: at.dir.clone() }, at.gone()].iter().flat_map(|p| {
        let cards = p.named(".card").into_iter().map(|i| p.dir.join(format!("{i}.card"))).filter(|c| fs::read(c).is_ok_and(|b| serde_json::from_slice::<Card>(&b).is_ok()));
        let files = p.named(".file").into_iter().map(|i| p.dir.join(format!("{i}.file"))).filter(|f| { let mut b = vec![]; fs::File::open(f).is_ok_and(|f| std::io::Read::read_to_end(&mut std::io::Read::take(f, 1024), &mut b).is_ok()) && what_is(&b).is_some() });
        files.chain(cards).collect::<Vec<_>>()
    }).collect()
}
pub(crate) fn still_open() -> usize { open_ones(&Place::here()).len() }
pub(crate) fn lock_all() { let at = Place::here(); lock_all_at(&at); if vault::is_open() { keep_days(&at); } }
/// Each paper gets its locked copy, which is read back, then the open one goes (`vault::write`). One that cannot is asked again in the next round.
fn lock_all_at(at: &Place) {
    if !vault::on() { return; }
    for p in open_ones(at) {
        let _saving = saving();
        let when = fs::metadata(&p).and_then(|m| m.modified()).ok();
        // A locked one beside it is newer or the same: what is written goes there first, and the open one goes after that.
        if there(&p) && vault::sealed(&p).is_file() { if vault::is_open() && vault::len(&p).is_some() { settle(&p); } continue; }
        if let Ok(b) = fs::read(&p) && vault::write(&p, &b).is_ok() && let (Some(t), Ok(f)) = (when, fs::File::options().write(true).open(disk(&p))) { let _ = f.set_modified(t); } // its days in `_gone` go on
    }
}
/// Both are there. The locked one opens, so the open one goes, into the bin of Windows when it is not the same.
fn settle(p: &Path) {
    let Some(shut) = vault::read_locked(p) else { return };
    if fs::read(p).is_ok_and(|b| b == shut) { let _ = fs::remove_file(p); } else { let _ = crate::recycle::to_windows_bin(p); }
}

/// The days that count now: from the day of the reminder until a month after the end.
fn due_now(all: Vec<Due>, today: NaiveDate) -> Vec<Due> {
    all.into_iter().filter(|d| day(&d.from).is_some_and(|f| f <= today) && day(&d.ends).is_some_and(|e| today <= e + Days::new(30))).collect()
}

// ---- The commands, for the window on the laptop only (link/table.rs refuses each of them) ----

#[derive(Serialize)]
pub struct List { pub list: Vec<Doc>, /** So many cards cannot be read: encrypted by an older Life OS, locked with another key, or damaged. */ pub shut: usize, /** So many miss a piece. */ pub lost: usize, pub gone: Vec<Gone> }

#[tauri::command(async)]
pub fn documents_list() -> R<List> {
    need_open()?;
    let _saving = saving();
    let at = Place::here();
    sweep(&at, SystemTime::now());
    keep_days(&at);
    let (list, shut, lost) = list_at(&at);
    Ok(List { list, shut, lost, gone: gone_at(&at, SystemTime::now()) })
}

/// Opens the file picker and puts a copy of what is picked in here. The files themselves stay where they are. Gives the ids of the new ones.
#[tauri::command(async)]
pub fn documents_add(window: tauri::WebviewWindow) -> R<Vec<String>> {
    need_open()?;
    let files = crate::picker::pick(&window, crate::picker::Pick { folders: false, many: true, title: "Choose photos or PDFs of your papers", types: &["jpg", "jpeg", "png", "webp", "pdf"] })?;
    if files.is_empty() { return Ok(vec![]); }
    add_all(&files)
}
fn add_all(files: &[PathBuf]) -> R<Vec<String>> {
    need_open()?;
    let _saving = saving();
    let at = Place::here();
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let (mut ids, mut wrong) = (vec![], None);
    for f in files { match add_at(&at, f, &today) { Ok(id) => ids.push(id), Err(e) => wrong = Some(e) } }
    keep_days(&at);
    match wrong { Some(e) if ids.is_empty() => Err(e), _ => Ok(ids) }
}

/// It also works in the moment after a lock (private.rs, `shut`): the last word you typed is saved, and nothing is read out.
/// What is not given stays as it is.
#[tauri::command(async)]
pub fn documents_set(id: String, name: Option<String>, kind: Option<String>, ends: Option<String>) -> R<()> {
    if !MAY_SAVE.load(Relaxed) { return Err(LOCKED.into()); }
    let _saving = saving();
    let at = Place::here();
    let was = read_card(&at, &id)?;
    set_at(&at, &id, &name.unwrap_or(was.name), &kind.unwrap_or(was.kind), &ends.unwrap_or(was.ends))?;
    keep_days(&at);
    Ok(())
}

/// The small picture the page made. It goes into the card.
#[tauri::command(async)]
pub fn documents_small(id: String, small: String) -> R<()> {
    need_open()?;
    let ok = small.strip_prefix("data:image/jpeg;base64,").is_some_and(|b| b.len() < 400_000 && STANDARD.decode(b).is_ok_and(|b| what_is(&b) == Some("jpg")));
    if !ok { return Err("That is no small picture".into()); }
    let _saving = saving();
    let at = Place::here();
    let c = read_card(&at, &id)?;
    write_card(&at, &id, &Card { small, ..c })
}

fn whole(id: &str) -> R<(Card, Vec<u8>)> {
    need_open()?;
    let at = Place::here();
    Ok((read_card(&at, id)?, get(&at.file(id))?))
}

/// The photo itself, or page `page` of a PDF as a picture. It goes to the page from memory, and no file is made.
#[tauri::command(async)]
pub fn documents_picture(id: String, page: u32, width: u32) -> R<tauri::ipc::Response> {
    let (c, bytes) = whole(&id)?;
    Ok(tauri::ipc::Response::new(if c.what == "pdf" { pdf::page(&bytes, page, width)? } else { bytes }))
}

#[tauri::command(async)]
pub fn documents_pages(id: String) -> R<u32> { let (c, bytes) = whole(&id)?; if c.what == "pdf" { pdf::pages(&bytes) } else { Ok(1) } }

/// A copy in Downloads with its name, for a form or an email. Only this press makes one.
#[tauri::command(async)]
pub fn documents_copy_out(id: String) -> R<()> {
    let (c, bytes) = whole(&id)?;
    let dir = crate::tasks::known(&windows::Win32::UI::Shell::FOLDERID_Downloads).ok_or("Windows names no Downloads folder")?;
    let stem = Some(crate::plan::file_stem(&c.name)).filter(|s| !s.is_empty() && !hidden(s)).unwrap_or("Document".into());
    put(&crate::library::free_name(&dir, &format!("{stem}.{}", c.what)), &bytes)
}

#[tauri::command(async)]
pub fn documents_delete(id: String) -> R<()> { need_open()?; let _saving = saving(); move_at(&Place::here(), &id, true)?; keep_days(&Place::here()); Ok(()) }

/// Undo of a delete, or "Bring back" within the 7 days. It needs no PIN: two files go back to their place, and nothing is opened.
#[tauri::command(async)]
pub fn documents_undelete(id: String) -> R<()> { let _saving = saving(); move_at(&Place::here(), &id, false) }

/// For the bell, also while all is locked: days, and nothing about which paper.
#[tauri::command(async)]
pub fn documents_due() -> Vec<Due> { due_now(days(&Place::here(), &due_file()), chrono::Local::now().date_naive()) }

/// While the papers are on the screen, a screenshot, a clip and a shared screen show the window black.
#[tauri::command]
pub fn documents_screen(window: tauri::WebviewWindow, on: bool) { let _ = window.set_content_protected(on); }

#[cfg(test)]
mod tests;
