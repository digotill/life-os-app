use super::run::Work;
use super::*;
use crate::hide::Home;
use crate::photos::scan_library;
use crate::review::{made, with_com};
use std::cell::Cell;
use std::time::{Duration, SystemTime};

/// A copy of the folders: OneDrive with Photos in it, and what stands on this computer.
fn here(name: &str) -> Here {
    let d = std::env::temp_dir().join(format!("life-os-doubles-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    let od = d.join("OneDrive");
    let home = Home { photos: od.join("Photos"), clips: od.join("Clips"), shots: od.join("Shots"), others: vec![], albums: od.join("albums"), thumbs: d.join("thumbs") };
    for p in [&home.photos.join("2024/2024-03"), &home.albums, &home.thumbs, &d.join("doubles")] { fs::create_dir_all(p).unwrap(); }
    Here { dir: d.join("doubles"), home, od }
}
/// A file with a time of its own, `sec` seconds into 2024, and its small copy when it is a picture.
fn put(h: &Here, name: &str, b: &[u8], sec: u64) -> PathBuf {
    let p = h.home.photos.join("2024/2024-03").join(name);
    fs::write(&p, b).unwrap();
    fs::File::options().write(true).open(&p).unwrap().set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_710_000_000 + sec)).unwrap();
    p
}
fn look_at(h: &Here, go: &dyn Fn() -> bool) -> bool { with_com(|| Work { dir: &h.dir, thumbs: &h.home.thumbs, go, rest: &|_| () }.all(&scan_library(&h.home.photos))).unwrap() }
fn names(l: &[Item]) -> Vec<&str> { l.iter().map(|i| i.clip.path.rsplit('/').next().unwrap()).collect() }
fn seen(h: &Here) -> List { list(h, &scan_library(&h.home.photos)) }
fn pick(s: &Same) -> Pick { Pick { keep: s.items[0].clip.key.clone(), go: s.items[1..].iter().map(|i| i.clip.key.clone()).collect() } }
/// The picture with a line of facts in front, as a camera writes it: the second, and the ms when there are any.
fn shot(b: &[u8], at: &str, ms: &str) -> Vec<u8> {
    let mut t = b"II*\0\x08\0\0\0\x01\0\x69\x87\x04\0\x01\0\0\0\x1a\0\0\0\0\0\0\0".to_vec();
    t.extend(2u16.to_le_bytes());
    t.extend([0x03, 0x90, 2, 0, 20, 0, 0, 0, 56, 0, 0, 0]);
    t.extend([0x91, 0x92, 2, 0, 4, 0, 0, 0]);
    t.extend(format!("{ms:0<3}\0").as_bytes());
    t.extend([0; 4]);
    t.extend(format!("{at}\0").as_bytes());
    [&b[..2], &[0xFF, 0xE1], &((t.len() + 8) as u16).to_be_bytes(), b"Exif\0\0", &t, &b[2..]].concat()
}

#[test]
fn copies_are_one_group_with_the_best_first_and_a_burst_is_another() {
    let h = here("groups");
    let big = made(1, 1600, 1200);
    put(&h, "IMG_1.jpg", &shot(&big, "2024:03:09 16:00:00", "120"), 0);
    put(&h, "IMG_1 (2).jpg", &shot(&big, "2024:03:09 16:00:00", "120"), 0);
    put(&h, "whatsapp.jpg", &made(1, 800, 600), 60); // smaller, and it forgot its day
    // Two shots of a burst: they look the very same, only the camera knows.
    put(&h, "B1.jpg", &shot(&made(5, 900, 700), "2024:03:10 10:00:00", "100"), 90_000);
    put(&h, "B2.jpg", &shot(&made(5, 900, 700), "2024:03:10 10:00:00", "400"), 90_000);
    put(&h, "else.jpg", &made(3, 800, 600), 100);
    // Films: only to the byte.
    for (n, b) in [("a.mp4", "film one"), ("b.mp4", "film one"), ("c.mp4", "film two")] { put(&h, n, b.as_bytes(), 500); }
    // It stops in the middle and goes on where it was.
    let left = Cell::new(3);
    assert!(!look_at(&h, &|| { left.set(left.get() - 1); left.get() >= 0 }) && now(&h.dir).step == "wait");
    assert!(look_at(&h, &|| true) && now(&h.dir).step == "done");
    let l = seen(&h);
    let same: Vec<_> = l.same.iter().map(|s| (names(&s.items), s.sure)).collect();
    assert!(same.contains(&(vec!["IMG_1.jpg", "IMG_1 (2).jpg", "whatsapp.jpg"], true)), "{same:?}");
    assert!(same.contains(&(vec!["a.mp4", "b.mp4"], true)) && same.len() == 2, "{same:?}");
    assert_eq!(l.near.iter().map(|n| names(n)).collect::<Vec<_>>(), [["B1.jpg", "B2.jpg"]]);
    assert_eq!((l.same.iter().find(|s| s.items.len() == 3).unwrap().items[0].w, l.same[0].items[0].h > 0 || l.same[0].items[0].film.is_empty()), (1600, true));
    // He wants all of the burst, and then not.
    let keys: Vec<String> = l.near[0].iter().map(|i| i.clip.key.clone()).collect();
    keep(&h.dir, keys.clone(), false).unwrap();
    assert!(seen(&h).near.is_empty());
    keep(&h.dir, keys.into_iter().rev().collect(), true).unwrap();
    assert_eq!(seen(&h).near.len(), 1);
    fs::remove_dir_all(h.dir.parent().unwrap()).unwrap();
}

#[test]
fn a_clean_goes_to_the_bin_and_the_best_one_stands_in_the_albums() {
    let h = here("clean");
    let big = made(1, 1600, 1200);
    let best = put(&h, "IMG_1.jpg", &big, 0);
    let small = put(&h, "small.jpg", &made(1, 800, 600), 0);
    crate::albums::add_in(&h.home.albums, "Snow", &["2024/2024-03/small.jpg".into()]).unwrap();
    crate::albums::add_in(&h.home.albums, "Both", &["2024/2024-03/small.jpg".into(), "2024/2024-03/IMG_1.jpg".into()]).unwrap();
    assert!(look_at(&h, &|| true));
    let l = seen(&h);
    let p = pick(&l.same[0]);
    let lib = scan_library(&h.home.photos);
    let run = |p: &[Pick]| clean(&h, &lib, p, Part::Same, "2026-12-27", "10:00");
    // Never the last one: not both ways round, not itself, and not one that is in no group with it.
    assert!(run(&[Pick { keep: p.keep.clone(), go: vec![p.keep.clone()] }]).is_err() && best.is_file() && small.is_file());
    assert!(run(&[Pick { keep: p.keep.clone(), go: vec!["0123456789abcdef".into()] }]).is_err());
    let done = run(&[Pick { keep: p.keep.clone(), go: p.go.clone() }, Pick { keep: p.go[0].clone(), go: vec![p.keep.clone()] }]).unwrap();
    assert!(best.is_file() && !small.is_file());
    assert_eq!((done.n, done.kept.len(), done.stayed, done.added.clone()), (1, 1, 1, vec![("Snow".to_string(), "2024/2024-03/IMG_1.jpg".to_string())]));
    let album = |n: &str| crate::albums::list_in(&h.home.albums).into_iter().find(|a| a.name == n).unwrap().items;
    assert!(album("Snow") == ["2024/2024-03/IMG_1.jpg"] && album("Both") == ["2024/2024-03/IMG_1.jpg"]);
    assert!(seen(&h).same.is_empty(), "the group is gone at once");
    // Undo.
    let back = crate::recycle::restore_many(&h.od, &done.kept, "2026-12-27", "10:01").unwrap();
    for (k, to) in done.kept.iter().zip(&back) { crate::library::back_in_albums(&h.od, &h.home, k, &text(to.as_ref().unwrap())).unwrap(); }
    take_out(&h.home.albums, &done.added).unwrap();
    assert!(small.is_file() && album("Snow") == ["2024/2024-03/small.jpg"] && album("Both").len() == 2);
    assert_eq!(seen(&h).same.len(), 1, "and so is the group");
    // The best one was changed since: nothing goes.
    fs::write(&best, "another picture").unwrap();
    assert!(clean(&h, &scan_library(&h.home.photos), &[pick(&l.same[0])], Part::Same, "2026-12-27", "10:02").is_err() && small.is_file());
    fs::remove_dir_all(h.dir.parent().unwrap()).unwrap();
}

#[test]
fn what_only_the_other_one_has_is_never_cleaned_with_all() {
    let h = here("loses");
    put(&h, "big.jpg", &made(1, 1600, 1200), 900_000);
    put(&h, "small.jpg", &shot(&made(1, 800, 600), "2024:03:09 16:00:00", "120"), 0);
    put(&h, "L1.jpg", &made(4, 1600, 1200), 0);
    put(&h, "L2.jpg", &made(4, 800, 600), 0);
    let film = put(&h, "L2.mov", b"the moving part", 0);
    assert!(look_at(&h, &|| true));
    let l = seen(&h);
    let by = |n: &str| l.same.iter().find(|s| names(&s.items)[0] == n).map(|s| (s.sure, s.loses.as_str()));
    assert_eq!((by("big.jpg"), by("L1.jpg")), (Some((false, "day")), Some((false, "film"))));
    // By hand it can go, and its film goes with it.
    let s = l.same.iter().find(|s| s.loses == "film").unwrap();
    assert_eq!(clean(&h, &scan_library(&h.home.photos), &[pick(s)], Part::Same, "2026-12-27", "10:00").unwrap().kept.len(), 2);
    assert!(!film.is_file());
    fs::remove_dir_all(h.dir.parent().unwrap()).unwrap();
}

#[test]
fn one_file_by_two_paths_never_goes() {
    let h = here("paths");
    let one = put(&h, "a.jpg", &made(1, 800, 600), 0);
    let c = scan_library(&h.home.photos).remove(0);
    // As a link in Photos gives it: the same file, by another path and so with another key.
    let path = c.path.replace("2024-03/a.jpg", "2024-03/A.JPG");
    let m = fs::metadata(&path).unwrap();
    let two = Clip { key: thumb_key(&text(Path::new(&path)), m.len(), mtime(&m)), path, ..c.clone() };
    assert_ne!(two.key, c.key);
    save_groups(&h.dir, &Groups { same: vec![sort::Same { keys: vec![c.key.clone(), two.key.clone()], loses: String::new() }], ..Groups::default() }).unwrap();
    assert!(clean(&h, &[c.clone(), two.clone()], &[Pick { keep: c.key, go: vec![two.key] }], Part::Same, "2026-12-27", "10:00").is_err());
    assert!(one.is_file());
    fs::remove_dir_all(h.dir.parent().unwrap()).unwrap();
}

#[test]
fn an_edited_copy_and_another_film_wait_for_him() {
    let h = here("edit");
    put(&h, "a.jpg", &made(1, 1600, 1200), 0);
    put(&h, "a (edited).jpg", &made(1, 800, 600), 0);
    put(&h, "b.jpg", &made(4, 1600, 1200), 0);
    put(&h, "c.jpg", &made(4, 800, 600), 0);
    put(&h, "b.mov", b"one film", 0);
    put(&h, "c.mov", b"a film of something else", 0);
    assert!(look_at(&h, &|| true));
    let mut l: Vec<_> = seen(&h).same.iter().map(|s| (names(&s.items)[0].to_string(), s.sure, s.loses.clone())).collect();
    l.sort();
    assert_eq!(l, [("a.jpg".to_string(), false, "edit".to_string()), ("b.jpg".to_string(), false, "film".to_string())]);
    fs::remove_dir_all(h.dir.parent().unwrap()).unwrap();
}

#[test]
fn a_hidden_photo_leaves_no_trace() {
    let h = here("trace");
    put(&h, "a.jpg", &made(1, 1600, 1200), 0);
    put(&h, "b.jpg", &made(1, 800, 600), 0);
    assert!(look_at(&h, &|| true));
    let key = seen(&h).same[0].items[1].clip.key.clone();
    keep(&h.dir, seen(&h).same[0].items.iter().map(|i| i.clip.key.clone()).collect(), false).unwrap();
    forget(&h.home.thumbs, &HashSet::from([key.as_str()]));
    for f in fs::read_dir(&h.dir).unwrap().flatten() { assert!(!String::from_utf8_lossy(&fs::read(f.path()).unwrap()).contains(&key), "{:?}", f.path()); }
    assert_eq!(lines::<Seen>(&h.dir.join(LOOKS)).len(), 1);
    // A line that a power cut left half written costs only itself.
    fs::OpenOptions::new().append(true).open(h.dir.join(LOOKS)).unwrap().write_all(b"{\"k\":\"half").unwrap();
    add(&h.dir.join(LOOKS), &[Seen { k: "0000000000000001".into(), ..Seen::default() }]).unwrap();
    assert_eq!(lines::<Seen>(&h.dir.join(LOOKS)).len(), 2);
    fs::remove_dir_all(h.dir.parent().unwrap()).unwrap();
}

#[test]
fn one_shot_in_other_colours_has_its_own_list_and_its_own_press() {
    let h = here("colour");
    let grey = |seed: u32| { let mut b = crate::review::scene(seed, 1200, 900); for p in b.chunks_exact_mut(3) { let g = (u32::from(p[0]) * 29 + u32::from(p[1]) * 150 + u32::from(p[2]) * 77) >> 8; p.fill(g as u8); } with_com(|| crate::pc::bin::jpeg(&b, 1200, 900).unwrap()) };
    let day = "2024:03:09 16:00:00";
    put(&h, "a.jpg", &shot(&made(1, 1600, 1200), day, "120"), 0);
    put(&h, "a copy.jpg", &made(1, 800, 600), 60);
    put(&h, "grey.jpg", &grey(1), 90_000);
    // The next shot of a burst, made grey: the camera wrote another time.
    put(&h, "b.jpg", &shot(&made(5, 1600, 1200), day, "300"), 0);
    put(&h, "b next.jpg", &shot(&grey(5), day, "700"), 0);
    assert!(look_at(&h, &|| true));
    let is = |h: &Here| { let l = seen(h); (l.same.iter().map(|s| names(&s.items).concat()).collect::<Vec<_>>(), l.colour.iter().map(|c| names(c).concat()).collect::<Vec<_>>(), l.near.iter().map(|c| names(c).concat()).collect::<Vec<_>>()) };
    let want = (vec!["a.jpga copy.jpg".to_string()], vec!["a.jpggrey.jpg".to_string()], vec!["b.jpgb next.jpg".to_string()]);
    assert_eq!(is(&h), want);
    let l = seen(&h);
    let go = Pick { keep: l.colour[0][0].clip.key.clone(), go: vec![l.colour[0][1].clip.key.clone()] };
    assert!(clean(&h, &scan_library(&h.home.photos), &[go], Part::Same, "2026-12-28", "10:00").is_err(), "no press for all, not even by mistake");
    // In its own part it goes, and the same picture is still there twice.
    let go = Pick { keep: l.colour[0][0].clip.key.clone(), go: vec![l.colour[0][1].clip.key.clone()] };
    let done = clean(&h, &scan_library(&h.home.photos), &[go], Part::Colour, "2026-12-28", "10:00").unwrap();
    assert_eq!((done.n, seen(&h).colour.len(), seen(&h).same.len()), (1, 0, 1));
    crate::recycle::restore_many(&h.od, &done.kept, "2026-12-28", "10:01").unwrap();
    // The files of 19.7: the pairs were never asked for a filter and the groups know no such list. Only the pairs are looked at again.
    let old: Vec<String> = lines::<Pair>(&h.dir.join(PAIRS)).iter().map(|p| format!("{{\"a\":\"{}\",\"b\":\"{}\",\"is\":\"{}\"}}", p.a, p.b, if p.is == Is::Same { "same" } else { "near" })).collect();
    fs::write(h.dir.join(PAIRS), old.join("\n")).unwrap();
    fs::write(h.dir.join(GROUPS), r#"{"same":[],"near":[]}"#).unwrap();
    let looks = fs::read(h.dir.join(LOOKS)).unwrap();
    assert!(look_at(&h, &|| true));
    assert_eq!(is(&h), want);
    assert_eq!(fs::read(h.dir.join(LOOKS)).unwrap(), looks, "no photo is read again");
    let n = lines::<Pair>(&h.dir.join(PAIRS)).len();
    assert!(look_at(&h, &|| true) && lines::<Pair>(&h.dir.join(PAIRS)).len() == n, "and that only once");
    // Hidden: it leaves this list too.
    forget(&h.home.thumbs, &HashSet::from([l.colour[0][1].clip.key.as_str()]));
    assert!(seen(&h).colour.is_empty());
    fs::remove_dir_all(h.dir.parent().unwrap()).unwrap();
}

#[test]
fn of_nearly_the_same_the_best_stays_and_what_he_put_in_an_album() {
    let h = here("near");
    for (n, w, ms) in [("a.jpg", 900, "100"), ("b.jpg", 1200, "300"), ("c.jpg", 900, "500"), ("d.jpg", 900, "700")] { put(&h, n, &shot(&made(5, w, w * 3 / 4), "2024:03:10 10:00:00", ms), 0); }
    crate::albums::add_in(&h.home.albums, "Trip", &["2024/2024-03/c.jpg".into()]).unwrap();
    assert!(look_at(&h, &|| true));
    let l = seen(&h).near.remove(0);
    let stays = |l: &[Item]| l.iter().map(|i| i.stays).collect::<Vec<_>>();
    assert_eq!((names(&l), stays(&l)), (vec!["a.jpg", "b.jpg", "c.jpg", "d.jpg"], vec![false, false, true, false]), "the one in an album stands for them");
    crate::albums::take_in(&h.home.albums, "Trip", &["2024/2024-03/c.jpg".into()]).unwrap();
    let l = seen(&h).near.remove(0);
    assert_eq!(stays(&l), [false, true, false, false], "else the largest");
    let p = Pick { keep: l[1].clip.key.clone(), go: [0, 2, 3].map(|i| l[i].clip.key.clone()).to_vec() };
    let lib = scan_library(&h.home.photos);
    assert!(clean(&h, &lib, &[Pick { keep: p.keep.clone(), go: p.go.clone() }], Part::Same, "2026-12-28", "10:00").is_err());
    let done = clean(&h, &lib, &[p], Part::Near, "2026-12-28", "10:00").unwrap();
    assert_eq!((done.n, done.kept.len(), seen(&h).near.len()), (3, 3, 0));
    // A row of small steps: the far end looks like none that stays, so it stays too.
    let s = |a: u64| Seen { a, b: 1, r: 1.0, ..Seen::default() };
    let (c, v) = (&lib[0], [s(1), s(0xFF_FFFF), s(0xFFFF_FFFF_FFFF)]);
    assert_eq!(super::sort::stay(&v.iter().map(|s| (c, None, s)).collect::<Vec<_>>(), &|_| false), [true, false, true]);
    fs::remove_dir_all(h.dir.parent().unwrap()).unwrap();
}

/// How long one press for all takes: 20,000 of 40,000 files in pieces of 1,000, then Undo.
#[test]
#[ignore]
fn doubles_press_speed() {
    let h = here("press");
    let n = 40_000usize;
    // 200 months, as in a real library: Wine reads a whole folder for each file it opens.
    for i in 0..n {
        let d = h.home.photos.join(format!("{}/{}-{:02}", 2005 + i / 2 % 200 / 12, 2005 + i / 2 % 200 / 12, i / 2 % 200 % 12 + 1));
        if i < 400 { fs::create_dir_all(&d).unwrap(); }
        fs::write(d.join(format!("{i}.jpg")), format!("photo {i}")).unwrap();
    }
    let lib = scan_library(&h.home.photos);
    save_groups(&h.dir, &Groups { near: lib.chunks(2).map(|c| c.iter().map(|c| c.key.clone()).collect()).collect(), ..Groups::default() }).unwrap();
    let t = std::time::Instant::now();
    assert_eq!(seen(&h).near.len(), n / 2);
    println!("the list: {:?}", t.elapsed());
    let (t, mut kept) = (std::time::Instant::now(), vec![]);
    for c in lib.chunks(2).collect::<Vec<_>>().chunks(1000) {
        let one = std::time::Instant::now();
        kept.extend(clean(&h, &lib, &c.iter().map(|c| Pick { keep: c[0].key.clone(), go: vec![c[1].key.clone()] }).collect::<Vec<_>>(), Part::Near, "2026-12-28", "10:00").unwrap().kept);
        println!("a piece: {:?}", one.elapsed());
    }
    println!("{} went in {:?}", kept.len(), t.elapsed());
    let t = std::time::Instant::now();
    assert!(crate::recycle::restore_many(&h.od, &kept, "2026-12-28", "10:01").unwrap().iter().all(Option::is_some));
    println!("all back in {:?}", t.elapsed());
    fs::remove_dir_all(h.dir.parent().unwrap()).unwrap();
}

/// How long the look for pairs takes with very many photos. `cargo test --release doubles_speed -- --ignored --nocapture`.
#[test]
#[ignore]
fn doubles_speed() {
    let mut x = 88_172_645_463_325_252u64;
    let mut next = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
    let clip = |i: usize| Clip { named: String::new(), game: String::new(), name: String::new(), path: format!("C:/p/{i}.jpg"), size: 1000 + i as u64, mtime: i as u64 * 60_000, key: format!("{i:016x}"), thumb: String::new(), cloud: false, small: false };
    let clips: Vec<Clip> = (0..50_000).map(clip).collect();
    let mut looks: Vec<Seen> = clips.iter().map(|c| Seen { k: c.key.clone(), a: next(), b: next(), r: if next() % 3 == 0 { 0.75 } else { 1.333 }, w: 4000, h: 3000, ..Seen::default() }).collect();
    for i in 0..8_000 { looks[i + 40_000] = Seen { k: looks[i + 40_000].k.clone(), a: looks[i].a ^ 1, w: 2000, h: 1500, ..looks[i].clone() }; }
    let all: Vec<_> = clips.iter().zip(&looks).collect();
    let t = std::time::Instant::now();
    let two = super::sort::maybe(&all.iter().map(|x| (x.0, Some(x.1))).collect::<Vec<_>>(), &|| true).unwrap();
    println!("{} pairs of 50,000 in {:?}", two.len(), t.elapsed());
    let pairs: Vec<Pair> = two.iter().map(|(a, b)| Pair { a: clips[*a].key.clone(), b: clips[*b].key.clone(), is: Is::Same, asked: true }).collect();
    let t = std::time::Instant::now();
    let g = super::sort::groups(&all.iter().map(|x| (x.0, None, Some(x.1))).collect::<Vec<_>>(), &pairs);
    println!("{} groups in {:?}", g.same.len(), t.elapsed());
    assert_eq!((two.len(), g.same.len()), (8_000, 8_000));
}

#[test]
fn the_file_of_the_camera_stays_and_a_larger_one_of_its_kind_waits_for_him() {
    use super::sort::{groups, Same};
    let clip = |n: &str, kb: u64| Clip { path: format!("P/{n}"), name: n.into(), key: n.into(), size: kb * 1000, mtime: 1_710_000_000_000, ..serde_json::from_str(r#"{"game":"","name":"","path":"","size":0,"mtime":0,"key":"","thumb":"","cloud":false}"#).unwrap() };
    // name, kB, whether it knows the time of the shot
    let of = |a: (&str, u64, bool), b: (&str, u64, bool)| -> Same {
        let c = [clip(a.0, a.1), clip(b.0, b.1)];
        let s = [a, b].map(|x| Seen { k: x.0.into(), a: 7, b: 7, r: 1.33, w: 4032, h: 3024, at: if x.2 { 1_710_000_000_000 } else { 0 }, ..Seen::default() });
        groups(&[(&c[0], None, Some(&s[0])), (&c[1], None, Some(&s[1]))], &[Pair { a: a.0.into(), b: b.0.into(), is: Is::Same, asked: true }]).same.remove(0)
    };
    let is = |s: Same| (s.keys[0].clone(), s.loses);
    for jpg in [900, 3000, 9000] { assert_eq!(is(of(("a.jpg", jpg, true), ("a.heic", 2000, true))), ("a.heic".into(), String::new()), "however large the JPG is"); }
    assert_eq!(is(of(("a.heic", 1500, false), ("a.jpg", 2000, true))), ("a.jpg".into(), "first".into()), "a HEIC never goes by itself for another kind");
    assert_eq!(is(of(("a.png", 9000, false), ("a.jpg", 3000, true))), ("a.jpg".into(), String::new()));
    assert_eq!(is(of(("a.jpg", 3000, true), ("b.jpg", 2000, true))), ("a.jpg".into(), String::new()));
    assert_eq!(is(of(("a.jpg", 3000, false), ("b.jpg", 2950, true))), ("b.jpg".into(), String::new()), "about as large: the one with the time");
    assert_eq!(is(of(("a.jpg", 5000, false), ("b.jpg", 2500, true))), ("a.jpg".into(), "day".into()), "only the smaller one knows the day");
    assert_eq!(is(of(("a.jpg", 3000, false), ("b.jpg", 2500, true))), ("b.jpg".into(), "more".into()), "the time or the finer file: he looks himself");
}

/// A large library: 3,000 of them a second time and 2,000 bursts of four. Prints how long it took.
#[test]
fn a_large_library_is_sorted_and_no_photo_is_lost() {
    use super::look::{Is, Seen};
    use super::sort::{groups, maybe};
    use crate::library::Clip;
    let mut n = 7u64;
    let mut dice = move || { n ^= n << 13; n ^= n >> 7; n ^= n << 17; n };
    let (mut clips, mut seen): (Vec<Clip>, Vec<Seen>) = (vec![], vec![]);
    let mut add = |name: String, size: u64, at: u64, a: u64, b: u64, wide: bool| {
        let (w, h) = if wide { (4032, 3024) } else { (3024, 4032) };
        seen.push(Seen { k: name.clone(), a, b, r: w as f32 / h as f32, w, h, at: at as i64, fine: true, ..Default::default() });
        clips.push(Clip { game: String::new(), path: format!("P/{name}.jpg"), key: name.clone(), name, size, mtime: at, thumb: String::new(), cloud: false, named: String::new(), small: false });
    };
    for i in 0..20_000u64 { // one an hour
        let (a, b, at, size, wide) = (dice(), dice(), 1_500_000_000_000 + i * 3_600_000, 2_000_000 + i * 7, i % 3 != 0);
        add(format!("p{i}"), size, at, a, b, wide);
        if i < 3000 { add(format!("p{i} (2)"), size, at, a, b, wide); }
        else if i >= 18_000 { for k in 1..4 { add(format!("p{i} {k}"), size + 100_000_000 + k * 1_000_000 + i, at + k * 900, a ^ (1 << k), b, wide); } }
    }
    assert_eq!(clips.len(), 29_000);
    let start = std::time::Instant::now();
    let two = maybe(&clips.iter().zip(&seen).map(|(c, s)| (c, Some(s))).collect::<Vec<_>>(), &|| true).unwrap();
    let mid = start.elapsed();
    // What the closer look says: a copy is the same, a shot of a burst is near.
    let pairs: Vec<Pair> = two.iter().map(|(i, j)| (&clips[*i].key, &clips[*j].key)).map(|(a, b)| Pair { a: a.clone(), b: b.clone(), is: if a.ends_with("(2)") || b.ends_with("(2)") { Is::Same } else { Is::Near }, asked: true }).collect();
    let g = groups(&clips.iter().zip(&seen).map(|(c, s)| (c, None, Some(s))).collect::<Vec<_>>(), &pairs);
    println!("A large library: {mid:?} to find {} pairs, {:?} to make the groups", two.len(), start.elapsed() - mid);
    assert_eq!(g.same.len(), 3000);
    assert!(g.same.iter().all(|s| s.keys.len() == 2 && !s.keys[0].ends_with("(2)") && s.loses.is_empty()));
    assert_eq!((g.near.len(), g.near.iter().filter(|l| l.len() == 4).count()), (2000, 2000));
    let all: Vec<&str> = g.keys().collect();
    assert_eq!(all.iter().collect::<std::collections::HashSet<_>>().len(), all.len(), "a photo is in one group only");
}

/// Hundreds of shots of one moment: close sizes are "as good as each other", but not all along the row, and the sort of Rust stops the app over that.
#[test]
fn hundreds_of_shots_of_nearly_one_size_are_sorted() {
    let mut n = 7u64;
    let mut dice = move |m: u64| { n ^= n << 13; n ^= n >> 7; n ^= n << 17; n % m };
    for round in 0..6 {
        let l: Vec<(Clip, Seen)> = (0..510).map(|i| {
            let (name, w) = (format!("{i}.{}", ["jpg", "jpg", "heic", "png"][dice(4) as usize]), if dice(9) == 0 { 0 } else { 4000 + dice(200) as u32 });
            (Clip { game: String::new(), path: format!("P/{name}"), key: format!("{i}"), name, size: 3_000_000 + dice(900_000), mtime: i, thumb: String::new(), cloud: w == 0, named: String::new(), small: false },
             Seen { k: format!("{i}"), a: 7, b: 7, r: 1.33, w, h: w * 3 / 4, at: if dice(3) == 0 { 0 } else { 1_710_000_000_000 + i as i64 }, ..Seen::default() })
        }).collect();
        let all: Vec<_> = l.iter().map(|(c, s)| (c, None, s)).collect();
        assert_eq!(super::sort::stay(&all, &|_| false).iter().filter(|s| **s).count(), 1, "round {round}");
        let pairs: Vec<Pair> = (1..510).filter(|i| i % 60 != 0).map(|i| Pair { a: (i / 60 * 60).to_string(), b: i.to_string(), is: if round % 2 == 0 { Is::Same } else { Is::Colour }, asked: true }).collect();
        let g = super::sort::groups(&l.iter().map(|(c, s)| (c, None, Some(s))).collect::<Vec<_>>(), &pairs);
        assert!(g.keys().count() > 1);
    }
}
