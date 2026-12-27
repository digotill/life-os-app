//! From made-up zips to an empty review, on real files in a folder of its own.

use super::book::Line;
use super::prints::tests::jpeg;
use super::read::SPARE;
use super::*;
use chrono::{Local, NaiveDateTime, TimeZone};
use std::io::Write;
use zip::write::SimpleFileOptions;

const YEAR: &str = "Takeout/Google Photos/Photos from 2019";

struct Place { d: Dirs, book: Mutex<Book>, prints: Mutex<Prints> }

impl Place {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("life-os-review-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let home = Home { photos: d.join("OneDrive/Photos"), clips: d.join("Clips"), shots: d.join("Shots"), others: vec![], albums: d.join("OneDrive/albums"), thumbs: d.join("LifeOSDesktop/thumbs") };
        let dirs = Dirs { wait: d.join("me").join(FOLDER), zips: d.join("me/Downloads"), roll: d.join("OneDrive/Camera Roll"), trash: d.join("OneDrive/_trash"), small: d.join("LifeOSDesktop/review"), prints: d.join("LifeOSDesktop/photo-prints.json"), home };
        for f in [&dirs.zips, &dirs.home.photos, &dirs.home.albums, &dirs.home.thumbs] { fs::create_dir_all(f).unwrap(); }
        let book = Mutex::new(Book::open(&dirs.wait).unwrap());
        Self { d: dirs, book, prints: Mutex::new(Prints::default()) }
    }
    /// One that is in the library already.
    fn library(&self, rel: &str, day: &str, b: &[u8]) { let p = self.d.home.photos.join(rel); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(&p, b).unwrap(); age(&p, day); }
    fn zip(&self, n: u32, files: &[(&str, &[u8])]) { self.zip_as(&format!("takeout-20260101T101010Z-1-{n:03}.zip"), files) }
    fn zip_as(&self, name: &str, files: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(fs::File::create(self.d.zips.join(name)).unwrap());
        let how = SimpleFileOptions::default().last_modified_time(zip::DateTime::from_date_and_time(2025, 12, 31, 9, 8, 6).unwrap());
        for (name, b) in files { z.start_file(name.to_string(), how).unwrap(); z.write_all(b).unwrap(); }
        z.finish().unwrap();
    }
    fn read_with(&self, go: &dyn Fn() -> bool, free: &dyn Fn(&Path) -> Option<u64>) -> End { Run { d: &self.d, book: &self.book, prints: &self.prints, go, tell: &|_| {}, free }.all() }
    fn read(&self) -> End { self.read_with(&|| true, &|_| None) }
    /// What waits: its path, that of its film, and what it says of the library.
    fn waits(&self) -> Vec<String> {
        let b = lock(&self.book);
        let mut v: Vec<String> = b.waiting().map(|t| format!("{}{}{}", t.rel, if t.film.is_empty() { String::new() } else { format!(" + {}", t.film) }, t.twin.as_ref().map_or(String::new(), |w| format!(" = {}{}{}", w.rel, if w.sure { " sure" } else { "" }, if w.larger { " larger" } else { "" })))).collect();
        v.sort();
        v
    }
    /// As after a restart of the app.
    fn again(self) -> Self { let book = Mutex::new(Book::open(&self.d.wait).unwrap()); Self { book, ..self } }
    fn prints(&self) { assert!(prints::all(&crate::photos::scan_library(&self.d.home.photos), &self.d.home.thumbs, &self.prints, &self.d.prints, &|| true, &|_| {}, &|_, _| {})); }
    fn end(self) { fs::remove_dir_all(self.d.zips.ancestors().nth(2).unwrap()).unwrap(); }
    fn state(&self) -> State { state_of(&lock(&self.book), &read::zips(&self.d.zips)) }
    fn back(&self, past: &mut Pasts, n: usize) -> R<Undone> { moves::undo(&self.d, &mut lock(&self.book), past, n) }
    fn do_it(&self, past: &mut Pasts, f: impl FnOnce(&Dirs, &mut Book, &mut Pasts) -> R<Went>) -> R<Went> { f(&self.d, &mut lock(&self.book), past) }
}

fn at(s: &str) -> i64 { Local.from_local_datetime(&NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").unwrap()).unwrap().timestamp() }
fn age(p: &Path, day: &str) { let f = fs::OpenOptions::new().write(true).open(p).unwrap(); crate::photoadd::date_it(&f, NaiveDateTime::parse_from_str(day, "%Y-%m-%d %H:%M:%S").unwrap()).unwrap(); }
fn time_of(p: &Path) -> String { chrono::DateTime::<Local>::from(fs::metadata(p).unwrap().modified().unwrap()).format("%Y-%m-%d %H:%M:%S").to_string() }
fn fact(day: &str) -> Vec<u8> { format!(r#"{{"title":"x","photoTakenTime":{{"timestamp":"{}","formatted":""}}}}"#, at(day)).into_bytes() }
/// Every file under a folder, by its place.
fn tree(d: &Path) -> Vec<String> {
    fn go(d: &Path, base: &Path, out: &mut Vec<String>) { for k in kids(d) { if k.md.is_dir() { go(&k.path, base, out) } else { out.push(crate::library::rel(base, &k.path)) } } }
    let mut out = vec![];
    go(d, d, &mut out);
    out.sort();
    out
}
/// The same picture with the day in it, as a camera writes it.
fn dated(b: &[u8], day: &str) -> Vec<u8> {
    let word = format!("{}\0", day.replace('-', ":"));
    let mut t = b"Exif\0\0II*\0\x08\0\0\0".to_vec();
    for (id, kind, n, at) in [(0x8769u16, 4u16, 1u32, 26u32), (0x9003, 2, word.len() as u32, 44)] { t.extend(1u16.to_le_bytes()); t.extend(id.to_le_bytes()); t.extend(kind.to_le_bytes()); t.extend(n.to_le_bytes()); t.extend(at.to_le_bytes()); t.extend([0u8; 4]); }
    t.extend(word.bytes());
    [&b[..2], &[0xFF, 0xE1], &((t.len() + 2) as u16).to_be_bytes(), &t, &b[2..]].concat()
}
/// A film in name only: `ftyp`, then its own words.
fn film_of(words: &str) -> Vec<u8> { [&[0u8, 0, 0, 12][..], b"ftypqt  ", &((words.len() + 8) as u32).to_be_bytes(), b"mdat", words.as_bytes()].concat() }

#[test]
fn a_takeout_becomes_a_review() {
    let p = Place::new("all");
    let (one, two, three) = (dated(&jpeg(1, 800, 600, 1), "2019-07-01 10:00:00"), jpeg(2, 800, 600, 1), jpeg(3, 800, 600, 1));
    let long = "a very long name of a picture that my dad typed one day.jpg";
    let y = |n: &str| format!("{YEAR}/{n}");
    p.zip(1, &[
        // With its day in it, its facts say another hour: the picture counts.
        (&y("IMG_0001.jpg"), &one), (&y("IMG_0001.jpg.json"), &fact("2019-07-01 08:00:00")),
        (&y("IMG_0002.jpg"), &two), (&y("IMG_0002.jpg.supplemental-metadata.json"), &fact("2019-07-02 11:12:13")),
        (&y("IMG_0002(1).jpg"), &three), (&y("IMG_0002.jpg.supplemental-metadata(1).json"), &fact("2019-08-03 11:12:13")),
        (&y(&format!("{}.jpg", &long[..47])), &jpeg(4, 800, 600, 1)), (&y(&format!("{}.json", &long[..46])), &fact("2018-02-03 04:05:06")),
        // The same one again, in an album.
        ("Takeout/Google Photos/Sea/IMG_0002.jpg", &two), ("Takeout/Google Photos/Sea/metadata.json", br#"{"title":"Sea"}"#),
        // Facts and a live photo's film whose other half lies in the next zip.
        (&y("IMG_0009.jpg.json"), &fact("2019-09-09 09:09:09")), (&y("IMG_0010.MP4"), &film_of("live")),
        ("../../../evil.jpg", &jpeg(5, 400, 300, 1)), ("C:\\Windows\\bad.jpg", &jpeg(6, 400, 300, 1)), (&y("CON.jpg"), &jpeg(7, 400, 300, 1)),
        (&y("old.avi"), b"RIFF"), (&y("words.jpg"), b"only words"), ("Takeout/archive_browser.html", b"<html>"),
    ]);
    p.zip(2, &[
        (&y("IMG_0009.jpg"), &jpeg(8, 800, 600, 1)), (&y("IMG_0010.jpg"), &dated(&jpeg(9, 800, 600, 1), "2019-10-10 10:10:10")),
        (&y("holiday.mp4"), &film_of("a long one")), (&y("holiday.mp4.json"), &fact("2019-11-11 11:11:11")),
        (&y("nobody knows.jpg"), &jpeg(10, 800, 600, 1)),
        // Nothing but its name says the day.
        (&y("IMG_20191212_121212.jpg"), &jpeg(11, 800, 600, 1)),
    ]);
    fs::write(p.d.zips.join("takeout-20260101T101010Z-1-003.zip"), "half of a download").unwrap();
    fs::write(p.d.zips.join("holiday.zip"), "not from Google").unwrap();
    let before: Vec<Vec<u8>> = tree(&p.d.zips).iter().map(|f| fs::read(p.d.zips.join(f)).unwrap()).collect();
    assert_eq!((p.state().zips, p.state().waiting), (3, 0));
    assert_eq!(p.read(), End::Done);
    assert_eq!(p.waits(), [
        "2018/2018-02/a very long name of a picture that my dad typed.jpg", "2019/2019-07/IMG_0001.jpg", "2019/2019-07/IMG_0002.jpg", "2019/2019-08/IMG_0002(1).jpg", "2019/2019-09/IMG_0009.jpg",
        "2019/2019-10/IMG_0010.jpg + 2019/2019-10/IMG_0010.mp4", "2019/2019-11/holiday.mp4", "2019/2019-12/IMG_20191212_121212.jpg", "No date/bad.jpg", "No date/evil.jpg", "No date/nobody knows.jpg", "No date/photo.jpg",
    ]);
    // Everything lies in the one folder, and each has its day as its time.
    assert!(!tree(p.d.wait.parent().unwrap()).iter().any(|f| f.contains("evil") && !f.starts_with(&format!("{FOLDER}/No date/"))) && tree(&p.d.wait.join("parts")).is_empty());
    for (f, day) in [("2019/2019-07/IMG_0001.jpg", "2019-07-01 10:00:00"), ("2019/2019-07/IMG_0002.jpg", "2019-07-02 11:12:13"), ("2019/2019-08/IMG_0002(1).jpg", "2019-08-03 11:12:13"), ("2019/2019-10/IMG_0010.mp4", "2019-10-10 10:10:10"), ("No date/nobody knows.jpg", "2025-12-31 09:08:06"), ("2019/2019-12/IMG_20191212_121212.jpg", "2019-12-12 12:12:12")] {
        assert_eq!(time_of(&p.d.wait.join(f)), day, "{f}");
    }
    let s = p.state();
    assert_eq!((s.zips, s.spent, s.broken.len(), s.waiting, s.have, s.twice, s.bad, s.others, s.kinds), (0, 2, 1, 12, 0, 1, 1, 1, vec!["avi".to_string()]));
    assert!(before == tree(&p.d.zips).iter().map(|f| fs::read(p.d.zips.join(f)).unwrap()).collect::<Vec<_>>(), "the zips stay as they are");
    // Once more, also after a restart: nothing new, and nothing is asked again.
    let p = Place { book: Mutex::new(Book::open(&p.d.wait).unwrap()), ..p };
    assert_eq!((p.read(), p.waits().len()), (End::Done, 12));
    // The same pictures in another Takeout are known by their content.
    p.zip(7, &[(&y("other name.jpg"), &two)]);
    assert_eq!((p.read(), p.waits().len(), p.state().twice), (End::Done, 12, 2));
    fs::remove_dir_all(p.d.zips.ancestors().nth(2).unwrap()).unwrap();
}

#[test]
fn doubles_of_all_three_kinds() {
    let p = Place::new("doubles");
    // The same bytes, the same moment made smaller, saved by a messenger, a shot of the same second, and one without a date.
    p.library("2019/2019-07/IMG_0001.jpg", "2019-07-01 10:00:00", &jpeg(1, 800, 600, 1));
    p.library("2019/2019-07/IMG_0002.jpg", "2019-07-02 10:00:00", &jpeg(2, 1600, 1200, 1));
    p.library("2019/2019-07/IMG-20190703-WA0001.jpg", "2019-07-03 10:00:00", &jpeg(3, 640, 480, 1));
    p.library("2019/2019-07/IMG_0004.jpg", "2019-07-04 10:00:00", &jpeg(4, 800, 600, 1));
    p.library("2015/2015-05/old.jpg", "2015-05-05 05:05:05", &jpeg(5, 400, 300, 1));
    p.library("2019/2019-07/IMG_0006.jpg", "2019-07-06 12:00:00", &jpeg(6, 1600, 1200, 1));
    p.library("2019/2019-07/IMG_0007.jpg", "2019-07-07 10:00:00", &jpeg(7, 800, 600, 1));
    let y = |n: &str| format!("{YEAR}/{n}");
    let f = |d: u32| fact(&format!("2019-07-{d:02} 10:00:00"));
    p.zip(1, &[
        (&y("other name.jpg"), &jpeg(1, 800, 600, 1)),
        (&y("IMG_0002.jpg"), &jpeg(2, 800, 600, 1)), (&y("IMG_0002.jpg.json"), &f(2)),
        (&y("IMG_0003.jpg"), &jpeg(3, 1600, 1200, 1)), (&y("IMG_0003.jpg.json"), &f(3)),
        (&y("IMG_0004_1.jpg"), &jpeg(4, 800, 600, 2)), (&y("IMG_0004_1.jpg.json"), &f(4)),
        (&y("scan.jpg"), &jpeg(5, 1600, 1200, 1)),
        // World time in the facts, and the library has the hour of the place: two hours apart.
        (&y("IMG_0006.jpg"), &jpeg(6, 800, 600, 1)), (&y("IMG_0006.jpg.json"), &f(6)),
        // The same moment and another picture. Then the same picture with a change, which is never thrown out.
        (&y("IMG_0007.jpg"), &jpeg(8, 800, 600, 1)), (&y("IMG_0007.jpg.json"), &f(7)), (&y("IMG_0007-edited.jpg"), &jpeg(7, 640, 480, 1)),
    ]);
    // The fingerprints of the library are there already.
    assert!(prints::all(&crate::photos::scan_library(&p.d.home.photos), &p.d.home.thumbs, &p.prints, &p.d.prints, &|| true, &|_| {}, &|_, _| {}));
    assert_eq!(p.read(), End::Done);
    assert_eq!(p.waits(), [
        "2019/2019-07/IMG_0003.jpg = 2019/2019-07/IMG-20190703-WA0001.jpg sure larger", "2019/2019-07/IMG_0004_1.jpg = 2019/2019-07/IMG_0004.jpg", "2019/2019-07/IMG_0007-edited.jpg = 2019/2019-07/IMG_0007.jpg",
        "2019/2019-07/IMG_0007.jpg", "No date/scan.jpg = 2015/2015-05/old.jpg larger",
    ]);
    let s = p.state();
    assert_eq!((s.waiting, s.larger, s.marks, s.have, s.twice), (4, 1, 3, 3, 0));
    assert_eq!(lock(&p.book).have, ["2019/2019-07/IMG_0001.jpg", "2019/2019-07/IMG_0002.jpg", "2019/2019-07/IMG_0006.jpg"]);
    fs::remove_dir_all(p.d.zips.ancestors().nth(2).unwrap()).unwrap();
}

#[test]
fn what_only_looks_like_a_double_is_shown() {
    let p = Place::new("careful");
    let (y, f) = (|n: &str| format!("{YEAR}/{n}"), |d: u32| fact(&format!("2019-07-{d:02} 10:00:00")));
    let lib = |n: &str, d: u32, b: &[u8]| p.library(&format!("2019/2019-07/{n}"), &format!("2019-07-{d:02} 10:00:00"), b);
    lib("20190701_100000.jpg", 1, &jpeg(1, 800, 600, 1));
    lib("IMG_0002.jpg", 2, &jpeg(2, 1600, 1200, 1));
    lib("IMG-20190703-WA0003.jpg", 3, &jpeg(3, 800, 600, 1));
    lib("IMG_0004.jpg", 4, &jpeg(4, 800, 600, 1));
    lib("IMG_0005-edited.jpg", 5, &jpeg(5, 1600, 1200, 1));
    lib("IMG_0006 (2).jpg", 6, &jpeg(6, 1600, 1200, 1));
    let day: Vec<Vec<u8>> = (0..12).map(|d| f(d.max(1))).collect();
    let small: Vec<Vec<u8>> = (0..12).map(|s| jpeg(s, 800, 600, 2)).collect();
    let (large, less) = (jpeg(9, 800, 600, 1), jpeg(9, 400, 300, 1));
    p.zip(1, &[
        // A second shot of the same second. A picture that Google made of a few shots. The next two that a messenger saved that day.
        (&y("20190701_100000(0).jpg"), &small[1]), (&y("20190701_100000(0).jpg.json"), &day[1]), (&y("IMG_0002-ANIMATION.jpg"), &small[2]), (&y("IMG_0002-ANIMATION.jpg.json"), &day[2]),
        (&y("IMG-20190703-WA0004.jpg"), &small[3]), (&y("IMG-20190703-WA0004.jpg.json"), &day[3]), (&y("car-wash.jpg"), &small[4]), (&y("car-wash.jpg.json"), &day[4]),
        // The one before the change, where the library has only the changed one.
        (&y("IMG_0005.jpg"), &small[5]), (&y("IMG_0005.jpg.json"), &day[5]),
        // This one is there: Windows gave the old one its (2).
        (&y("IMG_0006.jpg"), &small[6]), (&y("IMG_0006.jpg.json"), &day[6]),
        // Two new ones of one second: the smaller has a name of its own. Then the smaller copy of one, out of an album.
        (&y("IMG_0009.jpg"), &large), (&y("IMG_0009.jpg.json"), &day[9]), (&y("IMG_0009-EFFECTS.jpg"), &less), (&y("IMG_0009-EFFECTS.jpg.json"), &day[9]),
        ("Takeout/Google Photos/Sea/IMG_0009.jpg", &less), ("Takeout/Google Photos/Sea/IMG_0009.jpg.json", &day[9]),
    ]);
    p.prints();
    assert_eq!(p.read(), End::Done);
    assert_eq!(p.waits(), [
        "2019/2019-07/20190701_100000(0).jpg = 2019/2019-07/20190701_100000.jpg", "2019/2019-07/IMG-20190703-WA0004.jpg = 2019/2019-07/IMG-20190703-WA0003.jpg", "2019/2019-07/IMG_0002-ANIMATION.jpg = 2019/2019-07/IMG_0002.jpg",
        "2019/2019-07/IMG_0005.jpg = 2019/2019-07/IMG_0005-edited.jpg", "2019/2019-07/IMG_0009-EFFECTS.jpg", "2019/2019-07/IMG_0009.jpg", "2019/2019-07/car-wash.jpg = 2019/2019-07/IMG_0004.jpg",
    ]);
    assert_eq!(lock(&p.book).have, ["2019/2019-07/IMG_0006 (2).jpg"]);
    assert_eq!(p.state().twice, 1);
    p.end();
}

#[test]
fn a_new_film_of_a_live_photo_is_not_lost() {
    let p = Place::new("live");
    let y = |n: &str| format!("{YEAR}/{n}");
    let (one, two, three) = (dated(&jpeg(1, 400, 300, 1), "2019-07-01 10:00:00"), dated(&jpeg(2, 400, 300, 1), "2019-07-02 10:00:00"), dated(&jpeg(3, 400, 300, 1), "2019-07-03 10:00:00"));
    // The library has the picture of the first one, and both halves of the second one.
    p.library("2019/2019-07/IMG_0001.jpg", "2019-07-01 10:00:00", &one);
    p.library("2019/2019-07/IMG_0002.jpg", "2019-07-02 10:00:00", &two);
    p.library("2019/2019-07/IMG_0002.MOV", "2019-07-02 10:00:00", &film_of("another size"));
    p.zip(1, &[
        (&y("IMG_0001.jpg"), &one), (&y("IMG_0001.MP4"), &film_of("first")), (&y("IMG_0002.jpg"), &two), (&y("IMG_0002.MP4"), &film_of("second")),
        // The picture of the third stands in an album first, and its film only in the year.
        ("Takeout/Google Photos/A/IMG_0003.jpg", &three), (&y("IMG_0003.jpg"), &three), (&y("IMG_0003.MP4"), &film_of("third")),
    ]);
    p.read();
    assert_eq!(p.waits(), ["2019/2019-07/IMG_0001.mp4", "2019/2019-07/IMG_0003.jpg + 2019/2019-07/IMG_0003.mp4"]);
    // When the picture went and only the film came back, as from the bin, the film is a thing of its own until the picture is here again.
    let (pic, film) = (p.d.wait.join("2019/2019-07/IMG_0003.jpg"), "2019/2019-07/IMG_0003.mp4".to_string());
    fs::rename(&pic, p.d.zips.join("away.jpg")).unwrap();
    lock(&p.book).look();
    assert_eq!(p.waits(), ["2019/2019-07/IMG_0001.mp4", film.as_str()]);
    let mut past = Pasts::default();
    let hid = p.do_it(&mut past, |d, b, u| moves::hide(d, b, u, std::slice::from_ref(&film))).unwrap();
    assert!(!fs::read_to_string(p.d.wait.join("review.jsonl")).unwrap().contains("IMG_0003.mp4"), "the name of what is hidden stands nowhere");
    fs::rename(p.d.zips.join("away.jpg"), &pic).unwrap();
    lock(&p.book).look();
    assert_eq!(p.waits(), ["2019/2019-07/IMG_0001.mp4", "2019/2019-07/IMG_0003.jpg"]);
    assert_eq!(p.back(&mut past, hid.undo), Ok(Undone::default()));
    assert_eq!(p.waits(), ["2019/2019-07/IMG_0001.mp4", "2019/2019-07/IMG_0003.jpg", film.as_str()]);
    p.end();
}

#[test]
fn facts_of_another_day_count_too() {
    let p = Place::new("facts");
    let y = |n: &str| format!("{YEAR}/{n}");
    let pic = |n| jpeg(n, 400, 300, 1);
    p.zip(1, &[(&y("IMG_0001.jpg.json"), &fact("2019-07-01 10:00:00")), (&y("IMG_0002.jpg"), &pic(2))]);
    p.read();
    assert_eq!(p.waits(), ["No date/IMG_0002.jpg"]);
    assert!(!fs::read_to_string(p.d.wait.join("facts.json")).unwrap().to_lowercase().contains("img_"), "numbers and no names");
    // He throws the first one out, and downloads the next. A Takeout of someone else has the same names.
    fs::rename(p.d.zips.join("takeout-20260101T101010Z-1-001.zip"), p.d.zips.join("old")).unwrap();
    let p = p.again();
    p.zip(2, &[(&y("IMG_0001.jpg"), &pic(1)), (&y("IMG_0002.jpg.json"), &fact("2019-08-02 10:00:00"))]);
    p.zip_as("takeout-20260202T101010Z-1-001.zip", &[(&y("IMG_0001.jpg"), &pic(3)), (&y("IMG_0001.jpg.json"), &fact("2012-03-04 10:00:00"))]);
    p.read();
    let days = |p: &Place| { let mut v: Vec<(String, String, bool)> = list_of(&lock(&p.book), &HashMap::new()).into_iter().map(|i| (i.rel, Local.timestamp_opt(i.at, 0).unwrap().format("%Y-%m-%d").to_string(), i.dated)).collect(); v.sort(); v };
    let want = [("2012/2012-03/IMG_0001.jpg", "2012-03-04"), ("2019/2019-07/IMG_0001.jpg", "2019-07-01"), ("No date/IMG_0002.jpg", "2019-08-02")].map(|(r, d)| (r.to_string(), d.to_string(), true));
    assert_eq!(days(&p), want);
    let p = p.again();
    assert_eq!(days(&p), want, "also after a restart");
    p.do_it(&mut Pasts::default(), |d, b, u| moves::keep(d, b, u, &["No date/IMG_0002.jpg".into()], "")).unwrap();
    assert_eq!((tree(&p.d.home.photos), time_of(&p.d.home.photos.join("2019/2019-08/IMG_0002.jpg")).as_str()), (vec!["2019/2019-08/IMG_0002.jpg".to_string()], "2019-08-02 10:00:00"));
    p.end();
}

#[test]
fn what_stays_in_the_zips_is_counted() {
    let p = Place::new("others");
    let y = |n: &str| format!("{YEAR}/{n}");
    p.zip(1, &[(&y("PXL_1.MP"), b"film"), (&y("PXL_2.MP"), b"film"), (&y("words.txt"), b"x"), (&y("README"), b"x"), (&y("a.json"), b"{}"), ("Takeout/archive_browser.html", b"<html>")]);
    p.read();
    assert_eq!((p.state().others, p.state().kinds), (4, ["mp", "txt", "no ending"].map(String::from).to_vec()));
    // A disk that was pulled out is not a broken zip, a damaged one is.
    let kind = |n| read::fault(std::io::Error::from_raw_os_error(n)).kind();
    assert!(kind(21) != std::io::ErrorKind::InvalidData && kind(23) == std::io::ErrorKind::InvalidData && read::fault(std::io::Error::other("bad")).kind() == std::io::ErrorKind::InvalidData);
    p.end();
}

#[test]
fn a_power_cut_loses_nothing() {
    let p = Place::new("power");
    let y = |n: &str| format!("{YEAR}/{n}");
    let (one, two) = (dated(&jpeg(1, 400, 300, 1), "2019-07-01 10:00:00"), dated(&jpeg(2, 400, 300, 1), "2019-07-02 10:00:00"));
    // Files that no line of the book knows: the very same one, and another one with the name of the second.
    let put = |rel: &str, b: &[u8]| { let f = p.d.wait.join(rel); fs::create_dir_all(f.parent().unwrap()).unwrap(); fs::write(f, b).unwrap(); };
    put("2019/2019-07/IMG_0001.jpg", &one);
    put("2019/2019-07/IMG_0002.jpg", b"another one");
    // And the last line ends in the middle of a letter.
    put("review.jsonl", b"{\"is\":\"twice\",\"from\":\"caf\xc3");
    let p = p.again();
    p.zip(1, &[(&y("IMG_0001.jpg"), &one), (&y("IMG_0002.jpg"), &two)]);
    assert_eq!(p.read(), End::Done);
    assert_eq!(p.waits(), ["2019/2019-07/IMG_0001.jpg", "2019/2019-07/IMG_0002 (2).jpg"]);
    assert!(fs::read(p.d.wait.join("2019/2019-07/IMG_0002.jpg")).unwrap() == b"another one" && tree(&p.d.wait.join("parts")).is_empty());
    p.end();
}

#[test]
fn a_live_photo_that_is_held_stays_whole_and_undo_can_be_pressed_again() {
    use std::os::windows::fs::OpenOptionsExt;
    let p = Place::new("held");
    let y = |n: &str| format!("{YEAR}/{n}");
    p.zip(1, &[(&y("IMG_0001.jpg"), &dated(&jpeg(1, 400, 300, 1), "2019-07-01 10:00:00")), (&y("IMG_0001.MOV"), &film_of("live")), (&y("IMG_0002.jpg"), &dated(&jpeg(2, 400, 300, 1), "2019-07-02 10:00:00"))]);
    p.read();
    let all = p.waits();
    let rels = ["2019/2019-07/IMG_0001.jpg".to_string(), "2019/2019-07/IMG_0002.jpg".to_string()];
    let hold = |f: PathBuf| fs::OpenOptions::new().read(true).share_mode(1).open(f).unwrap(); // others may read it, and not move it
    let mut past = Pasts::default();
    let held = hold(p.d.wait.join("2019/2019-07/IMG_0001.mov"));
    let gone = p.do_it(&mut past, |d, b, u| moves::delete(d, b, u, &rels)).unwrap();
    assert_eq!((gone.n, gone.left.as_str(), p.waits()), (1, "1 of 2 stayed here. Another program has it open.", vec![all[0].clone()]));
    assert!(p.d.wait.join(&rels[0]).is_file(), "its picture came back out of the bin");
    assert!(p.do_it(&mut past, |d, b, u| moves::delete(d, b, u, &rels[..1])).is_err_and(|e| e == "It stayed here. Another program has it open."));
    assert!(p.do_it(&mut past, |d, b, u| moves::keep(d, b, u, &rels[..1], "")).is_err() && p.waits().len() == 1 && tree(&p.d.home.photos).is_empty());
    drop(held);
    assert_eq!((p.back(&mut past, gone.undo), p.waits()), (Ok(Undone::default()), all.clone()));
    // Undo while the kept one is open: it says so, and the next press brings it. That the album has another name by now holds nothing.
    let kept = p.do_it(&mut past, |d, b, u| moves::keep(d, b, u, &rels, "Sea")).unwrap();
    let held = hold(p.d.home.photos.join(&rels[1]));
    let said = p.back(&mut past, kept.undo).unwrap();
    assert!(said.again && said.left.starts_with("1 of 3 did not come back.") && p.waits() == all[..1], "{said:?}");
    assert_eq!(crate::albums::list_in(&p.d.home.albums)[0].items, rels[1..]);
    fs::rename(p.d.home.albums.join("Sea.md"), p.d.home.albums.join("Lake.md")).unwrap();
    drop(held);
    assert_eq!((p.back(&mut past, kept.undo), p.waits()), (Ok(Undone::default()), all.clone()));
    assert!(p.back(&mut past, kept.undo).is_err(), "only once");
    // One that was thrown out of Photos since cannot come back, and Undo does not wait for it.
    let kept = p.do_it(&mut past, |d, b, u| moves::keep(d, b, u, &rels, "")).unwrap();
    fs::rename(p.d.home.photos.join(&rels[1]), p.d.zips.join("elsewhere.jpg")).unwrap();
    let said = p.back(&mut past, kept.undo).unwrap();
    assert!(!said.again && said.left.starts_with("1 of 3 did not come back.") && p.waits() == all[..1], "{said:?}");
    p.end();
}

#[test]
fn no_copy_of_a_hidden_one_stays() {
    let p = Place::new("copies");
    p.zip(1, &[(&format!("{YEAR}/IMG_0001.jpg"), &dated(&jpeg(1, 400, 300, 1), "2019-07-01 10:00:00"))]);
    p.read();
    let rel = "2019/2019-07/IMG_0001.jpg".to_string();
    let f = p.d.wait.join(&rel);
    let m = fs::metadata(&f).unwrap();
    let key = thumb_key(&text(&f), m.len(), crate::library::mtime(&m));
    fs::create_dir_all(&p.d.small).unwrap();
    for n in [format!("{key}.jpg"), format!("{key}-full.jpg"), "0123456789abcdef-full.jpg".into(), "0123456789abcde0.jpg".into()] { fs::write(p.d.small.join(n), "x").unwrap(); }
    p.do_it(&mut Pasts::default(), |d, b, u| moves::hide(d, b, u, &[rel])).unwrap();
    assert_eq!(tree(&p.d.small), ["0123456789abcde0.jpg", "0123456789abcdef-full.jpg"]);
    // What nothing here has any more goes after its time in the bin, also the large ones.
    for n in tree(&p.d.small) { age(&p.d.small.join(n), "2020-01-01 10:00:00"); }
    moves::sweep(&p.d.small, &HashSet::from(["0123456789abcde0"]));
    assert_eq!(tree(&p.d.small), ["0123456789abcde0.jpg"]);
    p.end();
}

#[test]
fn a_print_that_comes_later_still_marks() {
    let p = Place::new("later");
    p.zip(1, &[(&format!("{YEAR}/scan.jpg"), &jpeg(5, 800, 600, 1))]);
    p.read();
    p.library("2015/2015-05/old.jpg", "2015-05-05 05:05:05", &jpeg(5, 400, 300, 1));
    p.library("2015/2015-05/else.jpg", "2015-05-05 05:05:05", &jpeg(6, 400, 300, 1));
    let list = crate::photos::scan_library(&p.d.home.photos);
    let share = |c: &Clip, l: prints::Look| read::marks(&p.book, c, &l, &p.d.home.photos).unwrap();
    assert!(prints::all(&list, &p.d.home.thumbs, &p.prints, &p.d.prints, &|| true, &|_| {}, &share));
    assert_eq!(p.waits(), ["No date/scan.jpg = 2015/2015-05/old.jpg larger"]);
    assert_eq!(Book::open(&p.d.wait).unwrap().waiting().filter(|t| t.twin.is_some()).count(), 1, "it is known after a restart");
    fs::remove_dir_all(p.d.zips.ancestors().nth(2).unwrap()).unwrap();
}

#[test]
fn stop_and_a_full_disk_lose_nothing() {
    let p = Place::new("stop");
    let all: Vec<(String, Vec<u8>)> = (0..40).map(|i| (format!("{YEAR}/IMG_{i:04}.jpg"), [&[0xFF, 0xD8, 0xFF][..], format!("words {i}").as_bytes()].concat())).collect();
    let files: Vec<(&str, &[u8])> = all.iter().map(|(n, b)| (n.as_str(), b.as_slice())).collect();
    p.zip(1, &files[..20]);
    p.zip(2, &files[20..]);
    // It asks for the contents and 20 GB before anything is written.
    let need: u64 = all[..20].iter().map(|f| f.1.len() as u64).sum();
    assert_eq!(p.read_with(&|| true, &|_| Some(SPARE)), End::Room(need));
    assert_eq!((p.waits().len(), p.state().zips), (0, 2));
    assert_eq!(p.read_with(&|| true, &|_| Some(SPARE + need + 200)), End::Done);
    // Stopped in the middle, and then to the end after a restart: each one once.
    let p = Place::new("stop");
    p.zip(1, &files[..20]);
    p.zip(2, &files[20..]);
    let left = std::cell::Cell::new(60);
    assert_eq!(p.read_with(&|| { left.set(left.get() - 1); left.get() > 0 }, &|_| None), End::Stopped);
    let some = p.waits().len();
    assert!(some > 0 && some < 40 && p.state().zips > 0, "{some}");
    let p = Place { book: Mutex::new(Book::open(&p.d.wait).unwrap()), ..p };
    assert_eq!((p.read(), p.waits().len(), p.state().twice, p.state().zips), (End::Done, 40, 0, 0));
    assert!(!p.waits().iter().any(|w| w.contains("(2)")), "{:?}", p.waits());
    fs::remove_dir_all(p.d.zips.ancestors().nth(2).unwrap()).unwrap();
}

#[test]
fn keep_delete_hide_and_undo_move_real_files() {
    let p = Place::new("moves");
    let y = |n: &str| format!("{YEAR}/{n}");
    p.library("2019/2019-07/IMG_0001.jpg", "2019-07-20 10:00:00", b"\xFF\xD8\xFF another one with this name");
    p.zip(1, &[
        (&y("IMG_0001.jpg"), &dated(&jpeg(1, 400, 300, 1), "2019-07-01 10:00:00")), (&y("IMG_0001.MOV"), &film_of("live")),
        (&y("IMG_0002.jpg"), &dated(&jpeg(2, 400, 300, 1), "2019-07-02 10:00:00")), (&y("IMG_0003.jpg"), &dated(&jpeg(3, 400, 300, 1), "2019-07-03 10:00:00")),
    ]);
    p.read();
    let (one, two, three) = ("2019/2019-07/IMG_0001.jpg".to_string(), "2019/2019-07/IMG_0002.jpg".to_string(), "2019/2019-07/IMG_0003.jpg".to_string());
    assert_eq!(p.waits().len(), 3);
    let mut past = Pasts::default();
    // Its small copy goes along.
    let key = |f: &Path| { let m = fs::metadata(f).unwrap(); format!("{}.jpg", thumb_key(&text(f), m.len(), crate::library::mtime(&m))) };
    fs::create_dir_all(&p.d.small).unwrap();
    fs::write(p.d.small.join(key(&p.d.wait.join(&one))), "small").unwrap();
    // Keep: both halves of a live photo, beside the one that has the name already, with the day as the time and in an album.
    let went = p.do_it(&mut past, |d, b, u| moves::keep(d, b, u, std::slice::from_ref(&one), "Sea")).unwrap();
    assert_eq!((went.n, went.left.as_str()), (1, ""));
    assert_eq!(tree(&p.d.home.photos), ["2019/2019-07/IMG_0001 (2).jpg", "2019/2019-07/IMG_0001 (2).mov", "2019/2019-07/IMG_0001.jpg"]);
    let kept = p.d.home.photos.join("2019/2019-07/IMG_0001 (2).jpg");
    assert_eq!((time_of(&kept), p.d.home.thumbs.join(key(&kept)).is_file()), ("2019-07-01 10:00:00".into(), true));
    assert_eq!(crate::albums::list_in(&p.d.home.albums)[0].items, ["2019/2019-07/IMG_0001 (2).jpg", "2019/2019-07/IMG_0001 (2).mov"]);
    // Delete: the bin of this computer, and nothing in OneDrive.
    let gone = p.do_it(&mut past, |d, b, u| moves::delete(d, b, u, std::slice::from_ref(&two))).unwrap();
    assert!(tree(&p.d.wait.join("_trash")).iter().any(|f| f.ends_with("2019/2019-07/IMG_0002.jpg")) && !p.d.home.photos.ancestors().nth(1).unwrap().join("_trash").exists());
    assert_eq!(crate::recycle::list_in(&p.d.wait).len(), 1);
    // Hide: straight behind the PIN, and no list here says its name.
    fs::write(p.d.small.join(key(&p.d.wait.join(&three))), "small").unwrap();
    let hid = p.do_it(&mut past, |d, b, u| moves::hide(d, b, u, std::slice::from_ref(&three))).unwrap();
    assert!(p.d.home.private().join(&three).is_file() && p.waits().is_empty() && !fs::read_to_string(p.d.wait.join("review.jsonl")).unwrap().contains("IMG_0003"));
    assert!(tree(&p.d.small).is_empty(), "no small copy of it stays");
    // Gone from here, and the same zip under another name does not bring them back.
    p.zip(2, &[(&y("IMG_0003.jpg"), &dated(&jpeg(3, 400, 300, 1), "2019-07-03 10:00:00")), (&y("again.jpg"), &dated(&jpeg(2, 400, 300, 1), "2019-07-02 10:00:00"))]);
    p.read();
    assert!(p.waits().is_empty(), "{:?}", p.waits());
    // Undo of each, in another order.
    for n in [gone.undo, went.undo, hid.undo] { assert_eq!(p.back(&mut past, n), Ok(Undone::default())); }
    assert_eq!(p.waits(), ["2019/2019-07/IMG_0001.jpg + 2019/2019-07/IMG_0001.mov", "2019/2019-07/IMG_0002.jpg", "2019/2019-07/IMG_0003.jpg"]);
    assert!(tree(&p.d.home.photos) == ["2019/2019-07/IMG_0001.jpg"] && crate::albums::list_in(&p.d.home.albums)[0].items.is_empty());
    assert!(p.back(&mut past, gone.undo).is_err(), "only once");
    // A path that leads elsewhere, or one that is not known, moves nothing.
    for no in ["../../OneDrive/Photos/2019/2019-07/IMG_0001.jpg", "_trash/manifest.md", "review.jsonl", "2019/2019-07/nobody.jpg"] {
        assert!(p.do_it(&mut past, |d, b, u| moves::delete(d, b, u, &[no.into()])).is_err() && p.do_it(&mut past, |d, b, u| moves::keep(d, b, u, &[no.into()], "")).is_err(), "{no}");
    }
    fs::remove_dir_all(p.d.zips.ancestors().nth(2).unwrap()).unwrap();
}

#[test]
fn shots_of_one_moment_are_one_pile() {
    let p = Place::new("piles");
    let y = |n: &str| format!("{YEAR}/{n}");
    let shot = |seed, blur, s| dated(&jpeg(seed, 800, 600, blur), &format!("2019-07-01 10:00:{s:02}"));
    p.zip(1, &[(&y("IMG_1.jpg"), &shot(1, 4, 0)), (&y("IMG_2.jpg"), &shot(1, 1, 3)), (&y("IMG_3.jpg"), &shot(2, 1, 4)), (&y("IMG_4.jpg"), &shot(1, 2, 6)), (&y("IMG_5.jpg"), &shot(1, 1, 40)), (&y("IMG_5-edited.jpg"), &shot(3, 1, 41)), (&y("Screenshot_1.png"), &shot(4, 1, 50))]);
    p.read();
    let items = list_of(&lock(&p.book), &HashMap::new());
    let say: Vec<(String, usize, bool)> = items.iter().map(|i| (i.rel.rsplit('/').next().unwrap().to_string(), i.pile, i.shot)).collect();
    let pile = |n: &str| say.iter().find(|x| x.0 == n).unwrap().1;
    assert!(pile("IMG_1.jpg") > 0 && pile("IMG_1.jpg") == pile("IMG_2.jpg") && pile("IMG_2.jpg") == pile("IMG_4.jpg") && pile("IMG_3.jpg") == 0 && pile("IMG_5.jpg") == pile("IMG_5-edited.jpg") && pile("IMG_5.jpg") != pile("IMG_2.jpg"), "{say:?}");
    let first = say.iter().position(|x| x.1 == pile("IMG_1.jpg")).unwrap();
    assert_eq!([&say[first].0, &say[first + 1].0, &say[first + 2].0], ["IMG_2.jpg", "IMG_4.jpg", "IMG_1.jpg"], "the sharpest first, all together");
    assert_eq!(say.iter().filter(|x| x.2).count(), 1);
    fs::remove_dir_all(p.d.zips.ancestors().nth(2).unwrap()).unwrap();
}

#[test]
fn forty_thousand_are_listed_in_a_moment() {
    let mut b = Book::default();
    let day = at("2010-01-01 10:00:00");
    for i in 0..40_000i64 {
        let look = prints::Look { print: Some((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)), w: 4000, h: 3000, sharp: (i % 97) as u32 };
        b.know(Line::Thing(Thing { rel: format!("2010/2010-01/{i}.jpg"), film: String::new(), from: i.to_string(), at: day + i * 7, dated: true, look, twin: None, parts: vec![] }));
    }
    let began = std::time::Instant::now();
    assert_eq!(list_of(&b, &HashMap::new()).len(), 40_000);
    println!("40,000 in {:?}", began.elapsed());
    assert!(began.elapsed() < Duration::from_secs(10), "{:?}", began.elapsed());
}

#[test]
fn marking_does_not_hold_the_book_for_long() {
    let mut b = Book::default();
    for i in 0..30_000u64 { b.know(Line::Thing(Thing { rel: format!("2010/2010-01/{i}.jpg"), film: String::new(), from: i.to_string(), at: 1, dated: true, look: prints::Look { print: Some(i.wrapping_mul(0x9E37_79B9_7F4A_7C15)), w: 4000, h: 3000, sharp: 1 }, twin: None, parts: vec![] })); }
    let (b, c) = (Mutex::new(b), Clip { game: String::new(), name: "a".into(), path: "x/a.jpg".into(), size: 1, mtime: 1, key: String::new(), thumb: String::new(), cloud: true, named: String::new(), small: false });
    let began = std::time::Instant::now();
    for i in 0..100u64 { read::marks(&b, &c, &prints::Look { print: Some(!i.wrapping_mul(0x5851_F42D_4C95_7F2D)), w: 4000, h: 3000, sharp: 1 }, Path::new("x")).unwrap(); }
    println!("{:?} for each picture of the library", began.elapsed() / 100);
    assert!(began.elapsed() < Duration::from_secs(5), "{:?}", began.elapsed());
}

#[test]
fn a_test_window_never_sees_the_real_downloads() {
    let of = |p: &str, l: &str| { let (d, copy) = home_of(p, l); (text(&d), copy) };
    assert_eq!(of(r"C:\Users\me", r"C:\Users\ME\AppData\Local"), (r"C:/Users/me".into(), false));
    assert_eq!(of(r"C:\Users\me", r"C:\Users\me\AppData\Local\"), (r"C:/Users/me".into(), false));
    assert_eq!(of(r"C:\Users\me", r"C:\Users\me\AppData\Local\Temp\life-os-e2e-1\local"), (r"C:/Users/me/AppData/Local/Temp/life-os-e2e-1/home".into(), true), "the temp folder lies inside the user's own");
    assert_eq!(of(r"C:\Users\me", r"D:\copy\local"), (r"D:/copy/home".into(), true));
}

#[test]
fn the_camera_roll_brings_only_what_is_new() {
    let p = Place::new("roll");
    let put = |f: &str, day: &str, b: &[u8]| { let f = p.d.roll.with_file_name(f); fs::create_dir_all(f.parent().unwrap()).unwrap(); fs::write(&f, b).unwrap(); age(&f, day); };
    let (mine, binned, hidden, both) = (jpeg(1, 800, 600, 1), jpeg(2, 800, 600, 1), jpeg(3, 800, 600, 1), jpeg(4, 800, 600, 1));
    p.library("2026/2026-10/IMG_0001 (2).jpg", "2026-10-01 10:00:00", &mine);
    p.library("_private/2026/2026-10/IMG_0003.jpg", "2026-10-03 10:00:00", &hidden);
    put("_trash/2026-12-20/02_Files/Pictures/Photos/2026/2026-10/IMG_0002.jpg", "2026-10-02 10:00:00", &binned);
    // Their times are other ones than in Photos.
    put("Camera Roll/2026/10/IMG_0001.jpg", "2026-11-11 10:00:00", &mine);
    put("Camera Roll/2026/10/IMG_0002.jpg", "2026-11-11 10:00:00", &binned);
    put("Camera Roll/2026/10/IMG_0003.jpg", "2026-11-11 10:00:00", &hidden);
    put("Camera Roll/2026/10/IMG_20261004_101112.jpg", "2026-11-11 10:00:00", &jpeg(5, 800, 600, 1));
    put("Camera Roll/Phone Screenshots/Screenshot_20261005-101112.png", "2026-11-11 10:00:00", &jpeg(6, 400, 900, 1));
    put("Camera Roll/from google.jpg", "2026-11-11 10:00:00", &both);
    put("Camera Roll/desktop.ini", "2026-11-11 10:00:00", b"x");
    p.zip(1, &[(&format!("{YEAR}/IMG_9.jpg"), &both), (&format!("{YEAR}/IMG_9.jpg.json"), &fact("2019-07-02 11:12:13"))]);
    let roll = tree(&p.d.roll);
    let left = |p: &Place| { let b = lock(&p.book); read::rolled(&p.d.roll).iter().filter(|f| !b.is_done(&f.id())).count() };
    assert_eq!((left(&p), p.read(), left(&p)), (6, End::Done, 0));
    assert_eq!(p.waits(), ["2019/2019-07/IMG_9.jpg", "2026/2026-10/IMG_20261004_101112.jpg", "2026/2026-10/Screenshot_20261005-101112.png"]);
    assert!(tree(&p.d.roll) == roll && time_of(&p.d.roll.join("2026/10/IMG_20261004_101112.jpg")) == "2026-11-11 10:00:00", "the originals stay as they are");
    // The bin is empty now, and the one he deleted still does not come. The same picture in a later zip is known.
    fs::remove_dir_all(&p.d.trash).unwrap();
    let p = p.again();
    p.zip(2, &[(&format!("{YEAR}/other.jpg"), &jpeg(5, 800, 600, 1))]);
    assert_eq!((left(&p), p.read(), p.waits().len()), (0, End::Done, 3));
    p.end();
}

#[test]
fn a_zip_is_read_with_few_bytes() {
    use std::io::{Cursor, Read, Seek, SeekFrom};
    struct Counts(Cursor<Vec<u8>>, std::rc::Rc<std::cell::Cell<usize>>);
    impl Read for Counts { fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> { let n = self.0.read(b)?; self.1.set(self.1.get() + n); Ok(n) } }
    impl Seek for Counts { fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> { self.0.seek(to) } }
    let all: Vec<u8> = (0..4_000_000u32).map(|n| (n % 251) as u8).collect();
    let read = std::rc::Rc::new(std::cell::Cell::new(0));
    let mut r = read::Calm::new(Counts(Cursor::new(all.clone()), read.clone())).unwrap();
    // Forty small notes, each far from the last one, and each read in two bits with a small jump between them.
    for n in 0..40u64 {
        let (at, mut b) = (n * 90_000, [0; 30]);
        r.seek(SeekFrom::Start(at)).unwrap(); r.read_exact(&mut b).unwrap();
        assert_eq!(b, all[at as usize..][..30]);
        r.seek(SeekFrom::Current(500)).unwrap(); r.read_exact(&mut b).unwrap();
        assert_eq!(b, all[at as usize + 530..][..30]);
    }
    assert!(read.get() <= 40 * (8 << 10), "{} bytes for forty notes", read.get());
    // A film is read whole and once, and the end is the end.
    read.set(0);
    let mut b = vec![];
    r.seek(SeekFrom::End(-3_000_000)).unwrap(); r.read_to_end(&mut b).unwrap();
    assert!(b == all[1_000_000..] && read.get() == 3_000_000, "{} bytes for the film", read.get());
    assert_eq!((r.seek(SeekFrom::End(5)).unwrap(), r.read(&mut [0; 9]).unwrap(), r.seek(SeekFrom::Current(-9_000_000)).is_err()), (4_000_005, 0, true));
}

/// The picture `jpeg(seed, 1600, 1200, 4)`, as an app that makes photos smaller would have saved it.
fn tiny(seed: u32) -> Vec<u8> {
    let f = std::env::temp_dir().join(format!("life-os-tiny-{}-{seed}-{:?}.jpg", std::process::id(), std::thread::current().id()));
    fs::write(&f, jpeg(seed, 1600, 1200, 4)).unwrap();
    let b = small(&f, 400).unwrap();
    fs::remove_file(f).unwrap();
    b
}

#[test]
fn a_better_one_takes_the_place_of_the_old_one() {
    let p = Place::new("swap");
    let y = |n: &str| format!("{YEAR}/{n}");
    // The same picture, another one that only has its name and second, one with a film, one whose old file is held open, and a film with a photo of its name.
    p.library("2019/2019-07/IMG_0001.jpg", "2019-07-01 10:00:00", &tiny(1));
    p.library("2019/2019-07/IMG_0002.jpg", "2019-07-02 10:00:00", &tiny(2));
    p.library("2019/2019-07/IMG_0003.jpg", "2019-07-03 10:00:00", &tiny(3));
    p.library("2019/2019-07/IMG_0004.jpg", "2019-07-04 10:00:00", &tiny(4));
    p.library("2019/2019-07/IMG_0005.jpg", "2019-07-05 10:00:00", &tiny(5));
    let photo = |n: &str| p.d.home.photos.join("2019/2019-07").join(n);
    let old: Vec<Vec<u8>> = (1..5).map(|n| fs::read(photo(&format!("IMG_000{n}.jpg"))).unwrap()).collect();
    crate::albums::add_in(&p.d.home.albums, "Sea", &["2019/2019-07/IMG_0004.jpg".into(), "2019/2019-07/IMG_0001.jpg".into()]).unwrap();
    let album = || fs::read_to_string(p.d.home.albums.join("Sea.md")).unwrap();
    let was = album();
    p.zip(1, &[
        (&y("IMG_0001.jpg"), &dated(&jpeg(1, 1600, 1200, 4), "2019-07-01 10:00:00")),
        (&y("IMG_0002.jpg"), &dated(&jpeg(2, 1600, 1200, 4), "2019-07-02 10:00:00")),
        (&y("IMG_0003.jpg"), &dated(&jpeg(3, 1600, 1200, 4), "2019-07-03 10:00:00")), (&y("IMG_0003.MOV"), &film_of("live")),
        (&y("IMG_0004.jpg"), &dated(&jpeg(4, 1600, 1200, 4), "2019-07-04 10:00:00")),
        (&y("IMG_0005.mp4"), &film_of("a film")), (&y("IMG_0005.mp4.json"), &fact("2019-07-05 10:00:00")),
    ]);
    p.read();
    let rel = |n: u32| format!("2019/2019-07/IMG_000{n}.jpg");
    let all: Vec<String> = (1..5).map(rel).collect();
    assert_eq!(p.waits()[..2], [format!("{0} = {0} sure larger", rel(1)), format!("{0} = {0} sure larger", rel(2))]);
    let (n, before, after) = swap::sizes(&p.d, &lock(&p.book));
    assert!(n == 4 && before == old.iter().map(|b| b.len() as u64).sum::<u64>() && after > before);
    // He gave the second one another colour since: the print is the same, and it is his work.
    let mut other = prints::tests::scene(2, 400, 300, 1);
    for px in other.chunks_exact_mut(3) { px[0] = px[0].saturating_sub(70); }
    fs::write(photo("IMG_0002.jpg"), prints::with_com(|| crate::pc::bin::jpeg(&other, 400, 300).unwrap())).unwrap();
    let own = fs::read(photo("IMG_0002.jpg")).unwrap();
    let mut past = Pasts::default();
    let things = moves::things(&lock(&p.book), &all).unwrap();
    let looked = swap::compare(&p.d, &things, false);
    use std::os::windows::fs::OpenOptionsExt;
    let held = fs::OpenOptions::new().read(true).share_mode(1).open(photo("IMG_0004.jpg")).unwrap();
    let went = swap::replace(&p.d, &mut lock(&p.book), &mut past, looked).unwrap();
    drop(held);
    assert_eq!((went.went.n, went.doubt, went.went.left.as_str()), (2, 1, "1 of 4 stayed here. Another program has it open."));
    // Name, day and album stay, the film of the live photo came along, and the old ones wait in the bin of OneDrive.
    assert_eq!(tree(&p.d.home.photos), ["2019/2019-07/IMG_0001.jpg", "2019/2019-07/IMG_0002.jpg", "2019/2019-07/IMG_0003.jpg", "2019/2019-07/IMG_0003.mov", "2019/2019-07/IMG_0004.jpg", "2019/2019-07/IMG_0005.jpg"]);
    assert_eq!((prints::size_of(&photo("IMG_0001.jpg")), time_of(&photo("IMG_0001.jpg")), album() == was), (Some((1600, 1200)), "2019-07-01 10:00:00".into(), true));
    assert!(fs::read(photo("IMG_0002.jpg")).unwrap() == own && fs::read(photo("IMG_0004.jpg")).unwrap() == old[3]);
    assert_eq!(tree(&p.d.trash).iter().filter(|f| f.ends_with(".jpg")).count(), 2);
    // The one in doubt waits on the wall now, also after a restart. The film of the photo's name waits as it did.
    let on_wall = |p: &Place| p.waits().iter().filter(|w| !w.contains("sure")).cloned().collect::<Vec<_>>();
    assert_eq!(on_wall(&p), [format!("{0} = {0} larger", rel(2)), "2019/2019-07/IMG_0005.mp4".to_string()]);
    let p = p.again();
    assert_eq!(on_wall(&p).len(), 2);
    // Side by side he may say so himself.
    let two = moves::things(&lock(&p.book), &[rel(2)]).unwrap();
    let mine = swap::replace(&p.d, &mut lock(&p.book), &mut past, swap::compare(&p.d, &two, true)).unwrap();
    assert_eq!((mine.went.n, mine.doubt, p.waits().len()), (1, 0, 2));
    // Undo of both: every file is what it was, and the new ones wait again.
    for n in [mine.went.undo, went.went.undo] { assert_eq!(p.back(&mut past, n), Ok(Undone::default())); }
    let photo = |n: u32| fs::read(p.d.home.photos.join(rel(n))).unwrap();
    assert!(photo(1) == old[0] && photo(2) == own && photo(3) == old[2] && p.waits().len() == 5);
    assert!(!p.d.home.photos.join("2019/2019-07/IMG_0003.mov").exists() && fs::read_to_string(p.d.home.albums.join("Sea.md")).unwrap() == was);
    p.end();
}

#[test]
fn a_better_one_of_another_kind_keeps_its_albums() {
    let p = Place::new("swap-kind");
    p.library("2019/2019-07/My beach.png", "2019-07-01 10:00:00", &tiny(1));
    let (old, rel) = ("2019/2019-07/My beach.png".to_string(), "2019/2019-07/IMG_0001.jpg".to_string());
    crate::albums::add_in(&p.d.home.albums, "Sea", std::slice::from_ref(&old)).unwrap();
    p.zip(1, &[(&format!("{YEAR}/IMG_0001.jpg"), &dated(&jpeg(1, 1600, 1200, 4), "2019-07-01 10:00:00"))]);
    p.read();
    assert_eq!(p.waits(), [format!("{rel} = {old} larger")], "another name: it only may be the same");
    let mut past = Pasts::default();
    let go = |past: &mut Pasts, seen| { let t = moves::things(&lock(&p.book), std::slice::from_ref(&rel)).unwrap(); swap::replace(&p.d, &mut lock(&p.book), past, swap::compare(&p.d, &t, seen)).unwrap() };
    assert_eq!((go(&mut past, false).went.n, p.waits().len()), (0, 1), "never by itself");
    let went = go(&mut past, true);
    let items = || crate::albums::list_in(&p.d.home.albums)[0].items.clone();
    assert_eq!((tree(&p.d.home.photos), items()), (vec!["2019/2019-07/My beach.jpg".to_string()], vec!["2019/2019-07/My beach.jpg".to_string()]));
    assert_eq!(p.back(&mut past, went.went.undo), Ok(Undone::default()));
    assert_eq!((tree(&p.d.home.photos), items(), p.waits().len()), (vec![old.clone()], vec![old.clone()], 1));
    p.end();
}

#[test]
fn a_small_copy_of_a_screenshot_is_quick() {
    let d = std::env::temp_dir().join(format!("life-os-small-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    let f = d.join("a.jpg");
    fs::write(&f, jpeg(1, 2880, 1800, 1)).unwrap();
    let began = std::time::Instant::now();
    let b = small(&f, 640).unwrap();
    println!("small copy: {:?}", began.elapsed());
    assert_eq!(crate::photos::jpeg_size(&b), Some((640, 400)));
    fs::write(&f, "no picture").unwrap();
    assert!(small(&f, 640).is_none());
    fs::remove_dir_all(d).unwrap();
}
