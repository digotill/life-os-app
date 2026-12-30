// Nothing on a page moves for ever: one small part that does keeps the whole window drawing, at every frame of the screen.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

const files = (dir) => fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(path.join(dir, e.name)) : /\.(svelte|css|ts|html)$/.test(e.name) ? [path.join(dir, e.name)] : []));
const all = files("src").map((f) => [f.replaceAll("\\", "/"), fs.readFileSync(f, "utf8")]);

test("no animation in CSS or in code goes on without an end", () => {
  const found = all.flatMap(([f, text]) => text.split("\n").flatMap((line, i) => (/animation[\w-]*:[^;}]*\binfinite\b|iterations:\s*(Number\.POSITIVE_)?Infinity|repeatCount="indefinite"/i.test(line) ? [`${f}:${i + 1}`] : [])));
  assert.deepEqual(found, []);
});

test("what breathes there and back ends where the part rests", () => {
  const count = (f, name) => Number(all.find(([n]) => n === f)[1].match(new RegExp(`${name} [^;,}]*? (\\d+) alternate`))[1]);
  // From full strength and back: an even number. From half strength to full: an odd one.
  for (const [f, name] of [["src/lib/ui/Skeleton.svelte", "skel-breathe"], ["src/lib/make/Talk.svelte", "beat"], ["src/lib/mind/DayHelp.svelte", "beat"], ["src/lib/mind/Answer.svelte", "beat"]]) assert.equal(count(f, name) % 2, 0, f);
  for (const f of ["src/lib/calendar/TimeGrid.svelte", "src/lib/Schedule.svelte"]) assert.equal(count(f, "breathe") % 2, 1, f);
});

// A loop of frames ends by itself, by time or by what is left to do, or it lives only while a mouse button is held. A new file with one is read by a
// person first, and then gets its line here.
test("each file that asks for frames again and again is known, with what ends it", () => {
  const ENDS = {
    "src/lib/idle/scenes.ts": "one frame for each picture, none after half an hour, none while nobody sees it",
    "src/lib/ui/dragscroll.ts": "the mouse button is let go, or the row stands", "src/lib/projects/Air.svelte": "the row is let go", "src/lib/media/holdselect.ts": "the finger is lifted",
    "src/lib/shell/split.svelte.ts": "the line has come to its place", "src/lib/count.ts": "450 ms", "src/lib/theme.svelte.ts": "the circle has grown or closed, 760 ms", "src/lib/settle.ts": "250 to 400 ms", "src/lib/stage.svelte.ts": "all are built",
    "src/routes/+layout.svelte": "1.5 seconds", "src/routes/settings/+page.svelte": "220 ms", "src/lib/media/BigPic.svelte": "the size of the picture is known, or it is loaded",
    "src/lib/life/theory/hazard/Hazard.svelte": "the clip ends, the page is left, or the window is hidden",
    "src/lib/media/lyrics/Lyrics.svelte": "the song stands or ends, or nobody sees the page",
    "src/lib/evenly.ts": "the pictures come at an even pace, or 2 seconds",
    "src/lib/ui/fold.ts": "the fold stands, about half a second",
    "src/lib/media/cover-way.ts": "the pictures have landed, or the cover is gone", "src/lib/media/signs.ts": "380 ms, and no picture is left", "src/lib/shell/plate.ts": "the card has landed, or is gone",
  };
  const loops = all.filter(([, text]) => [...text.matchAll(/(?:const|let|function)\s+(\w+)\s*=?\s*(?:async\s*)?(?:\([^)]*\)(?::\s*\w+)?\s*(?:=>)?\s*\{)/g)].some((m) => {
    // The body of the function, up to its own closing brace.
    let depth = 0, i = m.index + m[0].length - 1; const from = i;
    do { depth += text[i] === "{" ? 1 : text[i] === "}" ? -1 : 0; i++; } while (depth && i < text.length);
    return new RegExp(`requestAnimationFrame\\(${m[1]}\\)`).test(text.slice(from, i));
  })).map(([f]) => f).filter((f) => f !== "src/lib/idle/scenes.ts");
  assert.deepEqual(loops.filter((f) => !ENDS[f]), []);
  assert.ok(loops.length >= 7, loops.join());
});
