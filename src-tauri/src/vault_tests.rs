use super::*;
use crate::hide::{self, tests::{all, base, home, job, until, CLIP, OTHER, PHOTO, SHOT, THINGS}, Home, Job};

/// A vault of its own for this test, with its rescue file saved in `usb`.
pub fn vault_in(dir: &Path) -> PathBuf {
    TEST.with_borrow_mut(|t| *t = (dir.join(r"local\vault.key"), None));
    assert!(unlock("7391", &|| false).unwrap());
    fs::create_dir_all(dir.join("usb")).unwrap();
    assert!(!on(), "nothing is locked before the rescue file is saved");
    let f = save_rescue(&dir.join("usb"), &[dir.join("OneDrive")], "2027-01-05").unwrap();
    assert!(on());
    f
}
/// Back to no vault, for a test that starts again.
pub fn no_vault() { TEST.with_borrow_mut(|t| *t = (std::env::temp_dir().join("life-os-none.key"), None)); }
fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("life-os-vault-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}
fn locked_home(name: &str) -> Home { let h = home(name); vault_in(&base(&h)); h }
fn round(h: &Home) -> Swept { hide::recover(h); assert!(!h.moving()); sweep(&h.private(), &|_| true, &|| true) }
/// The words of every file, a locked one opened, with its path.
fn words(h: &Home) -> Vec<(String, String)> {
    let mut v = vec![];
    all_in(&base(h), &mut v);
    let id = key().unwrap();
    v.into_iter().map(|p| { let b = fs::read(&p).unwrap(); let b = if bare(&p).is_some() { open_bytes(&id, &b).unwrap() } else { b }; (text(&p), String::from_utf8_lossy(&b).into_owned()) }).collect()
}
/// Each made-up file is there just once, whichever way it stands.
fn once(h: &Home, at: &str) {
    let w = words(h);
    for t in THINGS.iter().flat_map(|(t, s)| std::iter::once(t).chain(s.iter())).chain([&OTHER]) { assert_eq!(w.iter().filter(|x| x.1 == **t).count(), 1, "{at}: {t}\n{:#?}", w.iter().map(|x| &x.0).collect::<Vec<_>>()); }
}
fn at_least_once(h: &Home, at: &str) {
    let w = words(h);
    for t in THINGS.iter().flat_map(|(t, s)| std::iter::once(t).chain(s.iter())).chain([&OTHER]) { assert!(w.iter().any(|x| x.1 == **t), "{at}: {t} is lost"); }
}
/// The PIN opens at once while nothing is locked, before the key is ready. Once things are locked, no key is "lost".
#[test]
fn it_is_off_before_the_key_is_ready() {
    let d = tmp("ready");
    TEST.with_borrow_mut(|t| *t = (d.join("vault.key"), None));
    assert_eq!(state(true, &|| false), Lock::Off);
    unlock("7391", &|| false).unwrap();
    forget();
    assert_eq!(state(true, &|| false), Lock::Off);
    assert!(save_rescue(&d, &[], "2027-01-05").is_err() && !on(), "no rescue file without the key");
    unlock("7391", &|| false).unwrap();
    save_rescue(&d, &[], "2027-01-05").unwrap();
    assert_eq!(state(true, &|| false), Lock::On);
    forget();
    assert_eq!((state(true, &|| false), state(false, &|| false)), (Lock::Lost, Lock::On));
    no_vault();
}
/// Unhide right after the PIN: the round that the PIN starts, and another one on top, go on all the time against hides and unhides.
#[test]
fn a_round_and_an_unhide_never_meet() {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
    let h = locked_home("meet");
    let film = "clips/Halo/long.mp4";
    let bytes: Vec<u8> = (0..24_000_000u32).map(|n| (n.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
    let (file, id) = TEST.with_borrow(|t| t.clone());
    let (over, rounds) = (AtomicBool::new(false), AtomicU32::new(0));
    std::thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                TEST.with_borrow_mut(|t| *t = (file.clone(), id.clone()));
                while !over.load(Relaxed) { sweep(&h.private(), &|_| !h.moving(), &|| !over.load(Relaxed)); rounds.fetch_add(1, Relaxed); }
            });
        }
        let went = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| for n in 0..60 {
            let long = n % 20 == 0;
            if long { fs::write(h.place(film, false), &bytes).unwrap(); }
            let both = |hide| { let mut j = all(hide); if long { j.rels.insert(0, (film.into(), None)); } j };
            assert_eq!(hide::shift(&h, both(true)).unwrap().gone, both(true).rels.len(), "hide {n}");
            if n % 3 > 0 { for _ in 0..n % 7 { std::thread::sleep(std::time::Duration::from_millis(3)); } } else { while !still_open(&h.private()).is_empty() { std::thread::sleep(std::time::Duration::from_millis(2)); } }
            // Now and then a whole album comes back, with all in it.
            let (album, words) = (n % 5 == 1, format!("# Secret\n\n- {PHOTO}\n- {CLIP}\n- {SHOT}\n"));
            let (shut, open) = (h.private_albums().join("Secret.md"), h.albums.join("Secret.md"));
            if album { let _saving = saving(); album_write(&shut, &words).unwrap(); }
            let back = Job { album: album.then(|| (shut.clone(), open.clone())), ..both(false) };
            match hide::shift(&h, back) { Ok(w) => assert_eq!(w.gone, both(false).rels.len(), "unhide {n}"), Err(e) => panic!("unhide {n}: {e}") }
            for (t, sides) in THINGS { for r in std::iter::once(&t).chain(sides) { assert_eq!(fs::read(h.place(r, false)).unwrap(), r.as_bytes(), "{n}: {r}"); assert!(!taken(&h.place(r, true)), "{n}: {r} is there twice"); } }
            if album { assert!(!album_there(&shut) && fs::read_to_string(&open).unwrap() == words, "{n}: the album"); fs::remove_file(&open).unwrap(); }
            if long { assert!(fs::read(h.place(film, false)).unwrap() == bytes && !taken(&h.place(film, true)), "{n}: the film"); fs::remove_file(h.place(film, false)).unwrap(); }
        }));
        over.store(true, Relaxed);
        if let Err(e) = went { std::panic::resume_unwind(e); }
    });
    assert!(rounds.load(Relaxed) > 20, "the rounds had no turn");
    let _ = fs::remove_dir_all(base(&h));
}
fn nothing_open(h: &Home) { assert_eq!(still_open(&h.private()), Vec::<PathBuf>::new()); }

#[test]
fn every_length_opens_and_says_how_long_it_is() {
    let d = tmp("length").join("_private");
    vault_in(&d);
    for n in [0usize, 1, 65_535, 65_536, 65_537, 131_072, 3_000_001] {
        let (p, b) = (d.join(format!("{n}.jpg")), (0..n).map(|i| (i * 7 % 251) as u8).collect::<Vec<u8>>());
        fs::write(&p, &b).unwrap();
        let when = fs::metadata(&p).unwrap().modified().unwrap();
        assert!(lock(&p, &|| true, &|_| true).unwrap());
        assert!(!p.exists() && there(&p) && disk(&p) == sealed(&p));
        assert_eq!((len(&p), read(&p).unwrap() == b, fs::metadata(sealed(&p)).unwrap().modified().unwrap()), (Some(n as u64), true, when));
        if n > 70_000 {
            let (mut r, all) = open(&p).unwrap();
            let mut some = vec![0; 50_000];
            r.seek(SeekFrom::Start(40_000)).unwrap();
            r.read_exact(&mut some).unwrap();
            assert!(all == n as u64 && some == b[40_000..90_000], "a film is read from its middle");
        }
        let s = fs::read(sealed(&p)).unwrap();
        assert!(s.starts_with(b"age-encryption.org/v1\n"));
        // A changed byte at the start or the end, or a missing end, never gives a picture.
        for bad in [[&s[..s.len() - 1], &[s[s.len() - 1] ^ 1]].concat(), s[..s.len() - 1].to_vec()] { fs::write(sealed(&p), bad).unwrap(); assert!(read(&p).is_err()); }
        fs::write(sealed(&p), &s).unwrap();
        forget();
        assert_eq!(read(&p).unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(len(&p), Some(n as u64), "its length needs no PIN");
        assert!(unlock("7391", &|| true).unwrap());
    }
}

#[test]
fn a_stop_at_any_point_of_the_round_loses_nothing() {
    for shut in [false, true] {
        for n in 0.. {
            let h = locked_home("round");
            hide::shift(&h, all(true)).unwrap();
            if shut { forget(); }
            let stopped = until(n, || { round(&h); });
            assert!(unlock("7391", &|| true).unwrap());
            at_least_once(&h, &format!("stop {n}"));
            if shut { forget(); }
            round(&h);
            assert!(unlock("7391", &|| true).unwrap());
            round(&h); // what stood there twice needs the PIN
            once(&h, &format!("round {n}"));
            nothing_open(&h);
            if !stopped { assert!(n > 12); break; }
        }
    }
}

#[test]
fn a_stop_at_any_point_of_an_unhide_loses_nothing() {
    for n in 0.. {
        let h = locked_home("unhide");
        hide::shift(&h, all(true)).unwrap();
        round(&h);
        nothing_open(&h);
        let stopped = until(n, || { hide::shift(&h, all(false)).unwrap(); });
        at_least_once(&h, &format!("stop {n}"));
        round(&h);
        once(&h, &format!("unhide {n}"));
        nothing_open(&h);
        for (t, sides) in THINGS { let out = h.place(t, false).is_file(); for s in sides { assert_eq!(h.place(s, false).is_file(), out, "{n}: {s} is not beside {t}"); } }
        if !stopped { assert!([PHOTO, CLIP, SHOT].iter().all(|t| h.place(t, false).is_file()) && n > 20); break; }
    }
}

#[test]
fn hiding_needs_no_pin_and_bringing_back_does() {
    let h = locked_home("nopin");
    forget();
    hide::shift(&h, all(true)).unwrap();
    let s = round(&h);
    assert_eq!((s.done, s.left, s.why.as_str()), (7, 0, ""));
    nothing_open(&h);
    assert!(hide::shift(&h, job(false, &[PHOTO])).err().unwrap().contains("PIN"));
    assert!(!h.place(PHOTO, false).exists() && there(&h.place(PHOTO, true)));
    assert!(unlock("7391", &|| true).unwrap());
    assert_eq!(hide::shift(&h, job(false, &[PHOTO])).unwrap().gone, 1);
    assert_eq!(fs::read_to_string(h.place(PHOTO, false)).unwrap(), PHOTO);
    once(&h, "back");
}

#[test]
fn the_walls_list_locked_things_by_their_own_names() {
    let h = locked_home("names");
    hide::shift(&h, all(true)).unwrap();
    let before: Vec<String> = crate::photos::scan_library(&h.private()).into_iter().chain(crate::library::scan_clips(&h.private().join("clips"), false)).map(|c| c.path).collect();
    round(&h);
    let after: Vec<String> = crate::photos::scan_library(&h.private()).into_iter().chain(crate::library::scan_clips(&h.private().join("clips"), false)).map(|c| c.path).collect();
    assert_eq!((before.len(), &before), (2, &after));
    // A new one with a name that is taken gets a number, and both stay.
    fs::create_dir_all(h.place(PHOTO, false).parent().unwrap()).unwrap();
    fs::write(h.place(PHOTO, false), "another one").unwrap();
    hide::shift(&h, job(true, &[PHOTO])).unwrap();
    round(&h);
    assert_eq!(crate::photos::scan_library(&h.private()).len(), 2);
    once(&h, "two of one name");
    assert!(words(&h).iter().any(|w| w.1 == "another one"));
}

#[test]
fn another_file_put_there_by_hand_is_kept_beside_the_locked_one() {
    let h = locked_home("hand");
    hide::shift(&h, job(true, &[PHOTO])).unwrap();
    round(&h);
    let p = h.place(PHOTO, true);
    fs::write(&p, "by hand").unwrap();
    assert!(hide::shift(&h, job(false, &[PHOTO])).is_err(), "not the wrong one of the two");
    forget();
    assert_eq!(round(&h).left, 1, "with the PIN shut nobody can tell, so it waits");
    assert!(unlock("7391", &|| true).unwrap());
    assert_eq!(round(&h).left, 0);
    assert!(words(&h).iter().any(|w| w.1 == "by hand"));
    once(&h, "by hand");
}

/// Somebody waits at the moment the one put there by hand has got its new name: it stays open and is counted, and the next round takes it.
#[test]
fn a_round_that_lets_go_half_way_leaves_it_to_the_next() {
    use std::sync::mpsc::channel;
    let h = locked_home("lets-go");
    hide::shift(&h, job(true, &[PHOTO])).unwrap();
    round(&h);
    let p = h.place(PHOTO, true);
    fs::write(&p, "by hand").unwrap();
    let (file, asked) = (TEST.with_borrow(|t| t.0.clone()), std::cell::Cell::new(0));
    let ((come, comes), (here, waits), (end, ends)) = (channel::<()>(), channel::<()>(), channel::<()>());
    std::thread::scope(|s| {
        s.spawn(move || {
            TEST.with_borrow_mut(|t| t.0 = file);
            comes.recv().unwrap();
            let _waits = take(WAITS, 5000).unwrap();
            here.send(()).unwrap();
            let _ = ends.recv();
        });
        let may = |_: &Path| { asked.set(asked.get() + 1); if asked.get() == 2 { come.send(()).unwrap(); waits.recv().unwrap(); } true };
        assert_eq!(sweep(&h.private(), &may, &|| true).left, 1);
        end.send(()).unwrap();
    });
    let open = still_open(&h.private());
    assert!(open.len() == 1 && open[0] != p && fs::read_to_string(&open[0]).unwrap() == "by hand", "whole, beside the locked one, and counted");
    assert_eq!((round(&h).left, words(&h).iter().filter(|w| w.1 == "by hand").count()), (0, 1));
    once(&h, "lets go");
}

#[test]
fn what_undo_can_bring_back_waits_and_a_change_meanwhile_counts() {
    let h = locked_home("waits");
    hide::shift(&h, all(true)).unwrap();
    let p = h.place(PHOTO, true);
    let s = sweep(&h.private(), &|x| x != p, &|| true);
    assert_eq!((s.left, p.is_file()), (1, true));
    // It came back, or was changed, while its copy was made: the copy goes.
    let asked = std::cell::Cell::new(0);
    assert!(!lock(&p, &|| true, &|_| { asked.set(1); false }).unwrap());
    assert!(asked.get() == 1 && p.is_file() && !sealed(&p).exists());
    assert_eq!(sweep(&h.private(), &|_| true, &|| false).left, 1);
    round(&h);
    once(&h, "after all");
}

#[test]
fn no_name_of_a_private_album_stands_anywhere() {
    let h = locked_home("albums");
    let d = h.private_albums();
    let go = |j| hide::shift(&h, j).unwrap();
    let (from, to) = (h.albums.join("Sea.md"), d.join("Sea.md"));
    let rels = [PHOTO, OTHER, CLIP, SHOT];
    go(hide::Job { album: Some((from, to.clone())), ..job(true, &rels) });
    let names = || { let mut v = vec![]; all_in(&base(&h), &mut v); v.iter().map(|p| text(p)).filter(|p| p.to_lowercase().contains("sea.md") || p.contains("Lake")).count() };
    forget();
    round(&h);
    assert_eq!((names(), crate::albums::list_in(&d).len()), (0, 0));
    assert!(unlock("7391", &|| true).unwrap());
    let one = &crate::albums::list_in(&d)[0];
    assert_eq!((one.name.as_str(), one.items.len(), one.cover.as_str()), ("Sea", 4, PHOTO));
    // Every change of an album works on the locked file, and leaves none open.
    crate::albums::take_in(&d, "Sea", &[OTHER.into()]).unwrap();
    crate::albums::add_in(&d, "sea", &[OTHER.into()]).unwrap();
    crate::albums::cover_in(&d, "Sea", CLIP).unwrap();
    assert_eq!(crate::albums::rename_in(&d, "Sea", "Lake").unwrap(), "Lake");
    crate::albums::add_in(&d, "New", &[PHOTO.into()]).unwrap();
    assert!(crate::albums::rename_in(&d, "Lake", "New").is_err());
    assert_eq!((names(), crate::albums::list_in(&d).iter().map(|a| (a.name.clone(), a.items.len(), a.cover.clone())).collect::<Vec<_>>()), (0, vec![("Lake".into(), 4, CLIP.into()), ("New".into(), 1, String::new())]));
    nothing_open(&h);
    // One that leaves takes its line along, and with Undo it stands there again.
    let back = go(job(false, &[PHOTO])).back;
    assert_eq!(crate::albums::list_in(&d).iter().map(|a| a.items.len()).collect::<Vec<_>>(), [3, 0]);
    go(back);
    round(&h);
    assert_eq!(crate::albums::list_in(&d).iter().map(|a| a.items.len()).collect::<Vec<_>>(), [4, 1]);
    // Deleted and brought back, still locked.
    let away = d.join("_deleted").join("New.md");
    let w = go(hide::Job { hide: true, album: Some((d.join("New.md"), away.clone())), ..job(true, &[]) });
    assert!(names() == 0 && album_there(&away) && crate::albums::list_in(&d).len() == 1);
    go(hide::Job { hide: true, ..w.back });
    assert_eq!(crate::albums::list_in(&d).len(), 2);
    // And out again, with all in it.
    go(hide::Job { album: Some((d.join("Lake.md"), h.albums.join("Lake.md"))), ..job(false, &rels) });
    assert_eq!((crate::albums::list_in(&h.albums)[0].name.as_str(), crate::albums::list_in(&h.albums)[0].items.len(), crate::albums::list_in(&d).len()), ("Lake", 4, 1));
    once(&h, "albums");
}

#[test]
fn an_album_can_stop_anywhere_on_its_way() {
    for n in 0.. {
        let h = locked_home("album-stop");
        let (d, rels) = (h.private_albums(), [PHOTO, OTHER, CLIP, SHOT]);
        let stopped = until(n, || {
            hide::shift(&h, hide::Job { album: Some((h.albums.join("Sea.md"), d.join("Sea.md"))), ..job(true, &rels) }).unwrap();
            round(&h);
            hide::shift(&h, hide::Job { album: Some((d.join("Sea.md"), h.albums.join("Sea.md"))), ..job(false, &rels) }).unwrap();
        });
        round(&h);
        once(&h, &format!("album {n}"));
        nothing_open(&h);
        let both: Vec<_> = crate::albums::list_in(&d).into_iter().chain(crate::albums::list_in(&h.albums)).collect();
        assert!(both.iter().any(|a| rels.iter().all(|r| a.items.iter().any(|i| i == r))), "{n}: an album lost a line {both:?}");
        if !stopped { assert_eq!((both.len(), n > 40), (1, true)); break; }
    }
}

#[test]
fn a_new_pin_can_stop_halfway() {
    let d = tmp("newpin");
    vault_in(&d);
    let id = key().unwrap().to_public();
    also("8264").unwrap();
    for pin in ["7391", "8264"] { forget(); assert!(unlock(pin, &|| true).unwrap()); assert!(key().unwrap().to_public() == id); }
    only("8264").unwrap();
    forget();
    assert!(!unlock("7391", &|| true).unwrap() && !is_open());
    assert_eq!(state(true, &|| true), Lock::Lost);
    assert!(unlock("8264", &|| true).unwrap());
    assert_eq!((state(true, &|| true), book().unwrap().unwrap().keys.len()), (Lock::On, 1));
    let t = fs::read_to_string(book_file()).unwrap();
    assert!(!t.contains("8264") && !t.contains("AGE-SECRET") && !t.contains("age1pq"));
}

#[test]
fn the_rescue_file_opens_all_on_a_new_laptop() {
    let h = home("rescue");
    let f = vault_in(&base(&h));
    let t = fs::read_to_string(&f).unwrap();
    assert!(t.lines().filter(|l| !l.is_empty()).all(|l| l.starts_with('#') || l.starts_with("AGE-SECRET-KEY-PQ-")), "the program age takes it as it is");
    hide::shift(&h, all(true)).unwrap();
    round(&h);
    let some = || any_locked(&[h.private()]);
    // A new laptop: no key, and the PIN makes none.
    TEST.with_borrow_mut(|t| *t = (base(&h).join(r"new\vault.key"), None));
    let lost = || some().is_some();
    assert!(!unlock("7391", &lost).unwrap() && !book_file().exists() && !on());
    assert_eq!(state(false, &lost), Lock::Lost);
    let wrong = base(&h).join("wrong.txt");
    fs::write(&wrong, format!("{WORDS}{}\n", Identity::generate().to_string().expose_secret())).unwrap();
    for bad in [&wrong, &h.albums.join("Sea.md")] { assert!(use_rescue(bad, "5555", some().as_deref(), "2027-02-01").is_err()); }
    assert!(!book_file().exists());
    use_rescue(&f, "5555", some().as_deref(), "2027-02-01").unwrap();
    assert_eq!((on(), state(true, &lost)), (true, Lock::On));
    hide::shift(&h, all(false)).unwrap();
    once(&h, "rescued");
    // The PIN is forgotten: the same file, and the key file of before stays beside the new one.
    forget();
    assert!(use_rescue(&wrong, "6666", None, "2027-02-01").is_err());
    use_rescue(&f, "6666", None, "2027-02-02").unwrap();
    forget();
    assert!(!unlock("5555", &lost).unwrap() && unlock("6666", &lost).unwrap() && book_file().with_file_name("vault-before.key").is_file());
}

#[test]
fn a_rescue_file_never_goes_to_onedrive_and_a_bad_key_file_is_never_replaced() {
    let d = tmp("cloud");
    TEST.with_borrow_mut(|t| *t = (d.join("vault.key"), None));
    assert!(save_rescue(&d, &[], "2027-01-05").is_err(), "not without the PIN");
    unlock("7391", &|| false).unwrap();
    let cloud = d.join(r"OneDrive\Desktop");
    fs::create_dir_all(&cloud).unwrap();
    assert!(save_rescue(&cloud, &[d.join("onedrive")], "2027-01-05").unwrap_err().contains("OneDrive"));
    assert!(save_rescue(&d.join("none"), &[], "2027-01-05").is_err());
    assert!(!on() && fs::read_dir(&cloud).unwrap().next().is_none());
    for bad in ["", "{", "{\"to\":\"\",\"keys\":[],\"saved\":\"2027-01-05\"}"] {
        fs::write(book_file(), bad).unwrap();
        forget();
        assert!(!unlock("7391", &|| false).unwrap_or(false) && !on(), "{bad}");
        assert_eq!((state(false, &|| false), fs::read_to_string(book_file()).unwrap().as_str()), (Lock::Lost, bad));
    }
}

/// A disk that is really full: `mount -t tmpfs -o size=6m tmpfs /tmp/small`, then LIFEOS_SMALL=Z:\tmp\small.
#[test]
#[ignore = "needs a small disk"]
fn a_full_disk_loses_nothing() {
    let small = PathBuf::from(std::env::var("LIFEOS_SMALL").unwrap());
    let keys = tmp("full");
    vault_in(&keys);
    let private = small.join(r"Photos\_private");
    let month = private.join(r"2024\2024-03");
    fs::create_dir_all(&month).unwrap();
    fs::create_dir_all(private.join("albums")).unwrap();
    let b: Vec<u8> = (0..900_000u32).map(|i| (i % 253) as u8).collect();
    let mut n = 0;
    while fs::write(month.join(format!("{n}.jpg")), &b).is_ok() { n += 1; }
    fs::remove_file(month.join(format!("{n}.jpg"))).unwrap();
    let mut rest = 0;
    while fs::write(small.join(format!("fill-{rest}")), vec![1; 4096]).is_ok() { rest += 1; }
    let s = sweep(&private, &|_| true, &|| true);
    assert_eq!((s.done, s.left, s.why.is_empty()), (0, n, false), "{s:?}");
    assert!((0..n).all(|i| fs::read(month.join(format!("{i}.jpg"))).unwrap() == b));
    assert!(write(&month.join("a.card"), &b).is_err() && !there(&month.join("a.card")));
    // Room again: it goes on by itself.
    for i in 0..=rest { let _ = fs::remove_file(small.join(format!("fill-{i}"))); }
    fs::rename(month.join("0.jpg"), keys.join("0.jpg")).or_else(|_| fs::remove_file(month.join("0.jpg"))).unwrap();
    fs::remove_file(month.join("1.jpg")).unwrap();
    let s = sweep(&private, &|_| true, &|| true);
    assert_eq!((s.done, s.left), (n - 2, 0), "{s:?}");
    assert!((2..n).all(|i| read(&month.join(format!("{i}.jpg"))).unwrap() == b));
}

/// How quick it is, on the laptop: cargo test --release vault::tests::speed -- --ignored --nocapture
#[test]
#[ignore = "measures"]
fn speed() {
    let d = tmp("speed").join("_private");
    vault_in(&d);
    let time = |f: &mut dyn FnMut()| { let t = std::time::Instant::now(); f(); t.elapsed().as_secs_f64() * 1000.0 };
    for (name, n) in [("photo", 5usize << 20), ("film", 300 << 20)] {
        let p = d.join(format!("{name}.jpg"));
        fs::write(&p, (0..n).map(|i| (i * 31 % 251) as u8).collect::<Vec<_>>()).unwrap();
        let shut = time(&mut || { lock(&p, &|| true, &|_| true).unwrap(); });
        let whole = time(&mut || { read(&p).unwrap(); });
        let piece = time(&mut || { let (mut r, n) = open(&p).unwrap(); r.seek(SeekFrom::Start(n / 2)).unwrap(); let mut b = vec![0; (n as usize / 2).min(16 << 20)]; r.read_exact(&mut b).unwrap(); });
        println!("{name} {} MB: lock and read back {shut:.0} ms, open {whole:.1} ms, 16 MB from the middle {piece:.1} ms", n >> 20);
    }
    println!("PIN: {:.0} ms", time(&mut || { forget(); unlock("7391", &|| true).unwrap(); }));
}

/// The commands, from the first PIN on. How to run it: documents/tests.rs, `the_commands_from_the_first_pin_to_a_new_pc`.
#[test]
#[ignore = "needs a made-up OneDrive"]
fn the_commands_of_a_locked_library() {
    use crate::private::*;
    assert!(std::env::var_os("LIFEOS_CALENDAR_MOCK").is_some() && !crate::notes::root().join("todo.md").exists() && !key_file().exists(), "not an empty folder");
    let h = Home::here();
    let put = |rel: &str| { let p = h.place(rel, false); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(&p, rel).unwrap(); text(&p) };
    let (a, b) = (put(PHOTO), put(CLIP));
    let usb = std::env::temp_dir().join("usb");
    fs::create_dir_all(&usb).unwrap();
    let st = || { let s = private_state(); (s.has_pin, s.open, s.lock, s.left) };
    assert_eq!(st(), (false, false, Lock::Off, 0));
    private_set_pin(None, "4711".into()).unwrap();
    assert_eq!(st(), (true, true, Lock::Off, 0));
    let u = private_hide(vec![a.clone(), b.clone()]).unwrap();
    assert_eq!((u.n, private_list().unwrap().items.len()), (2, 2));
    save_rescue(&usb, &[crate::library::onedrive()], "2027-01-05").unwrap();
    // Undo can still bring them back without the PIN, so they wait, and are told as not locked, open or shut.
    lock_now();
    assert_eq!((still_open(&h.private()).len(), st()), (2, (true, true, Lock::On, 2)));
    private_lock();
    assert_eq!(st(), (true, false, Lock::On, 2));
    private_undo(u.undo).unwrap();
    assert!(Path::new(&a).is_file() && Path::new(&b).is_file());
    private_hide(vec![a.clone(), b.clone()]).unwrap();
    undo_is_over();
    lock_now();
    assert_eq!(still_open(&h.private()).len(), 0);
    assert!(private_list().is_err() && !is_open());
    assert!(private_unlock("0000".into()).is_err());
    std::thread::sleep(std::time::Duration::from_millis(1100));
    private_unlock("4711".into()).unwrap();
    let v = private_list().unwrap();
    assert_eq!((v.items.len(), st()), (2, (true, true, Lock::On, 0)));
    assert_eq!(read(Path::new(&v.items[0].path)).unwrap(), PHOTO.as_bytes());
    // A new PIN, then the file of the PIN is lost: the same PIN opens still, and nobody sets another one.
    private_set_pin(Some("4711".into()), "8264".into()).unwrap();
    private_lock();
    fs::remove_file(key_file()).unwrap();
    assert!(private_state().has_pin && private_set_pin(None, "1111".into()).is_err());
    assert!(private_unlock("4711".into()).is_err());
    std::thread::sleep(std::time::Duration::from_millis(1100));
    private_unlock("8264".into()).unwrap();
    assert!(key_file().is_file());
    assert_eq!(private_restore(private_list().unwrap().items.into_iter().map(|c| c.path).collect()).unwrap().n, 2);
    assert!(Path::new(&a).is_file() && Path::new(&b).is_file() && private_list().unwrap().items.is_empty());
    private_lock();
}
