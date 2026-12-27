use super::*;

fn day(s: &str) -> NaiveDate { ymd(s).unwrap() }
fn now() -> NaiveDate { day("2026-12-20") }
fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("life-os-shopping-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}
fn named(name: &str) -> Typed { Typed { name: name.into(), ..Default::default() } }
fn seen(text: &str) -> Shopping { parse(text, now()) }
fn names(t: &[Thing]) -> Vec<&str> { t.iter().map(|t| t.name.as_str()).collect() }

const LIST: &str = "# Shopping\n\nmy own words\n\n## Wear\n\nBought things also go to closet.md.\n\n- [ ] Linen dress · £45 · https://shop.example/dress · photo Linen dress.jpg · added 2026-12-15 · why: the wedding in June · kind: Dresses · M\n- [x] Boots · £120 · added 2026-10-01 · got 2026-12-01\n\n## Tech\n\na line by hand\n- [ ] Headphones · £80 · added 2026-12-13 · why: calls\n- [ ] Cable · £9 · added 2026-12-20\n- [x] Drone · let go 2026-11-02\n- [~] who knows\n\n## Food\n\nThe list is in groceries.md.\n";

#[test]
fn a_line_is_read_and_written_the_same() {
    let s = seen(LIST);
    assert_eq!(s.albums.iter().map(|a| (a.name.as_str(), a.role.as_str(), a.things.len())).collect::<Vec<_>>(), [("Wear", "clothes", 2), ("Tech", "", 3), ("Food", "groceries", 0)]);
    let d = &s.albums[0].things[0];
    assert_eq!((d.name.as_str(), d.price.as_str(), d.link.as_str(), d.photo.as_str(), d.why.as_str(), d.kind.as_str(), d.more.clone()), ("Linen dress", "£45", "https://shop.example/dress", "Linen dress.jpg", "the wedding in June", "Dresses", vec!["M".to_string()]));
    for a in &s.albums { for t in &a.things { assert_eq!(text_of(t), t.raw); } }
    let st = |i: usize| (s.albums[1].things[i].state.as_str(), s.albums[1].things[i].on.as_str());
    assert_eq!((st(0), st(2)), (("", ""), ("let", "2026-11-02")));
}

#[test]
fn words_of_the_owner_are_never_a_field() {
    for hard in ["got 2026-12-01", "added 2026-12-01", "why: me", "photo frame", "let go 2026-12-01", "https://x.example", "£5 · bag", "kind: Tops", "- [x] ## Tech", "a\n## Tech\n- [ ] b", "Ünïcode 🎧", &"x".repeat(300)] {
        for why in ["", hard] {
            let new = Typed { name: hard.into(), why: why.into(), price: "80".into(), ..Default::default() };
            let (t, p) = add(LIST, "tech", &new, now()).unwrap();
            let got = thing(p.line, &p.raw).unwrap();
            assert_eq!((got.name.as_str(), got.why.as_str(), got.price.as_str(), got.state.as_str(), got.added.as_str()), (clean(hard).as_str(), clean(why).as_str(), "£80", "", "2026-12-20"), "{hard}");
            assert_eq!((lines(&t)[p.line].as_str(), parts(&lines(&t)).len()), (p.raw.as_str(), 3));
        }
    }
    for no in ["", "  ", "\n"] { assert!(add(LIST, "Tech", &named(no), now()).is_err()); }
}

#[test]
fn a_price_is_a_number_with_its_currency() {
    for (typed, is) in [("80", "£80"), ("£ 1,299.50", "£1299.50"), ("R$ 1.299,90", "R$1299.90"), ("30€", "€30"), ("80 chf", "80 CHF"), ("US$12", "$12"), ("0", ""), ("about £45", ""), ("size 42", ""), ("100 gsm", ""), ("4-6", ""), ("", "")] {
        assert_eq!(price_of(typed).unwrap_or_default(), is, "{typed}");
    }
    // The page asks the same before it saves, so both read one list.
    for (typed, is) in serde_json::from_str::<Vec<(String, String)>>(include_str!("../../../tests/fixtures/shopping-prices.json")).unwrap() { assert_eq!(price_of(&typed).unwrap_or_default(), is, "{typed}"); }
    let price = |p: &str| add(LIST, "Tech", &Typed { price: p.into(), ..named("Lamp") }, now()).unwrap_err();
    assert!(price("450 kr").contains("SEK") && !price("krill").contains("SEK"));
    assert!(add(LIST, "Tech", &Typed { link: "https://".into(), ..Default::default() }, now()).is_err());
    assert!(add(LIST, "Tech", &Typed { price: "cheap".into(), ..named("Lamp") }, now()).unwrap_err().contains("price"));
    // A number alone in a line by hand is a size.
    let t = thing(0, "- [ ] Boots · 42 · £90 · £95").unwrap();
    assert_eq!((t.price.as_str(), t.more), ("£90", vec!["42".to_string(), "£95".into()]));
    assert_eq!((amount("£1299.50"), amount("80 CHF"), amount("")), (Some(("£".into(), 1299.5)), Some(("CHF".into(), 80.0)), None));
}

#[test]
fn a_thing_says_how_long_it_is_on_the_list() {
    let s = seen(LIST);
    let days = |a: usize, i: usize| s.albums[a].things[i].days;
    assert_eq!([days(0, 0), days(1, 0), days(1, 1), days(0, 1)], [Some(5), Some(7), Some(0), None], "a bought one counts nothing");
    let t = |added: &str| seen(&format!("# Shopping\n\n- [ ] Lamp · added {added}\n")).loose[0].days;
    assert_eq!([t("2027-01-01"), t("soon")], [Some(0), None]);
}

#[test]
fn a_new_thing_stands_first_and_no_link_stands_twice() {
    let link = |l: &str| Typed { link: l.into(), ..Default::default() };
    let (t, p) = add(LIST, "Tech", &link("shop.example/x?v=2"), now()).unwrap();
    assert!(t.contains("a line by hand\n- [ ] shop.example · https://shop.example/x?v=2 · added 2026-12-20\n- [ ] Headphones"), "{t}");
    assert!(thing(p.line, &p.raw).unwrap().unnamed && !p.again);
    let (same_t, again) = add(&t, "", &link("https://www.shop.example/x?v=2#top"), now()).unwrap();
    assert_eq!((same_t == t, again.again, again.album.as_str(), again.line), (true, true, "Tech", p.line));
    assert!(!add(&t, "", &link("https://shop.example/x?v=3"), now()).unwrap().1.again);
    assert!(add(LIST, "", &named("headphones"), now()).unwrap().1.again && !add(LIST, "", &named("drone"), now()).unwrap().1.again, "one that was let go can be wanted again");
    // With no album yet: under the title. In an album with nothing in it: under its words.
    assert!(add(LIST, "", &named("Lamp"), now()).unwrap().0.starts_with("# Shopping\n\nmy own words\n\n- [ ] Lamp · added 2026-12-20\n\n## Wear"));
    let (t, _) = add(START, "accessories", &named("Watch"), now()).unwrap();
    assert!(t.contains("## Accessories\n\n- [ ] Watch · added 2026-12-20\n\n## Tech"), "{t}");
    assert!(add(LIST, "Food", &named("Milk"), now()).is_err() && add(LIST, "Gone", &named("Lamp"), now()).is_err() && add(LIST, "", &link("ftp://x"), now()).is_err());
    let (_, p) = add(LIST, "", &Typed { photo: "a.jpg".into(), ..Default::default() }, now()).unwrap();
    assert_eq!((p.name.as_str(), thing(0, &p.raw).unwrap().unnamed), ("Picture", true));
}

#[test]
fn a_change_keeps_the_rest_of_the_line() {
    let raw = "- [ ] Linen dress · £45 · https://shop.example/dress · photo Linen dress.jpg · added 2026-12-15 · why: the wedding in June · kind: Dresses · M";
    let of = |name: &str, price: &str| Typed { name: name.into(), price: price.into(), link: "https://shop.example/dress".into(), photo: "Linen dress.jpg".into(), why: "the wedding in June".into(), kind: "Dresses".into() };
    assert_eq!(set(LIST, 8, raw, |o| typed(&of("Linen dress", "£45"), o)).unwrap(), (LIST.to_string(), raw.to_string()));
    let (_, now_raw) = set(LIST, 8, raw, |o| typed(&of("Dress", ""), o)).unwrap();
    assert_eq!(now_raw, "- [ ] Dress · https://shop.example/dress · photo Linen dress.jpg · added 2026-12-15 · why: the wedding in June · kind: Dresses · M");
    // A line by hand in its own order stays until something in it changes.
    let hand = "# Shopping\n\n## Tech\n\n* [ ] Lamp · why: dark · £20\n";
    assert_eq!(set(hand, 4, "* [ ] Lamp · why: dark · £20", |o| typed(&Typed { why: "dark".into(), price: "20".into(), ..named("Lamp") }, o)).unwrap().0, hand);
    // The line moved: found when it is the only one, refused when there are two or none.
    let moved = LIST.replace("my own words\n", "my own words\nand more\n");
    assert!(set(&moved, 8, raw, |o| typed(&of("Dress", ""), o)).is_ok());
    assert!(set(&format!("{moved}{raw}\n"), 8, raw, |o| typed(&of("Dress", ""), o)).is_err() && set(LIST, 8, "- [ ] gone", |o| typed(&of("Dress", ""), o)).is_err());
}

#[test]
fn bought_and_let_go_come_back_to_the_letter() {
    let raw = "- [ ] Headphones · £80 · added 2026-12-13 · why: calls";
    for (state, reads) in [("got", "- [x] Headphones · £80 · added 2026-12-13 · got 2026-12-20 · why: calls"), ("let", "- [x] Headphones · £80 · added 2026-12-13 · let go 2026-12-20 · why: calls")] {
        let (t, new) = end(LIST, 15, raw, state, now()).unwrap();
        assert_eq!((new.as_str(), thing(0, &new).unwrap().state.as_str()), (reads, state));
        assert!(end(&t, 15, &new, "got", now()).is_err(), "twice");
        assert_eq!(back(&t, 15, &new, raw).unwrap(), LIST);
        assert!(back(&t, 15, &new, "- [ ] Another").is_err() && back(LIST, 15, &new, raw).is_err());
    }
    // A tick by hand is a bought one without a day, and a box that was opened again is wanted again.
    assert_eq!((thing(0, "- [x] A").unwrap().state.as_str(), thing(0, "- [ ] A · got 2026-12-01").unwrap().state.as_str()), ("got", ""));
}

#[test]
fn things_move_and_come_back() {
    let raw = "- [ ] Cable · £9 · added 2026-12-20";
    let up = move_to(LIST, 16, raw, "Tech", Some((15, "- [ ] Headphones · £80 · added 2026-12-13 · why: calls".into()))).unwrap();
    assert_eq!(names(&seen(&up).albums[1].things), ["Cable", "Headphones", "Drone"]);
    assert_eq!(move_to(&up, 15, raw, "Tech", None).unwrap(), LIST);
    let other = move_to(LIST, 16, raw, "wear", None).unwrap();
    assert_eq!((names(&seen(&other).albums[0].things), seen(&other).albums[1].things.len()), (vec!["Linen dress", "Cable", "Boots"], 2));
    assert_eq!(names(&seen(&move_to(LIST, 16, raw, "", None).unwrap()).loose), ["Cable"]);
    assert!(move_to(LIST, 16, raw, "Food", None).is_err() && move_to(LIST, 16, raw, "Gone", None).is_err() && move_to(LIST, 13, "a line by hand", "Wear", None).is_err());
}

#[test]
fn albums_are_made_named_and_put_in_order() {
    let (t, name) = album_add(LIST, "  For  the home ").unwrap();
    assert_eq!((name.as_str(), t.ends_with("groceries.md.\n\n## For the home\n\n")), ("For the home", true));
    for no in ["", "tech", "WEAR", &"x".repeat(61)] { assert!(album_add(LIST, no).is_err(), "{no}"); }
    // A new name keeps what the album does, also in a file where it only had the name.
    let (t, _) = album_rename("# Shopping\n\n## Clothes\n\n- [ ] Hat\n", "clothes", "Wardrobe").unwrap();
    assert_eq!((t.as_str(), seen(&t).albums[0].role.as_str()), ("# Shopping\n\n## Wardrobe\n\nBought things also go to closet.md.\n\n- [ ] Hat\n", "clothes"));
    assert!(album_rename(LIST, "Tech", "Wear").is_err() && album_rename(LIST, "Tech", "TECH").unwrap().0.contains("## TECH\n"));
    let order = |t: &str| seen(t).albums.iter().map(|a| a.name.clone()).collect::<Vec<_>>().join(" ");
    let first = album_move(LIST, "Food", Some("Wear")).unwrap();
    assert_eq!((order(&first).as_str(), order(&album_move(&first, "Food", None).unwrap()).as_str()), ("Food Wear Tech", "Wear Tech Food"));
    assert_eq!(album_move(&first, "Food", None).unwrap(), LIST);
    assert_eq!(album_move(LIST, "Tech", Some("tech")).unwrap(), LIST);
    assert!(album_move(LIST, "Gone", None).is_err() && first.contains("[~] who knows"));
}

#[test]
fn an_album_goes_with_its_things_or_without_and_comes_back() {
    let d = dir("away");
    let away = |name: &str, to: &str| album_remove(&d, &d, name, to, now());
    let back = |key: &str| crate::recycle::restore_in(&d, key, "2026-12-20", "10:00");
    let food = "# Groceries\n\n## Dairy\n\n- [ ] Milk\n- [x] Butter\n";
    write_atomic(&d.join(FILE), LIST).unwrap();
    write_atomic(&d.join("groceries.md"), food).unwrap();
    // Into the bin with all that is in it.
    let a = away("tech", "").unwrap();
    assert_eq!((seen(&text(&d).unwrap()).albums.len(), a.moved.len()), (2, 0));
    back(&a.key).unwrap();
    assert_eq!(text(&d).unwrap(), LIST);
    // Its things go to another album, and the bought ones with them. From the bin they come back once, and leave that album.
    let a = away("Tech", "Wear").unwrap();
    assert_eq!(names(&seen(&text(&d).unwrap()).albums[0].things), ["Linen dress", "Headphones", "Cable", "Drone", "Boots"]);
    back(&a.key).unwrap();
    assert_eq!(text(&d).unwrap(), LIST);
    assert!(back(&a.key).is_err() && text(&d).unwrap() == LIST, "a second press adds nothing");
    // One of them was bought before the Undo: it stays where it is and is not there twice.
    let a = away("Tech", "Wear").unwrap();
    let raw = "- [ ] Headphones · £80 · added 2026-12-13 · why: calls";
    change(&d, |t| end(t, 0, raw, "got", now())).unwrap();
    back(&a.key).unwrap();
    let s = seen(&text(&d).unwrap());
    assert_eq!((names(&s.albums[0].things), names(&s.albums[1].things)), (vec!["Linen dress", "Headphones", "Boots"], vec!["Cable", "Drone"]));
    // The groceries have a file of their own, so there are two entries in the bin. Each brings its own things back, in any order.
    for food_first in [true, false] {
        write_atomic(&d.join(FILE), LIST).unwrap();
        let a = away("Food", "Tech").unwrap();
        assert_eq!((read(&d.join("groceries.md")).unwrap().as_str(), load(&d).unwrap().albums.len(), a.moved.as_slice()), ("# Groceries\n\n## Dairy\n\n", 2, ["- [ ] Milk · added 2026-12-20".to_string()].as_slice()));
        let milk = || (text(&d).unwrap() + &read(&d.join("groceries.md")).unwrap()).matches("Milk").count();
        for key in if food_first { [&a.groceries, &a.key] } else { [&a.key, &a.groceries] } { back(key).unwrap(); assert_eq!(milk(), 1); }
        assert_eq!((text(&d).unwrap().as_str(), read(&d.join("groceries.md")).unwrap().as_str()), (LIST, food));
    }
    assert!(away("Tech", "tech").is_err() && away("Tech", "Food").is_err() && away("Gone", "").is_err());
    // Without its album the list shows itself, as soon as something is on it, and can get a new name.
    write_atomic(&d.join(FILE), "# Shopping\n\n## Tech\n").unwrap();
    let last = load(&d).unwrap().albums.pop().unwrap();
    assert_eq!((last.name.as_str(), last.role.as_str(), last.open), ("Groceries", "groceries", 1));
    change(&d, |t| album_rename(t, "Groceries", "Food")).unwrap();
    assert_eq!(load(&d).unwrap().albums.pop().unwrap().name, "Food");
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn got_it_goes_to_the_closet_only_for_clothes() {
    let d = dir("got");
    fs::create_dir_all(d.join("shopping")).unwrap();
    fs::create_dir_all(d.join("closet")).unwrap();
    fs::write(d.join("shopping/Linen dress.jpg"), "new").unwrap();
    fs::write(d.join("closet/Linen dress.jpg"), "another").unwrap();
    let closet = "# Closet\n\n## Items\n\n- Cream knit [Tops]\n\n## Wishlist\n\n## Outfits\n\n- mine\n";
    write_atomic(&d.join("closet.md"), closet).unwrap();
    write_atomic(&d.join(FILE), LIST).unwrap();
    let raw = &seen(LIST).albums[0].things[0].raw;
    let g = got(&d, 8, raw, "Dresses", now()).unwrap();
    assert_eq!((g.piece.as_str(), g.photo.as_str()), ("- Linen dress [Dresses] · photo Linen dress 2.jpg", "Linen dress 2.jpg"));
    assert!(g.now.starts_with("- [x] Linen dress · £45") && g.now.contains("got 2026-12-20"));
    assert!(read(&d.join("closet.md")).unwrap().contains("- Cream knit [Tops]\n- Linen dress [Dresses] · photo Linen dress 2.jpg\n"));
    ungot(&d, 8, raw, &g).unwrap();
    assert_eq!((read(&d.join("closet.md")).unwrap().as_str(), text(&d).unwrap().as_str(), d.join("closet/Linen dress 2.jpg").exists(), d.join("closet/Linen dress.jpg").exists()), (closet, LIST, false, true));
    let g = got(&d, 15, "- [ ] Headphones · £80 · added 2026-12-13 · why: calls", "", now()).unwrap();
    assert_eq!((g.piece.as_str(), read(&d.join("closet.md")).unwrap().as_str()), ("", closet));
    assert!(got(&d, 15, "- [ ] gone", "", now()).is_err());
    fs::remove_dir_all(&d).unwrap();
}

const CLOSET: &str = "# Closet\n\n## Items\n\n- Cream knit [Tops] · photo knit.jpg\n\n## Wishlist\n\nfor the summer\n- Linen dress [Dresses] · M · https://example.com/linen-dress · photo dress.jpg\n- Leather tote [Bags] · 120\n- Scarf · £15 · got 2026-12-01\n- [Hats]\n\n## Outfits\n\n- mine\n";

#[test]
fn the_wishes_move_once_and_nothing_is_lost() {
    let d = dir("wishes");
    fs::create_dir_all(d.join("closet")).unwrap();
    fs::write(d.join("closet/dress.jpg"), "dress").unwrap();
    write_atomic(&d.join("closet.md"), CLOSET).unwrap();
    assert_eq!(move_wishes(&d).unwrap(), 3);
    let list = text(&d).unwrap();
    assert!(list.contains("- [ ] Linen dress · https://example.com/linen-dress · photo dress.jpg · kind: Dresses · M\n- [ ] Leather tote · £120 · kind: Bags\n- [ ] Scarf · £15 · got 2026-12-01\n\n## Accessories"), "{list}");
    assert_eq!(seen(&list).albums[0].things.iter().map(|t| t.state.as_str()).collect::<String>(), "", "all three are wanted");
    // What nobody understands stays in the closet, and so do the pieces and the words by hand.
    let left = read(&d.join("closet.md")).unwrap();
    assert_eq!(left, "# Closet\n\n## Items\n\n- Cream knit [Tops] · photo knit.jpg\n\n## Wishlist\n\nfor the summer\n- [Hats]\n\n## Outfits\n\n- mine\n");
    assert_eq!((fs::read_to_string(d.join("_closet (old wishes).txt")).unwrap().as_str(), fs::read_to_string(d.join("shopping/dress.jpg")).unwrap().as_str(), d.join("closet/dress.jpg").exists()), (CLOSET, "dress", true));
    // Nothing more to do at the next start.
    assert_eq!((move_wishes(&d).unwrap(), text(&d).unwrap() == list, read(&d.join("closet.md")).unwrap() == left, d.join("_closet (old wishes 2).txt").exists()), (0, true, true, false));
    // An older app on another computer adds a wish later.
    write_atomic(&d.join("closet.md"), &left.replace("for the summer\n", "for the summer\n- Hat · £12\n")).unwrap();
    assert_eq!(move_wishes(&d).unwrap(), 1);
    assert_eq!((names(&seen(&text(&d).unwrap()).albums[0].things), d.join("_closet (old wishes 2).txt").exists()), (vec!["Linen dress", "Leather tote", "Scarf", "Hat"], true));
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn a_move_that_stops_in_the_middle_goes_on_at_the_next_start() {
    let whole = { let d = dir("whole"); write_atomic(&d.join("closet.md"), CLOSET).unwrap(); move_wishes(&d).unwrap(); let r = (text(&d).unwrap(), read(&d.join("closet.md")).unwrap()); fs::remove_dir_all(&d).unwrap(); r };
    // It stops at the first write, then at the second one.
    for stop in [FILE, "closet.md"] {
        let d = dir("stopped");
        write_atomic(&d.join("closet.md"), CLOSET).unwrap();
        assert!(move_with(&d, &|p, t| if p.ends_with(stop) { Err("stopped".into()) } else { write_atomic(p, t) }).is_err());
        assert_eq!((read(&d.join("closet.md")).unwrap().as_str(), fs::read_to_string(d.join("_closet (old wishes).txt")).unwrap().as_str()), (CLOSET, CLOSET), "{stop}: the wishes are still where they were");
        assert_eq!(d.join(FILE).exists(), stop == "closet.md");
        move_wishes(&d).unwrap();
        assert_eq!((text(&d).unwrap(), read(&d.join("closet.md")).unwrap()), whole, "{stop}: each wish is there once");
        assert!(!d.join("_closet (old wishes 2).txt").exists());
        fs::remove_dir_all(&d).unwrap();
    }
    // Two wishes that read the same are two wishes.
    let d = dir("twice");
    write_atomic(&d.join("closet.md"), "## Wishlist\n- Socks\n- Socks\n").unwrap();
    assert!(move_with(&d, &|p, t| if p.ends_with("closet.md") { Err("stopped".into()) } else { write_atomic(p, t) }).is_err());
    move_wishes(&d).unwrap();
    assert_eq!(names(&seen(&text(&d).unwrap()).albums[0].things), ["Socks", "Socks"]);
    // With no album for clothes they wait for one.
    write_atomic(&d.join(FILE), "# Shopping\n\n## Tech\n").unwrap();
    write_atomic(&d.join("closet.md"), "## Wishlist\n- Hat\n").unwrap();
    move_wishes(&d).unwrap();
    assert_eq!(names(&seen(&text(&d).unwrap()).loose), ["Hat"]);
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn what_is_said_finds_its_place() {
    let albums = seen("## Clothes\n\n## Tech\n\n## Home & garden\n\n## Groceries\n").albums;
    let sort = |items: &[&str]| { let s = sort_in(&albums, items.iter().map(|i| i.to_string()).collect()); (s.food, s.things) };
    let to = |all: &[(&str, &str)]| all.iter().map(|(n, a)| (n.to_string(), a.to_string())).collect::<Vec<_>>();
    assert_eq!(sort(&["Milk", "Headphones", "Eggs"]), (vec!["Milk".into(), "Eggs".into()], to(&[("Headphones", "Tech")])));
    assert_eq!(sort(&["Milk", "A lamp to my home & garden list"]), (vec![], to(&[("Milk", "Home & garden"), ("A lamp", "Home & garden")])), "the album that is named takes them all");
    assert_eq!(sort(&["Batteries to groceries"]), (vec!["Batteries".into()], vec![]));
    assert_eq!(sort(&["Present to Sam"]).0.len() + sort(&["Present to Sam"]).1.len(), 1);
    assert_eq!(sort(&["https://shop.example/milk"]), (vec![], to(&[("https://shop.example/milk", "")])), "a link waits for its album");
    assert_eq!(sort(&["  ", ""]), (vec![], vec![]));
    let to = |name: &str, album: &str| album_for(&albums, name, album);
    assert_eq!((to("Headphones", ""), to("Odd thing", ""), to("Odd thing", "home & garden")), (Ok("Tech".into()), Ok(String::new()), Ok("Home & garden".into())));
    assert!(to("Milk", "Groceries").is_err() && to("Rug", "Rugs").unwrap_err().ends_with("There are: Clothes, Tech, Home & garden, Groceries."));
}

#[test]
fn a_link_fills_only_what_is_empty() {
    let d = dir("link");
    let new = |t: &Typed| change(&d, |x| add(x, "Tech", t, now())).unwrap();
    let p = new(&Typed { link: "https://shop.example/linen-dress".into(), ..Default::default() });
    assert_eq!(read_link(&d, p.line, &p.raw).unwrap(), "- [ ] Linen dress · £45 · https://shop.example/linen-dress · photo Linen dress.jpg · added 2026-12-20");
    let p = new(&Typed { link: "https://shop.example/other".into(), name: "My dress".into(), price: "30".into(), ..Default::default() });
    assert_eq!(read_link(&d, p.line, &p.raw).unwrap(), "- [ ] My dress · £30 · https://shop.example/other · photo My dress.jpg · added 2026-12-20");
    // A shop that is not asked leaves the row as it is, and a row that went leaves no picture behind.
    let p = new(&Typed { link: "https://www.amazon.co.uk/dp/1".into(), ..Default::default() });
    let was = text(&d).unwrap();
    assert!(read_link(&d, p.line, &p.raw).is_err() && read_link(&d, 0, "- [ ] No link").is_err());
    assert_eq!((text(&d).unwrap() == was, thing(0, &p.raw).unwrap().unnamed), (true, true));
    assert!(read_link(&d, 5, "- [ ] shop.example · https://shop.example/gone").is_err());
    assert_eq!(fs::read_dir(d.join("shopping")).unwrap().count(), 2);
    fs::remove_dir_all(&d).unwrap();
}
