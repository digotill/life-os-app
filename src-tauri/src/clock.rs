//! Plan > Clock: alarms and one timer, in `clock.md`. The background process rings them (clock/ring.rs), so they need no open window.
//!   ## Alarms
//!   - [x] 06:15 · Wake up · mon tue wed thu fri · 3 before, 5 min apart · skip 2027-03-02
//!   - [x] 09:00 · Early train · on 2027-03-02
//!   ## Timer
//!   - 0:25:00 · Pasta · ends 2026-12-28T12:00:00.000Z      (or `left 0:12:03` while it is paused)
//!   ## Last timers
//!   - 0:10:00
//!
//! An alarm is a time on the clock of wherever the computer is: 06:15 is 06:15 in Lisbon and in London. A timer ends at one moment, everywhere.
//! One that is over needs no write: a date or an end that has passed counts as off.

pub mod ring;

use crate::home::{check, clean, edit, segments};
use crate::notes::{read, root, saving};
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, SecondsFormat, TimeZone, Utc};
use serde::{Deserialize, Serialize};

type R<T> = Result<T, String>;

pub(crate) const FILE: &str = "clock.md";
const START: &str = "# Clock\n";
const ALARMS: &str = "## Alarms";
const TIMER: &str = "## Timer";
const LAST: &str = "## Last timers";
const DAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
/// The three that stand there before one was used.
const FIRST: [u32; 3] = [10 * 60, 15 * 60, 30 * 60];
const LONGEST: u32 = 99 * 3600 + 59 * 60 + 59;
const BEFORE: u32 = 10;
const APART: u32 = 60;

fn day<S: serde::Serializer>(d: &Option<NaiveDate>, s: S) -> Result<S::Ok, S::Error> { d.map(|d| d.to_string()).serialize(s) }

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Alarm {
    pub line: usize,
    pub raw: String,
    /// Its switch. A single one whose day is over is off.
    pub on: bool,
    pub time: String,
    pub name: String,
    /// 0 is Monday. None: it rings once, on `date`.
    pub days: Vec<u32>,
    #[serde(serialize_with = "day")]
    pub date: Option<NaiveDate>,
    /// So many rings come first, so many minutes apart.
    pub before: u32,
    pub gap: u32,
    /// The day that is left out.
    #[serde(serialize_with = "day")]
    pub skip: Option<NaiveDate>,
    /// The next time the alarm itself is due, in Unix milliseconds, and its next ring, which can be an early one.
    pub due: Option<i64>,
    pub next: Option<i64>,
    #[serde(skip)]
    more: Vec<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Timer { pub name: String, pub secs: u32, /** when it ends, in Unix milliseconds; None while it is paused */ pub ends: Option<i64>, /** what is left of a paused one, in seconds */ pub left: u32 }

/// What the page sends for an alarm.
#[derive(Deserialize, Debug, Clone, Default)]
pub struct Want { pub time: String, #[serde(default)] pub name: String, #[serde(default)] pub days: Vec<u32>, #[serde(default)] pub before: u32, #[serde(default)] pub gap: u32 }

#[derive(Serialize, Debug, Clone, Default)]
pub struct Clock { pub alarms: Vec<Alarm>, pub timer: Option<Timer>, pub last: Vec<u32>, /** the background process runs, so something rings */ pub rings: bool }

/// One moment to ring.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Ring { pub at: i64, /** when the alarm itself is due; the same as `at` for the last ring */ pub due: i64, /** how many come after this one */ pub more: u32, pub gap: u32, pub name: String, pub time: String, /** the line of the alarm, "" for the timer */ pub raw: String, pub day: NaiveDate }

fn time_of(s: &str) -> Option<NaiveTime> { NaiveTime::parse_from_str(s.trim(), "%H:%M").ok() }

/// 0:25:00, also 25:00.
fn secs_of(s: &str) -> Option<u32> {
    let p: Vec<u32> = s.split(':').map(|n| n.parse().ok().filter(|n| *n < 100_000)).collect::<Option<_>>()?;
    let n = match p[..] { [h, m, s] => h * 3600 + m * 60 + s, [m, s] => m * 60 + s, _ => return None };
    (1..=LONGEST).contains(&n).then_some(n)
}
pub(crate) fn hms(n: u32) -> String { format!("{}:{:02}:{:02}", n / 3600, n / 60 % 60, n % 60) }

/// "3 before, 5 min apart"
fn early_of(s: &str) -> Option<(u32, u32)> {
    let (n, gap) = s.strip_suffix(" min apart")?.split_once(" before, ")?;
    Some((n.parse().ok().filter(|n| (1..=BEFORE).contains(n))?, gap.parse().ok().filter(|n| (1..=APART).contains(n))?))
}
fn days_of(s: &str) -> Option<Vec<u32>> {
    if s == "every day" { return Some((0..7).collect()); }
    s.split_whitespace().map(|w| DAYS.iter().position(|d| *d == w).map(|i| i as u32)).collect()
}

/// This time on this day here. In the hour that summer time skips it is an hour later, and never lost.
fn moment(day: NaiveDate, at: NaiveTime) -> i64 {
    let t = NaiveDateTime::new(day, at);
    Local.from_local_datetime(&t).earliest().or_else(|| Local.from_local_datetime(&(t + Duration::hours(1))).earliest()).map_or(0, |t| t.timestamp_millis())
}

impl Alarm {
    fn read(line: usize, raw: &str) -> Option<Alarm> {
        let t = crate::notes::item(raw)?;
        let (on, rest) = (t.get(..3)?.eq_ignore_ascii_case("[x]"), t.strip_prefix("[x]").or(t.strip_prefix("[X]")).or(t.strip_prefix("[ ]"))?);
        let s = segments(rest);
        let time = time_of(s.first()?)?;
        let mut a = Alarm { line, raw: raw.into(), on, time: time.format("%H:%M").to_string(), name: s.get(1).unwrap_or(&"Alarm").to_string(), gap: 5, ..Default::default() };
        // The name is always the second, whatever it says: "skip the gym" is a name.
        for p in s.iter().skip(2) {
            if let Some(d) = p.strip_prefix("on ").and_then(crate::home::ymd) { a.date = Some(d); }
            else if let Some(d) = p.strip_prefix("skip ").and_then(crate::home::ymd) { a.skip = Some(d); }
            else if let Some(e) = early_of(p) { (a.before, a.gap) = e; }
            else if let Some(d) = days_of(p) { a.days = d; }
            else { a.more.push(p.to_string()); }
        }
        Some(a)
    }

    fn write(&self) -> String {
        let mut p = vec![self.time.clone(), self.name.clone()];
        if self.days.len() == 7 { p.push("every day".into()); } else if !self.days.is_empty() { p.push(self.days.iter().map(|d| DAYS[*d as usize]).collect::<Vec<_>>().join(" ")); }
        else if let Some(d) = self.date { p.push(format!("on {d}")); }
        if self.before > 0 { p.push(format!("{} before, {} min apart", self.before, self.gap)); }
        if let Some(d) = self.skip.filter(|_| !self.days.is_empty()) { p.push(format!("skip {d}")); }
        p.extend(self.more.iter().cloned());
        format!("[{}] {}", if self.on { "x" } else { " " }, p.join(" · "))
    }

    /// The days on which it is due, from the day before `from`: an early ring can fall on the evening before.
    fn days_from(&self, from: NaiveDate) -> Vec<NaiveDate> {
        if self.days.is_empty() { return self.date.into_iter().collect(); }
        (-1..9).map(|n| from + Duration::days(n)).filter(|d| self.days.contains(&d.weekday().num_days_from_monday()) && self.skip != Some(*d)).collect()
    }

    /// Its rings after `from` and up to `to`.
    fn rings(&self, from: i64, to: i64) -> Vec<Ring> {
        let (true, Some(at)) = (self.on, time_of(&self.time)) else { return vec![] };
        let mut out: Vec<Ring> = self.days_from(day_of(from)).into_iter().flat_map(|day| {
            let due = moment(day, at);
            (0..=self.before).rev().map(move |n| Ring { at: due - i64::from(n * self.gap) * 60_000, due, more: n, gap: self.gap, name: self.name.clone(), time: self.time.clone(), raw: self.raw.clone(), day })
        }).filter(|r| r.at > from && r.at <= to).collect();
        out.sort_by_key(|r| r.at);
        out
    }

    /// What the page shows beside the line: whether it still rings, and when.
    fn look(mut self, now: i64) -> Alarm {
        let all = self.rings(now, now + 9 * 86_400_000);
        (self.next, self.due) = (all.first().map(|r| r.at), all.first().map(|r| r.due));
        if self.days.is_empty() && self.next.is_none() { self.on = false; }
        // The day that is left out counts until it is over.
        if self.skip.is_some_and(|d| time_of(&self.time).is_some_and(|t| moment(d, t) < now)) { self.skip = None; }
        self
    }

    /// The first day from now on which it can still ring at its own time.
    fn once(&self, now: DateTime<Local>) -> Option<NaiveDate> {
        let at = time_of(&self.time)?;
        let today = now.date_naive();
        Some(if moment(today, at) > now.timestamp_millis() { today } else { today + Duration::days(1) })
    }

    fn switch(&mut self, on: bool, now: DateTime<Local>) {
        (self.on, self.skip) = (on, None);
        self.date = if self.days.is_empty() { self.once(now) } else { None };
    }
}

fn day_of(ms: i64) -> NaiveDate { Local.timestamp_millis_opt(ms).earliest().map_or_else(|| Local::now().date_naive(), |t| t.date_naive()) }

/// The lines under a heading, up to the next one.
fn part<'a>(text: &'a str, head: &str) -> impl Iterator<Item = (usize, &'a str)> {
    let head = head.to_string();
    let mut on = false;
    text.lines().enumerate().filter(move |(_, l)| { if l.starts_with('#') { on = l.trim_end() == head; return false; } on && !l.trim().is_empty() })
}

pub(crate) fn alarms(text: &str) -> Vec<Alarm> { part(text, ALARMS).filter_map(|(i, l)| Alarm::read(i, l)).collect() }

/// The timer as the file has it, also one that is over.
fn timer_line(text: &str) -> Option<Timer> {
    let (_, l) = part(text, TIMER).next()?;
    let s = segments(crate::notes::item(l)?);
    let secs = secs_of(s.first()?)?;
    let ends = s.iter().skip(2).find_map(|p| DateTime::parse_from_rfc3339(p.strip_prefix("ends ")?).ok()).map(|t| t.timestamp_millis());
    let left = s.iter().skip(2).find_map(|p| secs_of(p.strip_prefix("left ")?)).unwrap_or(0);
    (ends.is_some() || left > 0).then(|| Timer { name: s[1].to_string(), secs, ends, left })
}
pub(crate) fn timer(text: &str, now: i64) -> Option<Timer> { timer_line(text).filter(|t| t.ends.is_none_or(|e| e > now)) }

fn last(text: &str) -> Vec<u32> {
    let mut out: Vec<u32> = part(text, LAST).filter_map(|(_, l)| secs_of(segments(crate::notes::item(l)?).first()?)).collect();
    for n in FIRST { if out.len() < 3 && !out.contains(&n) { out.push(n); } }
    out.truncate(3);
    out
}

/// The part under this heading says these lines now. All else in the file stays as it is.
fn put(text: &str, head: &str, new: &[String]) -> String {
    let mut v: Vec<String> = text.lines().map(String::from).collect();
    let at = v.iter().position(|l| l.trim_end() == head);
    let Some(at) = at else {
        if new.is_empty() { return text.into(); }
        while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
        v.extend([String::new(), head.into(), String::new()]);
        v.extend(new.iter().cloned());
        return crate::home::join(&v);
    };
    let end = v[at + 1..].iter().position(|l| l.starts_with('#')).map_or(v.len(), |n| at + 1 + n);
    let mut mid = vec![String::new()];
    mid.extend(new.iter().cloned());
    if end < v.len() && !new.is_empty() { mid.push(String::new()); }
    v.splice(at + 1..end, mid);
    crate::home::join(&v)
}

/// Every ring after `from` and up to `to`, the earliest first.
pub(crate) fn rings(text: &str, from: i64, to: i64) -> Vec<Ring> {
    let mut out: Vec<Ring> = alarms(text).iter().flat_map(|a| a.rings(from, to)).collect();
    if let Some(t) = timer_line(text) && let Some(at) = t.ends.filter(|e| *e > from && *e <= to) {
        out.push(Ring { at, due: at, more: 0, gap: 0, name: t.name, time: long(t.secs), raw: String::new(), day: day_of(at) });
    }
    out.sort_by_key(|r| r.at);
    out
}

/// "25 minutes", "1 h 30 min", "45 seconds".
pub(crate) fn long(secs: u32) -> String {
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    let many = |n: u32, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
    match (h, m, s) { (0, 0, s) => many(s, "second"), (0, m, 0) => many(m, "minute"), (h, 0, 0) => many(h, "hour"), _ => [(h, "h"), (m, "min"), (s, "s")].iter().filter(|p| p.0 > 0).map(|p| format!("{} {}", p.0, p.1)).collect::<Vec<_>>().join(" ") }
}

// ---- Changes: text in, text out ----

fn wanted(w: Want, now: DateTime<Local>, mut a: Alarm) -> R<Alarm> {
    let t = time_of(&w.time).ok_or("Give the time as 06:15.")?;
    a.time = t.format("%H:%M").to_string();
    a.name = Some(clean(&w.name)).filter(|n| !n.is_empty()).unwrap_or("Alarm".into()).chars().take(80).collect();
    a.days = (0..7).filter(|d| w.days.contains(d)).collect();
    (a.before, a.gap) = (w.before.min(BEFORE), w.gap.clamp(1, APART));
    a.switch(true, now);
    Ok(a)
}

fn at<'a>(v: &'a [String], line: usize, raw: &str) -> R<&'a str> { check(v, line, raw)?; Ok(&v[line]) }

/// Changes one alarm in its line. One that is the same afterwards leaves the line as it was typed.
fn change(text: &str, line: usize, raw: &str, f: impl FnOnce(&mut Alarm) -> R<()>) -> R<String> {
    let v = crate::home::lines(text);
    let mut a = Alarm::read(line, at(&v, line, raw)?).ok_or("That is no alarm any more. Reload.")?;
    f(&mut a)?;
    crate::home::replace_line(text, line, raw, &a.write())
}

fn add(text: &str, w: Want, now: DateTime<Local>) -> R<String> {
    let a = wanted(w, now, Alarm::default())?;
    let mut all: Vec<String> = part(text, ALARMS).map(|(_, l)| l.to_string()).collect();
    all.push(format!("- {}", a.write()));
    Ok(put(text, ALARMS, &all))
}

/// He is up: the rest of this alarm stays away. A single one is off, one that repeats comes back on its next day.
fn up(text: &str, raw: &str, day: NaiveDate) -> R<String> {
    let Some(a) = alarms(text).into_iter().find(|a| a.raw == raw) else { return Ok(text.into()) };
    change(text, a.line, raw, |a| { if a.days.is_empty() { a.on = false } else { a.skip = Some(day) } Ok(()) })
}

/// What can be done with the timer: start (`secs`, `name`), pause, go, add (`secs`), stop.
fn turn(text: &str, act: &str, secs: u32, name: &str, now: i64) -> R<String> {
    let t = timer(text, now);
    let line = |t: &Timer| {
        let end = match t.ends { Some(e) => format!("ends {}", DateTime::<Utc>::from_timestamp_millis(e).unwrap_or_default().to_rfc3339_opts(SecondsFormat::Millis, true)), None => format!("left {}", hms(t.left)) };
        vec![format!("- {} · {} · {end}", hms(t.secs), t.name)]
    };
    let left = |t: &Timer| t.ends.map_or(t.left, |e| ((e - now).max(0) as u64).div_ceil(1000) as u32);
    let there = || t.clone().ok_or_else(|| "No timer runs.".to_string());
    Ok(match act {
        "start" => {
            if !(1..=LONGEST).contains(&secs) { return Err("A timer needs at least one second.".into()); }
            let name: String = Some(clean(name)).filter(|n| !n.is_empty()).unwrap_or("Timer".into()).chars().take(80).collect();
            let text = put(text, TIMER, &line(&Timer { name, secs, ends: Some(now + i64::from(secs) * 1000), left: 0 }));
            let mut used = last(&text);
            if !used.contains(&secs) { used.insert(0, secs); used.truncate(3); }
            put(&text, LAST, &used.iter().map(|n| format!("- {}", hms(*n))).collect::<Vec<_>>())
        }
        "pause" => { let t = there()?; put(text, TIMER, &line(&Timer { left: left(&t), ends: None, ..t })) }
        "go" => { let t = there()?; if t.ends.is_some() { return Ok(text.into()); } put(text, TIMER, &line(&Timer { ends: Some(now + i64::from(t.left) * 1000), left: 0, ..t })) }
        "add" => {
            let t = there()?;
            let more = (left(&t) + secs).min(LONGEST) - left(&t);
            put(text, TIMER, &line(&Timer { secs: (t.secs + more).min(LONGEST), ends: t.ends.map(|e| e + i64::from(more) * 1000), left: if t.ends.is_some() { 0 } else { t.left + more }, ..t }))
        }
        "stop" => put(text, TIMER, &[]),
        _ => return Err(format!("Unknown: {act}")),
    })
}

// ---- Commands ----

fn save(f: impl FnOnce(&str) -> R<String>) -> R<()> {
    let _saving = saving();
    edit(&root().join(FILE), START, f)?;
    ring::look();
    Ok(())
}

#[tauri::command(async)]
pub fn clock_get() -> R<Clock> {
    let (text, now) = (read(&root().join(FILE))?, Local::now().timestamp_millis());
    let mut all: Vec<Alarm> = alarms(&text).into_iter().map(|a| a.look(now)).collect();
    all.sort_by(|a, b| a.time.cmp(&b.time).then(a.line.cmp(&b.line)));
    Ok(Clock { alarms: all, timer: timer(&text, now), last: last(&text), rings: ring::there() })
}

/// A new alarm, or with `line` and `raw` other words for one that is there. It is on afterwards.
#[tauri::command(async)]
pub fn clock_alarm_save(line: Option<usize>, raw: String, alarm: Want) -> R<()> {
    let now = Local::now();
    save(|t| match line { None => add(t, alarm, now), Some(line) => change(t, line, &raw, |a| { *a = wanted(alarm, now, a.clone())?; Ok(()) }) })
}

#[tauri::command(async)]
pub fn clock_alarm_on(line: usize, raw: String, on: bool) -> R<()> { save(|t| change(t, line, &raw, |a| { a.switch(on, Local::now()); Ok(()) })) }

/// Leaves out the next time of one that repeats, or takes that back.
#[tauri::command(async)]
pub fn clock_alarm_skip(line: usize, raw: String, on: bool) -> R<()> {
    let now = Local::now().timestamp_millis();
    save(|t| change(t, line, &raw, |a| {
        a.skip = None;
        if on { a.skip = a.rings(now, now + 9 * 86_400_000).first().map(|r| r.day); }
        Ok(())
    }))
}

#[tauri::command(async)]
pub fn clock_alarm_remove(line: usize, raw: String) -> R<String> {
    let p = root().join(FILE);
    let key = crate::recycle::cut(&p, "deleted in Life OS clock", || save(|t| crate::home::remove_at(t, line, &raw)))?;
    ring::look();
    Ok(key)
}

#[tauri::command(async)]
pub fn clock_timer(act: String, secs: u32, name: String) -> R<()> { save(|t| turn(t, &act, secs, &name, Local::now().timestamp_millis())) }

/// Ends what rings now.
#[tauri::command(async)]
pub fn clock_quiet() { ring::press("stop"); }

/// For Jarvis: the alarm with this name or time.
pub(crate) fn list() -> R<Vec<Alarm>> { Ok(alarms(&read(&root().join(FILE))?)) }

#[cfg(test)]
mod tests {
    use super::*;

    fn at(d: u32, h: u32, m: u32) -> DateTime<Local> { Local.with_ymd_and_hms(2026, 5, d, h, m, 0).unwrap() } // 12 May 2026 is a Tuesday
    fn ms(t: DateTime<Local>) -> i64 { t.timestamp_millis() }
    fn want(time: &str, name: &str, days: &[u32], before: u32, gap: u32) -> Want { Want { time: time.into(), name: name.into(), days: days.into(), before, gap } }
    fn when(all: &[Ring]) -> Vec<String> { all.iter().map(|r| Local.timestamp_millis_opt(r.at).unwrap().format("%d %H:%M").to_string()).collect() }

    #[test]
    fn three_rings_come_before_mine_and_a_single_one_is_then_over() {
        let t = add(START, want("6:15", "Wake up", &[], 3, 5), at(12, 22, 0)).unwrap();
        assert_eq!(t, "# Clock\n\n## Alarms\n\n- [x] 06:15 · Wake up · on 2026-05-13 · 3 before, 5 min apart\n");
        let all = rings(&t, ms(at(12, 22, 0)), ms(at(20, 0, 0)));
        assert_eq!(when(&all), ["13 06:00", "13 06:05", "13 06:10", "13 06:15"]);
        assert_eq!(all.iter().map(|r| r.more).collect::<Vec<_>>(), [3, 2, 1, 0]);
        let a = |now| alarms(&t)[0].clone().look(ms(now));
        assert!(a(at(13, 6, 14)).on && !a(at(13, 6, 15)).on, "off by itself, with no write");
        assert_eq!((a(at(13, 6, 1)).next, a(at(13, 6, 1)).due), (Some(ms(at(13, 6, 5))), Some(ms(at(13, 6, 15)))));
        // On again: its next day.
        let t = change(&t, 4, &alarms(&t)[0].raw, |a| { a.switch(true, at(13, 9, 0)); Ok(()) }).unwrap();
        assert!(t.contains("on 2026-05-14"));
    }

    #[test]
    fn being_up_leaves_out_the_rest_of_this_day_alone() {
        let t = add(START, want("00:05", "Late", &[1, 2], 2, 10), at(11, 12, 0)).unwrap();
        assert!(t.contains("tue wed"));
        let all = rings(&t, ms(at(11, 12, 0)), ms(at(14, 0, 0)));
        assert_eq!(when(&all), ["11 23:45", "11 23:55", "12 00:05", "12 23:45", "12 23:55", "13 00:05"], "an early ring can be the evening before");
        let t = up(&t, &all[0].raw, all[0].day).unwrap();
        assert_eq!(when(&rings(&t, ms(at(11, 23, 46)), ms(at(14, 0, 0)))), ["12 23:45", "12 23:55", "13 00:05"]);
        let one = add(START, want("06:15", "", &[], 3, 5), at(12, 22, 0)).unwrap();
        let raw = alarms(&one)[0].raw.clone();
        let off = up(&one, &raw, at(13, 0, 0).date_naive()).unwrap();
        assert!(off.contains("- [ ] 06:15 · Alarm") && rings(&off, 0, i64::MAX).is_empty());
        assert_eq!(up(&off, &raw, at(13, 0, 0).date_naive()).unwrap(), off, "a line that changed meanwhile is left alone");
    }

    #[test]
    fn his_words_stay_words_and_hand_written_lines_stay() {
        for name in ["skip 2026-05-13", "on 2026-01-01", "mon tue", "3 before, 5 min apart", "a: b", "🦊", "every day"] {
            let t = add(START, want("07:00", name, &[0], 0, 5), at(12, 9, 0)).unwrap();
            let a = &alarms(&t)[0];
            assert_eq!((a.name.as_str(), a.days.clone(), a.skip, a.before), (name, vec![0], None, 0), "{t}");
        }
        let t = add(START, want("07:00", "a · b\nc", &[0], 0, 5), at(12, 9, 0)).unwrap();
        assert_eq!(alarms(&t)[0].name, "a - b c");
        let hand = "# Clock\n\nMine.\n\n## Alarms\n\n- [x] 07:00 · Bus · mon · blue one\n\n## Other\n\n- keep\n";
        let new = change(hand, 6, "- [x] 07:00 · Bus · mon · blue one", |a| { a.on = false; Ok(()) }).unwrap();
        assert_eq!(new, hand.replace("[x]", "[ ]"));
        let two = turn(&new, "start", 60, "", 0).unwrap();
        assert!(two.contains("Mine.") && two.contains("## Other\n\n- keep\n") && two.contains("blue one"), "{two}");
        assert!(change(hand, 6, "- [x] 08:00 · Bus", |_| Ok(())).is_err());
        assert!(add(START, want("25:00", "x", &[], 0, 5), at(12, 9, 0)).is_err());
    }

    #[test]
    fn a_timer_runs_to_one_moment_pauses_and_goes_on() {
        let now = ms(at(12, 9, 0));
        let t = turn(START, "start", 1500, "Pasta", now).unwrap();
        assert_eq!(timer(&t, now).unwrap(), Timer { name: "Pasta".into(), secs: 1500, ends: Some(now + 1_500_000), left: 0 });
        assert!(timer(&t, now + 1_500_000).is_none(), "over, with no write");
        assert_eq!(rings(&t, now, now + 1_500_000).len(), 1);
        assert_eq!(rings(&t, now + 1_500_000, now + 9_000_000).len(), 0, "never twice");
        let t = turn(&t, "pause", 0, "", now + 10_400).unwrap();
        assert_eq!(timer(&t, now + 90_000_000).unwrap().left, 1490);
        assert!(rings(&t, 0, i64::MAX).is_empty());
        let t = turn(&t, "add", 60, "", now + 11_000).unwrap();
        let t = turn(&t, "go", 0, "", now + 20_000).unwrap();
        assert_eq!(timer(&t, now + 20_000).unwrap().ends, Some(now + 20_000 + 1_550_000));
        let t = turn(&t, "stop", 0, "", now + 30_000).unwrap();
        assert!(timer(&t, now + 30_000).is_none() && turn(&t, "pause", 0, "", now).is_err());
        assert!(turn(START, "start", 0, "", now).is_err() && turn(START, "start", LONGEST + 1, "", now).is_err());
    }

    #[test]
    fn the_last_three_timers_stand_there_and_a_used_one_keeps_its_place() {
        assert_eq!(last(START), [600, 900, 1800]);
        let run = |t: &str, s| turn(t, "start", s, "", 0).unwrap();
        let t = run(START, 900);
        assert_eq!(last(&t), [600, 900, 1800]);
        let t = run(&run(&t, 90), 5400);
        assert_eq!(last(&t), [5400, 90, 600]);
        assert_eq!([long(1500), long(5400), long(45), long(60), long(3600)], ["25 minutes", "1 h 30 min", "45 seconds", "1 minute", "1 hour"]);
        assert!(t.matches("## Last timers").count() == 1 && t.matches("## Timer").count() == 1);
    }

    #[test]
    fn an_empty_or_strange_file_is_no_error() {
        for t in ["", "# Clock\n", "## Alarms\n- nothing\n- [x] 99:99 · a\n- [x]\n- [x] é\n## Timer\n- 0:00:00\n- x\n", "## Timer\n- 0:10:00 · a\n"] {
            assert!(alarms(t).is_empty() && timer(t, 0).is_none() && last(t).len() == 3, "{t}");
        }
        assert_eq!(crate::home::entries("## Alarms\n").len(), 0);
    }
}
