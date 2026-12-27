// Makes the small previews of photos: ffmpeg in Rust, a few at a time, the tiles on screen first and the middle one before all. Nothing is
// asked for while he scrolls fast, and a wish whose tile has left the screen is taken back. The rest of the missing ones wait until the
// page is still. The old small ones on screen get sharp after that, one at a time. The ones off screen are for the program in the
// background (previews.rs).
import { photoPreview, previewsBack, previewsRest, type Clip } from "./library";
import { inTurn, onRest, unhurried } from "$lib/ui/travel";
import { nextToSharpen, toDrop, toMake } from "./lib-logic";
import { calm } from "./calm";
import { onPhone } from "$lib/phone";

const failed = new Set<string>(); // keys that ffmpeg could not read; not tried again until the app restarts
const sharp = new Set<string>(); // keys that were made again, or could not be
const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

/** Fills `thumb` for every photo that has none. `visible` holds the tiles on screen by their key, read before each pick. `make` is another way to get one (the review). Returns a stop function. */
export function makePreviews(list: Clip[], visible: Map<string, HTMLElement>, done: (key: string, path: string, w: number, h: number) => void, workers = 6, make = (c: Clip) => photoPreview(c.path, c.key, false)) { // 4 are made at one time (previews.rs), 2 stand ready
  let live = true;
  const todo = toMake(list, failed), asked = new Map<string, boolean>(); // asked: on their way now, true for one in view
  const drop = () => { const gone = toDrop(asked, visible); if (gone.length) previewsBack(gone); };
  const offRest = onRest(drop);
  const wish = async (c: Clip, seen: boolean) => {
    todo.delete(c.key); asked.set(c.key, seen);
    try { const p = await make(c); if (live) done(c.key, p.path, p.w, p.h); }
    catch (e) { if (String(e) === "taken back") todo.set(c.key, c); else failed.add(c.key); /* an unreadable file keeps its plain box */ }
    asked.delete(c.key);
    drop();
  };
  const work = async () => {
    while (live && todo.size) {
      await unhurried();
      const seen = [...visible].filter(([k]) => todo.has(k)), first = seen[inTurn(seen.map(([, el]) => el))[0]];
      if (first) { await wish(todo.get(first[0])!, true); continue; }
      if (asked.size > 1) { await sleep(150); continue; } // two at most for what nobody sees, so there is a place when he scrolls
      await calm();
      const [c] = todo.values();
      if (live && c) await wish(c, false);
    }
  };
  const sharpen = async () => {
    const small = new Map(list.filter((c) => c.small && c.thumb && !c.cloud && !sharp.has(c.key)).map((c) => [c.key, c]));
    while (small.size) {
      await calm();
      if (!live) return;
      const c = nextToSharpen(small, visible.keys());
      if (!c) { await sleep(700); continue; }
      if (await previewsRest()) { await sleep(60_000); continue; }
      if (!live) return;
      small.delete(c.key); sharp.add(c.key);
      // Made again under the same name: without the time the old one would show. A failure keeps the old picture.
      await photoPreview(c.path, c.key, false).then((p) => live && done(c.key, `${p.path}?${Date.now()}`, p.w, p.h), () => {});
    }
  };
  Promise.all(Array.from({ length: workers }, work)).then(() => { if (live && !onPhone()) sharpen(); }); // a phone looks at the laptop's previews
  return () => { live = false; offRest(); if (asked.size) previewsBack([...asked.keys()]); };
}
