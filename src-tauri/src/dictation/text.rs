//! Text clean-up after speech to text: fillers out, spoken commands, word fixes from the word list (own.rs),
//! and the user's chat style for every app: lowercase, and a sentence keeps its end.
//! Ported from the old Hub's Dictation.cs.

use fancy_regex::{Captures, Regex};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::SystemTime;

fn re(p: &str) -> Regex {
    Regex::new(p).expect("bad built-in pattern")
}

fn rep(r: &Regex, s: &str, with: &str) -> String {
    // replace_all panics past the backtrack limit, and release aborts on panic: keep the text instead.
    r.try_replacen(s, 0, with).map_or_else(|_| s.to_owned(), |c| c.into_owned())
}

/// Word fixes, from the word list.
#[derive(Default)]
pub struct Rules {
    terms: Vec<(Regex, String)>,
    /// `[prioritise]` words of 5 letters or more, lower case and as written: a heard word close to one becomes it.
    near: Vec<(Vec<char>, String)>,
    /// The Dictionary as Claude reads it.
    pub told: String,
}

/// A spoken form, matched as a whole word.
fn word(spoken: &str) -> Result<Regex, fancy_regex::Error> {
    Regex::new(&format!(r"(?i)(?<![\w/.-])(?:{spoken})(?![\w-])"))
}

/// A short name in capitals is heard letter by letter too, "p z g" for PZG, so the list holds whole words only.
fn letters(written: &str) -> String {
    let caps = written.strip_suffix('s').unwrap_or(written);
    if !(2..=4).contains(&caps.len()) || !caps.bytes().all(|b| b.is_ascii_uppercase()) { return String::new(); }
    let one: Vec<String> = written.chars().map(String::from).collect();
    format!(r"|{}\.|{}", one.join(r"\."), one.join("[. ]{1,2}"))
}

/// `[section]` headers, `#` notes and blank lines; yields (section, line).
pub(super) fn lines(text: &str) -> Vec<(String, &str)> {
    let mut section = String::new();
    let mut out = Vec::new();
    for l in text.lines().map(str::trim) {
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if l.starts_with('[') {
            section = l.trim_matches(['[', ']']).to_lowercase();
            continue;
        }
        out.push((section.clone(), l));
    }
    out
}

impl Rules {
    #[cfg(test)]
    pub fn parse(words: &str) -> Self { Self::of(words, true) }
    /// `slash`: whether "slash review" writes /review (the setting `dictation_commands`).
    fn of(words: &str, slash: bool) -> Self {
        let mut r = Rules { told: super::words::told(words), ..Rules::default() };
        for (section, l) in lines(words) {
            // Typed fixes and the spell checker's own words: for the page, never for speech.
            if section == TYPING || section == SPELLING || section == "commands" && !slash {
                continue;
            }
            if section == PRIORITISE {
                if l.chars().all(char::is_alphabetic) && l.chars().count() >= 5 {
                    r.near.push((l.to_lowercase().chars().collect(), l.to_string()));
                } else if let Ok(x) = word(&fancy_regex::escape(l)) {
                    r.terms.push((x, l.to_string()));
                }
                continue;
            }
            let Some((written, heard)) = l.split_once(" = ") else {
                super::log(&format!("words: no ' = ' in: {l}"));
                continue;
            };
            let (written, heard) = (written.trim(), heard.trim());
            let made = if section == "commands" {
                word(&format!(r"(?:forward )?slash[ ,]+(?:the )?(?:{heard})|/ ?(?:{heard})")).map(|x| (x, format!("/{written}")))
            } else {
                word(&format!("{heard}{}", letters(written))).map(|x| (x, written.to_string()))
            };
            match made {
                Ok(t) => r.terms.push(t),
                Err(e) => super::log(&format!("words: bad line: {l}: {e}")),
            }
        }
        r
    }

    /// Whether a heard pattern works, for the editor: it reads, and it needs at least one letter. An empty form, as in
    /// "leovana|", is heard between any two words.
    pub fn check(heard: &str) -> bool { word(heard).is_ok_and(|r| r.is_match("").is_ok_and(|empty| !empty)) }

    pub fn fix(&self, s: &str) -> String {
        static IA: LazyLock<Regex> = LazyLock::new(|| re(r"\bIA\b"));
        let mut s = rep(&IA, &spoken(s), "ai");
        for (r, w) in &self.terms {
            // `$` in a fix is literal text, not a group.
            // A pattern too hard for this text is left out: `replace_all` would end the dictation.
            if let Ok(new) = r.try_replacen(&s, 0, fancy_regex::NoExpand(w)) { s = new.into_owned(); }
        }
        if self.near.is_empty() {
            return s;
        }
        static W: LazyLock<Regex> = LazyLock::new(|| re(r"\p{L}+"));
        W.replace_all(&s, |c: &Captures<str>| {
            let heard = c.get(0).unwrap().as_str();
            let h: Vec<char> = heard.to_lowercase().chars().collect();
            self.near.iter().find(|(p, _)| close(&h, p)).map_or_else(|| heard.to_string(), |(_, w)| w.clone())
        })
        .into_owned()
    }
}

/// True when a heard word is a prioritised word or one or two letters off it: same first letter, 5 letters
/// or more, at most one edit per 5 letters. "eracantose" is "erakantos"; "thanks" is not "thanatos".
fn close(heard: &[char], word: &[char]) -> bool {
    if heard.len() < 5 || heard.first() != word.first() || heard.len().abs_diff(word.len()) > 2 {
        return false;
    }
    // Levenshtein distance, one row at a time.
    let mut row: Vec<usize> = (0..=word.len()).collect();
    for (i, a) in heard.iter().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, b) in word.iter().enumerate() {
            let next = (row[j + 1] + 1).min(row[j] + 1).min(prev + (a != b) as usize);
            prev = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[word.len()] <= heard.len().max(word.len()) / 5
}

/// The section of words to favour, one word or phrase a line.
pub const PRIORITISE: &str = "prioritise";
/// His own autocorrect pairs, and words the spell checker should accept (words.rs).
pub const TYPING: &str = "typing";
pub const SPELLING: &str = "spelling";

/// A spoken full stop: a mark the chat style keeps, turned into "." at the end of `clean`.
const STOP: char = '\u{F8FF}';

/// The folder with the word list of before: `dictation` beside the exe, else the repo's copy. It is only read (own.rs).
pub(super) fn old_dir() -> PathBuf {
    let beside = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("dictation")));
    match beside {
        Some(d) if d.join("words.txt").exists() => d,
        _ => Path::new(env!("CARGO_MANIFEST_DIR")).join("dictation"),
    }
}

/// The rules, read again when his word file changed, so edits need no restart. While it cannot be read the last ones stay.
pub fn rules() -> std::sync::Arc<Rules> {
    static CACHE: Mutex<Option<((SystemTime, bool), std::sync::Arc<Rules>)>> = Mutex::new(None);
    let slash = super::settings()["dictation_commands"].as_bool().unwrap_or(true);
    let now = (std::fs::metadata(super::own::path()).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH), slash);
    let mut c = CACHE.lock().unwrap();
    if let Some((s, r)) = c.as_ref() {
        if *s == now {
            return r.clone();
        }
    }
    let list = match super::own::read() {
        Ok(t) => t,
        Err(_) => return c.as_ref().map_or_else(|| std::sync::Arc::new(Rules::of(&super::own::whole(""), slash)), |(_, r)| r.clone()),
    };
    let r = std::sync::Arc::new(Rules::of(&list, slash));
    *c = Some((now, r.clone())); // written meanwhile: then it is read once more
    r
}

/// Filler words out: um, uh, hum, hmm, mm, er, ah, eh. In Portuguese "um" is a word ("um clipe novo"): between words it
/// goes only when the text is clearly English, else only before a stop or the end.
pub fn unfill(raw: &str) -> String {
    static UM: LazyLock<Regex> = LazyLock::new(|| re(r"(?<![\p{L}\p{N}])[Uu]m(?![\p{L}\p{N}'-])[,.]?\s*"));
    static FILL: LazyLock<Regex> = LazyLock::new(|| {
        re(r"(?i)(?<![\p{L}\p{N}])(?:u{2,}m+|um{2,}|um(?=[,.!?]|\s*$)|u+h+|uhm+|hu+m+|h+m+|m{2,}|erm+|er|a+h|eh+)(?![\p{L}\p{N}'])[,.]?\s*")
    });
    static SPACE_PUNCT: LazyLock<Regex> = LazyLock::new(|| re(r"\s+([,.!?])"));
    static EDGES: LazyLock<Regex> = LazyLock::new(|| re(r"^[\s,.]+|[\s,]+$|[ \t]{2,}"));
    let s = raw.trim();
    let upper = s.chars().next().is_some_and(char::is_uppercase);
    let s = rep(&FILL, s, "");
    let (pt, en) = lean(&s);
    let s = if en >= 2 && en > pt { rep(&UM, &s, "") } else { s };
    let s = rep(&SPACE_PUNCT, &s, "$1");
    let s = EDGES.replace_all(&s, |c: &Captures<str>| {
        let m = c.get(0).unwrap();
        if m.start() == 0 || m.end() == s.len() { "" } else { " " }
    }).trim().to_string();
    if upper { capitalize(&s) } else { s }
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Spoken editing commands, done in code: "new line", "question mark", "scratch that".
fn spoken(s: &str) -> String {
    static RULES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        [
            // "scratch that" takes back the words before it in its sentence, or the whole sentence before when it starts one.
            (r"(?i)(?:^|(?<=[.?!\n]))[^.?!\n]*[.?!]\s*(?:scratch that|delete that|apaga isso|esquece isso)\b[\s,.!]*", " "),
            (r"(?i)(?:^|(?<=[.?!\n]))[^.?!\n]*?[\s,.]*\b(?:scratch that|delete that|apaga isso|esquece isso)\b[\s,.!]*", " "),
            (r"(?i)[\s,.]*\b(?:new paragraph|novo par[aá]grafo)\b[\s,.]*", "\n\n"),
            (r"(?i)[\s,.]*\b(?:new ?line|next line|nova linha|pr[oó]xima linha|pula linha)\b[\s,.]*", "\n"),
            (r"(?i)[\s,.]*\b(?:question mark|ponto de interroga[cç][aã]o)\b[\s,.]*", "? "),
            (r"(?i)[\s,.]*\b(?:exclamation mark|exclamation point|ponto de exclama[cç][aã]o)\b[\s,.]*", "! "),
            (r"(?i)[\s,.]*\b(?:comma|v[ií]rgula)\b[\s.]*", ", "),
            // [ \t] not \s: a "new line" just before must stay.
            (r"(?i)[ \t,.]*\b(?:full stop|ponto final)\b[ \t,.]*", "\u{F8FF} "),
            // "period" is a word too ("a trial period", "a period of time"): those are hidden, the rest are full stops.
            (r"(?i)\b(a|the|this|that|each|every|any|one|trial|grace|same|whole|long|short|waiting|time|per)(\s+)period\b", "$1$2\u{E000}"),
            (r"(?i)\bperiod(\s+of\b)", "\u{E000}$1"),
            (r"(?i)[ \t,.]*\bperiod\b[ \t,.]*", "\u{F8FF} "),
            (r"\x{E000}", "period"),
            (r"[ \t]+\n", "\n"),
            (r"\n[ \t]+", "\n"),
        ]
        .into_iter()
        .map(|(p, w)| (re(p), w))
        .collect()
    });
    let mut s = s.to_string();
    for (r, w) in RULES.iter() {
        s = rep(r, &s, w);
    }
    s.trim().to_string()
}

pub fn tokens(s: &str) -> Vec<String> {
    static T: LazyLock<Regex> = LazyLock::new(|| re(r"[\p{L}\p{N}]+"));
    let low = s.to_lowercase();
    T.find_iter(&low).filter_map(Result::ok).map(|m| m.as_str().to_string()).collect()
}

const FILLERS: &[&str] = &["um", "uh", "uhm", "umm", "hum", "hmm", "hm", "mm", "ah", "eh", "er"];

/// Short noise the model turns into a polite phrase.
const NOISE: &[&str] = &["thank you", "thanks", "thank you very much", "you", "bye", "obrigado", "obrigada", "okay", "ok"];

/// True when a dictation should give no text: too little voice, or a short "Thank you."-type phrase.
pub fn is_noise(raw: &str, voice_secs: f32) -> bool {
    voice_secs < 0.2 || (voice_secs < 0.6 && NOISE.contains(&tokens(raw).join(" ").as_str()))
}

const PT_WORDS: &str = "de que não uma para pra você voce eu está tá com mas os as do da no na em se por ele ela vou dá também isso ok \
    muito já então aqui ainda pode posso preciso queria quando onde como porque nós gente fazer fiz abri";
const EN_WORDS: &str = "the and is are to of in it that this you was for with have i we what on not but they will can would should do does did my your \
    so just about there here when where how why because";

pub fn is_portuguese(t: &str) -> bool {
    let (pt, en) = lean(t);
    pt > en
}

/// How many words speak for Portuguese, and how many for English.
fn lean(t: &str) -> (usize, usize) {
    let pw: Vec<&str> = PT_WORDS.split_whitespace().collect();
    let ew: Vec<&str> = EN_WORDS.split_whitespace().collect();
    let toks = tokens(t);
    let mut pt = toks.iter().filter(|w| pw.contains(&w.as_str())).count();
    let en = toks.iter().filter(|w| ew.contains(&w.as_str())).count();
    pt += t.chars().filter(|c| "ãõçáéíóúâêôà".contains(*c)).count() * 2;
    (pt, en)
}

/// Keep a word's capitals only for acronyms (PR, DK, NPC), mixed case (GitHub) and CLAUDE.md; lowercase the rest.
fn lower(s: &str) -> String {
    static W: LazyLock<Regex> = LazyLock::new(|| re(r"[\p{L}\p{N}_#.+'/-]+"));
    W.replace_all(s, |c: &Captures<str>| {
        let w = c.get(0).unwrap().as_str();
        let letters: String = w.chars().filter(|c| c.is_alphabetic()).collect();
        if letters.is_empty() {
            return w.to_string();
        }
        let all_caps = letters == letters.to_uppercase();
        let tail: String = letters.chars().skip(1).collect();
        if (all_caps && letters.chars().count() >= 2 && letters != "OK") || (!all_caps && tail != tail.to_lowercase()) {
            return w.to_string();
        }
        w.to_lowercase()
    })
    .into_owned()
}

/// Under four words is a name or a search, not a sentence, and a slash command ends with its own last letter: no full stop there.
fn end(s: &str) -> String {
    let (s, bare) = (s.trim(), s.trim().trim_end_matches('.'));
    let short = tokens(bare).len() < 4 && !bare.contains(['?', '!', '\n', STOP]) && !bare.contains(". ");
    let command = bare.split_whitespace().last().is_some_and(|w| w.starts_with('/'));
    if short || command { bare } else { s }.to_string()
}

/// English chat style: lowercase, and each sentence keeps its end as the model heard it.
pub fn en_style(s: &str) -> String {
    static RULES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        [
            (r"(?:\.\.\.|…)[ \t]*(?=\r?\n|$)", "."),
            (r"\.\.\.|…", ","),
            (r",\s*,", ","),
        ]
        .into_iter()
        .map(|(p, w)| (re(p), w))
        .collect()
    });
    let mut s = lower(s);
    for (r, w) in RULES.iter() {
        s = rep(r, &s, w);
    }
    end(&s)
}

/// Portuguese chat style: lowercase, sentences keep their end like English, none of ! : quotes dashes brackets.
/// A new line only on "nova linha": the user did not want each sentence on its own line (2026-12-18).
pub fn pt_style(s: &str) -> String {
    static IA: LazyLock<Regex> = LazyLock::new(|| re(r"\bIA\b"));
    static SERVER: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)servidor de testes"));
    static RULES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        [(r"(?:\.\.\.|…)[ \t]*(?=\r?\n|$)", "."), (r"\.\.\.|…", " "), (r"[—–]", " "), (r#"[:"“”()\[\]]"#, ""), (r"[.!]+(?=[ \t]|\r?\n|$)", "."), (r",\s*,", ",")]
            .into_iter()
            .map(|(p, w)| (re(p), w))
            .collect()
    });
    let s = rep(&SERVER, &rep(&IA, s, "ai"), "test server");
    let mut s = lower(&s);
    for (r, w) in RULES.iter() {
        s = rep(r, &s, w);
    }
    end(&s.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n"))
}

/// The whole clean-up.
pub fn clean(raw: &str, rules: &Rules) -> String {
    let t = rules.fix(&unfill(raw));
    let toks = tokens(&t);
    if toks.iter().all(|w| FILLERS.contains(&w.as_str())) {
        return String::new();
    }
    let pt = is_portuguese(&t);
    let mut r = t.clone();
    if !t.contains('\n') {
        r = r.split(['\r', '\n']).map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(if pt { ". " } else { ", " });
    }
    let r = rules.fix(&r);
    let r = if pt { pt_style(&r) } else { en_style(&r) };
    r.replace(STOP, ".").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Rules {
        Rules::parse(&crate::dictation::own::whole(""))
    }

    #[test]
    fn a_pattern_that_is_too_much_work_is_left_out() {
        let (hard, said) = ("(?:a+(?=a)|a+)+b", "a".repeat(40));
        assert!(word(hard).unwrap().try_replacen(&said, 0, "x").is_err());
        let r = Rules::parse(&format!("[words]\nx = {hard}\nPR = pull request\n"));
        assert_eq!(r.fix(&format!("{said} pull request")), format!("{said} PR"));
    }

    #[test]
    fn removes_fillers() {
        assert_eq!(unfill("Um, so I think, uh, we should go."), "So I think, we should go.");
        assert_eq!(unfill("Hmm, ok then"), "Ok then");
        assert_eq!(unfill("I like it, eh"), "I like it");
        // Portuguese "um" before a word stays.
        assert_eq!(unfill("Eu quero um clipe novo"), "Eu quero um clipe novo");
        assert_eq!(unfill("Eu quero, hum, um clipe"), "Eu quero, um clipe");
        assert_eq!(unfill("um"), "");
        // Parakeet hears a short hum as "Mm."; it was pasted as "mm".
        assert_eq!(unfill("Mm."), "");
        assert_eq!(unfill("Mmm, ok then"), "Ok then");
        // In English it goes between words too; one word of English is not enough to say so.
        assert_eq!(unfill("So um I think we should um go"), "So I think we should go");
        assert_eq!(unfill("Um abraço to him"), "Um abraço to him");
        assert_eq!(unfill("I need the UM file and it is here"), "I need the UM file and it is here");
        assert_eq!(unfill("I do not have an um-brella with me"), "I do not have an um-brella with me");
    }

    #[test]
    fn fixes_words() {
        let r = rules();
        assert_eq!(r.fix("open a pull request for erakantos"), "open a PR for Erakantos");
        for heard in ["eracontos", "eracantose", "erake antos", "Erakantos"] { assert_eq!(r.fix(&format!("play {heard} now")), "play Erakantos now"); }
        assert_eq!(r.fix("the dk update"), "the DK update");
        // Seen by the checks of version 13.
        assert_eq!(r.fix("the win win hawk styler, the time plate and the apt updates"), "the windhawk styler, the time played and the app updates");
        assert_eq!(r.fix("run slash code review now"), "run /code-review now");
        assert_eq!(Rules::of(&crate::dictation::own::whole(""), false).fix("run slash test now"), "run slash test now");
        assert_eq!(r.fix("edit claude dot md"), "edit CLAUDE.md");
        assert_eq!(r.fix("ask leovana"), "ask Leovanna");
        // Seen from Parakeet on the user's Portuguese dictations.
        assert_eq!(r.fix("trocas com esses Pug Fixes"), "trocas com esses bug fixes");
        assert_eq!(r.fix("um plug fix"), "um bug fix");
        assert_eq!(r.fix("com o Kabura e o Thanos diz agora"), "com o kabura e o thanatos agora");
        assert_eq!(r.fix("mando pro Florin"), "mando pro floren");
        // Whole words only.
        assert_eq!(r.fix("the gpus"), "the gpus");
        assert_eq!(r.fix("first line new line second"), "first line\nsecond");
        assert_eq!(r.fix("first line, newline second"), "first line\nsecond"); // the model writes it both ways
        assert_eq!(r.fix("Hello there. Scratch that. Bye."), "Bye.");
        assert_eq!(r.fix("I like cats. I like dogs scratch that I like birds."), "I like cats. I like birds.");
    }

    #[test]
    fn the_list_holds_whole_words_and_letters_still_work() {
        let file = crate::dictation::own::whole("");
        let here: Vec<_> = lines(&file).into_iter().filter(|(s, _)| s == "words").collect();
        assert!(here.len() > 40);
        for (_, l) in here {
            let (_, heard) = l.split_once(" = ").unwrap();
            assert!(heard.split('|').all(|f| !crate::dictation::words::pieces(f)), "pieces of letters: {l}");
        }
        let r = rules();
        for (said, want) in [("open the p r.", "open the PR."), ("open the P.R. now", "open the PR now"), ("two p.r.s", "two PRs"), ("the p z g client", "the PZG client"), ("the g l a one", "the GLA one")] { assert_eq!(r.fix(said), want); }
        // A file of before, with its pieces and patterns, works as it did.
        let old = Rules::parse("[words]\nPR = pull request|p\\.r\\.|p r|pr|pi ?ar\nDK = erakantos|dk\nbug fix = pl?ug fix\n");
        assert_eq!(old.fix("a p r, a pi ar and a pug fix for erakantos"), "a PR, a PR and a bug fix for DK");
    }

    #[test]
    fn chat_style() {
        assert_eq!(en_style("Hello there. How are you? I opened the PR on GitHub."), "hello there. how are you? i opened the PR on GitHub.");
        assert_eq!(pt_style("Oi, tudo bem? Abri o PR. Valeu!"), "oi, tudo bem? abri o PR. valeu.");
        assert_eq!(en_style("I walked to St. James's Park and it was version 1.5..."), "i walked to st. james's park and it was version 1.5.");
        // A few words may be a search or a name, and a command keeps its last letter.
        assert_eq!(en_style("Dark jeans."), "dark jeans");
        assert_eq!(en_style("Yes. Do it."), "yes. do it.");
        assert_eq!(en_style("Edit CLAUDE.md."), "edit CLAUDE.md");
        assert_eq!(en_style("When you are done run /code-review."), "when you are done run /code-review");
        assert_eq!(pt_style("Bom dia."), "bom dia");
        assert!(is_portuguese("Eu queria saber se você pode vir"));
        assert!(!is_portuguese("I want to know if you can come"));
    }

    #[test]
    fn cleans_whole() {
        let r = rules();
        assert_eq!(clean("Um, can you open the pull request?", &r), "can you open the PR?");
    }

    #[test]
    fn spoken_marks_survive_the_chat_style() {
        let r = rules();
        assert_eq!(clean("I finished the report full stop then I went home full stop", &r), "i finished the report. then i went home.");
        assert_eq!(clean("The build passed period ship it now period", &r), "the build passed. ship it now.");
        assert_eq!(clean("Ship it now period new line also run the tests.", &r), "ship it now.\nalso run the tests.");
        assert_eq!(clean("It took a long period of time.", &r), "it took a long period of time.");
        assert_eq!(clean("Ship it full stop", &r), "ship it."); // a stop that was said always stays
        assert_eq!(clean("The trial period ends today", &r), "the trial period ends today");
        assert_eq!(clean("Terminei o relatório ponto final amanhã eu mando", &r), "terminei o relatório. amanhã eu mando");
        assert_eq!(clean("Send it to Leovanna comma and Hectorque question mark", &r), "send it to leovanna, and hectorque?");
    }

    #[test]
    fn prioritised_words_win_when_close() {
        let r = Rules::parse("[words]\nLeovanna = leovana\n[prioritise]\nerakantos\nthanatos\nLife OS\nDK\n");
        assert_eq!(r.fix("ask leovana"), "ask Leovanna");
        assert_eq!(r.fix("open eracantose and thanatus"), "open erakantos and thanatos");
        assert_eq!(r.fix("I like life os"), "I like Life OS");
        // Common words stay: too short, another first letter, or too far.
        assert_eq!(r.fix("thanks, the thing is dk, tanatos"), "thanks, the thing is DK, thanatos");
        assert!(!close(&['h', 'e', 'n', 'r', 'i', 'k'], &"hectorque".chars().collect::<Vec<_>>()));
    }

    #[test]
    fn drops_noise() {
        assert!(is_noise("Thank you.", 0.5));
        assert!(!is_noise("Thank you.", 0.8));
        assert!(is_noise("Hello", 0.1));
        assert!(!is_noise("Hello", 0.5));
    }
}
