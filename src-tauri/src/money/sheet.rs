//! The user's own `Cashflow.xlsx`: the kinds of spending, their targets and the sources of money in. Only read, never written.
//! Column A holds names, B a target, C to N the months. The parts are found by their words: up to `Total Savings`, then up to
//! `Total Income`, then one kind of spending in each row up to the next total. An .xlsx is a zip with XML.

use super::amount;
use chrono::{Datelike, Days, NaiveDate};
use serde::Serialize;
use std::{fs::File, io::{ErrorKind, Read}, path::{Path, PathBuf}};

pub const NAME: &str = "Cashflow.xlsx";
const MONTHS: std::ops::Range<usize> = 2..14; // C to N

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Kind { pub name: String, pub target: Option<f64>, pub months: Vec<Option<f64>> }
/// `months`: what the sheet says over C to N, as `2026-09`, as `09` when it names no year, or empty when it does not say.
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Sheet { pub kinds: Vec<Kind>, pub sources: Vec<String>, pub months: Vec<String> }

/// In `01_Personal\Money`, or beside the months in `Life OS\money`.
fn places(money: &Path) -> Vec<PathBuf> {
    money.ancestors().nth(2).map(|p| p.join("Money")).into_iter().chain([money.to_path_buf()]).map(|d| d.join(NAME)).collect()
}

/// The sheet, or one line that says why the page goes on without it.
pub fn load(money: &Path) -> Result<Sheet, String> {
    for p in places(money) {
        match File::open(&p) {
            Ok(f) => return grid(f).and_then(|g| parse(&g)),
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {}
            Err(_) => return Err(format!("{NAME} cannot be read now. Is it open in Excel?")),
        }
    }
    Err(format!("There is no {NAME} in your Money folder."))
}

// ---------- the zip and its XML ----------

/// Every `<tag …>inside</tag>`, as its attributes and what is inside. None of the tags read here holds one of its own name.
fn tags<'a>(xml: &'a str, tag: &str) -> Vec<(&'a str, &'a str)> {
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let (mut out, mut rest) = (vec![], xml);
    while let Some(i) = rest.find(&open) {
        rest = &rest[i + open.len()..];
        if !rest.starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/') { continue; }
        let Some(end) = rest.find('>') else { break };
        let attrs = &rest[..end];
        rest = &rest[end + 1..];
        if attrs.ends_with('/') { out.push((attrs, "")); continue; }
        let Some(j) = rest.find(&close) else { break };
        out.push((attrs, &rest[..j]));
        rest = &rest[j + close.len()..];
    }
    out
}

fn attr<'a>(attrs: &'a str, name: &str) -> &'a str {
    attrs.split_once(&format!(" {name}=\"")).and_then(|(_, r)| r.split('"').next()).unwrap_or("")
}

/// The words of a text cell: its pieces one after the other, without the reading aid Excel can put behind them.
fn words(xml: &str) -> String {
    let xml = xml.split("<rPh").next().unwrap_or("");
    crate::covers::unescape(&tags(xml, "t").iter().map(|t| t.1).collect::<String>())
}

/// `C7` is column 2.
fn column(cell: &str) -> Option<usize> {
    let n = cell.bytes().take_while(u8::is_ascii_uppercase).take(3).fold(0, |n, b| n * 26 + (b - b'A') as usize + 1);
    n.checked_sub(1)
}

type Row = Vec<String>;

fn grid(file: File) -> Result<Vec<Row>, String> {
    let odd = || format!("{NAME} is not a sheet that can be read.");
    let mut zip = zip::ZipArchive::new(file).map_err(|_| odd())?;
    let mut read = |name: &str| -> Option<String> {
        let mut s = String::new();
        zip.by_name(name).ok()?.take(16_000_000).read_to_string(&mut s).ok()?; // a sheet of one person is far smaller
        Some(s)
    };
    let shared: Vec<String> = read("xl/sharedStrings.xml").map(|x| tags(&x, "si").iter().map(|s| words(s.1)).collect()).unwrap_or_default();
    let xml = read("xl/worksheets/sheet1.xml").ok_or_else(odd)?;
    Ok(tags(&xml, "row").iter().map(|(_, cells)| {
        let mut row: Row = vec![];
        for (a, inside) in tags(cells, "c") {
            let at = column(attr(a, "r")).unwrap_or(row.len());
            if at >= MONTHS.end { continue; }
            let v = tags(inside, "v").first().map_or("", |v| v.1).trim();
            let text = match attr(a, "t") {
                "s" => v.parse().ok().and_then(|i: usize| shared.get(i)).cloned().unwrap_or_default(),
                "inlineStr" => words(inside),
                "e" | "b" => String::new(),
                _ => crate::covers::unescape(v),
            };
            if row.len() <= at { row.resize(at + 1, String::new()); }
            row[at] = text.trim().to_string();
        }
        row
    }).collect())
}

// ---------- what the rows mean ----------

/// The day of a cell that holds a date: a count of days in Excel.
fn day(s: &str) -> Option<NaiveDate> {
    let n = s.parse::<f64>().ok().filter(|n| (36_526.0..73_051.0).contains(n))?;
    NaiveDate::from_ymd_opt(1899, 12, 30)?.checked_add_days(Days::new(n as u64))
}

/// The month a heading names: `2026-09`, `09` without a year, or nothing.
fn month(s: &str) -> String {
    if let Some(d) = day(s) { return d.format("%Y-%m").to_string(); }
    if let Some(m) = s.get(..7).filter(|m| super::month_ok(m).is_ok()) { return m.to_string(); }
    const NAMES: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
    let low = s.to_lowercase();
    let mut parts = low.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    let Some(m) = parts.clone().find_map(|w| NAMES.iter().position(|n| w.len() > 2 && n.starts_with(w))) else { return String::new() };
    let year = parts.clone().find_map(|w| w.parse().ok().filter(|y| (2000..=2099).contains(y))) // `20 Oct 2026`: the long number is the year
        .or_else(|| parts.find_map(|w| w.parse::<u32>().ok().filter(|y| w.len() == 2 && *y >= 20).map(|y| 2000 + y)));
    year.map_or(format!("{:02}", m + 1), |y| format!("{y}-{:02}", m + 1))
}

/// The headings of C to N, each with its year. Excel takes `Oct 25` for the 25th of October of the year it is typed in, so a sheet
/// from September 2025 on had its October to December in 2026. And `Oct` alone has no year. Where the headings are months in a row,
/// the start that most of them agree on gives each its year.
fn headings(cells: &[&str]) -> Vec<String> {
    let said: Vec<String> = cells.iter().map(|s| month(s)).collect();
    let count = |y: i32, m: i32, at: usize| y * 12 + m - 1 - at as i32; // the month of column C, counted from the year 0
    let of = |s: &str| Some((s.get(..4)?.parse::<i32>().ok()?, s.get(5..)?.parse::<i32>().ok()?));
    let mut votes: Vec<(i32, usize)> = vec![];
    for (at, (cell, name)) in cells.iter().zip(&said).enumerate() {
        let Some((y, m)) = of(name) else { continue };
        let typed = day(cell).map(|d| 2000 + d.day() as i32).filter(|t| *t >= 2020 && *t != y); // the year stands in the place of the day
        for start in std::iter::once(count(y, m, at)).chain(typed.map(|t| count(t, m, at))) {
            match votes.iter_mut().find(|v| v.0 == start) { Some(v) => v.1 += 1, None => votes.push((start, 1)) }
        }
    }
    // With as many for each, the date of the cell itself wins: it stands first.
    let Some(&(start, _)) = votes.iter().rev().max_by_key(|v| v.1) else { return said };
    let named = |at: usize| { let t = start + at as i32; format!("{}-{:02}", t.div_euclid(12), t.rem_euclid(12) + 1) };
    let in_a_row = said.iter().enumerate().all(|(at, s)| s.is_empty() || named(at).ends_with(&s[s.len() - 2..]));
    if !in_a_row { return said; }
    said.iter().enumerate().map(|(at, s)| if s.is_empty() { String::new() } else { named(at) }).collect()
}

fn number(s: &str) -> Option<f64> { s.parse::<f64>().ok().filter(|v| v.is_finite()).map(|v| (v * 100.0).round() / 100.0).or_else(|| amount(s)) }

#[derive(PartialEq)]
enum Part { Savings, In, Out }

fn parse(rows: &[Row]) -> Result<Sheet, String> {
    let (mut s, mut part) = (Sheet { months: vec![String::new(); MONTHS.len()], ..Sheet::default() }, Part::Savings);
    for row in rows {
        let cell = |i: usize| row.get(i).map_or("", String::as_str);
        let (name, low) = (cell(0), cell(0).to_lowercase());
        if name.is_empty() || low == "category" || low.starts_with("column ") { // a heading: it may name its months
            let named = headings(&MONTHS.map(cell).collect::<Vec<_>>());
            if named.iter().any(|m| !m.is_empty()) { s.months = named; }
            continue;
        }
        if low.starts_with("initial balance") { continue; }
        match part {
            Part::Savings if low == "total savings" => part = Part::In,
            Part::Savings if low == "total income" => part = Part::Out, // no savings part, or it stands elsewhere
            Part::In if low == "total income" => part = Part::Out,
            Part::Out if low.starts_with("total") => break,
            Part::In => s.sources.push(name.to_string()),
            Part::Out if !s.kinds.iter().any(|k| k.name.to_lowercase() == low) =>
                s.kinds.push(Kind { name: name.to_string(), target: number(cell(1)).map(f64::abs), months: MONTHS.map(|i| number(cell(i))).collect() }),
            _ => {}
        }
    }
    if part != Part::Out || s.kinds.is_empty() { return Err(format!("{NAME} has another shape than before: no kinds of spending under Total Income.")); }
    Ok(s)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;

    /// Made up from start to end. `heads` stands over the months of the spending part.
    fn rows(heads: &str) -> Vec<String> {
        ["Category|Budget Target", "Column 1|Column 2|Column 3|Column 4", "Initial Balance||500|600", "Income||100|100", "Interest||1.5|1.6", "Total Savings||601.5|701.6",
            "Column 1|Column 2|Column 3|Column 4", "Initial balance||90|80", "Loan||1000|", "Investments|||200", "Selling things||15|", "Total Income||1105|280", heads,
            "Groceries|300|210.10000000000002|", "Fun & games|£40|12|9", "Bus|||31", "Total Spending|340|222.1|40", "Left over||882.9|240"].map(String::from).into()
    }

    /// A sheet as Excel writes it: words in a list of their own, numbers in place, empty cells left out.
    pub(crate) fn write(p: &Path, rows: &[String]) {
        let (mut list, mut xml) = (vec![], String::new());
        for (r, row) in rows.iter().enumerate() {
            xml += &format!("<row r=\"{}\" spans=\"1:4\">", r + 1);
            for (c, v) in row.split('|').enumerate() {
                let at = format!("{}{}", (b'A' + c as u8) as char, r + 1);
                if v.is_empty() { xml += &format!("<c r=\"{at}\" s=\"2\"/>"); }
                else if v.parse::<f64>().is_ok() { xml += &format!("<c r=\"{at}\" s=\"1\"><f>SUM(1,2)</f><v>{v}</v></c>"); }
                else { xml += &format!("<c r=\"{at}\" t=\"s\"><v>{}</v></c>", list.len()); list.push(v.replace('&', "&amp;")); }
            }
            xml += "</row>";
        }
        let strings: String = list.iter().map(|s| { let (a, b) = s.split_at(s.chars().next().map_or(0, char::len_utf8)); format!("<si><r><t>{a}</t></r><r><rPr><b/></rPr><t xml:space=\"preserve\">{b}</t></r><rPh sb=\"0\"><t>no</t></rPh></si>") }).collect();
        let mut z = zip::ZipWriter::new(File::create(p).unwrap());
        let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (n, t) in [("xl/sharedStrings.xml", format!("<sst count=\"9\">{strings}</sst>")), ("xl/worksheets/sheet1.xml", format!("<worksheet><cols><col min=\"1\"/></cols><sheetData>{xml}</sheetData></worksheet>"))] {
            z.start_file(n, o).unwrap();
            z.write_all(t.as_bytes()).unwrap();
        }
        z.finish().unwrap();
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-sheet-{name}-{}", std::process::id())).join("Life OS/money");
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn kinds_targets_and_sources_come_from_the_sheet() {
        let d = tmp("kinds");
        write(&d.join(NAME), &rows("Column 1|Column 2|Column 3|Column 4"));
        let was = std::fs::read(d.join(NAME)).unwrap();
        let s = load(&d).unwrap();
        assert_eq!(s.kinds.iter().map(|k| (k.name.as_str(), k.target)).collect::<Vec<_>>(), [("Groceries", Some(300.0)), ("Fun & games", Some(40.0)), ("Bus", None)]);
        assert_eq!(s.sources, ["Loan", "Investments", "Selling things"]);
        assert_eq!(s.kinds[0].months[..2], [Some(210.1), None]);
        assert!(s.months.len() == 12 && s.months.iter().all(String::is_empty), "`Column 3` names no month");
        assert_eq!(std::fs::read(d.join(NAME)).unwrap(), was, "only read");
        // The one in `01_Personal\Money` comes first.
        let money = d.ancestors().nth(2).unwrap().join("Money");
        std::fs::create_dir_all(&money).unwrap();
        let mut other = rows("Column 1");
        other[13] = "Food|250".into();
        write(&money.join(NAME), &other);
        assert_eq!(load(&d).unwrap().kinds[0].name, "Food");
    }

    #[test]
    fn a_month_is_named_only_when_the_sheet_names_it() {
        let d = tmp("months");
        write(&d.join(NAME), &rows("Column 1|Column 2|Sept 2026|46296"));
        assert_eq!(load(&d).unwrap().months[..3], ["2026-09", "2026-10", ""]);
        for (t, m) in [("September", "09"), ("sep-26", "2026-09"), ("20 Oct 2026", "2026-10"), ("2026-09-01", "2026-09"), ("May", "05"), ("Column 9", ""), ("Margin", ""), ("12", ""), ("", "")] { assert_eq!(month(t), m, "{t}"); }
    }

    #[test]
    fn october_to_december_get_the_year_of_their_sheet() {
        let cell = |y: i32, m: u32, d: u32| (NaiveDate::from_ymd_opt(y, m, d).unwrap() - NaiveDate::from_ymd_opt(1899, 12, 30).unwrap()).num_days().to_string();
        let read = |l: &[String]| headings(&l.iter().map(String::as_str).collect::<Vec<_>>());
        let school: Vec<String> = (0..12).map(|i| format!("{}-{:02}", 2025 + (i + 8) / 12, (i + 8) % 12 + 1)).collect();
        // `Sept 25` stays a word. `Oct 25` to `Aug 26`, typed in 2026, are days of 2026.
        let typed: Vec<String> = std::iter::once("Sept 25".to_string()).chain((1..12).map(|i| cell(2026, (i + 8) % 12 + 1, if i < 4 { 25 } else { 26 }))).collect();
        assert_eq!(read(&typed), school);
        assert_eq!(read(&typed[1..]), school[1..], "also without the word");
        // Real dates stay what they are: the first day of each month, and the last one.
        assert_eq!(read(&(0..12).map(|i| cell(2025 + (i + 8) / 12, (i as u32 + 8) % 12 + 1, 1)).collect::<Vec<_>>()), school);
        assert_eq!(read(&[cell(2025, 10, 31), cell(2025, 11, 30), cell(2025, 12, 31)]), ["2025-10", "2025-11", "2025-12"]);
        assert_eq!(read(&[cell(2026, 1, 25), cell(2026, 2, 25)]), ["2026-01", "2026-02"], "nothing says that the day is the year");
        // One name with a year is enough for the others. Without any year they stay without one.
        let words = |l: &[&str]| headings(l);
        assert_eq!(words(&["Sep 2025", "Oct", "Nov", "Dec", "Jan", "", "Total"]), ["2025-09", "2025-10", "2025-11", "2025-12", "2026-01", "", ""]);
        assert_eq!(words(&["Oct", "Nov"]), ["10", "11"]);
        assert_eq!(words(&["Oct 2025", "Total", "Nov 2026"]), ["2025-10", "", "2026-11"], "no months in a row: each stands for itself");
    }

    #[test]
    fn a_missing_or_strange_sheet_is_one_line() {
        let d = tmp("odd");
        assert!(load(&d).unwrap_err().contains("There is no Cashflow.xlsx"));
        std::fs::write(d.join(NAME), "no zip").unwrap();
        assert!(load(&d).unwrap_err().contains("not a sheet"));
        write(&d.join(NAME), &["Name|Phone".into(), "Someone|1".into()]);
        assert!(load(&d).unwrap_err().contains("another shape"));
        // Excel and OneDrive can hold a file so that nobody else opens it.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            write(&d.join(NAME), &rows("Column 1"));
            let _held = std::fs::OpenOptions::new().read(true).share_mode(0).open(d.join(NAME)).unwrap();
            assert!(load(&d).unwrap_err().contains("open in Excel"));
        }
    }
}

/// For fuzz.rs: the parts of a sheet of Excel.
#[cfg(test)]
pub(super) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let w = g.word();
    g.run("sheet xml", || for (a, b) in tags(t, "c") { attr(a, "r"); words(b); });
    g.run("sheet cell", || { for s in [w.as_str(), t] { let _ = column(s); day(s); month(s); number(s); } });
}
