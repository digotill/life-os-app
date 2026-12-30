//! Tries to break everything that reads or changes a text file. Each file of `tests/sample` is damaged in many ways, and each
//! module runs its own functions over it (`shake`, at the end of the module). Nothing may panic, as a panic ends the app. Nothing
//! may take seconds, and a change of one line keeps all others.
//! The same numbers come each time. `LIFEOS_FUZZ=300 rust-test.sh fuzz::` does more rounds, `LIFEOS_FUZZ_FROM=77` begins at that one.

use std::{collections::HashMap, panic::{catch_unwind, AssertUnwindSafe}, path::{Path, PathBuf}, time::{Duration, Instant}};

const SLOW: Duration = Duration::from_millis(400);
/// `LIFEOS_FUZZ_TIME=1` with `--nocapture` prints what takes long.
fn tell() -> bool { std::env::var_os("LIFEOS_FUZZ_TIME").is_some() }

pub struct Gen { s: u64, at: String, limit: Duration, pub bad: Vec<String> }

/// Words that the user, another program or a broken disk could put anywhere.
const WORDS: &[&str] = &[
    "", " ", "\t", "Milk", "every 2 days", "last 2026-12-18", "photo x.jpg", "note a · b", "https://a.example/?q=1&r=[x]", "www.a.example", " · ", "·", ": ", ":", "::", "## ", "## Goals", "### Answer", "#", "# ", "- ", "-", "* ", "+ ", "- [ ] ", "- [x] ", "[", "[ ]", "[x]", "[x", "]", "(", ")", "()", "(2026-12-22)", "/", "\\", "\\n", "|", "→", "->", "%", "%Y", "{", "}", "\"", "'", "`", "£", "£5", "R$ 1.234", "&#x1F600;", "&amp", "&#99999999999;", "<b>",
    "0", "-1", "5/0", "0/0", "1e999", "-0.0", "NaN", "inf", "-inf", "99999999999999999999999", "18446744073709551615", "4294967295", "4294967296", "2147483647", "-2147483648", "9223372036854775807", "-9223372036854775808", "1.234.567,89", "1,2,3", "٣", "½", "²", "1٣",
    "2026-02-31", "2026-02-29", "2028-02-29", "0000-00-00", "0000-01-01", "99999-01-01", "+99999-01-01", "+262142-12-31", "-262143-01-01", "9999-12-31", "0001-01-01", "02-29", "12-25", "2026-12", "2026-13", "+262142-12", "24:00", "23:59", "00:00", "25:61", "23:59:60", "7:5", "31/12/9999", "1/1/1", "2027-03-28 01:30", "2026-10-25 01:30",
    "\0", "\u{feff}", "\u{200b}", "\u{200d}", "\u{202e}abc", "\u{2066}x\u{2069}", "\u{a0}", "\u{3000}", "\u{85}", "\u{2028}", "\r", "\n", "\r\n", "\n\n## ", "👨\u{200d}👩\u{200d}👧\u{200d}👦", "🇬🇧", "👍🏽", "e\u{301}\u{302}\u{303}", "\u{301}", "ẞ", "ß", "İ", "ŉ", "ﬃ", "Ⱥ", "漢字かな交じり文", "한국어", "ปี่", "é", "ã", "“”", "…",
    "Mon", "Mon, Thu 18:00", "3x8", "60x8, 60x8", "FREQ=DAILY;INTERVAL=4294967295", "FREQ=YEARLY;INTERVAL=2147483647", "FREQ=WEEKLY;BYDAY=-2147483648MO", "FREQ=MONTHLY;BYDAY=-2147483648MO;BYSETPOS=-2147483648", "FREQ=DAILY;COUNT=0", "FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=30", "FREQ=DAILY;UNTIL=99991231T235959Z", "BYDAY=é", "FREQ=WEEKLY;BYDAY=漢", "kind: x", "days 27 to 3",
];

const JOINTS: &[&str] = &[" · ", ": ", ":", " ", "", "/", "-", ",", ";", "=", "(", ")", "\t"];

impl Gen {
    pub fn new(seed: u64) -> Gen { Gen { s: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03, at: String::new(), limit: Duration::from_secs(10), bad: vec![] } }
    fn next(&mut self) -> u64 { self.s ^= self.s << 13; self.s ^= self.s >> 7; self.s ^= self.s << 17; self.s.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 7 }
    pub fn below(&mut self, n: usize) -> usize { if n == 0 { 0 } else { (self.next() % n as u64) as usize } }
    pub fn yes(&mut self) -> bool { self.below(2) == 0 }
    pub fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str { of[self.below(of.len())] }
    /// Something he could have typed: one odd word or a few.
    pub fn word(&mut self) -> String {
        let mut w = String::from(self.pick(WORDS));
        for _ in 0..self.below(4) { w.push_str(self.pick(JOINTS)); w.push_str(self.pick(WORDS)); }
        w
    }
    pub fn day(&mut self) -> String { if self.yes() { self.pick(&["2026-12-22", "2026-02-28", "2027-03-28", "2026-10-25", "2028-02-29", "0001-01-01", "9999-12-31", "+262142-12-31", "-262143-01-01"]).into() } else { self.word() } }
    /// A line of the text with its number, as the page sends it. Nearly always one of a list.
    pub fn line(&mut self, t: &str) -> (usize, String) {
        let n = t.lines().count();
        let from = self.below(n);
        let near = t.lines().enumerate().skip(from).take(200);
        let hit = near.clone().find(|(_, l)| crate::notes::item(l).is_some()).or(t.lines().enumerate().nth(from));
        hit.map_or((0, String::new()), |(i, l)| (i, l.into()))
    }
    fn note(&mut self, what: String) { if self.bad.len() < 60 { self.bad.push(format!("{what} [{}]", self.at)); } }

    /// Runs `f` and writes down when it panics or takes too long.
    pub fn run<T>(&mut self, name: &str, f: impl FnOnce() -> T) -> Option<T> {
        let start = Instant::now();
        let got = catch_unwind(AssertUnwindSafe(f));
        if start.elapsed() > SLOW && tell() { eprintln!("  {name} {:?} {}", start.elapsed(), self.at); }
        if start.elapsed() > self.limit { self.note(format!("SLOW {name}: {:?}", start.elapsed())); }
        match got {
            Ok(v) => Some(v),
            Err(e) => {
                let said = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                self.note(format!("PANIC {name}: {}", said.chars().take(200).collect::<String>()));
                None
            }
        }
    }

    /// The same for a change of the text: all but `lose` of its lines must still be there. Gives the new text.
    pub fn edit(&mut self, name: &str, before: &str, lose: usize, f: impl FnOnce() -> Result<String, String>) -> String {
        let Some(Ok(after)) = self.run(name, f) else { return before.into() };
        let mut left: HashMap<&str, i32> = HashMap::new();
        for l in after.lines() { *left.entry(l.trim()).or_default() += 1; }
        let gone: Vec<&str> = before.lines().map(str::trim).filter(|l| !l.is_empty() && { let n = left.entry(l).or_default(); *n -= 1; *n < 0 }).collect();
        // A heading or a field that stands there twice is changed in both places: that counts as one. Two list items are two.
        let mut seen = std::collections::HashSet::new();
        let gone: Vec<&str> = gone.into_iter().filter(|l| crate::notes::item(l).is_some() || seen.insert(*l)).collect();
        if gone.len() > lose { self.note(format!("LOST {name}: {} lines, such as {:?}", gone.len(), gone.iter().take(3).map(|l| l.chars().take(80).collect::<String>()).collect::<Vec<_>>())); }
        after
    }

    /// Two texts that must be the same, but for the white space in a line: a save tidies that.
    pub fn same(&mut self, name: &str, a: &str, b: &str) {
        let even = |t: &str| t.replace('\r', "").lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n");
        let (a, b) = (even(a), even(b));
        if a.trim_end() == b.trim_end() { return; }
        let at = a.lines().zip(b.lines()).position(|(x, y)| x != y).unwrap_or(a.lines().count().min(b.lines().count()));
        let l = |t: &str| t.lines().nth(at).map(|l| l.chars().take(80).collect::<String>());
        self.note(format!("OTHER {name}: line {at} {:?} and {:?}", l(&a), l(&b)));
    }

    fn damage(&mut self, was: &[u8]) -> Vec<u8> {
        let mut b = was.to_vec();
        for _ in 0..=self.below(3) {
            let kind = self.below(14);
            self.at.push_str(&format!(" d{kind}"));
            let at = self.below(b.len() + 1);
            if kind == 0 { b.truncate(at); continue; } // cut in the middle, also of a letter
            if kind == 1 { let n = self.below(5); for _ in 0..n { let i = self.below(b.len()); if !b.is_empty() { b[i] = self.next() as u8; } } continue; }
            let text = String::from_utf8_lossy(&b).into_owned();
            if kind == 2 { b = text.replace('\n', "\r\n").into_bytes(); continue; }
            if kind == 3 { b = format!("\u{feff}{text}").into_bytes(); continue; }
            let mut v: Vec<String> = text.split('\n').map(String::from).collect();
            let i = self.below(v.len());
            match kind {
                4 => { let l = v[i].clone(); for _ in 0..=self.below(3) { v.insert(i, l.clone()); } }
                5 => { v.remove(i); }
                6 => for k in (1..v.len()).rev() { let j = self.below(k + 1); v.swap(k, j); },
                7 => { let w = self.word(); v.insert(i, w); }
                8 => { let w = self.word(); v.insert(i, format!("- {w}")); }
                9 => { let w = self.word(); v.insert(i, format!("## {w}")); }
                // One field of a line is another thing now.
                _ => for _ in 0..=self.below(6) {
                    let i = self.below(v.len());
                    let sep = *[" · ", ": ", " ", ":", "-"].get(self.below(5)).unwrap_or(&" ");
                    let mut p: Vec<String> = v[i].split(sep).map(String::from).collect();
                    let k = self.below(p.len());
                    let w = self.word();
                    if self.yes() { p[k] = w; } else { p.insert(k, w); }
                    v[i] = p.join(sep);
                },
            }
            b = v.join("\n").into_bytes();
        }
        b
    }
}

type Shake = fn(&mut Gen, &str);
/// Every module that reads or writes text of a file.
const ALL: &[(&str, Shake)] = &[
    ("notes", crate::notes::shake), ("plan", crate::plan::shake), ("home", crate::home::shake), ("money", crate::money::shake), ("life", crate::life::shake),
    ("wellbeing", crate::wellbeing::shake), ("mind", crate::mind::shake), ("media", crate::media::shake), ("history", crate::history::shake), ("learning", crate::learning::shake),
    ("gym", crate::gym::shake), ("shopping", crate::shopping::shake), ("albums", crate::albums::shake), ("music", crate::music::shake), ("channels", crate::channels::shake),
    ("projects", crate::projects::shake), ("calendar", crate::calendar::shake), ("recycle", crate::recycle::shake), ("ask", crate::ask::shake), ("search", crate::search::shake),
    ("capture", crate::capture::shake), ("remind", crate::remind::shake), ("overview", crate::overview::shake), ("settings", crate::settings::shake), ("dictation", crate::dictation::words::shake),
    ("jarvis", crate::jarvis_more::shake), ("goals", crate::goals::shake), ("services", crate::services::shake),
    // What other programs and the web answer.
    ("apps", crate::apps::shake), ("games", crate::games::shake), ("shop", crate::shop::shake), ("updates", crate::updates::shake),
];

fn sample() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/sample") }

/// Each kind of file once: of the many days two are enough.
fn files() -> Vec<(String, Vec<u8>)> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() { walk(&p, out) } else if p.extension().is_some_and(|x| x == "md" || x == "json") { out.push(p) }
        }
    }
    let mut all = vec![];
    walk(&sample(), &mut all);
    all.sort();
    let mut seen: HashMap<PathBuf, usize> = HashMap::new();
    all.retain(|p| { let n = seen.entry(p.parent().unwrap().into()).or_default(); *n += 1; *n < 3 || !p.parent().unwrap().ends_with("today") });
    let mut out: Vec<(String, Vec<u8>)> = all.iter().map(|p| (p.file_name().unwrap().to_string_lossy().into(), std::fs::read(p).unwrap())).collect();
    assert!(out.len() > 40, "the sample is there");
    // Files that the sample does not have.
    for (name, text) in [
        ("calendar.md", include_str!("calendar/made-up/fuzz.md")),
        ("shopping.md", "# Shopping\n\nmine\n\n- [ ] Lamp · £20\n\n## Clothes\n\nThe clothes you have are in closet.md.\n\n- [ ] Coat · £80 · https://a.example/c · photo c.jpg · added 2026-12-01 · why: cold · size M\n- [x] Hat · got 2026-12-03\n\n## Tech\n\n- [ ] Headphones · £80 · why: calls\n\n## Groceries\n\nThe list is in groceries.md.\n"),
        ("music.md", "# Music\n\n## Start\n\n- Focus · https://open.spotify.com/playlist/37i9dQZF1DX\n- Mix · spotify:playlist:37i9dQZF1DX\n\n## Radio\n\n- Jazz · https://a.example/s · country Portugal · kind jazz\n"),
        ("channels.md", "# YouTube channels and playlists\n\n- Tiny · channel · UCaaaaaaaaaaaaaaaaaaaaaa · first 3 · most 10\n\n- [ ] A film · aaaaaaaaaaa · 2026-12-20 15:00 · 1:02:03\n"),
        ("album.md", "# Summer\n\ncover: 2024/2024-03/IMG_0001.jpg\n\n- 2024/2024-03/IMG_0001.jpg\n- 2024/2024-03/IMG_0002.jpg\n"),
        ("theory.md", "# Driving theory\n\n- 2026-12-20 10:00 · mock · 43/50 · 1200 s\n- q-1 · +-+ \n- again q-1 · 2026-12-24 · 3 · 2.5\n"),
        ("papers.md", "# Papers\n\n- Passport · UK · until 2027-02-28 · remind 6 months\n- Licence · 2026-12-31\n"),
        ("learning.md", "# Learning progress\n\n## Read\n\n- client-1-01#0\n\n## Answers\n\n- client-1-01#0 1\n\n## Last\n\n- client-1-01#0\n"),
        ("own course.md", "# Cooking\n\nId: cook\nSection: Work\n\n## Knives\n\nid: n1\nvideo: https://a.example\n\nText\n\n### Question\n\nWhy?\n\n### Answer\n\nSo.\n"),
        ("manifest.md", "# Moved\n\n- 2026-12-20 10:00 · 02_Files/a.md → 2026-12-20/a.md · deleted in Life OS\n| 2026-12-20 10:00 | a.md | b.md | why |\n"),
        ("dictation.md", "# Words\n\n## Words\n\n- Demo\n\n## Fixes\n\n- Demmo → Demo\n\n## Typing\n\n- omw → on my way\n"),
        ("workout.md", "# Monday 21 December 2026\n\nRoutine: Push\n\n- Bench press: 60x8, 60x8\n- Overhead press: 40x8\n\n# Workout 2\n\nRoutine: Pull\n\n- Deadlift: 100x5\n"),
        ("feed.xml", "<?xml version=\"1.0\"?><rss><channel><title>News</title><item><title><![CDATA[A &amp; B open \u{201c}today\u{201d}]]></title><link>https://a.example/x?a=1</link><description>&lt;p&gt;One. Two.&lt;/p&gt;</description><pubDate>Sun, 20 Dec 2026 08:00:00 GMT</pubDate><media:thumbnail url=\"https://a.example/240/a.jpg\" width=\"240\"/></item></channel></rss>\n<feed><entry><yt:videoId>E2Evideo001</yt:videoId><title>A film</title><published>2026-12-20T08:00:00+00:00</published><link rel=\"alternate\" href=\"https://a.example/\"/></entry></feed>\n"),
        ("day.wiki", "{{Current events|year=2026|month=12|day=20|content=\n;Armed conflicts and attacks\n*[[A war|The war]]\n**[[Tom, a man|Tom]] says {{lang|pt|ol\u{e1}}} to [[Lisbon]]. [https://a.example/b (BBC News)]\n;Sports\n*Nothing [https://a.example/c (Reuters)]\n}}\n"),
        ("shop.html", "<html><head><title>Coat</title><meta property=\"og:image\" content=\"/a.jpg\"><meta property='product:price:amount' content='1,299.00'><script type=\"application/ld+json\">{\"@type\":\"Product\",\"name\":\"Coat\",\"offers\":[{\"price\":\"12.5\",\"priceCurrency\":\"GBP\"}]}</script></head></html>\n"),
        ("sheet.xml", "<sheetData><row r=\"1\"><c r=\"A1\" t=\"s\"><v>0</v></c><c r=\"XFD1\"><v>12.5</v></c><c r=\"B2\" t=\"inlineStr\"><is><t>a &lt; b</t></is></c></row></sheetData>\n"),
        ("steam.vdf", "\"UserLocalConfigStore\"\n{\n\t\"apps\"\n\t{\n\t\t\"730\"\n\t\t{\n\t\t\t\"LastPlayed\"\t\t\"1766200000\"\n\t\t\t\"Playtime\"\t\t\"120\"\n\t\t}\n\t}\n}\n"),
        ("epic.json", "{\"DisplayName\":\"Game\",\"AppName\":\"a\",\"InstallLocation\":\"C:\\\\Games\\\\Game\",\"LaunchExecutable\":\"a.exe\",\"InstallSize\":123,\"AppCategories\":[\"games\"]}\n"),
        ("winget.txt", "Name            Id              Version   Available  Source\n----------------------------------------------------------\n\u{6f22}\u{5b57} App        A.B             1.0       2.0        winget\n1 upgrades available.\n"),
        ("playtime.txt", "2026-12-20 | Hades II | 3600\n2026-12-21 | Hades II | 60\n"),
        ("empty.md", ""),
    ] { out.push((name.into(), text.as_bytes().to_vec())); }
    out
}

fn shake_all(g: &mut Gen, bytes: &[u8]) {
    // As `notes::read` gives it. A file that is no UTF-8 is an error there, so it never comes this far.
    let text = crate::notes::plain(&String::from_utf8_lossy(bytes));
    let at = std::mem::take(&mut g.at);
    for (name, f) in ALL {
        g.at = format!("{name}, {at}");
        let from = Instant::now();
        // What `shake` does itself between two runs may panic as well.
        if let Err(e) = catch_unwind(AssertUnwindSafe(|| f(g, &text))) { g.note(format!("PANIC in shake of {name}: {:?}", e.downcast_ref::<String>())); }
        if from.elapsed() > SLOW && tell() { eprintln!("{name} {:?} {at}", from.elapsed()); }
    }
}

fn done(bad: Vec<String>) {
    if bad.is_empty() { return; }
    let mut seen = std::collections::BTreeMap::new();
    for b in &bad { let k: String = b.split(" [").next().unwrap_or(b).chars().take(90).collect(); seen.entry(k).or_insert(b); }
    panic!("{} faults:\n{}", bad.len(), seen.values().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
}

fn number(name: &str, or: u64) -> u64 { std::env::var(name).ok().and_then(|n| n.parse().ok()).unwrap_or(or) }

#[test]
fn damaged_files_break_nothing() {
    let files = files();
    let from = number("LIFEOS_FUZZ_FROM", 0);
    let mut bad = vec![];
    for seed in from..from + number("LIFEOS_FUZZ", 2) {
        for (i, (name, bytes)) in files.iter().enumerate() {
            let mut g = Gen::new(seed * 1000 + i as u64 + 1);
            g.at = format!("{name} seed {seed}");
            let b = g.damage(bytes);
            shake_all(&mut g, &b);
            bad.append(&mut g.bad);
        }
    }
    done(bad);
}

/// A file that is no text: bytes turned, cut, doubled and taken out, most of them near the start, where the sizes stand.
fn broken(g: &mut Gen, was: &[u8]) -> Vec<u8> {
    let mut b = was.to_vec();
    for _ in 0..=g.below(4) {
        let far = if g.yes() { b.len().min(200) } else { b.len() };
        let (at, len) = (g.below(far), 1 + g.below(8));
        let to = (at + len).min(b.len());
        match g.below(6) {
            0 => b.truncate(at),
            1 => { b.drain(at..to); }
            2 => { let again = b[at..to].to_vec(); b.splice(at..at, again); }
            3 => { let v = [0, 0x7f, 0x80, 0xff][g.below(4)]; b[at..to].fill(v); }
            _ => for x in &mut b[at..to] { *x = g.next() as u8; },
        }
    }
    b
}

#[test]
fn damaged_photos_songs_and_films_break_nothing() {
    let mut files: Vec<(String, Vec<u8>)> = crate::music::songs_made().into_iter().map(|(n, b)| (n.to_string(), b)).collect();
    files.push(("photo".into(), crate::cut::photo_made()));
    let mut dirs = vec![sample()];
    let mut had = std::collections::HashSet::new();
    while let Some(d) = dirs.pop() { for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() { dirs.push(p); continue; }
        let kind = p.extension().unwrap_or_default().to_string_lossy().into_owned();
        // One of each kind. Of a long film the start and the end are enough.
        if ["jpg", "png", "heic", "mp4", "mkv", "ico"].contains(&kind.as_str()) && had.insert(kind.clone()) { let mut b = std::fs::read(&p).unwrap(); if b.len() > 60_000 { let n = b.len() - 30_000; b.drain(30_000..n); } files.push((kind, b)); }
    } }
    assert!(files.len() > 9, "{:?}", files.iter().map(|f| &f.0).collect::<Vec<_>>());
    let tmp = std::env::temp_dir().join(format!("lifeos-fuzz-film-{}", std::process::id()));
    let from = number("LIFEOS_FUZZ_FROM", 0);
    let mut bad = vec![];
    for seed in from..from + number("LIFEOS_FUZZ", 2) * 15 {
        for (i, (name, bytes)) in files.iter().enumerate() {
            let mut g = Gen::new(seed * 1000 + i as u64 + 500);
            g.at = format!("{name} seed {seed}");
            let b = broken(&mut g, bytes);
            crate::music::shake_bytes(&mut g, &b);
            crate::cut::shake_bytes(&mut g, &b);
            crate::photos::shake_bytes(&mut g, &b);
            crate::photoadd::shake_bytes(&mut g, &b, &tmp);
            crate::apps::shake_bytes(&mut g, &b);
            bad.append(&mut g.bad);
        }
    }
    let _ = std::fs::remove_file(tmp);
    done(bad);
}

/// Files far larger than his will ever be. Time that grows with the square of the lines shows here.
#[test]
fn huge_files_take_no_seconds() {
    let long = std::env::var_os("LIFEOS_FUZZ").is_some();
    let (lines, letters) = if long { (50_000, 5_000_000) } else { (1_000, 100_000) };
    let mut bad = vec![];
    for (i, (name, bytes)) in files().iter().enumerate() {
        let text = String::from_utf8_lossy(bytes).into_owned();
        if text.is_empty() || name.ends_with(".json") || (!long && i % 8 != 0 && !["calendar.md", "shopping.md"].contains(&name.as_str())) { continue; }
        let mut g = Gen::new(i as u64 + 1);
        g.limit = Duration::from_secs(if long { 40 } else { 10 }); // a debug build, in Wine, beside other tests
        g.at = format!("{name}, many lines");
        let n = text.lines().count();
        shake_all(&mut g, text.repeat(lines / n + 1).as_bytes());
        if i == 0 || long && i % 5 == 0 {
            for one in ["漢字", "- a · ", "1", "[", "(", "a b "] {
                g.at = format!("{name}, one line of {one:?}");
                let line = one.repeat(letters / one.len());
                shake_all(&mut g, format!("{text}\n- {line}\n{line}\n").as_bytes());
            }
        }
        // A name that stands there a hundred times is changed a hundred times: that is no loss.
        bad.extend(g.bad.drain(..).filter(|b| !b.starts_with("LOST")));
    }
    done(bad);
}

/// Every reader of whole folders, over a copy of the sample in which each file is damaged, also to bytes that are no text.
#[test]
fn a_damaged_folder_still_opens() {
    fn copy(from: &Path, to: &Path, g: &mut Gen) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).into_iter().flatten().flatten() {
            let (p, q) = (e.path(), to.join(e.file_name()));
            if p.is_dir() { copy(&p, &q, g); continue; }
            let b = std::fs::read(&p).unwrap();
            let b = if g.below(4) == 0 { b } else { g.damage(&b) };
            std::fs::write(q, b).unwrap();
        }
    }
    let mut bad = vec![];
    let from = number("LIFEOS_FUZZ_FROM", 0);
    for seed in from..from + number("LIFEOS_FUZZ", 2).min(40) {
        let dir = std::env::temp_dir().join(format!("lifeos-fuzz-{}-{seed}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut g = Gen::new(seed + 70_000);
        copy(&sample(), &dir, &mut g);
        g.at = format!("folder {seed}");
        g.limit = Duration::from_secs(10);
        let d = dir.join(r"01_Personal").join("Life OS");
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        g.run("overview", || drop(crate::overview::summary_in(&d, today, |_| true)));
        g.run("trips", || drop(crate::life::read_trips_in(&d)));
        g.run("lists", || drop(crate::life::read_lists_in(&d)));
        g.run("recipes", || drop(crate::wellbeing::read_recipes_in(&d.join("meals").join("recipes"))));
        g.run("notes", || drop(crate::mind::notes_in(&d)));
        g.run("journal", || { let _ = crate::mind::past_in(&d.join("journal"), None); crate::mind::find_in(&d.join("journal"), "a"); crate::mind::written_in(&d.join("journal"), today); });
        g.run("reset", || drop(crate::mind::read_reset_in(&d, "2026-12-20")));
        g.run("money", || { let _ = crate::money::all_in(&d.join("money")); crate::money::left_in(&d.join("money"), "2026-12"); });
        g.run("projects", || for f in ["projects", "work"] { let _ = crate::projects::read_in(&d, f, false); });
        g.run("ticks", || drop(crate::plan::ticks_in(&d, "2026-01-01", "2026-12-31")));
        for w in ["a", "", "İ", "ß", "漢", "2026", " "] { g.run("search", || crate::search::search_in(&d, w, &mut HashMap::new())); }
        g.run("health", || crate::health::shake(&dir));
        bad.append(&mut g.bad);
        let _ = std::fs::remove_dir_all(&dir);
    }
    done(bad);
}
