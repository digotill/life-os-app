//! Money as plain Markdown in OneDrive\01_Personal\Life OS\money:
//!   money.md      `## Income` `- My pay · £2,850 · every 2 weeks · next 2026-12-23`, `## Bills` `- Rent · £1,650 · day 1 · Home` or
//!                 `- Gym · £240 · every year, next 2027-05-14 · Health · as GYM CLUB`,
//!                 `## Plan` `- Groceries · £300`, a `Savings: £600` line, and `## Comes back` `- Music app · keep · 2026-12-23`
//!                 (`keep` or `stop`, and the day it was said) or `- Film app · trial · 2027-01-02` (its last day), and
//!                 `## Stands twice` `- 2026-11-07 to 2026-11-09 · once`: lines of two statements that count once, or `real`
//!   YYYY-MM.md    one month: `- 2026-12-14 · -38.20 · Farmers market · Groceries` (negative = money out)
//!   rules.md      the labels of the lines, see `Labels`; `- NORTH FUND → Passed on` names an account outside, see `came_in`; and what was once said under `## Only you know`
//!   accounts.md   `## Bank`, then one line per month: `- 2026-12: 1234.56` at its end, or `- 2026-12-10: 1234.56` on that day.
//!                 `Words: SJF, ST JONAS` under the name says which payments go to that account, `Kind: savings` that it holds savings
//! An amount in a month or in accounts.md can be in reais: `R$ 1.234,56`. It is shown as it is and is in no sum.
//! `sheet.rs` reads the kinds and targets from the user's own Cashflow.xlsx.
//! Writes touch only their own lines. The lines of a month are what the bank said: a label never changes them, it is a rule.

use crate::notes::{item, read, root, write_atomic};
use chrono::{Datelike, NaiveDate};
use serde::Serialize;
use std::{collections::{BTreeMap, HashMap}, path::{Path, PathBuf}};

mod comes;
mod sheet;
mod twice;
pub mod papers;
pub mod waiting;
mod year;

type R<T> = Result<T, String>;
const SEP: &str = " · ";

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Tx {
    pub line: usize, pub raw: String, pub date: String, pub amount: f64, pub desc: String, pub cat: String,
    /// `R$` for reais, empty for pounds.
    #[serde(skip_serializing_if = "str::is_empty")] pub cur: &'static str,
    /// Nobody said this label: the page says that it is a guess.
    #[serde(skip_serializing_if = "std::ops::Not::not")] pub guess: bool,
    /// The label is for this line alone, not for its place.
    #[serde(skip_serializing_if = "std::ops::Not::not")] pub own: bool,
    /// A second copy of a line, so it is in no sum. See `twice`.
    #[serde(skip_serializing_if = "std::ops::Not::not")] pub twice: bool,
    /// Paid in cash: no account and no statement has it.
    #[serde(skip_serializing_if = "std::ops::Not::not")] pub cash: bool,
    /// It looks like a second copy, and nobody said yet. The days of all that look so with it.
    #[serde(skip_serializing_if = "String::is_empty")] pub maybe: String,
}
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Income { pub line: usize, pub raw: String, pub name: String, pub amount: f64, pub every: String, pub next: String }
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Bill {
    pub line: usize, pub raw: String, pub name: String, pub amount: f64, pub day: u32, pub group: String,
    /// How often it comes when that is not each month, and a day on which it does: `every year, next 2027-05-14`.
    #[serde(skip_serializing_if = "String::is_empty")] pub every: String,
    #[serde(skip_serializing_if = "String::is_empty")] pub next: String,
    /// `as VIEWTUBE EXTRA`: how the bank writes it, when its name is another one.
    #[serde(skip_serializing_if = "String::is_empty")] pub words: String,
}
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Cat { pub line: usize, pub raw: String, pub name: String, pub amount: f64 }
/// What the user said about a payment that comes back: `keep`, `stop` or `trial`.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Back { pub line: usize, pub raw: String, pub name: String, pub what: String, pub date: String }
/// What the user said of lines that stand twice on these days: `once` or `real`.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Said { pub from: String, pub to: String, pub what: String }
#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Plan { pub income: Vec<Income>, pub bills: Vec<Bill>, pub plan: Vec<Cat>, pub savings: f64, pub back: Vec<Back>, #[serde(skip)] said: Vec<Said> }
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Balance {
    pub month: String,
    /// The day it was typed on. Empty: it is that of the end of the month.
    #[serde(skip_serializing_if = "String::is_empty")] pub day: String,
    pub amount: f64, #[serde(skip_serializing_if = "str::is_empty")] pub cur: &'static str,
}
/// `words`: what a payment to this account says in the bank lines, when its name is not enough.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Account {
    pub name: String, pub months: Vec<Balance>, pub words: Vec<String>,
    /// `Kind: savings` stands under its name, so its balance is apart from the money for each day, whatever it is called.
    #[serde(skip_serializing_if = "std::ops::Not::not")] pub saver: bool,
}

// ---------- numbers and dates ----------

/// Digits with their signs for thousands and decimals: `1,234.56`, `1.234,56`, `12,50`. One point and three digits is 1.234, as before.
fn decimal(t: &str) -> Option<f64> {
    let (comma, point) = (t.rfind(','), t.rfind('.'));
    let grouped = |sep: char| t.split(sep).skip(1).all(|g| g.len() == 3);
    let t = match (comma, point) {
        (Some(c), Some(p)) if c > p => t.replace('.', "").replace(',', "."),
        (Some(_), None) if !grouped(',') => t.replacen(',', ".", 1),
        (None, Some(_)) if t.matches('.').count() > 1 && grouped('.') => t.replace('.', ""),
        _ => t.replace(',', ""),
    };
    if !t.starts_with(|c: char| c.is_ascii_digit() || c == '.') { return None; } // no "inf", no second sign
    t.parse().ok().filter(|v: &f64| v.is_finite())
}

/// An amount and its currency: `R$` for reais, else empty for pounds. In reais `1.234` is a thousand and more.
fn money(s: &str) -> Option<(f64, &'static str)> {
    let up = s.to_uppercase();
    if !up.contains("R$") && !up.contains("BRL") { return Some((amount(s)?, "")); }
    let t = up.replace("R$", "").replace("BRL", "");
    let t = t.trim();
    let one = t.split_once('.').is_some_and(|(_, r)| r.len() == 3 && r.chars().all(|c| c.is_ascii_digit()));
    Some((amount(&if one { t.replace('.', "") } else { t.to_string() })?, "R$"))
}

/// `£1,650`, `-38.20`, `(12.50)`, `12.50 DR`, `£-5`; DR or a minus is out, CR is in.
pub fn amount(s: &str) -> Option<f64> {
    let mut t: String = s.trim().replace('\u{2212}', "-").replace(['£', ' ', '\u{a0}'], "");
    let mut neg = false;
    let up = t.to_uppercase();
    if up.ends_with("DR") { neg = true; t.truncate(t.len() - 2); } else if up.ends_with("CR") { t.truncate(t.len() - 2); }
    if t.starts_with('(') && t.ends_with(')') { neg = true; t = t[1..t.len() - 1].to_string(); }
    if let Some(r) = t.strip_prefix('-') { neg = !neg || up.ends_with("CR"); t = r.to_string(); }
    let t = t.strip_prefix('+').unwrap_or(&t);
    let v = decimal(t)?;
    Some(((if neg { -v.abs() } else { v }) * 100.0).round() / 100.0)
}

pub fn date(s: &str) -> Option<String> {
    let s = s.trim();
    // %Y also takes "26", as the year 0026: a year before 1900 is a short year, so the %y forms get their turn.
    ["%d/%m/%Y", "%Y-%m-%d", "%d-%m-%Y", "%Y/%m/%d", "%d %b %Y", "%d/%m/%y", "%d-%m-%y", "%d %b %y"].iter()
        .filter_map(|f| NaiveDate::parse_from_str(s, f).ok()).find(|d| d.year() >= 1900).map(|d| d.format("%Y-%m-%d").to_string())
}

fn month_ok(m: &str) -> R<()> {
    let ok = m.len() == 7 && NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d").is_ok();
    if ok { Ok(()) } else { Err("Not a month".into()) }
}
pub(crate) fn month_path(dir: &Path, m: &str) -> R<PathBuf> { month_ok(m)?; Ok(dir.join(format!("{m}.md"))) }
fn clean(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ").replace(SEP, " - ") }

// ---------- files ----------

pub fn parse_tx(text: &str) -> Vec<Tx> {
    text.lines().enumerate().filter_map(|(line, raw)| {
        let p: Vec<&str> = item(raw)?.split(SEP).map(str::trim).collect();
        if p.len() < 3 { return None; }
        let (amount, cur) = money(p[1])?;
        Some(Tx { line, raw: raw.to_string(), date: date(p[0])?, amount, cur, desc: p[2].to_string(), cat: p.get(3).unwrap_or(&"").to_string(), guess: false, own: false, twice: false, cash: p.get(4) == Some(&"cash"), maybe: String::new() })
    }).collect()
}

fn tx_line(d: &str, a: f64, desc: &str, cat: &str) -> String {
    let base = format!("- {d}{SEP}{a:.2}{SEP}{}", clean(desc));
    if cat.trim().is_empty() { base } else { format!("{base}{SEP}{}", clean(cat)) }
}

/// Long numbers, such as an account or a card, show their last 3 digits: `…678`. A sort code with dashes and a card in groups
/// of four are one number. A date and a sum of money are none.
pub(crate) fn mask(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let digit = |i: usize| c.get(i).is_some_and(char::is_ascii_digit);
    let (mut out, mut i) = (String::new(), 0);
    while i < c.len() {
        if !digit(i) { out.push(c[i]); i += 1; continue; }
        let (mut groups, mut at) = (vec![], i); // the groups of digits from here on, with one space or dash between two
        loop {
            let from = at;
            while digit(at) { at += 1; }
            groups.push((from, at));
            if !matches!(c.get(at), Some(' ' | '-')) || !digit(at + 1) { break; }
            at += 1;
        }
        let of = |n: usize| groups.iter().filter(|g| g.1 - g.0 == n).count();
        let one = of(4) > 2 || (groups.len() == 3 && of(2) == 3 && c[groups[0].1] == '-');
        let end = if one { at } else { groups[0].1 };
        let sum = !one && (i > 0 && matches!(c[i - 1], '£' | '$') || (i > 1 && matches!(c[i - 1], '.' | ',') && digit(i - 2)) || (matches!(c.get(end), Some('.' | ',')) && digit(end + 1)));
        if one || (end - i > 5 && !sum) {
            let all: Vec<char> = c[i..end].iter().filter(|x| x.is_ascii_digit()).copied().collect();
            out.push('…');
            out.extend(&all[all.len() - 3..]);
        } else { out.extend(&c[i..end]); }
        i = end;
    }
    out
}

// ---------- labels ----------

/// One line of rules.md. The first that fits wins, and a line's own label stands above the rules for its place.
///   `- BASKETTO → Groceries`                                  lines with these words, capitals do not count
///   `- + BASKETTO → Selling`                                  the same, only when money comes in
///   `- + PAYER, days 27 to 3 → Job?`                           the same, only on these days of a month; it can go over its end
///   `- 2026-12-14 · -38.20 · BASKETTO STORES 0001 → Gifts`    this line alone
///   `- kind: Takeaway → Eating out`                        every line of a kind
/// A label that ends in `?` is a guess, here and in a month.
#[derive(Debug, Clone, PartialEq)]
struct Rule { what: What, low: String, cat: String, guess: bool, days: Option<(u32, u32)> }
#[derive(Debug, Clone, Copy, PartialEq)]
enum What { Place { only_in: bool }, Line, Kind }

fn sure(cat: &str) -> (String, bool) { let c = cat.trim(); (c.trim_end_matches(['?', ' ']).to_string(), c.ends_with('?')) }

/// How rules.md names one line of a month.
fn key(t: &Tx) -> String { format!("{}{SEP}{}{:.2}{SEP}{}", t.date, t.cur, t.amount, mask(&t.desc)) }

/// A name in rules.md must hold no arrow, or the line reads as another rule.
fn no_arrow(s: &str) -> String { clean(&s.replace('→', "-").replace("->", "-")) }

fn rule(l: &str) -> Option<Rule> {
    let s = item(l)?;
    let (p, c) = s.rsplit_once('→').or_else(|| s.rsplit_once("->"))?;
    let (p, (cat, guess)) = (p.trim(), sure(c));
    let (what, low) = if let Some(k) = p.strip_prefix("kind:") { (What::Kind, k.trim().to_string()) }
        else if let Some(t) = parse_tx(&format!("- {p}")).first() { (What::Line, key(t)) }
        else if let Some(k) = p.strip_prefix("+ ") { (What::Place { only_in: true }, k.trim().to_string()) }
        else { (What::Place { only_in: false }, p.to_string()) };
    let (low, days) = match what { What::Place { .. } => days(&low).map_or((low.as_str(), None), |(l, d)| (l, Some(d))), _ => (low.as_str(), None) };
    (!low.is_empty() && !cat.is_empty()).then(|| Rule { what, low: low.to_lowercase(), cat, guess, days })
}

/// `PAYER, days 27 to 3` is `PAYER` on the 27th to the 3rd.
fn days(s: &str) -> Option<(&str, (u32, u32))> {
    let (words, d) = s.rsplit_once(", days ")?;
    let (a, b) = d.split_once(" to ")?;
    let day = |s: &str| s.trim().parse().ok().filter(|n| (1..=31).contains(n));
    Some((words.trim(), (day(a)?, day(b)?)))
}

/// Is `date` on one of these days of its month?
fn on(days: (u32, u32), date: &str) -> bool {
    let Some(d) = date.get(8..).and_then(|d| d.parse::<u32>().ok()) else { return false };
    if days.0 <= days.1 { (days.0..=days.1).contains(&d) } else { d >= days.0 || d <= days.1 }
}

/// Words of an account that holds savings. Money to or from it is no move that counts as nothing.
const SAVERS: [&str; 10] = [" saving ", " savings ", " saver ", " isa ", "investm", "premium bond", "st jonas", "st. jonas", "rainy day", " sjf "];
/// Where money comes from. Money in with any other label was paid back, and lowers that kind. The sheet and the plan add theirs.
const SOURCES: [&str; 17] = ["income", "salary", "wages", "pay", "job", "side job", "loan", "student loan", "grant", "gift", "gifts", "interest", "debt", "selling", "selling things", "benefits", "money in"];

/// `- + PAYER → Pay or travel`: this giver sends pay and also pays travel back, so each line gets a guess. See `pay_or_travel`.
const EITHER: &str = "Pay or travel";
const TRAVEL: [&str; 13] = ["transport", "travel", "train", "trains", "trainline", "rail", "railway", "uber", "bolt", "taxi", "bus", "tfl", "coach"];

/// Money that only passes through: it comes in and goes on to an account outside that rules.md names, `- NORTH FUND → Passed on`.
const PASSED: &str = "Passed on";
/// Interest that stays in the savings account. It never was in the account of each day, so no sum of that one has it.
const INTEREST: &str = "Savings interest";
/// The labels that are neither money earned nor money spent.
fn aside(cat: &str) -> bool { ["Savings", "Transfers", PASSED, INTEREST].iter().any(|a| a.eq_ignore_ascii_case(cat)) }

/// Finds where the money came from that went on: the line in with the same sum, up to two weeks before or three days after. It is a
/// guess, and what somebody said about that one line stands. A line in that has the label already goes with it first.
fn came_in(mut all: Vec<Tx>) -> Vec<Tx> {
    let day = |t: &Tx| NaiveDate::parse_from_str(&t.date, "%Y-%m-%d").unwrap_or_default();
    let mut used = std::collections::HashSet::new();
    for o in 0..all.len() {
        if all[o].cat != PASSED || all[o].amount >= 0.0 || all[o].cash { continue; }
        let best = (0..all.len()).filter(|i| {
            let (t, gap) = (&all[*i], (day(&all[o]) - day(&all[*i])).num_days());
            t.amount == -all[o].amount && t.cur == all[o].cur && (-3..=14).contains(&gap) && !used.contains(i) && (t.cat == PASSED || (!t.own && (t.guess || !aside(&t.cat))))
        }).min_by_key(|i| { let gap = (day(&all[o]) - day(&all[*i])).num_days(); (all[*i].cat != PASSED, gap < 0, gap.abs()) });
        let Some(i) = best else { continue };
        used.insert(i);
        if all[i].cat != PASSED { (all[i].cat, all[i].guess) = (PASSED.into(), true); }
    }
    all
}

/// Gives each line its label: what one line of rules.md says about it, else what stands on it, else the rule for its place.
pub struct Labels { rules: Vec<Rule>, sources: Vec<String>, pay: String, travel: String }

impl Labels {
    fn new(rules: &str, plan: &Plan, sheet: Option<&sheet::Sheet>) -> Labels {
        let more = plan.income.iter().map(|i| &i.name).chain(sheet.iter().flat_map(|s| &s.sources)).map(|s| s.to_lowercase());
        let rules: Vec<Rule> = rules.lines().filter_map(rule).collect();
        let said = rules.iter().filter_map(|r| income_of(&r.cat)).map(str::to_lowercase); // a kind that is income once is income
        let sources = SOURCES.iter().map(|s| s.to_string()).chain(more).chain(said).collect();
        let pay = sheet.iter().flat_map(|s| &s.sources).find(|s| ["job", "pay", "salary", "wages", "income"].contains(&s.to_lowercase().as_str())).cloned();
        let kinds = sheet.iter().flat_map(|s| s.kinds.iter().map(|k| &k.name)).chain(plan.plan.iter().map(|c| &c.name));
        let travel = kinds.into_iter().find(|k| names(k, "transport") || names(k, "travel")).cloned();
        Labels { sources, pay: pay.unwrap_or("Pay".into()), travel: travel.unwrap_or("Transport".into()), rules }
    }

    fn at(&self, t: &Tx) -> Option<&Rule> {
        let (low, seen, key) = (clean(&t.desc).to_lowercase(), clean(&mask(&t.desc)).to_lowercase(), key(t).to_lowercase());
        let fits = |r: &&Rule| match r.what {
            What::Line => r.low == key,
            What::Place { only_in } => t.cat.is_empty() && (!only_in || t.amount > 0.0) && r.days.is_none_or(|d| on(d, &t.date)) && (low.contains(&r.low) || seen.contains(&r.low)),
            What::Kind => false,
        };
        self.rules.iter().filter(|r| r.what == What::Line).find(fits).or_else(|| self.rules.iter().find(fits))
    }

    /// One name for savings and one for moves, the kind that took the place of another, and `Refund: Shopping` for money paid back.
    fn settle(&self, cat: &str, amount: f64) -> String {
        let (back, earned) = (refund_for(cat), income_of(cat));
        let mut c = back.or(earned).unwrap_or(cat).trim().to_string();
        for _ in 0..4 { // a kind can take the place of one that took the place of another
            let low = c.to_lowercase();
            let Some(r) = self.rules.iter().find(|r| r.what == What::Kind && r.low == low) else { break };
            c = r.cat.clone();
        }
        let low = c.to_lowercase();
        match low.as_str() {
            "" => c,
            "savings" | "saving" | "investments" | "investment" | "from savings" | "to savings" => "Savings".into(),
            "transfers" | "transfer" | "own account" | "own accounts" => "Transfers".into(),
            "passed on" | "pass on" | "pass-through" | "pass through" => PASSED.into(),
            "savings interest" | "interest on savings" => INTEREST.into(),
            "pay or travel" => EITHER.into(),
            _ if back.is_some() || (amount > 0.0 && earned.is_none() && !self.sources.contains(&low)) => format!("Refund: {c}"),
            _ => c,
        }
    }

    /// The line as the pages see it: with its label, and no long number.
    fn set(&self, t: &Tx) -> Tx {
        let r = self.at(t);
        let own = r.map_or(!t.cat.is_empty(), |r| r.what == What::Line);
        let (named, mut guess) = r.map_or_else(|| sure(&t.cat), |r| (r.cat.clone(), r.guess));
        let mut cat = self.settle(&named, t.amount);
        if !own {
            let words = format!(" {} ", clean(&t.desc).to_lowercase());
            // `Own account` is what the page writes when the user picks it, so it stands.
            let interest = t.amount > 0.0 && words.contains(" interest ");
            if (cat.is_empty() || named.eq_ignore_ascii_case("transfers") || (interest && named.eq_ignore_ascii_case("interest"))) && SAVERS.iter().any(|w| words.contains(w)) {
                (cat, guess) = (if interest { INTEREST } else { "Savings" }.into(), true);
            }
            // A rule made for spending there: money that comes from there is a refund, or not. A rule for money in is no guess.
            guess |= refund_for(&cat).is_some() && refund_for(&named).is_none() && r.is_some_and(|r| r.what == What::Place { only_in: false });
        }
        Tx { desc: mask(&t.desc), raw: mask(&t.raw), cat, guess, own, ..t.clone() }
    }

    /// Guesses what a giver sent who sends pay and pays travel back too. Travel: there were trains or taxis in the two weeks before, and
    /// the sum is no more than they cost. Else it is pay from the 28th to the 3rd. On another day travel near it is enough, and
    /// with none of it the line has no kind, so the page asks.
    fn pay_or_travel(&self, mut all: Vec<Tx>) -> Vec<Tx> {
        if !all.iter().any(|t| t.cat == EITHER) { return all; }
        let day = |t: &Tx| NaiveDate::parse_from_str(&t.date, "%Y-%m-%d").unwrap_or_default();
        let went: Vec<(NaiveDate, f64)> = all.iter().filter(|t| t.amount < 0.0 && t.cur.is_empty() && self.travels(t)).map(|t| (day(t), -t.amount)).collect();
        for t in all.iter_mut().filter(|t| t.cat == EITHER) {
            let near: f64 = went.iter().filter(|w| (-3..=14).contains(&(day(t) - w.0).num_days())).map(|w| w.1).sum();
            let cat = if t.amount < 0.0 || !t.cur.is_empty() { String::new() }
                else if near > 0.0 && t.amount <= near * 1.05 { format!("Refund: {}", self.travel) }
                else if on((28, 3), &t.date) { self.pay.clone() }
                else if near > 0.0 { format!("Refund: {}", self.travel) } else { String::new() };
            (t.guess, t.cat) = (!cat.is_empty(), cat);
        }
        all
    }
    fn travels(&self, t: &Tx) -> bool {
        t.cat.eq_ignore_ascii_case(&self.travel) || (!names(&t.desc, "eats") && !aside(&t.cat) && TRAVEL.iter().any(|w| names(&t.desc, w) || names(&t.cat, w)))
    }

    /// All lines with their labels, in the order they came.
    fn all(&self, lines: &[Tx]) -> Vec<Tx> { came_in(self.pay_or_travel(lines.iter().map(|t| self.set(t)).collect())) }
}

/// Are these words in the text, whole and one after the other? "Rent" is not in "Current Goods". As `names` in money-logic.ts.
fn names(text: &str, words: &str) -> bool {
    let of = |s: &str| crate::ask::folded(s).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect::<Vec<_>>();
    let (t, w) = (of(text), of(words));
    !w.is_empty() && t.windows(w.len()).any(|x| x == w)
}

/// Does this line pay the bill? Its kind has the name of the bill, or its words have it and the sum is about that of the bill.
/// As `pays` in money-logic.ts.
fn pays(b: &Bill, t: &Tx) -> bool {
    let kind = refund_for(&t.cat).unwrap_or(&t.cat);
    names(kind, &b.name) || ((names(&t.desc, &b.name) || names(&t.desc, &b.words)) && t.amount.abs() >= b.amount * 0.5 && t.amount.abs() <= b.amount * 2.0)
}

/// `Income: Lessons` is what the page writes when the user says that a new kind is money he earned.
fn income_of(cat: &str) -> Option<&str> {
    let (head, rest) = cat.split_once(':')?;
    (head.trim().eq_ignore_ascii_case("income") && !rest.trim().is_empty()).then_some(rest.trim())
}

/// The category a refund line pays back: rules.md's `- Mum → Refund: Transport` gives it `Refund: Transport`. As refundFor in money-logic.ts.
pub fn refund_for(cat: &str) -> Option<&str> {
    let (head, rest) = cat.split_once(':')?;
    let rest = rest.trim();
    (matches!(head.trim().to_lowercase().as_str(), "refund" | "refunds") && !rest.is_empty()).then_some(rest)
}

/// rules.md with one more rule, after the others and before the answers.
fn and(text: &str, l: &str) -> String {
    let (rules, answers) = text.split_at(text.find(&format!("## {ASK}")).unwrap_or(text.len()));
    let head = if rules.trim().is_empty() { "# Category rules\n\n" } else { "" };
    let gap = if rules.is_empty() || rules.ends_with('\n') { "" } else { "\n" };
    if answers.is_empty() { format!("{head}{rules}{gap}{l}\n") } else { format!("{head}{}\n{l}\n\n{answers}", rules.trim_end()) }
}

/// Puts `new` where the first line of rules.md stands that `same` knows, else at the end.
fn put_rule(text: &str, new: &str, same: impl Fn(&Rule) -> bool) -> String {
    let mut v: Vec<&str> = text.lines().collect();
    match v.iter().position(|l| rule(l).is_some_and(|r| same(&r))) {
        Some(i) => { v[i] = new; v.join("\n") + "\n" }
        None => and(text, new),
    }
}

/// The first rule that fits wins, so a new one for a place goes above it, and one with the same words changes in place.
fn put_place(text: &str, t: &Tx, pattern: &str, cat: &str) -> String {
    let (low, only_in) = (pattern.to_lowercase(), t.amount > 0.0);
    let new = format!("- {}{pattern} → {cat}", if only_in { "+ " } else { "" });
    let (d, seen) = (clean(&t.desc).to_lowercase(), clean(&mask(&t.desc)).to_lowercase());
    let mut v: Vec<&str> = text.lines().collect();
    let found = v.iter().enumerate().find_map(|(i, l)| {
        let r = rule(l)?;
        let What::Place { only_in: theirs } = r.what else { return None };
        ((only_in || !theirs) && [&d, &seen, &low].iter().any(|x| x.contains(&r.low))).then_some((i, theirs == only_in && r.low == low && r.days.is_none()))
    });
    match found {
        Some((i, true)) => v[i] = &new,
        Some((i, false)) => v.insert(i, &new),
        None => return and(text, &new),
    }
    v.join("\n") + "\n"
}

fn heading(l: &str) -> Option<String> { Some(l.strip_prefix("## ")?.trim().to_lowercase()) }

pub fn parse_plan(text: &str) -> Plan {
    let (mut p, mut sec) = (Plan::default(), String::new());
    for (line, l) in text.lines().enumerate() {
        if let Some(h) = heading(l) { sec = h; continue; }
        if let Some(v) = l.trim().strip_prefix("Savings:") { p.savings = amount(v).unwrap_or(0.0); continue; }
        let Some(it) = item(l) else { continue };
        let f: Vec<&str> = it.split(SEP).map(str::trim).collect();
        if sec == "comes back" {
            if let (Some(what), Some(d)) = (f.get(1), f.get(2).and_then(|d| date(d))) { p.back.push(Back { line, raw: l.to_string(), name: f[0].to_string(), what: what.to_lowercase(), date: d }); }
            continue;
        }
        if sec == "stands twice" {
            if let (Some((from, to)), Some(what)) = (f[0].split_once(" to "), f.get(1)) && let (Some(from), Some(to)) = (date(from), date(to)) { p.said.push(Said { from, to, what: what.to_lowercase() }); }
            continue;
        }
        let Some(a) = f.get(1).and_then(|a| amount(a)) else { continue };
        let (name, raw) = (f[0].to_string(), l.to_string());
        match sec.as_str() {
            "income" => {
                // "next 2026-12-30" says itself what it is, also on a line that has no "every 2 weeks".
                let at = (2..f.len()).find(|i| f[*i].starts_with("next ")).unwrap_or(3);
                p.income.push(Income { line, raw, name, amount: a, every: f.get(2).filter(|_| at != 2).unwrap_or(&"").to_string(), next: f.get(at).map(|n| n.trim_start_matches("next ").to_string()).unwrap_or_default() })
            }
            "bills" => p.bills.push(bill(line, raw, name, a, &f)),
            "plan" => p.plan.push(Cat { line, raw, name, amount: a }),
            _ => {}
        }
    }
    p
}

/// `day 5` for each month, else how often and one of its days: `every year, next 2027-05-14`.
fn bill(line: usize, raw: String, name: String, amount: f64, f: &[&str]) -> Bill {
    let when = f.get(2).copied().unwrap_or("");
    let (every, next) = when.split_once(", next ").and_then(|(e, d)| Some((e.trim().to_string(), date(d)?))).filter(|(e, _)| year::per_year(e).is_some()).unwrap_or_default();
    let day = if next.is_empty() { when.trim_start_matches("day ").split(|c: char| !c.is_ascii_digit()).next() } else { next.get(8..) };
    let words = f.iter().skip(3).find_map(|w| w.strip_prefix("as ")).unwrap_or("").to_string();
    Bill { line, raw, name, amount, day: day.and_then(|d| d.parse().ok()).unwrap_or(1), group: f.get(3).filter(|g| !g.starts_with("as ")).unwrap_or(&"").to_string(), every, next, words }
}

/// Puts `new` after the last line of the `## heading` section, making the section when it is missing.
pub fn section_add(text: &str, head: &str, new: &str) -> String {
    let mut v: Vec<String> = text.lines().map(String::from).collect();
    let at = v.iter().position(|l| heading(l).as_deref() == Some(&head.to_lowercase()));
    match at {
        Some(i) => {
            let mut end = i + 1;
            while end < v.len() && !v[end].starts_with("## ") { end += 1; }
            while end > i + 1 && v[end - 1].trim().is_empty() { end -= 1; }
            v.insert(end, new.to_string());
            if end + 1 < v.len() && v[end + 1].starts_with("## ") { v.insert(end + 1, String::new()); }
        }
        None => {
            while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
            if !v.is_empty() { v.push(String::new()); }
            v.push(format!("## {head}"));
            v.push(new.to_string());
        }
    }
    let mut s = v.join("\n"); s.push('\n'); s
}

/// Fields a line of this section has; hand-written fields past them are kept when the line is edited.
fn known_fields(sec: &str) -> Option<usize> { match sec { "income" | "bills" => Some(4), "plan" => Some(2), _ => None } }

/// Replaces the fields of one plan line with `new`; the bullet, the indent and any extra hand-written fields stay.
pub fn plan_edit(text: &str, line: usize, raw: &str, new: &str) -> R<String> {
    let mut v: Vec<String> = text.lines().map(String::from).collect();
    crate::home::check(&v, line, raw)?;
    let sec = v[..line].iter().rev().find_map(|l| heading(l)).unwrap_or_default();
    let known = known_fields(&sec).ok_or("Not a plan line")?;
    let mut f: Vec<String> = new.split(SEP).map(clean).collect();
    if f[0].is_empty() || f.get(1).and_then(|a| amount(a)).is_none() { return Err("Add a name and an amount".into()); }
    let old: Vec<&str> = item(raw).ok_or("Not a list item")?.split(SEP).map(str::trim).collect();
    let again = f.len() > known; // it says itself how the bank writes the name
    if old.len() > known { if !again { f.resize(known, String::new()); } f.extend(old[known..].iter().filter(|s| !(again && s.starts_with("as "))).map(|s| s.to_string())); }
    let t = raw.trim_start();
    v[line] = format!("{}{}", &raw[..raw.len() - t.len() + 2], f.join(SEP));
    let mut s = v.join("\n"); s.push('\n'); Ok(s)
}

fn append_lines(p: &Path, title: &str, add: &[String]) -> R<()> {
    let mut t = read(p)?;
    if t.trim().is_empty() { t = format!("# {title}\n\n"); } else if !t.ends_with('\n') { t.push('\n'); }
    for l in add { t.push_str(l); t.push('\n'); }
    write_atomic(p, &t)
}

// ---------- balances ----------

const ACCOUNTS: [&str; 2] = ["Bank", "Savings"];

/// A `- 2026-12: 1234.56` line, or one with its day, `- 2026-12-10: 1234.56`.
fn balance(l: &str) -> Option<Balance> {
    let (m, a) = item(l)?.split_once(':')?;
    let (month, day) = when(m.trim()).ok()?;
    let (amount, cur) = money(a)?;
    Some(Balance { month, day, amount, cur })
}

/// `2026-12` or `2026-12-10` as its month and its day.
fn when(s: &str) -> R<(String, String)> {
    if s.len() == 10 && NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok() { return Ok((s[..7].into(), s.into())); }
    month_ok(s)?;
    Ok((s.into(), String::new()))
}

/// Every `## Name` with its months, oldest first; a month written twice keeps its last day, then its last line. A name written twice is one account.
pub fn parse_accounts(text: &str) -> Vec<Account> {
    let mut out: Vec<Account> = vec![];
    let mut at = 0;
    for l in text.lines() {
        if let Some(h) = l.strip_prefix("## ") {
            let name = h.trim();
            at = out.iter().position(|a| a.name.to_lowercase() == name.to_lowercase()).unwrap_or(out.len());
            if at == out.len() { out.push(Account { name: name.to_string(), months: vec![], words: vec![], saver: false }); }
            continue;
        }
        let Some(a) = out.get_mut(at) else { continue };
        if l.trim().strip_prefix("Kind:").is_some_and(|k| k.trim().eq_ignore_ascii_case("savings")) { a.saver = true; }
        else if let Some(w) = l.trim().strip_prefix("Words:") { a.words = w.split(',').map(clean).filter(|w| !w.is_empty()).collect(); }
        else if let Some(b) = balance(l) {
            let end = |b: &Balance| if b.day.is_empty() { "9".to_string() } else { b.day.clone() }; // the end of the month comes after its days
            if a.months.iter().any(|m| m.month == b.month && end(m) > end(&b)) { continue; }
            a.months.retain(|m| m.month != b.month);
            a.months.push(b);
        }
    }
    for a in &mut out { a.months.sort_by(|a, b| a.month.cmp(&b.month)); }
    if out.is_empty() { out = ACCOUNTS.map(|n| Account { name: n.to_string(), months: vec![], words: vec![], saver: false }).into(); }
    out
}

/// The lines of an account that `fits` knows.
fn in_account(v: &[String], name: &str, fits: impl Fn(&str) -> bool) -> Vec<usize> {
    let (want, mut inside) = (clean(name).to_lowercase(), false);
    v.iter().enumerate().filter(|(_, l)| { if let Some(h) = heading(l) { inside = h == want; return false; } inside && fits(l) }).map(|(i, _)| i).collect()
}

/// Writes the balance of a month of one account, in the currency its newest line has. `on` is the month, for its end, or a day. It
/// stands in the place of the one that counted for this month. Every other line stays.
pub fn set_balance(text: &str, name: &str, on: &str, a: f64) -> R<String> {
    let (month, day) = when(on)?;
    let name = clean(name);
    if name.is_empty() || !a.is_finite() { return Err("Add an amount".into()); }
    let text = if text.trim().is_empty() { format!("# Accounts\n\n## {}\n\n## {}\n", ACCOUNTS[0], ACCOUNTS[1]) } else { text.to_string() };
    let old = parse_accounts(&text).into_iter().find(|a| a.name.to_lowercase() == name.to_lowercase());
    let cur = old.as_ref().and_then(|a| a.months.last()).map_or("", |b| b.cur);
    let was = old.as_ref().and_then(|a| a.months.iter().find(|b| b.month == month));
    // Over one of a later day it would not count.
    if let Some(w) = was.filter(|w| !day.is_empty() && w.day > day) { return Err(format!("There is a balance of {} already", w.day)); }
    let line = format!("- {on}: {cur}{}{a:.2}", if cur.is_empty() { "" } else { " " });
    let mut v: Vec<String> = text.lines().map(String::from).collect();
    let Some(&i) = in_account(&v, &name, |l| balance(l).as_ref().is_some_and(|b| Some(b) == was)).last() else { return Ok(section_add(&text, &name, &line)) };
    v[i] = line;
    let mut s = v.join("\n"); s.push('\n'); Ok(s)
}

/// A new account of savings with what is in it on a day, after the others.
fn add_account(text: &str, name: &str, on: &str, a: f64) -> R<String> {
    let name = clean(name.trim().trim_start_matches('#'));
    if name.is_empty() || !a.is_finite() { return Err("Add a name and an amount".into()); }
    let text = if text.trim().is_empty() { format!("# Accounts\n\n## {}\n\n## {}\n", ACCOUNTS[0], ACCOUNTS[1]) } else { text.to_string() };
    if parse_accounts(&text).iter().any(|x| x.name.to_lowercase() == name.to_lowercase()) { return Err(format!("There is a balance with the name {name} already.")); }
    set_balance(&section_add(&text, &name, "Kind: savings"), &name, on, a)
}

/// Another name for a balance of savings. It still counts as savings, and the bank lines that went by its old name still go to it.
fn rename_account(text: &str, old: &str, new: &str) -> R<String> {
    let (old, new) = (clean(old), clean(new.trim().trim_start_matches('#')));
    if new.is_empty() { return Err("Add a name".into()); }
    let all = parse_accounts(text);
    if new.to_lowercase() != old.to_lowercase() && all.iter().any(|x| x.name.to_lowercase() == new.to_lowercase()) { return Err(format!("There is a balance with the name {new} already.")); }
    let mut v: Vec<String> = text.lines().map(String::from).collect();
    let at = v.iter().position(|l| heading(l).as_deref() == Some(&old.to_lowercase())).ok_or("That account is not there any more. Reload.")?;
    let has = |what: &str| !in_account(&v, &old, |l| l.trim().starts_with(what)).is_empty();
    let more = [(has("Kind:"), "Kind: savings".to_string()), (has("Words:"), format!("Words: {}", old.replace(',', " ")))];
    v[at] = format!("## {new}");
    for (_, l) in more.into_iter().filter(|(has, _)| !has) { v.insert(at + 1, l); }
    let mut s = v.join("\n"); s.push('\n'); Ok(s)
}

/// Takes an account away with all its lines. The others stay as they are.
fn drop_account(text: &str, name: &str) -> R<String> {
    let (want, mut inside, mut found) = (clean(name).to_lowercase(), false, false);
    let v: Vec<&str> = text.lines().filter(|l| { if let Some(h) = heading(l) { inside = h == want; found |= inside; } !inside }).collect();
    if !found { return Err("That account is not there any more. Reload.".into()); }
    Ok(v.join("\n").trim_end().to_string() + "\n")
}

/// Takes away what was typed for a month.
fn drop_balance(text: &str, name: &str, month: &str) -> R<String> {
    let mut v: Vec<String> = text.lines().map(String::from).collect();
    let at = in_account(&v, name, |l| balance(l).is_some_and(|b| b.month == month));
    if at.is_empty() { return Err("The file changed. Reload and try again.".into()); }
    for i in at.into_iter().rev() { v.remove(i); }
    let mut s = v.join("\n"); s.push('\n'); Ok(s)
}

/// The words that name an account in the bank lines, on their own line under its heading.
fn set_words(text: &str, name: &str, words: &[String]) -> R<String> {
    let words: Vec<String> = words.iter().map(|w| clean(&w.replace(',', " "))).filter(|w| !w.is_empty()).collect();
    let text = if text.trim().is_empty() { format!("# Accounts\n\n## {}\n\n## {}\n", ACCOUNTS[0], ACCOUNTS[1]) } else { text.to_string() };
    let mut v: Vec<String> = text.lines().map(String::from).collect();
    for i in in_account(&v, name, |l| l.trim().starts_with("Words:")).into_iter().rev() { v.remove(i); }
    let want = clean(name).to_lowercase();
    let at = v.iter().position(|l| heading(l).as_deref() == Some(&want)).ok_or("That account is not there any more. Reload.")?;
    if !words.is_empty() { v.insert(at + 1, format!("Words: {}", words.join(", "))); }
    let mut s = v.join("\n"); s.push('\n'); Ok(s)
}

#[tauri::command(async)]
pub fn money_accounts() -> R<Vec<Account>> { Ok(parse_accounts(&read(&dir().join("accounts.md"))?)) }

#[tauri::command(async)]
pub fn money_balance_set(name: String, month: String, amount: f64) -> R<()> {
    let _saving = crate::notes::saving();
    let p = dir().join("accounts.md");
    write_atomic(&p, &set_balance(&read(&p)?, &name, &month, amount)?)
}

/// One more balance of savings, on the Savings card.
#[tauri::command(async)]
pub fn money_account_add(name: String, day: String, amount: f64) -> R<()> {
    let _saving = crate::notes::saving();
    let p = dir().join("accounts.md");
    write_atomic(&p, &add_account(&read(&p)?, &name, &day, amount)?)
}

#[tauri::command(async)]
pub fn money_account_rename(name: String, to: String) -> R<()> {
    let _saving = crate::notes::saving();
    let p = dir().join("accounts.md");
    write_atomic(&p, &rename_account(&read(&p)?, &name, &to)?)
}

/// The whole account goes to the bin, so it has Undo.
#[tauri::command(async)]
pub fn money_account_drop(name: String) -> R<String> {
    let _saving = crate::notes::saving();
    let p = dir().join("accounts.md");
    crate::recycle::cut(&p, "deleted in Life OS money", || write_atomic(&p, &drop_account(&read(&p)?, &name)?))
}

/// Nothing typed any more for this month. The line goes to the bin, so it has Undo.
#[tauri::command(async)]
pub fn money_balance_drop(name: String, month: String) -> R<String> {
    let _saving = crate::notes::saving();
    let p = dir().join("accounts.md");
    crate::recycle::cut(&p, "deleted in Life OS money", || write_atomic(&p, &drop_balance(&read(&p)?, &name, &month)?))
}

#[tauri::command(async)]
pub fn money_account_words(name: String, words: Vec<String>) -> R<()> {
    let _saving = crate::notes::saving();
    let p = dir().join("accounts.md");
    write_atomic(&p, &set_words(&read(&p)?, &name, &words)?)
}

pub(crate) fn dir() -> PathBuf { root().join("money") }

#[tauri::command(async)]
pub fn money_plan() -> R<Plan> { Ok(parse_plan(&read(&dir().join("money.md"))?)) }

#[tauri::command(async)]
pub fn money_plan_add(section: String, line: String) -> R<()> {
    let _saving = crate::notes::saving();
    let head = match section.as_str() { "Income" | "Bills" | "Plan" => section.as_str(), _ => return Err("Unknown section".into()) };
    let p = dir().join("money.md");
    write_atomic(&p, &section_add(&read(&p)?, head, &plan_line(&line)?))
}

/// A new plan line: each field cleaned on its own, so the ` · ` between fields stays.
fn plan_line(line: &str) -> R<String> {
    let f: Vec<String> = line.split(SEP).map(clean).collect();
    if f[0].is_empty() || f.get(1).and_then(|a| amount(a)).is_none() { return Err("Add a name and an amount".into()); }
    Ok(format!("- {}", f.join(SEP)))
}

#[tauri::command(async)]
pub fn money_plan_edit(line: usize, raw: String, text: String) -> R<()> {
    let _saving = crate::notes::saving();
    let p = dir().join("money.md");
    write_atomic(&p, &plan_edit(&read(&p)?, line, &raw, &text)?)
}

#[tauri::command(async)]
pub fn money_plan_remove(line: usize, raw: String) -> R<String> {
    let _saving = crate::notes::saving();
    let p = dir().join("money.md");
    crate::recycle::cut(&p, "deleted in Life OS money", || write_atomic(&p, &crate::plan::remove_line(&read(&p)?, line, &raw)?))
}

/// Puts `new` in the place of the line of this section with the same first field, else at the end of the section.
fn section_put(text: &str, head: &str, new: &str) -> String {
    let first = |l: &str| item(l).and_then(|s| s.split(SEP).next()).map(|s| s.trim().to_lowercase());
    let (mut sec, want) = (String::new(), first(new));
    let mut v: Vec<&str> = text.lines().collect();
    let at = v.iter().position(|l| { if let Some(h) = heading(l) { sec = h; } sec == head.to_lowercase() && first(l) == want });
    match at {
        Some(i) => { v[i] = new; v.join("\n") + "\n" }
        None => section_add(text, head, new),
    }
}

/// Keeps what the user said about a payment that comes back, or the last day of a free trial.
#[tauri::command(async)]
pub fn money_back_set(name: String, what: String, date: String) -> R<()> {
    let _saving = crate::notes::saving();
    let (name, d) = (clean(&name), self::date(&date).ok_or("Add the day")?);
    if name.is_empty() || !["keep", "stop", "trial"].contains(&what.as_str()) { return Err("Add a name".into()); }
    let p = dir().join("money.md");
    write_atomic(&p, &section_put(&read(&p)?, "Comes back", &format!("- {name}{SEP}{what}{SEP}{d}")))
}

/// Lines that look like a second copy: they count once, or each one is real.
#[tauri::command(async)]
pub fn money_twice_set(from: String, to: String, once: bool) -> R<()> {
    let _saving = crate::notes::saving();
    let (Some(from), Some(to)) = (date(&from), date(&to)) else { return Err("Not a date".into()) };
    let p = dir().join("money.md");
    write_atomic(&p, &section_put(&read(&p)?, "Stands twice", &format!("- {from} to {to}{SEP}{}", if once { "once" } else { "real" })))
}

// ---------- the sheet and the year ----------

/// What the user once said about the accounts stands under this heading, after the rules. Nothing asks for it any more, and it stays.
const ASK: &str = "Only you know";

/// The sheet, or why there is none, and what comes in in a year.
#[derive(Serialize)]
pub struct More { pub sheet: Option<sheet::Sheet>, pub note: String, /** the kinds of pay and of travel */ pub pay: String, pub travel: String, pub year: year::Year }

#[tauri::command(async)]
pub fn money_more() -> R<More> {
    let (sheet, note) = match sheet::load(&dir()) { Ok(s) => (Some(s), String::new()), Err(e) => (None, e) };
    let plan = parse_plan(&read(&dir().join("money.md"))?);
    let Labels { pay, travel, .. } = Labels::new("", &plan, sheet.as_ref());
    Ok(More { sheet, note, pay, travel, year: year::year(&plan, &all_in(&dir())?, chrono::Local::now().date_naive()) })
}

// ---------- the lines ----------

fn labels(dir: &Path, rules: &str) -> R<Labels> { Ok(Labels::new(rules, &parse_plan(&read(&dir.join("money.md"))?), sheet::load(dir).ok().as_ref())) }

/// Every month's lines as the files have them. A line's file is the month of its date.
fn months_in(dir: &Path) -> R<Vec<Tx>> {
    if !dir.exists() { return Ok(vec![]); } // nothing written yet
    let mut names: Vec<String> = std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten()
        .filter_map(|e| e.file_name().to_str().map(String::from))
        .filter(|n| n.len() == 10 && n.ends_with(".md") && month_ok(&n[..7]).is_ok()).collect();
    names.sort();
    let mut all = vec![];
    for n in names { all.extend(parse_tx(&read(&dir.join(&n))?)); }
    Ok(all)
}

pub fn all_in(dir: &Path) -> R<Vec<Tx>> {
    let labels = labels(dir, &read(&dir.join("rules.md"))?)?;
    let mut all = labels.all(&months_in(dir)?);
    let said = parse_plan(&read(&dir.join("money.md"))?).said;
    twice::mark(&mut all, &parse_accounts(&read(&dir.join("accounts.md"))?), &said, &chrono::Local::now().format("%Y-%m-%d").to_string());
    Ok(all)
}

#[tauri::command(async)]
pub fn money_all() -> R<Vec<Tx>> { all_in(&dir()) }

/// What may still be spent this month: a twelfth of the year's income without the bills, or with no income known the targets, with what the months before
/// left, minus what went out. None without either, or when the lines cannot be read. As summary() and targets() in money-logic.ts, and like the page it
/// counts a line that stands twice once.
pub fn left_in(dir: &Path, month: &str) -> Option<f64> {
    let (p, sheet) = (parse_plan(&read(&dir.join("money.md")).unwrap_or_default()), sheet::load(dir).ok());
    let labels = Labels::new(&read(&dir.join("rules.md")).unwrap_or_default(), &p, sheet.as_ref());
    let (lines, today) = (all_in(dir).ok()?, chrono::Local::now().date_naive());
    let bills = comes::comes(&p, &lines, today);
    let spent = |m: &str| -> f64 { lines.iter()
        .filter(|t| t.date.starts_with(m) && !t.twice && t.cur.is_empty() && (t.amount < 0.0 || refund_for(&t.cat).is_some()) && !aside(&t.cat) && !bills.iter().any(|b| pays(b, t))).map(|t| -t.amount).sum() };
    let limit = year::year(&p, &lines, today).month;
    let room = if limit > 0.0 { limit - bills.iter().map(year::each_month).sum::<f64>() } else {
        // What is typed in the plan stands above the sheet.
        let of_sheet = sheet.iter().flat_map(|s| &s.kinds).filter_map(|k| Some((k.name.clone(), k.target?))).filter(|k| !p.plan.iter().any(|c| c.name.trim().eq_ignore_ascii_case(k.0.trim())));
        let targets: Vec<(String, f64)> = of_sheet.chain(p.plan.iter().map(|c| (c.name.clone(), c.amount))).collect();
        if targets.is_empty() { return None; }
        let plain = |c: &str| !aside(&labels.settle(c, 0.0)) && !bills.iter().any(|b| names(c, &b.name));
        targets.iter().filter(|t| plain(&t.0)).map(|t| t.1).sum()
    };
    // What went into savings counts as spent, without what came back. As setAside in money-logic.ts.
    let saved = |m: &str| -> f64 { if limit > 0.0 { lines.iter().filter(|t| t.date.starts_with(m) && !t.twice && t.cur.is_empty() && t.cat.trim().eq_ignore_ascii_case("savings") && !bills.iter().any(|b| pays(b, t))).map(|t| -t.amount).sum::<f64>().max(0.0) } else { 0.0 } };
    let bank = |t: &&Tx| !t.cash && !t.twice;
    let until = lines.iter().filter(bank).map(|t| t.date.as_str()).filter(|d| *d <= today.to_string().as_str()).max().unwrap_or("");
    let more = carried(month, |m| (until >= last_day(m).as_str() && lines.iter().filter(bank).any(|t| t.date.starts_with(m))).then(|| room - saved(m) - spent(m)));
    Some(((room - saved(month) + more - spent(month)) * 100.0).round() / 100.0)
}

/// The first month whose rest goes on to the next one.
const SINCE: &str = "2026-12";
fn month_day(m: &str) -> Option<chrono::NaiveDate> { chrono::NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d").ok() }
fn last_day(m: &str) -> String { month_day(m).and_then(|d| (d + chrono::Months::new(1)).pred_opt()).map(|d| d.to_string()).unwrap_or_else(|| "~".into()) }
/// What the months before this one left of their limit. `left`: what one month left by itself, None while its lines do not go on to its
/// end. A month that went over takes nothing from the next. As `carried` in money-logic.ts.
fn carried(month: &str, left: impl Fn(&str) -> Option<f64>) -> f64 {
    let (Some(mut at), mut rest) = (month_day(SINCE), 0.0) else { return 0.0 };
    while let Some(m) = Some(at.format("%Y-%m").to_string()).filter(|m| m.as_str() < month) {
        rest = left(&m).map_or(0.0, |n| (n + rest).max(0.0));
        at = at + chrono::Months::new(1);
    }
    rest
}

/// What Jarvis may read of Money, newest first: the lines with their labels and no long number. The files are shut to it.
pub fn for_jarvis(month: &str, find: &str) -> R<String> { jarvis_in(&dir(), month, find) }
fn jarvis_in(dir: &Path, month: &str, find: &str) -> R<String> {
    const MOST: usize = 300;
    let find = find.trim().to_lowercase();
    let mut all = all_in(dir)?;
    all.retain(|t| !t.twice && t.date.starts_with(month.trim()) && (t.desc.to_lowercase().contains(&find) || t.cat.to_lowercase().contains(&find)));
    all.sort_by(|a, b| b.date.cmp(&a.date));
    let mut s = format!("{} lines, newest first. Negative is money out. Savings, Transfers, Passed on (came in and went on to somebody else's account) and Savings interest are neither income nor spending, and `Refund: X` lowers X.\n", all.len());
    if all.len() > MOST { s += &format!("Only the newest {MOST} are here: ask for a month or a word.\n"); }
    for t in all.iter().take(MOST) { s += &format!("- {}{SEP}{}{:.2}{SEP}{}{SEP}{}{}\n", t.date, t.cur, t.amount, t.desc, t.cat, if t.guess { " (a guess)" } else { "" }); }
    if month.trim().is_empty() && find.is_empty() {
        let y = year::year(&parse_plan(&read(&dir.join("money.md"))?), &all_in(dir)?, chrono::Local::now().date_naive());
        if y.total > 0.0 { s += &format!("\nIncome in a year: £{:.2}, so a month may cost £{:.2}, bills included: {}.\n", y.total, y.month, y.list.iter().map(|e| format!("{} £{:.2} {}", e.name, e.amount, e.every)).collect::<Vec<_>>().join(", ")); }
        for f in ["money.md", "accounts.md"] { s += &format!("\n{}", mask(&read(&dir.join(f))?)); }
    }
    Ok(s)
}

pub fn money_add(date: String, amount: f64, desc: String, cat: String) -> R<()> {
    let _saving = crate::notes::saving();
    let d = self::date(&date).ok_or("Not a date")?;
    if !amount.is_finite() || clean(&desc).is_empty() { return Err("Add an amount and a name".into()); }
    append_lines(&month_path(&dir(), &d[..7])?, &format!("{} spending", &d[..7]), &[tx_line(&d, amount, &desc, &cat)])
}

/// One line of a statement that was read in, as the page showed it before the yes.
#[derive(serde::Deserialize, Debug, Clone)]
pub struct NewLine { pub date: String, pub amount: f64, pub desc: String, #[serde(default)] pub cat: String, /// paid in cash
    #[serde(default)] pub cash: bool }

/// Puts the lines of a statement in their months. `seen`: how many lines with a day of each of these months the page knew when it
/// looked for payments that are there already. With another number since then nothing is written, so a second press or another window adds none twice.
fn new_line(l: &NewLine, d: &str) -> R<String> {
    if !l.amount.is_finite() || l.amount == 0.0 || clean(&l.desc).is_empty() { return Err("A line has no amount or no name".into()); }
    Ok(format!("{}{}", tx_line(d, l.amount, &l.desc, &l.cat), if !l.cash { String::new() } else if clean(&l.cat).is_empty() { format!("{SEP}{SEP}cash") } else { format!("{SEP}cash") }))
}

fn import_in(dir: &Path, lines: &[NewLine], seen: &HashMap<String, usize>) -> R<usize> {
    let mut months: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for l in lines {
        let d = self::date(&l.date).ok_or_else(|| format!("{} is not a date", l.date))?;
        months.entry(d[..7].to_string()).or_default().push(new_line(l, &d)?);
    }
    let now = months_in(dir)?;
    for m in months.keys() {
        if now.iter().filter(|t| t.date.starts_with(m.as_str())).count() != seen.get(m).copied().unwrap_or(0) { return Err("Your lines changed since this list was made. Look at it again, then save.".into()); }
    }
    for (m, add) in &months { append_lines(&month_path(dir, m)?, &format!("{m} spending"), add)?; }
    Ok(lines.len())
}

#[tauri::command(async)]
pub fn money_import(lines: Vec<NewLine>, seen: HashMap<String, usize>) -> R<usize> {
    let _saving = crate::notes::saving();
    import_in(&dir(), &lines, &seen)
}

/// The line as the file has it. The page knows it with its long numbers cut.
fn real(text: &str, line: usize, raw: &str) -> R<String> {
    text.lines().nth(line).filter(|l| mask(l) == mask(raw)).map(String::from).ok_or("The file changed. Reload and try again.".into())
}

/// A payment in cash, as he typed it, with other words, another sum or another day. A line of the bank stays as the bank wrote it.
fn edit_in(dir: &Path, month: &str, line: usize, raw: &str, to: &NewLine) -> R<()> {
    let p = month_path(dir, month)?;
    let text = read(&p)?;
    let old = real(&text, line, raw)?;
    if !parse_tx(&old).first().is_some_and(|t| t.cash) { return Err("Only a payment in cash can be changed".into()); }
    let d = self::date(&to.date).ok_or_else(|| format!("{} is not a date", to.date))?;
    let new = new_line(&NewLine { cash: true, date: d.clone(), amount: to.amount, desc: to.desc.clone(), cat: to.cat.clone() }, &d)?;
    if d[..7] == *month {
        let mut v: Vec<&str> = text.lines().collect();
        v[line] = &new;
        write_atomic(&p, &(v.join("\n") + "\n"))?;
    } else {
        // The new one first: a stop in between leaves it twice, never nowhere.
        append_lines(&month_path(dir, &d[..7])?, &format!("{} spending", &d[..7]), std::slice::from_ref(&new))?;
        write_atomic(&p, &crate::plan::remove_line(&text, line, &old)?)?;
    }
    // Its kind goes with it, also when a rule had given it to this one line or a rule for its new name says another.
    let (path, cat) = (dir.join("rules.md"), no_arrow(&to.cat));
    if cat.is_empty() { return Ok(()); }
    let rules = read(&path)?;
    let (t, by) = (parse_tx(&new).into_iter().next().ok_or("Not a spending line")?, labels(dir, &rules)?);
    if by.set(&t).cat == by.settle(&cat, t.amount) { return Ok(()); }
    write_atomic(&path, &put_rule(&rules, &format!("- {} → {cat}", key(&t)), |r| r.what == What::Line && r.low == key(&t).to_lowercase()))
}
#[tauri::command(async)]
pub fn money_edit(month: String, line: usize, raw: String, to: NewLine) -> R<()> {
    let _saving = crate::notes::saving();
    edit_in(&dir(), &month, line, &raw, &to)
}

#[tauri::command(async)]
pub fn money_remove(month: String, line: usize, raw: String) -> R<String> {
    let _saving = crate::notes::saving();
    let p = month_path(&dir(), &month)?;
    crate::recycle::cut(&p, "deleted in Life OS money", || { let t = read(&p)?; write_atomic(&p, &crate::plan::remove_line(&t, line, &real(&t, line, &raw)?)?) })
}

/// Gives a line another label, as a rule in rules.md: the months stay as the bank wrote them. `pattern` empty: this line alone.
/// `kind: Takeaway`: every line of that kind. Else every line with these words, and lines that carry the same wrong label of their own.
pub fn set_cat_in(dir: &Path, month: &str, line: usize, raw: &str, cat: &str, pattern: &str) -> R<()> {
    let (cat, pattern) = (no_arrow(cat), no_arrow(pattern));
    if sure(&cat).0.is_empty() { return Err("Pick a category".into()); }
    let l = real(&read(&month_path(dir, month)?)?, line, raw)?;
    let t = parse_tx(&l).into_iter().next().ok_or("Not a spending line")?;
    let path = dir.join("rules.md");
    let text = read(&path)?;
    let own = |text: &str, t: &Tx| put_rule(text, &format!("- {} → {cat}", key(t)), |r| r.what == What::Line && r.low == key(t).to_lowercase());
    let new = if pattern.is_empty() { own(&text, &t) } else if let Some(k) = pattern.strip_prefix("kind: ") {
        if k.eq_ignore_ascii_case(&cat) { return Ok(()); }
        // Also the rule that sent this name away: it is a name again.
        put_rule(&text, &format!("- kind: {k} → {cat}"), |r| r.what == What::Kind && (r.low == k.to_lowercase() || r.low == cat.to_lowercase()))
    } else {
        let mut new = put_place(&text, &t, &pattern, &cat);
        let (old, now) = (labels(dir, &text)?, labels(dir, &new)?);
        let (was, low) = (old.set(&t).cat, pattern.to_lowercase());
        for x in months_in(dir)?.iter().filter(|x| key(x) == key(&t) || ((t.amount > 0.0) == (x.amount > 0.0) && old.set(x).own && old.set(x).cat == was && clean(&mask(&x.desc)).to_lowercase().contains(&low))) {
            if now.set(x).cat != now.settle(&cat, x.amount) { new = own(&new, x); }
        }
        new
    };
    write_atomic(&path, &new)
}

#[tauri::command(async)]
pub fn money_set_cat(month: String, line: usize, raw: String, cat: String, pattern: String) -> R<()> { let _saving = crate::notes::saving(); set_cat_in(&dir(), &month, line, &raw, &cat, &pattern) }

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn dates_with_short_years_are_this_century() {
        assert_eq!(date("14/12/26").as_deref(), Some("2026-12-14"));
        assert_eq!(date("14 Dec 26").as_deref(), Some("2026-12-14"));
        assert_eq!(date("14/12/2026").as_deref(), Some("2026-12-14"));
        assert_eq!(date("2026-12-14").as_deref(), Some("2026-12-14"));
        assert_eq!(date("not a date"), None);
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-money-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    #[test]
    fn reais_are_read_and_kept_apart() {
        let t = parse_tx("- 2026-12-02 · -R$ 1.234,56 · Pix · Groceries\n- 2026-12-03 · R$1.500 · Pix\n- 2026-12-04 · -5 · Basketto\n");
        assert_eq!(t.iter().map(|x| (x.amount, x.cur)).collect::<Vec<_>>(), [(-1234.56, "R$"), (1500.0, "R$"), (-5.0, "")]);
        assert!(serde_json::to_string(&t[2]).unwrap().ends_with("\"cat\":\"\"}"), "a line in pounds looks as before");
        let acc = "## Nubank\n\n- 2026-11: R$ 100,00\n";
        let new = set_balance(acc, "Nubank", "2026-12", 250.5).unwrap();
        assert!(new.contains("- 2026-12: R$ 250.50"), "{new}");
        assert_eq!(parse_accounts(&new)[0].months.iter().map(|b| (b.amount, b.cur)).collect::<Vec<_>>(), [(100.0, "R$"), (250.5, "R$")]);
    }

    #[test]
    fn an_account_written_twice_is_one_and_no_folder_is_no_error() {
        let a = parse_accounts("## Bank\n- 2026-11: 1\n## Pot\n- 2026-11: 5\n## bank\n- 2026-12: 2\n");
        assert_eq!(a.iter().map(|a| (a.name.as_str(), a.months.len())).collect::<Vec<_>>(), [("Bank", 2), ("Pot", 1)]);
        assert_eq!(all_in(&std::env::temp_dir().join("life-os-no-such-money")).unwrap(), []);
    }

    #[test]
    fn amounts() {
        assert_eq!(amount("£1,650.50"), Some(1650.5));
        assert_eq!(amount("-£5"), Some(-5.0));
        assert_eq!(amount("£-5.10"), Some(-5.1));
        assert_eq!(amount("(12.50)"), Some(-12.5));
        assert_eq!(amount("12.50 DR"), Some(-12.5));
        assert_eq!(amount("12.50CR"), Some(12.5));
        assert_eq!(amount("abc"), None);
        assert_eq!(amount("-12,50"), Some(-12.5));
        assert_eq!(amount("1.234,56"), Some(1234.56));
        assert_eq!(amount("1,234,567"), Some(1234567.0));
        assert_eq!(amount("1,234"), Some(1234.0));
        assert_eq!(amount("inf"), None);
        assert_eq!(amount("R$ 50"), None, "reais are never pounds");
        assert_eq!(amount(""), None);
    }

    /// The label a rules.md gives to one line.
    fn cat(rules: &str, line: &str) -> (String, bool) {
        let t = Labels::new(rules, &Plan::default(), None).set(&parse_tx(line)[0]);
        (t.cat, t.guess)
    }

    #[test]
    fn long_numbers_show_three_digits() {
        for (s, m) in [
            ("TFR 000123 12345678 INTERNET TRANSFER", "TFR …123 …678 INTERNET TRANSFER"), ("CARD 1234 5678 9012 3456 SHOP", "CARD …456 SHOP"), ("00-01-23 rent", "…123 rent"),
            ("BP REF D000000123", "BP REF D…123"), ("GB00TEST00000000000819", "GB00TEST…819"), ("SAVER.12345678", "SAVER.…678"), ("CORNER SHOP 1234 on 2026-12-14", "CORNER SHOP 1234 on 2026-12-14"),
            ("- 2026-12: 123456.78", "- 2026-12: 123456.78"), ("- House · £250000 · day 1", "- House · £250000 · day 1"), ("- 2026-12-14 · -1234567.89 · x", "- 2026-12-14 · -1234567.89 · x"), ("…678", "…678"), ("é 12", "é 12"),
        ] { assert_eq!(mask(s), m); assert_eq!(mask(m), m, "twice is once"); }
    }

    #[test]
    fn rules_fit_words_a_direction_one_line_or_a_kind() {
        let rules = "# Rules\n- + corner shop → Selling\n- corner shop → Groceries\n- COFFEE -> Eating out\n- 2026-12-14 · -4.5 · Corner Shop 9 → Gifts\n- 12345678 → Transfers\n- kind: Eating out → Food out\n- Kiosk → Fun ?\n- bad line\n";
        for (l, c) in [
            ("- 2026-12-01 · -3 · CORNER  SHOP 1", "Groceries"), ("- 2026-12-01 · 3 · Corner Shop 1", "Selling"), ("- 2026-12-14 · -4.50 · CORNER SHOP 9", "Gifts"),
            ("- 2026-12-01 · -3 · Joe Coffee", "Food out"), ("- 2026-12-01 · -3 · Joe Coffee · Eating out", "Food out"), ("- 2026-12-01 · -3 · TFR 12345678", "Transfers"), ("- 2026-12-01 · -3 · Unknown", ""),
        ] { assert_eq!(cat(rules, l), (c.to_string(), false), "{l}"); }
        assert_eq!(cat(rules, "- 2026-12-01 · -3 · Kiosk"), ("Fun".into(), true), "a label with ? is a guess");
        assert_eq!(cat(rules, "- 2026-12-01 · -3 · Else · Gifts?"), ("Gifts".into(), true));
        assert_eq!(cat("- 2026-12-01 · -3.00 · TFR …678 → Rent", "- 2026-12-01 · -3 · TFR 12345678").0, "Rent", "a rule holds the short number, the line the whole one");
        assert_eq!(cat("- kind: A → B\n- kind: B → A", "- 2026-12-01 · -3 · x · A").0, "A", "two that point at each other end");
    }

    #[test]
    fn savings_and_money_paid_back_are_no_income() {
        let rules = "- JAM JAR → Transfers\n- OWN → Transfers\n- SHOP → Shopping\n- FUND → Investments\n- PAYER → Gifts\n- MUM → Refund: Transport\n";
        for (l, c, guess) in [
            ("300 · JAM JAR SAVER IN", "Savings", true), ("300 · OWN ACCOUNT", "Transfers", false), ("300 · FROM MY SAVINGS ACC", "Savings", true), ("-20 · SAVERS HEALTH", "", false), ("300 · FUND 7", "Savings", false),
            ("20 · SHOP", "Refund: Shopping", true), ("-20 · SHOP", "Shopping", false), ("20 · SHOP · Shopping", "Refund: Shopping", false), ("20 · PAYER", "Gifts", false), ("-20 · PAYER", "Gifts", false),
            ("9 · MUM", "Refund: Transport", false), ("9 · Stranger", "", false), ("9 · X · Job", "Job", false),
        ] { assert_eq!(cat(rules, &format!("- 2026-12-01 · {l}")), (c.to_string(), guess), "{l}"); }
        assert_eq!(cat("- + SHOP → Fun", "- 2026-12-01 · 5 · SHOP 1"), ("Refund: Fun".into(), false), "a rule for money in is no guess");
        assert_eq!(cat("- JAM JAR → Own account", "- 2026-12-01 · 300 · JAM JAR SAVER IN"), ("Transfers".into(), false), "what Demo picks stands");
        let p = parse_plan("## Income\n- Stall · £9 · every month\n");
        assert_eq!(Labels::new("- FAIR → Stall", &p, None).set(&parse_tx("- 2026-12-01 · 9 · FAIR")[0]).cat, "Stall", "an income of the plan is a source");
    }

    #[test]
    fn a_rule_can_be_for_some_days_of_the_month() {
        let rules = "- + PAYER, days 27 to 3 → Job?\n- + PAYER → Transport?\n- STALL, days 5 to 9 → Fun\n- SHOP, days off → Gifts\n";
        let at = |day: &str, rest: &str| cat(rules, &format!("- 2026-{day} · {rest}"));
        for d in ["11-27", "11-30", "12-01", "12-03"] { assert_eq!(at(d, "300 · TFR PAYER"), ("Job".into(), true), "{d}"); }
        for d in ["11-26", "12-04", "12-15"] { assert_eq!(at(d, "40 · TFR PAYER"), ("Refund: Transport".into(), true), "{d}"); }
        assert_eq!(at("12-05", "-4 · STALL").0, "Fun");
        assert_eq!(at("12-10", "-4 · STALL").0, "");
        assert_eq!(at("12-10", "-4 · SHOP, days off").0, "Gifts", "words that name no days are words");
        let t = &parse_tx("- 2026-12-01 · 300 · TFR PAYER")[0];
        let new = put_place(rules, t, "PAYER", "Gift");
        assert!(new.starts_with("- + PAYER → Gift\n- + PAYER, days 27 to 3 → Job?\n"), "what is said later wins: {new}");
    }

    #[test]
    fn money_that_goes_on_is_neither_in_nor_out() {
        let d = tmp("passed");
        fs::write(d.join("rules.md"), "- NORTH FUND → Passed on\n- PAYER → Refund: Transport\n- JOB → Income\n- MY INVESTMENTS → pass-through\n").unwrap();
        fs::write(d.join("money.md"), "## Plan\n- Transport · £50\n").unwrap();
        fs::write(d.join("2026-11.md"), "- 2026-11-02 · 300 · PAYER\n- 2026-11-05 · -300 · DD NORTH FUND 1\n- 2026-11-06 · 300 · PAYER\n- 2026-11-10 · 80 · PAYER · Gifts\n- 2026-11-11 · -80 · NORTH FUND\n- 2026-11-28 · 40 · PAYER\n- 2026-11-29 · -10 · TRAM · Transport\n").unwrap();
        fs::write(d.join("2026-12.md"), "- 2026-12-02 · -40 · NORTH FUND\n- 2026-12-03 · -25 · MY INVESTMENTS\n- 2026-12-30 · -500 · NORTH FUND\n- 2026-12-01 · 500 · JOB\n- 2026-12-30 · 500 · SAVER POT\n").unwrap();
        let all: Vec<_> = all_in(&d).unwrap().into_iter().map(|t| (t.cat, t.guess)).collect();
        let of = |c: &str, g: bool| (c.to_string(), g);
        assert_eq!(all[..7], [of("Passed on", true), of("Passed on", false), of("Refund: Transport", false), of("Gifts", false), of("Passed on", false), of("Passed on", true), of("Transport", false)], "the nearest one of the same sum, never one with a label of its own");
        assert_eq!(all[7..], [of("Passed on", false), of("Passed on", false), of("Passed on", false), of("Income", false), of("Passed on", true)], "called savings no more, and nothing older than two weeks");
        // £10 went on Transport, and £300 of the 6th came back for it. What passed on is not in it, also when it left in December.
        assert_eq!(left_in(&d, "2026-11"), Some(340.0));
        assert!(jarvis_in(&d, "2026-12", "").unwrap().contains("Passed on (came in"));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn interest_of_the_savings_stands_for_itself() {
        for (rules, l, c, guess) in [
            ("", "3.21 · GROSS INTEREST REGULAR SAVER", "Savings interest", true), ("- INTEREST → Interest", "3.21 · INTEREST ISA", "Savings interest", true),
            ("- INTEREST → Interest", "3.21 · INTEREST", "Interest", false), ("", "-3.21 · INTEREST ON SAVINGS LOAN", "Savings", true), ("", "300 · REGULAR SAVER", "Savings", true),
            ("- NET INT → Savings interest", "3.21 · NET INT", "Savings interest", false), ("", "3.21 · INTEREST · Savings interest", "Savings interest", false),
        ] { assert_eq!(cat(rules, &format!("- 2026-12-31 · {l}")), (c.to_string(), guess), "{rules} {l}"); }
    }

    #[test]
    fn a_statement_goes_in_once_and_keeps_the_other_lines() {
        let d = tmp("import");
        let old = "my note\n- 2026-11-30 · -4.00 · KIOSK · Fun · by hand";
        fs::write(d.join("2026-11.md"), old).unwrap();
        let l = |date: &str, amount: f64, desc: &str, cat: &str| NewLine { date: date.into(), amount, desc: desc.into(), cat: cat.into(), cash: false };
        let new = [l("2026-11-30", -12.5, "CARD  LAMP · SHOP", ""), l("2026-12-01", 2000.0, "ACME LTD", ""), l("2026-12-31", 1.02, "INTEREST", "Savings interest")];
        let seen = |n: usize, d: usize| HashMap::from([("2026-11".to_string(), n), ("2026-12".to_string(), d)]);
        assert!(import_in(&d, &new, &seen(0, 0)).unwrap_err().contains("changed"));
        assert!(import_in(&d, &new, &seen(1, 3)).is_err());
        for bad in [l("31/31/2026", 1.0, "x", ""), l("2026-12-01", f64::NAN, "x", ""), l("2026-12-01", 0.0, "x", ""), l("2026-12-01", 1.0, " ", "")] { assert!(import_in(&d, &[new[0].clone(), bad], &seen(1, 0)).is_err()); }
        assert_eq!((read(&d.join("2026-11.md")).unwrap().as_str(), d.join("2026-12.md").exists()), (old, false), "a no writes nothing at all");
        assert_eq!(import_in(&d, &new, &seen(1, 0)), Ok(3));
        assert_eq!(read(&d.join("2026-11.md")).unwrap(), format!("{old}\n- 2026-11-30 · -12.50 · CARD LAMP - SHOP\n"));
        assert_eq!(read(&d.join("2026-12.md")).unwrap(), "# 2026-12 spending\n\n- 2026-12-01 · 2000.00 · ACME LTD\n- 2026-12-31 · 1.02 · INTEREST · Savings interest\n");
        assert!(import_in(&d, &new, &seen(1, 0)).is_err(), "a second press adds nothing");
        assert_eq!(all_in(&d).unwrap().len(), 4);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn a_label_is_a_rule_and_the_months_stay_as_they_are() {
        let d = tmp("cat");
        let rules = "# Category rules\nmy note\n- STEAM → Gaming\n- SHOP → Groceries\n- SHOP → Groceries\n";
        let dec = "- 2026-12-02 · -4.00 · SHOP FUEL 1 · Groceries\n* 2026-12-03 · -5.00 · SHOP FUEL 2 · Groceries · by hand\n- 2026-12-04 · -9.00 · SHOP FUEL 3 · Gifts\n- 2026-12-05 · -7.00 · SHOP STORES\n- 2026-12-06 · -6.00 · SHOP FUEL 4\n- 2026-12-07 · 6.00 · SHOP FUEL 12345678\n";
        let jan = "- 2027-01-02 · -4.00 · SHOP FUEL 9\n- 2027-01-03 · -4.00 · SHOP STORES\n";
        fs::write(d.join("rules.md"), rules).unwrap();
        fs::write(d.join("2026-12.md"), dec).unwrap();
        fs::write(d.join("2027-01.md"), jan).unwrap();
        fs::write(d.join("notes.md"), "- 2026-05-03 · -1.00 · not a month file\n").unwrap();
        let cats = || all_in(&d).unwrap().into_iter().map(|t| t.cat).collect::<Vec<_>>();
        let now = || read(&d.join("rules.md")).unwrap();
        assert_eq!(cats(), ["Groceries", "Groceries", "Gifts", "Groceries", "Groceries", "Refund: Groceries", "Groceries", "Groceries"]);
        assert!(set_cat_in(&d, "2026-12", 0, "wrong", "Gifts", "").is_err() && set_cat_in(&d, "2026-12", 0, dec.lines().next().unwrap(), " ", "").is_err());
        // This line alone.
        set_cat_in(&d, "2026-12", 3, "- 2026-12-05 · -7.00 · SHOP STORES", "Gifts", "").unwrap();
        assert_eq!(now(), format!("{rules}- 2026-12-05 · -7.00 · SHOP STORES → Gifts\n"));
        assert_eq!(cats()[3], "Gifts");
        set_cat_in(&d, "2026-12", 3, "- 2026-12-05 · -7.00 · SHOP STORES", "Fun", "").unwrap();
        assert_eq!(now(), format!("{rules}- 2026-12-05 · -7.00 · SHOP STORES → Fun\n"), "one rule for one line");
        // All from the place, in every month: the new rule stands above the wider old one, and what was picked by hand stays.
        set_cat_in(&d, "2026-12", 0, dec.lines().next().unwrap(), "Transport", "shop fuel").unwrap();
        assert_eq!(cats(), ["Transport", "Transport", "Gifts", "Fun", "Transport", "Refund: Transport", "Transport", "Groceries"]);
        assert!(now().contains("- STEAM → Gaming\n- shop fuel → Transport\n- SHOP → Groceries\n"), "{}", now());
        // The same words again: the rule itself changes.
        set_cat_in(&d, "2027-01", 0, "- 2027-01-02 · -4.00 · SHOP FUEL 9", "Car", "Shop Fuel").unwrap();
        assert!(now().contains("- Shop Fuel → Car\n") && !now().contains("shop fuel → Transport"));
        // Money in has a rule of its own, and the page never had the whole number.
        set_cat_in(&d, "2026-12", 5, "- 2026-12-07 · 6.00 · SHOP FUEL …678", "Selling", "SHOP FUEL …678").unwrap();
        assert!(now().contains("- + SHOP FUEL …678 → Selling\n- Shop Fuel → Car\n"), "{}", now());
        assert_eq!((cats()[5].as_str(), cats()[6].as_str()), ("Selling", "Car"));
        // A whole kind gets another name, and back.
        set_cat_in(&d, "2026-12", 2, dec.lines().nth(2).unwrap(), "Presents", "kind: Gifts").unwrap();
        assert_eq!(cats()[2], "Presents");
        set_cat_in(&d, "2026-12", 2, dec.lines().nth(2).unwrap(), "Gifts", "kind: Presents").unwrap();
        assert!(cats()[2] == "Gifts" && now().matches("kind:").count() == 1);
        assert!(now().starts_with("# Category rules\nmy note\n") && month_path(&d, "../x").is_err());
        assert_eq!((fs::read_to_string(d.join("2026-12.md")).unwrap(), fs::read_to_string(d.join("2027-01.md")).unwrap()), (dec.into(), jan.into()));
        let all = all_in(&d).unwrap();
        assert!(all[5].desc == "SHOP FUEL …678" && !serde_json::to_string(&all).unwrap().contains("12345678"), "no long number leaves");
        assert_eq!(real(dec, 5, &all[5].raw).unwrap(), "- 2026-12-07 · 6.00 · SHOP FUEL 12345678");
        let j = jarvis_in(&d, "2026-12", "fuel").unwrap();
        assert!(j.starts_with("5 lines") && j.contains("SHOP FUEL …678") && !j.contains("12345678"), "{j}");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn a_payment_in_cash_can_be_changed_and_a_line_of_the_bank_not() {
        let d = tmp("change");
        let l = |date: &str, desc: &str, cat: &str, cash| NewLine { date: date.into(), amount: -5.0, desc: desc.into(), cat: cat.into(), cash };
        import_in(&d, &[l("2026-12-02", "Cofee", "Fun", true), l("2026-12-03", "Basketto", "", false)], &HashMap::new()).unwrap();
        let find = |desc: &str| all_in(&d).unwrap().into_iter().find(|t| t.desc == desc).unwrap();
        let t = find("Cofee");
        edit_in(&d, "2026-12", t.line, &t.raw, &NewLine { amount: -3.4, ..l("2026-12-04", "Coffee", "Fun", true) }).unwrap();
        let t = find("Coffee");
        assert_eq!((t.date.as_str(), t.amount, t.cat.as_str(), t.cash, all_in(&d).unwrap().len()), ("2026-12-04", -3.4, "Fun", true, 2));
        edit_in(&d, "2026-12", t.line, &t.raw, &l("2026-11-30", "Coffee", "Fun", true)).unwrap();
        assert_eq!((find("Coffee").date.as_str(), all_in(&d).unwrap().len()), ("2026-11-30", 2));
        let b = find("Basketto");
        assert!(edit_in(&d, "2026-12", b.line, &b.raw, &l("2026-12-03", "Other", "", true)).is_err());
        assert!(edit_in(&d, "2026-12", 99, "- x", &l("2026-12-03", "Other", "", true)).is_err());
    }

    #[test]
    fn a_balance_with_another_name_stays_savings_and_keeps_its_payments() {
        let t = "# Accounts\n\n## Cash ISA\n\n- 2026-11: 200.00\n\n## Pot\nWords: POT A\nKind: savings\n- 2026-11: 5.00\n";
        let r = rename_account(t, "cash isa", "House").unwrap();
        let all = parse_accounts(&r);
        assert_eq!((all.len(), all[0].name.as_str(), all[0].months.len(), &all[0].words), (2, "House", 1, &vec!["cash isa".to_string()]), "{r}");
        assert!(r.contains("## House\nWords: cash isa\nKind: savings\n"), "{r}");
        assert!(rename_account(&r, "Pot", "Boat").unwrap().contains("## Boat\nWords: POT A\nKind: savings\n- 2026"));
        assert!(rename_account(t, "Pot", "CASH ISA").is_err() && rename_account(t, "None", "x").is_err());
    }

    #[test]
    fn a_payment_in_cash_says_so_and_is_no_copy() {
        let d = tmp("cash");
        let l = |cat: &str| NewLine { date: "2026-12-02".into(), amount: -5.0, desc: "Coffee · cash".into(), cat: cat.into(), cash: true };
        import_in(&d, &[l(""), l("Fun")], &HashMap::new()).unwrap();
        let t = fs::read_to_string(d.join("2026-12.md")).unwrap();
        assert!(t.contains(" ·  · cash\n") && t.contains(" · Fun · cash\n"), "{t}");
        assert_eq!(all_in(&d).unwrap().iter().map(|t| (t.cash, t.cat.as_str(), t.amount)).collect::<Vec<_>>(), [(true, "", -5.0), (true, "Fun", -5.0)]);
        assert!(!parse_tx("- 2026-12-02 · -5 · cash · Fun\n")[0].cash);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn what_a_month_leaves_goes_to_the_next() {
        let left = |m: &str| match m { "2026-12" => Some(100.0), "2027-01" => Some(-30.0), "2027-02" => Some(-200.0), "2027-03" => Some(5.0), _ => None };
        let of = |m: &str| carried(m, left);
        assert_eq!((of("2026-11"), of("2026-12"), of("2027-01"), of("2027-02"), of("2027-03"), of("2027-04"), of("2027-05")), (0.0, 0.0, 100.0, 70.0, 0.0, 5.0, 0.0));
        assert_eq!((last_day("2026-12"), last_day("2027-02")), ("2026-12-31".into(), "2027-02-28".into()));
    }

    #[test]
    fn the_sheet_gives_targets_and_left_to_spend() {
        let d = tmp("left");
        fs::write(d.join("money.md"), "## Bills\n- Rent · £900 · day 1\n\n## Plan\n- Groceries · £50\n").unwrap();
        fs::write(d.join("2026-12.md"), "- 2026-12-01 · -900 · Rent\n- 2026-12-02 · -30 · Shop · Groceries\n- 2026-12-03 · 10 · Shop · Groceries\n- 2026-12-04 · -500 · Pot · Savings\n- 2026-12-05 · -R$ 80 · Pix · Groceries\n").unwrap();
        assert_eq!(left_in(&d, "2026-12"), Some(30.0));
        assert_eq!(left_in(&d, "2026-11"), Some(50.0));
        sheet::tests::write(&d.join(sheet::NAME), &["Total Income|".into(), "Groceries|300".into(), "Rent|900".into(), "Savings|200".into(), "Fun|".into()]);
        assert_eq!(left_in(&d, "2026-12"), Some(30.0), "what is typed wins; a bill and savings are no room to spend");
        fs::write(d.join("money.md"), "## Income\n- Pay · £1,200 · every month\n\n## Bills\n- Rent · £900 · day 1\n- Club · £120 · every year, next 2027-09-01\n").unwrap();
        assert_eq!(left_in(&d, "2026-12"), Some(-230.0), "a month's income without the rent, a twelfth of the club and what went into savings");
        fs::write(d.join("2026-12.md"), "- 2026-12-02 · -30 · Shop · Groceries\n- 2026-12-04 · -100 · Pot · Savings\n- 2026-12-06 · 900 · Pot · Savings\n").unwrap();
        assert_eq!(left_in(&d, "2026-12"), Some(260.0), "money out of savings makes no limit larger");
        assert_eq!(left_in(&d.join("none"), "2026-12"), None);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn left_counts_a_doubled_line_once_and_a_small_cafe_is_no_gym() {
        let d = tmp("left-twice");
        let shop = "- 2026-12-02 · -30 · SHOP · Groceries\n- 2026-12-03 · -10 · SHOP · Groceries\n- 2026-12-04 · -20 · SHOP · Groceries\n";
        let plan = "## Bills\n- Rent · £900 · day 1\n- Gym · £30 · day 2\n\n## Plan\n- Groceries · £300\n";
        fs::write(d.join("money.md"), format!("{plan}\n## Stands twice\n- 2026-12-02 to 2026-12-04 · once\n")).unwrap();
        fs::write(d.join("2026-12.md"), format!("{shop}{shop}")).unwrap();
        assert_eq!(left_in(&d, "2026-12"), Some(240.0));
        fs::write(d.join("money.md"), plan).unwrap();
        assert_eq!(left_in(&d, "2026-12"), Some(180.0), "nobody said that they are copies");
        fs::write(d.join("2026-12.md"), "- 2026-12-02 · -12.5 · CURRENT GOODS LTD\n- 2026-12-02 · -3 · GYM CAFE\n- 2026-12-02 · -28 · GYM CLUB\n- 2026-12-01 · -900 · HOME LET · Rent\n").unwrap();
        assert_eq!(left_in(&d, "2026-12"), Some(284.5));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn a_balance_has_its_day_and_can_go_again() {
        let t = set_balance("## Bank\n- 2026-11: 7\nmine\n", "Bank", "2026-12-10", 900.0).unwrap();
        assert_eq!(t, "## Bank\n- 2026-11: 7\nmine\n- 2026-12-10: 900.00\n");
        let of = |t: &str| parse_accounts(t)[0].months.iter().map(|b| (b.month.clone(), b.day.clone(), b.amount)).collect::<Vec<_>>();
        assert_eq!(of(&t), [("2026-11".into(), "".into(), 7.0), ("2026-12".into(), "2026-12-10".into(), 900.0)]);
        let t = set_balance(&t, "Bank", "2026-12-20", 700.0).unwrap();
        assert!(!t.contains("12-10") && set_balance(&t, "Bank", "2026-12-19", 1.0).is_err());
        assert_eq!(of(&set_balance(&t, "Bank", "2026-12", 5.0).unwrap())[1], ("2026-12".into(), "".into(), 5.0));
        assert_eq!(of("## Bank\n- 2026-12-20: 2\n- 2026-12-03: 1\n- 2026-11: 3\n- 2026-11-04: 4\n"), [("2026-11".into(), "".into(), 3.0), ("2026-12".into(), "2026-12-20".into(), 2.0)], "the later day counts");
        assert_eq!(drop_balance(&t, "bank", "2026-12").unwrap(), "## Bank\n- 2026-11: 7\nmine\n");
        assert!(drop_balance(&t, "Bank", "2026-10").is_err() && set_balance("", "Bank", "2026-12-32", 1.0).is_err());
        let w = set_words("## Pot\n- 2026-11: 7\n", "Pot", &["NORTH POT".into(), " A, B ".into()]).unwrap();
        assert_eq!(w, "## Pot\nWords: NORTH POT, A B\n- 2026-11: 7\n");
        assert_eq!(parse_accounts(&w)[0].words, ["NORTH POT", "A B"]);
        assert_eq!(set_words(&w, "Pot", &[]).unwrap(), "## Pot\n- 2026-11: 7\n");
    }

    #[test]
    fn a_giver_who_pays_and_pays_travel_back_gets_a_guess_for_each_line() {
        let l = Labels::new("- + PAYER → Pay or travel\n- + FAIR → Income: Lessons\n- TRAM → Transport", &Plan::default(), None);
        let of = |t: &str| l.all(&parse_tx(t)).into_iter().map(|t| (t.cat, t.guess)).collect::<Vec<_>>();
        let to = |c: &str, g| (c.to_string(), g);
        let trip = "- 2026-10-20 · -120 · NORTH RAIL\n- 2026-10-28 · -35 · UBER *TRIP\n- 2026-10-28 · -90 · UBER *EATS\n";
        assert_eq!(of(&format!("{trip}- 2026-10-31 · 154.6 · TFR PAYER\n- 2026-10-31 · 900 · TFR PAYER"))[3..], [to("Refund: Transport", true), to("Pay", true)], "the day alone is not enough");
        assert_eq!(of("- 2026-12-10 · -9 · TRAM\n- 2026-12-12 · 30 · PAYER\n- 2026-11-12 · 30 · PAYER\n- 2026-12-01 · 30 · PAYER\n- 2026-12-12 · -5 · PAYER")[1..], [to("Refund: Transport", true), to("", false), to("Pay", true), to("", false)]);
        assert_eq!(of("- 2026-12-01 · 80 · FAIR\n- 2026-12-01 · 80 · x · Lessons\n- 2026-12-01 · 80 · x · Fun"), [to("Lessons", false), to("Lessons", false), to("Refund: Fun", false)]);
        assert!(names("CR J. O'Neil Rent", "rent") && names("Café Sol", "cafe sol") && !names("CURRENT GOODS", "Rent") && !names("x", " "));
    }

    #[test]
    fn what_was_said_and_what_comes_back_keep_the_other_lines() {
        let t = "# Rules\n- SHOP → Groceries\n\n## Only you know\n- Whose is it? · mine\n";
        assert!(and(t, "- X → Fun").contains("- SHOP → Groceries\n- X → Fun\n\n## Only you know\n- Whose is it? · mine"), "a new rule stands with the rules");
        let t = "## Comes back\n- Music app · keep · 2026-12-23\n- Film app · trial · 2027-01-02\n- half\n\n## Plan\n- Fun · £5\n";
        assert_eq!(section_put(t, "Comes back", "- music app · stop · 2026-12-24"), t.replace("Music app · keep · 2026-12-23", "music app · stop · 2026-12-24"));
        let p = parse_plan(t);
        assert_eq!(p.back.iter().map(|b| (b.name.as_str(), b.what.as_str(), b.date.as_str(), b.line)).collect::<Vec<_>>(), [("Music app", "keep", "2026-12-23", 1), ("Film app", "trial", "2027-01-02", 2)]);
        assert_eq!(p.plan.len(), 1);
    }

    #[test]
    fn a_bill_can_come_once_a_year_and_have_the_name_of_the_bank() {
        let t = "## Bills\n- Gym · £240 · every year, next 2027-05-14 · Health · as CLUB 9 · by hand\n- Odd · £5 · every blue moon, next 2027-01-01\n";
        let b = &parse_plan(t).bills;
        assert_eq!((b[0].day, b[0].every.as_str(), b[0].next.as_str(), b[0].words.as_str(), year::each_month(&b[0])), (14, "every year", "2027-05-14", "CLUB 9", 20.0));
        assert_eq!((b[1].every.as_str(), year::each_month(&b[1])), ("", 5.0));
        assert!(pays(&b[0], &parse_tx("- 2026-05-14 · -230 · VIS CLUB 9 LTD")[0]) && !pays(&b[0], &parse_tx("- 2026-05-14 · -3 · VIS CLUB 9 LTD")[0]));
        let edit = |new: &str| plan_edit(t, 1, &b[0].raw, new).unwrap();
        assert!(edit("Gym · £310 · day 2").contains("- Gym · £310 · day 2 ·  · as CLUB 9 · by hand\n"));
        assert!(edit("Gym · £310 · day 2 ·  · as CLUB 10").contains("- Gym · £310 · day 2 ·  · as CLUB 10 · by hand\n"));
    }

    #[test]
    fn the_sample_rules_cover_the_bank_descriptions() {
        let rules = include_str!("../../tests/sample/01_Personal/Life OS/money/rules.md");
        for (d, c) in [("DD ACORN FUND", "Savings"), ("BP ACORN FUND D000000123", "Savings"), ("GREEN KETTLE CO MART", "Fast food and takeaway"), ("VIS CO MART", "Groceries"), ("TFR INTERNET TRANSFER", "Transfers")] {
            assert_eq!(cat(rules, &format!("- 2026-12-01 · -1 · {d}")).0, c, "{d}");
        }
    }

    #[test]
    fn balances_keep_one_line_per_month_and_hand_text() {
        let empty = parse_accounts("");
        assert_eq!(empty.iter().map(|a| (a.name.as_str(), a.months.len())).collect::<Vec<_>>(), [("Bank", 0), ("Savings", 0)]);
        let t = set_balance("", "Bank", "2026-12", 10.5).unwrap();
        assert_eq!(t, "# Accounts\n\n## Bank\n- 2026-12: 10.50\n\n## Savings\n");
        let t = set_balance(&t, "Bank", "2026-11", 7.0).unwrap();
        let t = set_balance(&(t + "my note\n"), "Savings", "2026-12", 200.0).unwrap();
        let t = set_balance(&t, "bank", "2026-12", -3.0).unwrap();
        assert!(t.contains("my note") && t.contains("- 2026-12: -3.00") && !t.contains("10.50"), "{t}");
        let a = parse_accounts(&t);
        assert_eq!(a[0].months.iter().map(|b| (b.month.as_str(), b.amount)).collect::<Vec<_>>(), [("2026-11", 7.0), ("2026-12", -3.0)]);
        assert_eq!(a[1].months[0].amount, 200.0);
        assert_eq!(parse_accounts("## ISA\n- 2026-01: £1,000\n- 2026-99: 4\n")[0].months.len(), 1);
        assert!(set_balance("", "Bank", "2026-13", 1.0).is_err() && set_balance("", "", "2026-12", 1.0).is_err() && set_balance("", "Bank", "2026-12", f64::NAN).is_err());
    }

    #[test]
    fn plan_edit_and_remove_keep_hand_lines() {
        let t = "# Money\n\n## Income\n- My pay · £2,850 · every 2 weeks · next 2026-12-23\n\n## Bills\n* Rent · £1,650 · day 1 · Home · by hand\n- Phone · £20 · day 5\n\n## Plan\n- Groceries · £300\nmy note\n";
        let p = parse_plan(t);
        assert_eq!(parse_plan("## Bills\n- Gym · £30 · day 28th\n- Rent · £9 · day last\n").bills.iter().map(|b| b.day).collect::<Vec<_>>(), [28, 1]);
        let e = plan_edit(t, p.bills[0].line, &p.bills[0].raw, "Rent · £1700 · day 2").unwrap();
        assert!(e.contains("* Rent · £1700 · day 2 ·  · by hand\n- Phone · £20 · day 5\n") && e.contains("my note"));
        assert_eq!(parse_plan(&e).bills[0].day, 2);
        let e = plan_edit(t, p.income[0].line, &p.income[0].raw, "Pay · £3000 · every month · next 2027-01-05").unwrap();
        assert_eq!((parse_plan(&e).income[0].amount, parse_plan(&e).income[0].next.as_str()), (3000.0, "2027-01-05"));
        let e = plan_edit(t, p.plan[0].line, &p.plan[0].raw, "Food · £250").unwrap();
        assert!(e.ends_with("- Food · £250\nmy note\n"));
        assert!(plan_edit(t, p.plan[0].line, "- stale", "Food · £250").is_err());
        assert!(plan_edit(t, p.plan[0].line, &p.plan[0].raw, "Food · lots").is_err());
        assert!(plan_edit(t, 0, "# Money", "x · £1").is_err());
        let r = crate::plan::remove_line(t, p.bills[1].line, &p.bills[1].raw).unwrap();
        assert_eq!(parse_plan(&r).bills.len(), 1);
        assert!(r.contains("my note") && r.contains("* Rent"));
    }

    #[test]
    fn plan_add_keeps_the_field_separators() {
        let l = plan_line("Side job · £200 · every  month · next 2026-12-28").unwrap();
        assert_eq!(l, "- Side job · £200 · every month · next 2026-12-28");
        let t = section_add("# Money\n\n## Income\n", "Income", &l);
        assert_eq!((parse_plan(&t).income[0].amount, parse_plan(&t).income[0].next.as_str()), (200.0, "2026-12-28"));
        let p = parse_plan("## Income\n- My pay · £5 · next 2026-12-30\n- B · £5 · every week · 2026-12-28\n");
        assert_eq!(p.income.iter().map(|i| (i.every.as_str(), i.next.as_str())).collect::<Vec<_>>(), [("", "2026-12-30"), ("every week", "2026-12-28")]);
        assert!(plan_line("Gym · lots").is_err() && plan_line(" · £5").is_err());
    }

    #[test]
    fn plan_parse_and_edit_keep_hand_lines() {
        let t = "# Money\n\nSavings: £600\n\n## Income\n- My pay · £2,850 · every 2 weeks · next 2026-12-23\n\n## Bills\n- Rent · £1,650 · day 1 · Home\n\n## Plan\n- Groceries · £300\nmy note\n";
        let p = parse_plan(t);
        assert_eq!((p.savings, p.income[0].amount, p.income[0].next.as_str()), (600.0, 2850.0, "2026-12-23"));
        assert_eq!((p.bills[0].day, p.bills[0].group.as_str(), p.plan[0].amount), (1, "Home", 300.0));
        let t2 = section_add(t, "Bills", "- Phone · £20 · day 5 · Home");
        assert!(t2.contains("- Rent · £1,650 · day 1 · Home\n- Phone") && t2.contains("my note"));
        assert_eq!(parse_plan(&t2).bills.len(), 2);
        let t3 = section_add("", "Plan", "- Fun · £50");
        assert_eq!(parse_plan(&t3).plan.len(), 1);
        assert_eq!((p.income[0].line, p.bills[0].line, p.plan[0].line), (5, 8, 11));
    }

    #[test]
    fn a_new_balance_of_savings_stands_apart_and_goes_whole() {
        let old = "# Accounts\n\n## Bank\n- 2026-11: 100.00\n\n## ISA\nWords: ISA\n- 2026-11: 5.00\n";
        let t = add_account(old, " Holiday  pot ", "2026-12-27", 250.0).unwrap();
        assert!(t.starts_with(old), "{t}");
        let a = parse_accounts(&t);
        assert_eq!((a.len(), a[2].name.as_str(), a[2].saver, a[2].months[0].amount), (3, "Holiday pot", true, 250.0));
        assert!(!a[0].saver && a[2].words.is_empty());
        assert!(add_account(&t, "holiday POT", "2026-12-27", 1.0).is_err(), "a second one with the name");
        assert!(add_account(&t, " # ", "2026-12-27", 1.0).is_err() && add_account(&t, "X", "soon", 1.0).is_err());
        // Words that look like a setting are a name, and a later balance and its words keep the mark.
        let odd = add_account(old, "Kind: savings · 2026", "2026-12-27", 1.0).unwrap();
        assert_eq!(parse_accounts(&odd)[2].name, "Kind: savings - 2026");
        let more = set_words(&set_balance(&t, "Holiday pot", "2026-12-28", 300.0).unwrap(), "Holiday pot", &["POT".into()]).unwrap();
        assert!(parse_accounts(&more)[2].saver && parse_accounts(&more)[2].words == ["POT"]);
        assert_eq!(drop_account(&more, "holiday pot").unwrap(), old);
        assert!(drop_account(old, "Holiday pot").is_err());
        assert_eq!(parse_accounts(&add_account("", "Pot", "2026-12-27", 1.0).unwrap()).len(), 3); // the two of an empty file stay
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    sheet::shake(g, t);
    let (w, x, d) = (g.word(), g.word(), g.day());
    let (n, raw) = g.line(t);
    g.run("amount", || { amount(&w); money(&w); date(&d); mask(&w); mask(t); });
    let mut tx = g.run("parse_tx", || parse_tx(t)).unwrap_or_default();
    let acc = g.run("parse_accounts", || parse_accounts(t)).unwrap_or_default();
    let plan = g.run("parse_plan", || parse_plan(t)).unwrap_or_default();
    let labels = g.run("labels", || Labels::new(t, &plan, None));
    if let Some(l) = labels { let all = tx.iter().take(300).cloned().collect::<Vec<_>>(); g.run("apply labels", || drop(l.all(&all))); }
    g.run("twice", || twice::mark(&mut tx, &acc, &plan.said, "2026-12-20"));
    g.edit("section_add", t, 0, || Ok(section_add(t, "Bills", &plan_line(&w)?)));
    g.edit("section_put", t, 1, || Ok(section_put(t, "Bills", &plan_line(&w)?)));
    g.edit("plan_edit", t, 1, || plan_edit(t, n, &raw, &w));
    let name = acc.first().map_or(w.clone(), |a| a.name.clone());
    g.edit("set_balance", t, 1, || set_balance(t, &name, &d, -1.5));
    g.edit("add_account", t, 0, || add_account(t, &x, &d, 1.5));
    g.edit("drop_balance", t, 2, || drop_balance(t, &name, "2026-12"));
    g.edit("set_words", t, t.lines().count(), || set_words(t, &name, &[w.clone(), x.clone()]));
    g.run("drop_account", || drop(drop_account(t, &name)));
    if let Some(f) = tx.first() { g.edit("put_place", t, 1, || Ok(put_place(t, f, &no_arrow(&w), &no_arrow(&x)))); g.run("key", || drop(key(f))); }
    g.run("real", || drop(real(t, n, &raw)));
}
