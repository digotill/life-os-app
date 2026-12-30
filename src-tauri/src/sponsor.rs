//! Skip the sponsor of a YouTube video. SponsorBlock (sponsor.ajay.app, no key) knows where one stands: people mark it by hand. It never
//! hears which video plays: it gets the first four letters of a fingerprint of its id, and answers for each video that has the same four.
//!   `%LOCALAPPDATA%\LifeOSDesktop\sponsor\<video id>.json`  what it said, asked again after a day
//!   `…\sponsor\ids.json`                             the id of each video from a pasted link. The file has only its title, so it is known by
//!                                                    its size to the byte: that stays when it gets a new name or another folder

use crate::channels::{self, logic::video_ok};
use crate::library::{media_dir, stem};
use crate::notes::write_atomic;
use crate::updates::net::{get, json, with, R};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Seconds. `of`: how long the video was when it was marked, 0 when nobody knows. A video that was cut later has it in another place.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Part { from: f64, to: f64, of: f64 }
#[derive(Serialize, Deserialize, Default)]
struct Kept { at: i64, parts: Vec<Part> }

const AGAIN: i64 = 24 * 3600;
fn dir() -> PathBuf { crate::foryou::local().join("sponsor") }
fn load<T: serde::de::DeserializeOwned + Default>(f: &Path) -> T { std::fs::read_to_string(f).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
fn save(f: &Path, v: &impl Serialize) { if std::fs::create_dir_all(dir()).is_ok() && let Ok(t) = serde_json::to_string(v) { let _ = write_atomic(f, &t); } }

/// A pasted link is here now, as `file`.
pub fn came(file: &Path, id: &str) {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let Ok(md) = file.metadata() else { return };
    let f = dir().join("ids.json");
    let mut ids: BTreeMap<u64, String> = load(&f);
    ids.insert(md.len(), id.into());
    save(&f, &ids);
}

/// The id of a video of a channel is its name. None: it was here before the ids were kept, or it is no video from YouTube.
fn id_of(p: &Path) -> Option<String> {
    let id = if p.parent() == Some(channels::dir().as_path()) { stem(p) } else if p.starts_with(media_dir().join("YouTube")) { load::<BTreeMap<u64, String>>(&dir().join("ids.json")).remove(&p.metadata().ok()?.len())? } else { return None };
    video_ok(&id).then_some(id)
}

/// The parts of one video in the answer, in their order. Two that touch are one.
fn read(v: &Value, id: &str) -> Vec<Part> {
    let mut l: Vec<Part> = v.as_array().into_iter().flatten().filter(|x| x["videoID"] == id).flat_map(|x| x["segments"].as_array().into_iter().flatten())
        .filter(|s| s["actionType"] == "skip").filter_map(|s| Some(Part { from: s["segment"][0].as_f64()?, to: s["segment"][1].as_f64()?, of: s["videoDuration"].as_f64().unwrap_or(0.0) })).filter(|p| p.from >= 0.0 && p.to - p.from >= 1.0).collect();
    l.sort_by(|a, b| a.from.total_cmp(&b.from));
    let mut out: Vec<Part> = vec![];
    for p in l { match out.last_mut() { Some(o) if p.from <= o.to + 1.0 => o.to = o.to.max(p.to), _ => out.push(p) } }
    out
}

fn ask(id: &str) -> R<Vec<Part>> {
    let four: String = Sha256::digest(id.as_bytes()).iter().take(2).map(|b| format!("{b:02x}")).collect();
    let t = get("sponsor.json", &with(&format!("https://sponsor.ajay.app/api/skipSegments/{four}"), &[("categories", r#"["sponsor","selfpromo"]"#)]), 4)?;
    Ok(read(&json(&t)?, id))
}

/// Where the sponsors of this video are. Empty when nobody marked one, and without the internet.
#[tauri::command(async)]
pub fn sponsor_find(path: String) -> Vec<Part> {
    let Some(id) = id_of(Path::new(&path)) else { return vec![] };
    let (f, now) = (dir().join(format!("{id}.json")), chrono::Local::now().timestamp());
    let kept: Kept = load(&f);
    if (kept.at..kept.at + AGAIN).contains(&now) { return kept.parts; }
    let Ok(parts) = ask(&id) else { return kept.parts };
    save(&f, &Kept { at: now, parts: parts.clone() });
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_parts_of_this_video_and_two_that_touch_are_one() {
        let l = ask("E2Evideo001").unwrap();
        assert_eq!(l, vec![Part { from: 2.0, to: 9.5, of: 20.0 }, Part { from: 14.0, to: 17.0, of: 0.0 }]);
        assert_eq!(ask("another0001").unwrap(), vec![Part { from: 1.0, to: 5.0, of: 90.0 }]);
        assert!(ask("nobody00001").unwrap().is_empty() && read(&Value::Null, "a").is_empty());
    }

    #[test]
    fn a_video_with_a_new_name_is_still_known() {
        let (yt, ch) = (media_dir().join("YouTube"), channels::dir());
        for d in [&yt, &ch] { std::fs::create_dir_all(d).unwrap(); }
        let (a, b, c) = (yt.join("sponsor test.mp4"), yt.join("sponsor test two.mp4"), ch.join("E2Evideo001.mp4"));
        std::fs::write(&a, vec![1u8; 48_611]).unwrap();
        came(&a, "E2Evideo001");
        std::fs::rename(&a, &b).unwrap();
        assert_eq!(id_of(&b).as_deref(), Some("E2Evideo001"));
        assert_eq!(sponsor_find(crate::library::text(&b)).len(), 2);
        assert_eq!(id_of(&c).as_deref(), Some("E2Evideo001"), "a channel's video has its id as its name");
        std::fs::write(&b, vec![1u8; 48_612]).unwrap();
        assert!(id_of(&b).is_none() && id_of(&ch.join("no id.mp4")).is_none() && id_of(Path::new(r"C:\Films\E2Evideo001.mp4")).is_none());
        std::fs::remove_file(&b).unwrap();
    }
}
