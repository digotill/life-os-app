//! The days of an event that repeats. Its rule is the text that every calendar program knows (RFC 5545):
//! `FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE;UNTIL=20270330T225959Z`.

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Weekday};

type R<T> = Result<T, String>;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Freq { Day, Week, Month, Year }

/// The end of a repeat: a moment, or a day or clock time where the event is.
#[derive(Clone, Copy, PartialEq, Debug)]
enum End { None, Moment(i64), Wall(NaiveDateTime) }

#[derive(Clone, Debug)]
pub struct Rule { freq: Freq, every: u32, count: Option<u32>, end: End, months: Vec<i32>, days: Vec<i32>, year_days: Vec<i32>, week_days: Vec<(i32, Weekday)>, pos: Vec<i32>, week_start: Weekday }

const NAMES: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
fn weekday(s: &str) -> R<Weekday> { NAMES.iter().position(|n| n.eq_ignore_ascii_case(s)).and_then(|i| Weekday::try_from(i as u8).ok()).ok_or(format!("Life OS does not know the day {s}")) }

/// "20261214", "20261214T225959" or "20261214T225959Z".
fn end(s: &str) -> R<End> {
    let bad = || format!("Life OS does not know the last day {s}");
    if let Some(utc) = s.strip_suffix(['Z', 'z']) { return NaiveDateTime::parse_from_str(utc, "%Y%m%dT%H%M%S").ok().filter(crate::notes::real).map(|t| End::Moment(t.and_utc().timestamp())).ok_or_else(bad); }
    if s.contains(['T', 't']) { return NaiveDateTime::parse_from_str(s, "%Y%m%dT%H%M%S").ok().filter(crate::notes::real).map(End::Wall).ok_or_else(bad); }
    NaiveDate::parse_from_str(s, "%Y%m%d").ok().filter(crate::notes::real).and_then(|d| d.and_hms_opt(23, 59, 59)).map(End::Wall).ok_or_else(bad)
}

pub fn parse(text: &str) -> R<Rule> {
    let mut r = Rule { freq: Freq::Day, every: 1, count: None, end: End::None, months: vec![], days: vec![], year_days: vec![], week_days: vec![], pos: vec![], week_start: Weekday::Mon };
    let mut known = false;
    for part in text.split_once(':').filter(|(k, _)| k.eq_ignore_ascii_case("RRULE")).map_or(text, |(_, r)| r).split(';').filter(|p| !p.is_empty()) {
        let (k, v) = part.split_once('=').ok_or(format!("Life OS does not know the rule {part}"))?;
        let odd = |_| format!("Life OS does not know the rule {part}");
        let list = || v.split(',').map(|n| n.trim().parse::<i32>().map_err(odd).map(|n| n.clamp(-9999, 9999))).collect::<R<Vec<i32>>>();
        match k.to_ascii_uppercase().as_str() {
            "FREQ" => { known = true; r.freq = match v.to_ascii_uppercase().as_str() { "DAILY" => Freq::Day, "WEEKLY" => Freq::Week, "MONTHLY" => Freq::Month, "YEARLY" => Freq::Year, _ => return Err(format!("Life OS does not know the rule {part}")) } }
            "INTERVAL" => r.every = v.parse::<u32>().map_err(odd)?.max(1),
            "COUNT" => r.count = Some(v.parse().map_err(odd)?),
            "UNTIL" => r.end = end(v)?,
            "BYMONTH" => r.months = list()?,
            "BYMONTHDAY" => r.days = list()?,
            "BYYEARDAY" => r.year_days = list()?,
            "BYSETPOS" => r.pos = list()?,
            "WKST" => r.week_start = weekday(v)?,
            "BYDAY" => for d in v.split(',').map(str::trim) {
                let (n, name) = d.split_at_checked(d.len().saturating_sub(2)).ok_or(format!("Life OS does not know the day {d}"))?;
                r.week_days.push((if n.is_empty() { 0 } else { n.parse().map_err(odd)? }, weekday(name)?));
            },
            _ => return Err(format!("Life OS does not know the rule {part}")),
        }
    }
    if known { Ok(r) } else { Err(format!("Life OS does not know the rule {text}")) }
}

fn month_len(y: i32, m: u32) -> u32 { (28..=31).rev().find(|d| NaiveDate::from_ymd_opt(y, m, *d).is_some()).unwrap_or(28) }
/// Is `d` the nth of its weekday between these two days? A minus counts from the end, 0 is every one.
fn nth(d: NaiveDate, n: i32, from: NaiveDate, to: NaiveDate) -> bool {
    n == 0 || (n > 0 && (d - from).num_days() / 7 == i64::from(n - 1)) || (n < 0 && (to - d).num_days() / 7 == -i64::from(n) - 1)
}

impl Rule {
    /// The days of period number `i` since the first day, sorted. None when there is no such time.
    fn period(&self, first: NaiveDate, i: u32) -> Option<Vec<NaiveDate>> {
        let step = i64::from(i) * i64::from(self.every);
        let (from, to) = match self.freq {
            Freq::Day => { let d = first.checked_add_signed(Duration::days(step))?; (d, d) }
            Freq::Week => {
                let monday = first.checked_sub_signed(Duration::days(i64::from(first.weekday().days_since(self.week_start))))?;
                let d = monday.checked_add_signed(Duration::days(step * 7))?;
                (d, d.checked_add_signed(Duration::days(6))?)
            }
            Freq::Month => {
                let m = i64::from(first.year()) * 12 + i64::from(first.month0()) + step;
                let (y, m) = (i32::try_from(m.div_euclid(12)).ok()?, m.rem_euclid(12) as u32 + 1);
                (NaiveDate::from_ymd_opt(y, m, 1)?, NaiveDate::from_ymd_opt(y, m, month_len(y, m))?)
            }
            Freq::Year => { let y = first.year().checked_add(i32::try_from(step).ok()?)?; (NaiveDate::from_ymd_opt(y, 1, 1)?, NaiveDate::from_ymd_opt(y, 12, 31)?) }
        };
        if !crate::notes::real(&from) { return None; } // a repeat ends with the year 9999
        let in_month = |d: NaiveDate| (d.with_day(1).unwrap_or(d), d.with_day(month_len(d.year(), d.month())).unwrap_or(d));
        let by_day = !self.week_days.is_empty();
        let mut days: Vec<NaiveDate> = from.iter_days().take_while(|d| *d <= to).filter(|d| {
            if !self.months.is_empty() && !self.months.contains(&(d.month() as i32)) { return false; }
            let len = month_len(d.year(), d.month()) as i32;
            if !self.days.is_empty() && !self.days.iter().any(|n| *n == d.day() as i32 || (*n < 0 && len + n + 1 == d.day() as i32)) { return false; }
            let year_len = if d.leap_year() { 366 } else { 365 };
            if !self.year_days.is_empty() && !self.year_days.iter().any(|n| *n == d.ordinal() as i32 || (*n < 0 && year_len + n + 1 == d.ordinal() as i32)) { return false; }
            if by_day {
                // "The second Monday" is one of the month, or of the year when no month is given.
                let (a, b) = if self.freq == Freq::Year && self.months.is_empty() { (from, to) } else { in_month(*d) };
                if !self.week_days.iter().any(|(n, w)| *w == d.weekday() && (matches!(self.freq, Freq::Day | Freq::Week) || nth(*d, *n, a, b))) { return false; }
            }
            if by_day || !self.days.is_empty() || !self.year_days.is_empty() { return true; }
            // Nothing said: the same day as the first one.
            match self.freq {
                Freq::Day => true,
                Freq::Week => d.weekday() == first.weekday(),
                Freq::Month => d.day() == first.day(),
                Freq::Year => d.day() == first.day() && (!self.months.is_empty() || d.month() == first.month()),
            }
        }).collect();
        if !self.pos.is_empty() {
            let n = days.len() as i32;
            let mut at: Vec<i32> = self.pos.iter().map(|p| if *p > 0 { p - 1 } else { n + p }).filter(|p| (0..n).contains(p)).collect();
            at.sort_unstable();
            at.dedup();
            days = at.into_iter().map(|p| days[p as usize]).collect();
        }
        Some(days)
    }

    /// Each day of the repeat from its first one on, until `stop` says that it is far enough. `moment` gives the second of a clock time.
    pub fn each(&self, first: NaiveDateTime, moment: impl Fn(NaiveDateTime) -> i64, mut stop: impl FnMut(NaiveDateTime, i64) -> bool) {
        let (mut left, mut empty) = (self.count.unwrap_or(u32::MAX), 0);
        for i in 0.. {
            let Some(days) = self.period(first.date(), i) else { return };
            // 30 February never comes: such a rule ends here, not in the year 200000.
            empty = if days.is_empty() { empty + 1 } else { 0 };
            if empty > 1500 { return; }
            for d in days {
                let t = d.and_time(first.time());
                if t < first { continue; }
                if left == 0 { return; }
                let at = moment(t);
                if match self.end { End::None => false, End::Moment(e) => at > e, End::Wall(e) => t > e } { return; }
                left -= 1;
                if stop(t, at) { return; }
            }
            if first.date().year() + 400 < i32::MAX && i > 400 * 366 { return; }
        }
    }

    pub fn weekly(&self) -> bool { self.freq == Freq::Week }
    pub fn plain(&self) -> bool { self.days.is_empty() && self.week_days.is_empty() && self.pos.is_empty() && self.months.is_empty() && self.year_days.is_empty() }
}

/// The parts of a rule without one that is named here.
pub fn without(text: &str, keys: &[&str]) -> Vec<String> {
    text.split(';').filter(|p| !p.is_empty() && !keys.iter().any(|k| p.to_ascii_uppercase().starts_with(&format!("{k}=")))).map(String::from).collect()
}

/// The weekdays of a weekly rule, moved by some days: "MO,WE" a day on is "TU,TH".
pub fn turned(text: &str, days: i64) -> String {
    text.split(';').map(|p| match p.split_once('=') {
        Some((k, v)) if k.eq_ignore_ascii_case("BYDAY") => format!("BYDAY={}", v.split(',').map(|d| weekday(d.trim()).map_or(d.to_string(), |w| NAMES[(i64::from(w.num_days_from_monday()) + days).rem_euclid(7) as usize].to_string())).collect::<Vec<_>>().join(",")),
        _ => p.to_string(),
    }).collect::<Vec<_>>().join(";")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each line: a rule, the first day, and the days that another program (dateutil of Python) makes of it.
    #[test]
    fn the_days_are_those_of_the_standard() {
        let mut n = 0;
        for l in include_str!("made-up/rules.txt").lines() {
            let p: Vec<&str> = l.split('|').collect();
            let first = NaiveDateTime::parse_from_str(p[1], "%Y-%m-%dT%H:%M").unwrap();
            let mut got = vec![];
            parse(p[0]).unwrap().each(first, |t| t.and_utc().timestamp(), |t, _| { got.push(t.format("%Y-%m-%d").to_string()); got.len() == 14 });
            assert_eq!(got.join(" "), p[2], "{} from {}", p[0], p[1]);
            n += 1;
        }
        assert!(n > 150);
    }

    #[test]
    fn a_rule_that_is_not_known_says_so_and_one_that_never_comes_ends() {
        for bad in ["", "FREQ=HOURLY", "BYDAY=MO", "FREQ=WEEKLY;BYDAY=XX", "FREQ=WEEKLY;BYWEEKNO=3", "FREQ=DAILY;UNTIL=soon", "FREQ=DAILY;COUNT=x"] { assert!(parse(bad).is_err(), "{bad}"); }
        let mut n = 0;
        parse("RRULE:FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=30").unwrap().each(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(9, 0, 0).unwrap(), |t| t.and_utc().timestamp(), |_, _| { n += 1; false });
        assert_eq!(n, 0);
    }

    #[test]
    fn a_week_can_be_turned() {
        assert_eq!(turned("FREQ=WEEKLY;BYDAY=MO,SU;COUNT=3", 1), "FREQ=WEEKLY;BYDAY=TU,MO;COUNT=3");
        assert_eq!(turned("FREQ=WEEKLY;BYDAY=MO", -1), "FREQ=WEEKLY;BYDAY=SU");
        assert_eq!(without("FREQ=WEEKLY;UNTIL=20270101;BYDAY=MO", &["UNTIL", "COUNT"]).join(";"), "FREQ=WEEKLY;BYDAY=MO");
    }
}
