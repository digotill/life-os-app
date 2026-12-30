//! What the user makes in a year, and a twelfth of it: the most a month may cost. What is typed under `## Income` comes first. What the
//! lines show by themselves joins it: student finance, which comes three times a year, and pay that comes each month.
//! The page and Overview both count with this, see `summary` in money-logic.ts.

use super::{names, refund_for, aside, Bill, Income, Plan, Tx};
use chrono::{Datelike, Duration, NaiveDate};
use serde::Serialize;

pub const TERMS: &str = "3 times a year";
/// England pays the maintenance loan at the start of each term: early January, mid April, late September. Only for a term that no
/// year of the lines shows.
const STARTS: [(u32, u32); 3] = [(1, 11), (4, 12), (9, 28)];

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Earn {
    pub name: String, /// of one payment
    pub amount: f64, pub every: String, /// the day it comes next, empty when nobody knows
    pub next: String, pub year: f64, /// the lines say so, and it is not typed
    pub found: bool, /// the last time it came, in the lines
    pub last: String,
}
/// `month` is `total` divided by twelve; both are 0 with no income known.
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Year { pub list: Vec<Earn>, pub total: f64, pub month: f64 }

const COUNT: [(&str, u32); 13] = [("other", 2), ("second", 2), ("two", 2), ("bi", 2), ("third", 3), ("three", 3), ("fourth", 4), ("four", 4), ("five", 5), ("six", 6), ("twelve", 12), ("twice", 2), ("once", 1)];
/// How many times a year something comes: `every 2 weeks` is 26, `every month` 12, `every year` 1, `3 times a year` 3. None for
/// `once` and for words that say nothing. As `perYear` in money-logic.ts.
pub fn per_year(every: &str) -> Option<f64> {
    let low = every.to_lowercase();
    let words: Vec<&str> = low.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let unit = |w: &str| [("fortnight", 26.0), ("week", 52.0), ("biweek", 26.0), ("month", 12.0), ("quarter", 4.0), ("year", 1.0), ("annual", 1.0)].iter().find(|(u, _)| w.starts_with(u)).map(|(_, n)| *n);
    let (at, n) = words.iter().enumerate().find_map(|(i, w)| Some((i, unit(w)?)))?;
    let count = |w: &str| w.trim_end_matches(char::is_alphabetic).parse::<u32>().ok().or_else(|| COUNT.iter().find(|(c, _)| *c == w).map(|(_, n)| *n)).filter(|n| *n > 0);
    let times = words.iter().position(|w| w.starts_with("time")).or_else(|| words.iter().position(|w| *w == "twice").map(|i| i + 1));
    if let Some(c) = times.filter(|t| *t > 0).and_then(|t| count(words[t - 1])) { return Some(c as f64 * n); }
    Some(n / at.checked_sub(1).and_then(|i| count(words[i])).unwrap_or(1) as f64)
}

/// What a bill takes from each month: a yearly one a twelfth.
pub fn each_month(b: &Bill) -> f64 { if b.every.is_empty() { b.amount } else { b.amount * per_year(&b.every).unwrap_or(0.0) / 12.0 } }

type Came = (NaiveDate, f64);
fn day(s: &str) -> Option<NaiveDate> { NaiveDate::parse_from_str(s, "%Y-%m-%d").ok() }
fn p2(n: f64) -> f64 { (n * 100.0).round() / 100.0 }

fn loan(t: &str) -> bool { ["student loan", "student loans", "student finance", "slc", "sfe", "loans company", "maintenance loan", "loan"].iter().any(|w| names(t, w)) }
/// Money that comes without anybody counting on it.
const LUCK: [&str; 12] = ["gift", "gifts", "interest", "debt", "selling", "selling things", "from savings", "savings interest", "investments", "money in", "prize", "refund"];

/// The payments of student finance, the oldest first, as what is known of the year.
fn terms(name: String, all: &[(NaiveDate, f64)], today: NaiveDate) -> Option<Earn> {
    let (last, amount) = *all.last()?;
    if (today - last).num_days() > 300 { return None; }
    // From August on it is the next year of study. What came in it counts as it came, and what is still to come is as much as the last one.
    let since = NaiveDate::from_ymd_opt(if today.month() >= 8 { today.year() } else { today.year() - 1 }, 8, 1)?;
    let here: Vec<f64> = all.iter().filter(|p| p.0 >= since).map(|p| p.1).collect();
    let year = here.iter().sum::<f64>() + 3usize.saturating_sub(here.len()) as f64 * amount;
    let after = today.max(last + Duration::days(40));
    let again = all.iter().map(|p| p.0 + Duration::days(364)).filter(|d| *d >= after).min(); // the same day of the week, a year on
    let start = (0..2).flat_map(|y| STARTS.map(|(m, d)| NaiveDate::from_ymd_opt(after.year() + y, m, d))).flatten().filter(|d| *d >= after).min();
    // A year ago is a better guess than the usual day, but not when the lines of that year skip a term.
    let next = match (again, start) { (Some(a), Some(s)) if (a - s).num_days() <= 30 => a, (a, s) => s.or(a)? };
    Some(Earn { name, amount, every: TERMS.into(), next: next.to_string(), year: p2(year), found: true, last: last.to_string() })
}

/// Pay that came in three of the last four months, with the middle one of its sums.
fn monthly(name: String, all: &[(NaiveDate, f64)], until: NaiveDate, today: NaiveDate) -> Option<Earn> {
    if (today - all.last()?.0).num_days() > 150 { return None; }
    let at = |d: NaiveDate| d.year() * 12 + d.month0() as i32;
    // Pay of the end of a month can come on the 1st: each payment counts for the month its middle is nearest to.
    let of = |d: NaiveDate| at(d - Duration::days(if d.day() <= 5 { 6 } else { 0 }));
    let mut sums: Vec<f64> = (0..4).filter_map(|k| { let s: f64 = all.iter().filter(|p| of(p.0) == at(until) - k).map(|p| p.1).sum(); (s > 0.0).then_some(s) }).collect();
    if sums.len() < 3 { return None; }
    sums.sort_by(f64::total_cmp);
    let (last, amount) = (all.last()?.0, p2(sums[(sums.len() - 1) / 2]));
    let next = last.checked_add_months(chrono::Months::new(1))?;
    Some(Earn { name, amount, every: "every month".into(), next: next.to_string(), year: p2(amount * 12.0), found: true, last: last.to_string() })
}

fn typed(i: &Income, today: NaiveDate) -> Earn {
    let year = match per_year(&i.every) {
        Some(n) => i.amount * n,
        None => if day(&i.next).is_some_and(|d| (d - today).num_days().abs() <= 365) { i.amount } else { 0.0 }, // once
    };
    Earn { name: i.name.clone(), amount: i.amount, every: i.every.clone(), next: i.next.clone(), year: p2(year), found: false, last: String::new() }
}

pub fn year(plan: &Plan, txs: &[Tx], today: NaiveDate) -> Year {
    let mut kinds: Vec<(String, bool, Vec<Came>)> = vec![];
    for t in txs.iter().filter(|t| t.amount > 0.0 && t.cur.is_empty() && !t.twice && !aside(&t.cat) && refund_for(&t.cat).is_none()) {
        let is_loan = loan(&t.cat) || loan(&t.desc);
        let name = if !t.cat.is_empty() { t.cat.clone() } else if is_loan { "Student finance".into() } else { continue };
        let Some(d) = day(&t.date).filter(|d| *d <= today) else { continue };
        if !is_loan && LUCK.contains(&name.to_lowercase().as_str()) { continue; }
        match kinds.iter_mut().find(|k| k.1 == is_loan && (is_loan || k.0.eq_ignore_ascii_case(&name))) { Some(k) => k.2.push((d, t.amount)), None => kinds.push((name, is_loan, vec![(d, t.amount)])) }
    }
    let until = txs.iter().filter(|t| !t.cash).filter_map(|t| day(&t.date)).filter(|d| *d <= today).max().unwrap_or(today);
    let mut list: Vec<Earn> = plan.income.iter().map(|i| typed(i, today)).collect();
    for (name, is_loan, mut all) in kinds {
        all.sort_by_key(|p| p.0);
        let gone = plan.back.iter().any(|b| b.what == "stop" && b.name.eq_ignore_ascii_case(&name));
        let mine = list.iter_mut().find(|e| !e.found && (names(&e.name, &name) || names(&name, &e.name) || (is_loan && loan(&e.name))));
        if let Some(e) = mine { e.last = all.last().map(|p| p.0.to_string()).unwrap_or_default(); continue; } // typed: that one counts
        if gone { continue; }
        list.extend(if is_loan { terms(name, &all, today) } else { monthly(name, &all, until, today) });
    }
    let total = p2(list.iter().map(|e| e.year).sum());
    Year { month: p2(total / 12.0), total, list }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::money::{parse_plan, parse_tx};

    fn at(plan: &str, lines: &str, today: &str) -> Year { year(&parse_plan(plan), &parse_tx(lines), day(today).unwrap()) }

    #[test]
    fn how_often_as_a_number() {
        let of = |s: &str| per_year(s);
        assert_eq!((of("every month"), of("every 2 weeks"), of("every other week"), of("biweekly")), (Some(12.0), Some(26.0), Some(26.0), Some(26.0)));
        assert_eq!((of("every year"), of("every 3 months"), of("every quarter"), of(TERMS), of("twice a month")), (Some(1.0), Some(4.0), Some(4.0), Some(3.0), Some(24.0)));
        assert_eq!((of("once"), of(""), of("every blue moon")), (None, None, None));
    }

    #[test]
    fn the_year_comes_from_the_lines_and_a_typed_amount_wins() {
        let lines = "- 2026-01-12 · 1400 · SLC RECEIPT · Loan\n- 2026-04-13 · 1420 · SLC RECEIPT · Loan\n- 2026-09-28 · 1500 · SLC RECEIPT · Loan\n\
            - 2026-10-01 · 250 · PAYER · Job\n- 2026-10-30 · 250 · PAYER · Job\n- 2026-12-01 · 250 · PAYER · Job\n- 2026-12-05 · 60 · X · Gifts\n- 2026-12-05 · 40 · X · Refund: Transport\n- 2026-12-06 · 500 · POT · Savings\n";
        let y = at("", lines, "2026-12-10");
        assert_eq!(y.list.iter().map(|e| (e.name.as_str(), e.amount, e.year, e.every.as_str(), e.next.as_str())).collect::<Vec<_>>(),
            [("Loan", 1500.0, 4500.0, TERMS, "2027-01-11"), ("Job", 250.0, 3000.0, "every month", "2027-01-01")]);
        assert_eq!((y.total, y.month), (7500.0, 625.0));
        // One of the two is typed, the other is off the list.
        let y = at("## Income\n- Student finance · £1,600 · 3 times a year · next 2027-01-11\n\n## Comes back\n- Job · stop · 2026-12-10\n", lines, "2026-12-10");
        assert_eq!((y.list.len(), y.total, y.list[0].found, y.list[0].last.as_str()), (1, 4800.0, false, "2026-09-28"));
        // In the spring the first two payments of the year of study count as they came.
        assert_eq!(at("", "- 2026-09-28 · 1500 · STUDENT LOANS CO\n- 2027-01-11 · 1500 · STUDENT LOANS CO\n- 2027-04-12 · 1530 · STUDENT LOANS CO\n", "2027-04-20").total, 4530.0);
        assert_eq!(at("", lines, "2027-12-10").total, 0.0, "nothing came for a year");
        assert_eq!(at("## Income\n- Prize · £50 · next 2026-12-30\n", "", "2026-12-10").total, 50.0);
    }
}
