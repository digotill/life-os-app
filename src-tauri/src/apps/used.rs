//! How long each app was in front. The background looks every 30 seconds which app that is, and adds the time to
//! `%LOCALAPPDATA%\LifeOSDesktop\apptime.txt`: one line per day and app, `day<tab>seconds<tab>row`. No title of a window and no file name is read,
//! only apps of the list count, and nothing leaves the computer. Windows' own record is not used: it can be switched off, and then it stands
//! still without a word. A game also has what Life OS (`playtime.rs`) and Steam know of it: the largest of them holds.

use super::installed::{rows, Entry};
use super::{find, playtime, win};
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

const LOOK: Duration = Duration::from_secs(30);
/// Without a key or a move for so long, nobody is there.
const AWAY: Duration = Duration::from_secs(5 * 60);
/// But a film or a game that fills the screen needs no hand for a while.
const FILM: Duration = Duration::from_secs(3 * 3600);
/// So many looks go to the disk together.
const TOGETHER: u32 = 6;

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Used {
    /// Seconds in front, in all and since Monday.
    secs: u64,
    week: u64,
    /// The last day, as 2026-12-23.
    last: String,
}

#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Times {
    /// The first day that was counted, "" before the first minute.
    since: String,
    /// By the id of the row on the Apps page. An app that was never in front is left out.
    apps: HashMap<String, Used>,
}

fn file() -> PathBuf { super::home().join("apptime.txt") }

/// `Claude_1.2.3_x64__abc` and `Claude_abc!App` are the same Store app: its folder has another name after each update, and the list may be some hours old.
fn store_app(exe: &str, store: &str) -> bool {
    let low = exe.to_lowercase();
    let Some(folder) = low.split(r"\windowsapps\").nth(1).and_then(|r| r.split('\\').next()) else { return false };
    let family = folder.split_once('_').zip(folder.rsplit_once('_')).map(|((name, _), (_, maker))| format!("{name}_{maker}"));
    family.is_some_and(|f| store.to_lowercase().split('!').next() == Some(&f))
}

fn whose<'a>(exe: &str, rows: &'a [Entry]) -> Option<&'a Entry> {
    find::row_of(exe, rows).or_else(|| rows.iter().find(|e| !e.store.is_empty() && store_app(exe, &e.store)))
}

/// Whether somebody is at the app in front. Life OS itself fills the screen with slow scenes when nobody is.
fn there(idle: Duration, full: bool, own: bool) -> bool { idle < AWAY || (full && !own && idle < FILM) }

fn times(rows: &[Entry], days: &playtime::Days, monday: &str, played: &[playtime::Played], steam: &HashMap<String, (u64, String)>) -> Times {
    let mut apps: HashMap<String, Used> = playtime::list(days, monday).into_iter().filter(|p| rows.iter().any(|e| e.id == p.game)).map(|p| (p.game, Used { secs: p.total, week: p.week, last: p.last })).collect();
    for e in rows.iter().filter(|e| e.game) {
        let name = find::called(e);
        let own = played.iter().find(|p| p.game == name).map(|p| Used { secs: p.total, week: p.week, last: p.last.clone() });
        let shop = find::steam_id(&e.command).and_then(|n| steam.get(n)).map(|(secs, last)| Used { secs: *secs, week: 0, last: last.clone() });
        for more in own.into_iter().chain(shop) {
            let u = apps.entry(e.id.clone()).or_default();
            *u = Used { secs: u.secs.max(more.secs), week: u.week.max(more.week), last: std::cmp::max(&u.last, &more.last).clone() };
        }
    }
    Times { since: days.keys().next().map(|k| k.0.clone()).unwrap_or_default(), apps }
}

#[tauri::command(async)]
pub fn apps_used() -> Times {
    let steam = if super::pretend() { HashMap::new() } else { crate::games::steam_times() };
    times(&rows(Duration::from_secs(600)), &playtime::read(&file()).unwrap_or_default(), &playtime::monday(chrono::Local::now().date_naive()), &playtime::playtime_list().unwrap_or_default(), &steam)
}

/// Adds what was counted to the file. A file that does not read any more is put aside and the count begins anew: then `since` says so.
fn keep(more: &mut playtime::Days) {
    if more.is_empty() { return; }
    let file = file();
    let mut days = playtime::read(&file).unwrap_or_else(|| { let _ = std::fs::rename(&file, file.with_extension("broken.txt")); playtime::Days::new() });
    for (k, secs) in more.iter() { *days.entry(k.clone()).or_default() += secs; }
    if playtime::save(&file, &days).is_ok() { more.clear(); }
}

/// Each look stands for the whole time since the last one. Counting only between two looks at the same app would lose half a minute of every
/// visit; so one visit may be some seconds too long or too short, and over many they even out. Sleep has no looks, so it adds nothing.
fn seen(new: &mut playtime::Days, day: String, app: String) { *new.entry((day, app)).or_default() += LOOK.as_secs(); }

pub fn start() {
    std::thread::spawn(|| {
        let mut before = false;
        let (mut new, mut looks) = (playtime::Days::new(), 0);
        loop {
            std::thread::sleep(LOOK);
            looks += 1;
            let exe = if crate::settings::page_on("/pc/apps") { crate::pc::files::front_app() } else { String::new() };
            let own = std::env::current_exe().is_ok_and(|e| e.to_string_lossy().eq_ignore_ascii_case(&exe));
            let app = Some(exe).filter(|e| !e.is_empty() && there(win::idle(), crate::dictation::paste::fullscreen(), own)).and_then(|e| Some(whose(&e, &rows(Duration::from_secs(6 * 3600)))?.id.clone()));
            let left = before && app.is_none();
            before = app.is_some();
            if let Some(app) = app { seen(&mut new, chrono::Local::now().date_naive().to_string(), app); }
            if looks >= TOGETHER || left { keep(&mut new); looks = 0; }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, dir: &str, store: &str) -> Entry { Entry { id: id.into(), name: id.into(), dir: dir.into(), store: store.into(), ..Default::default() } }

    #[test]
    fn each_app_gets_its_time_and_a_game_the_largest_that_is_known() {
        let game = |id: &str, name: &str, command: &str| Entry { game: true, command: command.into(), ..app(id, &format!(r"C:\Games\Library\steamapps\common\{name}"), "") };
        let rows = [app("m64:Web", r"C:\Program Files\Webby", ""), app("m64:Quiet", r"C:\Program Files\Quiet", ""), game("steam:70", "Tiles", "\"C:\\S\\steam.exe\" steam://uninstall/70"), game("m64:Kart", "Kart", "")];
        let days = playtime::parse("2026-12-20\t100\tm64:Web\n2026-12-22\t20\tm64:Web\n2026-12-22\t60\tm64:Kart\n2026-12-22\t9\tm64:Gone\n").unwrap();
        let steam = HashMap::from([("70".to_string(), (36_000, "2026-11-02".to_string()))]);
        let got = times(&rows, &days, "2026-12-21", &playtime::sample("2026-12-23\t600\tKart\n", "2026-12-21"), &steam);
        let used = |secs, week, last: &str| Used { secs, week, last: last.into() };
        assert_eq!((got.since.as_str(), got.apps.len()), ("2026-12-20", 3));
        assert_eq!((&got.apps["m64:Web"], &got.apps["steam:70"], &got.apps["m64:Kart"]), (&used(120, 20, "2026-12-22"), &used(36_000, 0, "2026-11-02"), &used(600, 600, "2026-12-23")));
        assert_eq!(times(&rows[..2], &playtime::Days::new(), "2026-12-21", &[], &steam), Times::default(), "nothing counted yet");
    }

    #[test]
    fn a_store_app_is_known_after_its_update() {
        let rows = [app("s:Chat", r"C:\Program Files\WindowsApps\Maker.Chat_1.0.0.0_x64__abc123", "Maker.Chat_abc123!App"), app("s:Other", r"C:\Program Files\WindowsApps\Maker.Other_1.0.0.0_x64__abc123", "Maker.Other_abc123!App")];
        let id = |exe: &str| whose(exe, &rows).map(|e| e.id.as_str());
        assert_eq!(id(r"C:\Program Files\WindowsApps\Maker.Chat_1.0.0.0_x64__abc123\app\chat.exe"), Some("s:Chat"));
        assert_eq!(id(r"C:\Program Files\WindowsApps\Maker.Chat_2.1.0.0_x64__abc123\app\chat.exe"), Some("s:Chat"));
        assert_eq!((id(r"C:\Program Files\WindowsApps\Maker.New_2.1.0.0_x64__abc123\new.exe"), id(r"C:\Windows\explorer.exe")), (None, None));
    }

    #[test]
    fn nobody_there_is_not_counted_but_a_film_is() {
        let min = |n: u64| Duration::from_secs(n * 60);
        assert!(there(min(1), false, false) && there(min(1), false, true) && there(min(90), true, false));
        assert!(!there(min(6), false, false) && !there(min(6), true, true) && !there(min(200), true, false));
    }

    #[test]
    fn short_visits_lose_no_time_together() {
        // Two apps in turn, 40 seconds each, for two hours.
        let mut days = playtime::Days::new();
        for at in (30..=7200).step_by(30) { seen(&mut days, "2026-12-27".into(), if at / 40 % 2 == 0 { "a" } else { "b" }.into()); }
        assert_eq!(days.values().sum::<u64>(), 7200);
        assert!(days.values().all(|s| s.abs_diff(3600) <= 120), "{days:?}");
    }
}
