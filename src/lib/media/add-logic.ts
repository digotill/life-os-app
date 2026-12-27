// The words under "Add photos". No Svelte or Tauri imports, so `npm test` runs it.

/** One that was added. `day` is YYYY-MM-DD, `sure` is false when it may be another day. */
export type Put = { path: string; day: string; sure: boolean };
/** What one press or drop did. `same` were in the library already, `left` could not be added, and `why` says it of the first one.
    `others` are pictures and films of `kinds` that Life OS cannot show; `links` and `folders` were not opened. `both`: those of a
    private add that are in the open library too. */
export type Added = { files: Put[]; same: number; both: number; left: number; why: string; others: number; kinds: string[]; links: number; folders: number; stopped: boolean; undo: number; /** of the same ones, how many came into the open album now */ joined?: number };
/** Nothing came. */
export const NOTHING: Added = { files: [], same: 0, both: 0, left: 0, why: "", others: 0, kinds: [], links: 0, folders: 0, stopped: false, undo: 0 };

/** `files` has a place for each path that got a day: null where that did not work, and `why` says it. */
export type Dated = { files: (Put | null)[]; why: string };

const count = (n: number, one: string) => `${n.toLocaleString("en-GB")} ${one}${n === 1 ? "" : "s"}`;

/** "12 photos added to 5 Mar 2024. 3 were there already." `say` writes a day. */
export function addedSays(a: Added, say: (day: string) => string, into = ""): string {
  const days = [...new Set(a.files.map((f) => f.day))].sort(), n = a.files.length, l: string[] = [];
  const where = days.length < 3 ? days.map(say).join(" and ") : `${days.length} days, from ${say(days[0])} to ${say(days.at(-1)!)}`;
  const why = a.why.replace(/\.$/, ""), part = n || a.stopped || a.left || a.others || a.folders || a.links; // the same ones are not all there was
  if (a.stopped) l.push(n ? "Stopped." : "Stopped. Nothing was added.");
  if (n) l.push(`${count(n, "photo")} added to ${into ? `${into}, ` : ""}${where}.`);
  const joined = a.joined ?? 0, same = a.same - joined;
  if (joined) l.push(`${count(joined, "photo")} that you had already ${joined === 1 ? "is" : "are"} in ${into || "the album"} now.`);
  if (same > 0) l.push(part || joined ? `${same.toLocaleString("en-GB")} ${same === 1 ? "was" : "were"} there already.` : same === 1 ? "It is there already." : `All ${same.toLocaleString("en-GB")} are there already.`);
  if (a.left) l.push(`${a.left.toLocaleString("en-GB")} ${a.left === 1 ? "was" : "were"} left out. ${why}.`);
  else if (why) l.push(`${why}.`);
  if (a.others) l.push(`${count(a.others, "file")} stayed out: ${a.kinds.map((k) => `.${k}`).sort().join(", ")}.`);
  if (a.folders) l.push(`${count(a.folders, "folder")} could not be opened.`);
  if (a.links) l.push(`${count(a.links, "link")} stayed out.`);
  if (!l.length) l.push("There is no photo or film in it.");
  return l.join(" ");
}

/** The line for a private add of photos that are not only hidden. Empty when there is none. */
export const bothSays = (n: number) => (!n ? "" : n === 1 ? "One of them is in your open photos too." : `${n.toLocaleString("en-GB")} of them are in your open photos too.`);

/** What waits inside Private for the next PIN. `cut`: an add that the lock ended, how many came and how many there were.
    `twice`: hidden ones that came into the open photos too. */
export type Later = { cut: [number, number] | null; twice: number };
/** The line for it. Empty when nothing waits. */
export function laterSays({ cut, twice }: Later): string {
  const say = (n: number) => n.toLocaleString("en-GB"), l: string[] = [];
  if (cut) {
    const [n, all] = cut;
    l.push(!all ? "It locked while it looked for photos. Nothing was added. Add them again." : n < all ? `${say(n)} of ${say(all)} were added before it locked. Add them again for the rest.` : `All ${say(all)} were added before it locked.`);
  }
  if (twice) l.push(`${count(twice, "photo")} that you added to your open photos ${twice === 1 ? "is" : "are"} hidden here too.`);
  return l.join(" ");
}

/** The line for those that may be of another day. Empty when there is none. */
export function unsureSays(files: Put[]): string {
  const n = files.filter((f) => !f.sure).length;
  return !n ? "" : n === 1 ? "One has no sure date. Look at its day." : `${n.toLocaleString("en-GB")} have no sure date. Look at their days.`;
}
