//! Pictures for titles: a poster or a wide (16:9) picture for any movie, show, anime, manga, comic or game.
//! `covers/find.rs` looks for them. They are kept in `Life OS\media\covers` as
//! `<slug>.<ext>` or `<slug>.wide.<ext>`, so a title shows the same picture on every page.
//! The page makes the slug from the title; this side only checks it.
//! A title with no picture gets one by itself (`covers.svelte.ts` asks for it). `media\covers\off.md` lists the titles where
//! the user took the picture off: those never get one again.

pub mod blurb;
mod brave;
mod commons;
mod openverse;
mod connect;
pub mod find;

use crate::convert::{tool, NO_WINDOW};
use crate::foryou;
use crate::library::{allow, mtime, onedrive, text, thumb_key, trash_move};
use crate::notes::{item, read, root, saving, write_atomic};
use base64::Engine;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, UNIX_EPOCH};

pub(crate) use brave::BAD_KEY as NO_SUCH_KEY;

type R<T> = Result<T, String>;

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const EXTS: &[&str] = &["jpg", "png", "webp", "gif", "avif"];
pub(crate) const BIG: u64 = 15 << 20; // the largest picture to download
const SMALL: u64 = 3 << 20; // the largest preview: a source with no small one gives the picture itself
const OFFLINE: &str = "The image search did not answer. Check the internet and try again, or paste a picture.";

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(connect::agent);

fn net(_: ureq::Error) -> String { OFFLINE.into() }

/// The saved pictures of one title; `v` changes when one is replaced, so the page does not show the old one from its cache.
#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Art { pub poster: String, pub wide: String, pub v: u64, /** no picture is picked for this title by itself */ pub off: bool }

/// Letters, digits and single dashes, at most 80 characters: what the page's slug of a title looks like.
pub fn slug_ok(s: &str) -> bool {
    !s.is_empty() && s.chars().count() <= 80 && !s.starts_with('-') && !s.ends_with('-') && !s.contains("--")
        && s.chars().all(|c| c == '-' || (c.is_alphanumeric() && !c.is_uppercase()))
}

/// The picture type from its first bytes, so a web page saved as `.jpg` is refused.
pub fn kind(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(&[0xFF, 0xD8, 0xFF]) { Some("jpg") }
    else if b.starts_with(b"\x89PNG\r\n\x1a\n") { Some("png") }
    else if b.len() >= 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" { Some("webp") }
    else if b.starts_with(b"GIF8") { Some("gif") }
    else if b.len() >= 12 && &b[4..8] == b"ftyp" && matches!(&b[8..12], b"avif" | b"avis") { Some("avif") }
    else { None }
}

pub(crate) fn dir() -> PathBuf { root().join("media").join("covers") }
fn slot(slug: &str, wide: bool) -> String { if wide { format!("{slug}.wide") } else { slug.to_string() } }

/// The saved pictures in `dir`, by slug.
pub fn scan(dir: &Path) -> HashMap<String, Art> {
    let mut m: HashMap<String, Art> = HashMap::new();
    for f in fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
        let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        if !f.is_file() || !EXTS.contains(&ext.as_str()) { continue; }
        let stem = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let v = fs::metadata(&f).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64);
        let (key, wide) = match stem.strip_suffix(".wide") { Some(s) => (s.to_string(), true), None => (stem, false) };
        let a = m.entry(key).or_default();
        if wide { a.wide = text(&f) } else { a.poster = text(&f) }
        a.v = a.v.max(v);
    }
    for s in off_list(dir) { m.entry(s).or_default().off = true; }
    m
}

fn off_file(dir: &Path) -> PathBuf { dir.join("off.md") }
fn off_list(dir: &Path) -> Vec<String> {
    read(&off_file(dir)).unwrap_or_default().lines().filter_map(item).map(|s| s.trim().to_string()).filter(|s| slug_ok(s)).collect()
}
/// Adds a title to `off.md`, once.
fn off_add(dir: &Path, slug: &str) -> R<()> {
    let _one = saving();
    if off_list(dir).iter().any(|s| s == slug) { return Ok(()); }
    let old = read(&off_file(dir))?;
    let head = if old.trim().is_empty() { "# Titles that get no picture by themselves\n\nTake a line out to let Life OS look for one again.\n" } else { old.trim_end() };
    write_atomic(&off_file(dir), &format!("{}\n{}- {slug}\n", head.trim_end(), if old.trim().is_empty() { "\n" } else { "" }))
}

/// The files saved for one slot of a title, whatever their type.
fn saved(dir: &Path, slug: &str, wide: bool) -> Vec<PathBuf> {
    EXTS.iter().map(|x| dir.join(format!("{}.{x}", slot(slug, wide)))).filter(|p| p.is_file()).collect()
}

/// Moves the old pictures of a slot to the OneDrive trash folder.
fn bin(od: &Path, dir: &Path, slug: &str, wide: bool) -> R<()> {
    let now = chrono::Local::now();
    let (day, time) = (now.format("%Y-%m-%d").to_string(), now.format("%H:%M").to_string());
    for f in saved(dir, slug, wide) { trash_move(od, dir, &f, &day, &time, "replaced in Life OS covers")?; }
    Ok(())
}

/// Saves a picture for a title. The old one goes to the trash folder first; a failure leaves it where it was.
pub fn keep_in(od: &Path, dir: &Path, slug: &str, wide: bool, bytes: &[u8]) -> R<String> {
    if !slug_ok(slug) { return Err("That title cannot have a picture".into()); }
    let ext = kind(bytes).ok_or("That is not a picture Life OS can show. JPG, PNG, WebP, GIF and AVIF work.")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let file = dir.join(format!("{}.{ext}", slot(slug, wide)));
    let tmp = file.with_extension(format!("{ext}.tmp"));
    fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    if let Err(e) = bin(od, dir, slug, wide) { let _ = fs::remove_file(&tmp); return Err(e); }
    fs::rename(&tmp, &file).map_err(|e| e.to_string())?;
    Ok(text(&file))
}

pub(crate) fn fetch(url: &str, max: u64) -> R<Vec<u8>> {
    get(url, max, 15)
}
/// `secs` is all the time it may take.
fn get(url: &str, max: u64, secs: u64) -> R<Vec<u8>> {
    // Always with a lock, also where the search names the old address. So nothing in the home network answers either.
    let url = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).ok_or("Only web links work here")?;
    let ua = if find::OPEN.iter().any(|h| url.starts_with(h)) || openverse::gave(url) { foryou::UA } else { UA };
    let mut res = AGENT.get(format!("https://{url}")).config().timeout_global(Some(Duration::from_secs(secs))).build().header("User-Agent", ua).call().map_err(net)?;
    res.body_mut().with_config().limit(max).read_to_vec().map_err(|_| "That picture would not download. Try another one.".to_string())
}

pub(crate) fn unescape(s: &str) -> String {
    s.replace("&quot;", "\"").replace("&#39;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

#[tauri::command(async)]
pub fn covers_list(app: tauri::AppHandle) -> HashMap<String, Art> {
    allow(&app, &dir());
    let small = small_dir();
    // Made and allowed before the list names a picture in them: the page may ask for it at once.
    for d in [&small, &foryou::covers_dir()] { let _ = fs::create_dir_all(d); allow(&app, d); }
    let mut m = all_art();
    let missing = use_small(&mut m, &small);
    if !missing.is_empty() { std::thread::spawn(move || shrink(missing)); } // the list does not wait for them
    m
}

/// The kept pictures, then the For you ones for the titles that have none kept.
fn all_art() -> HashMap<String, Art> {
    let mut m = scan(&dir());
    for (s, a) in scan_loose(&foryou::covers_dir(), &foryou::steam_slugs()) { m.entry(s).or_insert(a); }
    m
}

// ---- Small copies ----
// The page draws covers from small copies in this PC's app data: decoding full pictures froze every page change.

fn small_dir() -> PathBuf { PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\covers-small") }
const POSTER: u32 = 480; // the banner's poster, the widest place for one, at 175%
const WIDE: u32 = 1920; // the banner

/// Named by the file, its size and its time, so a new picture gets a new copy.
/// shortcut: the copies of replaced pictures stay (about 40 KB each); clear the folder if it grows.
fn small_name(dir: &Path, src: &str, w: u32) -> Option<PathBuf> {
    let md = fs::metadata(src).ok()?;
    Some(dir.join(format!("{}.jpg", thumb_key(&format!("{src}|{w}"), md.len(), mtime(&md)))))
}

/// Puts each small copy that is there in place of its picture; returns the ones still to make.
fn use_small(m: &mut HashMap<String, Art>, dir: &Path) -> Vec<(String, PathBuf, u32)> {
    let mut missing = vec![];
    for a in m.values_mut() {
        for (path, w) in [(&mut a.poster, POSTER), (&mut a.wide, WIDE)] {
            if path.is_empty() || path.ends_with(".gif") { continue; } // a moving picture stays as it is
            let Some(small) = small_name(dir, path, w) else { continue };
            if small.is_file() { *path = text(&small) } else { missing.push((path.clone(), small, w)) }
        }
    }
    missing
}

/// The small copy of a picture that is about to be saved, under a passing name. None without ffmpeg, for a moving
/// picture, and for one ffmpeg cannot read. It is made first: a copy that came minutes later left the full picture on the page.
fn small_of(bytes: &[u8], w: u32) -> Option<PathBuf> {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    if kind(bytes)? == "gif" { return None; }
    let d = small_dir();
    fs::create_dir_all(&d).ok()?;
    let raw = d.join(format!("{}.{}.raw", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let small = raw.with_extension("new.jpg");
    let ok = fs::write(&raw, bytes).is_ok() && convert(&raw, &fit(w), &small);
    let _ = fs::remove_file(&raw);
    ok.then_some(small)
}
/// Gives the small copy its name, now that its picture is saved as `file`.
fn settle(small: Option<PathBuf>, file: &str, w: u32) {
    let Some(small) = small else { return };
    if small_name(&small_dir(), file, w).is_none_or(|to| fs::rename(&small, to).is_err()) { let _ = fs::remove_file(&small); }
}
/// On white: a JPEG has no see-through parts, and the name of a game that Wikipedia gives is often black on nothing.
fn fit(w: u32) -> String { format!("scale='min({w},iw)':-2,format=rgba,split[a][b];[a]drawbox=c=white:t=fill:replace=1[bg];[bg][b]overlay=format=auto") }

/// Saves a picture with its small copy, so the next list has both.
fn keep_both(od: &Path, dir: &Path, slug: &str, wide: bool, bytes: &[u8], small: Option<PathBuf>) -> R<String> {
    let w = if wide { WIDE } else { POSTER };
    let small = small.or_else(|| small_of(bytes, w));
    let f = keep_in(od, dir, slug, wide, bytes).inspect_err(|_| if let Some(s) = &small { let _ = fs::remove_file(s); })?;
    settle(small, &f, w);
    Ok(f)
}

/// The first of these links that gives a picture, with its small copy. One that ffmpeg cannot read is a broken download
/// (a page that calls itself a JPEG, half a file): then the next link is asked, and it is taken only when none is better.
fn whole(urls: &[&str], w: u32, get: impl Fn(&str) -> R<Vec<u8>>) -> R<(Vec<u8>, Option<PathBuf>)> {
    let (mut err, mut poor) = (None, None);
    for u in urls {
        match get(u).and_then(|b| kind(&b).map(|k| (k, b)).ok_or_else(|| "That is not a picture Life OS can show. JPG, PNG, WebP, GIF and AVIF work.".into())) {
            Ok((k, b)) => {
                let small = small_of(&b, w);
                if small.is_some() || k == "gif" || tool("ffmpeg").is_none() { return Ok((b, small)); }
                poor.get_or_insert(b);
            }
            Err(e) => { err.get_or_insert(e); }
        }
    }
    poor.map(|b| (b, None)).ok_or_else(|| err.unwrap_or_default())
}

/// Makes the missing copies one at a time. One ffmpeg cannot read keeps its full picture and is not tried again.
fn shrink(missing: Vec<(String, PathBuf, u32)>) {
    static TRIED: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Mutex::default);
    let mut tried = TRIED.lock().unwrap_or_else(|e| e.into_inner());
    for (src, small, w) in missing {
        if tried.insert(small.clone()) && !small.is_file() { convert(Path::new(&src), &fit(w), &small); }
    }
}

/// The covers of For you titles (foryou.rs): a cache on this PC. `<slug>.none` marks one the search found nothing for.
/// `<slug>.own` is the source's own picture and wins. `steam` titles take no other: one found by name may be another game's.
fn scan_loose(dir: &Path, steam: &HashSet<String>) -> HashMap<String, Art> {
    let mut m = scan(dir);
    m.retain(|s, _| !steam.contains(s));
    let own: Vec<String> = m.keys().filter(|k| k.ends_with(".own")).cloned().collect();
    for k in own { let a = m.remove(&k).unwrap_or_default(); m.insert(k.trim_end_matches(".own").into(), a); }
    for f in fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
        let s = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        if f.extension().is_some_and(|x| x == "none") && !steam.contains(&s) { m.entry(s).or_default().off = true; }
    }
    m
}

/// Puts the cover of a For you title with the kept ones, once he plans that title.
#[tauri::command(async)]
pub fn cover_keep(slug: String) -> R<()> {
    if !slug_ok(&slug) || taken(&dir(), &slug) { return Ok(()); }
    let d = foryou::covers_dir();
    let by_name = if foryou::steam_slugs().contains(&slug) { vec![] } else { saved(&d, &slug, false) };
    let Some(f) = saved(&d, &format!("{slug}.own"), false).into_iter().chain(by_name).next() else { return Ok(()) };
    keep_both(&onedrive(), &dir(), &slug, false, &fs::read(&f).map_err(|e| e.to_string())?, None).map(|_| ())
}

/// What the web has for a title of this kind, without the previews, so the picker can lay them out at once; `cover_thumb` brings each one.
#[tauri::command(async)]
pub fn cover_search(title: String, kind: String, wide: bool) -> R<find::Found> { find::find(&title, &kind, wide) }

/// What one source of free words has: for a title with its `kind`, or for words of the user's own with none.
#[tauri::command(async)]
pub fn cover_web(source: String, words: String, kind: String, wide: bool) -> R<Vec<find::Hit>> { find::web(&source, &words, &kind, wide) }

/// Whether a key for Brave is saved, and how many searches of this month are used. The key itself never goes back to a page.
#[tauri::command(async)]
pub fn cover_key() -> brave::Key { brave::state() }
#[tauri::command(async)]
pub fn cover_key_set(key: String) -> R<()> { brave::keep(&key) }

/// One preview as a `data:` URL.
#[tauri::command(async)]
pub fn cover_thumb(url: String) -> R<String> {
    let b = get(&url, SMALL, 6)?; // the tile waits for it, and one that is late goes away
    let k = kind(&b).ok_or("Not a picture")?;
    Ok(format!("data:image/{};base64,{}", if k == "jpg" { "jpeg" } else { k }, base64::engine::general_purpose::STANDARD.encode(&b)))
}

/// The Steam app id of a game by its exact name, from Steam's own store search: Steam has a real cover for it.
#[tauri::command(async)]
pub fn cover_steam(title: String) -> R<Option<String>> {
    let mut res = AGENT.get("https://store.steampowered.com/api/storesearch/").query("term", title.trim()).query("l", "english").query("cc", "gb").header("User-Agent", UA).call().map_err(net)?;
    steam_match(&res.body_mut().read_to_string().map_err(net)?, &title)
}

/// The games of an answer of Steam's store search: app id and name.
fn steam_list(v: &Value) -> R<Vec<(String, String)>> {
    Ok(v["items"].as_array().ok_or("Steam gave no list. Try again later.")?.iter().filter_map(|i| Some((i["id"].as_u64()?.to_string(), i["name"].as_str()?.to_string()))).collect())
}

/// None only when Steam answered and does not know the name; that is kept for a month. A page that says "busy" is no answer.
fn steam_match(json: &str, title: &str) -> R<Option<String>> {
    let plain = |s: &str| s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    Ok(steam_list(&serde_json::from_str(json).unwrap_or_default())?.into_iter().find(|g| plain(&g.1) == plain(title)).map(|g| g.0))
}

// ---- Steam's own pictures, by app id ----
// Newer games keep them under a folder that only Steam knows, so the address is asked for, never made up.

/// What Steam has for these games, in one question. It carries the app ids and nothing else.
pub(crate) fn steam_items(ids: &[&str]) -> R<String> {
    let ids: Vec<Value> = ids.iter().filter_map(|i| i.parse::<u64>().ok()).map(|i| json!({ "appid": i })).collect();
    let ask = json!({ "ids": ids, "context": { "language": "english", "country_code": "GB" }, "data_request": { "include_assets": true } });
    let mut res = AGENT.get("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/").query("input_json", ask.to_string()).header("User-Agent", UA).call().map_err(net)?;
    res.body_mut().read_to_string().map_err(net)
}

/// Each app id's picture address: the tall library picture, else the wide header one (true).
pub(crate) fn steam_assets(json: &str) -> HashMap<String, (String, bool)> { steam_first(json, &["library_capsule_2x", "library_capsule", "header"]) }
/// The one for a box that lies: the store's main picture, 616 x 353, else the header (true), which is longer and lower.
fn steam_wide(json: &str) -> HashMap<String, (String, bool)> { steam_first(json, &["main_capsule", "header"]) }
fn steam_first(json: &str, files: &[&str]) -> HashMap<String, (String, bool)> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    v["response"]["store_items"].as_array().into_iter().flatten().filter_map(|i| {
        Some((i["appid"].as_u64()?.to_string(), files.iter().find_map(|k| Some((steam_file(i, k)?, *k == "header")))?))
    }).collect()
}
/// The address of one of a game's pictures. `kind` is Steam's word for it.
fn steam_file(item: &Value, kind: &str) -> Option<String> {
    let a = &item["assets"];
    Some(format!("https://shared.akamai.steamstatic.com/store_item_assets/{}", a["asset_url_format"].as_str()?.replace("${FILENAME}", a[kind].as_str()?)))
}

/// A wide header as a tall cover: all of it in the middle, over a blurred and darker copy.
const TALL: &str = "split[a][b];[a]scale=600:900:force_original_aspect_ratio=increase,crop=600:900,boxblur=24:2,eq=brightness=-0.2[bg];[b]scale=600:-2[fg];[bg][fg]overlay=0:(H-h)/2";

/// One picture made from another by ffmpeg, as a JPEG at `out`. False without ffmpeg or when it cannot read it.
/// A copy of a picture at most `w` wide, as a JPEG. False without ffmpeg, or when it cannot read the picture.
pub(crate) fn shrink_to(src: &Path, out: &Path, w: u32) -> bool { convert(src, &fit(w), out) }
fn convert(src: &Path, filter: &str, out: &Path) -> bool {
    let Some(ff) = tool("ffmpeg") else { return false };
    let part = out.with_extension(format!("{}.tmp", std::process::id()));
    let ok = Command::new(ff).args(["-v", "error", "-nostdin", "-y"]).args(crate::convert::ONE_FILE).arg("-i").arg(src).args(["-filter_complex", filter, "-frames:v", "1", "-q:v", "3", "-f", "mjpeg"]).arg(&part)
        .creation_flags(NO_WINDOW).stdin(Stdio::null()).output().is_ok_and(|o| o.status.success()) && fs::rename(&part, out).is_ok();
    if !ok { let _ = fs::remove_file(&part); } // ffmpeg leaves an empty one when it cannot read the picture
    ok
}

/// A copy as small as a poster on the page, for a picture that is not a title's own.
pub(crate) fn reduce(src: &Path, out: &Path) -> bool { convert(src, &fit(POSTER), out) }

/// Whether a For you title needs no fetch: he has a picture or took it off, or the pick cache has one. `own` asks for the source's own.
pub(crate) fn has_picture(slug: &str, own: bool) -> bool {
    let c = foryou::covers_dir();
    !slug_ok(slug) || taken(&dir(), slug) || !saved(&c, &format!("{slug}.own"), false).is_empty() || (!own && (!saved(&c, slug, false).is_empty() || c.join(format!("{slug}.none")).is_file()))
}

/// Makes every small copy that is missing, for the run in the background.
pub(crate) fn shrink_all() {
    let small = small_dir();
    let _ = fs::create_dir_all(&small);
    shrink(use_small(&mut all_art(), &small));
}

/// Saves a source's own picture of a title as `<slug>.own.<ext>`, in the For you cache `dir`.
pub(crate) fn save_own(dir: &Path, slug: &str, bytes: &[u8], header: bool) -> R<PathBuf> {
    if !slug_ok(slug) { return Err("That title cannot have a picture".into()); }
    let ext = kind(bytes).ok_or("Not a picture")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let (raw, file) = (dir.join(format!("{slug}.{}.raw.tmp", std::process::id())), dir.join(format!("{slug}.own.{ext}")));
    fs::write(&raw, bytes).map_err(|e| e.to_string())?;
    let tall = dir.join(format!("{slug}.own.jpg"));
    if header && convert(&raw, TALL, &tall) { let _ = fs::remove_file(&raw); return Ok(tall); }
    fs::rename(&raw, &file).map_err(|e| e.to_string())?;
    Ok(file)
}

/// Saves the picture of each (slug, app id) Steam has one for, from its answer `json`. `get` downloads one.
pub(crate) fn save_steam(dir: &Path, want: &[(String, &str)], json: &str, get: impl Fn(&str) -> R<Vec<u8>>) -> Vec<PathBuf> {
    let found = steam_assets(json);
    want.iter().filter_map(|(slug, id)| {
        let (url, header) = found.get(*id)?;
        get(url).and_then(|b| save_own(dir, slug, &b, *header)).ok()
    }).collect()
}

/// A game's own pictures, asked for by a cover or a folder of clips: the tall one, and the store's wide one beside it. One that is
/// there stays. `loose` is a For you title: it gets the tall one alone, which stays in this PC's cache.
#[tauri::command(async)]
pub fn cover_steam_art(app: tauri::AppHandle, slug: String, id: String, loose: bool) -> R<()> {
    if !slug_ok(&slug) { return Ok(()); }
    let (tall, wide) = free(&dir(), &slug);
    if !wide || (loose && !tall) { return Ok(()); }
    let cache = foryou::covers_dir();
    // the run in the background may have brought it since the page read the list
    let mut own = saved(&cache, &format!("{slug}.own"), false).pop();
    if loose && own.is_some() { allow(&app, &cache); return Ok(()); }
    let json = steam_items(&[&id])?;
    // The tall one first: with a wide one alone the Games page would cut that to a poster.
    if tall {
        if own.is_none() { own = save_steam(&cache, &[(slug.clone(), &id)], &json, |u| fetch(u, BIG)).pop(); }
        let Some(f) = own else { return if steam_assets(&json).contains_key(&id) { Err(OFFLINE.into()) } else { Ok(()) } };
        let bytes = fs::read(&f).map_err(|e| e.to_string())?;
        if loose { settle(small_of(&bytes, POSTER), &text(&f), POSTER); allow(&app, &cache); return Ok(()); }
        keep_both(&onedrive(), &dir(), &slug, false, &bytes, None)?;
    }
    if let Some((url, _)) = steam_wide(&json).get(&id) {
        let bytes = fetch(url, BIG)?;
        if free(&dir(), &slug).1 { keep_both(&onedrive(), &dir(), &slug, true, &bytes, None)?; } // he may have chosen one meanwhile
    }
    allow(&app, &dir());
    Ok(())
}

/// Saves the picture at `url`; when it will not download, `backup` (the preview) is used instead.
/// `auto` is a picture Life OS picked by itself: it never replaces one, and never comes back after the user took it off.
/// `loose` is one for a For you title, which stays out of OneDrive.
#[tauri::command(async)]
pub fn cover_save(app: tauri::AppHandle, slug: String, wide: bool, url: String, backup: Option<String>, auto: Option<bool>, loose: Option<bool>) -> R<String> {
    let links: Vec<&str> = [url.as_str()].into_iter().chain(backup.as_deref().filter(|b| !b.is_empty())).collect();
    let (bytes, small) = whole(&links, if wide { WIDE } else { POSTER }, |u| fetch(u, BIG))?;
    let d = foryou::covers_dir();
    // One came while this one was on its way: it stays, and the small copy made here goes.
    let (tall, broad) = free(&dir(), &slug); // a game with a poster may still get its wide picture
    if auto == Some(true) && !(if wide { broad } else { tall }) || loose == Some(true) && !saved(&d, &slug, false).is_empty() {
        if let Some(s) = small { let _ = fs::remove_file(s); }
        return Ok(String::new());
    }
    if loose == Some(true) {
        let f = keep_both(&d, &d, &slug, false, &bytes, small)?; // nothing is there to replace, so nothing goes to a bin
        allow(&app, &d);
        return Ok(f);
    }
    let f = keep_both(&onedrive(), &dir(), &slug, wide, &bytes, small)?;
    allow(&app, &dir());
    Ok(f)
}

/// Saves a picture that came by itself, unless one is there by now or the user took it off. Says whether it was saved.
pub(crate) fn keep_new(slug: &str, bytes: &[u8]) -> R<bool> {
    if !slug_ok(slug) || taken(&dir(), slug) { return Ok(false); }
    keep_both(&onedrive(), &dir(), slug, false, bytes, None).map(|_| true)
}

/// Whether a title may get a poster and a wide picture by itself. A wide one alone can be the cover the user chose, so no poster comes over it.
fn free(dir: &Path, slug: &str) -> (bool, bool) {
    let wide = saved(dir, slug, true).is_empty() && !off_list(dir).iter().any(|s| s == slug);
    (wide && saved(dir, slug, false).is_empty(), wide)
}
/// A title that has a picture, or must not get one by itself.
fn taken(dir: &Path, slug: &str) -> bool { !free(dir, slug).0 }

/// Saves a pasted picture: the bytes are the body, `slug` and `wide` are headers.
#[tauri::command(async)]
pub fn cover_save_bytes(app: tauri::AppHandle, req: tauri::ipc::Request<'_>) -> R<String> {
    let h = |k: &str| req.headers().get(k).and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
    let slug = percent_decode(&h("slug"));
    let tauri::ipc::InvokeBody::Raw(bytes) = req.body() else { return Err("No picture data".into()) };
    if bytes.len() as u64 > BIG { return Err("That picture is too big.".into()); }
    let f = keep_both(&onedrive(), &dir(), &slug, h("wide") == "1", bytes, None)?;
    allow(&app, &dir());
    Ok(f)
}

/// A header holds only ASCII, so the page sends the slug percent-encoded.
pub(crate) fn percent_decode(s: impl AsRef<str>) -> String {
    url::form_urlencoded::parse(format!("s={}", s.as_ref()).as_bytes()).next().map(|(_, v)| v.into_owned()).unwrap_or_default()
}

/// Moves a title's picture to the OneDrive trash folder, and keeps Life OS from picking one for it again.
#[tauri::command(async)]
pub fn cover_remove(slug: String, wide: bool) -> R<()> {
    if !slug_ok(&slug) { return Err("That title cannot have a picture".into()); }
    off_add(&dir(), &slug)?;
    bin(&onedrive(), &dir(), &slug, wide)
}

/// Gives the pictures of one title to another name of it, as when a recipe gets a new name. A picture that is there stays.
fn move_in(dir: &Path, from: &str, to: &str) -> R<()> {
    if !slug_ok(from) || !slug_ok(to) { return Err("That title cannot have a picture".into()); }
    for wide in [false, true] {
        if from == to || !saved(dir, to, wide).is_empty() { continue; }
        for f in saved(dir, from, wide) {
            let ext = f.extension().unwrap_or_default().to_string_lossy().into_owned();
            crate::previews::patient(|| fs::rename(&f, dir.join(format!("{}.{ext}", slot(to, wide))))).map_err(|e| e.to_string())?; // the page may be reading it
        }
    }
    Ok(())
}
#[tauri::command(async)]
pub fn cover_move(from: String, to: String) -> R<()> { move_in(&dir(), &from, &to) }

#[cfg(test)]
mod tests {
    use super::*;

    const JPG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0, 16, b'J', b'F', b'I', b'F'];
    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-covers-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn slugs_and_picture_types_are_checked() {
        for ok in ["cyberpunk-edgerunners", "dune-part-two", "進撃の巨人", "pokémon"] { assert!(slug_ok(ok), "{ok}"); }
        for bad in ["", "-a", "a-", "a--b", "a/b", "..", "a.b", "Upper", &"a".repeat(81)] { assert!(!slug_ok(bad), "{bad}"); }
        assert_eq!(kind(JPG), Some("jpg"));
        assert_eq!(kind(PNG), Some("png"));
        assert_eq!(kind(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(kind(b"<!doctype html><html>"), None);
        assert_eq!(percent_decode("pok%C3%A9mon"), "pokémon");
    }

    #[test]
    fn a_new_picture_bins_the_old_one_and_lists_by_slug() {
        let od = tmp("od");
        let d = od.join("01_Personal").join("Life OS").join("media").join("covers");
        let first = keep_in(&od, &d, "dune", false, JPG).unwrap();
        assert!(first.ends_with("covers/dune.jpg"));
        keep_in(&od, &d, "dune", false, PNG).unwrap(); // a PNG replaces the JPG
        keep_in(&od, &d, "dune", true, JPG).unwrap();
        assert!(!d.join("dune.jpg").exists() && d.join("dune.png").is_file() && d.join("dune.wide.jpg").is_file());
        let binned = fs::read_dir(od.join("_trash")).unwrap().flatten().map(|e| e.path()).find(|p| p.is_dir()).unwrap().join("01_Personal").join("Life OS").join("media").join("covers").join("dune.jpg");
        assert!(binned.is_file(), "the old picture is in the trash folder");
        let m = scan(&d);
        assert!(m["dune"].poster.ends_with("dune.png") && m["dune"].wide.ends_with("dune.wide.jpg") && m["dune"].v > 0);
        assert!(keep_in(&od, &d, "dune", false, b"<html>").is_err());
        assert!(keep_in(&od, &d, "../x", false, JPG).is_err());
        assert!(d.join("dune.png").is_file(), "a refused picture leaves the old one");
        bin(&od, &d, "dune", true).unwrap();
        assert!(scan(&d)["dune"].wide.is_empty());
    }

    #[test]
    fn a_new_name_takes_the_picture_along_and_writes_over_none() {
        let d = tmp("move");
        fs::write(d.join("pancakes-recipe.wide.jpg"), JPG).unwrap();
        move_in(&d, "pancakes-recipe", "fluffy-pancakes-recipe").unwrap();
        assert!(d.join("fluffy-pancakes-recipe.wide.jpg").is_file() && !d.join("pancakes-recipe.wide.jpg").exists());
        fs::write(d.join("toast-recipe.wide.png"), PNG).unwrap();
        move_in(&d, "toast-recipe", "fluffy-pancakes-recipe").unwrap();
        assert!(d.join("toast-recipe.wide.png").is_file() && d.join("fluffy-pancakes-recipe.wide.jpg").is_file(), "both stay");
        assert!(move_in(&d, "../x", "y").is_err());
    }

    #[test]
    fn a_title_that_is_off_or_has_a_picture_gets_none_by_itself() {
        let od = tmp("off");
        let d = od.join("media").join("covers");
        assert!(!taken(&d, "heat"));
        off_add(&d, "heat").unwrap();
        off_add(&d, "heat").unwrap();
        off_add(&d, "dune-part-two").unwrap();
        assert_eq!(off_list(&d), ["heat", "dune-part-two"]);
        assert!(scan(&d)["heat"].off && taken(&d, "heat"));
        keep_in(&od, &d, "arrival", true, JPG).unwrap();
        assert!(taken(&d, "arrival") && !scan(&d)["arrival"].off);
        // a game's wide picture comes beside the poster, and never over one that is there
        keep_in(&od, &d, "tunic", false, JPG).unwrap();
        assert_eq!(["gris", "tunic", "arrival", "heat"].map(|s| free(&d, s)), [(true, true), (false, true), (false, false), (false, false)]);
    }

    #[test]
    fn steam_pictures_come_by_app_id_and_beat_ones_found_by_name() {
        let item = |id: u64, assets: Value| json!({ "appid": id, "assets": assets });
        let j = json!({ "response": { "store_items": [
            item(1, json!({ "asset_url_format": "steam/apps/1/${FILENAME}?t=5", "library_capsule": "a/library_capsule.jpg", "library_capsule_2x": "b/library_capsule_2x.jpg", "main_capsule": "d/capsule_616x353.jpg", "header": "c/header.jpg" })),
            item(2, json!({ "asset_url_format": "steam/apps/2/${FILENAME}", "header": "c/header.jpg" })),
            json!({ "id": 3, "success": 15 })] } }).to_string();
        let found = steam_assets(&j);
        assert_eq!(found["1"], ("https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/1/b/library_capsule_2x.jpg?t=5".into(), false));
        assert!(found["2"].0.ends_with("/2/c/header.jpg") && found["2"].1 && found.len() == 2);
        assert!(steam_assets("<html>").is_empty());
        let wide = steam_wide(&j);
        assert!(wide["1"].0.ends_with("/1/d/capsule_616x353.jpg?t=5") && !wide["1"].1 && wide["2"].0.ends_with("/2/c/header.jpg") && wide["2"].1);

        let d = tmp("own");
        fs::write(d.join("act-normal.png"), PNG).unwrap(); // found by name: another game's
        fs::write(d.join("gone.none"), "").unwrap();
        fs::write(d.join("heat.jpg"), JPG).unwrap();
        fs::write(d.join("tunic.jpg"), JPG).unwrap();
        let got = save_steam(&d, &[("act-normal".into(), "1"), ("nothing".into(), "3")], &j, |_| Ok(JPG.to_vec()));
        assert_eq!(got, [d.join("act-normal.own.jpg")]);
        fs::write(d.join("tunic.own.jpg"), JPG).unwrap();
        let steam = HashSet::from(["act-normal".to_string(), "gone".to_string(), "heat".to_string()]);
        let m = scan_loose(&d, &steam);
        assert!(m["act-normal"].poster.ends_with("act-normal.own.jpg") && m["tunic"].poster.ends_with("tunic.own.jpg"));
        assert!(!m.contains_key("heat") && !m.contains_key("gone") && m.len() == 2, "{m:?}");
    }

    #[test]
    fn covers_come_from_small_copies_once_they_are_made() {
        let Some(ff) = tool("ffmpeg") else { return };
        let (d, small) = (tmp("full"), tmp("small"));
        for (name, size) in [("dune.png", "1001x1501"), ("dune.wide.jpg", "2560x1440")] {
            assert!(Command::new(&ff).args(["-v", "error", "-f", "lavfi", "-i", &format!("testsrc=size={size}"), "-frames:v", "1"]).arg(d.join(name)).creation_flags(NO_WINDOW).status().unwrap().success());
        }
        let mut m = scan(&d);
        let missing = use_small(&mut m, &small);
        assert_eq!((missing.len(), &m["dune"]), (2, &scan(&d)["dune"]), "the full pictures until the copies are there");
        shrink(missing);
        assert!(use_small(&mut m, &small).is_empty());
        let width = |p: &str| crate::photos::jpeg_size(&fs::read(p).unwrap()).unwrap().0;
        assert_eq!((width(&m["dune"].poster), width(&m["dune"].wide)), (480, 1920));
    }

    #[test]
    fn a_saved_picture_has_its_small_copy_at_once_and_half_a_file_is_not_taken() {
        let Some(ff) = tool("ffmpeg") else { return };
        let d = tmp("both");
        assert!(Command::new(&ff).args(["-v", "error", "-f", "lavfi", "-i", "testsrc=size=1000x1500", "-frames:v", "1"]).arg(d.join("x.png")).creation_flags(NO_WINDOW).status().unwrap().success());
        let good = fs::read(d.join("x.png")).unwrap();
        fs::remove_file(d.join("x.png")).unwrap();
        // the first link gives a page that starts like a JPEG
        let (bytes, small) = whole(&["bad", "good"], POSTER, |u| Ok(if u == "bad" { JPG.to_vec() } else { good.clone() })).unwrap();
        assert!(bytes == good && small.is_some());
        assert_eq!(whole(&["bad"], POSTER, |_| Ok(JPG.to_vec())).unwrap().0, JPG, "with nothing better it is taken");
        assert!(whole(&["a", "b"], POSTER, |_| Err("offline".into())).is_err());
        let f = keep_both(&d, &d, "heat", false, &bytes, small).unwrap();
        let mut m = scan(&d);
        assert!(use_small(&mut m, &small_dir()).is_empty(), "nothing is left to make");
        assert_eq!(crate::photos::jpeg_size(&fs::read(&m["heat"].poster).unwrap()).unwrap().0, 480);
        let _ = fs::remove_file(small_name(&small_dir(), &f, POSTER).unwrap());
    }

    #[test]
    fn a_wide_header_becomes_a_tall_cover() {
        let Some(ff) = tool("ffmpeg") else { return };
        let d = tmp("tall");
        let wide = d.join("wide.jpg");
        assert!(Command::new(ff).args(["-v", "error", "-f", "lavfi", "-i", "testsrc=size=460x215", "-frames:v", "1"]).arg(&wide).creation_flags(NO_WINDOW).status().unwrap().success());
        let out = save_own(&d, "gris", &fs::read(&wide).unwrap(), true).unwrap();
        assert_eq!(crate::photos::jpeg_size(&fs::read(out).unwrap()), Some((600, 900)));
    }

    /// Asks the real Steam: `cargo test live_steam -- --ignored`. A game too new for Steam's old picture address.
    #[test]
    #[ignore]
    fn live_steam_pictures_of_a_new_game() {
        let d = tmp("live-own");
        let got = save_steam(&d, &[("defilade".into(), "5246700")], &steam_items(&["5246700"]).unwrap(), |u| fetch(u, BIG));
        assert_eq!(crate::photos::jpeg_size(&fs::read(&got[0]).unwrap()), Some((600, 900)));
        let wide = fetch(&steam_wide(&steam_items(&["892970"]).unwrap())["892970"].0, BIG).unwrap();
        assert_eq!(crate::photos::jpeg_size(&wide), Some((616, 353)));
    }

    #[test]
    fn a_steam_game_is_matched_by_its_whole_name() {
        let j = r#"{"total":2,"items":[{"type":"app","name":"Hades II Soundtrack","id":1},{"type":"app","name":"Hades\u00ae II","id":1145350}]}"#;
        assert_eq!(steam_match(j, "hades ii").unwrap().as_deref(), Some("1145350"));
        assert_eq!(steam_match(j, "Hades"), Ok(None));
        for busy in ["<html>", "null", "{}"] { assert!(steam_match(busy, "Hades").is_err(), "{busy} does not say there is no such game"); }
    }

    /// Asks the real Steam: `cargo test live_steam -- --ignored`.
    #[test]
    #[ignore]
    fn live_steam_finds_a_game_by_name() {
        let id = cover_steam("Valheim".into()).unwrap().unwrap();
        assert_eq!(id, "892970");
        let pic = fetch(&format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}/library_600x900_2x.jpg"), BIG).unwrap();
        assert_eq!(kind(&pic), Some("jpg"));
    }
}
