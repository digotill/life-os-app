//! Gym data as plain Markdown in `Life OS\gym\`, readable and editable by hand:
//!   routines.md     `## Push`, a line `When: Mon, Thu 18:00` if it has a day or a time, then lines like `- Bench press: 3x8`
//!   YYYY-MM-DD.md   one day: `# title`, `Routine: Push`, then `- Bench press: 60kg x 8, 62.5kg x 6`
//!                   a second workout of that day follows under a `Routine:` line of its own
//! A session write replaces only its own routine line and exercise lines; any other line stays.

use crate::notes::{check_since, item, mtime, read, root, write_atomic};
use chrono::{Datelike, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Planned { pub name: String, pub target: String }

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Routine {
    pub name: String,
    pub exercises: Vec<Planned>,
    /// Its days and time as the user wrote them, "Mon, Thu 18:00". The calendar shows the plan there. None: the page that saves does not know
    /// it, and the line of the file stays.
    #[serde(default)]
    pub when: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Set {
    pub kg: f64,
    pub reps: u32,
    /// Set on read: this session's top set beat every earlier session. Never written to the file.
    #[serde(default)]
    pub pr: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Exercise { pub name: String, pub sets: Vec<Set> }

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Session {
    pub date: String,
    /// Which workout of its day this is, 0 first. None is a new one: it never takes the place of another.
    #[serde(default)]
    pub n: Option<usize>,
    pub routine: String,
    pub exercises: Vec<Exercise>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Summary { pub sessions_this_week: u32, pub volume_this_week: f64, pub last_session_date: Option<String> }

const ROUTINES_START: &str = "# Gym routines\n\n\
One routine per `##` heading, one exercise per line as `- Name: sets x reps`.\n\
Starting a workout fills each exercise with last time's weights.\n\n\
## Push\n\n- Bench press: 3x8\n- Overhead press: 3x8\n- Incline dumbbell press: 3x10\n- Lateral raise: 3x12\n- Triceps pushdown: 3x12\n\n\
## Pull\n\n- Deadlift: 3x5\n- Pull-up: 3x8\n- Barbell row: 3x8\n- Face pull: 3x15\n- Biceps curl: 3x12\n\n\
## Legs\n\n- Squat: 3x6\n- Romanian deadlift: 3x8\n- Leg press: 3x10\n- Leg curl: 3x12\n- Calf raise: 3x15\n";

fn dir() -> PathBuf { root().join("gym") }

/// Epley's estimated one-rep max, so 100kg x 5 beats 105kg x 1.
pub fn e1rm(s: &Set) -> f64 { s.kg * (1.0 + s.reps as f64 / 30.0) }

pub fn volume(s: &Session) -> f64 {
    s.exercises.iter().flat_map(|e| &e.sets).map(|s| s.kg * s.reps as f64).sum()
}

fn clean_name(s: &str) -> String { s.trim().trim_matches('*').trim().to_string() }

/// `60kg x 8`, `62.5 kg × 6`, `60x8` or `bw x 10` (bodyweight, 0 kg).
fn set(s: &str) -> Option<Set> {
    let s = s.trim().to_lowercase().replace('×', "x");
    let (kg, reps) = s.rsplit_once('x')?;
    let kg = kg.trim().trim_end_matches("kg").trim();
    let kg = if matches!(kg, "bw" | "bodyweight") { 0.0 } else { kg.parse::<f64>().ok()? };
    let reps = reps.trim().parse::<u32>().ok()?;
    (kg.is_finite() && kg >= 0.0 && reps > 0).then_some(Set { kg, reps, pr: false })
}

fn fmt_set(s: &Set) -> String {
    if s.kg == 0.0 { format!("bw x {}", s.reps) } else { format!("{}kg x {}", (s.kg * 100.0).round() / 100.0, s.reps) }
}

/// A comma inside a weight becomes a point: `60kg x 8, 62,5kg x 6` has two sets, not three.
fn decimals(sets: &str) -> String {
    let mut out = String::new();
    let mut whole = false; // the part before this one was a bare number
    for (i, p) in sets.split(',').enumerate() {
        let frac = p.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start().to_lowercase().starts_with("kg") && p.starts_with(|c: char| c.is_ascii_digit());
        if i > 0 { out.push(if whole && frac { '.' } else { ',' }); }
        out.push_str(p);
        whole = !p.trim().is_empty() && p.trim().chars().all(|c| c.is_ascii_digit());
    }
    out
}

/// `Bench press: 60kg x 8, 62.5kg x 6`; a line with no set we can read is not an exercise.
fn exercise(it: &str) -> Option<Exercise> {
    let (name, sets) = it.split_once(':')?;
    let name = clean_name(name);
    // Every part must read, else saving would drop the part we could not read ("@RPE9"): it stays a hand line.
    let sets: Vec<Set> = decimals(sets).split(',').filter(|p| !p.trim().is_empty()).map(set).collect::<Option<_>>()?;
    (!name.is_empty() && !sets.is_empty()).then_some(Exercise { name, sets })
}

fn routine_line(line: &str) -> Option<String> {
    let (k, v) = line.trim().split_once(':')?;
    k.trim().eq_ignore_ascii_case("routine").then(|| v.trim().to_string())
}

/// `When: Mon, Thu 18:00` under a routine's heading.
fn when_line(line: &str) -> Option<String> {
    let (k, v) = line.trim().split_once(':')?;
    k.trim().eq_ignore_ascii_case("when").then(|| v.trim().to_string())
}

/// The workouts of a day's file as text. The first `Routine:` line names the first one wherever it stands, as it
/// always did; each later one starts the next workout.
fn workouts(text: &str) -> Vec<String> {
    let (mut out, mut named) = (vec![String::new()], false);
    for line in text.lines() {
        if routine_line(line).is_some() {
            if named { out.push(String::new()); }
            named = true;
        }
        let w = out.last_mut().unwrap();
        w.push_str(line);
        w.push('\n');
    }
    out
}

fn parse_workout(date: &str, n: usize, text: &str) -> Session {
    let mut s = Session { date: date.into(), n: Some(n), routine: String::new(), exercises: vec![] };
    for line in text.lines() {
        if let Some(r) = routine_line(line) { s.routine = r; }
        else if let Some(e) = item(line).and_then(exercise) { s.exercises.push(e); }
    }
    s
}

/// Every workout in a day's file. One with no exercise yet does not count, but it keeps its number.
pub fn parse_day(date: &str, text: &str) -> Vec<Session> {
    workouts(text).iter().enumerate().map(|(n, w)| parse_workout(date, n, w)).filter(|s| !s.exercises.is_empty()).collect()
}

fn render_exercises(s: &Session) -> String {
    s.exercises.iter().filter(|e| !e.sets.is_empty() && !e.name.trim().is_empty())
        .map(|e| format!("- {}: {}\n", e.name.replace(['\r', '\n', ':'], " ").trim(), e.sets.iter().map(fmt_set).collect::<Vec<_>>().join(", ")))
        .collect()
}

fn routine_text(s: &Session) -> String { format!("Routine: {}\n", s.routine.replace(['\r', '\n'], " ").trim()) }

/// Puts a workout into its day's file: in its own place, or after the others when it is new. Every other line stays.
/// One whose place now holds another routine, because the file changed meanwhile, is added too: nothing is written over.
/// One without exercises is taken out: its lines go, its place and its notes stay, so an Undo puts it back there.
/// A new one that is there already with the same sets was saved just before the app ended hard: it is not added again.
pub fn render_day(existing: &str, title: &str, s: &Session) -> String {
    let mut all = workouts(existing);
    let now: Vec<Session> = all.iter().enumerate().map(|(n, w)| parse_workout(&s.date, n, w)).collect();
    let same = |w: &Session| w.routine.trim().to_lowercase() == s.routine.trim().to_lowercase();
    let own = s.n.filter(|&n| now.get(n).is_some_and(same));
    if own.is_none() && s.exercises.is_empty() { return existing.into(); }
    if s.n.is_none() && now.iter().any(|w| same(w) && !w.exercises.is_empty() && render_exercises(w) == render_exercises(s)) { return existing.into(); }
    // A part with no exercise yet, such as a title and a note, takes the new workout.
    let at = own.or_else(|| now.iter().rposition(|w| w.exercises.is_empty() && (w.routine.is_empty() || same(w))));
    match at {
        Some(n) => {
            all[n] = render_workout(&all[n], title, s);
            if n + 1 < all.len() && !all[n].ends_with("\n\n") { all[n].push('\n'); }
        }
        None => {
            // Without a line of its own the first workout would take the name of the second.
            if !all[0].lines().any(|l| routine_line(l).is_some()) { put_name(&mut all[0], "Routine:\n"); }
            let last = all.last_mut().unwrap();
            *last = format!("{}\n\n", last.trim_end());
            all.push(format!("{}\n{}", routine_text(s), render_exercises(s)));
        }
    }
    all.concat()
}

/// A routine line for a text without one: after the title when there is one, else at the top.
fn put_name(text: &mut String, routine: &str) {
    let at = if text.starts_with("# ") { text.find('\n').map_or(text.len(), |i| i + 1) } else { 0 };
    text.insert_str(at, &format!("\n{routine}"));
}

/// Puts the routine line and exercise lines into the text of one workout, keeping every other line.
fn render_workout(existing: &str, title: &str, s: &Session) -> String {
    let routine = routine_text(s);
    let ex = render_exercises(s);
    if existing.trim().is_empty() { return format!("# {title}\n\n{routine}\n{ex}"); }
    let (mut out, mut put_r, mut put_ex) = (String::new(), false, false);
    for line in existing.lines() {
        if routine_line(line).is_some() {
            if !put_r { out.push_str(&routine); put_r = true; }
        } else if item(line).and_then(exercise).is_some() {
            if !put_ex { out.push_str(&ex); put_ex = true; }
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !put_r { put_name(&mut out, &routine); }
    if !put_ex { out = format!("{}\n\n{ex}", out.trim_end()); }
    out
}

pub fn parse_routines(text: &str) -> Vec<Routine> {
    let mut out: Vec<Routine> = vec![];
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            out.push(Routine { name: clean_name(h), exercises: vec![], when: Some(String::new()) });
        } else if let (Some(r), Some(w)) = (out.last_mut(), when_line(line)) {
            r.when = Some(w);
        } else if let (Some(r), Some(it)) = (out.last_mut(), item(line)) {
            let (name, target) = it.split_once(':').unwrap_or((it, ""));
            let name = clean_name(name);
            if !name.is_empty() { r.exercises.push(Planned { name, target: target.trim().into() }); }
        }
    }
    out.retain(|r| !r.name.is_empty());
    out
}

/// `was` is the `When:` value of the file, for a page that does not know it.
fn render_routine(r: &Routine, was: &str) -> String {
    let mut out = format!("## {}\n\n", r.name.replace(['\r', '\n'], " ").trim());
    let when = r.when.as_deref().unwrap_or(was).replace(['\r', '\n'], " ");
    if !when.trim().is_empty() { out.push_str(&format!("When: {}\n\n", when.trim())); }
    for p in r.exercises.iter().filter(|p| !p.name.trim().is_empty()) {
        let name = p.name.replace(['\r', '\n', ':'], " ");
        let target = p.target.replace(['\r', '\n'], " ");
        if target.trim().is_empty() { out.push_str(&format!("- {}\n", name.trim())); }
        else { out.push_str(&format!("- {}: {}\n", name.trim(), target.trim())); }
    }
    out
}

/// Replaces only each routine's heading and exercise lines; every other line stays where it is.
/// A heading whose name is gone takes the next routine with a new name (a rename), else it goes.
pub fn render_routines(existing: &str, routines: &[Routine]) -> String {
    let routines: Vec<&Routine> = routines.iter().filter(|r| !r.name.trim().is_empty()).collect();
    let existing = if existing.trim().is_empty() { &ROUTINES_START[..ROUTINES_START.find("## ").unwrap()] } else { existing };
    let key = |s: &str| clean_name(s).to_lowercase();
    let in_file: Vec<String> = existing.lines().filter_map(|l| l.strip_prefix("## ")).map(key).collect();
    let mut renamed = routines.iter().filter(|r| !in_file.contains(&key(&r.name))).copied().collect::<Vec<_>>().into_iter();
    let mut put = vec![false; routines.len()];
    let (mut out, mut in_section, mut head_gap) = (String::new(), false, false);
    let mut whens = parse_routines(existing).into_iter().map(|r| r.when.unwrap_or_default());
    for line in existing.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            let was = if key(h).is_empty() { String::new() } else { whens.next().unwrap_or_default() };
            in_section = true;
            head_gap = true;
            let found = routines.iter().position(|r| key(&r.name) == key(h)).filter(|&i| !put[i])
                .or_else(|| renamed.next().and_then(|r| routines.iter().position(|x| std::ptr::eq(*x, r))));
            if let Some(i) = found {
                put[i] = true;
                out.push_str(&render_routine(routines[i], &was));
            }
            continue;
        }
        if in_section && when_line(line).is_some() { continue; }
        if in_section && item(line).is_some() { head_gap = false; continue; }
        // The blank line under a heading is written with it.
        if line.trim().is_empty() && (head_gap || out.ends_with("\n\n") || out.is_empty()) { continue; }
        head_gap = false;
        out.push_str(line);
        out.push('\n');
    }
    for r in routines.iter().zip(&put).filter(|(_, p)| !**p).map(|(r, _)| r) {
        out = format!("{}\n\n{}", out.trim_end(), render_routine(r, ""));
    }
    // One blank line between sections.
    let mut tidy = String::new();
    for line in out.trim().lines() {
        if line.starts_with("## ") && !tidy.is_empty() && !tidy.ends_with("\n\n") { tidy.push('\n'); }
        tidy.push_str(line);
        tidy.push('\n');
    }
    tidy
}

/// Marks each session's top set per exercise when it beats every earlier session's best.
pub fn mark_prs(sessions: &mut [Session]) {
    let mut best = std::collections::HashMap::<String, f64>::new();
    for s in sessions.iter_mut() {
        let mut tops = vec![];
        for (ei, e) in s.exercises.iter().enumerate() {
            let Some((si, top)) = e.sets.iter().enumerate().max_by(|a, b| e1rm(a.1).total_cmp(&e1rm(b.1))) else { continue };
            tops.push((ei, si, e.name.to_lowercase(), e1rm(top)));
        }
        for (ei, si, key, v) in tops {
            match best.get(&key) {
                Some(&b) if v > b + 1e-9 => s.exercises[ei].sets[si].pr = true,
                _ => {}
            }
            let b = best.entry(key).or_insert(v);
            *b = b.max(v);
        }
    }
}

fn session_path(dir: &Path, date: &str) -> Result<(PathBuf, NaiveDate), String> {
    // Parsing the date also keeps the path inside gym\.
    let d = NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| format!("Bad date: {date}"))?;
    Ok((dir.join(format!("{}.md", d.format("%Y-%m-%d"))), d))
}

fn load_sessions(dir: &Path) -> Result<Vec<Session>, String> { Ok(load_days(dir)?.0) }

/// Every workout, and the days whose file cannot be read: one bad file hides no other.
fn load_days(dir: &Path) -> Result<(Vec<Session>, Vec<String>), String> {
    let list = match fs::read_dir(dir) {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((vec![], vec![])),
        Err(e) => return Err(format!("Could not read {}: {e}", dir.display())),
    };
    static SEEN: crate::notes::Kept<Vec<Session>> = crate::notes::Kept::new();
    let (mut out, mut bad) = (vec![], vec![]);
    for f in list.flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        let Some(d) = name.strip_suffix(".md").and_then(|n| NaiveDate::parse_from_str(n, "%Y-%m-%d").ok()) else { continue };
        let day = d.format("%Y-%m-%d").to_string();
        match SEEN.of(&f, |text| parse_day(&day, text)) { Ok(all) => out.extend(all), Err(_) => bad.push(day) }
    }
    out.sort_by(|a, b| (&a.date, a.n).cmp(&(&b.date, b.n)));
    mark_prs(&mut out);
    Ok((out, bad))
}

/// `was` is the workout as the page read it. One that changed since is not written over.
fn save_session(dir: &Path, s: &Session, was: Option<&Session>) -> Result<(), String> {
    let (p, d) = session_path(dir, &s.date)?;
    let text = read(&p)?;
    if let (Some(was), Some(n)) = (was, s.n) {
        let bare = |s: &Session| (s.routine.trim().to_string(), render_exercises(s));
        let now = workouts(&text).get(n).map(|w| bare(&parse_workout(&s.date, n, w)));
        if now != Some(bare(was)) { return Err("Changed on disk. Reload to see it.".into()); }
    }
    write_atomic(&p, &render_day(&text, &format!("Gym, {}", d.format("%A %-d %B %Y")), s))
}

fn summary(sessions: &[Session], today: NaiveDate) -> Summary {
    let monday = today - chrono::Days::new(today.weekday().num_days_from_monday() as u64);
    let week: Vec<&Session> = sessions.iter()
        .filter(|s| NaiveDate::parse_from_str(&s.date, "%Y-%m-%d").is_ok_and(|d| d >= monday && d <= today)).collect();
    Summary {
        sessions_this_week: week.len() as u32,
        volume_this_week: week.iter().map(|s| volume(s)).sum(),
        last_session_date: sessions.iter().map(|s| s.date.clone()).max(),
    }
}

/// The routines and the file's mtime, which the page sends back as `since` when it saves.
#[derive(Serialize, Debug, PartialEq)]
pub struct RoutineFile { pub routines: Vec<Routine>, pub mtime: u64 }

#[tauri::command(async)]
pub fn gym_routines() -> Result<RoutineFile, String> {
    let p = dir().join("routines.md");
    let there = p.exists(); // no file yet: the first ones show, and the first save writes them (as for goals.md)
    let mtime = mtime(&p); // before the read, so a change in between shows up as a conflict
    Ok(RoutineFile { routines: parse_routines(if there { read(&p)? } else { ROUTINES_START.into() }.as_str()), mtime })
}

fn save_routines_in(p: &Path, routines: &[Routine], since: Option<u64>) -> Result<(), String> {
    check_since(p, since)?;
    write_atomic(p, &render_routines(&read(p)?, routines))
}

#[tauri::command(async)]
pub fn gym_save_routines(routines: Vec<Routine>, since: Option<u64>) -> Result<(), String> {
    let _saving = crate::notes::saving();
    save_routines_in(&dir().join("routines.md"), &routines, since)
}

/// A day that cannot be read is in the list as a workout without a number and without lifts (gym.ts takes it out and names it).
#[tauri::command(async)]
pub fn gym_sessions() -> Result<Vec<Session>, String> {
    let (mut all, bad) = load_days(&dir())?;
    all.extend(bad.into_iter().map(|date| Session { date, n: None, routine: String::new(), exercises: vec![] }));
    Ok(all)
}

#[tauri::command(async)]
pub fn gym_save_session(session: Session, was: Option<Session>) -> Result<(), String> { let _saving = crate::notes::saving(); save_session(&dir(), &session, was.as_ref()) }

#[tauri::command(async)]
pub fn gym_summary() -> Result<Summary, String> {
    Ok(summary(&load_sessions(&dir())?, Local::now().date_naive()))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// As a phone and an old page save it: with no look at what stands there.
    fn save_session(dir: &Path, s: &Session) -> Result<(), String> { super::save_session(dir, s, None) }

    fn st(kg: f64, reps: u32) -> Set { Set { kg, reps, pr: false } }
    fn sample() -> Session {
        Session {
            date: "2026-12-18".into(),
            n: Some(0),
            routine: "Push".into(),
            exercises: vec![
                Exercise { name: "Bench press".into(), sets: vec![st(60.0, 8), st(60.0, 8), st(62.5, 6)] },
                Exercise { name: "Pull-up".into(), sets: vec![st(0.0, 10)] },
            ],
        }
    }

    #[test]
    fn session_round_trip() {
        let text = render_day("", "Gym, Friday 18 December 2026", &sample());
        assert_eq!(text, "# Gym, Friday 18 December 2026\n\nRoutine: Push\n\n- Bench press: 60kg x 8, 60kg x 8, 62.5kg x 6\n- Pull-up: bw x 10\n");
        assert_eq!(parse_day("2026-12-18", &text), [sample()]);
        assert_eq!(render_day(&text, "x", &sample()), text);
    }

    #[test]
    fn one_bad_day_hides_no_other() {
        let dir = std::env::temp_dir().join(format!("life-os-gym-bad-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        save_session(&dir, &sample()).unwrap();
        fs::write(dir.join("2026-12-19.md"), [0xff, 0xfe, 0x00, 0xd8, 0x41]).unwrap();
        assert_eq!(load_days(&dir).unwrap(), (vec![sample()], vec!["2026-12-19".to_string()]));
        assert!(save_session(&dir, &Session { date: "2026-12-19".into(), n: None, ..sample() }).is_err(), "it is not written over");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn tolerant_session_parse_keeps_hand_lines() {
        let hand = "# Leg day\r\nfelt strong\n\n* **Squat**: 100 KG × 5, 105kg x 3,\n- Plank: 60s\n- Deadlift: 140kg x 5, 150kg x 3 @RPE9\n+ Curl: 12.5x10\nroutine: Legs\n\n## Notes\n- knee: ok\n";
        let s = parse_day("2026-12-01", &hand.replace("\r\n", "\n")).remove(0);
        assert_eq!(s.routine, "Legs");
        assert_eq!(s.exercises, vec![
            Exercise { name: "Squat".into(), sets: vec![st(100.0, 5), st(105.0, 3)] },
            Exercise { name: "Curl".into(), sets: vec![st(12.5, 10)] },
        ]);
        let legs = Session { routine: "Legs".into(), ..sample() };
        let text = render_day(&hand.replace("\r\n", "\n"), "x", &legs);
        for keep in ["# Leg day", "felt strong", "- Plank: 60s", "- Deadlift: 140kg x 5, 150kg x 3 @RPE9", "## Notes", "- knee: ok", "Routine: Legs"] { assert!(text.contains(keep), "{keep} lost:\n{text}"); }
        assert!(!text.contains("Squat"));
        assert_eq!(parse_day("2026-12-18", &text), [legs]);
        // No routine line or exercises yet: both are added.
        let text = render_day("# Mine\nnote\n", "x", &sample());
        assert!(text.starts_with("# Mine\n\nRoutine: Push\nnote\n\n- Bench press"), "{text}");
    }

    #[test]
    fn a_plan_keeps_its_days_and_time() {
        let hand = "## Push\nWhen: Mon, Thu 18:00\n- Bench: 3x8\nshoulders first\n\n## Pull\n\n- Row: 3x8\n";
        let mut r = parse_routines(hand);
        assert_eq!((r[0].when.as_deref(), r[1].when.as_deref()), (Some("Mon, Thu 18:00"), Some("")));
        assert_eq!(r[0].exercises.len(), 1, "it is no exercise");
        let text = render_routines(hand, &r);
        assert_eq!(text, "## Push\n\nWhen: Mon, Thu 18:00\n\n- Bench: 3x8\nshoulders first\n\n## Pull\n\n- Row: 3x8\n");
        assert_eq!(render_routines(&text, &parse_routines(&text)), text);
        // A page that does not know the line keeps it, also through a new name.
        for x in &mut r { x.when = None; }
        r[0].name = "Push A".into();
        assert!(render_routines(&text, &r).starts_with("## Push A\n\nWhen: Mon, Thu 18:00\n\n- Bench"));
        // Taken out, and given to another.
        (r[0].when, r[1].when) = (Some(" ".into()), Some("Tue 7pm".into()));
        assert_eq!(render_routines(&text, &r), "## Push A\n\n- Bench: 3x8\nshoulders first\n\n## Pull\n\nWhen: Tue 7pm\n\n- Row: 3x8\n");
    }

    #[test]
    fn routines_round_trip_and_seed() {
        let seed = parse_routines(ROUTINES_START);
        assert_eq!(seed.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["Push", "Pull", "Legs"]);
        assert_eq!(seed[0].exercises[0], Planned { name: "Bench press".into(), target: "3x8".into() });
        assert_eq!(render_routines(ROUTINES_START, &seed), ROUTINES_START);
        let hand = "My own intro.\n\n## Upper\n- Dips\n- **Row**: 4x6-8\n\nloose text\n";
        let r = parse_routines(hand);
        assert_eq!(r, vec![Routine { name: "Upper".into(), exercises: vec![
            Planned { name: "Dips".into(), target: "".into() }, Planned { name: "Row".into(), target: "4x6-8".into() }], when: Some(String::new()) }]);
        let text = render_routines(hand, &r);
        assert_eq!(text, "My own intro.\n\n## Upper\n\n- Dips\n- Row: 4x6-8\n\nloose text\n");
        assert_eq!(parse_routines(&text), r);
        assert_eq!(render_routines(&text, &r), text);
        // Notes and ### lines under a routine stay; a rename keeps its place; a new routine goes last.
        let hand = "## Push\n\n- Bench: 3x8\n### Warm-up\nshoulders first\n\n## Pull\n\n- Row: 3x8\n";
        let mut r = parse_routines(hand);
        r[0].name = "Push A".into();
        r[1].exercises.push(Planned { name: "Curl".into(), target: "3x12".into() });
        r.push(Routine { name: "Legs".into(), exercises: vec![Planned { name: "Squat".into(), target: "3x5".into() }], when: None });
        let text = render_routines(hand, &r);
        assert_eq!(text, "## Push A\n\n- Bench: 3x8\n### Warm-up\nshoulders first\n\n## Pull\n\n- Row: 3x8\n- Curl: 3x12\n\n## Legs\n\n- Squat: 3x5\n");
        // A routine taken out goes, its hand lines stay.
        let text = render_routines(&text, &r[1..]);
        assert!(text.starts_with("### Warm-up\nshoulders first\n\n## Pull") && !text.contains("Push"), "{text}");
        assert!(render_routines("", &r).starts_with("# Gym routines"));
    }

    #[test]
    fn prs_only_when_beating_an_earlier_best() {
        let mk = |d: &str, sets: Vec<Set>| Session { date: d.into(), n: Some(0), routine: "".into(), exercises: vec![Exercise { name: "Bench press".into(), sets }] };
        let mut all = vec![
            mk("2026-12-01", vec![st(60.0, 8)]),
            mk("2026-12-03", vec![st(60.0, 8), st(62.5, 8), st(62.5, 6)]),
            mk("2026-12-05", vec![st(62.5, 8)]),
            mk("2026-12-08", vec![st(70.0, 3), st(0.0, 20)]),
        ];
        all[3].exercises[0].name = "bench PRESS".into(); // names match without case
        mark_prs(&mut all);
        let flags: Vec<Vec<bool>> = all.iter().map(|s| s.exercises[0].sets.iter().map(|x| x.pr).collect()).collect();
        assert_eq!(flags, vec![vec![false], vec![false, true, false], vec![false], vec![false, false]]);
        assert!(e1rm(&st(100.0, 5)) > e1rm(&st(105.0, 1)));
    }

    #[test]
    fn volume_and_summary() {
        assert_eq!(volume(&sample()), 60.0 * 8.0 * 2.0 + 62.5 * 6.0);
        let mut old = sample();
        old.date = "2026-12-13".into(); // last Sunday
        let mut wed = sample();
        wed.date = "2026-12-16".into();
        let today = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        let s = summary(&[old, wed, sample()], today);
        assert_eq!(s, Summary { sessions_this_week: 2, volume_this_week: 2.0 * volume(&sample()), last_session_date: Some("2026-12-18".into()) });
        assert_eq!(summary(&[], today), Summary { sessions_this_week: 0, volume_this_week: 0.0, last_session_date: None });
    }

    fn deadlift() -> Vec<Exercise> { vec![Exercise { name: "Deadlift".into(), sets: vec![st(100.0, 5)] }] }

    #[test]
    fn a_second_workout_of_a_day_keeps_the_first() {
        let dir = std::env::temp_dir().join(format!("life-os-gym-two-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        save_session(&dir, &sample()).unwrap();
        let pull = Session { n: None, routine: "Pull".into(), exercises: deadlift(), ..sample() };
        save_session(&dir, &pull).unwrap();
        assert_eq!(load_sessions(&dir).unwrap(), [sample(), Session { n: Some(1), ..pull.clone() }]);
        let day = || fs::read_to_string(dir.join("2026-12-18.md")).unwrap();
        assert_eq!(day(), "# Gym, Friday 18 December 2026\n\nRoutine: Push\n\n- Bench press: 60kg x 8, 60kg x 8, 62.5kg x 6\n- Pull-up: bw x 10\n\nRoutine: Pull\n\n- Deadlift: 100kg x 5\n");
        // Editing one leaves the other as it is, and the same routine twice is two workouts.
        let first = Session { exercises: vec![Exercise { name: "Dips".into(), sets: vec![st(0.0, 12)] }], ..sample() };
        save_session(&dir, &first).unwrap();
        assert_eq!(load_sessions(&dir).unwrap(), [first.clone(), Session { n: Some(1), ..pull.clone() }]);
        save_session(&dir, &Session { exercises: vec![Exercise { name: "Row".into(), sets: vec![st(50.0, 8)] }], ..pull.clone() }).unwrap();
        // "Finish" for a second time, after the window ended hard before it forgot the workout: nothing is added.
        save_session(&dir, &pull).unwrap();
        assert_eq!(load_sessions(&dir).unwrap().iter().map(|s| (s.n, s.routine.as_str())).collect::<Vec<_>>(), [(Some(0), "Push"), (Some(1), "Pull"), (Some(2), "Pull")]);
        // The file changed under the window: what stands there now is another workout, so this one is added.
        save_session(&dir, &Session { n: Some(1), ..sample() }).unwrap();
        assert_eq!(load_sessions(&dir).unwrap().len(), 4);
        save_session(&dir, &Session { n: Some(9), ..sample() }).unwrap();
        assert_eq!(load_sessions(&dir).unwrap().len(), 5);
        // Two free workouts, both without a name.
        let _ = fs::remove_dir_all(&dir);
        let free = Session { n: None, routine: "".into(), ..sample() };
        save_session(&dir, &free).unwrap();
        save_session(&dir, &Session { exercises: deadlift(), ..free.clone() }).unwrap();
        save_session(&dir, &Session { n: Some(1), ..free.clone() }).unwrap();
        assert_eq!(load_sessions(&dir).unwrap(), [Session { n: Some(0), ..free.clone() }, Session { n: Some(1), ..free }]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_workout_is_taken_out_and_put_back_in_its_place() {
        let day = "# Gym\n\nRoutine: Push\n\n- Bench press: 60kg x 8\nFelt strong.\n\nRoutine: Push\n\n- Dips: bw x 12\n";
        let all = parse_day("2026-12-18", day);
        let gone = render_day(day, "Gym", &Session { exercises: vec![], ..all[0].clone() });
        assert_eq!(parse_day("2026-12-18", &gone), all[1..]);
        assert!(gone.contains("Felt strong."));
        assert_eq!(parse_day("2026-12-18", &render_day(&gone, "Gym", &all[0])), all);
        // The file changed meanwhile: there is nothing of this workout to take out.
        assert_eq!(render_day(day, "Gym", &Session { exercises: vec![], routine: "Legs".into(), ..all[0].clone() }), day);
    }

    #[test]
    fn a_weight_may_have_a_decimal_comma() {
        let kg = |s: &str| exercise(s).map(|e| e.sets.iter().map(|s| s.kg).collect::<Vec<_>>());
        assert_eq!(kg("Bench: 60kg x 8, 62,5kg x 6,65 kg x 4"), Some(vec![60.0, 62.5, 65.0]));
        assert_eq!(kg("Bench: 62,25 KG x 6"), Some(vec![62.25]));
        assert_eq!(kg("Bench: 60, 65kg x 6"), None);
    }

    #[test]
    fn a_second_workout_leaves_a_hand_written_day_alone() {
        // No routine line: the first workout stays without a name, and nothing he wrote moves.
        let pull = Session { n: None, routine: "Pull".into(), exercises: deadlift(), ..sample() };
        let hand = "# Leg day\nfelt strong\n\n* **Squat**: 100 KG × 5\n- Plank: 60s\n\n## Notes\n- knee: ok\n";
        let text = render_day(hand, "x", &pull);
        assert_eq!(text, "# Leg day\n\nRoutine:\nfelt strong\n\n* **Squat**: 100 KG × 5\n- Plank: 60s\n\n## Notes\n- knee: ok\n\nRoutine: Pull\n\n- Deadlift: 100kg x 5\n");
        let day = parse_day("2026-12-18", &text);
        assert_eq!(day.iter().map(|s| (s.n, s.routine.as_str(), s.exercises[0].name.as_str())).collect::<Vec<_>>(), [(Some(0), "", "Squat"), (Some(1), "Pull", "Deadlift")]);
        for s in &day { assert_eq!(parse_day("2026-12-18", &render_day(&text, "x", s)), day); }
        // A name under the exercises still names the first workout, and a planned one without sets keeps its name.
        assert_eq!(parse_day("2026-12-18", "- Squat: 100kg x 5\nRoutine: Legs\n")[0].routine, "Legs");
        let text = render_day("Routine: Legs\n- Plank: 60s\n", "x", &pull);
        assert_eq!(text, "Routine: Legs\n- Plank: 60s\n\nRoutine: Pull\n\n- Deadlift: 100kg x 5\n");
        assert_eq!(parse_day("2026-12-18", &text).iter().map(|s| s.n).collect::<Vec<_>>(), [Some(1)]);
        // A phone page from before sends no number: its workout is added, never written over another.
        let old: Session = serde_json::from_str(r#"{"date":"2026-12-18","routine":"Pull","exercises":[]}"#).unwrap();
        assert_eq!(old.n, None);
    }

    #[test]
    fn a_record_can_fall_in_the_second_workout_of_a_day() {
        let mk = |n, kg| Session { n: Some(n), exercises: vec![Exercise { name: "Squat".into(), sets: vec![st(kg, 5)] }], ..sample() };
        let mut all = [mk(0, 100.0), mk(1, 110.0)];
        mark_prs(&mut all);
        assert!(!all[0].exercises[0].sets[0].pr && all[1].exercises[0].sets[0].pr);
        let s = summary(&all, NaiveDate::from_ymd_opt(2026, 12, 18).unwrap());
        assert_eq!((s.sessions_this_week, s.volume_this_week), (2, 1050.0));
    }

    #[test]
    fn read_error_does_not_write() {
        let dir = std::env::temp_dir().join(format!("life-os-gym-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let bad = dir.join("2026-12-18.md");
        let bytes = [0xff, 0xfe, 0x00, 0xd8];
        fs::write(&bad, bytes).unwrap();
        assert!(save_session(&dir, &sample()).is_err());
        assert_eq!(fs::read(&bad).unwrap(), bytes);
        assert_eq!(load_days(&dir).unwrap(), (vec![], vec!["2026-12-18".to_string()]), "the page is told which day it is");
        fs::remove_file(&bad).unwrap();
        save_session(&dir, &sample()).unwrap();
        fs::write(dir.join("notes.md"), "not a session").unwrap();
        assert_eq!(load_sessions(&dir).unwrap(), vec![sample()]);
        assert!(save_session(&dir, &Session { date: "../x".into(), ..sample() }).is_err());
        assert_eq!(load_sessions(&dir.join("missing")).unwrap(), vec![]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_workout_that_changed_since_it_was_read_is_not_written_over() {
        let dir = std::env::temp_dir().join(format!("life-os-gym-was-{}", std::process::id()));
        save_session(&dir, &sample()).unwrap();
        let was = load_sessions(&dir).unwrap().remove(0);
        let more = |kg| { let mut s = was.clone(); s.exercises[0].sets.push(st(kg, 5)); s };
        super::save_session(&dir, &more(65.0), Some(&was)).unwrap(); // the phone adds a set
        assert!(super::save_session(&dir, &more(70.0), Some(&was)).unwrap_err().starts_with("Changed on disk"));
        assert!(super::save_session(&dir, &Session { exercises: vec![], ..was.clone() }, Some(&was)).is_err(), "nor taken away");
        let now = load_sessions(&dir).unwrap().remove(0);
        assert_eq!(now.exercises, more(65.0).exercises);
        // Deleted and taken back: its place is empty meanwhile.
        let none = Session { exercises: vec![], ..now.clone() };
        super::save_session(&dir, &none, Some(&now)).unwrap();
        super::save_session(&dir, &now, Some(&none)).unwrap();
        assert_eq!(load_sessions(&dir).unwrap()[0].exercises, now.exercises);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn stale_routines_save_is_refused() {
        let p = std::env::temp_dir().join(format!("gym-since-{}", std::process::id())).join("routines.md");
        write_atomic(&p, "## Push\n\n- Bench: 3x8\n").unwrap();
        let seen = mtime(&p);
        let r = vec![Routine { name: "Push".into(), exercises: vec![Planned { name: "Bench".into(), target: "5x5".into() }], when: None }];
        std::thread::sleep(std::time::Duration::from_millis(30));
        fs::write(&p, "## Push\n\n- Bench: 3x8\n- Hand edit: 1x1\n").unwrap();
        assert!(save_routines_in(&p, &r, Some(seen)).is_err());
        assert!(read(&p).unwrap().contains("Hand edit"));
        save_routines_in(&p, &r, Some(mtime(&p))).unwrap();
        assert!(read(&p).unwrap().contains("5x5"));
    }
}
