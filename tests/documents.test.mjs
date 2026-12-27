// The papers of Documents show nowhere without the PIN. This test reads the code for every place that could name one, so a new
// place has to be looked at and written here. The files, the key, Search, Ask and Jarvis are tested in Rust, in documents/tests.rs.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { bellLine, endsSays, inOrder } from "../src/lib/documents/logic.ts";
import { items, onPill, quiet } from "../src/lib/shell/bell-logic.ts";
import { AREAS, PAGES } from "../src/lib/nav.ts";
import { SAY } from "../src/lib/tutorial/pages.ts";

const files = (dir, kind) => fs.readdirSync(new URL(`../${dir}`, import.meta.url), { recursive: true }).map((f) => String(f).replaceAll("\\", "/")).filter((f) => kind.test(f)).map((f) => [f, fs.readFileSync(new URL(`../${dir}/${f}`, import.meta.url), "utf8")]);
const rust = files("src-tauri/src", /\.rs$/).filter(([f]) => f !== "documents/tests.rs").map(([f, t]) => [f, t.split(/#\[cfg\(test\)\]\s*(?:pub\(crate\) )?mod /)[0]]);
const ui = files("src", /\.(ts|svelte)$/).filter(([f]) => !f.startsWith("lib/dev/"));
const where = (list, what) => list.filter(([, t]) => what.test(t)).map(([f]) => f).sort();
const text = (list, f) => list.find(([name]) => name === f)[1];
const mine = ["lib/documents/Door.svelte", "lib/documents/Sheet.svelte", "lib/documents/api.ts", "routes/plan/documents/+page.svelte"];

test("only its own page asks for the papers, and the bell for days", () => {
  assert.deepEqual(where(ui, /["'`]documents_/), ["lib/documents/api.ts", "lib/shell/Bell.svelte"]);
  assert.deepEqual([...text(ui, "lib/shell/Bell.svelte").matchAll(/documents_\w+/g)].map((m) => m[0]), ["documents_due"]);
  assert.deepEqual(where(ui, /documents\/api|documents\/Sheet|["']\.\/api["']/).filter((f) => /documents/.test(f) || /documents\//.test(text(ui, f))), [...mine.filter((f) => f !== "lib/documents/api.ts"), "routes/pc/bin/+page.svelte"].sort());
  // The Bin takes only the part that makes a screenshot black while private things are open.
  assert.match(text(ui, "routes/pc/bin/+page.svelte"), /import \{ blackOut \} from "\$lib\/documents\/api";/);
});

test("no other program part reads them: not Search, Ask, For you, Jarvis, a log or a call to a model", () => {
  // lib.rs lists the commands, private.rs passes the PIN and the lock on, and the health check asks what it must leave alone.
  // The Bin keeps the papers and what they came from shut (pc/bin/rules.rs). It asks for sizes, and lends the part that draws a PDF.
  const bin = ["pc/bin.rs", "pc/bin/look.rs", "pc/bin/rules.rs", "pc/bin/serve.rs"];
  assert.deepEqual(where(rust, /\bdocuments::|_documents\b|documents\.(key|due|code)/), ["documents/mod.rs", "health.rs", "lib.rs", ...bin, "private.rs", "recycle.rs"]);
  assert.deepEqual([...new Set([...bin, "recycle.rs"].flatMap((f) => [...text(rust, f).matchAll(/documents::(\w+)/g)].map((m) => m[1])))].sort(), ["before", "pdf", "sizes"]);
  assert.deepEqual([...new Set([...text(rust, "health.rs").matchAll(/documents::(\w+)/g)].map((m) => m[1]))], ["owns"]);
  const used = [...text(rust, "private.rs").matchAll(/documents::(\w+)/g)].map((m) => m[1]);
  assert.deepEqual([...new Set(used)].sort(), ["forget", "new_pin", "unlocked"]);
  for (const f of ["documents/mod.rs", "documents/lock.rs", "documents/pdf.rs"]) {
    assert.doesNotMatch(text(rust, f), /println!|eprintln!|dbg!|log::|\blog\(|Command::new|ureq|claude::|said::|clipboard/, f);
  }
  // The files are in a folder that begins with "_": what Search, Ask, the lists and Jarvis leave out by its name (notes::hidden).
  assert.match(text(rust, "documents/mod.rs"), /root\(\)\.join\("_documents"\)/);
  assert.match(text(rust, "jarvis_read.rs"), /small\.iter\(\)\.any\(\|n\| hidden\(n\)/);
});

test("the phone has no way to them: each command is refused by name, and there is no page", () => {
  const table = files("src-tauri/src/link", /^table\.rs$/)[0][1], allowed = table.split(/#\[cfg\(test\)\]/)[0];
  assert.doesNotMatch(allowed, /documents?_/);
  const commands = [...text(rust, "lib.rs").matchAll(/documents::(documents_\w+)/g)].map((m) => m[1]);
  assert.ok(commands.length >= 16);
  for (const c of commands) assert.match(table, new RegExp(`"${c}"`), c);
  assert.match(text(ui, "lib/nav.ts"), /if \(onPhone\)[^\n]*"\/plan\/documents"/);
  assert.match(text(ui, "lib/shell/Bell.svelte"), /onPhone\(\) \? null : invoke<Due\[\]>\("documents_due"\)/);
});

test("nothing can be copied out of the page, so the clipboard and its history never get a paper", () => {
  for (const f of ["lib/documents/Sheet.svelte", "routes/plan/documents/+page.svelte"]) {
    const t = text(ui, f);
    assert.match(t, /oncopy=\{stop\} oncut=\{stop\} ondragstart=\{stop\}/, f);
    assert.match(t, /const stop = \(e: Event\) => e\.preventDefault\(\);/, f);
    for (const img of t.match(/<img[^>]*>/g) ?? []) assert.match(img, /draggable="false"/, f);
  }
  for (const f of mine) assert.doesNotMatch(text(ui, f), /clipboard|execCommand/i, f);
});

test("no name goes into a log, an address, a title or the storage of the window", () => {
  for (const f of [...mine, "lib/documents/logic.ts"]) assert.doesNotMatch(text(ui, f), /console\.|localStorage|sessionStorage|Storage|goto\(|pushState|replaceState|document\.title|remember\(/, f);
  assert.match(text(ui, "routes/plan/documents/+page.svelte"), /<Skeleton lines=\{3\} h=\{240\} \/>/, "a Skeleton with an id keeps the height of the page");
  assert.match(text(ui, "routes/plan/documents/+page.svelte"), /offerBack\("Deleted", "a document"/);
});

const photos = () => text(ui, "routes/photos/[[view=albums]]/+page.svelte");
test("the page locks when it is left, when you go away, and after five minutes like the private photos", () => {
  const t = text(ui, "routes/plan/documents/+page.svelte");
  assert.match(t, /beforeOut\(\(stays\) => \{ shut\(\); if \(stays\) load\(\); \}\)/); // it hears of a change of the other half too
  for (const page of [t, photos()]) assert.match(page, /addEventListener\("private-lock", other\)/); // side by side, one lock shuts both
  // The app says when: made small, closed, the idle screen, Win+L, sleep. The two pages behind the PIN hear it, and lock with it.
  const lib = text(rust, "lib.rs"), away = text(rust, "away.rs");
  assert.match(t, /const leave = \(\) => shut\(\)\.then\(load\)/);
  // A PIN that is typed and not sent goes with it.
  assert.match(t, /function shut\(\) \{[^}]*door\?\.clear\(\);/);
  assert.match(photos(), /function shut\(\) \{[\s\S]{0,260}pin = pin2 = oldPin = "";/);
  for (const page of [t, photos()]) assert.match(page, /getCurrentWindow\(\)\.listen\("private-lock", leave\)/);
  assert.match(photos(), /const leave = \(\) => \{ if \(vault\.open \|\| view === "private"\) shut\(\); \}/);
  assert.match(text(rust, "private.rs"), /a\.emit\("private-lock", \(\)\)/);
  assert.match(lib, /if low && !was \{ private::shut\(/);
  assert.match(text(rust, "closing.rs"), /DOOR\.ends\(\);\s+hide\(&app\);\s+crate::private::private_lock\(\);/);
  assert.match(lib, /away::watch\(&w\);/);
  assert.match(away, /WTS_SESSION_LOCK[\s\S]*PBT_APMSUSPEND[\s\S]*private::shut\(/);
  assert.match(text(ui, "lib/idle/away.svelte.ts"), /idle\.open = true;\s+if \(!onPhone\(\)\) invoke\("private_shut"\)/);
  assert.match(t, /setTimeout\(\(\) => shut\(\)\.then\(load\), 5 \* 60_000\)/);
  assert.match(text(rust, "private.rs"), /OPEN_FOR: Duration = Duration::from_secs\(5 \* 60\)/);
  assert.match(text(rust, "private.rs"), /pub fn private_lock\(\) \{ close\(\); crate::documents::forget\(\); \}/);
  assert.match(t, /await blackOut\(true\);[^\n]*\n[^\n]*\n[\s\S]{0,260}await load\(\);/, "black for a screenshot before the first paper shows");
});

test("the tutorial stays out, and the menu has the page under Plan", () => {
  assert.equal(PAGES.find((p) => p.href === "/plan/documents")?.shut, true);
  assert.equal(SAY["/plan/documents"], undefined);
  assert.deepEqual(AREAS.find((a) => a.id === "plan").subs.map((s) => s.label), ["To-do", "Focus", "Travel", "Documents"]);
});

const doc = (name, ends, from) => ({ id: name, name, kind: "Medical", ends, from, what: "jpg", size: 1, added: "", small: "" });

test("the bell says the same words for every paper: no name, no kind, no number and no time", () => {
  const papers = [{ from: "2026-12-01", ends: "2027-01-14" }];
  const line = (o = {}) => items({ now: new Date(2026, 11, 24, 9), today: "2026-12-24", events: [], journalToday: true, habitsLeft: [], births: [], backup: null, backupKnown: false, off: () => false, papers, ...o });
  assert.deepEqual(line(), [{ key: "document 1 soon", kind: "document", title: "A paper ends soon", sub: "", href: "/plan/documents" }]);
  assert.deepEqual(line({ off: (h) => h === "/plan/documents" }), []);
  assert.deepEqual(line({ papers: [] }), []);
  // No small message under the bell, and nothing on the pill.
  assert.ok(quiet("document 1 soon") && !quiet("journal 2026-12-24") && !onPill("document 1 soon", {}));
  // A passport 8 months before its end, a card 3 weeks before, one that ended, and all three.
  const passport = { from: "2026-12-01", ends: "2027-09-01" }, ended = { from: "2026-06-01", ends: "2026-12-20" };
  for (const due of [[passport], papers, [ended], [passport, ...papers, ended]]) { const l = bellLine(due, "2026-12-24"); assert.deepEqual([l.title, l.sub], ["A paper ends soon", ""]); }
  assert.equal(bellLine([passport], "2026-12-24").key, bellLine(papers, "2026-12-24").key, "what the window keeps tells no early start either");
  assert.equal(bellLine([{ from: "2026-12-25", ends: "2027-02-25" }], "2026-12-24"), null);
  // Hidden once, it comes back when it is close and when it has ended.
  const key = (today) => bellLine(papers, today).key;
  assert.deepEqual(["2026-12-01", "2026-12-31", "2027-01-14", "2027-01-15"].map(key), ["document 1 soon", "document 1 close", "document 1 close", "document 1 past"]);
});

test("the code comes before the first paper, and the page says what the PIN cannot do", () => {
  const t = text(ui, "routes/plan/documents/+page.svelte"), door = text(ui, "lib/documents/Door.svelte"), sheet = text(ui, "lib/documents/Sheet.svelte");
  assert.match(t, /disabled=\{adding \|\| !lock\?\.kept\} onclick=\{\(\) => add\(\)\}/);
  assert.ok(t.match(/A new PC or a new Windows needs this code\. The PIN alone is not enough\./g).length >= 3, "the first step, the card and the paper");
  assert.match(text(rust, "documents/mod.rs"), /pub fn documents_add\(window: tauri::WebviewWindow\) -> R<Vec<String>> \{\s+key_for_new\(\)\?;/, "not only the button says no");
  assert.match(t, /in the bin until you empty the bin/);
  assert.match(door, /A PIN of 8 or more signs is safer\./);
  assert.match(sheet, /sure\.hit\("it", \(\) => \{ over = true; ondelete\(doc\); \}\)/);
  assert.match(sheet, /A deleted paper can come back for 7 days\./);
  assert.match(text(rust, "documents/mod.rs"), /const GONE_DAYS: u64 = 7;/);
});

test("what ends first stands first once its reminder started, the rest by name", () => {
  const all = [doc("A", "", ""), doc("B", "2027-02-01", "2026-12-01"), doc("C", "2028-01-01", "2027-11-01"), doc("D", "2027-01-02", "2026-11-02")];
  assert.deepEqual(inOrder(all, "2026-12-24").map((d) => d.name), ["D", "B", "A", "C"]);
  assert.deepEqual([endsSays("2026-12-24", "2026-12-24"), endsSays("2026-12-23", "2026-12-24"), endsSays("", "2026-12-24"), endsSays("2027-05-24", "2026-12-24")], ["Ends today", "Ended yesterday", "", "Ends in 5 months"]);
});
