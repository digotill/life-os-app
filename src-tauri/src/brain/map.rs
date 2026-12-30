//! Which note leads to which: `[[Name]]` as Obsidian writes it, and the name of a file in a text, `rules/git.md`, as Claude writes it.
//! A file is read once and then only when it changed. One that is only in the cloud is not brought down for this: it stands there without its links.

use super::Page;
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

/// Two notes that lead to each other, by their place in `files`, the smaller one first.
#[derive(Serialize, Debug)]
pub struct Map { pub files: Vec<String>, pub links: Vec<(u32, u32)> }

/// A name a text leads to. `sure`: it is a link, and not only the name of a file.
#[derive(Clone, Debug, PartialEq)]
struct To { name: String, sure: bool }

fn leads(text: &str) -> Vec<To> {
    static LINK: LazyLock<fancy_regex::Regex> = LazyLock::new(|| fancy_regex::Regex::new(r#"\[\[([^\]\[|#^\n]+)|\]\(<?([^)>\n]+?\.(?i:md))(?:#[^)>\n]*)?>?\)|([^\s`"'()\[\]<>|*,;]+\.(?i:md))\b"#).expect("it is a good pattern"));
    let mut out: Vec<To> = LINK.captures_iter(text).filter_map(Result::ok).filter_map(|c| {
        let name = c.get(1).or(c.get(2)).or(c.get(3))?.as_str().replace("%20", " ").replace('\\', "/").to_lowercase();
        let name = name.trim().trim_start_matches(['.', '/']).trim_end_matches(".md").to_string();
        (!name.is_empty() && !name.contains("://")).then_some(To { name, sure: c.get(3).is_none() })
    }).collect();
    out.sort_by(|a, b| a.name.cmp(&b.name).then(b.sure.cmp(&a.sure)));
    out.dedup_by(|b, a| a.name == b.name);
    out
}

type Seen = HashMap<PathBuf, ((u64, u64), Vec<To>)>;

fn read_all(pages: &[Page]) -> Vec<Vec<To>> {
    static SEEN: LazyLock<Mutex<Seen>> = LazyLock::new(Mutex::default);
    let seen = SEEN.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let one = |p: &Page| match seen.get(&p.path) {
        Some((stamp, l)) if *stamp == (p.at, p.size) => l.clone(),
        _ if p.away => vec![],
        _ => leads(&super::words_of(p)),
    };
    let many = pages.len().div_ceil(std::thread::available_parallelism().map_or(4, |n| n.get().min(8))).max(1);
    let out: Vec<Vec<To>> = std::thread::scope(|s| {
        let all: Vec<_> = pages.chunks(many).map(|c| s.spawn(|| c.iter().map(one).collect::<Vec<_>>())).collect();
        all.into_iter().flat_map(|t| t.join().unwrap_or_default()).collect()
    });
    if out.len() == pages.len() { *SEEN.lock().unwrap_or_else(|e| e.into_inner()) = pages.iter().zip(&out).filter(|(p, _)| !p.away).map(|(p, l)| (p.path.clone(), ((p.at, p.size), l.clone()))).collect(); }
    out
}

/// The whole path says it, else the one in the same folder, else the first of that name. A mere file name that many have, such as
/// README.md, leads nowhere.
fn find(to: &To, from: usize, low: &[String], by: &HashMap<&str, Vec<usize>>) -> Option<usize> {
    let all = by.get(to.name.rsplit('/').next()?)?;
    let folder = |i: usize| low[i].rsplit_once('/').map_or("", |x| x.0);
    let near = |i: &&usize| folder(**i) == folder(from);
    if to.name.contains('/') && let Some(i) = all.iter().find(|i| low[**i].ends_with(&format!("/{}", to.name))) { return Some(*i); }
    all.iter().find(near).or_else(|| all.first().filter(|_| to.sure || all.len() == 1)).copied()
}

pub(super) fn of(pages: &[Page]) -> Map {
    let low: Vec<String> = pages.iter().map(|p| { let l = p.file.to_lowercase(); l.rsplit_once('.').map_or(l.clone(), |x| x.0.into()) }).collect();
    let mut by: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, l) in low.iter().enumerate() { by.entry(l.rsplit('/').next().unwrap_or(l)).or_default().push(i); }
    let mut links = BTreeSet::new();
    for (i, all) in read_all(pages).iter().enumerate() {
        for to in all { if let Some(j) = find(to, i, &low, &by).filter(|j| *j != i) { links.insert((i.min(j) as u32, i.max(j) as u32)); } }
    }
    Map { files: pages.iter().map(|p| p.file.clone()).collect(), links: links.into_iter().collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_lead_to_each_other() {
        let top = std::env::temp_dir().join(format!("lifeos-map-{}", std::process::id()));
        for (p, t) in [("Index.md", "[[git]], [[Setup|the setup]] and [[git#One]] ![[nothing]]\nhttps://x.y/readme.md"), ("rules/git.md", "See `rules/look.md` and [a](../Setup.md)"), ("rules/look.md", "README.md"), ("rules/README.md", ""), ("Setup.md", "README.md, [[readme]]"), ("other/readme.md", "git.md")] {
            let p = top.join(p);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, t).unwrap();
        }
        let mut pages = super::super::list(&[("N".into(), top.clone())], &[]);
        pages.sort_by(|a, b| a.file.cmp(&b.file));
        let m = of(&pages);
        let names: Vec<String> = m.links.iter().map(|(a, b)| format!("{}-{}", &m.files[*a as usize][2..], &m.files[*b as usize][2..])).collect();
        // look and README stand in one folder; Setup says README twice, once as a link: the first of that name.
        assert_eq!(names, ["Index.md-Setup.md", "Index.md-rules/git.md", "Setup.md-other/readme.md", "Setup.md-rules/git.md", "other/readme.md-rules/git.md", "rules/README.md-rules/look.md", "rules/git.md-rules/look.md"]);
        std::fs::remove_dir_all(&top).unwrap();
    }
}
