//! Each promise of Documents, on a made-up Life OS folder with made-up papers.

use super::*;

const NAME: &str = "Zebrapass of Demo";
const PIC: &[u8] = b"\xff\xd8\xff\xdbZEBRA-PIXELS of the passport";

struct Pc { root: PathBuf, at: Place }
/// A new folder for each test, and a PC with its own place for the key.
fn pc(name: &str) -> Pc {
    let root = std::env::temp_dir().join(format!("life-os-documents-{name}-{}-{}", std::process::id(), SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let local = root.join("local/private.key");
    fs::create_dir_all(local.parent().unwrap()).unwrap();
    fs::create_dir_all(root.join("Life OS")).unwrap();
    Pc { at: Place { dir: root.join("Life OS/_documents"), local }, root }
}
/// The first key and its code, written down.
fn begin(at: &Place, pin: &str) -> Key {
    let mut h = unlock_at(at, pin);
    let code = code_for(at, &mut h).unwrap();
    keep_code(at, &mut h, &code[code.len() - 4..]).unwrap();
    h.keys[0]
}
/// The same Life OS folder on another PC.
fn other_pc(pc: &Pc, name: &str) -> Place { Place { dir: pc.at.dir.clone(), local: pc.root.join(name).join("private.key") } }
fn read(at: &Place, key: &Key, id: &str) -> R<Card> { read_card(at, std::slice::from_ref(key), id).map(|(c, _)| c) }
fn names(at: &Place, keys: &[Key]) -> Vec<String> { list_at(at, keys).0.into_iter().map(|d| d.name).collect() }
impl Pc {
    fn key(&self, pin: &str) -> Option<Key> { unlock_at(&self.at, pin).keys.first().copied() }
    /// A picked file goes in, and gets its name, its kind and its last day.
    fn add(&self, key: &Key, bytes: &[u8], name: &str, kind: &str, ends: &str) -> String {
        let from = self.root.join("scan.bin");
        fs::write(&from, bytes).unwrap();
        let id = add_at(&self.at, key, &from, "2026-12-24").unwrap();
        set_at(&self.at, &[*key], &id, name, kind, ends).unwrap();
        let c = read(&self.at, key, &id).unwrap();
        write_card(&self.at, key, &id, &Card { small: format!("data:image/jpeg;base64,{}", STANDARD.encode(PIC)), ..c }).unwrap();
        id
    }
    fn life(&self) -> PathBuf { self.root.join("Life OS") }
}
fn all_under(d: &Path) -> Vec<PathBuf> {
    fs::read_dir(d).unwrap().flatten().flat_map(|e| if e.path().is_dir() { all_under(&e.path()) } else { vec![e.path()] }).collect()
}
fn holds(bytes: &[u8], what: &[u8]) -> bool { bytes.windows(what.len()).any(|w| w == what) }

#[test]
fn the_size_of_a_paper_is_known_while_all_is_locked() {
    let pc = pc("sizes");
    let key = begin(&pc.at, "4711");
    let (a, _) = (pc.add(&key, PIC, NAME, SLOW, ""), pc.add(&key, b"%PDF-1.4 a longer paper", "Visa", "", ""));
    let want = std::collections::HashSet::from([PIC.len() as u64, 23]);
    assert_eq!(sizes_at(&pc.at), want);
    move_at(&pc.at, &a, true).unwrap();
    assert_eq!(sizes_at(&pc.at), want, "a deleted one still counts");
    assert_eq!((before(28), before(5), before(29)), (None, None, Some(1)));
    fs::remove_dir_all(&pc.root).unwrap();
}

#[test]
fn no_name_no_day_and_no_picture_is_on_the_disk() {
    let pc = pc("disk");
    let key = begin(&pc.at, "4711");
    let id = pc.add(&key, PIC, NAME, SLOW, "2027-05-14");
    keep_due(&pc.at, &list_at(&pc.at, &[key]).0, true).unwrap();
    fs::remove_file(pc.root.join("scan.bin")).unwrap(); // the file that was picked is his
    let files = all_under(&pc.root);
    assert_eq!(files.len(), 6, "card, file, code.key, documents.key, documents.code, documents.due: {files:?}");
    let small = STANDARD.encode(PIC);
    for f in &files {
        let b = fs::read(f).unwrap();
        for word in ["Zebra", "zebra", "ZEBRA", "Demo", "2027-05-14", "2026-08-14", "2026-12-24", "jpg", SLOW, "4711", &small[8..24]] { assert!(!holds(&b, word.as_bytes()), "{word} in {}", f.display()); }
        assert!(!f.to_string_lossy().contains("ebra"));
    }
    let (list, shut, lost) = list_at(&pc.at, &[key]);
    assert_eq!((list.len(), shut + lost, list[0].name.as_str(), list[0].from.as_str(), list[0].what.as_str()), (1, 0, NAME, "2026-08-14", "jpg"));
    assert_eq!(read_paper(&pc.at, &[key], &id).unwrap().0, PIC);
    // A backup holds the sealed pieces and nothing more.
    let zip = crate::health::backup_in(&pc.life(), &pc.root.join("backups"), "x").unwrap();
    assert!(zip.files == 3 && !holds(&fs::read(zip.path).unwrap(), b"ebra"));
}

#[test]
fn only_the_pin_or_the_code_opens_them() {
    let pc = pc("pin");
    let key = begin(&pc.at, "4711");
    let id = pc.add(&key, PIC, NAME, "", "");
    assert_eq!(pc.key("4711"), Some(key));
    assert_eq!(pc.key("4712"), None);
    // Another key opens no name, and it is counted, not hidden.
    assert_eq!(list_at(&pc.at, &[lock::random().unwrap()]), (vec![], 1, 0));

    // A new PC with the same OneDrive: the PIN alone is not enough, the code is.
    let code = code_for(&pc.at, &mut unlock_at(&pc.at, "4711")).unwrap();
    let new = other_pc(&pc, "new-pc");
    let mut h = unlock_at(&new, "4711");
    assert!(h.keys.is_empty() && foreign(&new, &h.keys));
    // A second key is never made beside papers that are there.
    assert_eq!(code_for(&new, &mut h).unwrap_err(), NEEDS_CODE);
    assert!(use_code(&new, &mut h, "0000-1111-2222-3333-4444").unwrap_err().contains("not the code"));
    assert!(use_code(&new, &mut h, "hello").unwrap_err().contains("20 letters"));
    assert!(!new.key().exists() && !new.waits().exists());
    use_code(&new, &mut h, &code.to_lowercase().replace('-', " ")).unwrap();
    assert!(h.keys == [key] && !foreign(&new, &h.keys));
    assert!(use_code(&new, &mut h, &code).unwrap_err().contains("already"));
    assert_eq!(read(&new, &unlock_at(&new, "4711").keys[0], &id).unwrap().name, NAME);

    // The code file is gone, or OneDrive did not bring it yet: the PIN still opens, and the code on your paper stays the same one.
    let was = fs::read(pc.at.code()).unwrap();
    fs::remove_file(pc.at.code()).unwrap();
    let mut h = unlock_at(&pc.at, "4711");
    assert!(h.keys == [key] && main_key(&pc.at, &h.keys).unwrap().is_none() && !pc.at.code().exists());
    assert_eq!(code_for(&pc.at, &mut h).unwrap(), code);
    keep_code(&pc.at, &mut h, &code[20..]).unwrap();
    assert_eq!(fs::read(pc.at.code()).unwrap(), was);

    // A damaged one is not written over, and what this PC can open it still opens.
    fs::write(pc.at.code(), "v1$half").unwrap();
    let mut h = unlock_at(&pc.at, "4711");
    assert_eq!((code_for(&pc.at, &mut h).unwrap_err(), names(&pc.at, &h.keys)), (DAMAGED.into(), vec![NAME.into()]));
    assert!(!foreign(&pc.at, &h.keys) && fs::read(pc.at.code()).unwrap() == b"v1$half");
    // A folder from another PC wins over the key that is left here, and that key stays.
    let other = self::pc("other");
    begin(&other.at, "1");
    fs::copy(other.at.code(), pc.at.code()).unwrap();
    let mut h = unlock_at(&pc.at, "4711");
    assert!(h.keys == [key] && foreign(&pc.at, &h.keys) && code_for(&pc.at, &mut h).is_err());
}

#[test]
fn no_paper_goes_in_before_the_code_is_written_down() {
    let pc = pc("first");
    let mut h = unlock_at(&pc.at, "4711");
    let code = code_for(&pc.at, &mut h).unwrap();
    assert!(!pc.at.dir.exists(), "nothing is in OneDrive yet");
    assert_eq!(main_key(&pc.at, &h.keys), Ok(None), "no key for a paper");
    // After a lock, and with the app started again, it is the same code: what you wrote or printed stays right.
    let mut h = unlock_at(&pc.at, "4711");
    assert_eq!(code_for(&pc.at, &mut h).unwrap(), code);
    for bad in ["", "0", &code[..4], &code[21..], &format!("0{}", &code[20..]), &code] {
        if bad == &code[20..] { continue; }
        assert!(keep_code(&pc.at, &mut h, bad).unwrap_err().contains("last four"), "{bad}");
    }
    assert!(!pc.at.code().exists());
    keep_code(&pc.at, &mut h, &format!(" {} ", code[20..].to_lowercase())).unwrap();
    assert_eq!(main_key(&pc.at, &h.keys), Ok(Some(h.keys[0])));
    assert_eq!(code_for(&pc.at, &mut h).unwrap(), code);
    // Only your own folder gets the open code, never the one that Search and Jarvis read.
    for inside in [pc.life(), pc.life().join("notes"), PathBuf::from(pc.life().to_string_lossy().to_uppercase())] { assert!(save_code(&inside, &pc.life(), &code).is_err()); }
    save_code(&pc.root, &pc.life(), &code).unwrap();
    assert!(fs::read_to_string(pc.root.join("Life OS documents code.txt")).unwrap().contains(&code));
}

/// Two PCs began before OneDrive brought the key of the other: no key is lost, and one code opens all in the end.
#[test]
fn two_pcs_with_a_key_each_lose_nothing() {
    let one = pc("two");
    let (k1, id1) = { let k = begin(&one.at, "1111"); (k, one.add(&k, PIC, "From one", "", "2027-05-14")) };
    // The other one began in an empty folder. Then OneDrive joins the two folders and gives its code.key another name.
    let far = pc("far");
    let k2 = begin(&far.at, "2222");
    let id2 = far.add(&k2, b"%PDF-1.4 two", "From two", "", "");
    let bin = far.add(&k2, PIC, "Deleted on two", "", "");
    move_at(&far.at, &bin, true).unwrap();
    let two = Place { dir: one.at.dir.clone(), local: far.at.local.clone() };
    fs::create_dir_all(one.at.gone().dir).unwrap();
    for f in all_under(&far.at.dir) {
        let to = one.at.dir.join(f.strip_prefix(&far.at.dir).unwrap());
        fs::copy(&f, if f == far.at.code() { one.at.dir.join("code-LAPTOP-7.key") } else { to }).unwrap();
    }
    let codes_of = |at: &Place, pin: &str| code_for(at, &mut unlock_at(at, pin)).unwrap();
    let (code1, code2) = (codes_of(&one.at, "1111"), codes_of(&two, "2222"));
    assert_ne!(code1, code2);

    // Each opens its own, keeps its own code, and counts the other.
    assert_eq!((names(&one.at, &unlock_at(&one.at, "1111").keys), names(&two, &unlock_at(&two, "2222").keys)), (vec!["From one".to_string()], vec!["From two".to_string()]));
    assert_eq!((list_at(&two, &[k2]).1, main_key(&two, &[k2])), (1, Ok(Some(k2))));

    // Two gets the code of one: both keys are there, nothing is written over, and all goes under the first key.
    let mut h = unlock_at(&two, "2222");
    use_code(&two, &mut h, &code1).unwrap();
    assert_eq!((&h.keys, unlock_at(&two, "2222").keys.clone(), main_key(&two, &h.keys)), (&vec![k2, k1], vec![k2, k1], Ok(Some(k1))));
    let before: Vec<_> = [&one.at.code(), &one.at.dir.join("code-LAPTOP-7.key"), &two.waits()].map(|f| fs::read(f).unwrap()).into();
    // A stop half way: the paper is under the first key and its card is not. The next time goes on.
    put(&two.file(&id2), &lock::seal(&k1, &format!("file {id2}"), b"%PDF-1.4 two").unwrap()).unwrap();
    assert_eq!(read_paper(&two, &h.keys, &id2).unwrap().0, b"%PDF-1.4 two");
    join(&two, &h.keys, &k1);
    assert_eq!(list_at(&one.at, &[k1]).0.iter().map(|d| (d.name.as_str(), d.ends.as_str())).collect::<Vec<_>>(), [("From one", "2027-05-14"), ("From two", "")]);
    assert_eq!((read_paper(&one.at, &[k1], &id1).unwrap().0, read_paper(&one.at, &[k1], &id2).unwrap().0), (PIC.to_vec(), b"%PDF-1.4 two".to_vec()));
    assert_eq!(gone_at(&one.at, &[k1], SystemTime::now()).iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["Deleted on two"]);
    assert_eq!(codes_of(&two, "2222"), code1, "the code for all");
    assert_eq!(before, [&one.at.code(), &one.at.dir.join("code-LAPTOP-7.key"), &two.waits()].map(|f| fs::read(f).unwrap()), "no code is written over");
    // The code of the second still brings its key, and a third PC needs only the first.
    let mut h = unlock_at(&one.at, "1111");
    use_code(&one.at, &mut h, &code2).unwrap();
    assert_eq!((h.keys.clone(), main_key(&one.at, &h.keys)), (vec![k1, k2], Ok(Some(k1))));
    let third = other_pc(&one, "third");
    let mut h = unlock_at(&third, "3");
    use_code(&third, &mut h, &code1).unwrap();
    assert_eq!(list_at(&third, &h.keys).1, 0);
}

/// A key that was made and shown, and then OneDrive brings papers from another PC: the first code of the folder wins.
#[test]
fn a_code_that_was_not_kept_yet_gives_way() {
    let pc = pc("late");
    let new = other_pc(&pc, "new");
    let mut h = unlock_at(&new, "2");
    let shown = code_for(&new, &mut h).unwrap();
    let key = begin(&pc.at, "1");
    pc.add(&key, PIC, NAME, "", "");
    let was = fs::read(pc.at.code()).unwrap();
    assert_eq!(keep_code(&new, &mut h, &shown[20..]).unwrap_err(), NEEDS_CODE);
    assert!(foreign(&new, &h.keys) && fs::read(pc.at.code()).unwrap() == was);
    let code = code_for(&pc.at, &mut unlock_at(&pc.at, "1")).unwrap();
    use_code(&new, &mut h, &code).unwrap();
    assert_eq!((names(&new, &h.keys), main_key(&new, &h.keys), code_for(&new, &mut h).unwrap()), (vec![NAME.to_string()], Ok(Some(key)), code));
}

/// A forgotten PIN: you take `private.key` away and set a new one. The line of the old PIN stays until its key is here again.
#[test]
fn a_new_first_pin_writes_over_no_key() {
    let pc = pc("forgot");
    let key = begin(&pc.at, "old");
    let code = code_for(&pc.at, &mut unlock_at(&pc.at, "old")).unwrap();
    let lines = || fs::read_to_string(pc.at.key()).unwrap().lines().count();
    let mut h = unlock_at(&pc.at, "new");
    assert!(h.keys.is_empty() && lines() == 1);
    // In an empty folder you even begin again: two keys on this PC, one for each PIN.
    fs::rename(pc.at.code(), pc.root.join("away.key")).unwrap();
    let second = code_for(&pc.at, &mut h).unwrap();
    assert!(second != code && lines() == 2 && pc.key("old") == Some(key) && lines() == 2);
    assert_eq!(fs::read_to_string(pc.at.waits()).unwrap().lines().count(), 2, "the first code still brings its key");
    use_code(&pc.at, &mut h, &code).unwrap();
    assert_eq!(unlock_at(&pc.at, "new").keys.len(), 2);
    assert_eq!((lines(), pc.key("old")), (2, None), "both keys are under the new PIN, so the old line went");
}

#[test]
fn a_second_copy_from_onedrive_is_shown_and_is_a_paper_of_its_own() {
    let pc = pc("copy");
    let key = begin(&pc.at, "4711");
    let id = pc.add(&key, PIC, "Pass", "", "");
    let copy = format!("{id}-DESKTOP-AB12");
    fs::copy(pc.at.card(&id), pc.at.card(&copy)).unwrap();
    set_at(&pc.at, &[key], &id, "Pass, new name", "", "").unwrap();
    let show = |at: &Place| { let (l, shut, lost) = list_at(at, &[key]); assert_eq!(shut + lost, 0); l.into_iter().map(|d| (d.name, d.copy)).collect::<Vec<_>>() };
    assert_eq!(show(&pc.at), [("Pass".to_string(), true), ("Pass, new name".to_string(), false)]);
    assert_eq!(read_paper(&pc.at, &[key], &copy).unwrap().0, PIC);
    // Either can be deleted and come back, and the other is whole all the time.
    for (gone, stays) in [(&id, &copy), (&copy, &id)] {
        move_at(&pc.at, gone, true).unwrap();
        assert_eq!((show(&pc.at).len(), show(&pc.at.gone()).len()), (1, 1));
        assert_eq!((read_paper(&pc.at, &[key], stays).unwrap().0, read_paper(&pc.at.gone(), &[key], gone).unwrap().0), (PIC.to_vec(), PIC.to_vec()));
        move_at(&pc.at, gone, false).unwrap();
        assert_eq!(show(&pc.at).len(), 2);
    }
    // Both away, and both back.
    for away in [true, false] { for i in [&id, &copy] { move_at(&pc.at, i, away).unwrap(); } }
    assert_eq!((show(&pc.at).len(), read_paper(&pc.at, &[key], &id).unwrap().0), (2, PIC.to_vec()));
    assert!(move_at(&pc.at, &id, false).is_err(), "nothing of it is away");
    for bad in ["-", "-A.B", "-..", "-A/B", "-A\\B", "-A:B", "A"] { assert!(!is_id(&format!("{id}{bad}")) || bad == "-", "{bad}"); }
}

#[test]
fn a_piece_that_is_missing_is_told() {
    let pc = pc("missing");
    let key = begin(&pc.at, "4711");
    let [a, b, c] = ["A", "B", "C"].map(|n| pc.add(&key, PIC, n, "", "2027-01-01"));
    keep_due(&pc.at, &list_at(&pc.at, &[key]).0, true).unwrap();
    fs::remove_file(pc.at.card(&a)).unwrap();
    assert_eq!((names(&pc.at, &[key]), list_at(&pc.at, &[key]).2), (vec!["B".to_string(), "C".into()], 1), "a paper with no name");
    fs::remove_file(pc.at.file(&b)).unwrap();
    assert_eq!((names(&pc.at, &[key]).len(), list_at(&pc.at, &[key]).2), (2, 2), "a name with no paper");
    fs::write(pc.at.card(&c), b"broken").unwrap();
    let (list, shut, lost) = list_at(&pc.at, &[key]);
    assert_eq!((list.len(), shut, lost), (1, 1, 2));
    // The days that were known stay, as nobody can read them now.
    pc.add(&key, PIC, "D", "", "2027-03-03");
    keep_due(&pc.at, &list_at(&pc.at, &[key]).0, false).unwrap();
    assert_eq!(read_due(&pc.at).iter().map(|d| d.ends.as_str()).collect::<Vec<_>>(), ["2027-01-01", "2027-03-03"]);
}

#[test]
fn a_new_pin_locks_nobody_out_also_when_it_stops_half_way() {
    let pc = pc("newpin");
    let key = begin(&pc.at, "old");
    renew(&pc.at, "old", "new").unwrap();
    assert_eq!((pc.key("nope"), fs::read_to_string(pc.at.key()).unwrap().lines().count()), (None, 2));
    let half = fs::read_to_string(pc.at.key()).unwrap();
    assert_eq!(pc.key("old"), Some(key), "the PIN did not change after all");
    fs::write(pc.at.key(), half).unwrap();
    assert_eq!(pc.key("new"), Some(key));
    assert_eq!(pc.key("old"), None, "after the new PIN the old one opens nothing");
    assert_eq!(pc.key("new"), Some(key));
    // With no key there is nothing to take along. A file that cannot be read now stops the change, or the keys would stay behind.
    renew(&other_pc(&pc, "x"), "a", "b").unwrap();
    assert!(!pc.root.join("x").exists());
    fs::write(pc.at.key(), [0xff, 0xfe]).unwrap();
    assert!(renew(&pc.at, "new", "newer").is_err());
}

#[test]
fn they_lock_with_the_private_photos() {
    let some = || Some(Held { pin: "4711".into(), keys: vec![[7; 32]] });
    held(|x| *x = some());
    crate::private::private_lock();
    assert!(held(|x| x.is_none()), "the key left the memory");
    // A key that is still held opens nothing once the private photos are shut, and goes at the first ask.
    held(|x| *x = some());
    assert_eq!(keys().err().unwrap(), LOCKED);
    assert!(held(|x| x.is_none()));
    held(|x| *x = some());
    assert_eq!(key_for_new().unwrap_err(), LOCKED);
    held(|x| *x = some());
    assert_eq!(with_keys(code_for).unwrap_err(), LOCKED);

    // Win+L, sleep, a dark screen: the window is told, and all is shut in that same moment.
    crate::away::each_way_out(|| {
        let shut = !crate::private::is_open();
        if shut { assert!(keys().is_err()); }
        crate::private::open_for_a_test();
        held(|x| *x = some());
        assert!(keys().is_ok());
        shut
    });
    // Made small: nothing can be read from that moment on, the last word may still be saved, and then the key goes as well.
    crate::private::shut(None, false);
    assert!(!crate::private::is_open() && held(|x| x.is_some()));
    assert!(documents_set("0123456789abcdef".into(), Some("a".into()), None, None).is_err_and(|e| e != LOCKED), "it looked for the paper");
    assert!(whole("0123456789abcdef").is_err_and(|e| e == LOCKED));
    crate::private::open_for_a_test();
    held(|x| *x = some());
    crate::private::shut(None, false);
    for _ in 0..40 { if held(|x| x.is_none()) { break; } std::thread::sleep(Duration::from_millis(50)); }
    assert!(held(|x| x.is_none()));
    // Sleep: at once.
    held(|x| *x = some());
    crate::private::shut(None, true);
    assert!(held(|x| x.is_none()));
    for e in [documents_list().err(), documents_set("0123456789abcdef".into(), Some("a".into()), None, None).err(), documents_small("0123456789abcdef".into(), "data:image/jpeg;base64,".into()).err(), documents_picture("0123456789abcdef".into(), 0, 400).err(),
        documents_pages("0123456789abcdef".into()).err(), documents_copy_out("0123456789abcdef".into()).err(), documents_delete("0123456789abcdef".into()).err(), documents_code().err(), documents_code_kept("0000".into()).err(), documents_code_use("x".into()).err()] { assert_eq!(e.as_deref(), Some(LOCKED)); }
}

/// The commands themselves, from the first PIN to a new PC. It needs a folder of its own, as it works where the app works:
/// `LIFEOS_CALENDAR_MOCK=events OneDrive=<an empty folder> TEMP=<another>`, and `cargo test --lib the_commands -- --ignored`.
#[test]
#[ignore = "needs a made-up OneDrive"]
fn the_commands_from_the_first_pin_to_a_new_pc() {
    use crate::private::{private_lock, private_set_pin, private_unlock};
    let at = Place::here();
    assert!(std::env::var_os("LIFEOS_CALENDAR_MOCK").is_some() && !crate::notes::root().join("todo.md").exists() && !at.local.exists(), "not an empty folder");
    fs::create_dir_all(crate::notes::root()).unwrap();
    let scan = std::env::temp_dir().join("Zebra pass.jpg");
    fs::write(&scan, PIC).unwrap();
    let state = || { let s = documents_state(); (s.has_pin, s.open, s.needs_code, s.kept) };
    let locked = |e: String| assert_eq!(e, LOCKED);

    assert_eq!(state(), (false, false, false, false));
    private_set_pin(None, "4711".into()).unwrap();
    assert_eq!((state(), documents_list().unwrap().list), ((true, true, false, false), vec![]));
    let code = documents_code().unwrap();
    assert_eq!(add_all(std::slice::from_ref(&scan)).unwrap_err(), WRITE_DOWN);
    assert!(!at.dir.exists(), "nothing goes into OneDrive before the code is written down");
    assert!(documents_code_kept("????".into()).is_err());
    documents_code_kept(code[20..].into()).unwrap();
    assert_eq!(state(), (true, true, false, true));
    let id = add_all(std::slice::from_ref(&scan)).unwrap().remove(0);
    documents_set(id.clone(), Some(NAME.into()), Some(SLOW.into()), Some("2099-05-14".into())).unwrap();
    documents_small(id.clone(), format!("data:image/jpeg;base64,{}", STANDARD.encode(PIC))).unwrap();
    assert!(documents_small(id.clone(), "data:image/png;base64,AAAA".into()).is_err());
    let one = documents_list().unwrap().list.remove(0);
    assert_eq!((one.name.as_str(), one.from.as_str(), one.small.is_empty(), whole(&id).unwrap().1.as_slice()), (NAME, "2098-08-14", false, PIC));
    assert_eq!((read_due(&at).len(), documents_due().len(), documents_pages(id.clone()).unwrap()), (1, 0, 1));
    assert_eq!((documents_code().unwrap(), code.len()), (code.clone(), 24));

    // Locked: nothing opens, but the days are there, and an Undo still brings a sealed one back.
    documents_delete(id.clone()).unwrap();
    assert!(documents_list().unwrap().list.is_empty() && read_due(&at).is_empty());
    private_lock();
    locked(documents_list().err().unwrap());
    locked(documents_picture(id.clone(), 0, 400).err().unwrap());
    locked(documents_code().unwrap_err());
    documents_undelete(id.clone()).unwrap();
    assert_eq!(read_due(&at).len(), 1);
    assert!(private_unlock("0000".into()).is_err());
    locked(documents_list().err().unwrap());
    std::thread::sleep(Duration::from_millis(1100));
    private_unlock("4711".into()).unwrap();
    assert_eq!(documents_list().unwrap().list, [one.clone()]);
    // Deleted, it stands in the list of what can come back, with its days.
    documents_delete(id.clone()).unwrap();
    assert_eq!(documents_list().unwrap().gone, [Gone { id: id.clone(), name: NAME.into(), left: 7 }]);
    documents_undelete(id.clone()).unwrap();
    assert_eq!((documents_list().unwrap().list, documents_list().unwrap().gone.len(), read_due(&at).len()), (vec![one.clone()], 0, 1));

    // Another PIN opens the same papers, and the old one opens nothing.
    private_set_pin(Some("4711".into()), "new pin".into()).unwrap();
    private_lock();
    private_unlock("new pin".into()).unwrap();
    assert_eq!((documents_list().unwrap().list, fs::read_to_string(at.key()).unwrap().lines().count()), (vec![one.clone()], 1));

    // A new PC, or a PIN that was forgotten: a first PIN again, and then the code.
    private_lock();
    for f in [at.local.clone(), at.key(), at.waits(), at.due()] { fs::remove_file(f).unwrap(); }
    private_set_pin(None, "pin of the new pc".into()).unwrap();
    assert_eq!(state(), (true, true, true, false));
    assert_eq!(documents_list().err().unwrap(), NEEDS_CODE);
    assert_eq!(add_all(std::slice::from_ref(&scan)).unwrap_err(), NEEDS_CODE);
    assert!(documents_code_use("0000-0000-0000-0000-0000".into()).is_err());
    documents_code_use(code).unwrap();
    assert_eq!((state(), documents_list().unwrap().list, read_due(&at).len()), ((true, true, false, true), vec![one.clone()], 1));
    private_lock();
    private_unlock("pin of the new pc".into()).unwrap();
    assert_eq!(documents_list().unwrap().list, [one]);
    private_lock();
}

#[test]
fn search_ask_and_jarvis_find_nothing() {
    let pc = pc("search");
    let key = begin(&pc.at, "4711");
    let id = pc.add(&key, PIC, NAME, "Medical", "2027-01-01");
    fs::write(pc.life().join("todo.md"), "- [ ] Buy a zebra poster\n").unwrap();
    // Even an open file in that folder is not looked at.
    fs::write(pc.at.dir.join("zebra.md"), "# Zebrapass\n\n- Zebrapass of Demo\n").unwrap();
    let hits = crate::search::search_in(&pc.life(), "zebra", &mut Default::default());
    assert_eq!(hits.iter().map(|h| h.file.as_str()).collect::<Vec<_>>(), ["todo.md"]);
    let said = serde_json::to_string(&crate::ask::asked(&pc.life(), "Where is my zebrapass?")).unwrap();
    assert!(!said.contains("Zebrapass") && !said.contains("_documents"), "{said}");
    for f in [format!("_documents/{id}.card"), "_documents/zebra.md".into(), "_Documents/zebra.md".into(), "_documents/code.key".into(), "notes/../_documents/zebra.md".into()] { assert!(crate::jarvis_tools::inside(&f).is_err(), "{f}"); }
}

#[test]
fn the_bell_gets_days_and_nothing_else() {
    let pc = pc("bell");
    let key = begin(&pc.at, "4711");
    pc.add(&key, PIC, NAME, SLOW, "2027-05-14");
    pc.add(&key, b"%PDF-1.4 zebra", "A card", "Bank card", "2027-02-01");
    pc.add(&key, PIC, "No end", "Medical", "");
    keep_due(&pc.at, &list_at(&pc.at, &[key]).0, true).unwrap();
    let all = read_due(&pc.at);
    assert_eq!(serde_json::to_string(&all).unwrap(), r#"[{"from":"2026-12-01","ends":"2027-02-01"},{"from":"2026-08-14","ends":"2027-05-14"}]"#);
    let on = |d: &str| due_now(all.clone(), day(d).unwrap()).into_iter().map(|d| d.ends).collect::<Vec<_>>();
    assert_eq!(on("2026-08-13"), Vec::<String>::new());
    assert_eq!(on("2026-08-14"), ["2027-05-14"]);
    assert_eq!(on("2027-03-03"), ["2027-02-01", "2027-05-14"], "30 days after the end it is still said");
    assert_eq!(on("2027-03-04"), ["2027-05-14"]);
    // Another Windows user, or a broken file: no line and no error.
    fs::write(pc.at.due(), b"broken").unwrap();
    assert_eq!(read_due(&pc.at), []);
}

#[test]
fn a_change_keeps_the_rest_and_a_wrong_one_changes_nothing() {
    let pc = pc("set");
    let key = begin(&pc.at, "4711");
    let id = pc.add(&key, PIC, "  Pass \n port \t ", "Medical", "2027-01-01");
    let was = read(&pc.at, &key, &id).unwrap();
    assert_eq!(was.name, "Pass port");
    assert!(!was.small.is_empty() && was.size == PIC.len() as u64 && was.added == "2026-12-24");
    let before = fs::read(pc.at.card(&id)).unwrap();
    set_at(&pc.at, &[key], &id, "Pass port", "Medical", "2027-01-01").unwrap();
    assert_eq!(fs::read(pc.at.card(&id)).unwrap(), before, "the same words write nothing");
    for (name, ends) in [(" ", ""), ("A", "soon"), ("A", "2027-02-30")] { assert!(set_at(&pc.at, &[key], &id, name, "", ends).is_err()); }
    assert_eq!(read(&pc.at, &key, &id).unwrap(), was);
    let long = "\u{1f600} · : ".repeat(60);
    set_at(&pc.at, &[key], &id, &long, "Other", "").unwrap();
    let now = read(&pc.at, &key, &id).unwrap();
    assert!(now.name.chars().count() <= 80 && now.name.starts_with("\u{1f600} · :"));
    assert_eq!(Card { name: was.name.clone(), kind: was.kind.clone(), ends: was.ends.clone(), ..now }, was);
    for bad in ["", "../todo", "0123456789ABCDEF", "0123456789abcde/", "zzzzzzzzzzzzzzzz"] { assert_eq!(set_at(&pc.at, &[key], bad, "A", "", "").unwrap_err(), GONE); }
}

#[test]
fn a_deleted_one_waits_sealed_and_comes_back_whole() {
    let pc = pc("gone");
    let key = begin(&pc.at, "4711");
    let id = pc.add(&key, PIC, NAME, "Medical", "");
    let was = list_at(&pc.at, &[key]).0;
    move_at(&pc.at, &id, true).unwrap();
    assert_eq!(list_at(&pc.at, &[key]), (vec![], 0, 0));
    let left = |days: u64| gone_at(&pc.at, &[key], SystemTime::now() + Duration::from_secs(days * 86_400)).iter().map(|g| (g.name.clone(), g.left)).collect::<Vec<_>>();
    assert_eq!((left(0), left(6), left(8)), (vec![(NAME.into(), 7)], vec![(NAME.into(), 1)], vec![(NAME.into(), 0)]));
    assert!(move_at(&pc.at, &id, true).is_err());
    assert!(all_under(&pc.at.gone().dir).iter().all(|f| !holds(&fs::read(f).unwrap(), b"ebra")));
    sweep(&pc.at, SystemTime::now() + Duration::from_secs(6 * 86_400));
    // One with the same place taken, or a made-up id, opens and moves nothing.
    assert!(move_at(&pc.at, "0000000000000000", false).is_err() && move_at(&pc.at, "../../todo", false).is_err());
    move_at(&pc.at, &id, false).unwrap();
    assert_eq!(list_at(&pc.at, &[key]).0, was);
    assert_eq!(read_paper(&pc.at, &[key], &id).unwrap().0, PIC);
}

#[test]
fn only_photos_and_pdfs_go_in_and_no_error_says_a_name() {
    let pc = pc("kinds");
    let key = begin(&pc.at, "4711");
    for (bytes, what) in [(PIC, Some("jpg")), (b"\x89PNG\r\n\x1a\nxx", Some("png")), (b"RIFF1234WEBPxx", Some("webp")), (b"\n%PDF-1.7", Some("pdf")), (b"MZ program", None), (b"", None), (b"<html>", None)] {
        let from = pc.root.join("Zebra secret.jpg");
        fs::write(&from, bytes).unwrap();
        match (add_at(&pc.at, &key, &from, "2026-12-24"), what) {
            (Ok(id), Some(w)) => { let c = read(&pc.at, &key, &id).unwrap(); assert_eq!((c.name.as_str(), c.what.as_str()), ("Zebra secret", w)); }
            (Err(e), None) => assert!(!e.contains("Zebra") && e.contains("PDF"), "{e}"),
            (got, w) => panic!("{got:?} for {w:?}"),
        }
        assert!(from.is_file(), "the file that was picked stays");
    }
    let e = add_at(&pc.at, &key, &pc.root.join("Zebra gone.jpg"), "2026-12-24").unwrap_err();
    assert!(!e.contains("Zebra"), "{e}");
    assert_eq!(pc.at.ids().len(), 4);
    // Two that look the same are two.
    let twice = [pc.add(&key, PIC, "Same", "", ""), pc.add(&key, PIC, "Same", "", "")];
    assert_ne!(twice[0], twice[1]);
}
