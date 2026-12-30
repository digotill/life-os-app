//! From made-up zips to an empty review, on real files in a folder of its own.

use super::book::{Line, Thing};
use super::prints::tests::jpeg;
use super::read::SPARE;
use super::*;
use chrono::{Local, NaiveDateTime, TimeZone};
use std::collections::HashSet;
use std::io::Write;
use zip::write::SimpleFileOptions;

const YEAR: &str = "Takeout/Google Photos/Photos from 2019";

struct Place { d: Dirs, book: Mutex<Book>, prints: Mutex<Prints> }

impl Place {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("life-os-review-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let home = Home { photos: d.join("OneDrive/Photos"), clips: d.join("Clips"), shots: d.join("Shots"), others: vec![], albums: d.join("OneDrive/albums"), thumbs: d.join("LifeOSDesktop/thumbs") };
        let dirs = Dirs { phone: true, wait: d.join("me").join(FOLDER), zips: d.join("me/Downloads"), roll: d.join("OneDrive/Camera Roll"), trash: d.join("OneDrive/_trash"), small: d.join("LifeOSDesktop/review"), prints: d.join("LifeOSDesktop/photo-prints.json"), home };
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
    fn add_with(&self, run: &str, most: usize, room: u64, go: &dyn Fn() -> bool) -> Added { Move { d: &self.d, book: &self.book, go, tell: &|_| {}, rest: &|_| {} }.all(run, None, most, room) }
    fn add(&self, run: &str) -> Added { self.add_with(run, usize::MAX, u64::MAX, &|| true) }
    /// Things that wait again, and those that stayed.
    fn back(&self, run: &str) -> (usize, usize) { Move { d: &self.d, book: &self.book, go: &|| true, tell: &|_| {}, rest: &|_| {} }.back(run) }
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
    assert_eq!((s.waiting, s.have, s.twice), (5, 3, 0));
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
    fs::rename(p.d.zips.join("away.jpg"), &pic).unwrap();
    lock(&p.book).look();
    assert_eq!(p.waits(), ["2019/2019-07/IMG_0001.mp4", "2019/2019-07/IMG_0003.jpg + 2019/2019-07/IMG_0003.mp4"]);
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
    let days = |p: &Place| { let mut v: Vec<(String, String, bool)> = lock(&p.book).waiting().map(|i| (i.rel.clone(), Local.timestamp_opt(i.at, 0).unwrap().format("%Y-%m-%d").to_string(), i.dated)).collect(); v.sort(); v };
    let want = [("2012/2012-03/IMG_0001.jpg", "2012-03-04"), ("2019/2019-07/IMG_0001.jpg", "2019-07-01"), ("No date/IMG_0002.jpg", "2019-08-02")].map(|(r, d)| (r.to_string(), d.to_string(), true));
    assert_eq!(days(&p), want);
    let p = p.again();
    assert_eq!(days(&p), want, "also after a restart");
    assert_eq!((p.add("a").n, tree(&p.d.home.photos), time_of(&p.d.home.photos.join("2019/2019-08/IMG_0002.jpg")).as_str()), (3, ["2012/2012-03/IMG_0001.jpg", "2019/2019-07/IMG_0001.jpg", "2019/2019-08/IMG_0002.jpg"].map(String::from).to_vec(), "2019-08-02 10:00:00"));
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
fn a_live_photo_that_is_held_stays_whole() {
    use std::os::windows::fs::OpenOptionsExt;
    let p = Place::new("held");
    let y = |n: &str| format!("{YEAR}/{n}");
    p.zip(1, &[(&y("IMG_0001.jpg"), &dated(&jpeg(1, 400, 300, 1), "2019-07-01 10:00:00")), (&y("IMG_0001.MOV"), &film_of("live")), (&y("IMG_0002.jpg"), &dated(&jpeg(2, 400, 300, 1), "2019-07-02 10:00:00"))]);
    p.read();
    let all = p.waits();
    let hold = |f: PathBuf| fs::OpenOptions::new().read(true).share_mode(1).open(f).unwrap(); // others may read it, and not move it
    let held = hold(p.d.wait.join("2019/2019-07/IMG_0001.mov"));
    let went = p.add("a");
    assert_eq!((went.n, went.stayed, went.why.as_str(), p.waits()), (1, 1, "Another program has it open", vec![all[0].clone()]));
    assert_eq!(tree(&p.d.home.photos), ["2019/2019-07/IMG_0002.jpg"], "its picture came back");
    drop(held);
    assert_eq!((p.add("b").n, p.waits().len(), tree(&p.d.home.photos).len()), (1, 0, 3));
    // Taken back while one is open: that one stays, and comes the next time. What he threw out since does not hold the others.
    let held = hold(p.d.home.photos.join("2019/2019-07/IMG_0002.jpg"));
    assert_eq!((p.back(""), p.waits()), ((1, 1), all[..1].to_vec()));
    drop(held);
    assert_eq!((p.back(""), p.waits()), ((1, 0), all.clone()));
    assert_eq!((p.back(""), p.add("c").n), ((0, 0), 2));
    fs::remove_file(p.d.home.photos.join("2019/2019-07/IMG_0002.jpg")).unwrap();
    assert_eq!((p.back("c"), p.waits()), ((1, 1), all[..1].to_vec()));
    p.end();
}

#[test]
fn old_small_copies_go() {
    let p = Place::new("copies");
    fs::create_dir_all(&p.d.small).unwrap();
    for n in ["0123456789abcdef-full.jpg", "0123456789abcde0.jpg", "0123456789abcde1.jpg"] { fs::write(p.d.small.join(n), "x").unwrap(); }
    for n in ["0123456789abcdef-full.jpg", "0123456789abcde0.jpg"] { age(&p.d.small.join(n), "2020-01-01 10:00:00"); }
    moves::sweep(&p.d.small, &HashSet::from(["0123456789abcde0"]));
    assert_eq!(tree(&p.d.small), ["0123456789abcde0.jpg", "0123456789abcde1.jpg"]);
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
fn all_goes_into_photos_and_back() {
    let p = Place::new("moves");
    let y = |n: &str| format!("{YEAR}/{n}");
    p.library("2019/2019-07/IMG_0001.jpg", "2019-07-20 10:00:00", b"\xFF\xD8\xFF another one with this name");
    p.zip(1, &[
        (&y("IMG_0001.jpg"), &dated(&jpeg(1, 400, 300, 1), "2019-07-01 10:00:00")), (&y("IMG_0001.MOV"), &film_of("live")),
        (&y("IMG_0002.jpg"), &dated(&jpeg(2, 400, 300, 1), "2019-07-02 10:00:00")), (&y("IMG_0003.jpg"), &dated(&jpeg(3, 400, 300, 1), "2019-08-03 10:00:00")),
    ]);
    p.read();
    let all = p.waits();
    // Its small copy goes along.
    let key = |f: &Path| { let m = fs::metadata(f).unwrap(); format!("{}.jpg", thumb_key(&text(f), m.len(), crate::library::mtime(&m))) };
    fs::create_dir_all(&p.d.small).unwrap();
    fs::write(p.d.small.join(key(&p.d.wait.join("2019/2019-07/IMG_0001.jpg"))), "small").unwrap();
    // A small part first, the newest. Then a stop, and the rest after a restart: both halves of a live photo, beside the one that has the name.
    let first = p.add_with("a", 1, u64::MAX, &|| true);
    assert_eq!((first.n, first.stayed, first.bytes > 0, tree(&p.d.home.photos)), (1, 0, true, ["2019/2019-07/IMG_0001.jpg", "2019/2019-08/IMG_0003.jpg"].map(String::from).to_vec()));
    assert_eq!((p.add_with("b", 9, u64::MAX, &|| false).n, p.add_with("b", 9, 0, &|| true).n, p.waits().len()), (0, 0, 2));
    let p = p.again();
    assert_eq!((p.add("b").n, p.waits().len()), (2, 0));
    assert_eq!(tree(&p.d.home.photos), ["2019/2019-07/IMG_0001 (2).jpg", "2019/2019-07/IMG_0001 (2).mov", "2019/2019-07/IMG_0001.jpg", "2019/2019-07/IMG_0002.jpg", "2019/2019-08/IMG_0003.jpg"]);
    let kept = p.d.home.photos.join("2019/2019-07/IMG_0001 (2).jpg");
    assert_eq!((time_of(&kept), p.d.home.thumbs.join(key(&kept)).is_file()), ("2019-07-01 10:00:00".into(), true));
    assert_eq!((all::came(&p.d).len(), all::last(&p.d)), (3, Ok("b".into())));
    // The same zip under another name does not bring them again.
    p.zip(2, &[(&y("IMG_0003.jpg"), &dated(&jpeg(3, 400, 300, 1), "2019-08-03 10:00:00"))]);
    p.read();
    assert!(p.waits().is_empty(), "{:?}", p.waits());
    // Back: one run, then all, after a restart too. A line that the power cut off holds nothing.
    fs::OpenOptions::new().append(true).open(p.d.wait.join("added.jsonl")).unwrap().write_all(b"{\"is\":\"in").unwrap();
    let p = p.again();
    assert_eq!((p.back("a"), p.waits().len(), p.back(""), p.waits()), ((1, 0), 1, (2, 0), all));
    assert_eq!(tree(&p.d.home.photos), ["2019/2019-07/IMG_0001.jpg"]);
    p.end();
}

/// He edited one since, a live photo, and one that took the place of a smaller one: those stay, with their halves and the old one in the bin.
#[test]
fn what_he_edited_since_is_not_taken_back() {
    let p = Place::new("edited");
    let y = |n: &str| format!("{YEAR}/{n}");
    p.library("2019/2019-07/IMG_0001.jpg", "2019-07-01 10:00:00", &tiny(1));
    p.zip(1, &[
        (&y("IMG_0001.jpg"), &dated(&jpeg(1, 1600, 1200, 4), "2019-07-01 10:00:00")), (&y("IMG_0002.jpg"), &dated(&jpeg(2, 400, 300, 1), "2019-07-02 10:00:00")), (&y("IMG_0002.MOV"), &film_of("live")),
        (&y("IMG_0003.jpg"), &dated(&jpeg(3, 400, 300, 1), "2019-07-03 10:00:00")), (&y("IMG_0004.jpg"), &dated(&jpeg(4, 400, 300, 1), "2019-07-04 10:00:00")),
    ]);
    p.read();
    assert_eq!(p.add("a").better, 1);
    let photo = |n: u32| p.d.home.photos.join(format!("2019/2019-07/IMG_000{n}.jpg"));
    for n in 1..4 { fs::write(photo(n), format!("his work {n}")).unwrap(); }
    assert_eq!((p.back("a"), p.waits().len()), ((1, 3), 1));
    assert_eq!(tree(&p.d.home.photos), ["2019/2019-07/IMG_0001.jpg", "2019/2019-07/IMG_0002.jpg", "2019/2019-07/IMG_0002.mov", "2019/2019-07/IMG_0003.jpg"]);
    for n in 1..4 { assert_eq!(fs::read_to_string(photo(n)).unwrap(), format!("his work {n}")); }
    assert_eq!(tree(&p.d.trash).iter().filter(|f| f.ends_with(".jpg")).count(), 1);
    p.end();
}

/// Read in one time zone and moved in another one: the month is the one that was read.
#[test]
fn another_time_zone_does_not_change_the_month() {
    let p = Place::new("zone");
    p.zip(1, &[(&format!("{YEAR}/IMG_0001.jpg"), &dated(&jpeg(1, 400, 300, 1), "2011-12-31 23:02:00"))]);
    p.read();
    let list = p.d.wait.join("review.jsonl");
    let old = fs::read_to_string(&list).unwrap();
    let at = lock(&p.book).waiting().next().unwrap().at;
    fs::write(&list, old.replace(&format!("\"at\":{at}"), &format!("\"at\":{}", at + 3 * 3600))).unwrap();
    let p = p.again();
    assert_eq!(lock(&p.book).waiting().next().unwrap().at, at + 3 * 3600);
    assert_eq!((p.add("a").n, tree(&p.d.home.photos)), (1, vec!["2011/2011-12/IMG_0001.jpg".to_string()]));
    p.end();
}

/// The power goes between two steps. Each file lies in one place, and the next press goes on as if nothing was.
#[test]
fn a_power_cut_leaves_each_photo_in_one_place() {
    let p = Place::new("cut");
    let y = |n: &str| format!("{YEAR}/{n}");
    p.library("2019/2019-07/IMG_0001.jpg", "2019-07-01 10:00:00", &tiny(1));
    let own = fs::read(p.d.home.photos.join("2019/2019-07/IMG_0001.jpg")).unwrap();
    p.zip(1, &[(&y("IMG_0001.jpg"), &dated(&jpeg(1, 1600, 1200, 4), "2019-07-01 10:00:00")), (&y("IMG_0002.jpg"), &dated(&jpeg(2, 400, 300, 1), "2019-07-02 10:00:00")), (&y("IMG_0002.MOV"), &film_of("live"))]);
    p.read();
    let (photos, wait, lines) = (p.d.home.photos.clone(), p.d.wait.clone(), p.d.wait.join("added.jsonl"));
    let bins = |p: &Place| tree(&p.d.trash).iter().filter(|f| f.ends_with(".jpg")).count();
    let undone = |n: &str| fs::rename(photos.join("2019/2019-07").join(n), wait.join("2019/2019-07").join(n)).unwrap();
    let whole = ["2019/2019-07/IMG_0001.jpg", "2019/2019-07/IMG_0002.jpg", "2019/2019-07/IMG_0002.mov"];
    let good = |p: &Place| { assert_eq!((tree(&p.d.home.photos), p.waits().len(), bins(p)), (whole.map(String::from).to_vec(), 0, 1)); assert!(prints::size_of(&photos.join(whole[0])) == Some((1600, 1200))); };
    assert_eq!((p.add("a").better, p.waits().len()), (1, 0));
    good(&p);
    // The picture of a live photo went, its film did not.
    undone("IMG_0002.mov");
    let p = p.again();
    p.add("b");
    good(&p);
    // The old one is in the bin and the line is written, the new one did not go.
    undone("IMG_0001.jpg");
    let p = p.again();
    assert_eq!(p.add("c").better, 1);
    good(&p);
    // The same, and the line was not written either.
    undone("IMG_0001.jpg");
    let left: String = fs::read_to_string(&lines).unwrap().lines().filter(|l| !l.contains("\"swap\"")).map(|l| format!("{l}\n")).collect();
    fs::write(&lines, left).unwrap();
    let p = p.again();
    assert_eq!(p.add("d").better, 1);
    good(&p);
    // All of it back: his own photo as it was, and the three wait.
    let p = p.again();
    assert_eq!(p.back(""), (2, 0));
    assert_eq!((tree(&p.d.home.photos), bins(&p), p.waits().len()), (vec![whole[0].to_string()], 0, 2));
    assert!(fs::read(photos.join(whole[0])).unwrap() == own);
    p.end();
}

#[test]
fn the_same_file_twice_goes_once() {
    let p = Place::new("twice");
    let one = dated(&jpeg(1, 400, 300, 1), "2019-07-01 10:00:00");
    p.zip(1, &[(&format!("{YEAR}/IMG_0001.jpg"), &one)]);
    p.read();
    // As two programs that read at once would have left it.
    let mut t = lock(&p.book).waiting().next().unwrap().clone();
    fs::copy(p.d.wait.join(&t.rel), p.d.wait.join("2019/2019-07/again.jpg")).unwrap();
    t.rel = "2019/2019-07/again.jpg".into();
    lock(&p.book).add(Line::Thing(t)).unwrap();
    let p = p.again();
    let went = p.add("a");
    assert_eq!((went.n, went.twice, p.waits().len(), tree(&p.d.home.photos).len()), (1, 1, 0, 1));
    assert_eq!(crate::recycle::list_in(&p.d.wait).len(), 1);
    assert_eq!((p.back(""), p.waits().len()), ((2, 0), 2));
    p.end();
}

/// How long the move of many takes. Run by hand: `rust-test.sh thousands_go -- --ignored --nocapture`.
#[test]
#[ignore]
fn thousands_go_into_photos() {
    let p = Place::new("many");
    let n = 5000u64;
    for i in 0..n {
        let rel = format!("{0}/{0}-{1:02}/IMG_{i}.jpg", 2005 + i % 15, 1 + i % 12);
        let f = p.d.wait.join(&rel);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(&f, i.to_le_bytes().repeat(1000)).unwrap();
        lock(&p.book).add(Line::Thing(Thing { rel, film: String::new(), from: i.to_string(), at: at(&format!("{}-{:02}-03 10:00:00", 2005 + i % 15, 1 + i % 12)), dated: true, look: prints::Look::default(), twin: None, parts: vec![] })).unwrap();
    }
    let p = p.again();
    let began = std::time::Instant::now();
    assert_eq!(p.add("a").n as u64, n);
    println!("{n} went in {:?}", began.elapsed());
    let began = std::time::Instant::now();
    assert_eq!(p.back("").0 as u64, n);
    println!("and back in {:?}", began.elapsed());
    p.end();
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
    let dir = p.d.roll.clone();
    let put = |f: &str, day: &str, b: &[u8]| { let f = dir.with_file_name(f); fs::create_dir_all(f.parent().unwrap()).unwrap(); fs::write(&f, b).unwrap(); age(&f, day); };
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
    assert_eq!(p.waits(), ["2019/2019-07/IMG_9.jpg", "2026/2026-10/IMG_20261004_101112.jpg"]);
    assert!(tree(&p.d.home.shots) == ["Phone/Screenshot_20261005-101112.png"] && time_of(&p.d.home.shots.join("Phone/Screenshot_20261005-101112.png")) == "2026-10-05 10:11:12", "a screenshot of the phone goes to Screenshots");
    assert!(tree(&p.d.roll) == roll && time_of(&p.d.roll.join("2026/10/IMG_20261004_101112.jpg")) == "2026-11-11 10:00:00", "the originals stay as they are");
    // The bin is empty now, and the one he deleted still does not come. The same picture in a later zip is known.
    fs::remove_dir_all(&p.d.trash).unwrap();
    let p = p.again();
    p.zip(2, &[(&format!("{YEAR}/other.jpg"), &jpeg(5, 800, 600, 1))]);
    assert_eq!((left(&p), p.read(), p.waits().len()), (0, End::Done, 2));
    // What the phone brings later comes too, but only when it is on, and not while OneDrive still writes it.
    put("Camera Roll/2026/10/IMG_20261006_101112.jpg", "2026-11-11 10:00:00", &jpeg(7, 800, 600, 1));
    let mut last = vec![];
    assert_eq!([settled(&p.d, &p.book, &mut last), settled(&p.d, &p.book, &mut last)], [false, true]);
    let off = Place { d: Dirs { phone: false, ..p.d }, ..p };
    assert_eq!((off.read(), off.waits().len()), (End::Done, 2));
    let p = Place { d: Dirs { phone: true, ..off.d }, ..off };
    assert_eq!((p.read(), p.waits().len(), settled(&p.d, &p.book, &mut last)), (End::Done, 3, false));
    p.end();
}

#[test]
fn what_he_deleted_stays_away_after_the_bin_is_empty() {
    let p = Place::new("deleted");
    fs::create_dir_all(&p.d.roll).unwrap();
    for (i, n) in ["gone.jpg", "new.jpg"].iter().enumerate() { let f = p.d.roll.join(n); fs::write(&f, jpeg(i as u32 + 1, 800, 600, 1)).unwrap(); age(&f, "2026-10-05 10:11:12"); }
    fs::create_dir_all(p.d.trash.join("2026-12-01")).unwrap();
    fs::copy(p.d.roll.join("gone.jpg"), p.d.trash.join("2026-12-01/gone.jpg")).unwrap();
    let p = Place { d: Dirs { phone: false, ..p.d }, ..p };
    for _ in 0..2 { read::remember(&p.d, &p.book).unwrap(); }
    fs::remove_dir_all(&p.d.trash).unwrap();
    let p = p.again();
    let p = Place { d: Dirs { phone: true, ..p.d }, ..p };
    p.read();
    assert_eq!(p.waits().len(), 1, "{:?}", p.waits());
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
    p.library("2019/2019-07/IMG_0001.jpg", "2019-07-01 13:00:00", &tiny(1)); // its file has the hour of another country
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
    assert_eq!(p.waits()[..2], [format!("{0} = {0} sure larger", rel(1)), format!("{0} = {0} sure larger", rel(2))]);
    // He gave the second one another colour since: the print is the same, and it is his work.
    let mut other = prints::tests::scene(2, 400, 300, 1);
    for px in other.chunks_exact_mut(3) { px[0] = px[0].saturating_sub(70); }
    fs::write(photo("IMG_0002.jpg"), prints::with_com(|| crate::pc::bin::jpeg(&other, 400, 300).unwrap())).unwrap();
    let own = fs::read(photo("IMG_0002.jpg")).unwrap();
    use std::os::windows::fs::OpenOptionsExt;
    let held = fs::OpenOptions::new().read(true).share_mode(1).open(photo("IMG_0004.jpg")).unwrap();
    let went = p.add("a");
    drop(held);
    assert_eq!((went.n, went.better, went.stayed, p.waits().len()), (5, 2, 0, 0));
    // Name, day and album stay, the film of the live photo came along, and the old ones wait in the bin of OneDrive.
    assert_eq!(tree(&p.d.home.photos), ["2019/2019-07/IMG_0001.jpg", "2019/2019-07/IMG_0002 (2).jpg", "2019/2019-07/IMG_0002.jpg", "2019/2019-07/IMG_0003.jpg", "2019/2019-07/IMG_0003.mov", "2019/2019-07/IMG_0004 (2).jpg", "2019/2019-07/IMG_0004.jpg", "2019/2019-07/IMG_0005 (2).mp4", "2019/2019-07/IMG_0005.jpg"]);
    assert_eq!((prints::size_of(&photo("IMG_0001.jpg")), time_of(&photo("IMG_0001.jpg")), album() == was), (Some((1600, 1200)), "2019-07-01 13:00:00".into(), true));
    assert!(fs::read(photo("IMG_0002.jpg")).unwrap() == own && fs::read(photo("IMG_0004.jpg")).unwrap() == old[3]);
    assert_eq!(tree(&p.d.trash).iter().filter(|f| f.ends_with(".jpg")).count(), 2);
    // Not surely the same, or held open: they went beside it. All of it back, after a restart: every file is what it was.
    let p = p.again();
    assert_eq!(p.back("a"), (5, 0));
    let waits = lock(&p.book).waiting().find(|t| t.rel.ends_with("IMG_0001.jpg")).unwrap().rel.clone();
    assert_eq!((time_of(&p.d.wait.join(waits)), time_of(&p.d.home.photos.join(rel(1)))), ("2019-07-01 10:00:00".into(), "2019-07-01 13:00:00".into()), "each has its own time again");
    let photo = |n: u32| fs::read(p.d.home.photos.join(rel(n))).unwrap();
    assert!(photo(1) == old[0] && photo(2) == own && photo(3) == old[2] && p.waits().len() == 5);
    assert!(!p.d.home.photos.join("2019/2019-07/IMG_0003.mov").exists() && fs::read_to_string(p.d.home.albums.join("Sea.md")).unwrap() == was);
    p.end();
}

#[test]
fn an_old_one_that_went_meanwhile_does_not_mix_up_the_others() {
    let p = Place::new("swap-gone");
    let rel = |n: u32| format!("2019/2019-07/IMG_000{n}.jpg");
    for n in 1..3 { p.library(&rel(n), &format!("2019-07-0{n} 10:00:00"), &tiny(n)); }
    let two = fs::read(p.d.home.photos.join(rel(2))).unwrap();
    p.zip(1, &[
        (&format!("{YEAR}/IMG_0001.jpg"), &dated(&jpeg(1, 1600, 1200, 4), "2019-07-01 10:00:00")),
        (&format!("{YEAR}/IMG_0002.jpg"), &dated(&jpeg(2, 1600, 1200, 4), "2019-07-02 10:00:00")),
    ]);
    p.read();
    let all: Vec<Thing> = lock(&p.book).waiting().cloned().collect();
    let better = swap::compare(&p.d, &all);
    assert_eq!(better.len(), 2);
    fs::remove_file(p.d.home.photos.join(rel(1))).unwrap();
    let went = swap::replace(&p.d, &mut lock(&p.book), &better, &mut |_| Ok(()));
    let bin = |k: &str| fs::read(p.d.trash.join(k)).unwrap();
    assert_eq!((went.len(), prints::size_of(&p.d.home.photos.join(rel(2)))), (1, Some((1600, 1200))));
    assert!(bin(&went[0].kept[0]) == two && !p.d.home.photos.join(rel(1)).exists());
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
    assert_eq!(p.waits(), [format!("{rel} = {old} larger")]);
    let items = || crate::albums::list_in(&p.d.home.albums)[0].items.clone();
    assert_eq!((p.add("a").better, tree(&p.d.home.photos), items()), (1, vec!["2019/2019-07/My beach.jpg".to_string()], vec!["2019/2019-07/My beach.jpg".to_string()]));
    assert_eq!((p.back("a"), tree(&p.d.home.photos), items(), p.waits().len()), ((1, 0), vec![old.clone()], vec![old.clone()], 1));
    // With the old one out of the bin for good the new one stays: else he had none.
    p.add("b");
    fs::remove_dir_all(&p.d.trash).unwrap();
    assert_eq!((p.back("b"), tree(&p.d.home.photos).len(), p.waits().len()), ((0, 1), 1, 0));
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
