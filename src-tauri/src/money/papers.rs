//! The bank statements that Life OS keeps. A file that goes in through "Add a statement" is copied into `money\statements`, as the bank
//! gave it. The list also has those that lie in `01_Personal\Money`; those are only read. What the page read in each (its account, its
//! days, its last balance) is kept in `%LOCALAPPDATA%\LifeOSDesktop\statement-facts.json`, so a file is read once.

use super::{waiting::{found, inside, BankFile, LARGEST}, R};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, sync::Mutex};

/// `mine`: most of its payments stand in Money, so its account is the one that the lines are of. `end`: the last balance on it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Fact { pub account: String, pub from: String, pub to: String, pub end: Option<f64>, pub lines: usize, pub saver: bool, pub mine: bool, /** nothing can be read in it */ pub bad: bool }
type Facts = BTreeMap<String, Fact>;
#[derive(Serialize, Debug, PartialEq)]
pub struct Paper { pub id: String, pub name: String, /// in the folder of Life OS, so it can be deleted here
    pub kept: bool, #[serde(skip_serializing_if = "Option::is_none")] pub fact: Option<Fact> }

fn folder() -> PathBuf { super::dir().join("statements") }
fn others() -> Vec<PathBuf> { inside(&crate::library::onedrive().join(r"01_Personal\Money")) }
fn book() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\statement-facts.json") }

/// The kept ones first: a copy that also lies in the Money folder shows once.
fn all(kept: &Path, others: &[PathBuf]) -> Vec<(BankFile, PathBuf)> {
    let mut out = found(&[kept.to_path_buf()], &|_| true);
    for (f, p) in found(others, &|n| [".pdf", ".csv"].iter().any(|e| n.to_lowercase().ends_with(e))) { if out.iter().all(|(o, _)| o.id != f.id) { out.push((f, p)); } }
    out
}
/// What was read before. It is only a help: one that is broken is read again from the files.
fn facts(book: &Path) -> Facts { crate::notes::read(book).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }

fn list_in(kept: &Path, others: &[PathBuf], book: &Path) -> Vec<Paper> {
    let mut known = facts(book);
    all(kept, others).into_iter().map(|(f, p)| Paper { fact: known.remove(&f.id), kept: p.starts_with(kept), id: f.id, name: f.name }).collect()
}

/// A name for the folder: nothing of a path, and only the two kinds of file.
fn name_of(name: &str) -> R<(String, &'static str)> {
    let end = [".pdf", ".csv"].into_iter().find(|e| name.to_lowercase().ends_with(e)).ok_or("A statement is a PDF or a CSV.")?;
    let stem: String = name[..name.len() - 4].chars().map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { ' ' } else { c }).collect();
    let stem = stem.split_whitespace().collect::<Vec<_>>().join(" ").trim_matches(['.', ' ']).chars().take(100).collect::<String>();
    Ok((if stem.is_empty() { "Statement".into() } else { stem }, end))
}

/// Copies a file in, and gives its id. One that is there already, whatever its name, is not copied again. A bank gives each of its files the same
/// name, so the second one gets a number.
fn keep_in(kept: &Path, others: &[PathBuf], name: &str, bytes: &[u8]) -> R<String> {
    if bytes.is_empty() || bytes.len() as u64 > LARGEST { return Err("This file is empty or larger than 10 MB.".into()); }
    let (stem, end) = name_of(name)?;
    for (f, p) in all(kept, others) { if fs::metadata(&p).is_ok_and(|m| m.len() == bytes.len() as u64) && fs::read(&p).is_ok_and(|b| b == bytes) { return Ok(f.id); } }
    fs::create_dir_all(kept).map_err(|e| e.to_string())?;
    let name = (1..).map(|n| if n == 1 { format!("{stem}{end}") } else { format!("{stem} ({n}){end}") }).find(|n| !kept.join(n).exists()).unwrap_or_default();
    let new = kept.join(format!("{name}.new"));
    fs::write(&new, bytes).and_then(|_| fs::rename(&new, kept.join(&name))).map_err(|e| { let _ = fs::remove_file(&new); format!("The statement could not be kept: {e}") })?;
    Ok(format!("{name}|{}", bytes.len()))
}

fn told_in(book: &Path, more: Facts) -> R<()> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = facts(book);
    all.extend(more);
    if let Some(d) = book.parent() { fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    crate::notes::write_atomic(book, &serde_json::to_string(&all).map_err(|e| e.to_string())?)
}

fn one(id: &str) -> R<PathBuf> { all(&folder(), &others()).into_iter().find(|(f, _)| f.id == id).map(|(_, p)| p).ok_or("This file is not there any more.".into()) }
fn bytes(id: &str) -> R<Vec<u8>> { fs::read(one(id)?).map_err(|e| e.to_string()) }

#[tauri::command(async)]
pub fn money_papers() -> R<Vec<Paper>> { Ok(list_in(&folder(), &others(), &book())) }

/// `data` is the file as base64.
#[tauri::command(async)]
pub fn money_paper_keep(name: String, data: String) -> R<String> {
    let _saving = crate::notes::saving();
    keep_in(&folder(), &others(), &name, &STANDARD.decode(data).map_err(|e| e.to_string())?)
}

#[tauri::command(async)]
pub fn money_papers_told(facts: Facts) -> R<()> { told_in(&book(), facts) }

#[tauri::command(async)]
pub fn money_paper_read(id: String) -> R<String> { Ok(STANDARD.encode(bytes(&id)?)) }

/// How many pages a PDF has. The pages are pictures that Windows draws, as in Documents.
#[tauri::command(async)]
pub fn money_paper_pages(id: String) -> R<u32> { crate::documents::pdf::pages(&bytes(&id)?) }
#[tauri::command(async)]
pub fn money_paper_page(id: String, page: u32, width: u32) -> R<tauri::ipc::Response> { Ok(tauri::ipc::Response::new(crate::documents::pdf::page(&bytes(&id)?, page, width)?)) }

/// Takes a kept one into the bin of Life OS, with Undo. Its payments stay in Money.
#[tauri::command(async)]
pub fn money_paper_drop(id: String) -> R<String> {
    let _saving = crate::notes::saving();
    let p = one(&id)?;
    if !p.starts_with(folder()) { return Err("This file lies in your Money folder, so Life OS leaves it there.".into()); }
    let now = chrono::Local::now();
    crate::library::trash_move(&crate::library::onedrive(), &folder(), &p, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string(), "deleted in Life OS money")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_statement_is_kept_once_and_the_money_folder_is_only_read() {
        let d = std::env::temp_dir().join(format!("lifeos-papers-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let (kept, money, book) = (d.join("statements"), d.join("Money"), d.join("LifeOSDesktop/facts.json"));
        fs::create_dir_all(&money).unwrap();
        fs::write(money.join("2026-11-05_Statement.pdf"), "november").unwrap();
        fs::write(money.join("Cashflow.xlsx"), "x").unwrap();
        let others = [money.clone()];
        let keep = |name: &str, b: &str| keep_in(&kept, &others, name, b.as_bytes());

        assert_eq!(keep("2026-12-05_Statement.pdf", "one").unwrap(), "2026-12-05_Statement.pdf|3");
        assert_eq!(keep("2026-12-05_Statement.pdf", "other").unwrap(), "2026-12-05_Statement (2).pdf|5", "another account has the same name");
        assert_eq!(keep("again.pdf", "one").unwrap(), "2026-12-05_Statement.pdf|3");
        assert_eq!(keep("mine.pdf", "november").unwrap(), "2026-11-05_Statement.pdf|8", "it lies in the Money folder already");
        assert_eq!(keep(r"..\..\evil: x.csv", "c").unwrap(), "evil x.csv|1");
        assert!(keep("a.exe", "x").is_err() && keep("a.pdf", "").is_err());

        told_in(&book, [("evil x.csv|1".to_string(), Fact { account: "Everyday".into(), end: Some(12.5), ..Fact::default() })].into()).unwrap();
        let l = list_in(&kept, &others, &book);
        assert_eq!(l.iter().map(|p| (p.name.as_str(), p.kept, p.fact.as_ref().and_then(|f| f.end))).collect::<Vec<_>>(),
            [("2026-12-05_Statement (2).pdf", true, None), ("2026-12-05_Statement.pdf", true, None), ("evil x.csv", true, Some(12.5)), ("2026-11-05_Statement.pdf", false, None)]);
        assert_eq!(fs::read_dir(&money).unwrap().count(), 2);
        fs::remove_dir_all(&d).unwrap();
    }
}
