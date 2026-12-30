//! The Dictionary of PC > Settings: one list of words. Some have what he types for them, or how speech hears them. Inside they stay apart, in
//! four sections, so a fix for speech never changes what he typed, and the other way round. The list is the one in the code with his
//! own lines, which stand in the Life OS folder (own.rs). Each change touches only its own line, so hand edits and notes stay.

use serde_json::{json, Value};

use super::own;
use super::text::{self, PRIORITISE, SPELLING, TYPING};

pub(super) const WORDS: &str = "words";

/// One fix: what to write, and how it may be heard (a pattern, `|` between forms), with the line it came from.
fn fixes(file: &str) -> Vec<Value> {
    in_section(file, WORDS)
        .filter_map(|l| l.split_once(" = ").map(|(w, h)| json!({ "written": w.trim(), "heard": h.trim(), "line": l })))
        .collect()
}

/// His own typing pairs, from `[typing]`: `written = typed`, the same way round as the fixes.
fn typing(file: &str) -> Vec<Value> {
    in_section(file, TYPING)
        .filter_map(|l| l.split_once(" = ").map(|(w, t)| json!({ "written": w.trim(), "typed": t.trim(), "line": l })))
        .collect()
}

/// One word as typed, with nothing that would break the file's lines.
fn typed_word(word: &str) -> Result<&str, String> {
    let w = word.trim();
    if w.is_empty() || w.chars().count() > 60 || !w.chars().all(|c| c.is_alphabetic() || c == '\'' || c == '’') {
        return Err("One word, letters only.".into());
    }
    Ok(w)
}

/// Adds a typing pair; the pair that already had this typed word gives way.
pub(super) fn add_typing(file: &str, typed: &str, written: &str) -> Result<String, String> {
    let (t, w) = (typed_word(typed)?, written.trim());
    if w.is_empty() || w.chars().count() > 80 || w.contains(['\n', '\r', '=']) || w.starts_with(['[', '#']) {
        return Err("Type what it should become, on one line, without =.".into());
    }
    let old = in_section(file, TYPING).find(|l| l.split_once(" = ").is_some_and(|(_, o)| o.trim().eq_ignore_ascii_case(t))).map(str::to_string);
    set_line(file, TYPING, old.as_deref(), Some(&format!("{w} = {t}")))
}

/// Adds a word the spell checker accepts, once.
pub(super) fn add_spelling(file: &str, word: &str) -> Result<String, String> {
    let w = typed_word(word)?;
    if in_section(file, SPELLING).any(|l| l == w) {
        return Ok(file.to_string());
    }
    set_line(file, SPELLING, None, Some(w))
}

/// The lines of one section, trimmed, without notes or blanks.
pub(super) fn in_section<'a>(file: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    let mut here = false;
    file.lines().map(str::trim).filter(move |l| {
        if l.starts_with('[') {
            here = l.trim_matches(['[', ']']).eq_ignore_ascii_case(name);
            return false;
        }
        here && !l.is_empty() && !l.starts_with('#')
    })
}

/// The file with line `old` of `section` changed to `new`: `old` None adds `new` at the end of the section,
/// `new` None removes `old`. A missing section is added at the end. Line endings follow the file.
pub(super) fn set_line(file: &str, section: &str, old: Option<&str>, new: Option<&str>) -> Result<String, String> {
    let nl = if file.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = file.lines().map(String::from).collect();
    let (mut here, mut found, mut end) = (false, None, None);
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        if t.starts_with('[') {
            here = t.trim_matches(['[', ']']).eq_ignore_ascii_case(section);
            if here {
                end = Some(i + 1);
            }
            continue;
        }
        if here && !t.is_empty() {
            end = Some(i + 1);
            if old.is_some_and(|o| o.trim() == t) && found.is_none() {
                found = Some(i);
            }
        }
    }
    match (old, found) {
        (Some(_), None) => return Err("That word changed in the meantime. Look again.".into()),
        (Some(_), Some(i)) => match new {
            Some(n) => lines[i] = n.to_string(),
            None => _ = lines.remove(i),
        },
        (None, _) => {
            let Some(n) = new else { return Ok(file.to_string()) };
            match end {
                Some(e) => lines.insert(e, n.to_string()),
                None => {
                    if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                        lines.push(String::new());
                    }
                    lines.push(format!("[{section}]"));
                    lines.push(n.to_string());
                }
            }
        }
    }
    Ok(lines.join(nl) + nl)
}

/// A fix line, checked: one line, a written side with no " = ", and a pattern the engine can use.
fn fix_line(written: &str, heard: &str) -> Result<String, String> {
    let (w, h) = (written.trim(), heard.trim());
    if w.is_empty() || h.is_empty() {
        return Err("Fill in both what you say and what to write.".into());
    }
    if w.contains(" = ") || [w, h].iter().any(|s| s.contains(['\n', '\r']) || s.starts_with(['[', '#'])) {
        return Err("Keep each side to plain words on one line.".into());
    }
    if !text::Rules::check(h) { return Err(format!("Life OS cannot listen for \"{h}\". Use words, with | between them.")); }
    Ok(format!("{w} = {h}"))
}

/// Letters one by one, like "p z g" or "p\.r\.": the engine hears those by itself (text.rs, `letters`).
pub(crate) fn pieces(form: &str) -> bool {
    let form = form.replace("\\.", " ");
    let one: Vec<&str> = form.split([' ', '.']).filter(|p| !p.is_empty()).collect();
    !one.is_empty() && one.iter().all(|p| p.chars().count() == 1)
}

/// A new form is a whole word. Pieces that stand in the line already may stay, so an old fix can still be changed.
fn whole(old: Option<&str>, line: &str) -> Result<(), String> {
    let heard = |l: &str| -> Vec<String> { l.split_once(" = ").map_or("", |x| x.1).split('|').map(|f| f.trim().to_string()).collect() };
    let was = old.map(heard).unwrap_or_default();
    match heard(line).into_iter().find(|f| pieces(f) && !was.contains(f)) {
        Some(f) => Err(format!("\"{f}\" is only letters. Type the whole word that it hears.")),
        None => Ok(()),
    }
}

/// A word to favour, checked.
fn word_line(word: &str) -> Result<String, String> {
    let w = word.trim();
    if w.is_empty() || w.chars().count() > 60 || w.contains(['\n', '\r', '/', '=']) || w.starts_with(['[', '#']) {
        return Err("A word or short phrase, without / or =.".into());
    }
    Ok(w.to_string())
}

/// Adds "heard -> written" from the last dictation: as one more form of an existing fix for `written`, else a new fix.
fn learn(file: &str, heard: &str, written: &str) -> Result<String, String> {
    let heard = heard.trim().to_lowercase();
    if heard.is_empty() || heard == written.trim().to_lowercase() {
        return Err("Type the word as it should be written.".into());
    }
    let form = fancy_regex::escape(&heard).into_owned();
    let old = in_section(file, WORDS).find(|l| l.split_once(" = ").is_some_and(|(w, _)| w.trim() == written.trim())).map(str::to_string);
    match old {
        Some(l) => {
            let (w, h) = l.split_once(" = ").unwrap_or_default();
            fix_set(file, Some(&l), &fix_line(w, &format!("{}|{form}", h.trim()))?)
        }
        None => fix_set(file, None, &fix_line(written, &form)?),
    }
}

/// Changes the list through `f`, and gives it as the page shows it.
fn change(f: impl FnOnce(&str) -> Result<String, String>) -> Result<Value, String> { own::change(f).map(|t| shown(&t)) }

/// Every line once: a line that stands twice in the file does the same as one.
fn once(lines: Vec<Value>, line: impl Fn(&Value) -> Option<&str>) -> Vec<Value> {
    let mut seen = std::collections::HashSet::new();
    lines.into_iter().filter(|v| line(v).is_none_or(|l| seen.insert(l.to_string()))).collect()
}

/// The last dictation's text, saved by the background process for the "Fix last dictation" box.
pub(crate) fn last_path() -> std::path::PathBuf {
    super::local().join(r"LifeOSDesktop\last-dictation.txt")
}

#[tauri::command(async)]
pub fn dict_words() -> Result<Value, String> { own::read().map(|t| shown(&t)) }

fn shown(file: &str) -> Value {
    json!({
        "path": own::path(),
        "fixes": once(fixes(file), |f| f["line"].as_str()),
        "prioritise": once(in_section(file, PRIORITISE).map(Value::from).collect(), Value::as_str),
        "typing": once(typing(file), |f| f["line"].as_str()),
        "spelling": once(in_section(file, SPELLING).map(Value::from).collect(), Value::as_str),
        "last": std::fs::read_to_string(last_path()).unwrap_or_default().trim(),
    })
}

fn fix_set(file: &str, old: Option<&str>, line: &str) -> Result<String, String> {
    whole(old, line)?;
    if old.is_none_or(|o| o.trim() != line) && in_section(file, WORDS).any(|l| l == line) { return Err("That fix is there already.".into()); }
    set_line(file, WORDS, old, Some(line))
}

/// The file without this line of the section, also when it stands there more than once.
pub(super) fn without(file: &str, section: &str, line: &str) -> Result<String, String> {
    let mut f = set_line(file, section, Some(line), None)?;
    while in_section(&f, section).any(|l| l == line.trim()) { f = set_line(&f, section, Some(line), None)?; }
    Ok(f)
}

#[tauri::command(async)]
pub fn dict_spell_add(word: String) -> Result<Value, String> {
    change(|f| add_spelling(f, &word))
}

/// The lines of a section that belong to this word. In two of the sections the line is the word itself.
fn of(file: &str, section: &str, word: &str) -> Vec<String> {
    in_section(file, section).filter(|l| if section == SPELLING || section == PRIORITISE { *l == word } else { l.split_once(" = ").is_some_and(|(w, _)| w.trim() == word) }).map(String::from).collect()
}

/// How a word may be heard, over all its lines.
fn forms(lines: &[String]) -> Vec<String> {
    let mut all: Vec<String> = vec![];
    for f in lines.iter().filter_map(|l| l.split_once(" = ")).flat_map(|(_, h)| h.split('|')).map(str::trim) { if !f.is_empty() && !all.iter().any(|a| a == f) { all.push(f.into()); } }
    all
}

/// A name is favoured in speech too. With any other word, a common word that is one letter off would turn into it.
fn a_name(word: &str) -> bool { word.chars().next().is_some_and(char::is_uppercase) && word.chars().count() >= 5 }

/// One word with all it has. `old` None adds: what is there already stays, and the new parts come to it. `old` Some is the word as it
/// was: afterwards it has only what is given here.
fn mine(file: &str, old: Option<&str>, word: &str, typed: &[String], heard: &str) -> Result<String, String> {
    let word = word.trim();
    let (typed, mut hear) = (typed.iter().map(|t| t.trim()).filter(|t| !t.is_empty()).collect::<Vec<_>>(), forms(&[format!("x = {}", heard.trim())]));
    if word.is_empty() { return Err("Type the word first.".into()); }
    let mut f = file.to_string();
    let mut was = vec![];
    if let Some(o) = old {
        if [TYPING, WORDS, SPELLING, PRIORITISE].iter().all(|s| of(&f, s, o).is_empty()) { return Err("That word changed in the meantime. Look again.".into()); }
        was = of(&f, WORDS, o);
        for l in of(&f, TYPING, o) { if o != word || !typed.iter().any(|t| l == format!("{word} = {t}")) { f = without(&f, TYPING, &l)?; } }
        for s in [SPELLING, PRIORITISE] { if o != word && !of(&f, s, o).is_empty() { f = without(&f, s, o)?; if of(&f, s, word).is_empty() { f = set_line(&f, s, None, Some(word))?; } } }
    } else {
        let there = of(&f, WORDS, word);
        if !hear.is_empty() && !there.is_empty() { was = there; let new = std::mem::replace(&mut hear, forms(&was)); hear.extend(new.into_iter().filter(|n| !forms(&was).contains(n))); }
    }
    for t in &typed { if !of(&f, TYPING, word).contains(&format!("{word} = {t}")) { f = add_typing(&f, t, word)?; } }
    // Its lines stay as they are when nothing in them changed.
    if (old.is_some() || !hear.is_empty()) && !(old.is_none_or(|o| o == word) && forms(&was) == hear) {
        if !hear.is_empty() {
            let line = fix_line(word, &hear.join("|"))?;
            whole(Some(&format!("{word} = {}", forms(&was).join("|"))), &line)?;
            f = set_line(&f, WORDS, was.first().map(String::as_str), Some(&line))?;
            for l in was.iter().filter(|l| **l != line) { if in_section(&f, WORDS).any(|x| x == l) { f = without(&f, WORDS, l)?; } }
        } else { for l in &was { if in_section(&f, WORDS).any(|x| x == l) { f = without(&f, WORDS, l)?; } } }
    }
    // A word alone is one that is right.
    if [TYPING, WORDS, SPELLING, PRIORITISE].iter().all(|s| of(&f, s, word).is_empty()) || (old.is_none() && typed.is_empty() && hear.is_empty()) {
        // Two words, a dash or a digit: no field marks those, so they are only favoured in speech.
        if typed_word(word).is_err() {
            let w = word_line(word)?;
            return if in_section(&f, PRIORITISE).any(|l| l == w) { Ok(f) } else { set_line(&f, PRIORITISE, None, Some(&w)) };
        }
        f = add_spelling(&f, word)?;
        if a_name(word) && !in_section(&f, PRIORITISE).any(|l| l.eq_ignore_ascii_case(word)) { f = set_line(&f, PRIORITISE, None, Some(&word_line(word)?))?; }
    }
    Ok(f)
}

/// Adds a word of the Dictionary (`old` None), or changes the word `old`. `typed`: what he types for it. `heard`: forms with `|` between them.
#[tauri::command(async)]
pub fn dict_mine_set(old: Option<String>, word: String, typed: Vec<String>, heard: String) -> Result<Value, String> {
    change(|f| mine(f, old.as_deref(), &word, &typed, &heard))
}

/// Takes a word out with all it has.
#[tauri::command(async)]
pub fn dict_mine_remove(word: String) -> Result<Value, String> { change(|f| gone(f, &word)) }

fn gone(file: &str, word: &str) -> Result<String, String> {
    let mut f = file.to_string();
    for s in [TYPING, WORDS, SPELLING, PRIORITISE] { for l in of(file, s, word) { if in_section(&f, s).any(|x| x == l) { f = without(&f, s, &l)?; } } }
    if f == file { Err("That word changed in the meantime. Look again.".into()) } else { Ok(f) }
}

/// Undo of taking words out: their own lines again, each with its section, as `dict_words` gave them.
#[tauri::command(async)]
pub fn dict_mine_back(lines: Vec<(String, String)>) -> Result<Value, String> { change(|f| again(f, &lines)) }

fn again(file: &str, lines: &[(String, String)]) -> Result<String, String> {
    let mut f = file.to_string();
    for (s, l) in lines {
        let l = l.trim();
        if ![TYPING, WORDS, SPELLING, PRIORITISE].contains(&s.as_str()) || l.is_empty() || l.contains(['\n', '\r']) || l.starts_with(['[', '#']) { return Err("That is no line of the Dictionary.".into()); }
        if !in_section(&f, s).any(|x| x == l) { f = set_line(&f, s, None, Some(l))?; }
    }
    Ok(f)
}

/// The Dictionary in plain words, for Claude: each word once, then what was heard in place of some. The newest come first, so a very
/// long list loses its oldest. A form that is a pattern or only letters says nothing to Claude and stays out.
pub(super) fn told(file: &str) -> String {
    const MOST: usize = 3000; // letters of each part: Claude has 4 seconds
    let fit = |all: Vec<String>, by: &str| {
        let mut n = 0;
        all.into_iter().take_while(|w| { n += w.chars().count() + by.len(); n <= MOST }).collect::<Vec<_>>().join(by)
    };
    fn new<'a>(file: &'a str, s: &'a str) -> Vec<&'a str> { let mut l: Vec<&str> = in_section(file, s).collect(); l.reverse(); l }
    let split = |s: &'static str| new(file, s).into_iter().filter_map(|l| l.split_once(" = ")).map(|(w, h)| (w.trim(), h.trim())).collect::<Vec<_>>();
    let (heard, mut seen) = (split(WORDS), std::collections::HashSet::new());
    let words: Vec<String> = new(file, SPELLING).into_iter().chain(new(file, PRIORITISE)).chain(heard.iter().map(|x| x.0)).chain(split(TYPING).into_iter().map(|x| x.0))
        .filter(|w| seen.insert(*w)).map(String::from).collect();
    let fixes: Vec<String> = heard.iter().filter_map(|(w, h)| {
        let plain: Vec<String> = h.split('|').map(str::trim).filter(|f| !f.is_empty() && !pieces(f)).filter_map(unescaped).collect();
        (!plain.is_empty()).then(|| format!("{}: {w}", plain.join(", ")))
    }).collect();
    if words.is_empty() { return String::new(); }
    let list = format!("<dictionary>\n{}\n</dictionary>\n", fit(words, "\n"));
    if fixes.is_empty() { list } else { format!("{list}<misheard_before>\n{}\n</misheard_before>\n", fit(fixes, "\n")) }
}

/// A heard form without the backslashes of the pattern. None for one that is a real pattern.
fn unescaped(form: &str) -> Option<String> {
    let (mut out, mut c) = (String::new(), form.chars());
    while let Some(x) = c.next() {
        match x { '\\' => { let n = c.next()?; if n.is_alphanumeric() { return None; } out.push(n); } '?' | '*' | '+' | '(' | ')' | '[' | ']' | '{' | '}' | '^' | '$' | '.' => return None, _ => out.push(x) }
    }
    Some(out)
}

#[tauri::command(async)]
pub fn dict_learn(heard: String, written: String) -> Result<Value, String> {
    change(|f| learn(f, &heard, &written))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "# notes stay\r\n\r\n[commands]\r\npr = p r\r\n\r\n[words]\r\n# a note\r\nLeovanna = leovana\r\nDK = erakantos\r\n\r\n";

    #[test]
    fn lists_fixes_of_the_words_section_only() {
        let f = fixes(FILE);
        assert_eq!(f.len(), 2);
        assert_eq!(f[0]["written"], "Leovanna");
        assert_eq!(f[1]["heard"], "erakantos");
    }

    #[test]
    fn adds_changes_and_removes_one_line() {
        let added = set_line(FILE, WORDS, None, Some("PR = pull request")).unwrap();
        assert!(added.contains("DK = erakantos\r\nPR = pull request\r\n\r\n"), "{added:?}");
        assert!(added.starts_with("# notes stay\r\n") && added.contains("# a note"));
        let changed = set_line(&added, WORDS, Some("Leovanna = leovana"), Some("Leovanna = leovana|tovana")).unwrap();
        assert!(changed.contains("Leovanna = leovana|tovana\r\n"));
        let gone = set_line(&changed, WORDS, Some("DK = erakantos"), None).unwrap();
        assert!(!gone.contains("erakantos") && gone.contains("[commands]\r\npr = p r"));
        assert!(set_line(FILE, WORDS, Some("Nope = nope"), None).is_err());
    }

    #[test]
    fn a_missing_section_is_added_at_the_end() {
        let f = set_line("[words]\nA = a\n", PRIORITISE, None, Some("thanatos")).unwrap();
        assert_eq!(f, "[words]\nA = a\n\n[prioritise]\nthanatos\n");
        assert_eq!(in_section(&f, PRIORITISE).collect::<Vec<_>>(), ["thanatos"]);
        assert_eq!(set_line("", PRIORITISE, None, Some("x")).unwrap(), "[prioritise]\nx\n");
    }

    #[test]
    fn typing_pairs_and_spelling_words_stay_out_of_speech() {
        let f = add_typing(FILE, "bc", "because").unwrap();
        let f = add_typing(&f, "BC", "be cause").unwrap();
        assert_eq!(typing(&f).len(), 1);
        assert_eq!(typing(&f)[0]["written"], "be cause");
        let f = add_spelling(&add_spelling(&f, "Frieren").unwrap(), "Frieren").unwrap();
        assert_eq!(in_section(&f, SPELLING).collect::<Vec<_>>(), ["Frieren"]);
        assert_eq!(text::Rules::parse(&f).fix("a BC Frieren"), text::Rules::parse(FILE).fix("a BC Frieren"));
        assert!(add_typing(FILE, "two words", "x").is_err());
        assert!(add_spelling(FILE, "[words]").is_err());
    }

    #[test]
    fn new_forms_are_whole_words_and_old_pieces_may_stay() {
        for f in ["p", "p z g", "p\\.r\\.", "P. R."] { assert!(pieces(f), "{f}"); }
        for f in ["pi ar", "c sharp", "c\\+\\+", "pzg", "dot md"] { assert!(!pieces(f), "{f}"); }
        let old = "PZG = pzg|p z g";
        let file = format!("[words]\n{old}\n");
        assert!(fix_set(&file, Some(old), "PZG = pzg|p z g|pune x").is_ok());
        assert!(fix_set(&file, Some(old), "PZG = pzg|p z g|p g").is_err() && fix_set(&file, None, "GLA = g l a").is_err());
    }

    #[test]
    fn checks_what_is_typed() {
        assert!(fix_line("PR", "pull request|p r").is_ok());
        assert!(fix_line("", "x").is_err());
        assert!(fix_line("a = b", "x").is_err());
        assert!(fix_line("A", "x\ny").is_err());
        assert!(fix_line("A", "(unclosed").is_err());
        for empty in ["leovana|", "|x", "a||b", "a?"] { assert!(fix_line("A", empty).is_err(), "{empty} is heard between any two words"); }
        let slow = text::Rules::parse("[words]\nA = (?:x+x+)+(?=y)z|(x*)*\\1q\n");
        assert_eq!(slow.fix(&format!("{} end", "x".repeat(60))), format!("{} end", "x".repeat(60)), "a pattern that is too hard changes nothing");
        assert!(word_line("Life OS").is_ok());
        assert!(word_line("a/b").is_err());
        assert!(word_line("[words]").is_err());
    }

    #[test]
    fn a_line_that_stands_twice_shows_once_and_goes_whole() {
        let twice = "[words]\nDK = erakantos\nPR = pull\nDK = erakantos\n";
        assert_eq!(once(fixes(twice), |f| f["line"].as_str()).len(), 2);
        assert!(fix_set(twice, None, "DK = erakantos").is_err() && fix_set(twice, Some("PR = pull"), "DK = erakantos").is_err());
        assert!(fix_set(twice, Some("PR = pull"), "PR = pull").is_ok(), "saved with no change");
        assert_eq!(without(twice, WORDS, "DK = erakantos").unwrap(), "[words]\nPR = pull\n");
        assert!(without(twice, WORDS, "No = no").is_err());
    }

    #[test]
    fn one_word_has_what_he_types_and_what_it_hears_and_they_stay_apart() {
        let t = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let lines = |f: &str, s: &str| in_section(f, s).map(String::from).collect::<Vec<_>>();
        // A name alone is right in a field and favoured in speech, a common word is only right.
        let f = mine(&mine(FILE, None, "Frieren", &[], "").unwrap(), None, "later", &[], "").unwrap();
        assert_eq!((lines(&f, SPELLING), lines(&f, PRIORITISE)), (t(&["Frieren", "later"]), t(&["Frieren"])));
        // More for a word that is there: nothing of it goes.
        let f = mine(&f, None, "Frieren", &t(&["frirn"]), "free wren").unwrap();
        let f = mine(&f, None, "Frieren", &t(&["frn"]), "free ran|free wren").unwrap();
        assert_eq!((lines(&f, TYPING), of(&f, WORDS, "Frieren")), (t(&["Frieren = frirn", "Frieren = frn"]), t(&["Frieren = free wren|free ran"])));
        let r = text::Rules::parse(&f);
        assert_eq!(r.fix("free wren and frirn"), "Frieren and frirn", "speech knows nothing of what he types");
        // Changed: only what is given stays, under the new name, and its place in the other lists goes along.
        let f = mine(&f, Some("Frieren"), "Frieren S2", &t(&["frn"]), "free ran").unwrap();
        assert_eq!((lines(&f, TYPING), of(&f, WORDS, "Frieren S2"), lines(&f, SPELLING)), (t(&["Frieren S2 = frn"]), t(&["Frieren S2 = free ran"]), t(&["later", "Frieren S2"])));
        assert!(of(&f, WORDS, "Frieren").is_empty() && lines(&f, WORDS).len() == 3, "{f}");
        // Saved with no change: the file is the same.
        assert_eq!(mine(&f, Some("Frieren S2"), "Frieren S2", &t(&["frn"]), "free ran").unwrap(), f);
        assert_eq!(mine(FILE, Some("DK"), "DK", &[], "erakantos").unwrap(), FILE);
        // Its last part goes: the word stays, as one that is right.
        let g = mine(FILE, Some("Leovanna"), "Leovanna", &[], "").unwrap();
        assert_eq!((of(&g, WORDS, "Leovanna"), lines(&g, SPELLING)), (vec![], t(&["Leovanna"])));
        // And out with all it has.
        let f = gone(&f, "Frieren S2").unwrap();
        assert!(!f.contains("Frieren S2") && lines(&f, WORDS).len() == 2 && gone(&f, "Frieren S2").is_err() && mine(&f, Some("Frieren S2"), "x", &[], "").is_err());
    }

    #[test]
    fn two_lines_of_one_word_are_one_and_hard_words_are_refused() {
        let two = "[words]\nPZG = punex|pune x\nDK = dk\nPZG = pzg|p z g\n";
        assert_eq!(mine(two, Some("PZG"), "PZG", &[], "punex|pune x|pzg|p z g").unwrap(), two, "opened and closed");
        assert_eq!(mine(two, Some("PZG"), "PZG", &[], "punex|pzg|p z g|pune six").unwrap(), "[words]\nPZG = punex|pzg|p z g|pune six\nDK = dk\n");
        assert_eq!(gone(two, "PZG").unwrap(), "[words]\nDK = dk\n");
        for (w, t, h) in [("", "a", ""), ("two/words", "", ""), ("x", "two words", ""), ("x", "", "p z g"), ("x", "", "(open"), ("a = b", "", "ab"), ("[x]", "", "ab"), ("a\nb", "ab", "")] {
            assert!(mine(two, None, w, &[t.to_string()], h).is_err(), "{w:?} {t:?} {h:?}");
        }
    }

    #[test]
    fn a_word_taken_out_comes_back_with_all_it_had() {
        let f = "[typing]\nFrieren = frn\n\n[words]\nFrieren = free ran\nDK = dk\n\n[spelling]\nFrieren\n\n[prioritise]\nFrieren\n";
        let all = |f: &str| [TYPING, WORDS, SPELLING, PRIORITISE].map(|s| in_section(f, s).map(String::from).collect::<std::collections::BTreeSet<_>>());
        let lines: Vec<(String, String)> = [(TYPING, "Frieren = frn"), (WORDS, "Frieren = free ran"), (SPELLING, "Frieren"), (PRIORITISE, "Frieren")].map(|(s, l)| (s.into(), l.into())).into();
        let out = gone(f, "Frieren").unwrap();
        assert!(!out.contains("Frieren"));
        let back = again(&out, &lines).unwrap();
        assert_eq!(all(&back), all(f));
        assert_eq!(again(&back, &lines).unwrap(), back, "twice changes nothing");
        for (s, l) in [("commands", "x = y"), (WORDS, "[x]"), (WORDS, "a\nb"), (SPELLING, "")] { assert!(again(f, &[(s.into(), l.into())]).is_err(), "{s} {l:?}"); }
    }

    #[test]
    fn two_words_and_digits_can_be_added_and_speech_writes_them_so() {
        let f = mine(&mine("", None, "Life OS", &[], "").unwrap(), None, "GPT5", &[], "").unwrap();
        assert_eq!(in_section(&f, PRIORITISE).collect::<Vec<_>>(), ["Life OS", "GPT5"]);
        assert_eq!(mine(&f, None, "Life OS", &[], "").unwrap(), f);
        assert_eq!(text::Rules::parse(&f).fix("open life os and gpt5"), "open Life OS and GPT5");
    }

    #[test]
    fn claude_gets_the_words_and_what_was_heard_in_plain_letters() {
        let f = "[typing]\nbecause = bc\n[words]\nPZG = punex|p z g\nCLAUDE.md = claude dot md|claude\\.md\nPR = p\\.? ?r\nC plus = c\\+\\+\n[spelling]\nMochi\n[prioritise]\nLife OS\nMochi\n[commands]\npr = p r\n";
        assert_eq!(told(f), "<dictionary>\nMochi\nLife OS\nC plus\nPR\nCLAUDE.md\nPZG\nbecause\n</dictionary>\n<misheard_before>\nc++: C plus\nclaude dot md, claude.md: CLAUDE.md\npunex: PZG\n</misheard_before>\n");
        assert_eq!((told(""), told("[prioritise]\nMochi\n")), (String::new(), "<dictionary>\nMochi\n</dictionary>\n".into()));
        // One learned from the last dictation is there, and of a very long list the newest stay.
        assert!(told(&learn(f, "tovana", "Leovanna").unwrap()).contains("\ntovana: Leovanna\n"));
        let long = (0..5000).fold(String::from("[spelling]\n"), |t, i| t + &format!("word{i}\n"));
        let t = told(&long);
        assert!(t.chars().count() < 3100 && t.contains("word4999\n") && !t.contains("word0\n"));
    }

    #[test]
    fn learning_adds_a_form_or_a_fix() {
        let f = learn(FILE, "Tovana", "Leovanna").unwrap();
        assert!(f.contains("Leovanna = leovana|tovana\r\n"));
        let f = learn(&f, "c++", "C plus").unwrap();
        assert!(f.contains("C plus = c\\+\\+\r\n"), "{f:?}");
        assert!(learn(FILE, "leovanna", "Leovanna").is_err());
        assert!(learn(FILE, "p", "PR").is_err() && learn(FILE, "p.r", "PR").is_err(), "pieces of letters");
        // The new form works in the engine.
        assert_eq!(text::Rules::parse(&f).fix("ask tovana"), "ask Leovanna");
    }
}

/// For fuzz.rs: what this module does with the text of a file.
#[cfg(test)]
pub(crate) fn shake(g: &mut crate::fuzz::Gen, t: &str) {
    let (w, x) = (g.word(), g.word());
    g.run("shown", || drop(shown(t)));
    g.edit("add_typing", t, 1, || add_typing(t, &w, &x));
    g.edit("add_spelling", t, 1, || add_spelling(t, &w));
    g.edit("learn", t, 1, || learn(t, &w, &x));
    g.run("mine", || drop(mine(t, Some(&x), &w, std::slice::from_ref(&x), &w)));
    g.run("gone", || drop(gone(t, &w)));
    g.run("told", || drop(told(t)));
    g.run("again", || drop(again(t, &[(WORDS.into(), x.clone())])));
}
