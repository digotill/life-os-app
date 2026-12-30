//! Sections: places of the user's own in the menu, made by hand or by Jarvis. A section is no program code but one Markdown file,
//! `sections/<id>.md`, put together from ready parts. So a new one needs no new version of the app and can break nothing in it.
//! `In: PC` says under which name of the menu it stands, and one that is not in the menu yet makes a name of its own.
//! A part is a heading with its kind, `## For work · files`, and its lines: `files` has only `Folder: For work`, as the files
//! themselves are what is in `02_Files\Sections\<id>\<folder>`. A section is never deleted: it goes to `sections/archive`, its files stay.

use crate::home::{check, clean, edit, join, lines, remove_at, segments};
use crate::notes::{esc, hidden, item, read, root, saving, todo_line, unesc, write_atomic};
use crate::plan::file_stem;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

pub(crate) const DIR: &str = "sections";
pub(crate) const KINDS: [&str; 6] = ["files", "list", "cards", "notes", "table", "numbers"];
/// Lines or files one order may bring.
const MOST: usize = 500;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Line { pub line: usize, pub raw: String, pub fields: Vec<String>, pub done: bool }
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Held { pub name: String, pub size: u64, pub at: u64, pub folder: bool }
/// `head`: the names of the columns of a table. `text`: what a part of notes says.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Part { pub line: usize, pub raw: String, pub title: String, pub kind: String, pub folder: String, pub head: Option<Line>, pub rows: Vec<Line>, pub text: String, pub files: Vec<Held> }
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Section { pub id: String, pub name: String, pub under: String, pub icon: String, pub parts: Vec<Part> }
/// `lines` say it as Jarvis does, one text for each: see `made`.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct NewPart { pub title: String, pub kind: String, #[serde(default)] pub lines: Vec<String> }

// ---- The file ----

/// A name as a file, and as an address: small letters, numbers and lines between them.
fn slug(name: &str) -> String {
    let s: String = crate::ask::folded(name).chars().map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' }).collect();
    let s: String = s.split_whitespace().collect::<Vec<_>>().join("-").chars().take(40).collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() { "section".into() } else if file_stem(&s) != s { format!("my-{s}") } else { s }
}

fn path_in(dir: &Path, id: &str) -> R<PathBuf> {
    if hidden(id) || id.is_empty() || file_stem(id) != id { return Err(format!("Unknown section: {id}")); }
    let p = dir.join(DIR).join(format!("{id}.md"));
    if p.is_file() { Ok(p) } else { Err("That section is gone. Reload.".into()) }
}

fn heading(l: &str) -> Option<&str> { l.strip_prefix("## ").map(str::trim) }

/// `For work · files` as its title and its kind. A heading typed by hand without a kind is a list.
fn title_kind(h: &str) -> (String, String) {
    match h.rsplit_once(" · ") {
        Some((t, k)) if KINDS.contains(&k.trim().to_lowercase().as_str()) => (t.trim().into(), k.trim().to_lowercase()),
        _ => (h.into(), "list".into()),
    }
}

/// `| a | b |` as its cells. `\|` is a line that belongs to the words.
fn cells(l: &str) -> Option<Vec<String>> {
    let t = l.trim().strip_prefix('|')?;
    let mut out = vec![String::new()];
    let mut c = t.strip_suffix('|').filter(|x| !x.ends_with('\\')).unwrap_or(t).chars().peekable();
    while let Some(x) = c.next() {
        match x {
            '\\' if c.peek() == Some(&'|') => { c.next(); out.last_mut()?.push('|'); }
            '|' => out.push(String::new()),
            x => out.last_mut()?.push(x),
        }
    }
    Some(out.into_iter().map(|s| s.trim().to_string()).collect())
}
fn row(f: &[String]) -> String { format!("| {} |", f.iter().map(|x| flat(x).replace('|', "\\|")).collect::<Vec<_>>().join(" | ")) }
fn flat(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }
/// The line under the names of a table, `|---|---|`.
fn rule(l: &str) -> bool { let t = l.trim(); t.starts_with('|') && t.contains('-') && t.chars().all(|c| "|-: ".contains(c)) }

fn is_link(s: &str) -> bool { (s.starts_with("https://") || s.starts_with("http://")) && s.len() > 8 && !s.contains(char::is_whitespace) }
/// A number as people write it: `71,5`, `£20`, `1,250.50`.
fn number(s: &str) -> Option<f64> {
    let t = s.trim().trim_start_matches(['£', '$', '€']).trim();
    let t = if t.contains('.') || t.matches(',').count() > 1 { t.replace(',', "") } else { t.replace(',', ".") };
    t.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// The fields of a line of this kind, None for a line that is none.
fn fields(kind: &str, l: &str) -> Option<(Vec<String>, bool)> {
    match kind {
        "list" => todo_line(item(l)?).filter(|t| !t.text.is_empty()).map(|t| (vec![t.text], t.done)),
        "cards" => {
            let s = segments(item(l)?);
            let title = s.first()?.to_string();
            let (link, rest) = match s.get(1) { Some(x) if is_link(x) => (x.to_string(), &s[2..]), _ => (String::new(), &s[1..]) };
            Some((vec![title, link, rest.join(" · ")], false))
        }
        "table" => cells(l).filter(|_| !rule(l)).map(|c| (c, false)),
        "numbers" => {
            let s = segments(item(l)?);
            let day = crate::home::ymd(s.first()?)?;
            Some((vec![day.to_string(), number(s.get(1)?)?.to_string()], false))
        }
        _ => None,
    }
}

/// The line that these fields make.
fn made(kind: &str, f: &[String], done: bool) -> R<String> {
    let at = |i: usize| f.get(i).map(|x| clean(x)).unwrap_or_default();
    let empty = || "Nothing to save".to_string();
    match kind {
        "list" => { let t = flat(&f.join(" ")); if t.is_empty() { return Err(empty()); } Ok(format!("- [{}] {t}", if done { "x" } else { " " })) }
        "cards" => {
            let (mut title, link, text) = (at(0), at(1), at(2));
            if !link.is_empty() && !is_link(&link) { return Err("A link begins with https://".into()); }
            if title.is_empty() { title = if link.is_empty() { text.clone() } else { link.split('/').nth(2).unwrap_or("").trim_start_matches("www.").to_string() }; }
            if title.is_empty() { return Err(empty()); }
            Ok(["- ".to_string() + &title, link, if text == title { String::new() } else { text }].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · "))
        }
        "table" => if f.iter().all(|x| flat(x).is_empty()) { Err(empty()) } else { Ok(row(f)) },
        "numbers" => {
            // Either may come first, and a number alone is of today.
            let day = f.iter().find_map(|x| crate::home::ymd(x.trim())).unwrap_or_else(|| chrono::Local::now().date_naive());
            let n = f.iter().filter(|x| crate::home::ymd(x.trim()).is_none()).find_map(|x| number(x)).ok_or("That is no number")?;
            Ok(format!("- {day} · {n}"))
        }
        _ => Err("Lines can't be added to this part".into()),
    }
}

/// One text of Jarvis as fields: ` · ` stands between them.
fn said(kind: &str, t: &str) -> Vec<String> {
    match kind {
        "list" => vec![t.trim().trim_start_matches("- ").trim_start_matches("[ ] ").to_string()],
        "table" if t.trim().starts_with('|') => cells(t).unwrap_or_default(),
        "cards" => {
            let s: Vec<&str> = t.trim().trim_start_matches("- ").split(" · ").map(str::trim).collect();
            let link = s.iter().skip(1).find(|x| is_link(x)).map(|x| x.to_string()).unwrap_or_default();
            let text = s.iter().skip(1).filter(|x| **x != link).copied().collect::<Vec<_>>().join(", ");
            if s.len() == 1 && is_link(s[0]) { vec![String::new(), s[0].into(), String::new()] } else { vec![s[0].into(), link, text] }
        }
        _ => t.trim().trim_start_matches("- ").split(" · ").map(|x| x.trim().to_string()).collect(),
    }
}

pub fn parse(id: &str, text: &str) -> Section {
    let v = lines(text);
    let mut s = Section { id: id.into(), ..Default::default() };
    let first = v.iter().position(|l| heading(l).is_some()).unwrap_or(v.len());
    for l in &v[..first] {
        if let Some(n) = l.strip_prefix("# ") { if s.name.is_empty() { s.name = n.trim().into(); } }
        else if let Some(x) = l.strip_prefix("In:") { s.under = x.trim().into(); }
        else if let Some(x) = l.strip_prefix("Icon:") { s.icon = x.trim().to_lowercase(); }
    }
    if s.name.is_empty() { s.name = id.into(); }
    let mut i = first;
    while i < v.len() {
        let end = part_end(&v, i);
        let (title, kind) = title_kind(heading(&v[i]).unwrap_or(""));
        let mut p = Part { line: i, raw: v[i].clone(), title, kind, ..Default::default() };
        match p.kind.as_str() {
            "notes" => p.text = unesc(&v[i + 1..end].join("\n")).trim_matches('\n').to_string(),
            "files" => p.folder = folder_of(&v[i + 1..end], &p.title),
            _ => for (n, l) in v.iter().enumerate().take(end).skip(i + 1) {
                let Some((fields, done)) = fields(&p.kind, l) else { continue };
                let line = Line { line: n, raw: l.clone(), fields, done };
                if p.kind == "table" && p.head.is_none() { p.head = Some(line); } else { p.rows.push(line); }
            },
        }
        s.parts.push(p);
        i = end;
    }
    s
}

/// `Folder: ...`, never more than the name of one folder.
fn folder_of(body: &[String], title: &str) -> String {
    let named = body.iter().find_map(|l| l.strip_prefix("Folder:")).map(file_stem).filter(|f| !f.is_empty());
    named.unwrap_or_else(|| Some(file_stem(title)).filter(|f| !f.is_empty()).unwrap_or("Files".into()))
}

/// Where the part that begins at `i` ends: the next heading, or the end of the file.
fn part_end(v: &[String], i: usize) -> usize { v[i + 1..].iter().position(|l| heading(l).is_some()).map_or(v.len(), |n| i + 1 + n) }

/// The lines of a new part, with an empty one behind.
fn part_lines(p: &NewPart, folders: &[String]) -> R<Vec<String>> {
    let kind = Some(p.kind.trim().to_lowercase()).filter(|k| !k.is_empty()).unwrap_or("list".into());
    if !KINDS.contains(&kind.as_str()) { return Err(format!("A part is one of: {}", KINDS.join(", "))); }
    if p.lines.len() > MOST { return Err(format!("At most {MOST} lines at once")); }
    let title = Some(clean(&p.title)).filter(|t| !t.is_empty()).unwrap_or_else(|| match kind.as_str() { "files" => "Files", "list" => "List", "cards" => "Cards", "notes" => "Notes", "table" => "Table", _ => "Numbers" }.into());
    let mut out = vec![format!("## {title} · {kind}"), String::new()];
    match kind.as_str() {
        "files" => {
            // Two parts never share a folder.
            let stem = Some(file_stem(&title)).filter(|f| !f.is_empty()).unwrap_or("Files".into());
            let taken = |f: &str| folders.iter().any(|x| x.eq_ignore_ascii_case(f));
            let name = if taken(&stem) { (2..).map(|n| format!("{stem} {n}")).find(|f| !taken(f)).unwrap_or(stem) } else { stem };
            out.push(format!("Folder: {name}"));
        }
        "notes" => out.extend(esc(p.lines.join("\n").trim()).lines().map(String::from)),
        _ => {
            if kind == "table" && p.lines.is_empty() { out.extend([row(&["Name".into(), "Note".into()]), "| --- | --- |".into()]); }
            for (i, l) in p.lines.iter().filter(|l| !l.trim().is_empty()).enumerate() {
                let f = said(&kind, l);
                out.push(made(&kind, &f, false)?);
                if kind == "table" && i == 0 { out.push(format!("|{}", " --- |".repeat(f.len()))); }
            }
        }
    }
    if out.last().is_some_and(|l| !l.is_empty()) { out.push(String::new()); }
    Ok(out)
}

fn folders(text: &str) -> Vec<String> { parse("", text).parts.into_iter().filter(|p| p.kind == "files").map(|p| p.folder).collect() }

pub(crate) fn add_part(text: &str, p: &NewPart) -> R<String> {
    let mut v = lines(text);
    while v.last().is_some_and(|l| l.trim().is_empty()) { v.pop(); }
    v.push(String::new());
    v.extend(part_lines(p, &folders(text))?);
    Ok(join(&v))
}

/// Several lines under the last one of a part.
pub(crate) fn add_rows(text: &str, at: usize, raw: &str, new: &[Vec<String>]) -> R<String> {
    let mut v = lines(text);
    check(&v, at, raw)?;
    let kind = title_kind(heading(raw).ok_or("That is no part of the section")?).1;
    let new = new.iter().map(|f| made(&kind, f, false)).collect::<R<Vec<_>>>()?;
    let mut end = part_end(&v, at);
    while end > at + 1 && v[end - 1].trim().is_empty() { end -= 1; }
    if end == at + 1 { v.insert(end, String::new()); end += 1; }
    v.splice(end..end, new).for_each(drop);
    Ok(join(&v))
}

fn set_row(text: &str, line: usize, raw: &str, f: &[String], done: bool) -> R<String> {
    let mut v = lines(text);
    check(&v, line, raw)?;
    let at = v[..line].iter().rposition(|l| heading(l).is_some()).ok_or("That line is in no part")?;
    let kind = title_kind(heading(&v[at]).unwrap_or("")).1;
    v[line] = made(&kind, f, done)?;
    Ok(join(&v))
}

fn set_notes(text: &str, at: usize, raw: &str, was: &str, new: &str) -> R<String> {
    let mut v = lines(text);
    check(&v, at, raw)?;
    let end = part_end(&v, at);
    if unesc(&v[at + 1..end].join("\n")).trim_matches('\n') != was.trim_matches('\n') { return Err("Changed on disk. Reload to see it.".into()); }
    let mut body = vec![String::new()];
    body.extend(esc(&crate::notes::plain(new)).trim_matches('\n').lines().map(String::from));
    if body.len() > 1 { body.push(String::new()); }
    v.splice(at + 1..end, body).for_each(drop);
    Ok(join(&v))
}

fn set_part(text: &str, at: usize, raw: &str, title: &str) -> R<String> {
    let mut v = lines(text);
    check(&v, at, raw)?;
    let title = clean(title);
    if title.is_empty() { return Err("Give it a name".into()); }
    let (old, kind) = title_kind(heading(raw).ok_or("That is no part of the section")?);
    // Files that were found by the title alone keep their folder.
    if kind == "files" && !v[at + 1..part_end(&v, at)].iter().any(|l| l.starts_with("Folder:")) { v.insert(at + 1, format!("Folder: {}", folder_of(&[], &old))); }
    v[at] = format!("## {title} · {kind}");
    Ok(join(&v))
}

/// Swaps a part with the one before or after it.
fn move_part(text: &str, at: usize, raw: &str, down: bool) -> R<String> {
    let v = lines(text);
    check(&v, at, raw)?;
    let heads: Vec<usize> = (0..v.len()).filter(|&i| heading(&v[i]).is_some()).collect();
    let i = heads.iter().position(|&h| h == at).ok_or("That is no part of the section")?;
    let Some(i) = (if down { (i + 1 < heads.len()).then_some(i) } else { i.checked_sub(1) }) else { return Ok(text.into()) };
    let (a, b, end) = (heads[i], heads[i + 1], part_end(&v, heads[i + 1]));
    let mut second = v[b..end].to_vec();
    if second.last().is_some_and(|l| !l.trim().is_empty()) { second.push(String::new()); }
    Ok(join(&[v[..a].to_vec(), second, v[a..b].to_vec(), v[end..].to_vec()].concat()))
}

fn drop_part(text: &str, at: usize, raw: &str) -> R<String> {
    let mut v = lines(text);
    check(&v, at, raw)?;
    heading(raw).ok_or("That is no part of the section")?;
    let end = part_end(&v, at);
    v.drain(at..end);
    Ok(join(&v))
}

/// The name, the place in the menu and the drawing. None leaves it.
fn set_top(text: &str, name: Option<&str>, under: Option<&str>, icon: Option<&str>) -> R<String> {
    let mut v = lines(text);
    if let Some(n) = name {
        let n = clean(n);
        if n.is_empty() { return Err("Give it a name".into()); }
        match v.iter().position(|l| l.starts_with("# ")) { Some(i) => v[i] = format!("# {n}"), None => { v.insert(0, format!("# {n}")); v.insert(1, String::new()); } }
    }
    for (key, new) in [("In:", under), ("Icon:", icon)] {
        let Some(new) = new.map(clean) else { continue };
        let top = v.iter().position(|l| heading(l).is_some()).unwrap_or(v.len());
        match v[..top].iter().position(|l| l.starts_with(key)) {
            Some(i) if new.is_empty() => { v.remove(i); }
            Some(i) => v[i] = format!("{key} {new}"),
            None if new.is_empty() => {}
            None => {
                // Beside the other key, else right under the name.
                let i = v[..top].iter().rposition(|l| l.starts_with("In:") || l.starts_with("Icon:")).map(|i| i + 1);
                let at = i.unwrap_or_else(|| v[..top].iter().position(|l| l.starts_with("# ")).map_or(0, |i| i + 1));
                if i.is_none() { v.insert(at, String::new()); v.insert(at + 1, format!("{key} {new}")); } else { v.insert(at, format!("{key} {new}")); }
            }
        }
    }
    Ok(join(&v))
}

pub(crate) fn make_in(dir: &Path, name: &str, under: &str, icon: &str, parts: &[NewPart]) -> R<String> {
    let name = clean(name);
    if name.is_empty() { return Err("Give it a name".into()); }
    let mut text = set_top(&format!("# {name}\n\n"), None, Some(under), Some(icon))?;
    for p in parts { text = add_part(&text, p)?; }
    let (at, stem) = (dir.join(DIR), slug(&name));
    let free = |id: &str| !at.join(format!("{id}.md")).exists() && !at.join("archive").join(format!("{id}.md")).exists();
    let id = if free(&stem) { stem } else { (2..).map(|n| format!("{stem}-{n}")).find(|i| free(i)).unwrap_or(stem) };
    write_atomic(&at.join(format!("{id}.md")), &text)?;
    Ok(id)
}

pub(crate) fn all_in(dir: &Path, store: &Path) -> R<Vec<Section>> {
    let Ok(rd) = fs::read_dir(dir.join(DIR)) else { return Ok(vec![]) };
    let mut out = vec![];
    for p in rd.flatten().map(|e| e.path()).filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("md"))) {
        let id = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        if hidden(&id) || file_stem(&id) != id { continue; }
        let mut s = parse(&id, &read(&p)?);
        for part in s.parts.iter_mut().filter(|p| p.kind == "files") { part.files = held(&store.join(&id).join(&part.folder)); }
        out.push(s);
    }
    out.sort_by_key(|s| s.name.to_lowercase());
    Ok(out)
}

// ---- The files ----

/// Beside the other files of OneDrive and not in the data folder: that one is copied whole each day, and installers are large.
fn store() -> PathBuf { crate::library::onedrive().join(r"02_Files\Sections") }

fn held(dir: &Path) -> Vec<Held> {
    let mut v: Vec<Held> = fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let (m, name) = (e.metadata().ok()?, e.file_name().into_string().ok()?);
        let low = name.to_lowercase();
        (!hidden(&name) && low != "desktop.ini" && !low.ends_with(".part")).then(|| Held { size: if m.is_dir() { 0 } else { m.len() }, at: crate::library::mtime(&m), folder: m.is_dir(), name })
    }).collect();
    v.sort_by_key(|h| h.name.to_lowercase());
    v
}

/// The folder of a part. It is there after this.
fn folder(id: &str, line: usize, raw: &str) -> R<PathBuf> {
    let text = read(&path_in(&root(), id)?)?;
    check(&lines(&text), line, raw)?;
    let p = parse(id, &text).parts.into_iter().find(|p| p.line == line && p.kind == "files").ok_or("That part holds no files")?;
    let d = store().join(id).join(p.folder);
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}
fn one(id: &str, line: usize, raw: &str, name: &str) -> R<PathBuf> {
    let d = folder(id, line, raw)?;
    held(&d).into_iter().find(|h| h.name == name).map(|h| d.join(h.name)).ok_or("That file is not there any more. Reload.".into())
}

/// The folders where something new lands: Downloads and the desktop.
fn landed() -> Vec<PathBuf> {
    use windows_sys::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Downloads};
    if let Some(d) = std::env::var_os("LIFEOS_DOWNLOADS") { return vec![d.into()]; } // a test
    let home = PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default());
    [(&FOLDERID_Downloads, "Downloads"), (&FOLDERID_Desktop, "Desktop")].into_iter().map(|(id, name)| { let d = crate::pc::storage::places::folder(id); if d.is_empty() { home.join(name) } else { d.into() } }).collect()
}
/// What an installer looks like.
const SETUP: [&str; 6] = ["exe", "msi", "msix", "msixbundle", "appx", "appxbundle"];

/// The files that have landed and fit: one of `names` in their name, or an installer when that is asked. Only files, not what is in folders.
pub(crate) fn find_landed(names: &[String], installers: bool) -> Vec<PathBuf> { find_in(&landed(), names, installers) }
fn find_in(dirs: &[PathBuf], names: &[String], installers: bool) -> Vec<PathBuf> {
    let squash = |s: &str| crate::ask::folded(s).chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let want: Vec<String> = names.iter().map(|n| squash(n)).filter(|n| !n.is_empty()).collect();
    if want.is_empty() && !installers { return vec![]; }
    let mut out: Vec<PathBuf> = dirs.iter().flat_map(|d| held(d).into_iter().filter(|h| !h.folder).map(|h| d.join(h.name)).collect::<Vec<_>>()).filter(|p| {
        let name = squash(&p.file_name().unwrap_or_default().to_string_lossy());
        (want.is_empty() || want.iter().any(|w| name.contains(w))) && (!installers || p.extension().is_some_and(|x| SETUP.contains(&x.to_string_lossy().to_lowercase().as_str())))
    }).collect();
    out.sort();
    out
}

/// Copies files into a part and gives the new ones. The ones they are made of stay where they are.
pub(crate) fn copy(id: &str, line: usize, raw: &str, from: &[PathBuf]) -> R<(crate::addfiles::Added, Vec<PathBuf>)> {
    if from.len() > MOST { return Err(format!("At most {MOST} files at once")); }
    let d = folder(id, line, raw)?;
    let was = held(&d);
    let n = crate::addfiles::copy_in(from, &d)?;
    Ok((n, held(&d).into_iter().filter(|h| !was.iter().any(|w| w.name == h.name)).map(|h| d.join(h.name)).collect()))
}
/// Undo of that: the copies go to the bin.
pub(crate) fn uncopy(all: &[String]) -> R<()> {
    let s = store();
    let there: Vec<PathBuf> = all.iter().map(PathBuf::from).filter(|p| p.starts_with(&s) && p.is_file() && !p.components().any(|c| c == std::path::Component::ParentDir)).collect();
    if there.is_empty() { return Ok(()); }
    let kept = crate::library::bin_files(&s, &there, "undone in Jarvis")?;
    if kept.len() == there.len() { Ok(()) } else { Err(format!("{} of {} files could not go back", there.len() - kept.len(), there.len())) }
}

/// The section with this name or file, and the one part that is meant: the named one, else the only one of this kind.
pub(crate) fn wanted(name: &str) -> R<Section> {
    let all = all_in(&root(), &store())?;
    let id = name.trim().trim_start_matches("sections/").trim_end_matches(".md");
    let fold = |s: &str| crate::ask::folded(s.trim());
    all.iter().find(|s| s.id == id).or_else(|| all.iter().find(|s| fold(&s.name) == fold(name))).cloned()
        .ok_or_else(|| if all.is_empty() { "There is no section yet. Make one with make_section.".into() } else { format!("There is no section called {name}. There are: {}", all.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", ")) })
}
pub(crate) fn part_of<'a>(s: &'a Section, title: &str, kind: &str) -> Option<&'a Part> {
    let t = crate::ask::folded(title.trim());
    if t.is_empty() { let mut of = s.parts.iter().filter(|p| kind.is_empty() || p.kind == kind); return of.next().filter(|_| of.next().is_none()); }
    s.parts.iter().find(|p| crate::ask::folded(&p.title) == t && (kind.is_empty() || p.kind == kind))
}
/// Lines as Jarvis says them, into a part that is there or a new one. An empty table takes the first as its columns.
pub(crate) fn add_said(id: &str, title: &str, kind: &str, new: &[String]) -> R<()> {
    let _saving = saving();
    if new.len() > MOST { return Err(format!("At most {MOST} lines at once")); }
    let text = read(&path_in(&root(), id)?)?;
    let s = parse(id, &text);
    let out = match part_of(&s, title, kind) {
        None => add_part(&text, &NewPart { title: title.into(), kind: kind.into(), lines: new.to_vec() })?,
        Some(p) if p.kind == "files" => return Err("Files go in with add_files".into()),
        Some(p) if p.kind == "notes" => set_notes(&text, p.line, &p.raw, &p.text, &[p.text.trim_end(), &new.join("\n")].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join("\n"))?,
        Some(p) => add_rows(&text, p.line, &p.raw, &new.iter().filter(|l| !l.trim().is_empty()).map(|l| said(&p.kind, l)).collect::<Vec<_>>())?,
    };
    write_atomic(&path_in(&root(), id)?, &out)
}
pub(crate) fn set_in(id: &str, name: Option<&str>, under: Option<&str>, icon: Option<&str>) -> R<()> {
    let _saving = saving();
    edit(&path_in(&root(), id)?, "", |t| set_top(t, name, under, icon))
}

/// Puts a section away. Its files stay in their folder. Returns where it is.
pub(crate) fn archive_in(dir: &Path, id: &str) -> R<String> {
    let from = path_in(dir, id)?;
    let to = dir.join(DIR).join("archive");
    fs::create_dir_all(&to).map_err(|e| e.to_string())?;
    let name = if to.join(format!("{id}.md")).exists() { (2..).map(|n| format!("{id}-{n}")).find(|n| !to.join(format!("{n}.md")).exists()).unwrap_or(id.into()) } else { id.to_string() };
    fs::rename(&from, to.join(format!("{name}.md"))).map_err(|e| format!("Could not move {}: {e}", from.display()))?;
    Ok(format!("{DIR}/archive/{name}.md"))
}

// ---- Commands ----

fn change(id: &str, f: impl FnOnce(&str) -> R<String>) -> R<()> { let _saving = saving(); edit(&path_in(&root(), id)?, "", f) }
fn take_out(id: &str, f: impl FnOnce(&str) -> R<String>) -> R<String> {
    let _saving = saving();
    let p = path_in(&root(), id)?;
    crate::recycle::cut(&p, "deleted in Life OS sections", || edit(&p, "", f))
}

#[tauri::command(async)]
pub fn section_list() -> R<Vec<Section>> { all_in(&root(), &store()) }

#[tauri::command(async)]
pub fn section_make(name: String, under: String, icon: String, parts: Vec<NewPart>) -> R<String> { let _saving = saving(); make_in(&root(), &name, &under, &icon, &parts) }

#[tauri::command(async)]
pub fn section_set(id: String, name: Option<String>, under: Option<String>, icon: Option<String>) -> R<()> { set_in(&id, name.as_deref(), under.as_deref(), icon.as_deref()) }

/// Away, never deleted: Undo and PC > Bin bring it back.
#[tauri::command(async)]
pub fn section_away(id: String) -> R<String> { let _saving = saving(); archive_in(&root(), &id) }

#[tauri::command(async)]
pub fn section_part_add(id: String, title: String, kind: String) -> R<()> { change(&id, |t| add_part(t, &NewPart { title, kind, lines: vec![] })) }

#[tauri::command(async)]
pub fn section_part_set(id: String, line: usize, raw: String, title: String) -> R<()> { change(&id, |t| set_part(t, line, &raw, &title)) }

#[tauri::command(async)]
pub fn section_part_move(id: String, line: usize, raw: String, down: bool) -> R<()> { change(&id, |t| move_part(t, line, &raw, down)) }

/// The part with its lines goes to the bin. Files stay in their folder.
#[tauri::command(async)]
pub fn section_part_cut(id: String, line: usize, raw: String) -> R<String> { take_out(&id, |t| drop_part(t, line, &raw)) }

#[tauri::command(async)]
pub fn section_row_add(id: String, line: usize, raw: String, fields: Vec<String>) -> R<()> { change(&id, |t| add_rows(t, line, &raw, &[fields])) }

#[tauri::command(async)]
pub fn section_row_set(id: String, line: usize, raw: String, fields: Vec<String>, done: bool) -> R<()> { change(&id, |t| set_row(t, line, &raw, &fields, done)) }

#[tauri::command(async)]
pub fn section_row_cut(id: String, line: usize, raw: String) -> R<String> { take_out(&id, |t| remove_at(t, line, &raw)) }

#[tauri::command(async)]
pub fn section_notes(id: String, line: usize, raw: String, was: String, text: String) -> R<()> { change(&id, |t| set_notes(t, line, &raw, &was, &text)) }

/// Opens the picker, then copies. None when you cancel.
#[tauri::command(async)]
pub fn section_file_pick(window: tauri::WebviewWindow, id: String, line: usize, raw: String) -> R<Option<crate::addfiles::Added>> {
    let got = crate::picker::pick(&window, crate::picker::Pick { folders: false, many: true, title: "Choose files to add", types: &[] })?;
    if got.is_empty() { return Ok(None); }
    copy(&id, line, &raw, &got).map(|x| Some(x.0))
}
/// Files that were dropped on the page.
#[tauri::command(async)]
pub fn section_file_drop(id: String, line: usize, raw: String, paths: Vec<String>) -> R<crate::addfiles::Added> {
    copy(&id, line, &raw, &paths.into_iter().map(PathBuf::from).filter(|p| p.is_absolute() && p.exists()).collect::<Vec<_>>()).map(|x| x.0)
}

/// Opens a file as a double click does: an installer starts, and Windows asks what it always asks. `name` "" opens the folder.
#[tauri::command(async)]
pub fn section_file_open(id: String, line: usize, raw: String, name: String, show: bool) -> R<()> {
    let p = if name.is_empty() { folder(&id, line, &raw)? } else { one(&id, line, &raw, &name)? };
    let s = p.to_string_lossy().replace('/', "\\");
    if show && !name.is_empty() {
        use std::os::windows::process::CommandExt;
        // Explorer reads the quotes itself, so they go in as they are. A file name cannot hold one.
        return std::process::Command::new("explorer").raw_arg(format!("/select,\"{s}\"")).spawn().map(|_| ()).map_err(|e| e.to_string());
    }
    crate::apps::win::launch(&s, "", &p.parent().unwrap_or(&p).to_string_lossy())
}

#[tauri::command(async)]
pub fn section_file_cut(id: String, line: usize, raw: String, name: String) -> R<String> {
    let p = one(&id, line, &raw, &name)?;
    if p.is_dir() {
        let t = chrono::Local::now();
        return crate::recycle::folder_in(&crate::library::onedrive(), &p, &t.format("%Y-%m-%d").to_string(), &t.format("%H:%M").to_string(), "deleted in Life OS sections");
    }
    crate::library::bin_files(&store(), &[p], "deleted in Life OS sections")?.pop().ok_or("It could not go to the bin".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "# My installers\n\nIn: PC\nIcon: box\nAnything by hand\n\n## For work · files\n\nFolder: Work\n\n## To get · list\n\n- [ ] Mouse\n- [x] Keys · the blue ones\nstray\n\n## Pages · cards\n\n- Logitech · https://example.com/a?b=1 · Drivers\n- Only words · more · and more\n\n## Prices · table\n\n| Name | Price |\n| --- | --- |\n| Mouse \\| pad | £20 |\n\n## Words\n\n- By hand\n\n## Weight · numbers\n\n- 2026-12-01 · 65.5\n\n## Notes · notes\n\nOne\n ## Two\n";

    fn raw_of(t: &str, title: &str) -> (usize, String) { let p = parse("x", t).parts.into_iter().find(|p| p.title == title).unwrap(); (p.line, p.raw) }

    #[test]
    fn a_section_reads_as_it_was_written() {
        let s = parse("my-installers", FILE);
        assert_eq!((s.name.as_str(), s.under.as_str(), s.icon.as_str()), ("My installers", "PC", "box"));
        assert_eq!(s.parts.iter().map(|p| (p.title.as_str(), p.kind.as_str(), p.rows.len())).collect::<Vec<_>>(), [("For work", "files", 0), ("To get", "list", 2), ("Pages", "cards", 2), ("Prices", "table", 1), ("Words", "list", 1), ("Weight", "numbers", 1), ("Notes", "notes", 0)]);
        assert_eq!((s.parts[0].folder.as_str(), s.parts[6].text.as_str()), ("Work", "One\n## Two"));
        assert_eq!(s.parts[1].rows[1].fields, ["Keys · the blue ones"]);
        assert_eq!(s.parts[2].rows[0].fields, ["Logitech", "https://example.com/a?b=1", "Drivers"]);
        assert_eq!(s.parts[2].rows[1].fields, ["Only words", "", "more · and more"]);
        assert_eq!((s.parts[3].head.as_ref().unwrap().fields.as_slice(), s.parts[3].rows[0].fields.as_slice()), (["Name".to_string(), "Price".into()].as_slice(), ["Mouse | pad".to_string(), "£20".into()].as_slice()));
        assert_eq!(parse("x", "## A · files\n\nFolder: ..\\..\\secret\n").parts[0].folder, "secret");
    }

    #[test]
    fn what_was_not_changed_stays_to_the_letter() {
        let (l, r) = raw_of(FILE, "To get");
        let t = add_rows(FILE, l, &r, &[vec!["Two\nlines [x] ## a".into()]]).unwrap();
        assert_eq!(t, FILE.replace("stray\n", "stray\n- [ ] Two lines [x] ## a\n"));
        let m = parse("x", FILE).parts[3].rows[0].clone();
        assert_eq!(set_row(FILE, m.line, &m.raw, &["A|b".into(), String::new(), "c".into()], false).unwrap(), FILE.replace("| Mouse \\| pad | £20 |", "| A\\|b |  | c |"));
        assert_eq!(parse("x", &set_row(FILE, m.line, &m.raw, &["A|b".into(), String::new(), "c".into()], false).unwrap()).parts[3].rows[0].fields, ["A|b", "", "c"]);
        let (l, r) = raw_of(FILE, "Notes");
        assert_eq!(set_notes(FILE, l, &r, "One\n## Two", "Three\n## Four").unwrap(), FILE.replace("One\n ## Two\n", "Three\n ## Four\n\n"));
        assert!(set_notes(FILE, l, &r, "older", "x").is_err() && add_rows(FILE, l + 1, &r, &[]).is_err());
        // A part that goes, or one that moves up and down again.
        let (l, r) = raw_of(FILE, "Pages");
        assert_eq!(parse("x", &drop_part(FILE, l, &r).unwrap()).parts.len(), 6);
        let up = move_part(FILE, l, &r, false).unwrap();
        assert_eq!(parse("x", &up).parts[1].title, "Pages");
        let (l, r) = raw_of(&up, "Pages");
        assert_eq!(move_part(&up, l, &r, true).unwrap(), FILE);
        let (l, r) = raw_of(FILE, "For work");
        assert_eq!(move_part(FILE, l, &r, false).unwrap(), FILE);
        let last = raw_of(FILE, "Notes");
        assert_eq!(parse("x", &move_part(FILE, last.0, &last.1, false).unwrap()).parts.iter().map(|p| p.title.as_str()).skip(5).collect::<Vec<_>>(), ["Notes", "Weight"]);
        // Another name keeps the folder, also of one that never said it.
        assert!(parse("x", &set_part(FILE, l, &r, "Job").unwrap()).parts[0].folder == "Work");
        assert_eq!(parse("x", &set_part("## A · files\n", 0, "## A · files", "B").unwrap()).parts[0].folder, "A");
        assert_eq!(set_top(FILE, Some("Set · up"), Some(""), Some("key")).unwrap(), FILE.replace("# My installers", "# Set - up").replace("In: PC\n", "").replace("Icon: box", "Icon: key"));
        assert!(set_top("## A\n", Some("N"), Some("PC"), None).unwrap().starts_with("# N\n\nIn: PC\n"));
    }

    #[test]
    fn only_what_can_be_read_again_is_written() {
        for (kind, f, line) in [("cards", vec!["", "https://www.example.com/x", ""], "- example.com · https://www.example.com/x"), ("cards", vec!["A · b", "", "c"], "- A - b · c"), ("numbers", vec!["£1,250.50", "2026-12-02"], "- 2026-12-02 · 1250.5"), ("list", vec!["last · every"], "- [ ] last · every")] {
            assert_eq!(made(kind, &f.iter().map(|x| x.to_string()).collect::<Vec<_>>(), false).unwrap(), line);
        }
        for (kind, f) in [("list", " "), ("cards", ""), ("numbers", "many"), ("table", " "), ("files", "a")] { assert!(made(kind, &[f.into()], false).is_err(), "{kind}"); }
        assert!(made("cards", &["a".into(), "javascript:x".into()], false).is_err());
        assert_eq!(said("cards", "Docs · read this · https://a.example/b"), ["Docs", "https://a.example/b", "read this"]);
    }

    #[test]
    fn a_new_one_never_takes_the_place_of_another() {
        let d = std::env::temp_dir().join(format!("life-os-own-{}-{}", std::process::id(), chrono::Local::now().timestamp_micros()));
        let make = |n: &str, p: &[NewPart]| make_in(&d, n, "PC", "", p).unwrap();
        let files = |t: &str| NewPart { title: t.into(), kind: "Files".into(), lines: vec![] };
        assert_eq!([make("Installers", &[files("Work"), files("work")]), make("installers!", &[]), make("São João", &[]), make("Con", &[]), make("***", &[])], ["installers", "installers-2", "sao-joao", "my-con", "section"]);
        assert_eq!(folders(&fs::read_to_string(d.join("sections/installers.md")).unwrap()), ["Work", "work 2"]);
        // Its files are read from their own folder, also what was put there by hand.
        let store = d.join("files");
        fs::create_dir_all(store.join("installers/Work/Pack")).unwrap();
        for f in ["b.exe", "A.msi", "desktop.ini", "c.exe.part"] { fs::write(store.join("installers/Work").join(f), "x").unwrap(); }
        let s = all_in(&d, &store).unwrap().into_iter().find(|s| s.id == "installers").unwrap();
        assert_eq!(s.parts[0].files.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["A.msi", "b.exe", "Pack"]);
        assert_eq!(find_in(&[store.join("installers/Work")], &["B".into()], true).len(), 1);
        assert_eq!((find_in(&[store.join("installers/Work")], &[], true).len(), find_in(&[store.join("installers/Work")], &[" ".into()], false).len()), (2, 0));
        // Put away: the file moves, its folder stays, and its name is not given to a new one.
        assert_eq!(archive_in(&d, "installers").unwrap(), "sections/archive/installers.md");
        assert!(store.join("installers/Work/b.exe").exists() && make("Installers", &[]) == "installers-3");
        assert_eq!(crate::shelf::restore_in(&d, "sections/archive/installers.md").unwrap(), "sections/installers.md");
        for bad in ["", "../x", "archive/installers", "_x", "a:b", "nothing"] { assert!(path_in(&d, bad).is_err(), "{bad}"); }
        fs::remove_dir_all(&d).unwrap();
    }
}
