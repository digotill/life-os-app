//! The Overview's one read: a small summary of every area, built with the parsers the pages use.
//! Read-only. A file that cannot be read counts as empty here; its own page shows the error.
//!
//! And the low days: `today\YYYY-MM-DD.md` with `## Low day` and three small things as a checklist. A low day that is
//! taken back reads `## Low day (off)`, so its ticks stay. It takes nothing off a habit (strengths in plan-logic.ts).

use crate::notes::{item, read, root, todo_line, Todo};
use crate::{home, life, media, mind, money, plan, projects};
use chrono::{Datelike, Duration, NaiveDate};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Deadline { pub name: String, pub date: String, pub href: String }

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Birth { pub name: String, pub born: String }

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Trip { pub name: String, pub from: String, pub to: String }

#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Summary {
    pub habits: usize, pub habits_today: usize, pub week_done: usize, pub week_of: usize,
    /// Habits not ticked today, for the evening card.
    pub habits_left: Vec<String>,
    pub due: usize, pub due_done: usize,
    pub focus_week: u32,
    pub deadline: Option<Deadline>,
    /// Some only when the spending plan has categories.
    pub money_left: Option<f64>,
    pub money_set: bool,
    pub jobs: usize, pub cleaning_due: usize,
    pub births: Vec<Birth>,
    pub trip: Option<Trip>,
    pub journal: usize,
    /// An entry is written for today.
    pub journal_today: bool,
    /// Sundays only: the reset steps not yet ticked.
    pub reset_left: Option<usize>,
    pub watching: Vec<String>, pub playing: Vec<String>,
    /// The last days of papers that come near.
    pub dates: Vec<crate::near::Near>,
}

fn text(p: &Path) -> String { read(p).unwrap_or_default() }
fn ymd(d: NaiveDate) -> String { d.format("%Y-%m-%d").to_string() }

/// `on` says which pages are switched on: of the others nothing long is read.
pub fn summary_in(dir: &Path, today: NaiveDate, on: impl Fn(&str) -> bool) -> Summary {
    let t = ymd(today);
    let mon = today.checked_sub_signed(Duration::days(today.weekday().num_days_from_monday() as i64)).unwrap_or(today);
    let mut s = Summary::default();

    // Habits: today's ticks and the week so far: the days that are over, and of today and a low day only what is ticked, as they
    // are not missed. A habit counts from its first tick, as `strengths` in plan-logic.ts does: a new one misses no day before it.
    let habits = plan::parse_habits(&text(&dir.join("habits.md")));
    let ticks = plan::ticks_in(dir, "1970-01-01", &t).unwrap_or_default();
    let low = lows_in(dir, &ymd(mon), &t).unwrap_or_default();
    let ticked = |d: &str, h: &str| ticks.get(d).is_some_and(|v| v.iter().any(|n| n.eq_ignore_ascii_case(h)));
    let first: Vec<Option<&String>> = habits.iter().map(|h| ticks.iter().find(|(_, v)| v.iter().any(|n| n.eq_ignore_ascii_case(h))).map(|(d, _)| d)).collect();
    s.habits = habits.len();
    s.habits_today = habits.iter().filter(|h| ticked(&t, h)).count();
    if !low.contains_key(&t) { s.habits_left = habits.iter().filter(|h| !ticked(&t, h)).cloned().collect(); } // on a low day they wait
    for (h, first) in habits.iter().zip(&first) {
        let days = || mon.iter_days().take_while(|d| *d <= today);
        let done = days().filter(|d| ticked(&ymd(*d), h)).count();
        let missed = days().map(|d| (d < today, ymd(d))).filter(|(over, d)| *over && !low.contains_key(d) && first.is_some_and(|f| f <= d) && !ticked(d, h)).count();
        s.week_done += done;
        s.week_of += done + missed.saturating_sub(2); // two spare days a week, as `spares` in plan-logic.ts has them
    }

    // Due today: the same items as allTasks in plan.ts.
    let projects = projects::read_in(dir, "projects", false).unwrap_or_default();
    let work = projects::read_in(dir, "work", false).unwrap_or_default(); // old Work files that no change has moved yet
    let groups = || projects.iter().chain(&work);
    let todos = plan::parse_items(&text(&dir.join("todo.md")), true);
    let items = todos.iter()
        .chain(groups().flat_map(|e| &e.items))
        .filter(|i| i.date.as_deref() == Some(t.as_str()));
    for i in items { s.due += 1; s.due_done += i.done as usize; }

    s.focus_week = plan::parse_focus(&text(&dir.join("focus.md"))).iter()
        .filter(|f| f.date >= ymd(mon) && f.date <= t).map(|f| f.minutes).sum();

    // Next deadline from today on: an unfinished project's Due, an open "Exam:" or "Due:" task.
    let mut dl: Vec<Deadline> = vec![];
    for p in groups() {
        // Every task ticked is done too, as on the Plan page.
        let done = p.fields.get("status").is_some_and(|v| v.trim().eq_ignore_ascii_case("done")) || (!p.items.is_empty() && p.items.iter().all(|i| i.done));
        if let Some(d) = p.fields.get("due").and_then(|d| NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d").ok().filter(crate::notes::real)) && !done {
            dl.push(Deadline { name: p.title.clone(), date: ymd(d), href: "/plan/projects".into() });
        }
    }
    for i in groups().flat_map(|e| &e.items).filter(|i| !i.done) {
        let (Some(n), Some(d)) = (projects::deadline(&i.text), &i.date) else { continue };
        dl.push(Deadline { name: n.into(), date: d.clone(), href: "/plan/projects".into() });
    }
    s.deadline = dl.into_iter().filter(|d| d.date >= t).min_by(|a, b| a.date.cmp(&b.date));

    let m = dir.join("money");
    let p = money::parse_plan(&text(&m.join("money.md")));
    s.money_set = !(p.plan.is_empty() && p.income.is_empty() && p.bills.is_empty());
    if on("/money") { s.money_left = money::left_in(&m, &t[..7]); }

    let jobs = home::parse_jobs(&text(&dir.join("cleaning.md")));
    s.jobs = jobs.len();
    s.cleaning_due = jobs.iter().filter(|j| j.last.as_deref().and_then(|l| NaiveDate::parse_from_str(l, "%Y-%m-%d").ok().filter(crate::notes::real))
        // A date typed wrong by hand can lie past the last day there is.
        .is_none_or(|l| l.checked_add_signed(Duration::days(j.days as i64)).is_some_and(|d| d <= today))).count();

    s.births = life::parse_people(&text(&dir.join("people.md"))).into_iter()
        .filter(|p| !p.born.is_empty()).map(|p| Birth { name: p.name, born: p.born }).collect();
    // The first dated trip that has not ended; the list comes sorted by start.
    if on("/travel") { s.trip = life::read_trips_in(dir).unwrap_or_default().into_iter()
        .find(|x| !x.from.is_empty() && !(!x.to.is_empty() && x.to < t))
        .map(|x| Trip { name: x.name, from: x.from, to: x.to }); }

    if on("/journal") { (s.journal, s.journal_today) = mind::written_in(&dir.join("journal"), today); }
    if on("/journal/reset") && today.weekday() == chrono::Weekday::Sun {
        s.reset_left = mind::read_reset_in(dir, &t).ok().map(|r| r.checklist.iter().filter(|x| !x.done).count());
    }

    let now = |file: &str, sec: &str| media::parse(file, &text(&dir.join("media").join(format!("{file}.md")))).unwrap_or_default()
        .into_iter().filter(|e| e.section == sec).map(|e| e.title).collect::<Vec<_>>();
    s.watching = now("watch", "Watching");
    s.playing = now("games", "Playing");
    s.dates = crate::near::all_in(dir).unwrap_or_default();
    s
}

#[tauri::command(async)]
pub fn overview_summary(date: String) -> Result<Summary, String> {
    let d = NaiveDate::parse_from_str(&date, "%Y-%m-%d").ok().filter(crate::notes::real).ok_or_else(|| format!("Bad date: {date}"))?;
    Ok(summary_in(&root(), d, crate::settings::page_on))
}

// ---- Low days ----

const SMALL: [&str; 3] = ["Drink some water", "One small thing", "Bed before 23:00"];

/// Some(true) for `## Low day`, Some(false) for one that was taken back.
fn low_heading(l: &str) -> Option<bool> {
    match l.strip_prefix("## ")?.trim().to_lowercase().as_str() { "low day" => Some(true), "low day (off)" => Some(false), _ => None }
}

/// The small things of a low day; None when the day is an ordinary one.
fn low_day(text: &str) -> Option<Vec<Todo>> {
    let mut l = text.lines().skip_while(|l| low_heading(l) != Some(true));
    l.next()?;
    Some(l.take_while(|l| !l.starts_with("## ")).filter_map(item).filter_map(todo_line).filter(|t| !t.text.is_empty()).collect())
}

fn low_set(text: &str, title: &str, on: bool) -> String {
    let head = if on { "## Low day" } else { "## Low day (off)" };
    if text.lines().any(|l| low_heading(l).is_some()) {
        return text.lines().map(|l| format!("{}\n", if low_heading(l).is_some() { head } else { l })).collect();
    }
    if !on { return text.into(); }
    let top = if text.trim().is_empty() { format!("# {title}") } else { text.trim_end().into() };
    format!("{top}\n\n{head}\n\n{}", SMALL.map(|s| format!("- [ ] {s}\n")).concat())
}

fn low_tick(text: &str, name: &str, done: bool) -> String {
    let mut on = false;
    text.lines().map(|l| {
        if l.starts_with("## ") { on = low_heading(l) == Some(true); }
        let hit = on && item(l).and_then(todo_line).is_some_and(|t| t.text == name);
        if hit { format!("- [{}] {name}\n", if done { "x" } else { " " }) } else { format!("{l}\n") }
    }).collect()
}

fn lows_in(dir: &Path, from: &str, to: &str) -> Result<BTreeMap<String, Vec<Todo>>, String> {
    static SEEN: crate::notes::Kept<Option<Vec<Todo>>> = crate::notes::Kept::new();
    let Ok(rd) = std::fs::read_dir(dir.join("today")) else { return Ok(BTreeMap::new()) };
    Ok(rd.flatten().filter_map(|e| {
        let name = e.file_name().to_string_lossy().to_string();
        let day = name.strip_suffix(".md").filter(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok_and(|x| ymd(x) == **d) && *d >= from && *d <= to)?;
        Some((day.to_string(), SEEN.of(&e, low_day).ok()??)) // one day that cannot be read does not hide the others
    }).collect())
}

/// Every low day from `from` to `to` with its small things.
#[tauri::command(async)]
pub fn low_days(from: String, to: String) -> Result<BTreeMap<String, Vec<Todo>>, String> { lows_in(&root(), &from, &to) }

fn change(date: &str, f: impl FnOnce(&str, &str) -> String) -> Result<(), String> {
    let _saving = crate::notes::saving();
    let (p, d) = crate::notes::day_path(date)?;
    crate::notes::write_atomic(&p, &f(&read(&p)?, &d.format("%A %-d %B %Y").to_string()))
}

/// Makes a day a low day, or an ordinary one again.
#[tauri::command(async)]
pub fn low_day_set(date: String, on: bool) -> Result<(), String> { change(&date, |text, title| low_set(text, title, on)) }

/// Ticks one of the small things.
#[tauri::command(async)]
pub fn low_day_tick(date: String, text: String, done: bool) -> Result<(), String> { change(&date, |was, _| low_tick(was, &text, done)) }

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-overview-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn put(dir: &Path, file: &str, body: &str) {
        let p = dir.join(file);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, body).unwrap();
    }
    fn day(s: &str) -> NaiveDate { NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap() }

    #[test]
    fn empty_folder_is_all_zero() {
        let d = tmp("empty");
        assert_eq!(summary_in(&d, day("2026-12-19"), |_| true), Summary::default());
    }

    #[test]
    fn a_date_past_the_last_year_does_not_stop_the_app() {
        let d = tmp("wild");
        put(&d, "cleaning.md", "## Kitchen\n\n- Oven \u{b7} every 4 weeks \u{b7} last +262142-12-31\n");
        assert_eq!(summary_in(&d, day("2026-12-19"), |_| true).cleaning_due, 1, "a day that cannot be is none, so the job is due, as on its page");
        summary_in(&d, NaiveDate::MIN, |_| true);
        summary_in(&d, NaiveDate::MAX, |_| true);
    }

    #[test]
    fn sums_every_area() {
        let d = tmp("all");
        // 2026-12-19 is a Saturday; the week starts Monday 14 December.
        put(&d, "habits.md", "# Habits\n\n- Stretch\n- Read\n");
        put(&d, "today/2026-12-19.md", "# Sat\n\n## Habits\n\n- [x] stretch\n");
        put(&d, "today/2026-12-14.md", "## Habits\n\n- [x] Stretch\n- [x] Read\n");
        put(&d, "today/2026-12-13.md", "## Habits\n\n- [x] Stretch\n");
        put(&d, "todo.md", "- [ ] Call bank (2026-12-19)\n- [x] Post card (2026-12-19)\n- [ ] Later (2026-12-20)\n- Someday\n");
        put(&d, "projects/Run.md", "# Run a 10k\n\nDue: 2027-03-01\n\n## Steps\n\n- [ ] Buy shoes (2026-12-19)\n");
        put(&d, "projects/Hall.md", "# Paint the hall\n\nStatus: Doing\nDue: 2027-01-02\n\n## Steps\n");
        put(&d, "projects/Old.md", "# Old thing\n\nStatus: Done\nDue: 2026-12-20\n");
        put(&d, "projects/Uni.md", "# Uni\n\n## Steps\n\n- [ ] Exam: Oral (2026-12-23)\n");
        put(&d, "work/Course.md", "# Course\n\n## Items\n\n- [ ] Exam: Final (2026-12-22)\n- [x] Due: Essay (2026-12-21)\n- [ ] Due: Late (2026-12-01)\n");
        put(&d, "focus.md", "- 2026-12-13 09:00 50m last week\n- 2026-12-15 09:00 25m a\n- 2026-12-19 10:00 50m b\n");
        put(&d, "money/money.md", "## Bills\n\n- Rent · £1,000 · day 1\n\n## Plan\n\n- Groceries · £300\n- Fun · £100\n");
        put(&d, "money/2026-12.md", "- 2026-12-01 · -1000 · Rent December\n- 2026-12-05 · -40.50 · Basketto · Groceries\n- 2026-12-06 · 20 · Refund\n");
        put(&d, "cleaning.md", "## Kitchen\n\n- Wipe · every 2 days · last 2026-12-17\n- Oven · every 4 weeks · last 2026-12-10\n- Fridge · every week\n");
        put(&d, "people.md", "- Mum · Family · born 1965-12-28\n- Sam · Friend\n");
        put(&d, "trips/Past.md", "# Past\n\nFrom: 2026-11-01\nTo: 2026-11-03\n");
        put(&d, "trips/Lisbon.md", "# Lisbon\n\nFrom: 2027-01-06\nTo: 2027-01-09\n");
        put(&d, "journal/2026-12-18.md", "# Fri\n\nGood day.\n");
        put(&d, "journal/2026-12-17.md", "# Thu\n\nFine.\n");
        put(&d, "journal/2026-12-15.md", "# Tue\n\nOk.\n");
        put(&d, "media/watch.md", "## Watching\n\n- Severance · show · S2E4\n\n## To watch\n\n- Dune · movie\n");
        put(&d, "media/games.md", "## Playing\n\n- Hades II · PC\n");

        let s = summary_in(&d, day("2026-12-19"), |_| true);
        assert_eq!((s.habits, s.habits_today), (2, 1));
        assert_eq!(s.habits_left.len(), 1);
        put(&d, "today/2026-12-19.md", &low_set(&text(&d.join("today/2026-12-19.md")), "x", true));
        assert!(summary_in(&d, day("2026-12-19"), |_| true).habits_left.is_empty(), "on a low day no habit is left over");
        assert_eq!((s.week_done, s.week_of), (3, 7)); // 5 days that are over x 2 habits, and the one ticked today, without two spare days each
        assert_eq!((s.due, s.due_done), (3, 1));
        assert_eq!(s.focus_week, 75);
        assert_eq!(s.deadline, Some(Deadline { name: "Final".into(), date: "2026-12-22".into(), href: "/plan/projects".into() }));
        assert_eq!(s.money_left, Some(359.5)); // rent is a bill, the refund is money in
        assert!(s.money_set);
        assert_eq!((s.jobs, s.cleaning_due), (3, 2));
        assert_eq!(s.births, vec![Birth { name: "Mum".into(), born: "1965-12-28".into() }]);
        assert_eq!(s.trip.map(|t| t.name), Some("Lisbon".into()));
        assert_eq!(s.journal, 3);
        assert!(!s.journal_today);
        assert_eq!(s.reset_left, None, "a Saturday");
        put(&d, "journal/2026-12-20.md", "# Sun\n\nRest.\n");
        let steps = mind::read_reset_in(&d, "2026-12-20").unwrap().checklist;
        mind::tick_in(&d, "2026-12-20", &steps[0].text, true).unwrap();
        let sun = summary_in(&d, day("2026-12-20"), |_| true);
        let off = summary_in(&d, day("2026-12-20"), |_| false);
        assert_eq!((off.money_left, off.trip.is_some(), off.journal, off.reset_left), (None, false, 0, None), "pages that are switched off are not read");
        assert!(sun.journal_today);
        assert_eq!(sun.reset_left, Some(steps.len() - 1));
        assert_eq!(s.watching, vec!["Severance".to_string()]);
        assert_eq!(s.playing, vec!["Hades II".to_string()]);
    }

    #[test]
    fn today_is_not_missed_before_it_is_over() {
        let d = tmp("week");
        put(&d, "habits.md", "- Stretch\n- Read\n");
        let week = |on: &str| { let s = summary_in(&d, day(on), |_| true); (s.week_done, s.week_of) };
        assert_eq!(week("2026-12-14"), (0, 0), "Monday morning: nothing to count yet");
        put(&d, "today/2026-12-14.md", "## Habits\n\n- [x] Stretch\n- [x] Read\n");
        assert_eq!(week("2026-12-14"), (2, 2));
        assert_eq!(week("2026-12-15"), (2, 2), "all kept so far, Tuesday morning is still 100%");
        assert_eq!(week("2026-12-17"), (2, 2), "Tuesday and Wednesday were missed: the two spare days pay for them");
        assert_eq!(week("2026-12-18"), (2, 4), "a third one counts");
        assert_eq!(week("2026-12-21"), (0, 0), "a new week");
    }

    #[test]
    fn a_new_habit_misses_no_day_before_its_first_tick() {
        let d = tmp("newhabit");
        put(&d, "habits.md", "- Stretch\n");
        for n in 14..18 { put(&d, &format!("today/2026-12-{n}.md"), "## Habits\n\n- [x] Stretch\n"); }
        let week = |on: &str| { let s = summary_in(&d, day(on), |_| true); (s.week_done, s.week_of) };
        assert_eq!(week("2026-12-18"), (4, 4));
        put(&d, "habits.md", "- Stretch\n- Read\n");
        assert_eq!(week("2026-12-18"), (4, 4), "just written down");
        put(&d, "today/2026-12-18.md", "## Habits\n\n- [x] Stretch\n- [x] Read\n");
        assert_eq!(week("2026-12-18"), (6, 6));
        put(&d, "today/2026-12-19.md", "## Habits\n\n- [x] Stretch\n");
        assert_eq!(week("2026-12-20"), (7, 7), "a missed day after it is a spare one");
    }

    #[test]
    fn a_low_day_keeps_the_rest_of_its_file() {
        let was = "# Tue\n\n## Top 3\n\n- [ ] Report\n\n## Habits\n\n- [x] Read\n";
        let on = low_set(was, "x", true);
        assert!(on.starts_with(was));
        assert_eq!(low_day(was), None);
        assert_eq!(low_day(&on).unwrap().len(), 3);
        let one = low_tick(&on, "One small thing", true);
        assert_eq!(low_day(&one).unwrap().iter().filter(|t| t.done).count(), 1);
        let off = low_set(&one, "x", false);
        assert_eq!(low_day(&off), None);
        assert_eq!(low_set(&off, "x", true), one, "taken back and made low again, the tick stands");
        assert_eq!(low_set(was, "x", false), was);
        assert_eq!(low_set("", "Wednesday", true).lines().next(), Some("# Wednesday"));
        assert_eq!((crate::notes::parse_day(&one).top.len(), plan::day_habits(&one)), (1, vec!["Read".to_string()]));
    }

    #[test]
    fn a_low_day_is_not_missed() {
        let d = tmp("low");
        put(&d, "habits.md", "- Stretch\n- Read\n");
        put(&d, "today/2026-12-14.md", "## Habits\n\n- [x] Stretch\n\n## Low day\n\n- [ ] Drink some water\n");
        put(&d, "today/notes.md", "## Low day\n");
        let s = summary_in(&d, day("2026-12-16"), |_| true);
        assert_eq!((s.week_done, s.week_of), (1, 1), "Monday counts its tick, Tuesday is a spare day of the one habit that has begun");
        assert_eq!(lows_in(&d, "2026-12-14", "2026-12-20").unwrap().keys().collect::<Vec<_>>(), ["2026-12-14"]);
        assert!(lows_in(&d, "2026-12-15", "2026-12-20").unwrap().is_empty());
    }

    #[test]
    fn a_project_with_every_task_ticked_is_no_deadline() {
        let d = tmp("finished");
        let next = || summary_in(&d, day("2026-12-19"), |_| true).deadline.map(|d| d.name);
        put(&d, "projects/Run.md", "# Run a 10k\n\nDue: 2026-12-20\n\n- [x] Buy shoes\n- [x] Run\n");
        assert_eq!(next(), None);
        put(&d, "projects/Save.md", "# Save\n\nDue: 2026-12-30\n"); // no tasks yet: not finished
        assert_eq!(next().as_deref(), Some("Save"));
        put(&d, "projects/Run.md", "# Run a 10k\n\nDue: 2026-12-20\n\n- [x] Buy shoes\n- [ ] Run\n");
        assert_eq!(next().as_deref(), Some("Run a 10k"));
    }

    #[test]
    fn a_trip_under_way_is_next_and_a_months_income_is_left_to_spend() {
        let d = tmp("trip");
        put(&d, "trips/Now.md", "# Now\n\nFrom: 2026-12-18\nTo: 2026-12-21\n");
        put(&d, "money/money.md", "## Income\n\n- Pay · £2,000 · every month · next 2026-12-23\n");
        let s = summary_in(&d, day("2026-12-19"), |_| true);
        assert_eq!(s.trip.map(|t| t.name), Some("Now".into()));
        assert!(s.money_set);
        assert_eq!(s.money_left, Some(2000.0));
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let w = g.word();
    g.run("low_day", || drop(low_day(t)));
    g.edit("low_set", t, 0, || Ok(low_set(t, "Title", true)));
    g.edit("low_tick", t, 1, || Ok(low_tick(t, &w, true)));
}
