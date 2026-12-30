//! What this month used, by feature, from the numbers in the answers themselves. It is a help for the eye, not a bill:
//! the bill is on platform.claude.com. A file on this computer alone, `claude-used.json`.

use super::{Kind, FABLE, HAIKU, OPUS, SONNET};
use crate::foryou::local;
use crate::notes::{read, saving, write_atomic};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[derive(Serialize, Deserialize, Clone, Copy, Default, Debug, PartialEq)]
struct Sum { asks: u64, read: u64, wrote: u64, searches: u64, dollars: f64 }
#[derive(Serialize, Deserialize, Default)]
struct Month { month: String, by: BTreeMap<String, Sum> }

/// One feature: how many answers, the tokens both ways together, and about how many dollars.
#[derive(Serialize)]
pub struct Line { name: String, asks: u64, tokens: u64, dollars: f64 }

fn file() -> PathBuf {
    // The tests never count among his own.
    if cfg!(test) { return std::env::temp_dir().join(format!("lifeos-claude-used-{}.json", std::process::id())); }
    local().join("claude-used.json")
}
fn now() -> String { chrono::Local::now().format("%Y-%m").to_string() }
/// Another month, or a file that cannot be read, starts at nothing.
fn load(f: &Path, month: &str) -> Month { read(f).ok().and_then(|t| serde_json::from_str::<Month>(&t).ok()).filter(|m| m.month == month).unwrap_or_else(|| Month { month: month.into(), ..Month::default() }) }

/// Dollars for a million tokens: new, kept for later, read again, written. From platform.claude.com/docs, 24 December 2026.
fn price(model: &str, long: bool) -> [f64; 4] {
    if model.starts_with(FABLE) { [8.0, 10.0, 0.2, 40.0] }
    else if model.starts_with(OPUS) { [4.0, 5.0, 0.2, 20.0] }
    else if model.starts_with(SONNET) { [2.0, 2.5, 0.1, 10.0] }
    else if model.starts_with(HAIKU) { if long { [0.5, 0.625, 0.05, 2.5] } else { [0.1, 0.125, 0.01, 0.5] } }
    // Not one this app asks for. Rather too much than too little.
    else { [4.0, 5.0, 0.2, 20.0] }
}
const SEARCH: f64 = 0.01;

fn sum(model: &str, u: &Value) -> Sum {
    let n = |v: &Value| v.as_u64().unwrap_or(0);
    let (new, kept, again, wrote) = (n(&u["input_tokens"]), n(&u["cache_creation_input_tokens"]), n(&u["cache_read_input_tokens"]), n(&u["output_tokens"]));
    let searches = n(&u["server_tool_use"]["web_search_requests"]);
    let read = new + kept + again;
    let p = price(model, read > 100_000);
    let dollars = (new as f64 * p[0] + kept as f64 * p[1] + again as f64 * p[2] + wrote as f64 * p[3]) / 1e6 + searches as f64 * SEARCH;
    Sum { asks: 1, read, wrote, searches, dollars }
}

/// Counts that are on their way to the file.
static OPEN: AtomicUsize = AtomicUsize::new(0);
/// Counts beside the answer, which never waits for the save lock.
pub(super) fn count(kind: Kind, model: &str, usage: &Value) {
    let s = sum(model, usage);
    OPEN.fetch_add(1, Relaxed);
    std::thread::spawn(move || { add(&file(), &now(), kind.set().name, s); OPEN.fetch_sub(1, Relaxed); });
}
/// Before the app closes: a count that is on its way gets two seconds.
pub(crate) fn settle() {
    for _ in 0..40 {
        if OPEN.load(Relaxed) == 0 { return; }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}
/// The window and the background process both count, so the save lock holds the file. A count that fails stops no answer.
fn add(f: &Path, month: &str, name: &str, s: Sum) {
    let _one = saving();
    if read(f).is_err() { return; } // held for a moment: one question is not counted, the month stays
    let mut m = load(f, month);
    let e = m.by.entry(name.into()).or_default();
    *e = Sum { asks: e.asks + s.asks, read: e.read + s.read, wrote: e.wrote + s.wrote, searches: e.searches + s.searches, dollars: e.dollars + s.dollars };
    let _ = serde_json::to_string(&m).map(|t| write_atomic(f, &t));
}

pub(super) fn of(kind: Kind) -> f64 { load(&file(), &now()).by.get(kind.set().name).map_or(0.0, |s| s.dollars) }

/// This month, the dearest feature first.
pub(super) fn month() -> Vec<Line> { lines(load(&file(), &now())) }
fn lines(m: Month) -> Vec<Line> {
    let mut l: Vec<Line> = m.by.into_iter().map(|(name, s)| Line { name, asks: s.asks, tokens: s.read + s.wrote, dollars: s.dollars }).collect();
    l.sort_by(|a, b| b.dollars.total_cmp(&a.dollars));
    l
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_month_adds_up_by_feature_and_the_next_one_starts_at_nothing() {
        let f = std::env::temp_dir().join(format!("lifeos-used-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&f);
        let u = json!({ "input_tokens": 1000, "cache_creation_input_tokens": 2000, "cache_read_input_tokens": 10_000, "output_tokens": 500, "server_tool_use": { "web_search_requests": 2 } });
        let one = sum(SONNET, &u);
        assert_eq!((one.read, one.wrote, one.searches), (13_000, 500, 2));
        assert!((one.dollars - (0.002 + 0.005 + 0.001 + 0.005 + 0.02)).abs() < 1e-9, "{}", one.dollars);
        add(&f, "2026-12", "For you", one);
        add(&f, "2026-12", "For you", one);
        add(&f, "2026-12", "Jarvis", sum(OPUS, &json!({ "input_tokens": 1_000_000, "output_tokens": 0 })));
        let l = lines(load(&f, "2026-12"));
        assert_eq!(l.iter().map(|l| (l.name.as_str(), l.asks, l.tokens)).collect::<Vec<_>>(), [("Jarvis", 1, 1_000_000), ("For you", 2, 27_000)]);
        assert!(lines(load(&f, "2027-01")).is_empty());
        std::fs::write(&f, "{\"month\":").unwrap();
        assert!(lines(load(&f, "2026-12")).is_empty(), "a broken count is a new one");
        let _ = std::fs::remove_file(&f);
    }

    #[test]
    fn a_count_that_cannot_be_read_is_not_started_again() {
        let f = std::env::temp_dir().join(format!("lifeos-used-held-{}.json", std::process::id()));
        std::fs::write(&f, [0xFF, 0xFE, 0x00]).unwrap(); // not readable, as a file that another program holds
        add(&f, "2026-12", "Jarvis", Sum::default());
        assert_eq!(std::fs::read(&f).unwrap(), [0xFF, 0xFE, 0x00]);
        let _ = std::fs::remove_file(&f);
    }

    #[test]
    fn the_small_model_costs_more_for_a_long_question() {
        let of = |n: u64| sum("claude-haiku-5-5", &json!({ "input_tokens": n })).dollars / n as f64 * 1e6;
        assert!((of(100_000) - 0.1).abs() < 1e-9 && (of(100_001) - 0.5).abs() < 1e-9);
    }
}
