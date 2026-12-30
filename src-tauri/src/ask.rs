//! Ask your notes: a question in, the lines of the user's own files that answer it out, best first.
//! All in memory and on this computer: no network, no model, nothing is written, no question is kept.
//! A line scores by how much of the question it holds. Rare words, names and headings weigh more; a neighbour line helps a little.

use crate::notes::{item, root, todo_line, unesc};
use chrono::{DateTime, Datelike, Days, Local, NaiveDate, Weekday};
use serde::Serialize;
use std::{collections::{HashMap, HashSet}, fs, path::Path, sync::Mutex, time::SystemTime};

// ---- What is read ----

/// `at` with a trailing `/` is a folder and its archive. `rows`: every line is its own thing, so the line above says nothing about it.
struct Source { at: &'static str, name: &'static str, words: &'static str, route: &'static str, rows: bool }
const fn src(at: &'static str, name: &'static str, words: &'static str, route: &'static str, rows: bool) -> Source { Source { at, name, words, route, rows } }
/// Only these. Never photos, never settings.
static SOURCES: &[Source] = &[
    src("journal/", "Journal", "journal diary diario", "/journal", false),
    src("notes/", "Notes", "note nota", "/notes", false),
    src("brain-dump/", "Brain dump", "brain dump mind", "/plan/dump", false),
    src("lists/", "Lists", "list lista", "/notes/lists", true),
    src("sections/", "Sections", "section page seccao", "/own", true),
    src("people.md", "People", "birthdays birthday person pessoa", "/people", true),
    src("people/", "People", "birthdays birthday person pessoa", "/people", false),
    src("papers.md", "Papers", "paper passport document documento papel", "/photos/albums/documents", true),
    src("projects/", "Projects", "project goal step task projeto meta", "/plan/projects", false), // the big goals of before are projects
    src("trips/", "Travel", "trip travel viagem", "/travel", false),
    src("todo.md", "To-do", "todo task tarefa", "/plan/todo", true),
    src("inbox.md", "To-do", "todo task tarefa", "/plan/todo", true),
    src("today/", "Overview", "today todo task tarefa", "/", true),
    src("media/watched.md", "Watched", "watch film series", "/media/watch", true),
    src("media/read.md", "Read", "read manga comic", "/media/read", true),
    src("media/played.md", "Played", "play game jogo", "/games", true),
    src("money/", "Money", "money dinheiro", "/money", true),
];
static LEARNING: Source = src("learning", "Learning", "learn study lesson course aula", "/learning", true);
const MAX_BYTES: u64 = 2_000_000;

struct Word { w: String, s: String }
struct Unit { line: usize, text: String, words: Vec<Word>, head: Vec<Word>, date: Option<NaiveDate>, born: Option<NaiveDate>, done: Option<bool>, find: String }
struct Doc { file: String, src: &'static Source, title: String, heads: Vec<Word>, units: Vec<Unit>, edited: NaiveDate, archived: bool }

// ---- Words ----

fn fold(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a', 'é' | 'è' | 'ê' | 'ë' => 'e', 'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o', 'ú' | 'ù' | 'û' | 'ü' => 'u', 'ç' => 'c', 'ñ' => 'n', c => c,
    }
}

/// Small letters without accents, one for each letter of `t`, so a place in the one is a place in the other.
pub(crate) fn folded(t: &str) -> String { t.chars().map(|c| fold(c.to_lowercase().next().unwrap_or(c))).collect() }

/// A word without its simple English or Portuguese ending.
fn stem(w: &str) -> String {
    if !w.is_ascii() || w.len() < 4 || w.starts_with(|c: char| c.is_ascii_digit()) { return w.into(); }
    let cut = |end: &str, keep: usize| w.strip_suffix(end).filter(|s| s.len() >= keep);
    if let Some(s) = cut("ies", 3) { return format!("{s}i"); } // berries, like berry below
    if let Some(s) = cut("oes", 2) { return format!("{s}ao"); }
    if let Some(s) = cut("ing", 3).or_else(|| cut("ed", 3)) {
        let b = s.as_bytes();
        let twin = b.len() > 3 && b[b.len() - 1] == b[b.len() - 2] && !matches!(b[b.len() - 1], b'l' | b's'); // running, not calling
        return s[..s.len() - twin as usize].into();
    }
    for end in ["amos", "emos", "imos", "aram", "eram", "iram", "ando", "endo", "indo", "ava", "ei", "ou", "ar", "er", "ir", "eu", "iu"] {
        if let Some(s) = cut(end, 4) { return s.into(); }
    }
    let s = if w.ends_with("ss") { w } else { w.strip_suffix('s').unwrap_or(w) };
    if s.len() < 5 { return s.into(); }
    s.strip_suffix('y').map_or_else(|| s.strip_suffix('e').unwrap_or(s).into(), |b| format!("{b}i"))
}

/// Byte ranges of the words in `text`; `Wi-Fi` gives Wi, Fi and the whole.
fn runs(text: &str) -> Vec<(usize, usize)> {
    let (mut out, mut at, mut whole) = (vec![], None::<usize>, None::<usize>);
    let mut end = |a: usize, b: usize, out: &mut Vec<(usize, usize)>, hyphen: bool| {
        out.push((a, b));
        match whole { Some(w) if !hyphen => { out.push((w, b)); whole = None; } None if hyphen => whole = Some(a), _ => {} }
    };
    for (i, c) in text.char_indices() {
        if c.is_alphanumeric() { at.get_or_insert(i); }
        else if let Some(a) = at.take() {
            let next = text[i + c.len_utf8()..].chars().next().is_some_and(char::is_alphanumeric);
            end(a, i, &mut out, c == '-' && next);
        }
    }
    if let Some(a) = at { end(a, text.len(), &mut out, false); }
    out
}

fn word(s: &str) -> Option<Word> {
    let w: String = s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).map(fold).collect();
    if w.chars().count() < 2 && !w.starts_with(|c: char| c.is_ascii_digit()) { return None; } // the s of "Maya's"
    Some(Word { s: stem(&w), w })
}
fn words(text: &str) -> Vec<Word> { runs(text).into_iter().filter_map(|(a, b)| word(&text[a..b])).collect() }

// ---- Files into lines ----

fn iso(s: &str) -> Option<NaiveDate> { NaiveDate::parse_from_str(s, "%Y-%m-%d").ok().filter(crate::notes::real) }
/// Every `2026-12-17` in the text.
fn dates(t: &str) -> impl Iterator<Item = NaiveDate> + '_ {
    t.split(|c: char| !c.is_ascii_digit() && c != '-').filter(|x| x.len() == 10).filter_map(iso)
}

/// A dictated paragraph is one long line: it is read sentence by sentence.
fn sentences(t: &str) -> Vec<&str> {
    if t.len() < 160 { return vec![t]; }
    let (mut out, mut from) = (vec![], 0);
    for (i, _) in t.match_indices([' ']) {
        let s = &t[from..i];
        let last = s.rsplit(' ').next().unwrap_or("");
        if s.len() > 24 && last.ends_with(['.', '!', '?']) && last.len() > 4 { out.push(s); from = i + 1; } // "Dr." ends no sentence
    }
    out.push(&t[from..]);
    out
}

fn parse(file: &str, src: &'static Source, text: &str, edited: NaiveDate) -> Doc {
    let stem = file.rsplit('/').next().unwrap_or(file).trim_end_matches(".md");
    let day = iso(stem);
    let people = file == "people.md";
    let (mut title, mut section) = (String::new(), vec![]);
    let mut units = vec![];
    for (i, raw) in unesc(text.trim_start_matches('\u{feff}')).lines().enumerate() {
        let l = raw.trim();
        if let Some(h) = l.strip_prefix("# ") { if title.is_empty() { title = h.trim().into(); } continue; }
        if l.starts_with('#') { section = words(l); continue; }
        let it = item(l);
        if l.is_empty() || l.starts_with("Pinned:") || l.starts_with(crate::goals::FROM) || (src.rows && it.is_none()) || crate::media::book_line(file, l) { continue; } // a row file explains itself in plain text above the rows
        let (mut t, mut done) = (it.unwrap_or(l).to_string(), None);
        if t.starts_with('[') { if let Some(x) = todo_line(&t) { (t, done) = (x.text, Some(x.done)); } }
        if t.split_once('.').is_some_and(|(n, _)| !n.is_empty() && n.len() < 3 && n.bytes().all(|b| b.is_ascii_digit())) { t = t.split_once('.').unwrap().1.trim().into(); }
        if src.at == "money/" { t = crate::money::mask(&t); }
        if t.is_empty() || (src.at == "today/" && done == Some(false)) { continue; } // an open habit of a past day says nothing
        let own = if people { t.split(" · ").find_map(|s| iso(s.strip_prefix("seen ")?.trim())) } else { dates(&t).max() };
        let born = people.then(|| t.split(" · ").find_map(|s| { let b = s.strip_prefix("born ")?.trim(); iso(b).or_else(|| iso(&format!("2000-{b}"))) })).flatten();
        if let Some((a, d)) = t.rsplit_once(" (") { if d.strip_suffix(')').and_then(iso).is_some() { t = a.into(); } }
        for s in if src.rows { vec![t.as_str()] } else { sentences(&t) } {
            let head = if src.rows { words(t.split(" · ").next().unwrap_or("")) } else { vec![] };
            let mut head = if people || src.at.starts_with("media/") { head } else { vec![] };
            head.extend(section.iter().filter(|w: &&Word| src.at == "lists/" && w.w.len() > 2).map(|w| Word { w: w.w.clone(), s: w.s.clone() }));
            units.push(Unit { line: i + 1, words: words(s), text: s.into(), head, date: own.or(day), born, done, find: String::new() });
        }
    }
    if title.is_empty() { title = stem.into(); }
    let heads = if day.is_some() || (src.rows && src.at != "lists/") { vec![] } else { words(&title) };
    let title = if heads.is_empty() { String::new() } else { title };
    Doc { file: file.into(), src, title, heads, units, edited, archived: file.contains("/archive/") }
}

/// Parsed files by name, with the time and size they had. Lives only in memory; a changed file is read again, a missing one goes.
type Index = HashMap<String, (SystemTime, u64, Doc)>;

fn refresh(base: &Path, ix: &mut Index) {
    let mut seen = HashSet::new();
    for s in SOURCES {
        let paths: Vec<_> = match s.at.strip_suffix('/') {
            None => vec![(s.at.to_string(), fs::metadata(base.join(s.at)))],
            // The folder's own list has the time and size, so no unchanged file is opened.
            Some(d) => [d.to_string(), format!("{d}/archive")].iter().flat_map(|d| fs::read_dir(base.join(d)).into_iter().flatten().flatten()
                .filter_map(|e| Some((e.file_name().into_string().ok().filter(|n| n.ends_with(".md") && !crate::notes::hidden(n))?, e.metadata()))).map(|(n, m)| (format!("{d}/{n}"), m)).collect::<Vec<_>>()).collect(),
        };
        for (file, m) in paths {
            // Of the money folder only the months: `2026-12.md`.
            if s.at == "money/" && iso(&format!("{}-01", file[6..].trim_end_matches(".md"))).is_none() { continue; }
            let Ok(m) = m else { continue };
            let (t, n) = (m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len());
            if n > MAX_BYTES { continue; }
            if ix.get(&file).is_none_or(|(a, b, _)| (*a, *b) != (t, n)) {
                let Ok(text) = fs::read_to_string(base.join(&file)) else { continue }; // shortcut: a locked or non-UTF-8 file is skipped, like in Search
                ix.insert(file.clone(), (t, n, parse(&file, s, &text, DateTime::<Local>::from(t).date_naive())));
            }
            seen.insert(file);
        }
    }
    ix.retain(|f, _| seen.contains(f) || f == LEARNING.at);
}

/// Lesson titles, one line each, read again only when a study file changed.
fn refresh_learning(ix: &mut Index) {
    let (t, n) = crate::learning::stamp();
    if ix.get(LEARNING.at).is_some_and(|(a, b, _)| (*a, *b) == (t, n)) { return; }
    let units = crate::learning::learning_index().map(|i| i.courses).unwrap_or_default().into_iter().flat_map(|c| {
        let name = c.name;
        c.lessons.into_iter().map(move |l| {
            let text = if l.en == l.title { format!("{name} · {}", l.title) } else { format!("{name} · {} · {}", l.en, l.title) };
            Unit { line: 0, words: words(&text), text, head: vec![], date: None, born: None, done: None, find: l.key }
        })
    }).collect();
    ix.insert(LEARNING.at.into(), (t, n, Doc { file: LEARNING.at.into(), src: &LEARNING, title: String::new(), heads: vec![], units, edited: NaiveDate::MIN, archived: false }));
}

// ---- The question ----

const STOP: &str = "a an the i me my mine we us our you your he him his she her hers it its they them their this that these those \
 what whats who whos whom whose when whens where wheres which how why is are was were be been being am do does did done doing have has had having \
 of to in on at for from by with about as and or but not no if so than then there here up out off into over \
 can could will would should shall may might must much many some any all every ever long old big \
 called call named name names go goes going went gone get gets got happen happened happens tell show know remember find please again time times ago last latest next \
 thing things stuff kind day days date whats im ive did didnt \
 o os as um uma uns umas eu meu minha meus minhas ele ela eles elas dele dela seu sua nos voce \
 que qual quais quem quando onde como porque quanto quantos quanta quantas \
 e ou mas de do da dos das no na nas em para pra por com sem ao aos se nao sim ja \
 foi fui era eram esta estao estou sou sao ser estar tem tenho ter tinha vai vou ir fiz fez \
 chama chamam chamava nome vez vezes ultima ultimo proxima proximo sobre isso isto dia dias";
/// Verbs a file may word in another way: they help, but a line without them can still be the answer.
const SOFT: &str = "visit visited see saw seen meet met eat ate eating buy bought need want like likes liked love loves favourite favorite talk talked speak spoke take took \
 make made use used work works live lives write wrote written say said think thought feel felt watch watched read play played start started finish finished \
 give gave put keep kept come came leave left change changed new good best first film films movie movies book books game games trip people person note notes list journal \
 ver vi comi comer comprei comprar gosta gosto preciso quero disse fazer ler li joguei assisti visitei viajei filme livro jogo viagem";
const MONEY: &str = "spent spend spending paid pay cost costs gastei gasto gastar paguei pagar pago custou custa";
/// A line with one of these is a plan, so it is not the last time something happened.
const PLAN: &str = "need needs should must tomorrow remember plan preciso amanha marcar";
const SAME: &[&str] = &[
    "mum mom mother mae mama", "dad father pai", "sister irma", "brother irmao", "birthday born aniversario nasceu", "film movie filme", "book livro", "game jogo",
    "see saw seen met meet visit visited", "doctor dr medico gp", "password passcode senha", "phone mobile telefone", "gift present presente prenda", "trip travel viagem",
    "eat ate", "buy bought comprei comprar", "flat apartment apartamento", "watch watched assisti", "read ler li",
];
const MONTHS: [&str; 24] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december",
    "janeiro", "fevereiro", "marco", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];
const WEEKDAYS: [&str; 14] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday", "segunda", "terca", "quarta", "quinta", "sexta", "sabado", "domingo"];

fn has(list: &str, w: &str) -> bool { list.split_whitespace().any(|x| x == w) }

#[derive(Debug, PartialEq, Clone, Copy)]
enum When { Span(NaiveDate, NaiveDate), Month(u32), Day(u32, u32) }
impl When {
    fn holds(&self, d: NaiveDate) -> bool {
        match *self { When::Span(a, b) => a <= d && d <= b, When::Month(m) => d.month() == m, When::Day(m, n) => d.month() == m && d.day() == n }
    }
}
#[derive(Debug, PartialEq, Clone, Copy)]
enum Order { Best, Last, First, Next }

struct Term { w: String, s: String, same: Vec<Word>, soft: bool, date: bool }
struct Query { terms: Vec<Term>, range: Option<When>, order: Order, when: bool, money: bool, born: bool }

/// The time a question names, such as `last week`, `in March` or `on 12 May 2025`. Words that are only about time are blanked.
fn time_of(w: &mut [String], today: NaiveDate) -> Option<When> {
    let year = |y: i32| When::Span(NaiveDate::from_ymd_opt(y, 1, 1).unwrap(), NaiveDate::from_ymd_opt(y, 12, 31).unwrap());
    let month = |y: i32, m: u32| {
        let a = NaiveDate::from_ymd_opt(y, m, 1).unwrap();
        When::Span(a, a.checked_add_months(chrono::Months::new(1)).unwrap() - Days::new(1))
    };
    let num = |s: &str| s.trim_end_matches(|c: char| c.is_ascii_alphabetic()).parse::<u32>().ok();
    for i in 0..w.len() {
        let (prev, next) = (if i > 0 { w[i - 1].clone() } else { String::new() }, w.get(i + 1).cloned().unwrap_or_default());
        let step = if has("last past ultima ultimo passada passado", &prev) || has("passada passado", &next) { -1 }
            else if has("next proxima proximo", &prev) || has("next proxima proximo", &next) { 1 }
            else if has("this esta este nesta neste", &prev) { 0 } else { 9 };
        let word = w[i].clone();
        let got = match word.as_str() {
            "today" | "hoje" | "tonight" => Some(When::Span(today, today)),
            "yesterday" | "ontem" => Some(When::Span(today - Days::new(1), today - Days::new(1))),
            "week" | "semana" if step != 9 => {
                let a = today.week(Weekday::Mon).first_day() + chrono::Duration::weeks(step);
                Some(When::Span(a, a + Days::new(6)))
            }
            "month" | "mes" if step != 9 => { let n = today.year() * 12 + today.month0() as i32 + step as i32; Some(month(n.div_euclid(12), n.rem_euclid(12) as u32 + 1)) }
            "year" | "ano" if step != 9 => Some(year(today.year() + step as i32)),
            _ => None,
        };
        if got.is_some() { w[i].clear(); if step != 9 && step != 0 && i > 0 && has("last past next ultima ultimo proxima proximo", &prev) { w[i - 1].clear(); } return got; }
        if let Some(k) = WEEKDAYS.iter().position(|d| *d == word) {
            if k >= 7 && !has("na no nesta neste ultima ultimo proxima proximo", &prev) { continue; } // "segunda" is also "second"
            let back = (today.weekday().num_days_from_monday() as i64 - k as i64 % 7).rem_euclid(7);
            let d = if step == 1 { today + chrono::Duration::days(7 - back) } else { today - chrono::Duration::days(if step == -1 && back == 0 { 7 } else { back }) };
            if step != 9 && i > 0 { w[i - 1].clear(); }
            return Some(When::Span(d, d));
        }
        // A month needs a sign that it is one: "may I", "Marco's phone".
        let (before, after) = (num(&prev).filter(|n| (1..=31).contains(n)), num(&next));
        let of = if has("de of", &prev) && i > 1 { num(&w[i - 2]).filter(|n| (1..=31).contains(n)) } else { None };
        if let Some(k) = MONTHS.iter().position(|m| *m == word).filter(|_| before.or(after).or(of).is_some() || has("in last next since until em this early late", &prev)) {
            let m = k as u32 % 12 + 1;
            let y = [after, w.get(i + 2).and_then(|x| num(x)), w.get(i + 3).and_then(|x| num(x))].into_iter().flatten().find(|n| (1900..2200).contains(n));
            let d = before.or(of).or(after.filter(|n| (1..=31).contains(n)));
            for j in i.saturating_sub(2)..(i + 4).min(w.len()) { if j != i && num(&w[j]).is_some() && w[j].starts_with(|c: char| c.is_ascii_digit()) { w[j].clear(); } }
            if step != 9 && i > 0 { w[i - 1].clear(); }
            return Some(match (d, y) {
                (Some(d), Some(y)) => NaiveDate::from_ymd_opt(y as i32, m, d).map_or(month(y as i32, m), |d| When::Span(d, d)),
                (Some(d), None) => When::Day(m, d),
                (None, Some(y)) => month(y as i32, m),
                (None, None) => When::Month(m), // of any year: the newest comes first
            });
        }
        if let Some(y) = word.parse::<i32>().ok().filter(|y| (1900..2200).contains(y) && has("in em since of de", &prev)) { w[i].clear(); return Some(year(y)); }
    }
    None
}

fn query(q: &str, today: NaiveDate) -> Query {
    let all = runs(q);
    // A hyphened word counts once, whole: `Wi-Fi` is wifi.
    let mut w: Vec<String> = all.iter().filter(|(a, b)| !all.iter().any(|(c, d)| (c, d) != (a, b) && c <= a && b <= d)).filter_map(|&(a, b)| word(&q[a..b])).map(|x| x.w).collect();
    let when = w.iter().any(|x| has("when whens quando", x));
    let past = w.iter().any(|x| has("did was foi fui", x));
    let money = w.iter().any(|x| has(MONEY, x));
    let range = time_of(&mut w, today);
    let any = |l: &str| w.iter().any(|x| has(l, x));
    let order = if any("next proxima proximo upcoming") { Order::Next }
        else if any("first primeira primeiro") && (when || any("time vez")) { Order::First }
        else if any("last latest recent recently ultima ultimo ultimamente") || (when && past) { Order::Last }
        else { Order::Best };
    let mut terms: Vec<Term> = vec![];
    for x in w.iter().filter(|x| !x.is_empty() && !has(STOP, x) && !(money && has(MONEY, x)) && !has("recent recently ultimamente upcoming primeira primeiro", x)) {
        if (x == "first" && order == Order::First) || terms.iter().any(|t| t.w == *x) { continue; }
        let same = SAME.iter().filter(|g| has(g, x)).flat_map(|g| g.split_whitespace()).filter_map(word).collect();
        let date = range.is_some() && (MONTHS.contains(&x.as_str()) || WEEKDAYS.contains(&x.as_str()));
        terms.push(Term { s: stem(x), w: x.clone(), same, soft: date || has(SOFT, x), date });
    }
    let born = terms.iter().any(|t| t.same.iter().any(|w| w.w == "born"));
    Query { terms, range, order, when, money, born }
}

// ---- Scores ----

/// How well a word of the question fits a word of a line, 0 to 1.
fn fits(t: &Term, w: &Word) -> f32 {
    if t.w == w.w { return 1.0; }
    if t.w.starts_with(|c: char| c.is_ascii_digit()) { return 0.0; }
    if t.s == w.s || t.same.iter().any(|x| x.w == w.w) { return 0.9; }
    if (t.s.len() > 3 && w.w.starts_with(&t.s)) || (w.s.len() > 3 && t.w.starts_with(&w.s)) { return 0.7; }
    0.0
}
fn best<'a>(t: &Term, ws: impl IntoIterator<Item = &'a Word>) -> f32 { ws.into_iter().map(|w| fits(t, w)).fold(0.0, f32::max) }

#[derive(Serialize, Debug, Clone)]
pub struct Passage {
    pub file: String, pub line: usize, pub route: String, pub source: String, pub title: String,
    /// The day the line is about; `edited` when only the file's own time is known.
    pub date: String, pub edited: bool, pub done: Option<bool>,
    pub before: String, pub parts: Vec<(String, bool)>, pub after: String,
    /// What to look for on the page: a lesson key, the name of a row, else the longest matched word.
    pub find: String, pub score: f32, pub sure: bool,
}

struct Scored<'a> { doc: &'a Doc, at: usize, rank: f32, cover: f32, date: Option<NaiveDate>, top: bool }

const SURE: f32 = 0.55;
const MAX_HITS: usize = 6;

fn answer(ix: &Index, question: &str, today: NaiveDate) -> Vec<Passage> {
    let q = query(question, today);
    let mut docs: Vec<&Doc> = ix.values().map(|x| &x.2).filter(|d| q.money || d.src.name != "Money").collect();
    docs.sort_by(|a, b| a.file.cmp(&b.file));
    if q.terms.iter().all(|t| t.date) { return if let Some(r) = q.range { pick(&q, in_range(&docs, r), true) } else { vec![] }; }

    // Rare words weigh more, names of people more again.
    let units = docs.iter().map(|d| d.units.len()).sum::<usize>() as f32;
    let names: HashSet<&str> = docs.iter().flat_map(|d| if d.src.at == "people/" { d.heads.iter().map(|w| w.w.as_str()).collect::<Vec<_>>() }
        else if d.src.at == "people.md" { d.units.iter().flat_map(|u| u.head.iter().map(|w| w.w.as_str())).collect() } else { vec![] }).collect();
    let weight: Vec<f32> = q.terms.iter().map(|t| {
        let n = docs.iter().map(|d| if best(t, &d.heads) > 0.0 { d.units.len() } else { d.units.iter().filter(|u| best(t, u.words.iter().chain(&u.head)) > 0.0).count() }).sum::<usize>() as f32;
        (1.0 + units / (n + 0.5)).ln() * if t.soft { 0.3 } else { 1.0 } * if names.contains(t.w.as_str()) { 1.5 } else { 1.0 }
    }).collect();
    let total: f32 = weight.iter().sum();

    let mut all = vec![];
    for doc in &docs {
        let source = words(doc.src.words);
        let heads: Vec<f32> = q.terms.iter().map(|t| best(t, &doc.heads)).collect();
        let of_source: Vec<f32> = q.terms.iter().map(|t| best(t, &source)).collect();
        for (at, u) in doc.units.iter().enumerate() {
            let own = if q.born { u.born.or(u.date) } else { u.date };
            let inside = q.range.map(|r| own.map_or(r.holds(doc.edited), |d| r.holds(d)));
            let (mut rank, mut cover, mut hit, mut spots) = (0.0, 0.0, false, vec![]);
            for (i, t) in q.terms.iter().enumerate() {
                let line = best(t, &u.words);
                if line > 0.0 { spots.extend(u.words.iter().position(|w| fits(t, w) == line)); }
                let head = best(t, &u.head).max(heads[i]);
                let near = if doc.src.rows { 0.0 } else { [at.checked_sub(1), Some(at + 1)].into_iter().flatten().filter_map(|j| doc.units.get(j)).map(|n| best(t, &n.words)).fold(0.0, f32::max) };
                let dated = if t.date && inside == Some(true) { 0.8 } else { 0.0 };
                let w = line.max(head * 1.1).max(of_source[i] * 0.6).max(near * 0.45).max(dated);
                hit |= line > 0.0 || head > 0.0 || of_source[i] > 0.0;
                rank += weight[i] * w;
                let full = line.max(head);
                cover += weight[i] * if full >= 0.9 || dated > 0.0 { 1.0 } else if full > 0.0 { full } else if of_source[i] > 0.0 { 0.9 } else if near > 0.0 { 0.6 } else { 0.0 };
            }
            if !hit { continue; }
            (rank, cover) = (rank / total, cover / total);
            if spots.len() > 1 {
                let span = spots.iter().max().unwrap() - spots.iter().min().unwrap();
                rank *= 1.0 + 0.15 * (spots.len() - 1) as f32 / span.max(1) as f32;
            }
            rank /= 1.0 + u.words.len() as f32 / 150.0;
            if doc.archived { rank *= 0.85; }
            if q.when && own.is_some() { rank *= 1.1; }
            if q.money && doc.src.name == "Money" { rank *= 1.2; }
            match (inside, own) {
                (Some(true), _) => rank *= 1.2,
                (Some(false), Some(_)) => { rank *= 0.4; cover *= 0.5; }
                (Some(false), None) => { rank *= 0.7; cover *= 0.8; }
                _ => {}
            }
            // "When did I last": a plan, an open to-do or a day still to come is not an answer. "Next" is the other way round.
            let plan = u.done == Some(false) || u.words.iter().any(|w| has(PLAN, &w.w));
            let top = match q.order {
                Order::Best => false,
                Order::Next => own.is_some_and(|d| d >= today) && u.done != Some(true),
                _ => !plan && own.is_some_and(|d| d <= today),
            };
            if !top && matches!(q.order, Order::Last | Order::First) && (plan || own.is_some_and(|d| d > today)) { rank *= 0.6; }
            all.push(Scored { doc, at, rank, cover, date: own, top });
        }
    }
    // Among the lines that hold as much of the question as the best one, the day decides.
    let most = all.iter().map(|s| s.cover).fold(0.0, f32::max);
    for s in &mut all { s.top &= s.cover >= SURE && s.cover >= most - 0.1; }
    if all.is_empty() { if let Some(r) = q.range { return pick(&q, in_range(&docs, r), false); } }
    pick(&q, all, true)
}

/// A question with only a time in it, "what did I do last week": the journal of those days first.
fn in_range<'a>(docs: &[&'a Doc], r: When) -> Vec<Scored<'a>> {
    docs.iter().flat_map(|&doc| doc.units.iter().enumerate().filter(move |(_, u)| u.date.is_some_and(|d| r.holds(d)))
        .map(move |(at, u)| Scored { doc, at, rank: if doc.src.name == "Journal" { 1.0 } else { 0.6 }, cover: 1.0, date: u.date, top: false })).collect()
}

fn pick(q: &Query, mut all: Vec<Scored>, sure: bool) -> Vec<Passage> {
    let day = |s: &Scored| s.date.map_or(0, |d| d.num_days_from_ce());
    all.sort_by(|a, b| b.top.cmp(&a.top)
        .then_with(|| if a.top { match q.order { Order::Last => day(b).cmp(&day(a)), _ => day(a).cmp(&day(b)) } } else { std::cmp::Ordering::Equal })
        .then_with(|| b.rank.total_cmp(&a.rank))
        .then_with(|| if q.when { day(a).cmp(&day(b)) } else { day(b).cmp(&day(a)) }) // "When is the trip": the day it starts
        .then_with(|| a.doc.file.cmp(&b.doc.file)).then_with(|| a.at.cmp(&b.at)));
    let limit = if sure && all.first().is_some_and(|s| s.cover >= SURE) { MAX_HITS } else { 3 };
    let floor = all.iter().map(|s| s.rank).fold(0.0, f32::max) * 0.3;
    let mut out: Vec<&Scored> = vec![];
    for s in &all {
        if out.len() == limit { break; }
        let u = &s.doc.units[s.at];
        // The same habit on another day, the line already shown as a neighbour, or a third line of one file.
        let twice = out.iter().any(|o| o.doc.src.name == s.doc.src.name && o.doc.units[o.at].text == u.text)
            || (!s.doc.src.rows && (out.iter().any(|o| o.doc.file == s.doc.file && o.at.abs_diff(s.at) < 2) || out.iter().filter(|o| o.doc.file == s.doc.file).count() > 1));
        if s.rank >= floor && !twice { out.push(s); }
    }
    out.into_iter().map(|s| passage(q, s, sure)).collect()
}

fn passage(q: &Query, s: &Scored, sure: bool) -> Passage {
    let (doc, u) = (s.doc, &s.doc.units[s.at]);
    let (mut parts, mut to, mut find) = (vec![], 0, String::new());
    for (a, b) in runs(&u.text) {
        if a < to || !word(&u.text[a..b]).is_some_and(|w| q.terms.iter().any(|t| fits(t, &w) > 0.0)) { continue; }
        if a > to { parts.push((u.text[to..a].to_string(), false)); }
        parts.push((u.text[a..b].to_string(), true));
        if b - a > find.len() { find = u.text[a..b].into(); }
        to = b;
    }
    if to < u.text.len() { parts.push((u.text[to..].to_string(), false)); }
    let beside = |j: Option<usize>| j.filter(|_| !doc.src.rows).and_then(|j| doc.units.get(j)).map(|u| u.text.clone()).unwrap_or_default();
    let date = u.date.or(Some(doc.edited).filter(|d| *d != NaiveDate::MIN));
    Passage {
        file: doc.file.clone(), line: u.line, route: if doc.src.at == "sections/" { crate::search::opens(&doc.file, "", "") } else { doc.src.route.into() }, source: doc.src.name.into(), title: doc.title.clone(),
        date: date.map(|d| d.to_string()).unwrap_or_default(), edited: u.date.is_none(), done: u.done,
        before: beside(s.at.checked_sub(1)), parts, after: beside(Some(s.at + 1)),
        find: if !u.find.is_empty() { u.find.clone() } else if doc.src.rows { u.text.split(" · ").nth(if q.money && doc.src.name == "Money" { 2 } else { 0 }).unwrap_or("").into() } else { find }, score: s.rank, sure: sure && s.cover >= SURE,
    }
}

/// Questions made from his own names and titles. Only those that find something sure are offered.
fn examples(ix: &Index, today: NaiveDate) -> Vec<String> {
    let mut docs: Vec<&Doc> = ix.values().map(|x| &x.2).filter(|d| !d.archived).collect();
    docs.sort_by(|a, b| b.edited.cmp(&a.edited).then_with(|| a.file.cmp(&b.file)));
    let first = |at: &str| docs.iter().find(|d| d.src.at == at && !d.units.is_empty());
    let seen = docs.iter().filter(|d| d.src.at == "people.md").flat_map(|d| &d.units).filter(|u| u.date.is_some()).max_by_key(|u| u.date);
    [
        seen.map(|u| format!("When did I last see {}?", u.text.split(" · ").next().unwrap_or(""))),
        first("people/").map(|d| format!("What did I write about {}?", d.title)),
        docs.iter().filter(|d| d.src.at == "trips/").filter_map(|d| Some((d.units.iter().filter_map(|u| u.date).min().filter(|x| *x >= today)?, d))).min_by_key(|x| x.0).map(|(_, d)| format!("When is {}?", d.title)),
        first("notes/").map(|d| format!("What is in {}?", d.title)),
        first("media/watched.md").map(|_| "What was the last film I watched?".into()),
        first("projects/").map(|d| format!("What did I plan for {}?", d.title)),
        Some("What did I do last week?".into()),
    ].into_iter().flatten().filter(|q| answer(ix, q, today).first().is_some_and(|h| h.sure)).take(4).collect()
}

static INDEX: Mutex<Option<Index>> = Mutex::new(None);

fn with_index<T>(f: impl FnOnce(&Index) -> T) -> T {
    let mut g = INDEX.lock().unwrap_or_else(|e| e.into_inner());
    let ix = g.get_or_insert_with(HashMap::new);
    refresh(&root(), ix);
    refresh_learning(ix);
    f(ix)
}

/// The answer from another folder, for tests of what must not be found.
#[cfg(test)]
pub(crate) fn asked(base: &Path, question: &str) -> Vec<Passage> { let mut ix = HashMap::new(); refresh(base, &mut ix); answer(&ix, question, Local::now().date_naive()) }

#[tauri::command(async)]
pub fn ask_notes(question: String) -> Vec<Passage> { with_index(|ix| answer(ix, &question, Local::now().date_naive())) }

#[tauri::command(async)]
pub fn ask_examples() -> Vec<String> { with_index(|ix| examples(ix, Local::now().date_naive())) }

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate { iso(s).unwrap() }
    const TODAY: &str = "2026-12-22"; // a Tuesday

    /// Made-up files. Nobody here is real.
    const FILES: &[(&str, &str)] = &[
        ("people.md", "# People\n\nOne person per line, as `- Mum · Family · born 1965-12-28 · seen 2026-12-16 · gift: cashmere scarf`.\n\n- Mum · Family · born 1965-12-28 · seen 2026-12-16 · gift: cashmere scarf\n- Maya · Friend · born 1996-03-25 · seen 2026-11-02 · gift: a roll of Portra\n- Jonas · Uni · born 03-09\n- Priya · Work\n"),
        ("people/Maya.md", "# Maya\n\nMet her in the film club.\nMum is Helen, dad is Rob.\nAllergic to walnuts.\n"),
        ("people/Jonas.md", "# Jonas\n\nHas a dog called Pepper.\nHis mum runs a bakery.\n"),
        ("journal/2026-03-14.md", "# Saturday 14 March 2026\n\nDentist this morning, one filling. It hurt less than I thought.\n\n## Grateful for\n\n1. Soup\n2.\n3.\n"),
        ("journal/2026-10-05.md", "# Monday 5 October 2026\n\nWent to the dentist, only a check-up. Then lunch with Priya by the river.\n"),
        ("journal/2026-12-01.md", "# Tuesday 1 December 2026\n\nI must book the dentist again soon.\n"),
        ("journal/2026-12-16.md", "# Wednesday 16 December 2026\n\nLong walk in the rain with Jonas, we talked about his new flat and the move in spring. He wants to paint the kitchen green and I said I would help. After that we had ramen at the small place near the station and it was the best bowl of this year. Came home late and slept badly.\n"),
        ("journal/2026-12-18.md", "# Friday 18 December 2026\n\nLast day of work before the break.\n"),
        ("journal/2025-07-02.md", "# Wednesday 2 July 2025\n\nFui à praia com o João, água gelada.\n"),
        ("notes/Wi-Fi and house info.md", "# Wi-Fi and house info\n\nPinned: yes\n\nNetwork: Home-5G\nPassword: blue-kettle-42\nBins: Tuesday green, Thursday grey\nBoiler service: March\n"),
        ("notes/Side business ideas.md", "# Side business ideas\n\nSmall run of printed planners.\nAsk Priya about packaging.\n"),
        ("notes/archive/Old flat.md", "# Old flat\n\nThe landlord was Mr Okafor.\n"),
        ("lists/Restaurants to try.md", "# Restaurants to try\n\n- [ ] Padella\n- [x] Dishoom\n"),
        ("projects/Run my first 10k.md", "# Run my first 10k\n\nArea: Health\nDue: 2027-02-17\n\n## Steps\n\n- [x] Buy running shoes (2026-12-01)\n- [ ] Sign up for the race (2026-12-28)\n\nFrom: goals/Run.md\n"),
        ("trips/Lisbon long weekend.md", "# Lisbon long weekend\n\nFrom: 2027-01-06\nTo: 2027-01-09\n\n## Packing\n\n- [ ] Passport\n\n## Plan\n\nFri: tram 28 and Alfama\n"),
        ("todo.md", "# To-do\n\n- [ ] Pay car tax (2027-01-10)\n- [x] Call the plumber (2026-12-15)\n"),
        ("today/2026-12-20.md", "# Sunday\n\n## Habits\n\n- [x] Meditate\n- [ ] Stretch\n"),
        ("today/2026-12-21.md", "# Monday\n\n## Habits\n\n- [x] Meditate\n- [ ] Stretch\n"),
        ("media/watched.md", "# Watched\n\n- Heat · movie · ★5 · 2026-11-30 · rewatch soon\n- Arrival · movie · ★4 · 2026-03-21\n- Paddington · series · ★4 · 2026-11-02\n"),
        ("media/played.md", "# Played\n\n- Celeste · ★5 · 2026-10-20\n- Hades · ★5 · 2026-04-01\n"),
        ("money/2026-12.md", "# 2026-12 spending\n\n- 2026-12-04 · -38.20 · BASKETTO STORES · Groceries\n- 2026-12-05 · -61.00 · City Dentist · Health\n- 2026-12-06 · -7.00 · TFR 12345678 umbrella\n"),
        ("money/money.md", "# Money\n\n## Bills\n\n- Rent · £1,650 · day 1 · Home\n"),
        ("settings.md", "secret walnuts\n"),
        ("_health/health.md", "# Health book\n\n## Allergies\n\n- Penicillin\n\n## Medicines\n\n- Zorbolin · 30 left on 2026-12-20\n"),
    ];

    fn index(name: &str) -> (std::path::PathBuf, Index) {
        let dir = std::env::temp_dir().join(format!("life-os-ask-{name}-{}", std::process::id()));
        for (f, t) in FILES {
            let p = dir.join(f);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, t).unwrap();
        }
        let mut ix = Index::new();
        refresh(&dir, &mut ix);
        (dir, ix)
    }
    fn text(p: &Passage) -> String { p.parts.iter().map(|x| x.0.as_str()).collect() }

    #[test]
    fn the_right_line_comes_first() {
        let (_, ix) = index("rank");
        let mut wrong = vec![];
        for (q, file, start) in [
            ("what is Maya's mum called", "people/Maya.md", "Mum is Helen"),
            ("What is the name of Jonas' dog?", "people/Jonas.md", "Has a dog called Pepper"),
            ("when did I last go to the dentist", "journal/2026-10-05.md", "Went to the dentist"),
            ("when did I last visit the dentist?", "journal/2026-10-05.md", "Went to the dentist"),
            ("dentist in March", "journal/2026-03-14.md", "Dentist this morning"),
            ("what is the wifi password", "notes/Wi-Fi and house info.md", "Password: blue-kettle-42"),
            ("which bins go out on Tuesday", "notes/Wi-Fi and house info.md", "Bins: Tuesday green"),
            ("when is mum's birthday", "people.md", "Mum · Family · born 1965-12-28"),
            ("whose birthday is in March", "people.md", "Jonas · Uni · born 03-09"),
            ("when did I last see Maya", "people.md", "Maya · Friend"),
            ("what was the last film I watched", "media/watched.md", "Heat"),
            ("what films did I watch in March", "media/watched.md", "Arrival"),
            ("last game I played", "media/played.md", "Celeste"),
            ("when is the Lisbon trip", "trips/Lisbon long weekend.md", "From: 2027-01-06"),
            ("who was my landlord", "notes/archive/Old flat.md", "The landlord was Mr Okafor"),
            ("where did we have ramen", "journal/2026-12-16.md", "After that we had ramen"),
            ("what did I do last week", "journal/2026-12-18.md", "Last day of work"),
            ("how much did I spend at the dentist", "money/2026-12.md", "2026-12-05 · -61.00"),
            ("quando fui à praia", "journal/2025-07-02.md", "Fui à praia"),
            ("quando foi a última vez no dentista", "journal/2026-10-05.md", "Went to the dentist"),
            ("when did I last meditate", "today/2026-12-21.md", "Meditate"),
            ("when did I call the plumber", "todo.md", "Call the plumber"),
            ("who is allergic to walnuts", "people/Maya.md", "Allergic to walnuts"),
        ] {
            let a = answer(&ix, q, d(TODAY));
            match a.first() {
                Some(p) if p.file == file && text(p).starts_with(start) && p.sure => {}
                _ => wrong.push(format!("{q}\n{}", a.iter().map(|p| format!("   {:.2} {} {} {}", p.score, p.sure, p.file, text(p))).collect::<Vec<_>>().join("\n"))),
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn unsure_when_the_notes_do_not_say_it() {
        let (_, ix) = index("unsure");
        for q in ["what is Priya's dog called", "what is the capital of Mongolia", "how tall is Maya", "zzz"] {
            let a = answer(&ix, q, d(TODAY));
            assert!(a.len() <= 3 && a.iter().all(|p| !p.sure), "{q}: {a:#?}");
        }
        assert!(answer(&ix, "what is the", d(TODAY)).is_empty() && answer(&ix, "", d(TODAY)).is_empty());
        for odd in ["-", "'s", "é-", "31 de", "march 32 in 2025 2026", "in march", "last", "next next week last", "last on monday", "🎂 birthday - ", "Wi-", "31 february 2025", "no", "2026-13-45"] {
            answer(&ix, odd, d(TODAY)); // no panic
        }
        // Only the listed files are read, and money only for a money question.
        assert!(!ix.contains_key("settings.md") && !ix.contains_key("money/money.md"));
        // The Health book is private: no question finds a line of it.
        assert!(!ix.keys().any(|f| f.contains("health")));
        for q in ["penicillin", "zorbolin", "when does the zorbolin run out"] { assert!(!answer(&ix, q, d(TODAY)).iter().any(|p| p.file.contains("health") || text(p).contains("orbolin")), "{q}"); }
        assert!(answer(&ix, "basketto", d(TODAY)).is_empty());
        assert!(text(&answer(&ix, "how much did I spend on the umbrella", d(TODAY))[0]).ends_with("TFR …678 umbrella"), "no whole account number");
    }

    #[test]
    fn a_passage_brings_its_place() {
        let (dir, mut ix) = index("place");
        let a = answer(&ix, "Maya's mum", d(TODAY));
        let p = &a[0];
        assert_eq!((p.line, p.source.as_str(), p.title.as_str(), p.route.as_str()), (4, "People", "Maya", "/people"));
        assert_eq!((p.before.as_str(), p.after.as_str()), ("Met her in the film club.", "Allergic to walnuts."));
        assert_eq!(p.parts[0], ("Mum".to_string(), true));
        let p = &answer(&ix, "plumber", d(TODAY))[0];
        assert_eq!((p.date.as_str(), p.done, p.edited, text(p).as_str()), ("2026-12-15", Some(true), false, "Call the plumber"));
        // A changed file is read again, a missing one goes.
        fs::write(dir.join("people/Maya.md"), "# Maya\n\nMum is Ingrid now, by the way.\n").unwrap();
        fs::remove_file(dir.join("todo.md")).unwrap();
        refresh(&dir, &mut ix);
        assert!(text(&answer(&ix, "Maya's mum", d(TODAY))[0]).starts_with("Mum is Ingrid"));
        assert!(answer(&ix, "plumber", d(TODAY)).is_empty());
        let e = examples(&ix, d(TODAY));
        assert_eq!(e, ["When did I last see Mum?", "What did I write about Jonas?", "When is Lisbon long weekend?", "What is in Side business ideas?"]);
    }

    #[test]
    fn five_years_of_notes_answer_at_once() {
        let day = |i: u64| d(TODAY) - Days::new(i);
        let ix: Index = (0..1800).map(|i| {
            let text = format!("Walked to the market with friend number{i} and then home.\nRead a little, cooked rice, slept early.\nThe weather was fine and I thought about work.\n\n## Grateful for\n\n1. Soup\n2. Sun\n3. Sleep\n");
            let f = format!("journal/{}.md", day(i));
            (f.clone(), (SystemTime::UNIX_EPOCH, 0, parse(&f, &SOURCES[0], &text, d(TODAY))))
        }).collect();
        let t = std::time::Instant::now();
        let a = answer(&ix, "when did I walk to the market with number700", d(TODAY));
        println!("{} lines in {:?}", ix.values().map(|x| x.2.units.len()).sum::<usize>(), t.elapsed());
        assert_eq!(a[0].date, day(700).to_string());
        assert!(t.elapsed().as_secs() < 3, "a debug build, a real one is many times faster");
    }

    /// The sample folder, which the full app test asks too.
    #[test]
    fn the_sample_folder_answers() {
        let mut ix = Index::new();
        refresh(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/sample/01_Personal/Life OS"), &mut ix);
        let say = |q: &str| answer(&ix, q, d("2026-12-19")).first().map(|p| (p.sure, text(p), p.find.clone())).unwrap_or_default();
        assert_eq!(say("when is the boiler service?"), (true, "Boiler service: March".into(), "service".into()));
        assert_eq!(say("how much did I spend at basketto").2, "BASKETTO STORES 0001");
        assert_eq!(say("what was the last film I watched").2, "Heat");
        assert!(!say("what is the capital of Mongolia").0);
        let e = examples(&ix, d("2026-12-19"));
        println!("{e:?}");
        assert_eq!(e.len(), 4);
    }

    #[test]
    fn times() {
        let t = |q: &str| query(q, d(TODAY)).range;
        assert_eq!(t("what did I do last week"), Some(When::Span(d("2026-12-14"), d("2026-12-20"))));
        assert_eq!(t("o que fiz na semana passada"), t("last week"));
        assert_eq!(t("last month"), Some(When::Span(d("2026-11-01"), d("2026-11-30"))));
        assert_eq!(t("on Saturday"), Some(When::Span(d("2026-12-19"), d("2026-12-19"))));
        assert_eq!(t("next friday"), Some(When::Span(d("2026-12-25"), d("2026-12-25"))));
        assert_eq!(t("yesterday"), Some(When::Span(d("2026-12-21"), d("2026-12-21"))));
        assert_eq!(t("in March"), Some(When::Month(3)));
        assert_eq!(t("em março"), Some(When::Month(3)));
        assert_eq!(t("12 de março"), Some(When::Day(3, 12)));
        assert_eq!(t("March 12th 2025"), Some(When::Span(d("2025-03-12"), d("2025-03-12"))));
        assert_eq!(t("in July 2025"), Some(When::Span(d("2025-07-01"), d("2025-07-31"))));
        assert_eq!(t("in 2025"), Some(When::Span(d("2025-01-01"), d("2025-12-31"))));
        assert_eq!(t("may I ask what Marco said"), None);
        assert_eq!(t("a segunda vez"), None);
    }

    #[test]
    fn words_and_endings() {
        for (a, b) in [("walks", "walk"), ("walking", "walked"), ("running", "run"), ("berries", "berry"), ("calling", "called"), ("viajei", "viajar"), ("lições", "lição"), ("movies", "movie")] {
            assert_eq!(word(a).unwrap().s, word(b).unwrap().s, "{a} {b}");
        }
        assert_ne!(word("same").unwrap().s, word("Sam").unwrap().s);
        assert_eq!(words("Maya's Wi-Fi, é").iter().map(|w| w.w.as_str()).collect::<Vec<_>>(), ["maya", "wi", "fi", "wifi"]);
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, x) = (g.word(), g.word());
    let today = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
    g.run("words", || { folded(&w); stem(&w); words(&w); });
    let mut ix = Index::new();
    for s in [&SOURCES[0], &SOURCES[3], &SOURCES[8]] {
        let Some(d) = g.run("parse", || parse("a.md", s, t, today)) else { continue };
        ix.insert(s.at.into(), (SystemTime::UNIX_EPOCH, 0, d));
    }
    for q in [format!("when did I see {w}"), format!("{x} last year"), "how much did I spend in December".into(), w.clone()] { g.run("answer", || answer(&ix, &q, today).len()); }
    g.run("examples", || examples(&ix, today).len());
}
