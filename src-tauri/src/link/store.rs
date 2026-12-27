//! What the laptop keeps about the phone link, in `%LOCALAPPDATA%\LifeOSDesktop\link`: never in OneDrive.
//!   link.json           on or off, the port, the Tailscale name
//!   pairing.json        a hash of the code on screen, for 2 minutes
//!   phones\<id>.json    a paired phone: its name and a hash of its token, never the token
//!   phones\<id>.seen    touched when that phone talks to the laptop
//!   phones\<id>.once    the changes it already sent, so one sent twice is done once
//!   removed.txt         hashes of removed tokens, so that phone is told to forget what it keeps
//! The window writes link.json and pairing.json and takes phones away; the server does the rest.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf, sync::Mutex, time::{Duration, SystemTime, UNIX_EPOCH}};

pub const PORT: u16 = 47615;
pub const PAIR_SECS: u64 = 120;
const TRIES: u32 = 5;
const PHONES: usize = 10;
const KEPT_ONCE: usize = 300;
/// A longer answer is not kept: sent again, the change is only said to be done.
const ANSWER_MAX: usize = 4096;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Config { pub on: bool, pub port: u16, pub host: String }
impl Default for Config { fn default() -> Self { Self { on: false, port: PORT, host: String::new() } } }

#[derive(Serialize, Deserialize)]
struct Pairing { salt: String, hash: String, until: u64, wrong: u32 }

impl Pairing {
    /// Inside its 2 minutes, also when the clock was set back.
    fn live(&self) -> bool { let now = unix(); self.until > now && self.until - now <= PAIR_SECS }
}

#[derive(Serialize, Deserialize)]
struct Kept { name: String, hash: String, added: u64 }

#[derive(Serialize, Debug, PartialEq)]
pub struct Phone { pub id: String, pub name: String, pub added: u64, pub seen: u64 }

#[derive(Debug, PartialEq)]
pub enum Who { Phone(String), Removed, Unknown }

pub struct Store { pub dir: PathBuf, pairing: Mutex<()>, once: Mutex<()> }

pub fn unix() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

pub fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|e| e.to_string())?;
    Ok(b)
}
pub fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
fn hash(salt: &str, secret: &str) -> String { hex(&Sha256::new().chain_update(salt.as_bytes()).chain_update(secret.as_bytes()).finalize()) }
fn id_ok(id: &str) -> bool { id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit()) }

/// A name to show in Settings: no control characters, not too long.
fn clean(name: &str) -> String {
    let n: String = name.chars().filter(|c| !c.is_control()).take(40).collect();
    if n.trim().is_empty() { "Phone".into() } else { n.trim().into() }
}

fn save<T: Serialize>(p: &std::path::Path, v: &T) -> Result<(), String> {
    crate::notes::write_atomic(p, &serde_json::to_string(v).map_err(|e| e.to_string())?)
}
fn load<T: serde::de::DeserializeOwned>(p: &std::path::Path) -> Option<T> { serde_json::from_slice(&fs::read(p).ok()?).ok() }

impl Store {
    pub fn new(dir: PathBuf) -> Self { Self { dir, pairing: Mutex::new(()), once: Mutex::new(()) } }
    pub fn here() -> Self { Self::new(PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\link")) }

    pub fn config(&self) -> Config { self.config_now().unwrap_or_default() }
    /// None when the file is there and cannot be read this moment: that is no "off".
    pub fn config_now(&self) -> Option<Config> {
        let p = self.dir.join("link.json");
        load(&p).or_else(|| (!p.exists()).then(Config::default))
    }
    pub fn set_config(&self, c: &Config) -> Result<(), String> { save(&self.dir.join("link.json"), c) }

    /// A new 6 digit code, good for 2 minutes and one phone. Only its hash is written.
    pub fn pair_start(&self) -> Result<String, String> {
        let n = loop {
            let x = u32::from_le_bytes(random::<4>()?);
            if x < 4_294_000_000 { break x % 1_000_000; } // no digit comes up more often than another
        };
        let code = format!("{n:06}");
        let salt = hex(&random::<16>()?);
        save(&self.dir.join("pairing.json"), &Pairing { hash: hash(&salt, &code), salt, until: unix() + PAIR_SECS, wrong: 0 })?;
        Ok(code)
    }
    pub fn pair_stop(&self) { let _ = fs::remove_file(self.dir.join("pairing.json")); }
    /// Seconds the code on screen still works; 0 when there is none.
    pub fn pair_left(&self) -> u64 { load::<Pairing>(&self.dir.join("pairing.json")).filter(Pairing::live).map_or(0, |p| p.until.saturating_sub(unix())) }

    /// The right code once, inside 2 minutes, gives the phone its token. Five wrong codes end it.
    pub fn pair(&self, code: &str, name: &str) -> Result<String, String> {
        let _one = self.pairing.lock().unwrap_or_else(|e| e.into_inner());
        let file = self.dir.join("pairing.json");
        let Some(mut p) = load::<Pairing>(&file).filter(|p| p.live() && p.wrong < TRIES) else {
            self.pair_stop();
            return Err("No code is waiting. Ask the laptop for a new one.".into());
        };
        if hash(&p.salt, code.trim()) != p.hash {
            p.wrong += 1;
            // The window may have asked for a new code meanwhile, or stopped: that stays as it is.
            if load::<Pairing>(&file).is_none_or(|now| now.salt != p.salt) { return Err("Wrong code. Ask the laptop for a new one.".into()); }
            if p.wrong >= TRIES {
                self.pair_stop();
                return Err("Wrong code too many times. Ask the laptop for a new one.".into());
            }
            // Counted before the answer goes out, and no code left if it cannot be counted.
            if save(&file, &p).is_err() { self.pair_stop(); }
            return Err(format!("Wrong code. {} left.", TRIES - p.wrong));
        }
        if fs::remove_file(&file).is_err() { return Err("The code could not be used. Ask for a new one.".into()); }
        if self.phones().len() >= PHONES { return Err("Too many phones. Remove one on the laptop.".into()); }
        let token = URL_SAFE_NO_PAD.encode(random::<32>()?);
        let id = hex(&random::<8>()?);
        save(&self.dir.join("phones").join(format!("{id}.json")), &Kept { name: clean(name), hash: hash("", &token), added: unix() })?;
        self.seen(&id);
        Ok(token)
    }

    fn kept(&self) -> Vec<(String, Kept)> {
        fs::read_dir(self.dir.join("phones")).into_iter().flatten().flatten().filter_map(|e| {
            let p = e.path();
            let id = p.file_stem()?.to_str()?.to_string();
            (p.extension()? == "json" && id_ok(&id)).then(|| load(&p).map(|k| (id, k)))?
        }).collect()
    }

    pub fn phones(&self) -> Vec<Phone> {
        let out = fs::read_to_string(self.dir.join("removed.txt")).unwrap_or_default();
        let mut v: Vec<Phone> = self.kept().into_iter().filter(|(_, k)| !out.lines().any(|l| l == k.hash)).map(|(id, k)| {
            let seen = fs::metadata(self.dir.join("phones").join(format!("{id}.seen"))).and_then(|m| m.modified()).ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
            Phone { id, name: k.name, added: k.added, seen }
        }).collect();
        v.sort_by(|a, b| a.added.cmp(&b.added).then_with(|| a.id.cmp(&b.id)));
        v
    }

    pub fn who(&self, token: &str) -> Who {
        if token.len() != 43 { return Who::Unknown; }
        let h = hash("", token);
        // First of all: a removed phone is out even if its own file could not be taken away.
        if fs::read_to_string(self.dir.join("removed.txt")).unwrap_or_default().lines().any(|l| l == h) { return Who::Removed; }
        self.kept().into_iter().find(|(_, k)| k.hash == h).map_or(Who::Unknown, |(id, _)| Who::Phone(id))
    }

    /// Notes that the phone is there, at most once a minute.
    pub fn seen(&self, id: &str) {
        let p = self.dir.join("phones").join(format!("{id}.seen"));
        let fresh = fs::metadata(&p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|e| e < Duration::from_secs(60));
        if !fresh { let _ = fs::write(p, b""); }
    }

    /// The phone's token stops working at once. Its hash is kept, so the phone is told to forget.
    pub fn remove(&self, id: &str) -> Result<(), String> {
        if !id_ok(id) { return Err("No such phone".into()); }
        let file = self.dir.join("phones").join(format!("{id}.json"));
        let removed = self.dir.join("removed.txt");
        // Either of the two shuts it out, so one that fails does not stop the other.
        let noted = load::<Kept>(&file).ok_or("No such phone".to_string())
            .and_then(|k| crate::notes::write_atomic(&removed, &format!("{}{}\n", crate::notes::read(&removed)?, k.hash)));
        if let (Err(e), Err(_)) = (noted, fs::remove_file(&file)) { return Err(e); }
        for ext in ["seen", "once"] { let _ = fs::remove_file(file.with_extension(ext)); }
        Ok(())
    }

    /// Runs a change the phone numbered `key` once: sent again, it gets the first answer and nothing happens.
    pub fn once(&self, id: &str, key: &str, run: impl FnOnce() -> Value) -> Value {
        let _one = self.once.lock().unwrap_or_else(|e| e.into_inner());
        let file = self.dir.join("phones").join(format!("{id}.once"));
        // A list that is held this moment is no empty one: the change may be done already.
        let Ok(was) = crate::notes::read(&file) else { return serde_json::json!({ "err": "The laptop could not see if this change is done already. Look at it there first." }) };
        let mut done: Vec<(String, Value)> = serde_json::from_str(&was).unwrap_or_default();
        if let Some((_, v)) = done.iter().find(|(k, _)| k == key) { return v.clone(); }
        let v = run();
        // A refusal wrote nothing, so the next try runs again.
        if v.get("err").is_some() { return v; }
        let short = serde_json::to_string(&v).is_ok_and(|t| t.len() <= ANSWER_MAX);
        done.push((key.into(), if short { v.clone() } else { serde_json::json!({ "ok": null }) }));
        let over = done.len().saturating_sub(KEPT_ONCE);
        done.drain(..over);
        let _ = save(&file, &done);
        v
    }
}

#[cfg(test)]
pub fn scratch(name: &str) -> Store {
    let d = std::env::temp_dir().join(format!("life-os-link-{name}-{}-{}", std::process::id(), hex(&random::<4>().unwrap())));
    fs::create_dir_all(&d).unwrap();
    Store::new(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_works_once_and_only_hashes_are_kept() {
        let s = scratch("pair");
        assert!(s.pair("000000", "x").is_err(), "no code asked for");
        let code = s.pair_start().unwrap();
        assert!(code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit()) && s.pair_left() > 110);
        assert!(!fs::read_to_string(s.dir.join("pairing.json")).unwrap().contains(&code));
        let token = s.pair(&code, "  Demo's\niPhone ").unwrap();
        assert_eq!(token.len(), 43);
        assert!(s.pair(&code, "again").is_err(), "one use");
        let Who::Phone(id) = s.who(&token) else { panic!("not paired") };
        let file = fs::read_to_string(s.dir.join("phones").join(format!("{id}.json"))).unwrap();
        assert!(!file.contains(&token) && file.contains("Demo'siPhone"));
        assert_eq!(s.who("nonsense"), Who::Unknown);
        assert_eq!(s.who(&"a".repeat(43)), Who::Unknown);
    }

    #[test]
    fn five_wrong_codes_stop_pairing() {
        let s = scratch("wrong");
        let code = s.pair_start().unwrap();
        let wrong = if code == "000000" { "000001" } else { "000000" };
        for left in (1..TRIES).rev() { assert!(s.pair(wrong, "x").unwrap_err().contains(&format!("{left} left"))); }
        assert!(s.pair(wrong, "x").unwrap_err().contains("too many"));
        assert!(s.pair(&code, "x").is_err(), "the right code is too late");
        assert!(s.phones().is_empty());
    }

    #[test]
    fn an_old_code_is_refused() {
        let s = scratch("old");
        let code = s.pair_start().unwrap();
        let file = s.dir.join("pairing.json");
        let mut p: Pairing = load(&file).unwrap();
        p.until = unix() - 1;
        save(&file, &p).unwrap();
        assert!(s.pair(&code, "x").is_err());
        // The clock went back an hour: the code does not live an hour longer.
        p.until = unix() + 3600;
        save(&file, &p).unwrap();
        assert!(s.pair_left() == 0 && s.pair(&code, "x").is_err());
    }

    #[test]
    fn a_removed_phone_stays_out_when_its_file_is_stuck() {
        let s = scratch("stuck");
        let token = s.pair(&s.pair_start().unwrap(), "phone").unwrap();
        let file = s.dir.join("phones").join(format!("{}.json", s.phones()[0].id));
        let kept = fs::read(&file).unwrap();
        s.remove(&s.phones()[0].id).unwrap();
        fs::write(&file, kept).unwrap();
        assert!(s.who(&token) == Who::Removed && s.phones().is_empty());
        // The other way round: the list of removed ones cannot be written.
        let s = scratch("stuck-list");
        let token = s.pair(&s.pair_start().unwrap(), "phone").unwrap();
        fs::create_dir_all(s.dir.join("removed.txt")).unwrap();
        s.remove(&s.phones()[0].id).unwrap();
        assert_eq!(s.who(&token), Who::Unknown);
    }

    #[test]
    fn a_long_answer_is_not_kept() {
        let s = scratch("long");
        fs::create_dir_all(s.dir.join("phones")).unwrap();
        let long = serde_json::json!({ "ok": "x".repeat(9000) });
        assert_eq!(s.once("0123456789abcdef", "k", || long.clone()), long);
        assert_eq!(s.once("0123456789abcdef", "k", || unreachable!()), serde_json::json!({ "ok": null }));
        assert!(fs::metadata(s.dir.join("phones/0123456789abcdef.once")).unwrap().len() < 100);
    }

    #[test]
    fn a_removed_phone_is_out_at_once_and_is_told() {
        let s = scratch("remove");
        let token = s.pair(&s.pair_start().unwrap(), "phone").unwrap();
        let id = s.phones()[0].id.clone();
        assert!(s.phones()[0].seen > 0);
        assert!(s.remove("../../x").is_err() && s.remove("0123456789abcdef").is_err());
        s.remove(&id).unwrap();
        assert!(s.phones().is_empty());
        assert_eq!(s.who(&token), Who::Removed);
    }

    #[test]
    fn a_change_sent_twice_is_done_once() {
        let s = scratch("once");
        fs::create_dir_all(s.dir.join("phones")).unwrap();
        let mut ran = 0;
        for _ in 0..3 { assert_eq!(s.once("0123456789abcdef", "k1", || { ran += 1; Value::from(ran) }), Value::from(1)); }
        assert_eq!(s.once("0123456789abcdef", "k2", || Value::from(9)), Value::from(9));
        assert_eq!(ran, 1);
        for _ in 0..2 { s.once("0123456789abcdef", "k3", || { ran += 1; serde_json::json!({ "err": "busy" }) }); }
        assert_eq!(ran, 3, "a failed change may be tried again");
    }

    #[test]
    fn a_list_that_is_held_is_no_empty_one() {
        let s = scratch("once-held");
        fs::create_dir_all(s.dir.join("phones")).unwrap();
        s.once("0123456789abcdef", "k1", || Value::from(1));
        let held = std::os::windows::fs::OpenOptionsExt::share_mode(fs::OpenOptions::new().read(true), 0).open(s.dir.join("phones/0123456789abcdef.once")).unwrap();
        assert!(s.once("0123456789abcdef", "k1", || panic!("done a second time")).get("err").is_some());
        drop(held);
        assert_eq!(s.once("0123456789abcdef", "k1", || unreachable!()), Value::from(1));
        // One that is broken is begun again, as before.
        fs::write(s.dir.join("phones/0123456789abcdef.once"), "{").unwrap();
        assert_eq!(s.once("0123456789abcdef", "k2", || Value::from(2)), Value::from(2));
    }
}
