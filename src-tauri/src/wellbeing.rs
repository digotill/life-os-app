//! Phase 4 wellbeing data, plain Markdown in OneDrive\01_Personal\Life OS:
//!   self-care.md              `## Morning glow` sections of `- Step`, `## Ideas` for his own lines on the self-care menu,
//!                             and `## Menu put away` for the built-in ideas he took off it
//!   today\YYYY-MM-DD.md       `## Self-care` with `- [x] Morning glow: Glass of water` per step done that day
//!   meals\now.md              what is in now: `## Breakfast`, `## Lunch`, `## Dinner`, `## Snacks`, each `- [ ] item`,
//!                             and `## Cupboard` for what belongs to no meal, where bought groceries go
//!   meals\plan-YYYY-MM-DD.md  one week, named by its Monday: `## Mon` .. `## Sun` with `- Dinner: Lemon chicken`. Other meals in it stay as they are
//!   meals\usual.md            the usual shop: what is always bought, `## Aisle` sections of `- Milk`
//!   meals\recipes\<Name>.md   `# Name`, `Tags:`, `Time:`, `## Ingredients` (`- Lemons [Produce]`), `## Method`
//!   groceries.md              one `## Aisle` section per aisle with `- [ ] item`
//! Every write changes only the lines it is about; hand edits and other sections stay.

use crate::notes::{check_since, item, read, read_since, root, todo_line, write_atomic};
use crate::plan::file_stem;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

type R<T> = Result<T, String>;

const SLOTS: [&str; 4] = ["Breakfast", "Lunch", "Dinner", "Snacks"];
const CUPBOARD: &str = "Cupboard";
const AWAY: &str = "Menu put away";
const SELF_START: &str = "# Self-care\n\nOne section per routine, one step per line. `## Ideas` is the self-care menu.\nEach day's ticks go in `today\\` under `## Self-care`.\n\n";
const GROC_START: &str = "# Groceries\n\nOne section per aisle, one item per line as `- [ ] item`.\n\n";
const AISLES_START: &str = "# Aisles\n\nWhere a thing stands in the shop. What comes without an aisle goes there by itself. One thing per line as `- Milk`.\n\n";
const USUAL_START: &str = "# The usual shop\n\nWhat I always buy. One section per aisle, one thing per line as `- Milk`.\n\n";
const FOOD_START: &str = "# What I have\n\nOne thing per line as `- [ ] item`. Ticked means used up.\n\n## Breakfast\n\n## Lunch\n\n## Dinner\n\n## Snacks\n\n";

// ---- Markdown sections ----

fn clean(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }
fn lines(t: &str) -> Vec<String> { t.lines().map(String::from).collect() }
fn join(v: &[String]) -> String { let mut s = v.join("\n"); s.push('\n'); s }
fn is_head(l: &str, name: &str) -> bool { l.strip_prefix("## ").is_some_and(|h| h.trim().eq_ignore_ascii_case(name)) }

/// The heading line and the line after the section's last line.
fn range(v: &[String], name: &str) -> Option<(usize, usize)> {
    let s = v.iter().position(|l| is_head(l, name))?;
    let e = v[s + 1..].iter().position(|l| l.starts_with("## ")).map_or(v.len(), |i| s + 1 + i);
    Some((s, e))
}

/// The line of an item in section `name`; a heading that stands twice in the file is one section here.
fn find(v: &[String], name: &str, text: &str) -> Option<usize> {
    let mut inside = false;
    v.iter().position(|l| {
        if l.starts_with("## ") { inside = is_head(l, name); return false; }
        inside && item(l).and_then(todo_line).is_some_and(|t| t.text.eq_ignore_ascii_case(text))
    })
}

/// Adds `line` as the last item of section `name`. A missing section is created before section `before`, else at the end.
fn add_to(text: &str, start: &str, name: &str, line: Option<&str>, before: Option<&str>) -> String {
    let mut v = lines(if text.trim().is_empty() { start } else { text });
    match range(&v, name) {
        Some((s, e)) => if let Some(line) = line {
            match (s + 1..e).rev().find(|&i| item(&v[i]).is_some()) {
                Some(i) => v.insert(i + 1, line.into()),
                None => { v.splice(s + 1..s + 1, [String::new(), line.to_string()]); }
            }
        },
        None => {
            let mut block = vec![format!("## {name}"), String::new()];
            block.extend(line.map(String::from));
            match before.and_then(|b| range(&v, b)) {
                Some((i, _)) => {
                    block.push(String::new());
                    if i > 0 && !v[i - 1].trim().is_empty() { block.insert(0, String::new()); }
                    v.splice(i..i, block);
                }
                None => {
                    while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
                    v.push(String::new());
                    v.extend(block);
                }
            }
        }
    }
    join(&v)
}

fn remove_from(text: &str, name: &str, what: &str) -> R<String> {
    let mut v = lines(text);
    let i = find(&v, name, what).ok_or("That line is gone. Reload.")?;
    v.remove(i);
    Ok(join(&v))
}

fn rename_in(text: &str, name: &str, old: &str, new: &str) -> R<String> {
    let mut v = lines(text);
    let i = find(&v, name, old).ok_or("That line is gone. Reload.")?;
    if !old.eq_ignore_ascii_case(new) && find(&v, name, new).is_some() { return Err(format!("{new} is already there")); }
    v[i] = format!("- {new}");
    Ok(join(&v))
}

/// The line `what` stands right before the line `before`, or after the last one. Its words stay to the letter.
fn move_in(text: &str, name: &str, what: &str, before: Option<&str>) -> R<String> {
    let mut v = lines(text);
    let i = find(&v, name, what).ok_or("That line is gone. Reload.")?;
    let line = v.remove(i);
    let to = match before {
        Some(b) => find(&v, name, b).ok_or("That line is gone. Reload.")?,
        None => range(&v, name).and_then(|(s, e)| (s + 1..e).rev().find(|&k| item(&v[k]).is_some())).map_or(i, |k| k + 1),
    };
    v.insert(to, line);
    Ok(join(&v))
}

/// Other words for a line that has a tick box or none. It keeps its tick and its place.
fn reword(text: &str, name: &str, old: &str, new: &str) -> R<String> {
    let mut v = lines(text);
    let i = find(&v, name, old).ok_or("That line is gone. Reload.")?;
    if !old.eq_ignore_ascii_case(new) && find(&v, name, new).is_some() { return Err(format!("{new} is already there")); }
    let mark = item(&v[i]).and_then(|l| ["[ ] ", "[x] ", "[X] "].into_iter().find(|m| l.starts_with(m))).unwrap_or("");
    v[i] = format!("- {mark}{new}");
    Ok(join(&v))
}

/// Ticks or unticks the item `what` in section `name`, adding it when ticked and missing.
fn set_box(text: &str, start: &str, name: &str, what: &str, done: bool) -> String {
    let mut v = lines(text);
    if let Some(i) = find(&v, name, what) {
        let own = item(&v[i]).and_then(todo_line).map(|t| t.text).unwrap_or_default(); // the file's own spelling stays
        v[i] = format!("- [{}] {own}", if done { "x" } else { " " });
        return join(&v);
    }
    if done { add_to(text, start, name, Some(&format!("- [x] {what}")), None) } else { text.to_string() }
}

fn edit(p: &Path, f: impl FnOnce(&str) -> R<String>) -> R<()> {
    let text = read(p)?;
    write_atomic(p, &f(&text)?)
}

fn ymd(s: &str) -> R<NaiveDate> { NaiveDate::parse_from_str(s, "%Y-%m-%d").ok().filter(crate::notes::real).ok_or_else(|| format!("Bad date: {s}")) }

// ---- Self-care ----

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Routine { pub name: String, pub steps: Vec<String> }

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct SelfCare { pub routines: Vec<Routine>, pub ideas: Vec<String>, pub away: Vec<String>, pub ticked: Vec<String> }

pub fn parse_selfcare(text: &str) -> SelfCare {
    let mut sc = SelfCare::default();
    let (mut ideas, mut away) = (false, false);
    for l in text.lines() {
        if let Some(h) = l.strip_prefix("## ") {
            (ideas, away) = (h.trim().eq_ignore_ascii_case("ideas"), h.trim().eq_ignore_ascii_case(AWAY));
            if !ideas && !away && !h.trim().is_empty() { sc.routines.push(Routine { name: h.trim().into(), steps: vec![] }); }
            continue;
        }
        let Some(t) = item(l).and_then(todo_line).filter(|t| !t.text.is_empty()) else { continue };
        if ideas { sc.ideas.push(t.text) } else if away { sc.away.push(t.text) } else if let Some(r) = sc.routines.last_mut() { r.steps.push(t.text) }
    }
    sc
}

/// Steps ticked in a day file's `## Self-care`, as `Routine: Step`.
pub fn day_ticks(text: &str) -> Vec<String> {
    let v = lines(text);
    let Some((s, e)) = range(&v, "Self-care") else { return vec![] };
    v[s + 1..e].iter().filter_map(|l| item(l).and_then(todo_line)).filter(|t| t.done).map(|t| t.text).collect()
}

fn self_path() -> PathBuf { root().join("self-care.md") }

fn day_path(date: &str) -> R<(PathBuf, String)> {
    let d = ymd(date)?; // also keeps the path inside today\
    Ok((root().join("today").join(format!("{}.md", d.format("%Y-%m-%d"))), d.format("%A %-d %B %Y").to_string()))
}

fn heading(s: &str) -> R<String> {
    let h = clean(s);
    if h.is_empty() { Err("Give it a name".into()) } else { Ok(h) }
}

#[tauri::command(async)]
pub fn wb_selfcare(date: String) -> R<SelfCare> {
    let mut sc = parse_selfcare(&read(&self_path())?);
    sc.ticked = day_ticks(&read(&day_path(&date)?.0)?);
    Ok(sc)
}

#[tauri::command(async)]
pub fn wb_selfcare_tick(date: String, key: String, done: bool) -> R<()> {
    let _saving = crate::notes::saving();
    let (p, title) = day_path(&date)?;
    edit(&p, |t| Ok(set_box(t, &format!("# {title}\n\n"), "Self-care", &heading(&key)?, done)))
}

#[tauri::command(async)]
pub fn wb_sc_add(section: String, text: String) -> R<()> {
    let _saving = crate::notes::saving();
    let (s, t) = (heading(&section)?, heading(&text)?);
    let ideas = s.eq_ignore_ascii_case("ideas");
    edit(&self_path(), |x| {
        let ps = parse_selfcare(x);
        let dup = if ideas { ps.ideas.iter().any(|i| i.eq_ignore_ascii_case(&t)) }
            else { ps.routines.iter().any(|r| r.name.eq_ignore_ascii_case(&s) && r.steps.iter().any(|i| i.eq_ignore_ascii_case(&t))) };
        if dup { return Err(format!("{t} is already there")); }
        Ok(add_to(x, SELF_START, &s, Some(&format!("- {t}")), if ideas { None } else { Some("Ideas") }))
    })
}

#[tauri::command(async)]
pub fn wb_sc_remove(section: String, text: String) -> R<String> {
    let _saving = crate::notes::saving();
    crate::recycle::cut(&self_path(), "deleted in Life OS self-care", || edit(&self_path(), |x| remove_from(x, &heading(&section)?, &heading(&text)?)))
}

#[tauri::command(async)]
pub fn wb_sc_rename(section: String, old: String, new: String) -> R<()> { let _saving = crate::notes::saving(); edit(&self_path(), |x| rename_in(x, &heading(&section)?, &heading(&old)?, &heading(&new)?)) }

/// A step to another place in its routine. The ticks of a day go by its words, so they stay with it.
#[tauri::command(async)]
pub fn wb_sc_move(section: String, text: String, before: Option<String>) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&self_path(), |x| move_in(x, &heading(&section)?, &heading(&text)?, before.map(|b| heading(&b)).transpose()?.as_deref()))
}

#[tauri::command(async)]
pub fn wb_sc_routine_add(name: String) -> R<()> {
    let _saving = crate::notes::saving();
    let n = heading(&name)?;
    if n.eq_ignore_ascii_case("ideas") || n.eq_ignore_ascii_case(AWAY) { return Err(format!("{n} is the self-care menu")); }
    edit(&self_path(), |x| {
        if parse_selfcare(x).routines.iter().any(|r| r.name.eq_ignore_ascii_case(&n)) { return Err(format!("{n} is already a routine")); }
        Ok(add_to(x, SELF_START, &n, None, Some("Ideas")))
    })
}

/// Takes a routine and its steps out of the list; past ticks stay in the day files.
#[tauri::command(async)]
pub fn wb_sc_routine_drop(name: String) -> R<String> {
    let _saving = crate::notes::saving();
    let n = heading(&name)?;
    crate::recycle::cut(&self_path(), "deleted in Life OS self-care", || edit(&self_path(), |x| {
        let mut v = lines(x);
        let (s, e) = range(&v, &n).filter(|_| !n.eq_ignore_ascii_case("ideas")).ok_or("That routine is gone. Reload.")?;
        if v[s + 1..e].iter().any(|l| !l.trim().is_empty() && item(l).is_none()) { return Err("That routine has notes of your own. Edit the file by hand.".into()); }
        v.drain(s..e);
        Ok(join(&v))
    }))
}

/// Takes a built-in idea off the menu (its line goes under `## Menu put away`), or brings it back.
fn set_away(text: &str, idea: &str, away: bool) -> R<String> {
    if !away { return if parse_selfcare(text).away.iter().any(|a| a.eq_ignore_ascii_case(idea)) { remove_from(text, AWAY, idea) } else { Ok(text.to_string()) }; }
    if parse_selfcare(text).away.iter().any(|a| a.eq_ignore_ascii_case(idea)) { return Ok(text.to_string()); }
    Ok(add_to(text, SELF_START, AWAY, Some(&format!("- {idea}")), None))
}

#[tauri::command(async)]
pub fn wb_idea_away(text: String, away: bool) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&self_path(), |x| set_away(x, &heading(&text)?, away))
}

// ---- What is in ----

pub(crate) fn food_path() -> PathBuf { root().join("meals").join("now.md") }

fn slot(s: &str) -> R<&'static str> { SLOTS.iter().chain([&CUPBOARD]).find(|x| x.eq_ignore_ascii_case(s)).copied().ok_or_else(|| "Bad meal".into()) }

/// The item lines of the four meals and the cupboard go; `one` names the only one to take out.
fn drop_food(text: &str, one: Option<(&str, &str)>) -> String {
    let mut v = lines(text);
    let gone: Vec<usize> = match one {
        Some((s, what)) => find(&v, s, what).into_iter().collect(),
        None => SLOTS.iter().chain([&CUPBOARD]).filter_map(|s| range(&v, s)).flat_map(|(a, b)| a + 1..b).filter(|&i| item(&v[i]).is_some()).collect(),
    };
    let mut gone = gone;
    gone.sort_unstable();
    for i in gone.into_iter().rev() { v.remove(i); }
    join(&v)
}

/// Same shape as the groceries: the `aisle` of each item is its meal.
#[tauri::command(async)]
pub fn wb_food() -> R<Vec<Grocery>> { Ok(parse_groceries(&read(&food_path())?)) }

#[tauri::command(async)]
pub fn wb_food_add(meal: String, text: String) -> R<()> {
    let _saving = crate::notes::saving();
    let (meal, what) = (slot(&meal)?, heading(&text)?);
    edit(&food_path(), |t| Ok(add_item(t, FOOD_START, meal, &what)))
}

#[tauri::command(async)]
pub fn wb_food_set(meal: String, text: String, done: bool) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&food_path(), |t| Ok(set_box(t, FOOD_START, slot(&meal)?, &heading(&text)?, done)))
}

#[tauri::command(async)]
pub fn wb_food_remove(meal: String, text: String) -> R<String> {
    let _saving = crate::notes::saving();
    let (meal, what) = (slot(&meal)?, heading(&text)?);
    crate::recycle::cut(&food_path(), "deleted in Life OS meals", || edit(&food_path(), |t| Ok(drop_food(t, Some((meal, &what))))))
}

#[tauri::command(async)]
pub fn wb_food_clear() -> R<String> {
    let _saving = crate::notes::saving();
    crate::recycle::cut(&food_path(), "cleared in Life OS meals", || edit(&food_path(), |t| Ok(drop_food(t, None))))
}

// ---- Recipes ----

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Ingredient { pub text: String, #[serde(default)] pub aisle: String }

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Recipe { pub file: String, pub name: String, pub tags: Vec<String>, pub time: Option<u32>, pub ingredients: Vec<Ingredient>, pub method: Vec<String>, /** The user's favourite */ pub star: bool, pub serves: Option<u32>, /** the web page it comes from */ pub source: String, pub mtime: u64 }

/// `Lemons [Produce]` into text and aisle; no brackets means Other.
fn ingredient(s: &str) -> Ingredient {
    if let Some(t) = s.strip_suffix(']') && let Some((a, b)) = t.rsplit_once(" [") && !a.trim().is_empty() && !b.trim().is_empty() {
        return Ingredient { text: a.trim().into(), aisle: b.trim().into() };
    }
    Ingredient { text: s.into(), aisle: "Other".into() }
}

/// `35`, `35 min` or `35 mins`. Anything else (`1 h`, `overnight`) is no number of minutes.
fn minutes(s: &str) -> Option<u32> {
    let s = s.trim();
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    ["", "min", "mins", "minute", "minutes"].contains(&s[end..].trim().trim_end_matches('.').to_lowercase().as_str()).then(|| s[..end].parse().ok())?
}

pub fn parse_recipe(file: &str, text: &str) -> Recipe {
    let mut r = Recipe { file: file.into(), ..Default::default() };
    let mut sec = "";
    for l in text.lines() {
        if let Some(h) = l.strip_prefix("## ") {
            sec = if h.trim().eq_ignore_ascii_case("ingredients") { "i" } else if h.trim().eq_ignore_ascii_case("method") { "m" } else { "x" };
            continue;
        }
        if r.name.is_empty() && let Some(t) = l.strip_prefix("# ") { r.name = t.trim().into(); continue; }
        match sec {
            "" => if let Some((k, v)) = l.split_once(':') {
                match k.trim().to_lowercase().as_str() {
                    "tags" if r.tags.is_empty() => r.tags = v.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
                    "time" if r.time.is_none() => r.time = minutes(v),
                    "favourite" | "favorite" => r.star = ["yes", "true"].contains(&v.trim().to_lowercase().as_str()),
                    "serves" if r.serves.is_none() => r.serves = v.trim().parse().ok(),
                    "source" if r.source.is_empty() => r.source = Some(v.trim()).filter(|v| crate::home::is_web(v)).unwrap_or("").into(),
                    _ => {}
                }
            },
            // A line without a bullet counts too: the form writes these two sections anew, and what it does not show is lost.
            "i" => if let Some(t) = Some(item(l).unwrap_or(l.trim())).filter(|t| !t.is_empty()) {
                let body = todo_line(t).map_or(t.to_string(), |x| x.text);
                r.ingredients.push(ingredient(&body));
            },
            "m" => {
                let t = unlist(item(l).unwrap_or(l.trim()));
                if !t.is_empty() { r.method.push(t); }
            }
            _ => {}
        }
    }
    if r.name.is_empty() { r.name = file.into(); }
    r
}

pub(crate) fn recipes_dir() -> PathBuf { root().join("meals").join("recipes") }

pub fn read_recipes_in(dir: &Path) -> R<Vec<Recipe>> {
    let Ok(rd) = fs::read_dir(dir) else { return Ok(vec![]) };
    let mut out = vec![];
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "md") && p.is_file() {
            // Time 0 for one that cannot be read: the page names it and shows the others.
            let (text, at) = read_since(&p).unwrap_or_default();
            out.push(Recipe { mtime: at, ..parse_recipe(&p.file_stem().unwrap_or_default().to_string_lossy(), &text) });
        }
    }
    out.sort_by_key(|r| r.name.to_lowercase());
    Ok(out)
}

/// A pasted list line without its own bullet or number ("- eggs", "2. Mix"), as the file adds its own.
pub(crate) fn unlist(l: &str) -> String {
    if let Some(r) = ["- ", "* ", "• "].iter().find_map(|b| l.strip_prefix(b)) { return r.trim_start().to_string(); }
    let rest = l.trim_start_matches(|c: char| c.is_ascii_digit());
    match rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) { Some(r) if rest.len() < l.len() => r.trim_start().to_string(), _ => l.to_string() }
}

/// `name` is as the user wrote it, "1/2 pound burger" too: only the file's own name leaves out what Windows does not take.
pub(crate) fn recipe_text(name: &str, tags: &str, time: Option<u32>, ingredients: &str, method: &str) -> String {
    let tags = tags.split(',').map(clean).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", ");
    let mut s = format!("# {}\n\n", clean(name));
    if !tags.is_empty() { s += &format!("Tags: {tags}\n"); }
    if let Some(t) = time { s += &format!("Time: {t}\n"); }
    s += "\n## Ingredients\n\n";
    for l in ingredients.lines().map(|l| unlist(&clean(l))).filter(|l| !l.is_empty()) { s += &format!("- {l}\n"); }
    s += "\n## Method\n\n";
    for (n, l) in method.lines().map(|l| unlist(&clean(l))).filter(|l| !l.is_empty()).enumerate() { s += &format!("{}. {l}\n", n + 1); }
    s
}

pub fn create_recipe_in(dir: &Path, name: &str, tags: &str, time: Option<u32>, ingredients: &str, method: &str) -> R<String> {
    put_new(dir, name, &recipe_text(name, tags, time, ingredients, method))
}
/// A new file for a recipe, never over one that is there.
pub(crate) fn put_new(dir: &Path, name: &str, text: &str) -> R<String> {
    let stem = file_stem(&clean(name));
    if stem.is_empty() { return Err("Give the recipe a name".into()); }
    let p = dir.join(format!("{stem}.md"));
    if p.exists() { return Err(format!("There is already a recipe called {stem}")); }
    write_atomic(&p, text)?;
    Ok(stem)
}

/// Rewrites a recipe from the form. Lines above the first heading other than the title, Tags and Time (one the form could not show stays),
/// and any section other than Ingredients and Method, stay as the user wrote them. A new name renames the file.
pub fn save_recipe_in(dir: &Path, file: &str, name: &str, tags: &str, time: Option<u32>, ingredients: &str, method: &str) -> R<String> {
    if file_stem(file) != file || file.is_empty() { return Err("Bad recipe name".into()); }
    let p = dir.join(format!("{file}.md"));
    if !p.is_file() { return Err("That recipe is gone. Reload.".into()); }
    let stem = file_stem(&clean(name));
    if stem.is_empty() { return Err("Give the recipe a name".into()); }
    let to = dir.join(format!("{stem}.md"));
    if !stem.eq_ignore_ascii_case(file) && to.exists() { return Err(format!("There is already a recipe called {stem}")); }
    let old = read(&p)?;
    let (mut top, mut rest, mut sec) = (vec![], vec![], "");
    let mut titled = false;
    for l in old.lines() {
        if let Some(h) = l.strip_prefix("## ") {
            sec = if ["ingredients", "method"].contains(&h.trim().to_lowercase().as_str()) { "own" } else { "other" };
        }
        match sec {
            "" => {
                let k = l.split_once(':').map(|(k, _)| k.trim().to_lowercase());
                if l.starts_with("# ") && !titled { titled = true; continue; }
                if k.as_deref() == Some("tags") || k.as_deref() == Some("time") && (time.is_some() || l.split_once(':').is_some_and(|x| minutes(x.1).is_some())) { continue; }
                top.push(l);
            }
            "other" => rest.push(l),
            _ => {}
        }
    }
    let mut text = recipe_text(name, tags, time, ingredients, method);
    let top = top.join("\n");
    if !top.trim().is_empty() {
        let at = text.find("\n## Ingredients").unwrap_or(text.len());
        text.insert_str(at, &format!("\n{}\n", top.trim()));
    }
    if !rest.is_empty() { text += &format!("\n{}\n", rest.join("\n").trim_end()); }
    write_atomic(&p, &text)?;
    if stem != file { fs::rename(&p, &to).map_err(|e| format!("Saved, but could not rename the file: {e}"))?; }
    Ok(stem)
}

#[tauri::command(async)]
pub fn wb_recipes() -> R<Vec<Recipe>> { read_recipes_in(&recipes_dir()) }

#[tauri::command(async)]
pub fn wb_recipe_create(name: String, tags: String, time: Option<u32>, ingredients: String, method: String) -> R<String> {
    let _saving = crate::notes::saving();
    create_recipe_in(&recipes_dir(), &name, &tags, time, &ingredients, &method)
}

#[tauri::command(async)]
pub fn wb_recipe_save(file: String, name: String, tags: String, time: Option<u32>, ingredients: String, method: String, since: Option<u64>) -> R<String> {
    let _saving = crate::notes::saving();
    let dir = recipes_dir();
    if file_stem(&file) == file { check_since(&dir.join(format!("{file}.md")), since)?; }
    save_recipe_in(&dir, &file, &name, &tags, time, &ingredients, &method)
}

/// The whole file goes to the bin. Returns its key for Undo.
fn remove_recipe_in(od: &Path, dir: &Path, file: &str, day: &str, time: &str) -> R<String> {
    if file.is_empty() || file.contains(['/', '\\', ':']) { return Err("Bad recipe name".into()); }
    let p = dir.join(format!("{file}.md"));
    if !p.is_file() { return Err("That recipe is gone. Reload.".into()); }
    crate::library::trash_move(od, dir, &p, day, time, "deleted in Life OS recipes")
}

#[tauri::command(async)]
pub fn wb_recipe_remove(file: String) -> R<String> {
    let _saving = crate::notes::saving();
    let now = chrono::Local::now();
    remove_recipe_in(&crate::library::onedrive(), &recipes_dir(), &file, &now.format("%Y-%m-%d").to_string(), &now.format("%H:%M").to_string())
}

// ---- Groceries ----

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Grocery { pub aisle: String, pub text: String, pub done: bool }

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct NewGrocery { pub aisle: String, pub text: String }

pub fn parse_groceries(text: &str) -> Vec<Grocery> {
    let mut aisle = String::new();
    let mut out = vec![];
    for l in text.lines() {
        if let Some(h) = l.strip_prefix("## ") { aisle = h.trim().into(); continue; }
        if aisle.is_empty() { continue; }
        if let Some(t) = item(l).and_then(todo_line).filter(|t| !t.text.is_empty()) { out.push(Grocery { aisle: aisle.clone(), text: t.text, done: t.done }); }
    }
    out
}

/// An open item under `name`: one that is there already is not doubled, a ticked one opens again.
fn add_item(text: &str, start: &str, name: &str, what: &str) -> String {
    let v = lines(text);
    match find(&v, name, what) {
        Some(i) if item(&v[i]).and_then(todo_line).is_some_and(|t| !t.done) => text.to_string(),
        Some(_) => set_box(text, start, name, what, false),
        None => add_to(text, start, name, Some(&format!("- [ ] {what}")), None),
    }
}

fn add_grocery(text: &str, aisle: &str, what: &str) -> String { add_item(text, GROC_START, if aisle.is_empty() { "Other" } else { aisle }, what) }

/// What a thing is, without its amount: "2 Eggs", "egg" and "eggs, beaten" are one. `sameKey` in meals-logic.ts does the same.
fn thing_key(text: &str) -> String {
    const UNITS: &[&str] = &["kg", "g", "ml", "cl", "l", "x", "tbsp", "tsp", "tablespoon", "teaspoon", "cup", "can", "tin", "pack", "bunch", "clove", "slice", "handful", "pinch", "glass", "pint", "jar", "stick", "head", "oz", "lb", "loaf", "dash", "knob", "sprig", "stalk", "bottle", "box", "litre", "a", "an", "of"];
    const LOOKS: &[&str] = &["fresh", "large", "small", "medium", "ripe"];
    let one = |w: &str| {
        let cut = |end: &str| w.strip_suffix(end).filter(|s| s.len() > 1);
        if w.strip_prefix("chil").is_some_and(|s| ["i", "y", "ie", "is", "ys", "ies", "ees"].contains(&s.trim_start_matches('l'))) { return "chilli".into(); }
        if w.len() > 4 && let Some(s) = w.strip_suffix("ies").or_else(|| w.strip_suffix("ie")) { return format!("{s}y"); }
        if ["leaves", "loaves", "halves", "knives"].iter().any(|e| w.ends_with(e)) { return format!("{}f", &w[..w.len() - 3]); }
        if ["oes", "shes", "ches", "xes", "sses"].iter().any(|e| cut(e).is_some()) { return w[..w.len() - 2].to_string(); }
        if w.ends_with("ss") || w.ends_with("us") { return w.to_string(); }
        cut("s").unwrap_or(w).to_string()
    };
    let text = crate::ask::folded(text.split('(').next().unwrap_or(text).split(", ").next().unwrap_or(text));
    let all: Vec<String> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(one).collect();
    let from = all.iter().position(|w| !w.starts_with(char::is_numeric) && !UNITS.contains(&w.as_str())).unwrap_or(0);
    let mut own: Vec<&str> = all[from..].iter().map(String::as_str).filter(|w| !LOOKS.contains(w)).collect();
    if own.len() > 1 && ["clove", "head", "sprig", "stalk"].contains(&own[own.len() - 1]) { own.pop(); } // garlic cloves are garlic
    own.join(" ")
}

const OTHER: &str = "Other";
/// The aisle of a thing in the first of these lists that knows it. "Other" is no aisle: it says that nobody knew.
fn aisle_of(lists: &[&str], what: &str) -> Option<String> {
    let key = thing_key(what);
    lists.iter().find_map(|t| parse_groceries(t).into_iter().rev().find(|g| !g.aisle.eq_ignore_ascii_case(OTHER) && thing_key(&g.text) == key).map(|g| g.aisle))
}

/// `known` with the aisle of a thing as the owner chose it last.
fn learn(known: &str, aisle: &str, what: &str) -> String {
    let key = thing_key(what);
    let old: Vec<Grocery> = parse_groceries(known).into_iter().filter(|g| thing_key(&g.text) == key).collect();
    if matches!(&old[..], [g] if g.aisle.eq_ignore_ascii_case(aisle)) { return known.to_string(); }
    let left = old.iter().fold(known.to_string(), |t, g| remove_from(&t, &g.aisle, &g.text).unwrap_or(t));
    add_to(&left, AISLES_START, aisle, Some(&format!("- {what}")), None)
}

/// Things for the list. One that comes with its aisle teaches it, and leaves the aisle it stood under. One without goes to the
/// aisle that is known, from the lists `known` and `usual`, else to "Other". Returns the list, what is known, and what is new on it.
fn put_on(list: &str, known: &str, usual: &str, items: &[(String, String)]) -> (String, String, Vec<NewGrocery>) {
    let (mut t, mut k, mut new) = (list.to_string(), known.to_string(), vec![]);
    for (aisle, what) in items {
        let now: Vec<Grocery> = parse_groceries(&t).into_iter().filter(|g| g.text.eq_ignore_ascii_case(what)).collect();
        let own = (!aisle.is_empty() && !aisle.eq_ignore_ascii_case(OTHER)).then(|| aisle.clone());
        if own.is_none() && now.iter().any(|g| !g.done) { continue; }
        if let Some(a) = &own { k = learn(&k, a, what); }
        let to = own.or_else(|| aisle_of(&[&k, usual, list], what)).unwrap_or_else(|| OTHER.into());
        if now.iter().any(|g| !g.done && g.aisle.eq_ignore_ascii_case(&to)) { continue; }
        t = now.iter().filter(|g| !g.aisle.eq_ignore_ascii_case(&to)).fold(t, |t, g| remove_from(&t, &g.aisle, &g.text).unwrap_or(t));
        t = add_grocery(&t, &to, what);
        if now.iter().all(|g| g.done) { new.push(NewGrocery { aisle: to, text: what.clone() }); }
    }
    (t, k, new)
}

pub fn clear_ticked(text: &str) -> String {
    let v: Vec<String> = lines(text).into_iter().filter(|l| !item(l).is_some_and(|i| i.starts_with('[') && todo_line(i).is_some_and(|t| t.done))).collect();
    join(&v)
}

/// Every item goes, the aisles and the words between them stay.
pub(crate) fn clear_all(p: &Path) -> R<()> {
    let (t, mut inside) = (read(p)?, false);
    write_atomic(p, &join(&lines(&t).into_iter().filter(|l| { inside |= l.starts_with("## "); !inside || item(l).and_then(todo_line).is_none() }).collect::<Vec<_>>()))
}

pub(crate) fn groc_path() -> PathBuf { root().join("groceries.md") }

#[tauri::command(async)]
pub fn wb_groceries() -> R<Vec<Grocery>> { Ok(parse_groceries(&read(&groc_path())?)) }

fn aisles_path() -> PathBuf { root().join("meals").join("aisles.md") }
/// Where a thing stands in the shop, as the owner said it.
#[tauri::command(async)]
pub fn wb_aisles() -> R<Vec<Grocery>> { Ok(parse_groceries(&read(&aisles_path())?)) }

/// Puts things on the list. Returns the ones that were not on it, with their aisle, for Undo.
#[tauri::command(async)]
pub fn wb_grocery_add(items: Vec<NewGrocery>) -> R<Vec<NewGrocery>> {
    let _saving = crate::notes::saving();
    let items: Vec<(String, String)> = items.iter().map(|i| (clean(&i.aisle), clean(&i.text))).filter(|(_, t)| !t.is_empty()).collect();
    if items.is_empty() { return Err("Nothing to add".into()); }
    // Without these two a thing goes to "Other", and that is no reason to lose it.
    let (known, usual) = (read(&aisles_path()), read(&usual_path()).unwrap_or_default());
    let old = read(&groc_path())?;
    let (list, now, new) = put_on(&old, known.as_deref().unwrap_or(""), &usual, &items);
    write_atomic(&groc_path(), &list)?;
    if known.is_ok_and(|k| k != now) { let _ = write_atomic(&aisles_path(), &now); }
    Ok(new)
}

#[tauri::command(async)]
pub fn wb_grocery_set(aisle: String, text: String, done: bool) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&groc_path(), |t| Ok(set_box(t, GROC_START, &heading(&aisle)?, &heading(&text)?, done)))
}

#[tauri::command(async)]
pub fn wb_grocery_clear() -> R<String> { let _saving = crate::notes::saving(); crate::recycle::cut(&groc_path(), "cleared in Life OS groceries", || edit(&groc_path(), |t| Ok(clear_ticked(t)))) }

/// The list without these lines. One that is gone already is no fault.
pub(crate) fn without(text: &str, items: &[NewGrocery]) -> String { items.iter().fold(text.to_string(), |t, i| remove_from(&t, &clean(&i.aisle), &clean(&i.text)).unwrap_or(t)) }
/// Takes these lines out. When none of them is left there, the list on the page is old.
fn take_out(text: &str, items: &[NewGrocery]) -> R<String> {
    let left = without(text, items);
    if left == text { Err("That line is gone. Reload.".into()) } else { Ok(left) }
}

/// Takes lines off the list, ticked or not. Returns the bin key for Undo.
#[tauri::command(async)]
pub fn wb_grocery_remove(items: Vec<NewGrocery>) -> R<String> {
    let _saving = crate::notes::saving();
    crate::recycle::cut(&groc_path(), "deleted in Life OS groceries", || edit(&groc_path(), |t| take_out(t, &items)))
}

/// Other words for one line of the groceries, the usual shop or the kitchen, where `aisle` is the meal.
#[tauri::command(async)]
pub fn wb_reword(list: String, aisle: String, text: String, to: String) -> R<()> {
    let _saving = crate::notes::saving();
    let p = match list.as_str() { "groceries" => groc_path(), "usual" => usual_path(), "kitchen" => food_path(), _ => return Err("Bad list".into()) };
    let (aisle, text, to) = (heading(&aisle)?, heading(&text)?, heading(&to)?);
    edit(&p, |t| reword(t, &aisle, &text, &to))
}

/// What went into the kitchen, for Undo: `new` lines go out again, `again` were ticked as used up and are ticked again.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct PutAway { pub key: String, pub new: Vec<String>, pub again: Vec<String> }

/// The ticked groceries as open lines of the cupboard. What is open in the kitchen already, under any meal, stays one line.
fn put_in(food: &str, bought: &[Grocery]) -> (String, PutAway) {
    let (mut t, mut p) = (food.to_string(), PutAway::default());
    for g in bought {
        let now = parse_groceries(&t);
        if now.iter().any(|f| !f.done && f.text.eq_ignore_ascii_case(&g.text) && slot(&f.aisle).is_ok()) { continue; }
        let was = now.iter().any(|f| f.aisle.eq_ignore_ascii_case(CUPBOARD) && f.text.eq_ignore_ascii_case(&g.text));
        t = add_item(&t, FOOD_START, CUPBOARD, &g.text);
        if was { p.again.push(g.text.clone()) } else { p.new.push(g.text.clone()) }
    }
    (t, p)
}

pub(crate) fn put_back(food: &str, p: &PutAway) -> String {
    let t = p.new.iter().fold(food.to_string(), |t, x| remove_from(&t, CUPBOARD, x).unwrap_or(t));
    p.again.iter().fold(t, |t, x| if find(&lines(&t), CUPBOARD, x).is_some() { set_box(&t, FOOD_START, CUPBOARD, x, true) } else { t })
}

/// Everything ticked on the list goes into the kitchen. The kitchen is written first: when the list cannot be saved after it,
/// nothing is lost, and a second press doubles nothing.
#[tauri::command(async)]
pub fn wb_put_away() -> R<PutAway> {
    let _saving = crate::notes::saving();
    let bought: Vec<Grocery> = parse_groceries(&read(&groc_path())?).into_iter().filter(|g| g.done).collect();
    if bought.is_empty() { return Err("Nothing is ticked".into()); }
    let food = read(&food_path())?;
    let (text, mut away) = put_in(&food, &bought);
    if text != food { write_atomic(&food_path(), &text)?; }
    away.key = crate::recycle::moved_in(&crate::library::onedrive(), &groc_path(), "put away in Life OS groceries", Some(crate::recycle::Went::Kitchen(away.clone())), || edit(&groc_path(), |t| Ok(clear_ticked(t))))?;
    Ok(away)
}

/// The second half of Undo of `wb_put_away`: the kitchen is as it was. The page brings the list back with `key`, from the bin.
#[tauri::command(async)]
pub fn wb_put_back(away: PutAway) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&food_path(), |t| Ok(put_back(t, &away)))
}

// ---- The usual shop ----

fn usual_path() -> PathBuf { root().join("meals").join("usual.md") }

#[tauri::command(async)]
pub fn wb_usual() -> R<Vec<Grocery>> { Ok(parse_groceries(&read(&usual_path())?)) }

fn add_usual(text: &str, items: &[NewGrocery]) -> String {
    items.iter().map(|i| (clean(&i.aisle), clean(&i.text))).filter(|(_, t)| !t.is_empty()).fold(text.to_string(), |t, (a, x)| {
        if parse_groceries(&t).iter().any(|g| g.text.eq_ignore_ascii_case(&x)) { return t; } // one line, also under another aisle
        add_to(&t, USUAL_START, if a.is_empty() { "Other" } else { &a }, Some(&format!("- {x}")), None)
    })
}

#[tauri::command(async)]
pub fn wb_usual_add(items: Vec<NewGrocery>) -> R<()> {
    let _saving = crate::notes::saving();
    edit(&usual_path(), |t| Ok(add_usual(t, &items)))
}

#[tauri::command(async)]
pub fn wb_usual_remove(items: Vec<NewGrocery>) -> R<String> {
    let _saving = crate::notes::saving();
    crate::recycle::cut(&usual_path(), "deleted in Life OS usual shop", || edit(&usual_path(), |t| take_out(t, &items)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_gets_another_place() {
        let t = "# Self-care\n\n## Morning\n\n- Water\nmy own note\n- [ ] before: SPF\n- last stretch\n\n## Evening\n\n- Water\n- Read\n";
        let steps = |t: &str| parse_selfcare(t).routines[0].steps.join("|");
        let got = move_in(t, "morning", "last stretch", Some("water")).unwrap();
        assert!(got.contains("## Morning\n\n- last stretch\n- Water\nmy own note\n- [ ] before: SPF\n\n## Evening\n\n- Water\n- Read\n"), "{got}");
        assert_eq!(steps(&got), "last stretch|Water|before: SPF");
        assert_eq!(move_in(&got, "Morning", "last stretch", None).unwrap(), t); // back again, to the letter
        assert_eq!(move_in(t, "Evening", "Water", None).unwrap(), t.replace("- Water\n- Read", "- Read\n- Water"));
        assert!(move_in(t, "Morning", "Read", None).is_err() && move_in(t, "Morning", "Water", Some("Read")).is_err());
    }

    #[test]
    fn other_words_keep_the_tick_and_the_place() {
        let t = "# Groceries\n\n## Dairy\n\n- [x] Milk\n- [ ] Butter\n\n## Other\n\n- Milk\n";
        assert_eq!(reword(t, "Dairy", "milk", "Oat milk").unwrap(), t.replacen("Milk", "Oat milk", 1));
        assert_eq!(reword(t, "Other", "Milk", "Tea").unwrap(), t.replace("- Milk", "- Tea"));
        assert_eq!(reword(t, "Dairy", "Milk", "MILK").unwrap(), t.replacen("Milk", "MILK", 1));
        assert!(reword(t, "Dairy", "Milk", "butter").is_err() && reword(t, "Dairy", "Tea", "x").is_err());
    }

    #[test]
    fn the_same_thing_has_one_key_whatever_its_amount() {
        for (a, b) in [("2 Eggs", "egg"), ("eggs, beaten", "Egg"), ("200 g flour", "Flour"), ("2 x 400 ml tins of tomatoes", "tomato"), ("a bunch of fresh basil", "Basil"), ("Maçãs", "maçã"), ("Oat milk (big)", "oat milk"), ("1 l", "1 l")] { assert_eq!(thing_key(a), thing_key(b), "{a}"); }
        assert_ne!(thing_key("butter"), thing_key("peanut butter"));
        assert!(!thing_key("Glass").is_empty());
    }

    #[test]
    fn the_list_remembers_the_aisle_of_a_thing() {
        let one = |aisle: &str, what: &str| vec![(aisle.to_string(), what.to_string())];
        let (t, k, new) = put_on("", "", "", &one("Dairy + eggs", "Oat milk"));
        assert!(t.contains("## Dairy + eggs\n\n- [ ] Oat milk\n") && k.contains("## Dairy + eggs\n\n- Oat milk\n"), "{t}{k}");
        assert_eq!(new, [NewGrocery { aisle: "Dairy + eggs".into(), text: "Oat milk".into() }]);
        // Months later, by voice: no aisle, another amount.
        let (t, k2, _) = put_on("", &k, "", &one("", "2 oat milks"));
        assert!(t.contains("## Dairy + eggs\n\n- [ ] 2 oat milks\n"), "{t}");
        assert_eq!(k2, k, "what came without an aisle teaches nothing");
        // What is always bought knows its aisle too, and nobody knows this one.
        let (t, k2, _) = put_on("", "", "## Household\n\n- Soap\n", &[one("Other", "soap"), one("", "Eragon fruit")].concat());
        assert!(t.contains("## Household\n\n- [ ] soap\n") && t.contains("## Other\n\n- [ ] Eragon fruit\n"), "{t}");
        assert_eq!(k2, "");
        // Told where it stands, it moves there and is not on the list twice.
        let (t, k, new) = put_on(&t, "", "", &one("Produce", "eragon fruit"));
        assert!(t.contains("## Produce\n\n- [ ] eragon fruit\n") && t.to_lowercase().matches("eragon fruit").count() == 1, "{t}");
        assert!(new.is_empty(), "it was on the list already");
        // Another aisle later: only the last one is known.
        let (_, k, _) = put_on("", &k, "", &one("Frozen", "Eragon fruit"));
        assert_eq!(parse_groceries(&k).iter().map(|g| (g.aisle.as_str(), g.text.as_str())).collect::<Vec<_>>(), [("Frozen", "Eragon fruit")]);
        // One that is on the list stays where it is, a ticked one opens again in the aisle that is known now.
        let list = "## Other\n\n- [ ] Rice\n- [x] Peas\n";
        let (t, _, new) = put_on(list, "## Frozen\n\n- Peas\n- Rice\n", "", &[one("", "rice"), one("", "peas")].concat());
        assert_eq!(parse_groceries(&t).iter().map(|g| (g.aisle.as_str(), g.text.as_str(), g.done)).collect::<Vec<_>>(), [("Other", "Rice", false), ("Frozen", "peas", false)]);
        assert_eq!(new.len(), 1);
    }

    #[test]
    fn a_removed_recipe_comes_back_to_the_letter() {
        let od = std::env::temp_dir().join(format!("life-os-recipe-gone-{}", std::process::id()));
        let _ = fs::remove_dir_all(&od);
        let d = od.join("01_Personal").join("Life OS").join("meals").join("recipes");
        fs::create_dir_all(&d).unwrap();
        let text = "# Soup\n\nby hand\n\n## Ingredients\n\n- Leeks\n\n## Mum says\n\nless salt\n";
        fs::write(d.join("Mum's soup v1.5.md"), text).unwrap();
        create_recipe_in(&d, "Pie", "", None, "", "").unwrap();
        let key = remove_recipe_in(&od, &d, "Mum's soup v1.5", "2026-12-22", "01:00").unwrap();
        assert_eq!(read_recipes_in(&d).unwrap().iter().map(|r| r.file.as_str()).collect::<Vec<_>>(), ["Pie"]);
        assert!(remove_recipe_in(&od, &d, "Mum's soup v1.5", "2026-12-22", "01:00").is_err());
        crate::recycle::restore_in(&od, &key, "2026-12-22", "01:01").unwrap();
        assert_eq!(read(&d.join("Mum's soup v1.5.md")).unwrap(), text);
        for bad in ["", "..\\now", "../now", "C:x"] { assert!(remove_recipe_in(&od, &d, bad, "2026-12-22", "01:00").is_err(), "{bad}"); }
        let _ = fs::remove_dir_all(&od);
    }

    #[test]
    fn the_page_and_this_file_know_the_same_things() {
        for l in include_str!("../../tests/fixtures/things.txt").lines() {
            let (a, b) = l.split_once(" = ").unwrap();
            assert_eq!(thing_key(a), thing_key(b), "{l}");
        }
        assert_ne!(thing_key("cloves"), thing_key("garlic"));
    }

    #[test]
    fn a_recipe_keeps_its_whole_name_and_one_bad_file_hides_no_other() {
        let d = std::env::temp_dir().join(format!("life-os-recipe-name-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let file = create_recipe_in(&d, "1/2 pound burger", "", None, "", "").unwrap();
        assert_eq!((file.as_str(), read_recipes_in(&d).unwrap()[0].name.as_str()), ("12 pound burger", "1/2 pound burger"));
        assert_eq!(save_recipe_in(&d, &file, "What is for tea?", "", None, "", "").unwrap(), "What is for tea");
        fs::write(d.join("Bad.md"), [0xff, 0xfe, 0x00, 0xd8, 0x41]).unwrap();
        let all = read_recipes_in(&d).unwrap();
        assert_eq!(all.iter().map(|r| (r.name.as_str(), r.mtime > 0)).collect::<Vec<_>>(), [("Bad", false), ("What is for tea?", true)]);
        assert!(save_recipe_in(&d, "Bad", "Bad", "", None, "x", "").is_err(), "what cannot be read is not written over");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_recipe_is_saved_from_the_form_and_keeps_notes() {
        let d = std::env::temp_dir().join(format!("life-os-recipe-{}-{:?}", std::process::id(), std::time::SystemTime::now()).replace([':', ' '], "_"));
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("Soup.md"), "# Soup\n\nTags: quick\nTime: 20\nFrom Nan.\n\n## Ingredients\n\n- Leeks [Produce]\n\n## Method\n\n1. Boil\n\n## Notes\n\nFreezes well.\n").unwrap();
        let got = save_recipe_in(&d, "Soup", "Leek soup", "quick, winter", Some(25), "Leeks [Produce]\nStock", "Chop\nBoil").unwrap();
        assert_eq!(got, "Leek soup");
        assert!(!d.join("Soup.md").exists());
        let t = fs::read_to_string(d.join("Leek soup.md")).unwrap();
        assert_eq!(t, "# Leek soup\n\nTags: quick, winter\nTime: 25\n\nFrom Nan.\n\n## Ingredients\n\n- Leeks [Produce]\n- Stock\n\n## Method\n\n1. Chop\n2. Boil\n\n## Notes\n\nFreezes well.\n");
        let r = parse_recipe("Leek soup", &t);
        assert_eq!((r.ingredients.len(), r.method.len(), r.time), (2, 2, Some(25)));
        create_recipe_in(&d, "Pie", "", None, "", "").unwrap();
        assert!(save_recipe_in(&d, "Pie", "Leek soup", "", None, "", "").is_err(), "no rename onto another recipe");
        assert!(save_recipe_in(&d, "..\\x", "a", "", None, "", "").is_err());
        assert_eq!(save_recipe_in(&d, "Leek soup", "Leek soup", "", None, "Leeks", "").unwrap(), "Leek soup");
        assert!(fs::read_to_string(d.join("Leek soup.md")).unwrap().contains("## Notes\n\nFreezes well."));
    }

    #[test]
    fn every_day_writer_keeps_the_other_sections() {
        use crate::notes::{parse_day, render_day, Day, Goal, Todo};
        let title = "Saturday 19 December 2026";
        let mut t = String::new();
        let day = Day { top: vec![Todo { text: "Finish phase 3".into(), done: false }], goals: vec![Goal { name: "Water".into(), done: 2, target: 8 }] };
        t = render_day(&t, title, &day);
        t = crate::plan::set_habit(&t, title, "Stretch", true);
        t = set_box(&t, &format!("# {title}\n\n"), "Self-care", "Morning glow: SPF", true);
        let mut day2 = parse_day(&t);
        day2.top[0].done = true;
        t = render_day(&t, title, &day2);
        t = crate::plan::set_habit(&t, title, "Read", true);
        t = set_box(&t, &format!("# {title}\n\n"), "Self-care", "Evening wind-down: Read 10 pages", true);
        assert_eq!(parse_day(&t).top, vec![Todo { text: "Finish phase 3".into(), done: true }], "{t}");
        assert_eq!(parse_day(&t).goals[0].done, 2, "{t}");
        assert_eq!(crate::plan::day_habits(&t).len(), 2, "{t}");
        assert_eq!(day_ticks(&t).len(), 2, "{t}");
    }

    const SELF: &str = "# Self-care\n\n## Morning glow\n\n- Glass of water\n- SPF\n\nhand note\n\n## Evening wind-down\n\n- Read 10 pages\n\n## Ideas\n\n- Bath with a book\n";

    #[test]
    fn selfcare_parse_and_edit_keep_hand_edits() {
        let sc = parse_selfcare(SELF);
        assert_eq!(sc.routines.len(), 2);
        assert_eq!(sc.routines[0].steps, ["Glass of water", "SPF"]);
        assert_eq!(sc.ideas, ["Bath with a book"]);
        let t = add_to(SELF, "", "Morning glow", Some("- Stretch"), Some("Ideas"));
        assert!(t.contains("- SPF\n- Stretch\n\nhand note"));
        let t = rename_in(&t, "Morning glow", "spf", "SPF 50").unwrap();
        let t = remove_from(&t, "Morning glow", "Glass of water").unwrap();
        assert!(t.contains("hand note") && t.contains("- Bath with a book"));
        assert!(remove_from(&t, "Morning glow", "Nope").is_err());
        let t = add_to(&t, "", "Lunch break", None, Some("Ideas"));
        let sc = parse_selfcare(&t);
        assert_eq!(sc.routines.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["Morning glow", "Evening wind-down", "Lunch break"]);
        assert_eq!(sc.ideas.len(), 1);
        let t = add_to(&t, "", "Ideas", Some("- Walk"), None);
        assert_eq!(parse_selfcare(&t).ideas, ["Bath with a book", "Walk"]);
    }

    #[test]
    fn day_ticks_keep_other_sections() {
        use crate::notes::{parse_day, render_day, Day, Goal, Todo};
        let day = render_day("", "Friday", &Day {
            top: vec![Todo { text: "Call mum".into(), done: false }],
            goals: vec![Goal { name: "Water".into(), done: 3, target: 8 }],
        });
        let day = crate::plan::set_habit(&day, "Friday", "Stretch", true);
        let t = set_box(&day, "# Friday\n\n", "Self-care", "Morning glow: SPF", true);
        let t = set_box(&t, "", "Self-care", "morning glow: spf", false);
        let t = set_box(&t, "", "Self-care", "Evening wind-down: Read", true);
        assert_eq!(day_ticks(&t), ["Evening wind-down: Read"]);
        let d = parse_day(&t);
        assert_eq!((d.top.len(), d.goals.len()), (1, 1));
        assert_eq!(crate::plan::day_habits(&t), ["Stretch"]);
        // a later write of Top 3 and Goals keeps the Self-care section
        let t2 = render_day(&t, "Friday", &d);
        assert_eq!(day_ticks(&t2), ["Evening wind-down: Read"]);
        assert_eq!(crate::plan::day_habits(&t2), ["Stretch"]);
        // unticking a step that was never ticked changes nothing
        assert_eq!(set_box("# x\n", "", "Self-care", "A: b", false), "# x\n");
    }

    #[test]
    fn a_built_in_idea_is_put_away_and_brought_back() {
        let start = "# Self-care\n\n## Morning\n\n- SPF\n\n## Ideas\n\n- Bath\n";
        let t = set_away(start, "Make your bed", true).unwrap();
        assert!(t.starts_with(start.trim_end()), "his lines stay: {t}");
        let sc = parse_selfcare(&t);
        assert_eq!((sc.routines.len(), sc.ideas, sc.away), (1, vec!["Bath".to_string()], vec!["Make your bed".to_string()]));
        assert_eq!(set_away(&t, "make your bed", true).unwrap(), t);
        assert!(parse_selfcare(&set_away(&t, "Make your bed", false).unwrap()).away.is_empty());
        assert_eq!(set_away(start, "Make your bed", false).unwrap(), start);
    }

    #[test]
    fn food_adds_ticks_and_clears() {
        let t = add_item("", FOOD_START, "Lunch", "Soup");
        let t = add_item(&t, FOOD_START, "Breakfast", "Oats");
        let t = add_item(&t, FOOD_START, "Lunch", "soup"); // there already
        let g = parse_groceries(&t);
        assert_eq!(g.iter().map(|g| (g.aisle.as_str(), g.text.as_str(), g.done)).collect::<Vec<_>>(), [("Breakfast", "Oats", false), ("Lunch", "Soup", false)]);
        let t = set_box(&t, FOOD_START, "Lunch", "Soup", true);
        assert!(parse_groceries(&t)[1].done);
        assert_eq!(parse_groceries(&drop_food(&t, Some(("Lunch", "Soup")))).len(), 1);
        let hand = format!("{t}## Notes of mine\n\n- keep me\n");
        let cleared = drop_food(&hand, None);
        assert!(cleared.contains("## Snacks") && cleared.contains("- keep me"), "{cleared}");
        assert_eq!(parse_groceries(&cleared).iter().filter(|g| SLOTS.contains(&g.aisle.as_str())).count(), 0);
        assert!(slot("cupboard").is_ok());
        assert!(slot("lunch").is_ok() && slot("Supper").is_err());
    }

    #[test]
    fn bought_things_go_into_the_kitchen_and_back() {
        let food = "# What I have\n\nmine\n\n## Breakfast\n\n- [ ] Oats\n\n## Cupboard\n\n- [x] Rice\n- [ ] Salt\n\n## Notes\n\n- keep me\n";
        let bought: Vec<Grocery> = ["oats", "rice", "Soap", "Salt", "soap"].iter().map(|t| Grocery { aisle: "Other".into(), text: t.to_string(), done: true }).collect();
        let (t, p) = put_in(food, &bought);
        assert_eq!((p.new.as_slice(), p.again.as_slice()), (["Soap".to_string()].as_slice(), ["rice".to_string()].as_slice()));
        assert_eq!(t, food.replace("- [x] Rice\n- [ ] Salt\n", "- [ ] Rice\n- [ ] Salt\n- [ ] Soap\n"));
        assert_eq!(put_back(&t, &p), food);
        assert_eq!(put_in(&t, &bought).0, t, "a second press doubles nothing");
        let (t, p) = put_in("", &bought[2..3]);
        assert!(t.starts_with("# What I have") && t.contains("## Cupboard\n\n- [ ] Soap\n"), "{t}");
        assert_eq!(parse_groceries(&put_back(&t, &p)).len(), 0);
        assert_eq!(parse_groceries(&drop_food(&t, None)).len(), 0);
    }

    #[test]
    fn the_usual_shop_holds_each_thing_once() {
        let new = |aisle: &str, text: &str| NewGrocery { aisle: aisle.into(), text: text.into() };
        let t = add_usual("", &[new("Dairy + eggs", " Milk "), new("", "Bin bags"), new("Produce", "milk"), new("Produce", " ")]);
        assert_eq!(parse_groceries(&t).iter().map(|g| (g.aisle.as_str(), g.text.as_str(), g.done)).collect::<Vec<_>>(), [("Dairy + eggs", "Milk", false), ("Other", "Bin bags", false)]);
        let less = take_out(&t, &[new("dairy + eggs", "milk"), new("Other", "gone")]).unwrap();
        assert_eq!(parse_groceries(&less).len(), 1);
        assert!(take_out(&less, &[new("Other", "gone")]).is_err());
    }

    #[test]
    fn pasted_bullets_and_numbers_are_not_doubled() {
        assert_eq!((unlist("- eggs"), unlist("2. Mix"), unlist("3) Bake"), unlist("-5 degrees"), unlist("2 eggs"), unlist("1.5 l milk")), ("eggs".into(), "Mix".into(), "Bake".into(), "-5 degrees".into(), "2 eggs".into(), "1.5 l milk".into()));
    }

    #[test]
    fn a_recipe_written_by_hand_loses_nothing_in_the_form() {
        let d = std::env::temp_dir().join(format!("life-os-recipe-hand-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("Bread.md"), "# Bread\n\nTime: overnight\n\n## Ingredients\n\nFor the dough:\n500 g flour\n- Salt\n\n## Method\n\n1. Mix\n200 ml water goes in last\n10) Bake\n").unwrap();
        let r = parse_recipe("Bread", &fs::read_to_string(d.join("Bread.md")).unwrap());
        let lines = |v: Vec<String>| v.join("\n");
        let (i, m) = (lines(r.ingredients.into_iter().map(|i| i.text).collect()), lines(r.method));
        assert_eq!((i.as_str(), m.as_str()), ("For the dough:\n500 g flour\nSalt", "Mix\n200 ml water goes in last\nBake"));
        save_recipe_in(&d, "Bread", "Bread", "", r.time, &i, &m).unwrap();
        let t = fs::read_to_string(d.join("Bread.md")).unwrap();
        for l in ["Time: overnight\n", "- For the dough:\n", "- 500 g flour\n", "2. 200 ml water goes in last\n"] { assert!(t.contains(l), "{l}{t}"); }
        save_recipe_in(&d, "Bread", "Bread", "", Some(90), &i, &m).unwrap();
        assert!(!fs::read_to_string(d.join("Bread.md")).unwrap().contains("overnight"), "a time from the form takes its place");
        assert_eq!((minutes("35 mins"), minutes("35 min."), minutes("1 h"), minutes("")), (Some(35), Some(35), None, None));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn recipes_create_and_read() {
        let d = std::env::temp_dir().join(format!("life-os-wb-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let f = create_recipe_in(&d, "Lemon chicken", "quick, family", Some(35), "Lemons [Produce]\nChicken thighs [Meat + fish]\nSalt", "Heat oven\nRoast").unwrap();
        assert_eq!(f, "Lemon chicken");
        assert!(create_recipe_in(&d, "lemon chicken", "", None, "", "").is_err());
        let r = &read_recipes_in(&d).unwrap()[0];
        assert_eq!((r.name.as_str(), r.time, r.tags.len()), ("Lemon chicken", Some(35), 2));
        assert_eq!(r.ingredients[0], Ingredient { text: "Lemons".into(), aisle: "Produce".into() });
        assert_eq!(r.ingredients[2].aisle, "Other");
        assert_eq!(r.method, ["Heat oven", "Roast"]);
        let p = d.join("Lemon chicken.md");
        assert!(r.mtime > 0 && check_since(&p, Some(r.mtime)).is_ok());
        assert!(check_since(&p, Some(r.mtime - 5)).is_err(), "the phone saved it after the form was opened");
        // a typed name cannot leave the folder
        let f = create_recipe_in(&d, "../../evil", "", None, "", "").unwrap();
        assert!(d.join(format!("{f}.md")).exists() && !f.contains(['/', '\\']));
        assert!(create_recipe_in(&d, "..", "", None, "", "").is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_heading_that_stands_twice_is_one_section() {
        let t = "# Groceries\n\n## Produce\n\n- [ ] Lemons\n\n## Bakery\n\n- [ ] Bread\n\n## produce\n\n- [ ] Apples\n";
        let ticked = set_box(t, GROC_START, "produce", "Apples", true);
        assert_eq!(ticked, t.replace("[ ] Apples", "[x] Apples"));
        assert_eq!(add_grocery(&ticked, "Produce", "apples"), t);
        assert!(remove_from(t, "Produce", "Bread").is_err());
        assert_eq!(remove_from(t, "Produce", "Apples").unwrap(), t.replace("- [ ] Apples\n", ""));
    }

    #[test]
    fn groceries_add_tick_clear() {
        let t = add_grocery("", "Produce", "Lemons");
        let t = add_grocery(&t, "Dairy + eggs", "Milk");
        let t = add_grocery(&t, "Produce", "Apples");
        let t = add_grocery(&t, "Produce", "lemons"); // duplicate
        assert_eq!(parse_groceries(&t).len(), 3);
        let t = t.replacen("## Dairy + eggs", "my note\n\n## Dairy + eggs", 1);
        let t = set_box(&t, GROC_START, "Produce", "Lemons", true);
        let t = set_box(&t, GROC_START, "Dairy + eggs", "Milk", true);
        assert_eq!(parse_groceries(&t).iter().filter(|g| g.done).count(), 2);
        let t = add_grocery(&t, "Produce", "Lemons"); // ticked, then wanted again: open
        assert!(!parse_groceries(&t).iter().find(|g| g.text == "Lemons").unwrap().done);
        let t = clear_ticked(&t);
        let g = parse_groceries(&t);
        assert_eq!(g.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["Lemons", "Apples"]);
        assert!(t.contains("my note"));
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, x) = (g.word(), g.word());
    let (a, b) = (clean(&w), clean(&x));
    let s = g.run("parse_selfcare", || parse_selfcare(t));
    let first = s.and_then(|s| s.routines.first().map(|r| r.name.clone())).unwrap_or(a.clone());
    g.run("day_ticks", || drop(day_ticks(t)));
    g.edit("add_to", t, 0, || Ok(add_to(t, SELF_START, &a, Some("- new"), None)));
    g.edit("remove_from", t, 1, || remove_from(t, &first, &b));
    g.edit("rename_in", t, 1, || rename_in(t, &first, &b, "New"));
    g.edit("move_in", t, 0, || move_in(t, &first, &b, None));
    g.edit("set_box", t, 1, || Ok(set_box(t, SELF_START, &a, &b, true)));
    g.edit("set_away", t, 0, || set_away(t, &a, true));
    g.run("drop_food", || { drop_food(t, None); drop_food(t, Some(("Dinner", &b))); });
    g.run("parse_recipe", || drop(parse_recipe("a", t)));
    g.run("recipe_text", || drop(recipe_text(&w, &x, Some(u32::MAX), t, t)));
    g.run("ingredient", || { ingredient(&w); minutes(&w); thing_key(&w); unlist(&w); });
    let all = g.run("parse_groceries", || parse_groceries(t)).unwrap_or_default();
    g.edit("add_grocery", t, 0, || Ok(add_grocery(t, &a, &b)));
    g.run("put_on", || drop(put_on(t, t, t, &[(a.clone(), b.clone()), (String::new(), "Milk".into())])));
    g.run("clear_ticked", || drop(clear_ticked(t)));
    let some: Vec<Grocery> = all.into_iter().take(20).collect();
    let put = g.run("put_in", || put_in(t, &some));
    if let Some((new, away)) = put { g.run("put_back", || drop(put_back(&new, &away))); }
    g.edit("add_usual", t, 0, || Ok(add_usual(t, &[NewGrocery { aisle: a.clone(), text: b.clone() }])));
}
