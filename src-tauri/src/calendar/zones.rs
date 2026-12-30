//! Clock times in the zone of an event. The table is `zones.txt` (scripts/dev/zones.py makes it), as Windows has its own
//! names and rules for zones and an event keeps the name of its own: "Europe/London".

use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime};
use std::collections::HashMap;
use std::sync::LazyLock;

/// The day summer time starts or ends: the last or the nth weekday of a month, with the time of day in seconds.
#[derive(Clone, Copy)]
struct Turn { month: u32, week: u32, day: u32, time: i64 }

/// `steps` are the changes before the rule holds: from this moment on, this offset. `summer` is the offset and both turns.
struct Zone { steps: Vec<(i64, i64)>, offset: i64, summer: Option<(i64, Turn, Turn)> }

/// The zones, the place of each name among them, and Windows's names.
struct Table { zones: Vec<Zone>, names: HashMap<&'static str, usize>, windows: HashMap<&'static str, &'static str> }

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    let (mut zones, mut names, mut windows) = (vec![], HashMap::new(), HashMap::new());
    for l in include_str!("zones.txt").lines().filter(|l| !l.starts_with('#')) {
        if let Some((k, v)) = l.split_once('=') { windows.insert(k, v); continue; }
        let p: Vec<&str> = l.split('|').collect();
        let n: Vec<i64> = p[0].split(',').filter_map(|x| x.parse().ok()).collect();
        let turn = |i: usize| Turn { month: n[i] as u32, week: n[i + 1] as u32, day: n[i + 2] as u32, time: n[i + 3] };
        for name in p[2].split(' ') { names.insert(name, zones.len()); }
        zones.push(Zone {
            steps: p[1].split(' ').filter_map(|s| { let (a, b) = s.split_once(':')?; Some((a.parse().ok()?, b.parse().ok()?)) }).collect(),
            offset: n[0],
            summer: (n.len() == 10).then(|| (n[1], turn(2), turn(6))),
        });
    }
    Table { zones, names, windows }
});

impl Turn {
    /// When this turn is in a year, as seconds since 1970, with the clock at `offset` until then.
    fn at(&self, year: i32, offset: i64) -> i64 {
        let first = NaiveDate::from_ymd_opt(year, self.month, 1).unwrap_or_default();
        let mut d = first + Duration::days(((7 + self.day - first.weekday().num_days_from_sunday()) % 7 + (self.week - 1) * 7).into());
        if d.month() != self.month { d -= Duration::days(7); }
        d.and_time(chrono::NaiveTime::MIN).and_utc().timestamp() + self.time - offset
    }
}

impl Zone {
    fn offset(&self, at: i64) -> i64 {
        let step = self.steps.iter().rfind(|(from, _)| *from <= at).or(self.steps.first()).copied();
        // The rule speaks from the first time it turns the clock after the last step.
        let turned = self.summer.filter(|_| step.is_none_or(|s| Some(&s) == self.steps.last())).and_then(|(summer, on, off)| {
            let year = DateTime::from_timestamp(at, 0).map_or(2000, |t| t.year());
            (year - 1..=year + 1).flat_map(|y| [(on.at(y, self.offset), summer), (off.at(y, summer), self.offset)]).filter(|(from, _)| *from <= at).max()
        });
        [step, turned].into_iter().flatten().max_by_key(|(from, _)| *from).map_or(self.offset, |(_, o)| o)
    }
}

fn zone(name: &str) -> Option<&'static Zone> { TABLE.names.get(name).map(|i| &TABLE.zones[*i]) }

/// "+01:00" is a zone too, for a computer whose own zone has no name here.
fn fixed(name: &str) -> Option<i64> {
    let (sign, rest) = match name.split_at_checked(1)? { ("+", r) => (1, r), ("-", r) => (-1, r), _ => return None };
    let (h, m) = rest.split_once(':')?;
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    ((0..=18).contains(&h) && (0..60).contains(&m)).then_some(sign * (h * 3600 + m * 60))
}

pub fn known(name: &str) -> bool { zone(name).is_some() || fixed(name).is_some() }

/// Seconds from UTC to the clock on the wall in a zone. An unknown zone is this computer's.
pub fn offset(name: &str, at: i64) -> i64 {
    match (zone(name), fixed(name)) {
        (Some(z), _) => z.offset(at),
        (_, Some(o)) => o,
        _ => DateTime::from_timestamp(at, 0).map_or(0, |t| i64::from(t.with_timezone(&chrono::Local).offset().local_minus_utc())),
    }
}

pub fn wall(name: &str, at: i64) -> NaiveDateTime { DateTime::from_timestamp(at + offset(name, at), 0).unwrap_or_default().naive_utc() }

/// The moment of a clock time. An hour that comes twice is the first one, one that summer time skips is moved on by that hour.
pub fn moment(name: &str, wall: NaiveDateTime) -> i64 {
    let t = wall.and_utc().timestamp();
    let (before, after) = (offset(name, t - 86_400), offset(name, t + 86_400));
    [before, after].into_iter().map(|o| t - o).filter(|&at| at + offset(name, at) == t).min().unwrap_or(t - before)
}

/// "+01:00".
fn plus(offset: i64) -> String { let a = offset.abs(); format!("{}{:02}:{:02}", if offset < 0 { '-' } else { '+' }, a / 3600, a / 60 % 60) }

/// A start and an end as clock times, and the zone they are said in. That is `name`, but not when one of them is in the second
/// round of the hour that comes twice: no clock time says that one, so both are said by the offset of the start, as "+01:00".
pub fn walls(name: &str, start: i64, end: i64) -> (NaiveDateTime, NaiveDateTime, String) {
    let said = |t: i64| moment(name, wall(name, t)) == t;
    let zone = if known(name) && said(start) && said(end) { name.into() } else { plus(offset(name, start)) };
    (wall(&zone, start), wall(&zone, end), zone)
}

/// A moment as the pages get it: "2026-10-05T11:00:00+01:00".
pub fn rfc(name: &str, at: i64) -> String { format!("{}{}", wall(name, at).format("%Y-%m-%dT%H:%M:%S"), plus(offset(name, at))) }

/// The zone of this computer. The window knows its name and sends it with a new event; this is for one that Jarvis or a
/// spoken sentence adds.
pub fn here() -> String {
    use windows::core::w;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    let mut b = [0u16; 128];
    let mut len = size_of_val(&b) as u32;
    let ok = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, w!(r"SYSTEM\CurrentControlSet\Control\TimeZoneInformation"), w!("TimeZoneKeyName"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr().cast()), Some(&mut len)) };
    let name = String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]);
    let now = chrono::Local::now();
    let mine = i64::from(now.offset().local_minus_utc());
    // The name counts only when it says the same time as the clock.
    TABLE.windows.get(name.as_str()).filter(|z| ok.is_ok() && offset(z, now.timestamp()) == mine).map_or_else(|| plus(mine), |z| z.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines come from another program that reads the same public data (zoneinfo of Python).
    #[test]
    fn offsets_are_those_of_the_public_data() {
        let mut n = 0;
        for l in include_str!("made-up/zones.txt").lines() {
            let p: Vec<&str> = l.split(' ').collect();
            let at: i64 = p[1].parse().unwrap();
            assert_eq!(offset(p[0], at), p[2].parse::<i64>().unwrap(), "{l}");
            n += 1;
        }
        assert!(n > 1000);
    }

    #[test]
    fn a_clock_time_is_one_moment() {
        let t = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap();
        let at = |z: &str, s: &str| rfc("UTC", moment(z, t(s)));
        assert_eq!(at("Europe/London", "2026-07-01 11:00"), "2026-07-01T10:00:00+00:00");
        assert_eq!(at("America/Sao_Paulo", "2026-07-01 11:00"), "2026-07-01T14:00:00+00:00");
        assert_eq!(at("Europe/London", "2026-10-25 01:30"), "2026-10-25T00:30:00+00:00", "it comes twice: the first");
        assert_eq!(at("Europe/London", "2026-03-29 01:30"), "2026-03-29T01:30:00+00:00", "it does not come: an hour on");
        assert_eq!(at("+05:30", "2026-10-05 11:00"), "2026-10-05T05:30:00+00:00");
        assert_eq!(rfc("America/Sao_Paulo", moment("America/Sao_Paulo", t("2018-12-01 09:00"))), "2018-12-01T09:00:00-02:00", "Brazil had summer time then");
    }

    #[test]
    fn a_time_in_the_hour_that_comes_twice_keeps_its_length() {
        let at = |s: &str| DateTime::parse_from_rfc3339(s).unwrap().timestamp();
        let say = |z: &str, a: &str, b: &str| { let (a, b) = (at(a), at(b)); let (x, y, zone) = walls(z, a, b); assert_eq!((moment(&zone, x), moment(&zone, y)), (a, b), "{zone}"); format!("{} {} {zone}", x.format("%d %H:%M"), y.format("%d %H:%M")) };
        assert_eq!(say("Europe/London", "2026-10-25T00:30:00+01:00", "2026-10-25T01:30:00Z"), "25 00:30 25 02:30 +01:00");
        assert_eq!(say("Europe/London", "2026-10-25T01:45:00+01:00", "2026-10-25T01:15:00Z"), "25 01:45 25 02:15 +01:00", "the clock on the wall goes back meanwhile");
        assert_eq!(say("Europe/London", "2026-10-25T01:30:00Z", "2026-10-25T03:00:00Z"), "25 01:30 25 03:00 +00:00");
        assert_eq!(say("Europe/London", "2026-10-24T22:00:00+01:00", "2026-10-25T08:00:00Z"), "24 22:00 25 08:00 Europe/London", "a night over the change needs no help");
        assert_eq!(say("Europe/London", "2026-03-29T00:30:00Z", "2026-03-29T02:30:00+01:00"), "29 00:30 29 02:30 Europe/London");
        assert_eq!(say("America/Sao_Paulo", "2018-02-17T23:30:00-02:00", "2018-02-17T23:30:00-03:00"), "17 23:30 18 00:30 -02:00", "Rio had one too, until 2019");
        assert_eq!(say("Asia/Kolkata", "2026-10-25T00:30:00+05:30", "2026-10-25T01:30:00+05:30"), "25 00:30 25 01:30 Asia/Kolkata");
    }

    #[test]
    fn every_name_of_windows_and_this_computer_is_known() {
        for z in TABLE.windows.values() { assert!(known(z), "{z}"); }
        assert!(TABLE.windows.len() > 100 && known(&here()), "{}", here());
        assert!(!known("Mars/Base") && !known(""));
    }
}
