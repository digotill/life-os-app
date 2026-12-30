// A photo, screenshot, clip or album behind the PIN shows nowhere without it. This test reads the code for every place that
// could name one, so a new place has to be looked at and written here. What the files do is tested in Rust, in hide.rs and private.rs.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const files = (dir, kind) => fs.readdirSync(new URL(`../${dir}`, import.meta.url), { recursive: true }).map((f) => f.replaceAll("\\", "/")).filter((f) => kind.test(f)).map((f) => [f, fs.readFileSync(new URL(`../${dir}/${f}`, import.meta.url), "utf8")]);
const rust = files("src-tauri/src", /\.rs$/).map(([f, t]) => [f, t.split(/#\[cfg\(test\)\]\s*(?:pub\(crate\) )?mod /)[0]]), ui = files("src", /\.(ts|svelte)$/);
const where = (list, what) => list.filter(([, t]) => what.test(t)).map(([f]) => f).sort();
const text = (list, f) => list.find(([name]) => name === f)[1];

test("only the page of the photos asks for what is hidden", () => {
  const pages = ui.filter(([f]) => !/^lib\/dev\//.test(f));
  assert.deepEqual(where(pages, /["']private_(list|unlock|album|restore|undo)/), ["lib/media/library.ts"]);
  assert.deepEqual(where(pages, /\bprivateList\(/), ["routes/photos/[[view=albums]]/+page.svelte"]);
});

test("the phone has no way to it: not one private command is allowed, and each is refused by name", () => {
  const table = text(files("src-tauri/src/link", /^table\.rs$/), "table.rs");
  const allowed = table.split(/#\[cfg\(test\)\]/)[0];
  assert.doesNotMatch(allowed.replace(/\/\/.*$/gm, ""), /"private_(list|unlock|hide|restore|undo|album)/);
  const commands = [...text(rust, "lib.rs").matchAll(/private::(private_\w+)/g)].map((m) => m[1]);
  assert.ok(commands.length >= 10);
  for (const c of commands) assert.match(table, new RegExp(`"${c}"`), c);
});

test("a phone that comes back asks again for every list that could name a hidden thing", () => {
  const [, re] = text(ui, "lib/link/door.ts").match(/freshPhotos[\s\S]*?\/(\^\([^/]+\))\/\.test\(read\.cmd\)/);
  for (const cmd of ["photos_scan", "photos_cached", "albums_list", "clips_scan"]) assert.match(cmd, new RegExp(re));
});

test("Journal, Focus, Shopping and Jarvis have no way to a hidden thing", () => {
  // The pages: only the recap of the week, this day in other years and an earlier day of the journal show photos, from the saved scan, and a hide takes the photo out of that scan (hide.rs).
  const pages = ui.filter(([f]) => /^(lib\/(mind|home|wellbeing|shopping)\/|lib\/focus|routes\/(journal|jarvis|wellbeing|shopping|plan\/focus)\/)/.test(f));
  assert.ok(["lib/mind/Recap.svelte", "lib/mind/jarvis.svelte.ts", "routes/plan/focus/+page.svelte", "routes/shopping/+page.svelte"].every((f) => pages.some(([n]) => n === f)));
  assert.deepEqual(where(pages, /["'](private|albums?|photos?|clips|library|media)_|media\/(library|things|lists)/).sort(), ["lib/mind/DayBits.svelte", "lib/mind/OtherYears.svelte", "lib/mind/Recap.svelte", "lib/wellbeing/find.svelte.ts"]); // the last one takes only `url` of it, for the pictures of recipes
  assert.match(text(pages, "lib/wellbeing/find.svelte.ts"), /import \{ url \} from "\$lib\/media\/library";/);
  for (const f of ["lib/mind/DayBits.svelte", "lib/mind/OtherYears.svelte", "lib/mind/Recap.svelte"]) assert.match(text(pages, f), /import \{ photosCached, url \} from "\$lib\/media\/library";/);
  // The programs behind them. Jarvis asks one thing: whether the private photos are open, and then no picture leaves.
  for (const f of ["mind.rs", "home.rs", "shop.rs", "calendar.rs", "jarvis_more.rs"]) {
    const used = text(rust, f).match(/\b(photos|albums|hide|library|previews|private|recycle::bin)::\w+|_private|gaming\(/g) ?? [];
    assert.deepEqual(used, f === "jarvis_more.rs" ? ["private::private_state"] : [], f);
  }
  assert.match(text(rust, "jarvis_more.rs"), /if private_open \{ return Err/);
});

test("the Undo bar and the notes in the page never say a hidden name", () => {
  const things = text(ui, "lib/media/things.ts"), add = text(ui, "lib/media/AddTo.svelte");
  assert.match(things, /offerBack\(verb, d\.n && d\.n === filesOf\(items\)\.length \? countSays\(items\) : d\.n \? `\$\{d\.n\} of them` : "the album"/);
  assert.match(add, /if \(secret\) offerBack\("Added", `\$\{fresh\.length\} to an album`/);
});

test("nothing about it goes to a log or into the storage of the window", () => {
  for (const f of ["hide.rs", "private.rs", "albums.rs"]) assert.doesNotMatch(text(rust, f), /println!|eprintln!|log::|\blog\(/, f);
  for (const f of ["lib/media/things.ts", "lib/media/AddTo.svelte", "lib/media/AlbumWall.svelte"]) assert.doesNotMatch(text(ui, f), /console\.|Storage\.setItem|Storage\[/, f);
});

test("the app says it honestly: what is encrypted, what is only hidden, and what can still be read", () => {
  const page = text(ui, "routes/photos/[[view=albums]]/+page.svelte");
  assert.match(page, /vault\.lock === "on" \? "What you make private shows only here, and is encrypted\. In OneDrive only its month, file name and size can be read\." : "[^"]*not encrypted yet: File Explorer and OneDrive still open it\."/);
  // "Encrypted" is never said while one file still waits for its lock, open or shut.
  assert.match(page, /vault\.lock !== "on" \? "Hidden with a PIN, not encrypted yet\." : vault\.left \? "Not all of it is encrypted yet\." : "Encrypted\."/);
  assert.match(page, /vault\.lock === "on" && vault\.left \? `[^`]*not encrypted yet\./);
  assert.match(text(rust, "private.rs"), /let left = if lock == vault::Lock::On \{ left_open\(&\|_\| true\) \}/);
  // The key never gets near a log, and the way to the rescue file is not one of the phone.
  assert.doesNotMatch(text(rust, "vault.rs"), /println!|eprintln!|log::|\blog\(/);
  const table = fs.readFileSync(new URL("../src-tauri/src/link/table.rs", import.meta.url), "utf8");
  for (const c of ["private_rescue_save", "private_rescue_use"]) assert.match(table, new RegExp(`"${c}"`));
  assert.doesNotMatch(page, /\b(secure|safe from|protected|vault is)\b/i);
});
