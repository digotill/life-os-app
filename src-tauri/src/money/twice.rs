//! Lines that stand twice, as two statements that overlap leave them. The page, Overview, Shopping and Jarvis all count what this leaves.
//! A line is taken out only when two typed balances prove it, or when the user said so. Three lines or more that look like it are asked about.

use super::{Account, Said, Tx, INTEREST};
use std::collections::HashMap;

/// An account that holds savings: its balance stands apart from the money for each day. As isSaver in books.ts.
fn saver(name: &str) -> bool {
    let low = format!(" {} ", name.to_lowercase());
    ["saving", "saver", " isa ", "invest", "premium bond", "jonas", "pension", " sjf "].iter().any(|w| low.contains(w))
}

/// A balance at the end of a day, all accounts of each day together. `inside`: the day has more to come, so some lines of it can be later.
struct Point { date: String, amount: f64, inside: bool }

/// Only months for which each account has its balance. As `typed` in books.ts.
fn points(accounts: &[Account]) -> Vec<Point> {
    let day: Vec<&Account> = accounts.iter().filter(|a| !a.months.is_empty() && !a.saver && !saver(&a.name) && a.months.iter().all(|m| m.cur.is_empty())).collect();
    let Some(first) = day.first() else { return vec![] };
    first.months.iter().filter_map(|m| {
        let all: Vec<_> = day.iter().filter_map(|a| a.months.iter().find(|x| x.month == m.month)).collect();
        if all.len() < day.len() { return None; }
        let date = all.iter().map(|b| if b.day.is_empty() { format!("{}-31", b.month) } else { b.day.clone() }).max()?; // 31: after every day of its month
        Some(Point { date, amount: all.iter().map(|b| b.amount).sum(), inside: all.iter().any(|b| !b.day.is_empty()) })
    }).collect()
}

/// The second copy of lines that stand twice, `at` in the order of their days: all of them, and those of days in a row in which every
/// line has its copy, three or more.
fn copies(txs: &[Tx], at: &[usize], real: &dyn Fn(&str) -> bool) -> (Vec<usize>, Vec<Vec<usize>>) {
    let (mut all, mut sure, mut run) = (vec![], vec![], vec![]);
    let mut close = |run: &mut Vec<usize>| { if run.len() > 2 { sure.push(std::mem::take(run)); } run.clear(); };
    for day in at.chunk_by(|a, b| txs[*a].date == txs[*b].date) {
        if real(&txs[day[0]].date) { close(&mut run); continue; }
        let mut groups: Vec<(String, Vec<usize>)> = vec![];
        let mut place: HashMap<String, usize> = HashMap::new();
        for &i in day {
            let k = format!("{}{} {}", txs[i].cur, txs[i].amount, txs[i].desc.trim().to_lowercase());
            let g = *place.entry(k.clone()).or_insert_with(|| { groups.push((k, vec![])); groups.len() - 1 });
            groups[g].1.push(i);
        }
        let second: Vec<usize> = groups.iter().flat_map(|(_, g)| g[g.len().div_ceil(2)..].to_vec()).collect();
        all.extend(&second);
        if groups.iter().all(|(_, g)| g.len() % 2 == 0) { run.extend(second); } else { close(&mut run); }
    }
    close(&mut run);
    (all, sure)
}

/// Sets `twice` on the lines that count for nothing, and `maybe` on those that the user is asked about: the days of their run, "2026-11-07 to 2026-11-09".
pub(super) fn mark(txs: &mut [Tx], accounts: &[Account], said: &[Said], today: &str) {
    let real = |d: &str| said.iter().any(|s| s.what == "real" && s.from.as_str() <= d && d <= s.to.as_str());
    let sum = |at: &[usize]| at.iter().filter(|i| txs[**i].cur.is_empty() && txs[**i].cat != INTEREST).map(|i| txs[*i].amount).sum::<f64>();
    let mut at: Vec<usize> = (0..txs.len()).filter(|i| !txs[*i].cash).collect();
    at.sort_by(|a, b| txs[*a].date.cmp(&txs[*b].date));
    let until = at.iter().rev().map(|i| txs[*i].date.as_str()).find(|d| *d <= today).unwrap_or("").to_string();
    // Only a balance of a day that the lines go on to can prove them. The end of a month is its last day, and the lines may end there.
    let end = |p: &Point| if p.inside { p.date.clone() } else { last_day(&p.date[..7]) };
    let mut known: Vec<Point> = points(accounts).into_iter().filter(|p| end(p) <= until).collect();
    known.sort_by(|a, b| a.date.cmp(&b.date));
    // How many lines came before a balance: all of its day, or fewer when it was typed in the middle of it.
    let cuts = |p: &Point| { let hi = at.partition_point(|i| txs[*i].date <= p.date); let lo = if p.inside { at.partition_point(|i| txs[*i].date < p.date) } else { hi }; (lo..=hi).rev().collect::<Vec<_>>() };
    let (mut out, mut ask): (Vec<usize>, Vec<Vec<usize>>) = (vec![], vec![]);
    let mut starts: Vec<usize> = known.first().map(&cuts).unwrap_or_default();
    let mut first = starts.first().copied().unwrap_or(0);
    for (n, w) in known.windows(2).enumerate() {
        let need = w[1].amount - w[0].amount;
        let ends = cuts(&w[1]);
        let fits = |a: usize, b: usize, how: usize| {
            let here = &at[a.min(b)..b];
            let gone = match how { 0 => vec![], 1 => copies(txs, here, &real).1.concat(), _ => copies(txs, here, &real).0 };
            ((sum(here) - sum(&gone) - need).abs() < 0.005).then_some((a, b, gone))
        };
        // As few lines as can be: first none at all, for each moment the balance can be of.
        let found = (0..3).find_map(|how| ends.iter().flat_map(|b| starts.iter().map(move |a| (*a, *b))).find_map(|(a, b)| fits(a, b, how)));
        let (a, b, extra) = found.unwrap_or_else(|| { let (a, b) = (starts[0], ends[0]); ask.extend(copies(txs, &at[a.min(b)..b], &real).1); (a, b, vec![]) });
        if n == 0 { first = a; }
        out.extend(extra);
        starts = vec![b];
    }
    let last = if known.len() > 1 { starts[0] } else { first };
    for part in [&at[..first], &at[last..]] { ask.extend(copies(txs, part, &real).1); }
    let mut maybe: Vec<(usize, String)> = vec![];
    for run in ask {
        let (from, to) = (txs[run[0]].date.clone(), txs[run[run.len() - 1]].date.clone());
        if said.iter().any(|s| s.what == "once" && s.from <= from && to <= s.to) { out.extend(run); }
        else { maybe.extend(run.into_iter().map(|i| (i, format!("{from} to {to}")))); }
    }
    for i in out { txs[i].twice = true; }
    for (i, days) in maybe { txs[i].maybe = days; }
}

fn last_day(month: &str) -> String {
    let d = chrono::NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d").unwrap_or_default();
    (d + chrono::Months::new(1) - chrono::Days::new(1)).format("%Y-%m-%d").to_string()
}

#[cfg(test)]
mod tests {
    use super::super::{parse_accounts, parse_tx};
    use super::*;

    const SEP: &str = "- 2026-09-01 · 100 · JOB\n- 2026-09-05 · -10 · KIOSK\n- 2026-09-07 · -20 · LAMP SHOP\n";
    fn out(lines: &str, accounts: &str, said: &[Said]) -> (Vec<String>, Vec<String>) {
        let mut t = parse_tx(lines);
        mark(&mut t, &if accounts.is_empty() { vec![] } else { parse_accounts(accounts) }, said, "2026-12-10");
        (t.iter().filter(|t| t.twice).map(|t| t.desc.clone()).collect(), t.iter().filter(|t| !t.maybe.is_empty()).map(|t| t.maybe.clone()).collect())
    }
    fn say(what: &str) -> [Said; 1] { [Said { from: "2026-09-01".into(), to: "2026-09-07".into(), what: what.into() }] }

    #[test]
    fn copies_are_asked_about_and_taken_out_only_after_a_yes() {
        let all = format!("{SEP}{SEP}");
        let days = vec!["2026-09-01 to 2026-09-07".to_string(); 3];
        assert_eq!(out(&all, "", &[]), (vec![], days));
        assert_eq!(out(&all, "", &say("once")).0.len(), 3);
        assert_eq!(out(&all, "", &say("real")), (vec![], vec![]));
        // Two equal fares a day, three days long: asked about, never taken out by itself.
        let fares: String = (7..10).map(|d| format!("- 2026-09-0{d} · -2.8 · BUS\n").repeat(2)).collect();
        assert_eq!((out(&fares, "", &[]).0.len(), out(&fares, "", &[]).1.len()), (0, 3));
    }

    #[test]
    fn balances_prove_copies_also_from_the_middle_of_a_month() {
        let one = format!("{SEP}- 2026-09-20 · -5 · BUS\n- 2026-09-20 · -5 · BUS\n");
        // One bus of two is a copy only when the balances say so.
        assert_eq!(out(&one, "## Bank\n- 2026-08: 0\n- 2026-09: 65\n", &[]).0.len(), 0, "August is before the first line");
        let aug = format!("- 2026-08-30 · -1 · KIOSK\n{one}- 2026-10-02 · -1 · KIOSK\n");
        assert_eq!(out(&aug, "## Bank\n- 2026-08: 0\n- 2026-09: 65\n", &[]).0, ["BUS"]);
        assert_eq!(out(&aug, "## Bank\n- 2026-08: 0\n- 2026-09: 60\n", &[]).0.len(), 0);
        assert_eq!(out(&aug, "## Bank\n- 2026-08: 0\n- 2026-09-10: 70\n", &[]).0.len(), 0);
        // Typed at noon on the 20th, between the two fares: nothing is wrong and nothing goes.
        assert_eq!(out(&aug, "## Bank\n- 2026-08: 0\n- 2026-09-20: 65\n", &[]).0.len(), 0);
        let twice = format!("- 2026-08-30 · -1 · KIOSK\n{SEP}{SEP}- 2026-10-02 · -1 · KIOSK\n");
        assert_eq!(out(&twice, "## Bank\n- 2026-08: 0\n- 2026-09-10: 70\n", &[]).0.len(), 3);
        assert_eq!(out(&twice, "## Bank\n- 2026-08: 0\n- 2026-09-10: 140\n", &[]), (vec![], vec![]), "a balance proves them all real");
        assert_eq!(out(&twice, "## Bank\n- 2026-08: 0\n- 2026-09-10: 99\n", &[]).1.len(), 3, "a balance that fits neither way asks");
        assert_eq!(out("", "## Bank\n- 2026-08: 0\n", &[]).0.len(), 0);
    }
}
