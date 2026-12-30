//! Time per game. With the switch on, the background looks every 30 seconds which game is in front, and adds the time to
//! `%LOCALAPPDATA%\LifeOSDesktop\playtime.txt`: one line per day and game, `day<tab>seconds<tab>game`. Off, it looks at nothing.
//! Which program is a game comes from the one finder (`find.rs`). A new game is remembered, so it is on Apps and Games too.

use super::{find, installed, mine, read as computer};
use crate::pc::files::front_exe;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

/// (day, game) and its seconds.
pub(super) type Days = BTreeMap<(String, String), u64>;

#[derive(Serialize, Debug, PartialEq)]
pub struct Played {
    pub game: String,
    /// Seconds since Monday, and in all.
    pub week: u64,
    pub total: u64,
    /// The last day it was played.
    pub last: String,
    /// The seconds of each day of this week, Monday first.
    days: [u64; 7],
}

fn file() -> std::path::PathBuf { super::home().join("playtime.txt") }

/// None when one line does not read, or there is none: a crash or a wrong edit did that, and the rest must not get lost.
pub(super) fn parse(text: &str) -> Option<Days> {
    let mut days = Days::new();
    for l in text.lines().filter(|l| !l.trim().is_empty()) {
        let mut p = l.splitn(3, '\t');
        let (day, secs, game) = (p.next()?, p.next()?.parse::<u64>().ok()?, p.next()?.trim());
        day.parse::<chrono::NaiveDate>().ok()?;
        if game.is_empty() { return None; }
        *days.entry((day.into(), game.into())).or_default() += secs;
    }
    (!days.is_empty()).then_some(days)
}

fn write(days: &Days) -> String { days.iter().map(|((day, game), secs)| format!("{day}\t{secs}\t{game}\n")).collect() }

/// The file, or None when it is there and cannot be read: then nothing is written over it.
pub(super) fn read(file: &Path) -> Option<Days> {
    match std::fs::read_to_string(file) {
        Ok(t) if t.trim().is_empty() => Some(Days::new()), // nothing in it to lose
        Ok(t) => parse(&t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(Days::new()),
        Err(_) => None,
    }
}

/// A temp file, on the disk before it takes the old one's place: a crash of Windows leaves the old or the new one, whole.
pub(super) fn save(file: &Path, days: &Days) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = file.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(write(days).as_bytes())?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(tmp, file)
}

/// Each game, the most played this week first, then the most played in all.
pub(super) fn list(days: &Days, monday: &str) -> Vec<Played> {
    let date = |d: &str| d.parse::<chrono::NaiveDate>().ok();
    let first = date(monday);
    let mut games: BTreeMap<&str, Played> = BTreeMap::new();
    for ((day, game), secs) in days {
        let g = games.entry(game).or_insert_with(|| Played { game: game.clone(), week: 0, total: 0, last: String::new(), days: [0; 7] });
        g.total += secs;
        if day.as_str() >= monday {
            g.week += secs;
            let n = date(day).zip(first).and_then(|(d, m)| usize::try_from((d - m).num_days()).ok());
            if let Some(d) = n.and_then(|n| g.days.get_mut(n)) { *d += secs; }
        }
        g.last = g.last.clone().max(day.clone());
    }
    let mut all: Vec<_> = games.into_values().collect();
    all.sort_by_key(|g| std::cmp::Reverse((g.week, g.total)));
    all
}

pub(super) fn monday(today: chrono::NaiveDate) -> String {
    use chrono::Datelike;
    (today - chrono::Days::new(today.weekday().num_days_from_monday() as u64)).to_string()
}

/// The time to add: the same game was in front at the last look. A longer gap is sleep, not play.
fn step(before: &Option<(String, Instant)>, game: &str, now: Instant) -> u64 {
    before.as_ref().filter(|(g, _)| g == game).map_or(0, |(_, at)| now.duration_since(*at).min(Duration::from_secs(90)).as_secs())
}

#[tauri::command(async)]
pub fn playtime_list() -> Result<Vec<Played>, String> {
    Ok(list(&read(&file()).ok_or("One line of the playtime file is damaged, so no time is counted. Mend that line, or take it out: %LOCALAPPDATA%\\LifeOSDesktop\\playtime.txt")?, &monday(chrono::Local::now().date_naive())))
}

/// The game in front. The list of the finder can be some hours old: a new game shows itself by its folder or its engine.
fn front() -> Option<String> {
    let exe = front_exe();
    if exe.is_empty() { return None; }
    let full = crate::dictation::paste::fullscreen();
    let (game, new) = find::playing(&exe, &installed::rows(Duration::from_secs(6 * 3600)), &mine::read(), &computer::game_bar(), full)?;
    if new { mine::remember(&exe, &game); }
    Some(game)
}

pub fn start() {
    std::thread::spawn(|| {
        let mut before: Option<(String, Instant)> = None;
        loop {
            std::thread::sleep(Duration::from_secs(30));
            if !super::on("playtime") || !crate::settings::page_on("/games") { before = None; continue; }
            let now = Instant::now();
            let Some(game) = front() else { before = None; continue };
            let secs = step(&before, &game, now);
            before = Some((game.clone(), now));
            if secs == 0 { continue; }
            let Some(mut days) = read(&file()) else { continue };
            *days.entry((chrono::Local::now().date_naive().to_string(), game)).or_default() += secs;
            let _ = save(&file(), &days);
        }
    });
}

/// The times of a made-up file.
#[cfg(test)]
pub(super) fn sample(text: &str, monday: &str) -> Vec<Played> { list(&parse(text).unwrap(), monday) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_counts_for_this_week_and_in_all() {
        let days = parse("2026-12-20\t3600\tKart Night\n2026-12-21\t60\tKart Night\n2026-12-22\t30\tKart Night\n2026-12-22\t600\tTiles\n").unwrap();
        let monday = monday("2026-12-22".parse().unwrap());
        assert_eq!(monday, "2026-12-21");
        let got = list(&days, &monday);
        assert_eq!(got.iter().map(|g| (g.game.as_str(), g.week, g.total, g.last.as_str())).collect::<Vec<_>>(), [("Tiles", 600, 600, "2026-12-22"), ("Kart Night", 90, 3690, "2026-12-22")]);
        assert_eq!(got.iter().map(|g| g.days).collect::<Vec<_>>(), [[0, 600, 0, 0, 0, 0, 0], [60, 30, 0, 0, 0, 0, 0]]);
        assert_eq!(parse(&write(&days)), Some(days));
        assert_eq!(super::monday("2026-12-27".parse().unwrap()), "2026-12-21"); // a Sunday
    }

    #[test]
    fn a_broken_file_is_never_written_over() {
        for bad in ["", "\n", "\0\0\0\0", "2026-12-22\t60\tTiles\nbroken\n", "2026-12-22\tx\tTiles\n", "2026-13-22\t60\tTiles\n", "2026-12-22\t60\t \n"] { assert_eq!(parse(bad), None, "{bad:?}"); }
    }

    #[test]
    fn only_the_same_game_counts_and_sleep_does_not() {
        let t = Instant::now();
        let at = |s: u64| t + Duration::from_secs(s);
        let before = Some(("Tiles".to_string(), t));
        assert_eq!(step(&before, "Tiles", at(30)), 30);
        assert_eq!(step(&before, "Kart Night", at(30)), 0);
        assert_eq!(step(&None, "Tiles", at(30)), 0);
        assert_eq!(step(&before, "Tiles", at(8 * 3600)), 90);
    }
}
