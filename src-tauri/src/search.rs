//! Search over the user's data: every .md file under the Life OS folder, line by line.
//! A hit carries the page that shows the file, so a click opens it.

use crate::ask::folded;
use crate::notes::root;
use serde::Serialize;
use std::{collections::HashMap, fs, path::{Path, PathBuf}, sync::Mutex, time::SystemTime};

/// Where each file shows up. First match wins; a trailing `/` matches a folder. Add a row per new area.
const ROUTES: &[(&str, &str)] = &[
    ("goals.md", "/"),
    ("todo.md", "/plan/todo"),
    ("habits.md", "/overview/habits"),
    ("today/", "/"),
    ("gym/", "/fitness"),
    ("focus.md", "/plan/focus"),
    ("clock.md", "/plan/clock"),
    ("year/", "/calendar/year"),
    ("inbox.md", "/plan/todo"),
    ("projects/", "/plan/projects"),
    ("work/", "/plan/projects"),
    ("self-care.md", "/wellbeing/self-care"),
    ("meals/aisles.md", "/wellbeing/meals"),
    ("meals/usual.md", "/wellbeing/meals"),
    ("meals/", "/wellbeing/meals"),
    ("groceries.md", "/wellbeing/meals"),
    ("shopping.md", "/shopping"),
    ("journal/", "/journal"),
    ("notes/", "/notes"),
    ("brain-dump/", "/plan/dump"),
    ("sections/", "/own"),
    ("reset/", "/journal/reset"),
    ("reset.md", "/journal/reset"),
    ("money/", "/money"),
    ("cleaning.md", "/wellbeing/self-care"),
    ("people.md", "/people"),
    ("papers.md", "/photos/albums/documents"),
    ("people/", "/people"),
    ("trips/", "/travel"),
    ("lists/", "/notes/lists"),
    ("media/watch.md", "/media/watch"),
    ("media/games.md", "/games"),
    ("media/reading.md", "/media/read"),
    ("reading.md", "/media/read"), // the old place
    ("media/watched.md", "/media/watch"),
    ("media/played.md", "/games"),
    ("media/read.md", "/media/read"),
    ("media/music.md", "/media/music"),
    ("media/playlists/", "/media/music"),
    ("media/", "/media/watch"), // progress, channels and their videos, For you
    ("phone-inbox.md", if crate::link::ON { "/settings" } else { "/" }),
    ("pc/", "/pc/apps"),
    ("learning/", "/learning"),
    ("learning.md", "/learning"),
];

const MAX_HITS: usize = 60;
/// Lines of one file when there are too many hits.
const FEW: usize = 4;
const MAX_BYTES: u64 = 2_000_000;

#[derive(Serialize, Debug, PartialEq)]
pub struct Hit {
    pub file: String,
    pub line: usize,
    pub text: String,
    pub route: String,
}

fn route_of(file: &str) -> &'static str {
    let f = file.to_lowercase();
    ROUTES.iter().find(|(k, _)| if k.ends_with('/') { f.starts_with(k) } else { f == *k }).map_or("/", |r| r.1)
}

/// Opens the note, day, person, trip or tab itself, not only its page. The `/` before the `?` keeps it under its page for the
/// switches that hide pages. A note or a list that was put away opens the line where it can come back; the rest has only its page.
pub(crate) fn opens(file: &str, text: &str, line: &str) -> String {
    let route = route_of(file);
    let (top, name) = (file.split('/').next().unwrap_or(""), file.rsplit('/').next().unwrap_or("").trim_end_matches(".md"));
    let plain = |what: &str| what.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>();
    if top == crate::sections::DIR { return format!("{route}/{}", plain(name)); } // each is a page, also one that was put away
    let lesson;
    let (key, what) = match top {
        "notes" | "lists" if file.split('/').count() > 2 => ("away", file),
        _ if file.split('/').count() > 2 => return route.into(),
        "notes" => ("note", name),
        "lists" => ("list", file),
        "journal" => ("day", name),
        "trips" => ("trip", file),
        "people" => ("person", text.lines().find_map(|l| l.strip_prefix("# ")).unwrap_or(name).trim()),
        "todo.md" => ("tab", if line.trim_start().to_lowercase().starts_with("- [x]") { "done" } else { "open" }),
        "shopping.md" => match crate::shopping::album_of(text, line) { Some(a) => ("album", a), None => return route.into() },
        "people.md" => ("person", bare(line).split(" · ").next().unwrap_or("").trim()),
        "learning" => match crate::learning::own::key_at(text, name, line) { Some(k) => { lesson = k; ("lesson", lesson.as_str()) } None => return route.into() },
        _ => return route.into(),
    };
    format!("{route}/?{key}={}", plain(what))
}

/// A line without its Markdown marks: `- [ ] Buy shoes` reads `Buy shoes`.
pub(crate) fn bare(line: &str) -> &str {
    let l = line.trim();
    if l.starts_with('#') { return l.trim_start_matches('#').trim_start(); }
    let Some(l) = l.strip_prefix("- ") else { return l };
    ["[ ] ", "[x] ", "[X] "].iter().find_map(|b| l.strip_prefix(b)).unwrap_or(l)
}

const LONG: usize = 160;
/// At most 160 letters of a line, with the words that were searched in them: a dictated paragraph is one very long line.
pub(crate) fn cut(line: &str, q: &str) -> String {
    let c: Vec<char> = line.chars().collect();
    if c.len() <= LONG { return line.into(); }
    let first = q.split_whitespace().next().unwrap_or(q);
    let f = folded(line); // one letter for one letter, so a place in it is a place in the line
    let at = f.find(q).or_else(|| f.find(first)).map_or(0, |b| f[..b].chars().count());
    let mut from = if at + q.chars().count() <= LONG { 0 } else { at.saturating_sub(40).min(c.len() - LONG) };
    if from > 0 { from = (from..at.min(from + 25)).find(|&i| c[i].is_whitespace()).map_or(from, |i| i + 1); } // starts with a whole word
    c[from..].iter().take(LONG).collect()
}

/// Every .md file under `dir`, with when it last changed.
pub(crate) fn files(dir: &Path, out: &mut Vec<(SystemTime, u64, PathBuf)>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if crate::notes::hidden(&e.file_name().to_string_lossy()) { continue; } // private, and the app's own
        let Ok(t) = e.file_type() else { continue };
        if t.is_dir() { files(&p, out); continue; }
        let Ok(m) = e.metadata() else { continue };
        if p.extension().is_none_or(|x| !x.eq_ignore_ascii_case("md")) || m.len() > MAX_BYTES { continue; }
        out.push((m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len(), p));
    }
}

/// The text of each file as it is and as it is compared, kept in memory: a search runs with every letter typed, and only a
/// file that changed is read again.
pub(crate) type Texts = HashMap<PathBuf, (SystemTime, u64, String, String)>;

/// Newest files first, so today's lines win over old days when the hits run out. A file with the words in its name goes
/// before them. A line needs all the words, in any order; accents and capitals do not count.
pub(crate) fn search_in(base: &Path, query: &str, texts: &mut Texts) -> Vec<Hit> {
    let q = folded(query.trim());
    if q.is_empty() { return vec![]; }
    let words: Vec<&str> = q.split_whitespace().collect();
    let mut found = vec![];
    files(base, &mut found);
    let rel = |p: &Path| p.strip_prefix(base).unwrap_or(p).to_string_lossy().replace('\\', "/");
    let named = |p: &Path| { let n = folded(&rel(p)); let n = n.rsplit('/').next().unwrap_or(""); words.iter().all(|w| n.trim_end_matches(".md").contains(w)) };
    found.sort_by_cached_key(|f| (!named(&f.2), std::cmp::Reverse(f.0), f.2.clone()));
    let (mut out, mut many) = (vec![], 0);
    for (at, len, p) in &found {
        let file = rel(p);
        // Old week plans and the old closet, which no page shows, and the calendar: its files hold rules and ids, and its events have their own pages.
        // The big goals and the vision board have no page any more: an open goal is found as its project.
        if file.starts_with("meals/plan-") || file == "closet.md" || file.starts_with("calendar/") || file.starts_with("goals/") || file == "vision.md" { continue; }
        // A tool of Make is found by its name. What it says and what it keeps stays in its folder.
        if let Some(rest) = file.strip_prefix("tools/") {
            if let Some(name) = rest.strip_suffix("/about.md").filter(|n| { let n = folded(n); words.iter().all(|w| n.contains(w)) }) {
                many += 1;
                out.push(vec![Hit { file: file.clone(), line: 1, text: name.into(), route: format!("/jarvis?tool={}", crate::make::open::enc(name)) }]);
            }
            continue;
        }
        if texts.get(p).is_none_or(|t| (t.0, t.1) != (*at, *len)) {
            let Ok(t) = fs::read_to_string(p) else { continue }; // shortcut: a non-UTF-8 file is skipped, never an error
            let f = folded(&t);
            texts.insert(p.clone(), (*at, *len, t, f));
        }
        let (text, low) = { let t = &texts[p]; (&t.2, &t.3) };
        if !words.iter().all(|w| low.contains(w)) { continue; }
        let (mut here, mut log) = (vec![], false);
        for (i, (l, f)) in text.lines().zip(low.lines()).enumerate() {
            if l.starts_with("## ") { log = file.starts_with("today/") && crate::plan::is_log(l); }
            if log { continue; } // a to-do that was ticked, or a recipe that was cooked: it is found where it stands
            if l.starts_with(crate::goals::FROM) { continue; } // says for the app alone where a project came from
            if !words.iter().all(|w| f.contains(w)) || crate::media::book_line(&file, l) { continue; }
            let plain = bare(l);
            let shown = if words.iter().all(|w| folded(plain).contains(w)) { plain } else { l.trim() }; // someone looks for the marks themselves
            let masked = file.starts_with("money/").then(|| crate::money::mask(shown));
            let shown = masked.as_deref().unwrap_or(shown); // an account shows its last 3 digits
            here.push(Hit { file: file.clone(), line: i + 1, text: cut(shown, &q), route: opens(&file, text, l) });
            if here.len() == MAX_HITS { break; }
        }
        if here.is_empty() { continue; } // its words stand in different lines
        many += here.len();
        out.push(here);
        if out.len() > MAX_HITS { break; }
    }
    let there: std::collections::HashSet<&PathBuf> = found.iter().map(|f| &f.2).collect();
    texts.retain(|p, _| there.contains(p));
    // Too much for the list: some of each file, so one long file does not hide the others.
    let each = if many > MAX_HITS { FEW } else { MAX_HITS };
    out.into_iter().flat_map(|h| h.into_iter().take(each)).take(MAX_HITS).collect()
}

#[tauri::command(async)]
pub fn search_data(query: String) -> Vec<Hit> {
    static TEXTS: Mutex<Option<Texts>> = Mutex::new(None);
    search_in(&root(), &query, TEXTS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new folder for each run: a process number can come back.
    fn tmp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("life-os-search-{name}-{}", SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()))
    }

    /// Search, and Jarvis, who searches with it: an album named the clip until it was hidden.
    #[test]
    fn a_hidden_thing_is_not_found() {
        use crate::hide::{shift, tests::{home, job, CLIP, PHOTO, SHOT}, Job};
        let h = home("search");
        let base = h.albums.ancestors().nth(2).unwrap().to_path_buf();
        let mut t = Texts::new();
        assert_eq!(search_in(&base, "secret", &mut t).len(), 4, "the cover and three lines");
        shift(&h, job(true, &[PHOTO, CLIP, SHOT])).unwrap();
        assert!(search_in(&base, "secret", &mut t).is_empty());
        // And a private album is not found by its own name.
        assert!(!search_in(&base, "sea", &mut t).is_empty());
        shift(&h, Job { album: Some((h.albums.join("Sea.md"), h.private_albums().join("Sea.md"))), ..job(true, &[]) }).unwrap();
        assert!(search_in(&base, "sea", &mut t).is_empty());
    }

    #[test]
    fn finds_lines_in_nested_files_with_routes() {
        let d = tmp("lines");
        let mut t = Texts::new();
        for dir in ["projects/archive", "goals", "today"] { fs::create_dir_all(d.join(dir)).unwrap(); }
        fs::write(d.join("projects/archive/Run.md"), "# Run\n- [ ] Buy SHOES\n\nFrom: goals/Run shoes.md\n").unwrap(); // the line of the app is no hit
        // The big goals and the vision board of before have no page: their files stay and are not searched.
        fs::write(d.join("goals/Run.md"), "# Run\n- [ ] Buy shoes\n").unwrap();
        fs::write(d.join("vision.md"), "- Red shoes\n").unwrap();
        fs::write(d.join("today/2026-12-19.md"), "- [ ] shoes back\n\n## Done\n\n- Buy shoes\n\n## Notes\n").unwrap(); // the ticked one is found where it stands
        fs::write(d.join("notes.md"), "shoes\n").unwrap();
        fs::write(d.join("skip.txt"), "shoes\n").unwrap();
        fs::create_dir_all(d.join("meals")).unwrap();
        fs::write(d.join("meals/plan-2026-12-14.md"), "- Dinner: shoes\n").unwrap(); // an old week plan is not searched
        fs::create_dir_all(d.join("calendar")).unwrap();
        fs::write(d.join("calendar/Demo.md"), "## Buy shoes\n- when: 2026-12-14\n").unwrap();
        fs::write(d.join("closet.md"), "## Items\n\n- Black shoes [Shoes]\n").unwrap(); // no page shows it
        // The Health book is private: no word of it shows, and the other files still do.
        fs::create_dir_all(d.join("_health")).unwrap();
        for f in ["health.md", "health-LAPTOP.md"] { fs::write(d.join("_health").join(f), "## Conditions\n\n- shoes allergy\n- Asthma\n").unwrap(); }
        assert!(search_in(&d, "asthma", &mut t).is_empty() && search_in(&d, "conditions", &mut t).is_empty());
        // Newest first: the day file, then notes, then the old project.
        let age = |f: &str, days: u64| fs::File::options().write(true).open(d.join(f)).unwrap()
            .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(days * 86_400)).unwrap();
        age("projects/archive/Run.md", 300);
        age("notes.md", 5);
        let h = search_in(&d, " Shoes ", &mut t);
        let got: Vec<_> = h.iter().map(|h| (h.file.as_str(), h.line, h.route.as_str())).collect();
        assert_eq!(got, [("today/2026-12-19.md", 1, "/"), ("notes.md", 1, "/"), ("projects/archive/Run.md", 2, "/plan/projects")]);
        assert_eq!(h[2].text, "Buy SHOES");
        assert_eq!(search_in(&d, "- [ ] buy", &mut t)[0].text, "- [ ] Buy SHOES");
        assert!(search_in(&d, "  ", &mut t).is_empty());
        fs::write(d.join("aa-long.md"), "x".repeat(300) + " shoes").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert!(search_in(&d, "shoes", &mut t)[0].text.ends_with("x shoes"), "the words are in the part that shows");
        for i in 0..100 { fs::write(d.join(format!("m{i}.md")), "shoes\n").unwrap(); }
        let h = search_in(&d, "shoes", &mut t);
        assert_eq!(h.len(), MAX_HITS);
        assert!(h.iter().all(|h| h.file.starts_with('m')), "the 100 new files fill the hits");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn private_names_are_never_found() {
        let d = tmp("private");
        for f in ["_private", "notes", ".obsidian"] { fs::create_dir_all(d.join(f)).unwrap(); }
        for f in ["_private/a.md", "notes/_secret.md", ".obsidian/b.md", "notes/open.md"] { fs::write(d.join(f), "shoes\n").unwrap(); }
        assert_eq!(search_in(&d, "shoes", &mut Texts::new()).iter().map(|h| h.file.as_str()).collect::<Vec<_>>(), ["notes/open.md"]);
    }

    #[test]
    fn a_made_tool_is_found_by_its_name_only() {
        let d = tmp("tools");
        fs::create_dir_all(d.join("tools/Tea & egg timer/versions")).unwrap();
        fs::write(d.join("tools/Tea & egg timer/about.md"), "# Tea & egg timer\n\n- version: 1\n\n## Version 1\n- wish: shoes\n").unwrap();
        fs::write(d.join("tools/Tea & egg timer/notes.md"), "shoes\n").unwrap();
        let mut t = Texts::new();
        assert!(search_in(&d, "shoes", &mut t).is_empty() && search_in(&d, "version", &mut t).is_empty());
        let h = search_in(&d, "timer egg", &mut t);
        assert_eq!(h.iter().map(|h| (h.text.as_str(), h.route.as_str())).collect::<Vec<_>>(), [("Tea & egg timer", "/jarvis?tool=Tea%20%26%20egg%20timer")]);
    }

    #[test]
    fn a_money_line_shows_no_whole_account_number() {
        let d = tmp("money");
        for f in ["money", "notes"] { fs::create_dir_all(d.join(f)).unwrap(); fs::write(d.join(f).join("2026-12.md"), "- 2026-12-01 · -5.00 · TFR 12345678 lamp\n").unwrap(); }
        let mut t = Texts::new();
        for q in ["lamp", "12345678"] {
            let h = search_in(&d, q, &mut t);
            let text = |f: &str| h.iter().find(|h| h.file.starts_with(f)).unwrap().text.clone();
            assert_eq!((text("money"), text("notes")), ("2026-12-01 · -5.00 · TFR …678 lamp".into(), "2026-12-01 · -5.00 · TFR 12345678 lamp".into()), "{q}");
        }
    }

    #[test]
    fn three_hundred_notes_words_in_any_order_and_no_accents() {
        let d = tmp("many");
        fs::create_dir_all(d.join("notes")).unwrap();
        for i in 0..300 { fs::write(d.join(format!("notes/Note {i}.md")), format!("# Note {i}\n\nPlain words number {i}, tea and coffee.\nTea again.\n")).unwrap(); }
        fs::write(d.join("notes/Long.md"), format!("# Long\n\n{}\n", "tea every day\n".repeat(500))).unwrap();
        fs::write(d.join("notes/Gift ideas.md"), "# Gift ideas\n\nMum: a scarf from S\u{e3}o Jorge\nDad: a book\n").unwrap();
        fs::write(d.join("notes/Tea.md"), "# Tea\n\nEarl Grey\n").unwrap();
        let mut t = Texts::new();
        let mut find = |q: &str| search_in(&d, q, &mut t);
        let h = find("sao mum");
        assert_eq!((h.len(), h[0].text.as_str(), h[0].route.as_str()), (1, "Mum: a scarf from S\u{e3}o Jorge", "/notes/?note=Gift%20ideas"));
        assert_eq!(find("number 217,").len(), 1);
        let h = find("tea");
        assert_eq!((h.len(), h[0].file.as_str()), (MAX_HITS, "notes/Tea.md"), "the note with that name comes first");
        assert!(h.iter().filter(|h| h.file == "notes/Long.md").count() <= FEW, "one long note leaves room for the others");
        fs::write(d.join("notes/Tea.md"), "# Tea\n\nOnly rooibos now\n").unwrap();
        assert_eq!(find("rooibos").len(), 1, "a changed file is read again");
        fs::remove_file(d.join("notes/Tea.md")).unwrap();
        assert!(find("rooibos").is_empty());
    }

    #[test]
    fn a_hit_opens_its_own_note_day_person_or_trip() {
        let o = |f: &str, l: &str| opens(f, "# Maya \u{b7} x\n", l);
        assert_eq!(o("journal/2026-12-23.md", ""), "/journal/?day=2026-12-23");
        assert_eq!(o("trips/Lisbon.md", ""), "/travel/?trip=trips%2FLisbon.md");
        assert_eq!(o("people.md", "- Sam \u{b7} Friend"), "/people/?person=Sam");
        assert_eq!(opens("learning/Maths.md", "# Maths\n\nId: my_m\n\n## A\nId: a\n\nslope\n\n## B\nId: b\n\n ## tide\n", " ## tide"), "/learning/?lesson=my_m%23b");
        assert_eq!(opens("people/Maya.md", "# Maya\n\ntea", ""), "/people/?person=Maya");
        assert_eq!(o("notes/archive/Old.md", ""), "/notes/?away=notes%2Farchive%2FOld.md");
        assert_eq!((o("lists/Films.md", ""), o("projects/archive/Run.md", "")), ("/notes/lists/?list=lists%2FFilms.md".into(), "/plan/projects".into()));
        assert_eq!((o("todo.md", "- [ ] Milk"), o("todo.md", "- [x] Milk")), ("/plan/todo/?tab=open".into(), "/plan/todo/?tab=done".into()));
        let long = format!("{} the green lamp stands there {}", "word ".repeat(80), "and so on ".repeat(40));
        let c = cut(&long, "green lamp");
        assert!(c.contains("green lamp") && c.starts_with("word") && c.chars().count() == LONG, "{c}");
    }

    #[test]
    fn routes() {
        assert_eq!(route_of("todo.md"), "/plan/todo");
        assert_eq!(route_of("Gym/a.md"), "/fitness");
        assert_eq!(route_of("x/todo.md"), "/");
        let list = "# Shopping\n\n- [ ] Lamp\n\n## Home & garden\n\n- [ ] Rug\n";
        assert_eq!((opens("shopping.md", list, "- [ ] Rug"), opens("shopping.md", list, "- [ ] Lamp")), ("/shopping/?album=Home%20%26%20garden".into(), "/shopping".into()));
        for (f, to) in [("goals.md", "/"), ("groceries.md", "/wellbeing/meals"), ("meals/usual.md", "/wellbeing/meals"), ("meals/recipes.md", "/wellbeing/meals"), ("media/read.md", "/media/read"), ("media/played.md", "/games"), ("media/music.md", "/media/music"), ("media/playlists/Run.md", "/media/music"), ("media/channels/UC1.md", "/media/watch"), ("pc/apps.md", "/pc/apps")] { assert_eq!(route_of(f), to); }
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, x) = (g.word(), g.word());
    let (_, raw) = g.line(t);
    g.run("opens", || for f in ["people.md", "journal/2026-12-20.md", "learning/a.md", "shopping.md", "todo.md", "calendar/a.md", "money/2026-12.md"] { opens(f, t, &raw); });
    g.run("cut", || { cut(&raw, &w.to_lowercase()); cut(&w, &x); cut(t, &w); bare(&w); });
}
