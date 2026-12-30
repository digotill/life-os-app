//! What he says is on the disk while he talks, so a crash after 29 minutes loses nothing. One file for each dictation, in
//! `%LOCALAPPDATA%\LifeOSDesktop\talking`: bare 16 kHz sound, 16 bits, about 2 MB a minute. It goes once its words are on the clipboard.
//! A file that is still there at the start is what a crash or a sign-out cut off: it becomes text then (`run` in mod.rs).

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The sound goes from the memory of Windows to the disk itself this often: a dead battery takes no more than that.
const SYNC: Duration = Duration::from_secs(10);
/// A file that was tried once and is still there took the program down with it. It is not tried again, and goes after this long.
const TRIED: Duration = Duration::from_secs(14 * 86_400);

pub fn dir() -> PathBuf { super::local().join(r"LifeOSDesktop\talking") }

/// The file of the dictation that runs. Without it, as on a full disk, the dictation goes on as before.
pub struct Keep { file: Option<File>, path: PathBuf, synced: Instant }

impl Keep {
    pub fn start(dir: &Path) -> Keep {
        let path = dir.join(format!("{}.pcm", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S%.3f")));
        let file = fs::create_dir_all(dir).and_then(|()| File::create(&path)).map_err(|e| super::log(&format!("not kept on the disk: {e}"))).ok();
        Keep { file, path, synced: Instant::now() }
    }

    pub fn add(&mut self, sound: &[f32]) {
        let Some(f) = &mut self.file else { return };
        let bytes: Vec<u8> = sound.iter().flat_map(|s| ((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()).collect();
        let sync = self.synced.elapsed() >= SYNC;
        if let Err(e) = f.write_all(&bytes).and_then(|()| if sync { f.sync_data() } else { Ok(()) }) {
            super::log(&format!("no longer kept on the disk: {e}"));
            self.file = None;
        }
        if sync { self.synced = Instant::now(); }
    }

    /// Its words are safe, or he threw it away.
    pub fn done(mut self) {
        self.file = None; // closed first: Windows deletes no open file
        remove(&self.path);
    }
}

pub fn remove(path: &Path) {
    if let Err(e) = fs::remove_file(path) && e.kind() != std::io::ErrorKind::NotFound { super::log(&format!("{} stays: {e}", path.display())); }
}

/// A dictation was cut off, and nobody tried to read it yet.
pub fn any(dir: &Path) -> bool { fs::read_dir(dir).into_iter().flatten().flatten().any(|e| e.path().extension().is_some_and(|x| x == "pcm")) }

/// The files a crash left, oldest first. Each one is marked as tried before it is read, so sound that ends the program does it once.
pub fn left(dir: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    for p in fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
        match p.extension().and_then(|e| e.to_str()) {
            Some("pcm") => {
                let tried = p.with_extension("tried");
                match fs::rename(&p, &tried) { Ok(()) => out.push(tried), Err(e) => super::log(&format!("{} cannot be read: {e}", p.display())) }
            }
            Some("tried") if fs::metadata(&p).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|age| age > TRIED)) => remove(&p),
            _ => {}
        }
    }
    out.sort();
    out
}

/// The sound of a file. Half a sample at the end, where the crash cut it, is left out.
pub fn read(path: &Path) -> Result<Vec<f32>, String> {
    let b = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(b.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("life-os-talking-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn a_crash_leaves_the_sound_and_the_next_start_reads_it_once() {
        let d = folder("crash");
        let mut k = Keep::start(&d);
        for _ in 0..50 { k.add(&[0.5, -0.5, 2.0]); }
        drop(k); // the program ended: nobody said that it is done
        assert!(any(&d), "the model has to come at once for it");
        let left_over = left(&d);
        assert_eq!(left_over.len(), 1);
        assert!(!any(&d), "it is tried once");
        let s = read(&left_over[0]).unwrap();
        assert!(s.len() == 150 && (s[0] - 0.5).abs() < 0.001 && (s[1] + 0.5).abs() < 0.001 && s[2] <= 1.0, "{:?}", &s[..3]);
        assert!(left(&d).is_empty() && left_over[0].exists(), "a second start does not try it again, and it is not gone");
        remove(&left_over[0]);
        assert_eq!(fs::read_dir(&d).unwrap().count(), 0);
    }

    #[test]
    fn a_dictation_that_ended_leaves_nothing() {
        let d = folder("done");
        let mut k = Keep::start(&d);
        k.add(&[0.1; 1600]);
        k.done();
        assert!(left(&d).is_empty() && fs::read_dir(&d).unwrap().count() == 0);
        assert!(left(&d.join("never made")).is_empty());
    }

    #[test]
    fn half_an_hour_is_whole_and_a_cut_sample_is_left_out() {
        let d = folder("long");
        let mut k = Keep::start(&d);
        let tenth = [0.25f32; 1600];
        for _ in 0..30 * 60 * 10 { k.add(&tenth); }
        let path = k.path.clone();
        k.file.as_mut().unwrap().write_all(&[7]).unwrap();
        drop(k);
        let s = read(&path).unwrap();
        assert_eq!(s.len(), 30 * 60 * 16_000);
        assert!((s[s.len() - 1] - 0.25).abs() < 0.001);
    }

    #[test]
    fn without_a_folder_he_can_still_talk() {
        let d = folder("file");
        fs::write(&d, "no folder").unwrap();
        let mut k = Keep::start(&d);
        k.add(&[0.1; 10]);
        k.done();
        fs::remove_file(&d).unwrap();
    }
}
