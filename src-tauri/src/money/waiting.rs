//! The files of a bank that the user downloaded: statements (PDF) and lists of payments (CSV) in Downloads and in `01_Personal\Money`.
//! The page reads them and offers the payments that Money lacks (src/lib/money/waiting.ts). A file is only read: it is never moved,
//! changed or deleted. What the page found is kept in `%LOCALAPPDATA%\LifeOSDesktop\statements.json`, so each file is looked at once.
//! No command here is on the list for the phone (link/table.rs).

use super::R;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, sync::Mutex};

pub(super) const LARGEST: u64 = 10 << 20;

/// `state`: `in`, Money has its payments, or `out`, not wanted. `account`: what the statement calls its account.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Look { pub account: String, pub state: String }
type Looks = BTreeMap<String, Look>;
#[derive(Serialize, Debug, PartialEq)]
pub struct Waiting { /// the files nobody looked at yet
    pub files: Vec<BankFile>, pub looks: Looks, /// nothing was ever looked at here
    pub first: bool }
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct BankFile { /// name and size: the same after it moved from Downloads into the Money folder
    pub id: String, pub name: String }

/// `2026-12-16_Statement (1).pdf`, `TransHist.csv`. Any other name is not opened.
pub(super) fn bank_name(name: &str) -> bool {
    let n = name.to_lowercase();
    match n.rsplit_once('.') {
        Some((stem, "pdf")) => stem.contains("statement"),
        Some((stem, "csv")) => ["statement", "trans", "harbour"].iter().any(|w| stem.contains(w)),
        _ => false,
    }
}

pub(super) fn found(folders: &[PathBuf], fits: &dyn Fn(&str) -> bool) -> Vec<(BankFile, PathBuf)> {
    let mut out: Vec<(BankFile, PathBuf)> = vec![];
    for d in folders {
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            let (name, Ok(m)) = (e.file_name().to_string_lossy().into_owned(), e.metadata()) else { continue };
            let id = format!("{name}|{}", m.len());
            if m.is_file() && m.len() > 0 && m.len() <= LARGEST && fits(&name) && out.iter().all(|(f, _)| f.id != id) { out.push((BankFile { id, name }, e.path())); }
        }
    }
    out.sort_by(|a, b| a.0.name.cmp(&b.0.name));
    out
}

/// A folder and the folders in it.
pub(super) fn inside(d: &Path) -> Vec<PathBuf> {
    let deeper = fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir());
    [d.to_path_buf()].into_iter().chain(deeper).collect()
}
/// Downloads itself, and the Money folder with the folders in it.
fn folders() -> Vec<PathBuf> { [crate::review::downloads()].into_iter().chain(inside(&crate::library::onedrive().join(r"01_Personal\Money"))).collect() }
fn book() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\statements.json") }

/// None when there is no book yet. One that cannot be read is an error: as an empty one it would offer old files again.
fn looks_in(p: &Path) -> R<Option<Looks>> {
    if !p.exists() { return Ok(None); }
    serde_json::from_str(&crate::notes::read(p)?).map(Some).map_err(|_| "statements.json cannot be read".into())
}

fn waiting_in(folders: &[PathBuf], book: &Path) -> R<Waiting> {
    let looks = looks_in(book)?;
    let first = looks.is_none();
    let looks = looks.unwrap_or_default();
    Ok(Waiting { files: found(folders, &bank_name).into_iter().map(|(f, _)| f).filter(|f| !looks.contains_key(&f.id)).collect(), looks, first })
}

fn said_in(book: &Path, more: Looks) -> R<()> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = looks_in(book)?.unwrap_or_default();
    all.extend(more);
    if let Some(d) = book.parent() { fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    crate::notes::write_atomic(book, &serde_json::to_string(&all).map_err(|e| e.to_string())?)
}

#[tauri::command(async)]
pub fn money_waiting() -> R<Waiting> { waiting_in(&folders(), &book()) }

/// What is in one of them, as base64. Only a file that `money_waiting` can name.
#[tauri::command(async)]
pub fn money_waiting_read(id: String) -> R<String> {
    let (_, p) = found(&folders(), &bank_name).into_iter().find(|(f, _)| f.id == id).ok_or("This file is not there any more.")?;
    Ok(base64::engine::general_purpose::STANDARD.encode(fs::read(p).map_err(|e| e.to_string())?))
}

#[tauri::command(async)]
pub fn money_waiting_said(looks: Looks) -> R<()> { said_in(&book(), looks) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bank_files_are_offered_once_and_never_touched() {
        let d = std::env::temp_dir().join(format!("lifeos-waiting-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let (down, money) = (d.join("Downloads"), d.join("Money"));
        for p in [&down, &money] { fs::create_dir_all(p).unwrap(); }
        for n in ["2026-12-16_Statement (1).pdf", "TransHist.csv", "holiday.pdf", "people.csv", "statement.docx"] { fs::write(down.join(n), n).unwrap(); }
        fs::write(down.join("empty statement.pdf"), "").unwrap();
        fs::write(money.join("TransHist.csv"), "TransHist.csv").unwrap(); // the same one, copied
        let (all, book) = ([down.clone(), money, d.join("gone")], d.join("LifeOSDesktop/statements.json"));

        let w = waiting_in(&all, &book).unwrap();
        assert_eq!(w.files.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["2026-12-16_Statement (1).pdf", "TransHist.csv"]);
        assert!(w.first && w.looks.is_empty());

        let look = |state: &str| Look { account: "Everyday Account".into(), state: state.into() };
        said_in(&book, [(w.files[1].id.clone(), look("in"))].into()).unwrap();
        said_in(&book, [("other|1".into(), look("out"))].into()).unwrap();
        let w = waiting_in(&all, &book).unwrap();
        assert_eq!((w.files.len(), w.looks.len(), w.first), (1, 2, false));
        assert_eq!(fs::read_dir(&down).unwrap().count(), 6);

        fs::write(&book, "{broken").unwrap();
        assert!(waiting_in(&all, &book).is_err() && said_in(&book, Looks::new()).is_err(), "a broken book is not written over");
        fs::remove_dir_all(&d).unwrap();
    }
}
