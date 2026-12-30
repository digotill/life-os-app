//! The bills that come now: those of the plan, without the ones that stopped, and what the lines show by themselves. The page works them
//! out in books.ts (`repeats`) and back.ts (`comes`); this is the same count for Overview and Jarvis, so all of them have one sum left.

use super::{aside, names, refund_for, Bill, Plan, Tx};
use chrono::{Datelike, Months, NaiveDate};

/// After so many days without it a payment is gone.
const LATE: i64 = 6;
type Paid<'a> = (NaiveDate, &'a Tx);
struct Repeat { name: String, amount: f64, last: NaiveDate, cat: String, year: bool, gone: bool }

/// The place in a bank line: "VIS BASKETTO STORES 1234 LONDON" is "BASKETTO STORES".
fn place(desc: &str) -> String {
    const CODES: [&str; 12] = ["vis", "cr", "bp", "dd", "so", "obp", "atm", "tfr", "int'l", "card", ")))", ""];
    let all: Vec<&str> = desc.split_whitespace().collect();
    let from = all.iter().enumerate().position(|(i, w)| i + 1 == all.len() || !CODES.contains(&w.to_lowercase().as_str())).unwrap_or(0);
    all[from..].iter().enumerate().take(4).take_while(|(i, w)| *i == 0 || !w.contains(|c: char| c.is_ascii_digit() || c == '…')).map(|(_, w)| *w).collect::<Vec<_>>().join(" ")
}
/// The place of a payment that comes back, without what is new in it each time. As `brand` in books.ts.
fn brand(desc: &str) -> String {
    const CODES: [&str; 11] = ["vis", "cr", "bp", "dd", "so", "obp", "atm", "tfr", "int'l", "card", ")))"];
    let number = |w: &str| { let d = w.trim_start_matches('…'); d.len() >= 3 && d.chars().all(|c| c.is_ascii_digit()) };
    let mut words = vec![];
    for w in desc.split_whitespace() {
        // "Prime*2K4RT7": the end is another one each time. "RIDER *ONE" and "BRAINY* HELPER" stay.
        if let Some((head, _)) = w.split_once('*').filter(|(h, t)| !h.is_empty() && !t.is_empty()) { words.push(head); break; }
        words.push(w);
    }
    let from = words.iter().position(|w| !CODES.contains(&w.to_lowercase().as_str()) && !number(w)).unwrap_or(0);
    Some(place(&words[from..].join(" "))).filter(|p| !p.is_empty()).unwrap_or_else(|| place(desc))
}
fn like(a: &Tx, b: &Tx) -> bool { (0.7..=1.3).contains(&(b.amount / a.amount)) }
/// `b` came a month before `a`, for about the same.
fn step(a: Paid, b: Paid) -> bool { (24..=38).contains(&(a.0 - b.0).num_days()) && like(a.1, b.1) }

fn repeats(all: &[Paid], until: NaiveDate) -> Vec<Repeat> {
    let mut by: Vec<(String, Vec<Paid>)> = vec![];
    for p in all.iter().filter(|p| p.1.amount < 0.0 && !aside(&p.1.cat) && refund_for(&p.1.cat).is_none()) {
        let key = brand(&p.1.desc).to_lowercase();
        match by.iter_mut().find(|b| b.0 == key) { Some(b) => b.1.push(*p), None => by.push((key, vec![*p])) }
    }
    let say = |last: Paid, year: bool| {
        let due = last.0.checked_add_months(Months::new(if year { 12 } else { 1 }))?;
        let late = (until - due).num_days();
        let repaid = || all.iter().any(|p| p.0 >= last.0 && p.1.amount >= -last.1.amount * 0.5 && p.1.amount <= -last.1.amount + 0.005 && names(&p.1.desc, &brand(&last.1.desc)));
        (late <= 45).then(|| Repeat { name: brand(&last.1.desc), amount: -last.1.amount, last: last.0, cat: last.1.cat.clone(), year, gone: late > LATE || repaid() })
    };
    let mut out = vec![];
    for (_, mut l) in by {
        l.sort_by_key(|p| std::cmp::Reverse(p.0)); // the newest first
        let kind = l[0].1.cat.to_lowercase();
        if l.len() > 1 && l.windows(2).all(|w| ((w[0].0 - w[1].0).num_days() - 365).abs() < 16 && like(w[0].1, w[1].1)) { out.extend(say(l[0], true)); continue; }
        if kind.contains("subscri") || kind.contains("membership") {
            let mut used = vec![false; l.len()];
            for first in 0..l.len() {
                if used[first] { continue; }
                let mut run = vec![first];
                loop {
                    let at = l[run[run.len() - 1]];
                    let off = |i: &usize| ((l[*i].1.amount - at.1.amount).abs(), (((at.0 - l[*i].0).num_days() - 30).abs()) as f64);
                    match (0..l.len()).filter(|i| !used[*i] && step(at, l[*i])).min_by(|a, b| off(a).partial_cmp(&off(b)).unwrap_or(std::cmp::Ordering::Equal)) { Some(i) => run.push(i), None => break }
                }
                if run.len() > 1 { for i in &run { used[*i] = true; } out.extend(say(l[first], false)); }
            }
            continue;
        }
        let run = 1 + l.windows(2).take_while(|w| step(w[0], w[1])).count();
        if run >= 3 && l.iter().filter(|p| p.0 >= l[run - 1].0).count() <= run { out.extend(say(l[0], false)); }
    }
    out.sort_by(|a, b| b.amount.total_cmp(&a.amount));
    out
}

pub fn comes(plan: &Plan, txs: &[Tx], today: NaiveDate) -> Vec<Bill> {
    let day = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
    let all: Vec<Paid> = txs.iter().filter(|t| t.cur.is_empty() && !t.twice && !t.cash).filter_map(|t| Some((day(&t.date).filter(|d| *d <= today)?, t))).collect();
    let until = all.iter().map(|p| p.0).max().unwrap_or(today);
    let word = |name: &str, what: &str| plan.back.iter().rev().find(|b| b.what != "trial" && b.name.trim().eq_ignore_ascii_case(name.trim())).filter(|b| b.what == what).and_then(|b| day(&b.date));
    let mut found: Vec<Option<Repeat>> = repeats(&all, until).into_iter().map(Some).collect();
    let mut out = vec![];
    for b in &plan.bills {
        let r = found.iter_mut().find(|r| r.as_ref().is_some_and(|r| names(&r.name, &b.name) || names(&r.name, &b.words) || names(&r.cat, &b.name))).and_then(Option::take);
        let last = all.iter().filter(|p| p.1.amount < 0.0 && super::pays(b, p.1)).map(|p| p.0).max();
        let missed = b.every.is_empty() && last.and_then(|l| l.checked_add_months(Months::new(1))).is_some_and(|d| (until - d).num_days() > LATE);
        if !missed || word(r.as_ref().map_or(&b.name, |r| &r.name), "keep") > last { out.push(b.clone()); }
    }
    for r in found.into_iter().flatten() {
        let on = if word(&r.name, "stop").is_some() { word(&r.name, "stop") < Some(r.last) } else { !r.gone || word(&r.name, "keep") > Some(r.last) };
        if !on { continue; }
        let next = if r.year { r.last.checked_add_months(Months::new(12)).map(|d| d.to_string()).unwrap_or_default() } else { String::new() };
        out.push(Bill { line: 0, raw: String::new(), name: r.name.clone(), amount: r.amount, day: r.last.day(), group: String::new(), every: if r.year { "every year".into() } else { String::new() }, next, words: r.name });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::money::{parse_plan, parse_tx};

    /// The same payments as in tests/money-books.test.mjs, "bills and what the lines show are one list".
    #[test]
    fn the_bills_are_those_of_the_page() {
        let line = |d: &str, n: f64, desc: &str, cat: &str| format!("- {d} · -{n} · {desc} · {cat}\n");
        let sub = |desc: &str, days: &[&str], n: f64| days.iter().map(|d| line(d, n, desc, "Subscriptions")).collect::<String>();
        let lines = sub("VIEWTUBE EXTRA", &["2026-10-20", "2026-11-20"], 13.0) + &sub("PARCEL PRIME", &["2026-09-05", "2026-10-05"], 9.0) + &sub("BOT APP", &["2026-11-01", "2026-12-01"], 18.0) + &line("2026-12-02", 30.0, "GYM CLUB", "Health");
        let of = |back: &str, more: &str| {
            let plan = format!("## Bills\n- Phone · £20 · day 5\n- Gym · £30 · day 2\n- Course · £240 · every year, next 2026-09-28\n- Video · £13 · day 20 · as VIEWTUBE EXTRA\n\n## Comes back\n{back}");
            comes(&parse_plan(&plan), &parse_tx(&(lines.clone() + more)), NaiveDate::from_ymd_opt(2026, 12, 10).unwrap()).iter().map(|b| b.name.clone()).collect::<Vec<_>>().join(", ")
        };
        assert_eq!(of("", ""), "Phone, Gym, Course, Video, BOT APP");
        assert_eq!(of("- Parcel prime · keep · 2026-12-09\n", ""), "Phone, Gym, Course, Video, BOT APP, PARCEL PRIME");
        assert_eq!(of("- BOT APP · stop · 2026-12-09\n", ""), "Phone, Gym, Course, Video");
        assert_eq!(of("- BOT APP · stop · 2026-11-09\n", ""), "Phone, Gym, Course, Video, BOT APP", "paid after he said that it is gone");
        assert_eq!(of("", &(line("2026-08-20", 5.0, "MARKET", "Fun") + &line("2026-09-20", 60.0, "MARKET", "Fun") + &line("2026-10-20", 9.0, "MARKET", "Fun"))), "Phone, Gym, Course, Video, BOT APP");
        // The code after the star is new each month, and so is the number; money back is the end of it.
        let of = |more: &str| comes(&parse_plan(""), &parse_tx(&(line("2026-10-30", 9.0, "VIS Parcel Prime*2K4RT7 parcel.example/pm", "Subscriptions") + &line("2026-11-30", 9.0, "VIS Parcel Prime*QWERTY parcel.example/pm", "Subscriptions") + &line("2026-11-04", 18.0, "VIS INT'L 0012345678 BRAINY* HELPER CARDIFF 4", "Subscriptions") + &line("2026-12-04", 22.0, "VIS INT'L 0087654321 BRAINY* HELPER CARDIFF 4", "Subscriptions") + more)), NaiveDate::from_ymd_opt(2026, 12, 16).unwrap()).iter().map(|b| b.name.clone()).collect::<Vec<_>>().join(", ");
        assert_eq!(of(""), "BRAINY* HELPER CARDIFF, Parcel Prime");
        assert_eq!(of("- 2026-12-08 · 9 · CR PARCEL PRIME · Refund: Subscriptions\n"), "BRAINY* HELPER CARDIFF");
        assert_eq!((place("VIS LAMP SHOP 1234 LONDON"), place("CR"), place("VIS BIRTHDAY CARD SHOP 12"), place("7 STARS BAR"), place("")), ("LAMP SHOP".into(), "CR".into(), "BIRTHDAY CARD SHOP".into(), "7 STARS BAR".into(), String::new()));
    }
}
