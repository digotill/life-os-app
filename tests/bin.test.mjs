// PC > Bin: the sections, the words, the order, where everything stands on the long page, and that a bin is emptied by one button alone.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { AT_ONCE, FILMS, PICTURES, backLine, binOf, chunks, emptyAsk, emptyLine, endOf, find, formatOf, halves, hasPicture, inOrder, inSight, kindOf, leftOf, many, nearOf, ofLife, placeOf, readAt, sections, spot, stand, titleOf, whenOf, wordsOf } from "../src/lib/pc/bin-logic.ts";

const read = (f) => readFileSync(new URL(`../${f}`, import.meta.url), "utf8");
let n = 0;
const thing = (name, more = {}) => ({ key: `C-${++n}`, name, from: "Downloads", at: 0, size: 10, folder: false, day: "", left: null, text: "", lines: 0, ...more });

test("each thing has its section and its format", () => {
  const is = (t, kind, format) => assert.deepEqual([kindOf(t), formatOf(t)], [kind, format], t.name);
  is(thing("IMG_1.HEIC"), "photos", "HEIC"); is(thing("Kart.mp4"), "videos", "MP4"); is(thing("a.flac"), "music", "FLAC"); is(thing("Lease.pdf"), "documents", "PDF");
  is(thing("setup.exe"), "apps", "EXE"); is(thing("a.zip"), "other", "ZIP"); is(thing("no ending"), "other", "File"); is(thing(".gitignore"), "other", "GITIGNORE");
  is(thing("photos.png", { folder: true }), "folders", "Folder"); // a folder may be named like a picture
  is(thing("Notes 3. draft two"), "other", "File"); is(thing("trip.2024"), "other", "File");
  is(thing("2026-12-10", { folder: true, day: "2026-12-10" }), "life", "Folder");
  assert.equal(endOf("a.tar.GZ"), "gz");
});

test("the bin of Life OS: lines and notes under their own heading, a photo with the photos", () => {
  const row = (more) => ofLife({ id: "L-1", name: "todo.md", from: "01_Personal/Life OS", day: "2026-12-20", time: "14:05", left: 5, kept: "x", size: 90, text: "", lines: 0, ...more });
  const line = row({ text: "Call the plumber", lines: 3 });
  const own = thing("todo.md", { from: "Life OS files/01_Personal/Life OS/notes", left: 5 }); // another folder than OneDrive
  assert.deepEqual([kindOf(own), placeOf(own)], ["life", "Life OS/notes"]);
  assert.deepEqual([kindOf(line), titleOf(line), formatOf(line), placeOf(line), binOf(line)], ["life", "Call the plumber", "3 lines", "Life OS/todo", "In the bin of Life OS, 5 days left"]);
  assert.deepEqual([kindOf(row({ name: "Tea timer", from: "01_Personal/Life OS/tools", folder: true })), formatOf(row({ name: "Tea timer", from: "01_Personal/Life OS/tools", folder: true }))], ["life", "Folder"], "a tool of Make");
  assert.equal(kindOf(row({ name: "Packing.md", from: "01_Personal/Life OS/lists" })), "life");
  assert.equal(kindOf(row({ name: "Packing.md", from: "01_Personal/Life OS old" })), "documents"); // another folder that begins alike
  const photo = row({ name: "cat.jpg", from: "02_Files/Photos" });
  assert.deepEqual([kindOf(photo), placeOf(photo), hasPicture(photo), hasPicture(line)], ["photos", "OneDrive/02_Files/Photos", true, false]);
  assert.equal(new Date(photo.at).getHours(), 14);
  assert.deepEqual([leftOf(0), leftOf(1), leftOf(4)], ["goes today", "1 day left", "4 days left"]);
});

test("a section with nothing in it is not there, and what the PIN opened stands first", () => {
  const l = [thing("a.zip"), thing("b.png"), thing("c.mp4"), thing("d.png")], secret = [thing("s.jpg"), thing("A document")];
  assert.deepEqual(sections(l, true).map((s) => [s.id, s.wall, s.items.length, s.size]), [["photos", true, 2, 20], ["videos", true, 1, 10], ["other", false, 1, 10]]);
  assert.deepEqual(sections(l, true, secret).slice(0, 2).map((s) => [s.id, s.items.map((t) => t.name)]), [["secret", ["s.jpg"]], ["secrets", ["A document"]]]);
  assert.ok(sections(l, false, secret).every((s) => !s.wall)); // a phone gets no pictures
  assert.deepEqual(sections([], true), []);
});

test("the newest first, and finding by name, place and format", () => {
  const l = [thing("b 10.png", { at: 1, size: 5 }), thing("b 9.png", { at: 3, size: 1 }), thing("Ábc.txt", { at: 2, size: 9, from: "Desktop/Trip" })], names = (x) => x.map((t) => t.name);
  assert.deepEqual(names(inOrder(l)), ["b 9.png", "Ábc.txt", "b 10.png"]);
  const w = wordsOf(l);
  assert.deepEqual(names(find(l, w, " ABC ")), ["Ábc.txt"]);
  assert.deepEqual(names(find(l, w, "trip txt")), ["Ábc.txt"]);
  assert.equal(find(l, w, "zzz").length, 0);
  assert.equal(find(l, w, "  "), l);
});

test("its words: the day, a long name, a long place", () => {
  const now = new Date(2026, 11, 25, 9).getTime(), at = (...d) => new Date(2026, ...d).getTime();
  assert.equal(whenOf(at(11, 25, 0, 5), now), "today 00:05");
  assert.deepEqual([whenOf(at(11, 24, 23, 59), now), whenOf(at(11, 24, 23, 59), now, true)], ["yesterday 23:59", "yesterday"]);
  assert.deepEqual([whenOf(at(11, 3), now), whenOf(new Date(2025, 11, 3).getTime(), now), whenOf(0, now)], ["3 Dec", "3 Dec 2025", "day not known"]);
  assert.deepEqual(halves("Screenshot 2026-12-24 204512.png"), ["Screenshot 2026-12-24 204", "512.png"]);
  assert.deepEqual(halves("short.png"), ["short.png", ""]);
  assert.equal(halves("a name with no format at all")[1], "all");
  assert.equal(nearOf(thing("x", { from: "OneDrive/03_Gaming/Clips/Tiny Game" })), "…/Clips/Tiny Game");
  assert.equal(nearOf(thing("x", { from: "Pictures/Trips" })), "Pictures/Trips");
  assert.deepEqual([many(1), many(20000)], ["1 thing", "20,000 things"]);
});

test("the calm line says where things went, which got a new name, and what stayed", () => {
  const a = thing("a.png"), b = thing("b.png"), all = new Map([a, b].map((t) => [t.key, t])), ok = (t, name = t.name, folder = "Downloads") => ({ key: t.key, name, folder, error: "" });
  assert.equal(backLine([ok(a)], all), "“a.png” is back in Downloads.");
  assert.equal(backLine([ok(a, "a (2).png")], all), "“a.png” is back in Downloads as “a (2).png”, because its old name is taken.");
  assert.equal(backLine([ok(a), ok(b)], all), "2 things are back in Downloads.");
  assert.equal(backLine([ok(a), ok(b, "b (2).png", "Desktop")], all), "2 things are back where they were. 1 got a new name, because the old one is taken.");
  assert.equal(backLine([ok(a), { key: b.key, name: "", folder: "", error: "The disk is full." }], all), "“a.png” is back in Downloads. “b.png”: The disk is full.");
  assert.equal(backLine([a, b].map((t) => ({ key: t.key, name: "", folder: "", error: "It is not in the bin any more." })), all), "2 things did not go back. The first one, “a.png”: It is not in the bin any more.");
});

test("the question before the bin is emptied says how many, how large, and that private things go too", () => {
  assert.deepEqual(emptyAsk(230, 2 * 2 ** 30, 0), ["Delete all 230 things in the bin for good?", "2.0 GB. The Windows bin and the bin of Life OS are emptied. This cannot be undone."]);
  assert.deepEqual(emptyAsk(0, 0, 1), ["Delete the one thing in the bin for good?", "The Windows bin and the bin of Life OS are emptied, with 1 private thing. This cannot be undone."]);
  assert.match(emptyAsk(4, 2 * 2 ** 30, 2)[1], /^More than 2\.0 GB\./);
  const blind = emptyAsk(4, 2 * 2 ** 30, 0, true); // the Windows bin did not open: "all 4 things" would be a wrong promise
  assert.ok(!/\d/.test(blind.join("")) && /there can be more in it than you see here/.test(blind[1]));
  assert.deepEqual([emptyLine(0), emptyLine(1)], ["The bin is empty now.", "1 thing stays, because another program uses it. Close it and empty the bin again."]);
});

test("everything has its place on the page, and only what is near the screen is built", () => {
  const l = [...Array.from({ length: 19_990 }, (_, i) => thing(`${i}.png`, { at: i })), ...Array.from({ length: 10 }, (_, i) => thing(`${i}.pdf`))];
  const before = performance.now(), { at, total } = stand(sections(l, true), 1256), took = performance.now() - before;
  assert.ok(took < 1000, `${took} ms`);
  const [p, d] = at;
  assert.deepEqual([p.cols, d.cols, p.from, d.from], [5, 3, 0, 19_990]);
  assert.ok(p.end < d.top && d.end <= total);
  for (const top of [0, 5000, p.end - 300, total - 900]) {
    const seen = at.flatMap((s) => { const [a, b] = inSight(s, top, top + 900); return Array.from({ length: b - a }, (_, i) => ({ s, ...spot(s, a + i) })); });
    assert.ok(seen.length > 0 && seen.length < 40, `${seen.length} at ${top}`);
    // nothing that touches the screen is left out
    for (const s of at) for (let i = Math.max(0, Math.floor((top - s.body) / s.step - 3) * s.cols); i < Math.min(s.sec.items.length, ((top + 900 - s.body) / s.step + 3) * s.cols); i++) {
      const y = spot(s, i).y;
      if (y + s.h > top && y < top + 900) assert.ok(seen.some((x) => x.s === s && x.y === y && x.x === spot(s, i).x), `${s.sec.id} ${i} at ${top}`);
    }
  }
  assert.deepEqual([readAt(at, 0).sec.id, readAt(at, d.top + 1).sec.id, readAt([], 5)], ["photos", "documents", undefined]);
  assert.equal(stand(sections(l, true), 358).at[0].cols, 2); // two pictures beside each other on a phone
  assert.deepEqual(stand([], 900), { at: [], total: 0 });
  assert.deepEqual(chunks([1, 2, 3], 2), [[1, 2], [3]]);
});

test("the page and Rust agree: which files have a picture, and how many go back at once", () => {
  const pics = read("src-tauri/src/pc/bin/pics.rs"), list = (name) => [...pics.match(new RegExp(`const ${name}:[^=]*= &\\[(.*?)\\];`, "s"))[1].matchAll(/"([a-z0-9]+)"/g)].map((m) => m[1]);
  const own = [...pics.match(/const OWN:[^=]*= &\[(.*?)\];/s)[1].matchAll(/\("(\w+)",/g)].map((m) => m[1]);
  assert.deepEqual([...own, ...list("ASK")].sort(), [...PICTURES].sort());
  assert.deepEqual(list("FILMS").sort(), [...FILMS].sort());
  assert.match(read("src-tauri/src/pc/bin.rs"), new RegExp(`\\b${AT_ONCE}\\b`));
});

test("only the button behind its question empties a bin, and nothing starts a thing, or writes its name down", () => {
  const page = ["src/routes/pc/bin/+page.svelte", "src/lib/pc/bin.ts", "src/lib/pc/BinLook.svelte", "src/lib/pc/BinWall.svelte", "src/lib/pc/BinPic.svelte", "src/lib/pc/BinSecret.svelte"].map(read).join("\n");
  const rust = ["bin.rs", ...["back", "look", "pics", "read", "rules", "serve"].map((f) => `bin/${f}.rs`)].map((f) => read(`src-tauri/src/pc/${f}`).split(/#\[cfg\(test\)\]\s*(?:pub\(crate\) )?mod /)[0]).join("\n");
  assert.doesNotMatch(page, /localStorage|console\.|openPath|open_path|"clip_open"|"open_/);
  assert.equal(page.match(/emptyBins\(/g).length, 1); // in empty(), which only the question calls
  assert.equal(page.match(/onclick=\{empty\}/g).length, 1);
  assert.match(rust, /else if !crate::apps::pretend\(\) && !cfg!\(test\) \{[^\n]*\n[^\n]*SHEmptyRecycleBinW\(/); // never in a test
  assert.doesNotMatch(rust, /DeleteItem|println!|eprintln!|dbg!|crate::log|log::/);
  assert.deepEqual([...new Set(page.match(/"bin_\w+"/g))].sort(), ['"bin_back"', '"bin_empty"', '"bin_list"', '"bin_peek"', '"bin_private"', '"bin_restore"', '"bin_windows"']);
});

test("Jarvis, Ask and Search have no way to the page's list", () => {
  for (const f of ["jarvis.rs", "jarvis_more.rs", "jarvis_do.rs", "jarvis_read.rs", "jarvis_tools.rs", "ask.rs", "search.rs", "foryou.rs"]) {
    assert.doesNotMatch(read(`src-tauri/src/${f}`), /pc::bin|recycle::(bin_list|list)\b|bin_windows|Recycle\.Bin/, f);
  }
});
