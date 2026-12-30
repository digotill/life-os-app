//! Each promise of Documents, on a made-up Life OS folder with made-up papers.

use super::*;

const NAME: &str = "Zebrapass of Demo";
const PIC: &[u8] = b"\xff\xd8\xff\xdbZEBRA-PIXELS of the passport";
/// A card as Life OS wrote it up to 18.1.
const SEALED: &[u8] = b"\x9c\x01\xf3 not to be read \xee\x80";

struct Pc { root: PathBuf, at: Place }
/// A new folder for each test.
fn pc(name: &str) -> Pc {
    let root = std::env::temp_dir().join(format!("life-os-documents-{name}-{}-{}", std::process::id(), SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir_all(root.join("Life OS")).unwrap();
    Pc { at: Place { dir: root.join("Life OS/_documents") }, root }
}
fn names(at: &Place) -> Vec<String> { list_at(at).0.into_iter().map(|d| d.name).collect() }
fn paper(at: &Place, id: &str) -> Vec<u8> { get(&at.file(id)).unwrap() }
impl Pc {
    /// A picked file goes in, and gets its name, its kind and its last day.
    fn add(&self, bytes: &[u8], name: &str, kind: &str, ends: &str) -> String {
        let from = self.root.join("scan.bin");
        fs::write(&from, bytes).unwrap();
        let id = add_at(&self.at, &from, "2026-12-24").unwrap();
        set_at(&self.at, &id, name, kind, ends).unwrap();
        let c = read_card(&self.at, &id).unwrap();
        write_card(&self.at, &id, &Card { small: format!("data:image/jpeg;base64,{}", STANDARD.encode(PIC)), ..c }).unwrap();
        id
    }
    fn life(&self) -> PathBuf { self.root.join("Life OS") }
}

#[test]
fn the_size_of_a_paper_is_known_while_all_is_locked() {
    let pc = pc("sizes");
    let (a, _) = (pc.add(PIC, NAME, SLOW, ""), pc.add(b"%PDF-1.4 a longer paper", "Visa", "", ""));
    let want = std::collections::HashSet::from([PIC.len() as u64, 23]);
    assert_eq!(sizes_at(&pc.at), want);
    move_at(&pc.at, &a, true).unwrap();
    assert_eq!(sizes_at(&pc.at), want, "a deleted one still counts");
    fs::remove_dir_all(&pc.root).unwrap();
}

/// Nothing is encrypted, but no photo app may take a paper for a picture, and no file name says what it is.
#[test]
fn a_paper_is_whole_on_the_disk_and_looks_like_no_picture() {
    let pc = pc("disk");
    let id = pc.add(PIC, NAME, SLOW, "2027-05-14");
    let mut files: Vec<String> = fs::read_dir(&pc.at.dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    files.sort();
    assert_eq!(files, [format!("{id}.card"), format!("{id}.file")]);
    assert_eq!(fs::read(pc.at.dir.join(&files[1])).unwrap(), PIC);
    let (list, shut, lost) = list_at(&pc.at);
    assert_eq!((list.len(), shut + lost, list[0].name.as_str(), list[0].from.as_str(), list[0].what.as_str()), (1, 0, NAME, "2026-08-14", "jpg"));
}

/// From 18.1 and before: said, and never changed, moved or thrown away.
#[test]
fn an_encrypted_one_is_counted_and_left_as_it_is() {
    let pc = pc("sealed");
    let (id, gone) = ("0123456789abcdef", "fedcba9876543210");
    fs::create_dir_all(pc.at.gone().dir).unwrap();
    let all = [pc.at.card(id), pc.at.dir.join(format!("{id}.file")), pc.at.dir.join("code.key"), pc.at.gone().card(gone), pc.at.gone().dir.join(format!("{gone}.file"))];
    for f in &all { fs::write(f, SEALED).unwrap(); }
    pc.add(PIC, "New", "", "");
    let list = list_at(&pc.at);
    assert_eq!((names(&pc.at), list.1, list.2), (vec!["New".to_string()], 1, 0));
    assert!(set_at(&pc.at, id, "A", "", "").is_err());
    sweep(&pc.at, SystemTime::now() + Duration::from_secs(90 * 86_400));
    for f in &all { assert_eq!(fs::read(f).unwrap(), SEALED, "{}", f.display()); }
}

#[test]
fn a_second_copy_from_onedrive_is_shown_and_is_a_paper_of_its_own() {
    let pc = pc("copy");
    let id = pc.add(PIC, "Pass", "", "");
    let copy = format!("{id}-DESKTOP-AB12");
    fs::copy(pc.at.card(&id), pc.at.card(&copy)).unwrap();
    set_at(&pc.at, &id, "Pass, new name", "", "").unwrap();
    let show = |at: &Place| { let (l, shut, lost) = list_at(at); assert_eq!(shut + lost, 0); l.into_iter().map(|d| (d.name, d.copy)).collect::<Vec<_>>() };
    assert_eq!(show(&pc.at), [("Pass".to_string(), true), ("Pass, new name".to_string(), false)]);
    assert_eq!(paper(&pc.at, &copy), PIC);
    // Either can be deleted and come back, and the other is whole all the time.
    for (gone, stays) in [(&id, &copy), (&copy, &id)] {
        move_at(&pc.at, gone, true).unwrap();
        assert_eq!((show(&pc.at).len(), show(&pc.at.gone()).len()), (1, 1));
        assert_eq!((paper(&pc.at, stays), paper(&pc.at.gone(), gone)), (PIC.to_vec(), PIC.to_vec()));
        move_at(&pc.at, gone, false).unwrap();
        assert_eq!(show(&pc.at).len(), 2);
    }
    // Both away, and both back.
    for away in [true, false] { for i in [&id, &copy] { move_at(&pc.at, i, away).unwrap(); } }
    assert_eq!((show(&pc.at).len(), paper(&pc.at, &id)), (2, PIC.to_vec()));
    assert!(move_at(&pc.at, &id, false).is_err(), "nothing of it is away");
    for bad in ["-", "-A.B", "-..", "-A/B", "-A\\B", "-A:B", "A"] { assert!(!is_id(&format!("{id}{bad}")) || bad == "-", "{bad}"); }
}

#[test]
fn a_piece_that_is_missing_is_told() {
    let pc = pc("missing");
    let [a, b, c] = ["A", "B", "C"].map(|n| pc.add(PIC, n, "", "2027-01-01"));
    fs::remove_file(pc.at.card(&a)).unwrap();
    assert_eq!((names(&pc.at), list_at(&pc.at).2), (vec!["B".to_string(), "C".into()], 1), "a paper with no name");
    fs::remove_file(pc.at.file(&b)).unwrap();
    assert_eq!((names(&pc.at).len(), list_at(&pc.at).2), (2, 2), "a name with no paper");
    fs::write(pc.at.card(&c), b"broken").unwrap();
    let (list, shut, lost) = list_at(&pc.at);
    assert_eq!((list.len(), shut, lost), (1, 1, 2));
}

#[test]
fn they_lock_with_the_private_photos() {
    let id = || "0123456789abcdef".to_string();
    let open = || { crate::private::open_for_a_test(); unlocked(); };
    let may_save = || documents_set(id(), Some("a".into()), None, None).is_err_and(|e| e != LOCKED); // it looked for the paper
    open();
    assert!(may_save());
    crate::private::private_lock();
    assert!(!may_save() && need_open().is_err());

    // Win+L, sleep, a dark screen: the window is told, and all is shut in that same moment.
    crate::away::each_way_out(|| {
        let shut = !crate::private::is_open();
        if shut { assert!(need_open().is_err()); }
        open();
        assert!(need_open().is_ok());
        shut
    });
    // Made small: nothing can be read from that moment on, and the last word may still be saved for a moment.
    crate::private::shut(None, false);
    assert!(!crate::private::is_open() && may_save());
    open();
    crate::private::shut(None, false);
    for _ in 0..40 { if !may_save() { break; } std::thread::sleep(Duration::from_millis(50)); }
    assert!(!may_save());
    // Sleep: at once.
    open();
    crate::private::shut(None, true);
    assert!(!may_save());
    for e in [documents_list().err(), add_all(&[]).err(), documents_set(id(), Some("a".into()), None, None).err(), documents_small(id(), "data:image/jpeg;base64,".into()).err(), documents_picture(id(), 0, 400).err(),
        documents_pages(id()).err(), documents_copy_out(id()).err(), documents_delete(id()).err()] { assert_eq!(e.as_deref(), Some(LOCKED)); }
}

/// The commands themselves, from the first PIN to a new PC. It needs a folder of its own, as it works where the app works:
/// `LIFEOS_CALENDAR_MOCK=events OneDrive=<an empty folder> TEMP=<another>`, and `cargo test --lib the_commands -- --ignored`.
#[test]
#[ignore = "needs a made-up OneDrive"]
fn the_commands_from_the_first_pin_to_a_new_pc() {
    use crate::private::{key_file, private_lock, private_set_pin, private_unlock};
    assert!(std::env::var_os("LIFEOS_CALENDAR_MOCK").is_some() && !crate::notes::root().join("todo.md").exists() && !key_file().exists(), "not an empty folder");
    fs::create_dir_all(crate::notes::root()).unwrap();
    let scan = std::env::temp_dir().join("Zebra pass.jpg");
    fs::write(&scan, PIC).unwrap();
    let locked = |e: String| assert_eq!(e, LOCKED);

    locked(add_all(std::slice::from_ref(&scan)).unwrap_err());
    private_set_pin(None, "4711".into()).unwrap();
    let id = add_all(std::slice::from_ref(&scan)).unwrap().remove(0);
    documents_set(id.clone(), Some(NAME.into()), Some(SLOW.into()), Some("2099-05-14".into())).unwrap();
    documents_small(id.clone(), format!("data:image/jpeg;base64,{}", STANDARD.encode(PIC))).unwrap();
    assert!(documents_small(id.clone(), "data:image/png;base64,AAAA".into()).is_err());
    let one = documents_list().unwrap().list.remove(0);
    assert_eq!((one.name.as_str(), one.from.as_str(), one.small.is_empty(), whole(&id).unwrap().1.as_slice()), (NAME, "2098-08-14", false, PIC));

    // Locked: nothing opens, and an Undo still brings one back.
    documents_delete(id.clone()).unwrap();
    assert!(documents_list().unwrap().list.is_empty());
    private_lock();
    locked(documents_list().err().unwrap());
    locked(documents_picture(id.clone(), 0, 400).err().unwrap());
    documents_undelete(id.clone()).unwrap();
    assert!(private_unlock("0000".into()).is_err());
    locked(documents_list().err().unwrap());
    std::thread::sleep(Duration::from_millis(1100));
    private_unlock("4711".into()).unwrap();
    assert_eq!(documents_list().unwrap().list, [one.clone()]);
    documents_delete(id.clone()).unwrap();
    assert_eq!(documents_list().unwrap().gone, [Gone { id: id.clone(), name: NAME.into(), left: 7 }]);
    documents_undelete(id).unwrap();

    // A new PC, or a PIN that was forgotten: a first PIN again, and all is there.
    private_lock();
    fs::remove_file(key_file()).unwrap();
    private_set_pin(None, "pin of the new pc".into()).unwrap();
    assert_eq!(documents_list().unwrap().list, [one]);
    private_lock();
}

/// With the rescue file saved, the papers that are there are locked, and each thing that works on them still does.
#[test]
fn papers_are_locked_and_all_still_works() {
    let pc = pc("locked");
    let (a, b) = (pc.add(PIC, NAME, SLOW, "2027-05-14"), pc.add(b"%PDF-1.4 a longer paper", "Visa", "", ""));
    fs::write(pc.at.card("00112233445566aa"), SEALED).unwrap();
    move_at(&pc.at, &b, true).unwrap();
    let (before, sizes, bell) = (list_at(&pc.at), sizes_at(&pc.at), read_due(&pc.at));
    crate::vault::tests::vault_in(&pc.root);
    lock_all_at(&pc.at);
    let all = || { let mut v: Vec<String> = [&pc.at.dir, &pc.at.gone().dir].iter().flat_map(|d| fs::read_dir(d).unwrap().flatten()).filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect(); v.sort(); v };
    let mut want = [&a, &b].iter().flat_map(|i| [format!("{i}.card.age"), format!("{i}.file.age")]).chain(["00112233445566aa.card".into()]).collect::<Vec<_>>();
    want.sort();
    assert_eq!(all(), want, "what 18.1 encrypted stays as it is");
    for d in [&pc.at.dir, &pc.at.gone().dir] { for e in fs::read_dir(d).unwrap().flatten().filter(|e| e.path().is_file()) { let b = fs::read(e.path()).unwrap(); assert!(!b.windows(5).any(|w| w == b"ZEBRA" || w == b"Zebra")); } }
    assert_eq!((list_at(&pc.at), sizes_at(&pc.at), paper(&pc.at, &a)), (before, sizes.clone(), PIC.to_vec()));
    let kept = pc.root.join("days.due");
    assert_eq!(days(&pc.at, &kept), bell);
    // Shut: the bell has its days, the bin its sizes, Undo brings a paper back, and no name gets out.
    vault::forget();
    assert_eq!((days(&pc.at, &kept), sizes_at(&pc.at)), (bell, sizes));
    move_at(&pc.at, &b, false).unwrap();
    assert!(list_at(&pc.at).0.is_empty() && read_card(&pc.at, &a).is_err());
    vault::unlock("7391", &|| true).unwrap();
    assert_eq!(names(&pc.at), ["Visa", NAME]);
    set_at(&pc.at, &a, "New name", "", "").unwrap();
    let c = pc.add(PIC, "Third", "", "");
    assert_eq!((names(&pc.at), paper(&pc.at, &c)), (vec!["New name".into(), "Third".into(), "Visa".into()], PIC.to_vec()));
    assert!(all().iter().all(|f| f.ends_with(".age") || f.starts_with("0011")) && open_ones(&pc.at).is_empty());
    // A stop between the two steps of a save left the open card of before: the new words count.
    fs::write(pc.at.card(&a), serde_json::to_vec(&Card { name: "Old name".into(), what: "jpg".into(), ..Card::default() }).unwrap()).unwrap();
    assert!(names(&pc.at).contains(&"New name".into()));
}

/// The power goes while the papers are locked: each is there whole at every point, and the next round ends it.
#[test]
fn locking_the_papers_can_stop_anywhere() {
    for n in 0.. {
        crate::vault::tests::no_vault();
        let pc = pc("stop");
        let a = pc.add(PIC, NAME, SLOW, "2027-05-14");
        crate::vault::tests::vault_in(&pc.root);
        let stopped = crate::hide::tests::until(n, || lock_all_at(&pc.at));
        assert_eq!((names(&pc.at), paper(&pc.at, &a)), (vec![NAME.to_string()], PIC.to_vec()), "{n}");
        lock_all_at(&pc.at);
        assert_eq!((names(&pc.at), paper(&pc.at, &a), open_ones(&pc.at).len()), (vec![NAME.to_string()], PIC.to_vec(), 0), "{n}");
        if !stopped { assert!(n > 1); break; }
    }
}

#[test]
fn search_ask_and_jarvis_find_nothing() {
    let pc = pc("search");
    let id = pc.add(PIC, NAME, "Medical", "2027-01-01");
    fs::write(pc.life().join("todo.md"), "- [ ] Buy a zebra poster\n").unwrap();
    // Even an open file in that folder is not looked at.
    fs::write(pc.at.dir.join("zebra.md"), "# Zebrapass\n\n- Zebrapass of Demo\n").unwrap();
    let hits = crate::search::search_in(&pc.life(), "zebra", &mut Default::default());
    // The card is open text now, with the word in it.
    assert!(fs::read_to_string(pc.at.card(&id)).unwrap().contains("Zebrapass"));
    assert_eq!(hits.iter().map(|h| h.file.as_str()).collect::<Vec<_>>(), ["todo.md"]);
    let said = serde_json::to_string(&crate::ask::asked(&pc.life(), "Where is my zebrapass?")).unwrap();
    assert!(!said.contains("Zebrapass") && !said.contains("_documents"), "{said}");
    for f in [format!("_documents/{id}.card"), format!("_documents/{id}.file"), "_documents/zebra.md".into(), "_Documents/zebra.md".into(), "_documents/code.key".into(), "notes/../_documents/zebra.md".into()] { assert!(crate::jarvis_tools::inside(&f).is_err(), "{f}"); }
}

#[test]
fn the_bell_gets_days_and_nothing_else() {
    let pc = pc("bell");
    assert_eq!(read_due(&pc.at), []);
    pc.add(PIC, NAME, SLOW, "2027-05-14");
    pc.add(b"%PDF-1.4 zebra", "A card", "Bank card", "2027-02-01");
    pc.add(PIC, "No end", "Medical", "");
    let away = pc.add(PIC, "Deleted", "", "2027-02-02");
    move_at(&pc.at, &away, true).unwrap();
    let all = read_due(&pc.at);
    assert_eq!(serde_json::to_string(&all).unwrap(), r#"[{"from":"2026-12-01","ends":"2027-02-01"},{"from":"2026-08-14","ends":"2027-05-14"}]"#);
    let on = |d: &str| due_now(all.clone(), day(d).unwrap()).into_iter().map(|d| d.ends).collect::<Vec<_>>();
    assert_eq!(on("2026-08-13"), Vec::<String>::new());
    assert_eq!(on("2026-08-14"), ["2027-05-14"]);
    assert_eq!(on("2027-03-03"), ["2027-02-01", "2027-05-14"], "30 days after the end it is still said");
    assert_eq!(on("2027-03-04"), ["2027-05-14"]);
}

#[test]
fn a_change_keeps_the_rest_and_a_wrong_one_changes_nothing() {
    let pc = pc("set");
    let id = pc.add(PIC, "  Pass \n port \t ", "Medical", "2027-01-01");
    let was = read_card(&pc.at, &id).unwrap();
    assert_eq!(was.name, "Pass port");
    assert!(!was.small.is_empty() && was.size == PIC.len() as u64 && was.added == "2026-12-24");
    let before = fs::read(pc.at.card(&id)).unwrap();
    set_at(&pc.at, &id, "Pass port", "Medical", "2027-01-01").unwrap();
    assert_eq!(fs::read(pc.at.card(&id)).unwrap(), before, "the same words write nothing");
    for (name, ends) in [(" ", ""), ("A", "soon"), ("A", "2027-02-30")] { assert!(set_at(&pc.at, &id, name, "", ends).is_err()); }
    assert_eq!(read_card(&pc.at, &id).unwrap(), was);
    let long = "\u{1f600} · : ".repeat(60);
    set_at(&pc.at, &id, &long, "Other", "").unwrap();
    let now = read_card(&pc.at, &id).unwrap();
    assert!(now.name.chars().count() <= 80 && now.name.starts_with("\u{1f600} · :"));
    assert_eq!(Card { name: was.name.clone(), kind: was.kind.clone(), ends: was.ends.clone(), ..now }, was);
    for bad in ["", "../todo", "0123456789ABCDEF", "0123456789abcde/", "zzzzzzzzzzzzzzzz"] { assert_eq!(set_at(&pc.at, bad, "A", "", "").unwrap_err(), GONE); }
}

#[test]
fn a_deleted_one_waits_and_comes_back_whole() {
    let pc = pc("gone");
    let id = pc.add(PIC, NAME, "Medical", "");
    let was = list_at(&pc.at).0;
    move_at(&pc.at, &id, true).unwrap();
    assert_eq!(list_at(&pc.at), (vec![], 0, 0));
    let left = |days: u64| gone_at(&pc.at, SystemTime::now() + Duration::from_secs(days * 86_400)).iter().map(|g| (g.name.clone(), g.left)).collect::<Vec<_>>();
    assert_eq!((left(0), left(6), left(8)), (vec![(NAME.into(), 7)], vec![(NAME.into(), 1)], vec![(NAME.into(), 0)]));
    assert!(move_at(&pc.at, &id, true).is_err());
    sweep(&pc.at, SystemTime::now() + Duration::from_secs(6 * 86_400));
    // One with the same place taken, or a made-up id, opens and moves nothing.
    assert!(move_at(&pc.at, "0000000000000000", false).is_err() && move_at(&pc.at, "../../todo", false).is_err());
    move_at(&pc.at, &id, false).unwrap();
    assert_eq!(list_at(&pc.at).0, was);
    assert_eq!(paper(&pc.at, &id), PIC);
}

#[test]
fn only_photos_and_pdfs_go_in_and_no_error_says_a_name() {
    let pc = pc("kinds");
    for (bytes, what) in [(PIC, Some("jpg")), (b"\x89PNG\r\n\x1a\nxx", Some("png")), (b"RIFF1234WEBPxx", Some("webp")), (b"\n%PDF-1.7", Some("pdf")), (b"MZ program", None), (b"", None), (b"<html>", None)] {
        let from = pc.root.join("Zebra secret.jpg");
        fs::write(&from, bytes).unwrap();
        match (add_at(&pc.at, &from, "2026-12-24"), what) {
            (Ok(id), Some(w)) => { let c = read_card(&pc.at, &id).unwrap(); assert_eq!((c.name.as_str(), c.what.as_str()), ("Zebra secret", w)); }
            (Err(e), None) => assert!(!e.contains("Zebra") && e.contains("PDF"), "{e}"),
            (got, w) => panic!("{got:?} for {w:?}"),
        }
        assert!(from.is_file(), "the file that was picked stays");
    }
    let e = add_at(&pc.at, &pc.root.join("Zebra gone.jpg"), "2026-12-24").unwrap_err();
    assert!(!e.contains("Zebra"), "{e}");
    assert_eq!(pc.at.ids().len(), 4);
    // Two that look the same are two.
    let twice = [pc.add(PIC, "Same", "", ""), pc.add(PIC, "Same", "", "")];
    assert_ne!(twice[0], twice[1]);
}
