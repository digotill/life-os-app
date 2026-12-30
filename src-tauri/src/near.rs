//! The last days of the papers in papers.md, for Due soon, the bell, the calendar and the pill.

use crate::notes::{read, root, saving, write_atomic};
use crate::papers;
use serde::Serialize;
use std::path::Path;

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Near {
    /// Always "paper".
    pub kind: &'static str,
    /// The paper and its country.
    pub name: String,
    /// The day itself, and the day the reminder starts.
    pub date: String, pub from: String,
}

fn name(p: &papers::Paper) -> String { if p.country.is_empty() { p.kind.clone() } else { format!("{}, {}", p.kind, p.country) } }

/// Every one with a day, soonest first. A file that cannot be read stops it, so a busy file never looks empty.
pub fn all_in(dir: &Path) -> Result<Vec<Near>, String> {
    let mut out: Vec<Near> = papers::parse(&read(&dir.join("papers.md"))?).into_iter().filter(|p| !p.until.is_empty())
        .map(|p| Near { kind: "paper", name: name(&p), date: p.until, from: p.from }).collect();
    out.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.name.cmp(&b.name)));
    Ok(out)
}

#[tauri::command(async)]
pub fn near_dates() -> Result<Vec<Near>, String> { all_in(&root()) }

/// papers.md without the paper of that name and day. No other page writes this file.
fn without(text: &str, gone: &str, date: &str) -> Option<String> {
    let lines: Vec<usize> = papers::rows(text).into_iter().filter(|(_, p)| name(p) == gone && p.until == date).map(|(line, _)| line).collect();
    let out: String = text.lines().enumerate().filter(|(i, _)| !lines.contains(i)).map(|(_, l)| format!("{l}\n")).collect();
    (!lines.is_empty()).then_some(out)
}

/// Takes a paper out of papers.md, into the bin. Gives the key for Undo.
#[tauri::command(async)]
pub fn near_remove(name: String, date: String) -> Result<String, String> {
    let _saving = saving();
    let file = root().join("papers.md");
    let new = without(&read(&file)?, &name, &date).ok_or("The file changed. Reload and try again.")?;
    crate::recycle::cut(&file, "deleted in Life OS papers", || write_atomic(&file, &new))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_paper_goes_and_every_other_line_stays() {
        let file = "# Papers\n\nMy words.\n\n- Passport · Canada · until 2027-05-14\n- Passport · until 2027-05-14\n- half a line";
        assert_eq!(without(file, "Passport, Canada", "2027-05-14").unwrap(), "# Papers\n\nMy words.\n\n- Passport · until 2027-05-14\n- half a line\n");
        assert_eq!(without(file, "Passport, Canada", "2028-05-14"), None, "changed since the page read it");
    }

    #[test]
    fn dates_come_in_order_and_no_other_file_is_read() {
        let d = std::env::temp_dir().join(format!("life-os-near-{}", std::process::id()));
        std::fs::create_dir_all(d.join("_health")).unwrap();
        assert_eq!(all_in(&d).unwrap(), []);
        std::fs::write(d.join("papers.md"), "- Passport · Canada · until 2027-05-14 · remind 3 months\n- Licence · until 2027-01-20 · remind 1 month\n- Visa · until soon\n").unwrap();
        std::fs::write(d.join("_health/health.md"), "## Check-ups\n- Clinic Xavier · UK · next 2027-01-20\n").unwrap();
        let got = all_in(&d).unwrap();
        assert_eq!(got.iter().map(|n| (n.kind, n.name.as_str(), n.date.as_str(), n.from.as_str())).collect::<Vec<_>>(), [
            ("paper", "Licence", "2027-01-20", "2026-12-20"), ("paper", "Passport, Canada", "2027-05-14", "2027-02-14"),
        ]);
        let _ = std::fs::remove_dir_all(d);
    }
}

/// For fuzz.rs: the dates of a file with papers.
#[cfg(test)]
pub(crate) fn shake(t: &str) -> Vec<Near> {
    let _ = without(t, "Passport", "2027-02-28");
    papers::parse(t).into_iter().map(|p| Near { kind: "paper", name: name(&p), date: p.until, from: p.from }).collect()
}
