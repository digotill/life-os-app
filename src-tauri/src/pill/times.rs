//! How long the pill lets him wait, in real use. A screen recording cannot show the pill, as it stays out of every copy of the screen, so it
//! times itself: from the key to the first picture, and how late the pictures of its motion come. A showing that was slow leaves one line in
//! `pill-slow.txt`, beside settings.json: times only. `life-os.exe --pill-time` plays keys by itself and prints a line for each showing.

use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// Later than this and a showing is slow: until its first picture, and between two pictures.
const FIRST: Duration = Duration::from_millis(80);
const NEXT: Duration = Duration::from_millis(45);
/// A picture that comes this late was missed, at 60 a second too.
const LATE: Duration = Duration::from_millis(25);
/// The file starts anew when it is this long.
const MOST: u64 = 64 << 10;

/// `--pill-time`: each showing is told.
pub static ALL: AtomicBool = AtomicBool::new(false);
/// The first key that no picture has answered yet: when it was pressed, and how long Windows and other programs held it.
static KEY: Mutex<Option<(Instant, Duration)>> = Mutex::new(None);

/// A key came, `held` after it was pressed.
pub fn key(held: Duration) {
    let now = Instant::now();
    KEY.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert((now.checked_sub(held).unwrap_or(now), held));
}

/// The key was not for the pill.
pub fn no_key() { *KEY.lock().unwrap_or_else(|e| e.into_inner()) = None; }

/// One showing of the pill.
#[derive(Default)]
pub struct Watch { key: Option<(Instant, Duration)>, heard: Option<Instant>, placed: Option<Duration>, first: Option<Duration>, last: Option<Instant>, pictures: u32, late: u32, worst: Duration }

impl Watch {
    /// Something new to show; it is on its way to the screen since `heard`.
    pub fn placed(&mut self, heard: Instant) {
        *self = Watch { key: KEY.lock().unwrap_or_else(|e| e.into_inner()).take(), heard: Some(heard), placed: Some(heard.elapsed()), ..Watch::default() };
    }
    /// One picture is done. `moving`: another one follows at once.
    pub fn picture(&mut self, now: Instant, moving: bool) {
        let Some(heard) = self.heard else { return };
        no_key();
        self.pictures += 1;
        self.first.get_or_insert(now - self.key.map_or(heard, |k| k.0));
        if let Some(last) = self.last {
            let gap = now - last;
            self.late += u32::from(gap > LATE);
            self.worst = self.worst.max(gap);
        }
        self.last = moving.then_some(now);
    }
    fn slow(&self) -> bool { self.first.is_some_and(|f| f > FIRST) || self.worst > NEXT }
    fn line(&self) -> String {
        let ms = |d: Option<Duration>| d.map_or("-".into(), |d| format!("{:.0}", d.as_secs_f32() * 1000.0));
        let heard = self.key.zip(self.heard).map(|((key, _), heard)| heard - key);
        format!("first picture after {} ms (held before Life OS {}, heard after {}, placed in {}), {} pictures, {} late, the longest gap {} ms", ms(self.first), ms(self.key.map(|k| k.1)), ms(heard), ms(self.placed), self.pictures, self.late, ms(Some(self.worst)))
    }
    /// The pill has left the screen.
    pub fn gone(&mut self) {
        let w = std::mem::take(self);
        if w.heard.is_none() { return; }
        if ALL.load(Relaxed) { println!("{}", w.line()); }
        // On a thread of its own: a slow disk must not make the next one slow.
        else if w.slow() && !cfg!(test) { std::thread::spawn(move || keep(&w.line())); }
    }
}

pub fn keep(line: &str) {
    let file = crate::settings::path().with_file_name("pill-slow.txt");
    let new = std::fs::metadata(&file).is_ok_and(|m| m.len() > MOST);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).write(true).append(!new).truncate(new).open(file) {
        let _ = writeln!(f, "{} {line}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_late_first_picture_and_a_gap_are_slow_and_standing_still_is_not() {
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        let play = |all: &[(u64, bool)]| { let mut w = Watch { heard: Some(t), ..Watch::default() }; for (ms, moving) in all { w.picture(at(*ms), *moving); } (w.slow(), w.late, w.pictures) };
        assert_eq!(play(&[(10, true), (18, true), (26, false), (126, false), (226, true), (234, true)]), (false, 0, 6), "it stood still in between");
        assert_eq!(play(&[(120, true), (128, true)]), (true, 0, 2));
        assert_eq!(play(&[(10, true), (40, true), (100, true)]), (true, 2, 3));
        let mut w = Watch { heard: Some(t), key: Some((t - Duration::from_millis(400), Duration::from_millis(390))), ..Watch::default() };
        w.picture(at(5), true);
        assert!(w.slow() && w.line().contains("after 405 ms (held before Life OS 390, heard after 400"), "{}", w.line());
    }
}
