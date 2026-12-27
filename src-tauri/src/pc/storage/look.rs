//! The look at a disk: it reads the list of each folder and nothing else. A few threads with the lowest priority Windows has share
//! the folders. No link is followed, a file with several names counts once, and what it may not read is counted, not named.
//! What it finds is a tree of folders. Each keeps its ten largest files, and at the end only the largest folders stay.

use super::places::{Disk, Folder, Found};
use super::rules::{low, of_windows, At, Block, Map, BLOCKS};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

/// A folder shows its ten largest files, so more than ten are never needed.
pub const TEN: usize = 10;
/// So many folders are kept of a look. The smaller ones become a part of the folder they are in.
const KEEP: usize = 40_000;
const THREADS: usize = 3;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct File {
    #[serde(rename = "n")]
    pub name: String,
    /// Bytes on this disk. For one that is only in the cloud: how large it is there.
    #[serde(rename = "s")]
    pub size: u64,
}

fn is_zero<T: Default + PartialEq>(v: &T) -> bool { *v == T::default() }

/// A folder. What is in it comes after it in the list, so sums go through the list once, from the end.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Node {
    #[serde(rename = "u")]
    pub up: u32,
    #[serde(rename = "n")]
    pub name: String,
    /// Its place, when that is not simply in the one above it.
    #[serde(rename = "p", default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(rename = "b")]
    pub block: Block,
    #[serde(rename = "a", default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    /// A name for a sum, with no folder of its own behind it: a block, or the caches of one maker.
    #[serde(rename = "g", default, skip_serializing_if = "is_zero")]
    pub made: bool,
    #[serde(rename = "c", default, skip_serializing_if = "is_zero")]
    pub closed: bool,
    /// There is a `.git` in it.
    #[serde(rename = "h", default, skip_serializing_if = "is_zero")]
    pub git: bool,
    /// Or in one that was too small to keep.
    #[serde(rename = "i", default, skip_serializing_if = "is_zero")]
    pub git_in: bool,
    /// OneDrive has it on the other computers too.
    #[serde(rename = "o", default, skip_serializing_if = "is_zero")]
    pub cloud: bool,
    #[serde(rename = "f", default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<File>,
    /// The other files, and the folders that were too small to keep: bytes, and how many files.
    #[serde(rename = "r", default, skip_serializing_if = "is_zero")]
    pub rest: (u64, u32),
}

impl Node {
    fn new(up: u32, name: &str, block: Block) -> Node {
        Node { up, name: name.into(), path: None, block, app: None, made: false, closed: false, git: false, git_in: false, cloud: false, files: vec![], rest: (0, 0) }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tree {
    /// The disk, such as "C:".
    pub disk: String,
    /// When the look ended, in ms since 1970. 0: it was stopped halfway, or still goes on.
    pub at: u64,
    /// Folders it may not read, and the bytes on the disk that it did not see.
    pub shut: u64,
    pub unseen: u64,
    /// 0 is the disk, 1 to 12 are the blocks in the order of `BLOCKS`.
    pub nodes: Vec<Node>,
}

/// Bytes and files of each folder with all that is in it.
pub type Sums = Vec<(u64, u32)>;

impl Tree {
    pub fn new(disk: &str) -> Tree {
        let mut nodes = vec![Node { made: true, path: Some(disk.into()), ..Node::new(0, disk, Block::Rest) }];
        nodes.extend(BLOCKS.iter().map(|b| Node { made: true, path: Some(disk.into()), ..Node::new(0, "", *b) }));
        Tree { disk: disk.into(), at: 0, shut: 0, unseen: 0, nodes }
    }

    pub fn block(b: Block) -> u32 { BLOCKS.iter().position(|x| *x == b).unwrap_or(BLOCKS.len() - 1) as u32 + 1 }

    pub fn sums(&self) -> Sums {
        let mut s: Sums = self.nodes.iter().map(|n| n.files.iter().fold(n.rest, |a, f| (a.0 + f.size, a.1 + 1))).collect();
        for i in (1..s.len()).rev() {
            let (up, v) = (self.nodes[i].up as usize, s[i]);
            s[up] = (s[up].0 + v.0, s[up].1 + v.1);
        }
        s
    }

    /// Where a folder is, or nothing for a sum with a name only.
    pub fn path(&self, i: u32) -> Option<String> {
        let mut names = vec![];
        let mut n = &self.nodes[i as usize];
        if n.made { return None; }
        loop {
            if let Some(p) = &n.path { return Some(names.iter().rev().fold(p.clone(), |a, b: &&str| format!("{a}\\{b}"))); }
            names.push(n.name.as_str());
            n = &self.nodes[n.up as usize];
        }
    }

    /// What the page calls a folder: the names of the ones it is in, down to it. The same in each look.
    pub fn chain(&self, i: u32) -> String {
        let (mut keys, mut i) = (vec![], i);
        while i != 0 { keys.push(self.key(i)); i = self.nodes[i as usize].up; }
        keys.reverse();
        keys.join("-")
    }
    fn key(&self, i: u32) -> String { let n = &self.nodes[i as usize]; if i as usize <= BLOCKS.len() { format!("b{i}") } else { short(n.path.as_ref().unwrap_or(&n.name)) } }
    /// The folder of a chain, or the last one around it that is still there.
    pub fn find(&self, chain: &str) -> u32 {
        let mut at = 0u32;
        for k in chain.split('-').filter(|k| !k.is_empty()) {
            let Some(i) = (at + 1..self.nodes.len() as u32).find(|&i| self.nodes[i as usize].up == at && self.key(i) == k) else { break };
            at = i;
        }
        at
    }

    /// The folders in one, itself too, by their place in the list.
    pub fn inside(&self, i: u32) -> Vec<bool> {
        let mut v = vec![false; self.nodes.len()];
        v[i as usize] = true;
        for n in i as usize + 1..v.len() { v[n] = v[self.nodes[n].up as usize]; }
        v
    }

    /// Is there a history in each folder, however deep?
    pub fn gits(&self) -> Vec<bool> {
        let mut v: Vec<bool> = self.nodes.iter().map(|n| n.git || n.git_in).collect();
        for i in (1..v.len()).rev() { if v[i] { v[self.nodes[i].up as usize] = true; } }
        v
    }

    /// Takes a file or a folder out, as it went to the bin of Windows, and puts its size there. False when it was not in the picture.
    pub fn binned(&mut self, path: &str) -> bool {
        let p = low(path);
        let sums = self.sums();
        let there = (1..self.nodes.len() as u32).find(|&i| self.path(i).is_some_and(|x| low(&x) == p));
        let gone = if let Some(i) = there {
            let v = self.inside(i);
            for (n, _) in self.nodes.iter_mut().zip(&v).filter(|(_, inside)| **inside) { (n.files, n.rest) = (vec![], (0, 0)); }
            // It stays in the list with nothing in it, and no name finds it: the places in the list are not moved.
            (self.nodes[i as usize].path, self.nodes[i as usize].name) = (Some(String::new()), String::new());
            sums[i as usize]
        } else {
            let Some((dir, name)) = p.rsplit_once('\\') else { return false };
            let Some(n) = (1..self.nodes.len() as u32).find(|&i| self.path(i).is_some_and(|x| low(&x) == dir)) else { return false };
            let files = &mut self.nodes[n as usize].files;
            let Some(at) = files.iter().position(|f| f.name.to_lowercase() == name) else { return false };
            (files.remove(at).size, 1)
        };
        let bin = format!("{}\\$Recycle.Bin", self.disk);
        let i = self.nodes.iter().position(|n| n.path.as_deref().is_some_and(|x| x.eq_ignore_ascii_case(&bin))).unwrap_or_else(|| {
            self.nodes.push(Node { path: Some(bin), closed: true, ..Node::new(Self::block(Block::Rest), BIN, Block::Rest) });
            self.nodes.len() - 1
        });
        let r = &mut self.nodes[i].rest;
        *r = (r.0 + gone.0, r.1 + gone.1);
        true
    }

    /// The largest folders stay, with all that they are in. What goes is added to the folder around it. One's own folders keep more.
    pub fn prune(&mut self, keep: usize) {
        if self.nodes.len() <= keep { return; }
        let sums = self.sums();
        let weight = |i: usize| if self.nodes[i].made || self.nodes[i].path.is_some() { u64::MAX } else { sums[i].0.saturating_mul(if own(self.nodes[i].block) && self.nodes[i].block != Block::Rest { 16 } else { 1 }) };
        let mut order: Vec<usize> = (0..self.nodes.len()).collect();
        order.sort_by_key(|&i| (std::cmp::Reverse(weight(i)), i));
        let mut stays = vec![false; self.nodes.len()];
        for &i in order.iter().take(keep) { stays[i] = true; }
        // A folder around one that stays does too: only where a block begins in another one can it be the smaller of the two.
        for i in (1..stays.len()).rev() { if stays[i] { stays[self.nodes[i].up as usize] = true; } }
        let mut to = vec![0u32; stays.len()];
        let mut out: Vec<Node> = Vec::with_capacity(keep);
        for (i, mut n) in std::mem::take(&mut self.nodes).into_iter().enumerate() {
            if stays[i] {
                n.up = to[n.up as usize];
                to[i] = out.len() as u32;
                out.push(n);
            } else {
                // Its parent is there already, or went into one that is.
                to[i] = to[n.up as usize];
                let (bytes, files) = n.files.iter().fold(n.rest, |a, f| (a.0 + f.size, a.1 + 1));
                let up = &mut out[to[i] as usize];
                up.rest = (up.rest.0 + bytes, up.rest.1 + files);
                up.git_in |= n.git || n.git_in;
            }
        }
        self.nodes = out;
    }
}

/// A short name for a path, always the same.
fn short(path: &str) -> String {
    let h = low(path).bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
    format!("{:09x}", h & 0xf_ffff_ffff)
}

pub const BIN: &str = "Recycle Bin";
/// A smaller file in a folder of Windows or of a program has no name in the picture.
const SMALL: u64 = 256 << 10;
fn own(b: Block) -> bool { !matches!(b, Block::Apps | Block::Games | Block::Windows | Block::Caches | Block::Life) }

fn ten(list: &mut Vec<File>, most: usize, f: File) -> Option<File> {
    list.push(f);
    if list.len() <= most { return None; }
    let small = list.iter().enumerate().min_by_key(|(_, f)| f.size).map(|(i, _)| i)?;
    Some(list.swap_remove(small))
}

struct Job { node: u32, path: String, low: String, at: At }

/// A look on its way. Any thread may read how far it is, and stop it.
pub struct Look {
    pub disk: Disk,
    map: Map,
    pub stop: AtomicBool,
    tree: Mutex<Tree>,
    jobs: Mutex<(VecDeque<Job>, usize)>,
    bell: Condvar,
    /// The files that can have more than one name, by their number on the disk.
    ids: [Mutex<HashSet<u64>>; 16],
    links: bool,
    groups: Mutex<HashMap<String, u32>>,
    pub bytes: AtomicU64,
    pub files: AtomicU64,
    shut: AtomicU64,
}

fn held<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

impl Look {
    pub fn new(disk: Disk, map: Map, links: bool) -> Arc<Look> {
        Arc::new(Look {
            tree: Mutex::new(Tree::new(&disk.id)), jobs: Mutex::new((VecDeque::from([Job { node: Tree::block(Block::Rest), path: disk.id.clone(), low: low(&disk.id), at: map.top() }]), 0)),
            disk, map, links, stop: AtomicBool::new(false), bell: Condvar::new(), ids: Default::default(), groups: Default::default(), bytes: AtomicU64::new(0), files: AtomicU64::new(0), shut: AtomicU64::new(0),
        })
    }

    /// Looks at what it has so far.
    pub fn see<T>(&self, f: impl FnOnce(&Tree) -> T) -> T { f(&held(&self.tree)) }

    /// Reads the whole disk, and gives the tree with its largest folders when it is done or was stopped. `gentle`: with the lowest
    /// priority.
    pub fn run(self: &Arc<Self>, gentle: bool) -> Tree {
        std::thread::scope(|s| for _ in 0..THREADS { s.spawn(|| {
            use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN};
            // The processor, the disk and the memory all wait for others then.
            if gentle { unsafe { SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) }; }
            self.work();
        }); });
        // The page sees this one until the new picture is kept, so it stays. With only its largest folders a copy is small.
        let mut t = held(&self.tree);
        t.shut = self.shut.load(Relaxed);
        t.prune(KEEP);
        t.clone()
    }

    fn work(&self) {
        let (mut buf, mut turn) = (Vec::new(), 0u32);
        loop {
            let job = {
                let mut q = held(&self.jobs);
                loop {
                    if self.stop.load(Relaxed) || q.0.is_empty() && q.1 == 0 { self.bell.notify_all(); return; }
                    turn += 1;
                    // Mostly the newest, so few wait. Now and then the oldest, so each block grows from the start.
                    if let Some(j) = if turn.is_multiple_of(8) { q.0.pop_front() } else { q.0.pop_back() } { q.1 += 1; break j; }
                    q = self.bell.wait(q).unwrap_or_else(|e| e.into_inner());
                }
            };
            let more = self.folder(job, &mut buf);
            let mut q = held(&self.jobs);
            q.0.extend(more);
            q.1 -= 1;
            self.bell.notify_all();
        }
    }

    /// One folder: its files into the tree, and the folders in it as the next jobs.
    fn folder(&self, job: Job, buf: &mut Vec<u64>) -> Vec<Job> {
        let mut found: Vec<Found> = Vec::new();
        let read = Folder::open(&self.disk.on(&job.path), true).and_then(|f| f.list(buf, |x| found.push(x)));
        if read.is_err() { self.shut.fetch_add(1, Relaxed); }
        let top = job.path == self.disk.id;
        let (mut files, mut rest, mut windows) = (vec![], (0u64, 0u32), vec![]);
        let (mut bytes, mut folders, mut git) = (0u64, vec![], false);
        for f in found {
            if f.name.eq_ignore_ascii_case(".git") { git = true; }
            // What is only in the cloud takes no room here, and the list of such a folder would come from there.
            if f.link() || f.away() { continue; }
            if f.folder() { folders.push(f.name); continue; }
            // Another name of a file that was counted: it takes no room of its own.
            if self.links && f.id != 0 && !held(&self.ids[(f.id % 16) as usize]).insert(f.id) { continue; }
            let size = f.size();
            bytes += size;
            if top && of_windows(&f.name) { windows.push(File { name: f.name, size }); }
            else if job.at.closed || size < SMALL && !own(job.at.block) { rest = (rest.0 + size, rest.1 + 1); }
            else if let Some(small) = ten(&mut files, TEN, File { name: f.name, size }) { rest = (rest.0 + small.size, rest.1 + 1); }
        }
        self.bytes.fetch_add(bytes, Relaxed);
        self.files.fetch_add(files.len() as u64 + rest.1 as u64, Relaxed);

        let mut next = Vec::with_capacity(folders.len());
        let mut t = held(&self.tree);
        for name in folders {
            let path = format!("{}\\{name}", job.path);
            let small = format!("{}\\{}", job.low, name.to_lowercase());
            let into = self.map.goes(job.at, &small, &name);
            if job.at.closed { next.push(Job { node: job.node, path, low: small, at: into.at }); continue; }
            let mut n = Node { closed: into.at.closed, cloud: into.at.cloud, ..Node::new(job.node, &name, into.at.block) };
            if let Some(s) = into.spot {
                // It leaves the folder it is in and stands in its block.
                n.up = match &into.group { Some(g) => self.group(&mut t, g, s.block), None => Tree::block(s.block) };
                n.name = s.name.unwrap_or_else(|| if into.group.is_some() { two(&path) } else { name.clone() });
                n.app = s.app;
                n.path = Some(path.clone());
            } else if into.at.closed {
                (n.path, n.name) = (Some(path.clone()), if name.starts_with('$') { BIN } else { "Private" }.into());
            } else if job.node == Tree::block(Block::Rest) { n.path = Some(path.clone()); }
            next.push(Job { node: t.nodes.len() as u32, path, low: small, at: into.at });
            t.nodes.push(n);
        }
        if !windows.is_empty() { t.nodes[Tree::block(Block::Windows) as usize].files.extend(windows); }
        let n = &mut t.nodes[job.node as usize];
        n.git |= git;
        if job.at.closed { n.rest = (n.rest.0 + rest.0, n.rest.1 + rest.1); }
        else { (n.files, n.rest) = (files, rest); }
        next
    }

    fn group(&self, t: &mut Tree, name: &str, block: Block) -> u32 {
        *held(&self.groups).entry(name.into()).or_insert_with(|| {
            // The path has small letters here: a name begins with a large one.
            let shown = name.chars().next().map(|c| c.to_uppercase().collect::<String>() + &name[c.len_utf8()..]).unwrap_or_default();
            t.nodes.push(Node { made: true, ..Node::new(Tree::block(block), &shown, block) });
            t.nodes.len() as u32 - 1
        })
    }
}

/// The last two folders of a path: "Default, Cache".
fn two(path: &str) -> String { let mut p = path.rsplit('\\'); let (b, a) = (p.next().unwrap_or_default(), p.next().unwrap_or_default()); format!("{a}, {b}") }

#[cfg(test)]
pub mod tests {
    use super::super::places::made_up;
    use super::super::rules::Installed;
    use super::*;
    use std::path::PathBuf;

    /// A disk of its own in the temp folder: "T:".
    pub fn disk(name: &str) -> (PathBuf, Disk) {
        let d = PathBuf::from(super::super::places::long(&std::env::temp_dir().to_string_lossy())).join(format!("lifeos-storage-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let t = Disk::test(&d.to_string_lossy());
        (d, t)
    }
    pub fn put(d: &std::path::Path, file: &str, kb: usize) {
        let p = d.join(file);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, vec![b'x'; kb << 10]).unwrap();
    }
    pub fn map() -> Map { Map::new(&made_up("T:"), &[Installed { id: "m:tiles".into(), name: "Tiles".into(), dir: r"T:\Play\Tiles".into(), game: true }]) }
    pub fn at<'a>(t: &'a Tree, names: &[&str]) -> Option<(u32, &'a Node)> {
        let mut i = names.first().and_then(|b| BLOCKS.iter().position(|x| format!("{x:?}") == *b))? as u32 + 1;
        for n in &names[1..] { i = (1..t.nodes.len() as u32).find(|&c| t.nodes[c as usize].up == i && t.nodes[c as usize].name == *n)?; }
        Some((i, &t.nodes[i as usize]))
    }

    #[test]
    fn a_disk_becomes_blocks() {
        let (d, t) = disk("blocks");
        for (f, kb) in [
            (r"Users\test\Downloads\film.mkv", 800), (r"Users\test\Downloads\Old\a.zip", 200), (r"Play\Tiles\data.pak", 400), (r"Play\readme.txt", 4), (r"Windows\System32\x.dll", 100), ("pagefile.sys", 300), (r"Users\test\AppData\Local\Maker\App\Cache\1.bin", 60),
            (r"Users\test\AppData\Local\Maker\App\state.json", 8), (r"Users\test\OneDrive\02_Files\Pictures\Photos\_private\secret name.jpg", 40), (r"Users\test\OneDrive\02_Files\Pictures\Photos\2024\a.jpg", 20), (r"Code\app\.git\config", 4), (r"Code\app\main.rs", 8), (r"$Recycle.Bin\S-1-5\$RX1.mp4", 32),
        ] { put(&d, f, kb); }
        for i in 0..14 { put(&d, &format!(r"Users\test\Documents\{i}.txt"), 4 + i * 4); }
        let look = Look::new(t, map(), false);
        let tree = look.run(false);
        let s = tree.sums();
        let kb = |names: &[&str]| s[at(&tree, names).unwrap_or_else(|| panic!("{names:?}")).0 as usize].0 >> 10;
        assert_eq!((kb(&["Downloads"]), kb(&["Downloads", "Downloads", "Old"]), kb(&["Games", "Tiles"]), kb(&["Windows"]), kb(&["Rest", "Play"]), kb(&["Rest"])), (1000, 200, 400, 400, 4, 48));
        assert_eq!((kb(&["Caches", "Maker", "App, Cache"]), kb(&["Apps", "App data", "Maker"]), kb(&["Photos"])), (60, 8, 60));
        assert_eq!(at(&tree, &["Games", "Tiles"]).unwrap().1.app.as_deref(), Some("m:tiles"));
        assert_eq!(s[0].0, look.bytes.load(Relaxed));
        assert_eq!(look.see(|t| t.sums()[0]), s[0]); // the page still sees it while it is kept
        // The ten largest have a name, the others are a sum.
        let docs = at(&tree, &["Documents", "Documents"]).unwrap().1;
        assert_eq!((docs.files.len(), docs.rest), (10, ((4 + 8 + 12 + 16) << 10, 4)));
        // Private things have a size and no name.
        assert!(!serde_json::to_string(&tree).unwrap().contains("secret name"));
        let private = at(&tree, &["Photos", "Photos", "Private"]).unwrap();
        assert!(private.1.closed && s[private.0 as usize] == (40 << 10, 1));
        assert!(at(&tree, &["Rest", "Code", "app"]).unwrap().1.git);
        assert_eq!(tree.path(at(&tree, &["Downloads", "Downloads", "Old"]).unwrap().0).as_deref(), Some(r"T:\Users\test\Downloads\Old"));
        // The names the page uses find the same folder again.
        for i in 0..tree.nodes.len() as u32 { assert_eq!(tree.find(&tree.chain(i)), i, "{}", tree.nodes[i as usize].name); }
        // What is gone since leads to the folder around it.
        let mut tree = tree;
        assert_eq!(tree.find(&format!("{}-0000", tree.chain(8))), 8);
        // A file and a folder go to the bin of Windows, which is in the picture too: the disk is as full as before.
        let all = tree.sums()[0];
        assert!(tree.binned(r"t:\Users\test\downloads\FILM.mkv") && tree.binned(r"T:\Users\test\Downloads\Old") && !tree.binned(r"T:\Users\test\Downloads\Old") && !tree.binned(r"T:\none.txt"));
        let s = tree.sums();
        let bin = at(&tree, &["Rest", BIN]).unwrap();
        assert_eq!((s[0], s[8].0, s[bin.0 as usize], bin.1.closed), (all, 0, (1032 << 10, 3), true));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_link_is_not_followed_and_a_second_name_counts_once() {
        let (d, t) = disk("links");
        put(&d, r"Users\test\Downloads\one.bin", 100);
        std::fs::hard_link(d.join(r"Users\test\Downloads\one.bin"), d.join(r"Users\test\Downloads\two.bin")).unwrap();
        let link = std::os::windows::fs::symlink_dir(d.join("Users"), d.join("Way back")).is_ok();
        let tree = Look::new(t.clone(), map(), true).run(false);
        assert_eq!(tree.sums()[0], (100 << 10, 1), "a link was there: {link}");
        assert_eq!(Look::new(t, map(), false).run(false).sums()[0].0, 200 << 10); // a disk without such names: each file counts
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_look_can_be_stopped() {
        let (d, t) = disk("stop");
        for i in 0..40 { put(&d, &format!(r"Things\{i}\{i}\a.bin"), 1); }
        let look = Look::new(t, map(), false);
        look.stop.store(true, Relaxed);
        assert!(look.run(false).sums()[0].1 < 40);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn small_folders_become_a_part_of_the_one_around_them() {
        let mut t = Tree::new("T:");
        let mut add = |up: u32, name: &str, kb: u64, block| { t.nodes.push(Node { files: vec![File { name: "f".into(), size: kb << 10 }], ..Node::new(up, name, block) }); t.nodes.len() as u32 - 1 };
        let big = add(12, "big", 900, Block::Rest);
        let small = add(big, "small", 10, Block::Rest);
        add(small, "smaller", 5, Block::Rest);
        add(big, "large", 800, Block::Rest);
        add(7, "mine", 9, Block::Documents); // small, but one's own
        let before = t.sums()[0];
        t.prune(16);
        assert_eq!((t.sums()[0], t.nodes.len()), (before, 16));
        let big = at(&t, &["Rest", "big"]).unwrap();
        assert_eq!(big.1.rest, (15 << 10, 2));
        assert!(at(&t, &["Rest", "big", "large"]).is_some() && at(&t, &["Rest", "big", "small"]).is_none() && at(&t, &["Documents", "mine"]).is_some());
        assert!(t.nodes.iter().enumerate().skip(1).all(|(i, n)| (n.up as usize) < i));
        // It reads back from its file as it was.
        let back: Tree = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert_eq!(back.sums(), t.sums());
    }
}
