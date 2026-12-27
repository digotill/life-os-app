//! Papers: the last day of each, read from papers.md in OneDrive\01_Personal\Life OS:
//!   `- Passport · Canada · until 2031-05-14 · remind 9 months · https://www.canada.ca/passport`
//! Nothing here writes. The page went, the file stays until Documents takes a line over (near.rs), and a line that does not read right is passed over.

use crate::home::{entries, is_web, segments, ymd};
use crate::life::after;
use chrono::{Months, NaiveDate};

/// Months before the last day, for a line that does not say.
const REMIND: u32 = 2;

#[derive(Debug, Clone, PartialEq)]
pub struct Paper {
    pub kind: String, pub country: String,
    /// The last day it counts; empty when the line has none that reads as a day.
    pub until: String,
    /// The day its reminder starts.
    pub from: String,
}

fn text(d: NaiveDate) -> String { d.format("%Y-%m-%d").to_string() }

/// `remind 9 months` into 9.
fn months(s: &str) -> Option<u32> {
    let mut w = after(s, "remind ")?.split_whitespace();
    let n = w.next()?.parse().ok().filter(|n| (1..=60).contains(n))?;
    w.next().is_some_and(|u| u.to_lowercase().starts_with("month")).then_some(n)
}

fn is_date(s: &str) -> bool { after(s, "until ").is_some() || ymd(s).is_some() }

fn paper(line: &str) -> Option<Paper> {
    let seg = segments(line);
    let mut p = Paper { kind: seg.first()?.to_string(), country: String::new(), until: String::new(), from: String::new() };
    let mut remind = REMIND;
    for s in &seg[1..] {
        if is_date(s) { p.until = ymd(after(s, "until ").unwrap_or(s).trim()).map(text).unwrap_or_default(); }
        else if let Some(n) = months(s) { remind = n; }
        else if p.country.is_empty() && !is_web(s) && after(s, "remind ").is_none() { p.country = s.to_string(); }
    }
    // A month without that day ends sooner: 3 months before 31 May is 28 February.
    p.from = ymd(&p.until).and_then(|d| d.checked_sub_months(Months::new(remind))).map(text).unwrap_or_default();
    Some(p)
}

/// Each paper with the number of its line.
pub fn rows(file: &str) -> Vec<(usize, Paper)> { entries(file).into_iter().filter_map(|e| Some((e.line, paper(&e.text)?))).collect() }
pub fn parse(file: &str) -> Vec<Paper> { rows(file).into_iter().map(|(_, p)| p).collect() }

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "# Papers\n\nMy own words here.\n\n## Papers\n\n- Passport · Canada · until 2031-05-14 · remind 9 months · https://www.canada.ca/passport\n- Visa · until 2027-02-30 · in the blue folder\n- Driving licence · UK · 2028-02-29\n- [half a line\n* Ticket to Rio · REMIND 1 month · until 2027-01-31\n";

    #[test]
    fn papers_are_read_with_their_reminder_day() {
        let p = parse(FILE);
        let short: Vec<_> = p.iter().map(|p| (p.kind.as_str(), p.country.as_str(), p.until.as_str(), p.from.as_str())).collect();
        assert_eq!(short, [
            ("Passport", "Canada", "2031-05-14", "2030-08-14"),
            ("Visa", "in the blue folder", "", ""), // no such day
            ("Driving licence", "UK", "2028-02-29", "2027-12-29"),
            ("[half a line", "", "", ""),
            ("Ticket to Rio", "", "2027-01-31", "2026-12-31"),
        ]);
        // The day that a shorter month does not have.
        assert_eq!(parse("- A · until 2027-05-31 · remind 3 months\n")[0].from, "2027-02-28");
        assert_eq!(parse("- A · until 2028-05-31 · remind 3 months\n")[0].from, "2028-02-29");
        assert!(parse("").is_empty());
    }
}
