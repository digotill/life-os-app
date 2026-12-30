// A paired phone may call only what link/table.rs allows. A page that calls anything else hides it there: onPhone(), or its own look at the same mark.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const read = (f) => fs.readFileSync(new URL("../" + f, import.meta.url), "utf8");
const names = (text, re) => new Set([...text.matchAll(re)].map((m) => m[1]));

const table = read("src-tauri/src/link/table.rs"), lib = read("src-tauri/src/lib.rs"), door = read("src/lib/link/door.ts");
const allowed = names(table.slice(table.indexOf("\ntable! {"), table.indexOf("#[cfg(test)]")), /\b([a-z][a-z0-9_]+)\(/g);
const all = names(lib.slice(lib.indexOf("generate_handler!["), lib.indexOf("])", lib.indexOf("generate_handler!["))), /::([a-z0-9_]+)\s*[,\]]/g);
// The door answers these on the phone itself.
const here = new Set([...names(door.slice(door.indexOf("const HERE"), door.indexOf("const ACCEPT")), /[\s{]([a-z][a-z0-9_]+):/g), ...names(door, /cmd === "([a-z0-9_]+)"/g)]);
const refused = [...all].filter((c) => !allowed.has(c) && !here.has(c) && !/^(cover_|thumb_save)/.test(c));

// Files that only pass a call on, and the page or part that hides it.
const HIDDEN_BY = {
  "lib/life/here.svelte.ts": "routes/travel/+page.svelte", // and Settings, whose card says onPhone
  "lib/life/places.svelte.ts": "routes/map/+page.svelte", // and the event card, which asks onPhone too
  "lib/map/Map.svelte": "routes/map/+page.svelte",
  "lib/people/api.ts": "routes/people/+page.svelte",
  "lib/pc/Pet.svelte": "routes/pc/cat/+page.svelte",
  "lib/pc/bin.ts": "routes/pc/bin/+page.svelte",
  "lib/calendar/store.svelte.ts": "lib/calendar/Gate.svelte",
  "lib/calendar/home.svelte.ts": "lib/calendar/Gate.svelte",
  "lib/documents/api.ts": "routes/photos/albums/documents/+page.svelte",
  "lib/life/learning.ts": "lib/life/ProblemBox.svelte",
  "lib/mind/dump-ear.svelte.ts": "routes/plan/dump/+page.svelte",
  "lib/mind/jarvis.svelte.ts": "", // a picture, pasted in the window only (isTauri in routes/jarvis)
  "lib/mind/mic.svelte.ts": "", // the microphone, shown in the window only (isTauri in routes/jarvis)
  "lib/mind/talk.svelte.ts": "routes/+layout.svelte", // the talk, in the window only
  "lib/mind/AskJarvis.svelte": "routes/+layout.svelte",
  "lib/make/Frame.svelte": "lib/nav.ts", // Make has no tab on a phone
  "lib/make/OpenIn.svelte": "lib/nav.ts",
  "lib/make/make.svelte.ts": "lib/nav.ts",
  "lib/look/Mine.svelte": "routes/settings/wallpapers/+page.svelte",
  "lib/settings/PcParts.svelte": "lib/nav.ts", // PC has no tab on a phone
  "lib/settings/OnTop.svelte": "lib/nav.ts", // a part of PC
  "lib/settings/MakeFolders.svelte": "routes/jarvis/+page.svelte",
  "lib/term/term.svelte.ts": "", // the terminal, shown in the window only (isTauri in routes/jarvis)
  "lib/media/chan.svelte.ts": "lib/media/Library.svelte", // the videos of channels that are on this PC
  "lib/media/library.ts": "lib/media/Library.svelte",
  "lib/media/FileBox.svelte": "routes/photos/clips/+page.svelte",
  "lib/media/MusicBox.svelte": "lib/media/Music.svelte",
  "lib/media/ClipEdit.svelte": "routes/photos/clips/+page.svelte",
  "lib/media/PostBox.svelte": "routes/photos/clips/+page.svelte",
  "lib/media/post.svelte.ts": "routes/photos/clips/+page.svelte",
  "lib/media/AddMenu.svelte": "routes/photos/[[view=albums]]/+page.svelte",
  "lib/media/MusicFolders.svelte": "lib/media/Music.svelte",
  "lib/media/Ideas.svelte": "lib/media/Playlist.svelte",
  "lib/pc/AppMenu.svelte": "routes/pc/apps/+page.svelte",
  "lib/pc/GameFolders.svelte": "routes/pc/apps/+page.svelte",
  "lib/pc/starts.svelte.ts": "routes/pc/apps/+page.svelte",
  "lib/pc/updates.svelte.ts": "routes/pc/apps/+page.svelte",
  "lib/shopping/shopping.ts": "", // a picture for one question, shown in the window only (isTauri in lib/shopping/Regret.svelte)
  "lib/settings/Backup.svelte": "routes/settings/+page.svelte",
  "lib/settings/Capture.svelte": "routes/settings/+page.svelte",
  "lib/settings/ClaudeKey.svelte": "routes/jarvis/settings/+page.svelte",
  "lib/settings/JarvisVoice.svelte": "routes/jarvis/settings/+page.svelte",
  "lib/settings/HomeFolder.svelte": "routes/settings/+page.svelte",
  "lib/settings/Health.svelte": "routes/settings/+page.svelte",
  "lib/settings/Dictionary.svelte": "lib/nav.ts",
  "lib/shell/Waiting.svelte": "lib/shell/Bell.svelte",
  "lib/look/wall.svelte.ts": "routes/settings/wallpapers/+page.svelte",
  "lib/money/money.ts": "routes/money/+page.svelte",
  "lib/setup/Setup.svelte": "routes/settings/start/+page.svelte", // and the first start, on the laptop only (mayAsk)
  "lib/crash.ts": "", // listens in the window only (hooks.client.ts)
  "routes/+layout.svelte": "", // the pill's page, asked in the window only (isTauri)
};

test("no page offers a paired phone what the laptop refuses", () => {
  assert.ok(allowed.has("journal_save") && !allowed.has("private_hide") && refused.includes("games_launch") && !refused.includes("journal_save"), `the lists were read: ${allowed.size}, ${refused.length}`);
  const open = [];
  for (const f of fs.readdirSync(new URL("../src", import.meta.url), { recursive: true }).map((x) => x.replaceAll("\\", "/"))) {
    if (!/\.(svelte|ts)$/.test(f) || /^lib\/(dev|link)\//.test(f)) continue;
    const text = read("src/" + f), calls = refused.filter((c) => text.includes(`"${c}"`));
    const by = HIDDEN_BY[f] ?? f;
    if (calls.length && by && !/onPhone\(\)|"web" in document|link\.at > 0/.test(read("src/" + by))) open.push(`${f}: ${calls.join(", ")}`);
  }
  assert.deepEqual(open, []);
});
