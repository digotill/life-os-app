// PC > Storage: the shapes of src-tauri/src/pc/storage.rs, where each block of the picture stands, and the words of the page.
// No Tauri or $lib imports, so `npm test` runs it.
// @ts-ignore Node reads the file by its whole name
import { room } from "./activity-logic.ts";

export type Block = "apps" | "games" | "clips" | "photos" | "videos" | "music" | "documents" | "downloads" | "life" | "caches" | "windows" | "rest";
export type Item = {
  /** the way to it; a file has none */ chain: string | null; key: string; name: string; size: number; files: number; block: Block; path: string | null; app: string | null;
  /** OneDrive has it on the other computers too */ cloud: boolean; closed: boolean; /** why it cannot go to the bin */ why: string | null;
};
export type Crumb = { chain: string; name: string; block: Block | null };
export type Open = { way: Crumb[]; path: string | null; size: number; files: number; parts: Item[]; small: [number, number] };
export type Disk = { id: string; name: string; total: number; free: number };
export type State = {
  disks: Disk[]; disk: string; /** 0: there is no whole picture */ at: number; part: boolean; looking: { bytes: number; files: number; /** the last picture still stands */ quiet: boolean } | null;
  blocks: { block: Block; size: number }[]; unseen: number; shut: number; charger: boolean; error: string | null;
};
export type Ask = { name: string; folder: boolean; size: number; files: number; cloud: boolean; crowded: boolean };

/** Name and colour of each big block. Neighbours on the bar are far apart in colour, and each block has its name on it. */
export const BLOCKS: Record<Block, { name: string; color: string }> = {
  apps: { name: "Apps", color: "var(--ring-4)" }, games: { name: "Games", color: "var(--area-money)" }, clips: { name: "Clips", color: "var(--ring-6)" }, photos: { name: "Photos", color: "var(--ring-3)" },
  videos: { name: "Videos", color: "var(--area-media)" }, music: { name: "Music", color: "var(--updates)" }, documents: { name: "Documents", color: "var(--gold)" }, downloads: { name: "Downloads", color: "var(--accent)" },
  life: { name: "Life OS", color: "var(--area-notes)" }, caches: { name: "Leftovers", color: "var(--ring-5)" }, windows: { name: "Windows", color: "var(--area-pc)" }, rest: { name: "Everything else", color: "var(--ink-soft)" },
};
export const nameOf = (i: Pick<Item, "name" | "block">) => i.name || BLOCKS[i.block].name;
export const crumb = (c: Crumb) => (c.block ? c.name || BLOCKS[c.block].name : `Disk ${c.name}`);

// ---- Where each block stands ----

export type Rect = { x: number; y: number; w: number; h: number };
export type Sized = { key: string; size: number };
/** Blocks side by side. `wide`: along the width, the next row is under it. Else along the height, the next one is beside it. */
export type Line = { keys: string[]; wide: boolean };

const ratio = (w: number, h: number) => (w > 0 && h > 0 ? Math.max(w / h, h / w) : Infinity);

/** Shares the room out in lines whose blocks are as square as they can be. The largest comes first. */
export function lines(items: Sized[], w: number, h: number): Line[] {
  const all = items.filter((i) => i.size > 0).sort((a, b) => b.size - a.size), out: Line[] = [];
  let left = all.reduce((n, i) => n + i.size, 0), at = 0;
  while (at < all.length && w > 0 && h > 0) {
    const wide = w < h, side = wide ? w : h, unit = (w * h) / left;
    let end = at, sum = 0, best = Infinity;
    while (end < all.length) {
      const more = sum + all[end].size, deep = (more * unit) / side;
      const bad = Math.max(ratio(deep, (all[at].size * unit) / deep), ratio(deep, (all[end].size * unit) / deep));
      if (bad > best) break;
      best = bad; sum = more; end++;
    }
    out.push({ keys: all.slice(at, end).map((i) => i.key), wide });
    const deep = (sum * unit) / side;
    if (wide) h -= deep; else w -= deep;
    left -= sum; at = end;
  }
  return out;
}

/** The place of each block, when the lines are given. So the same lines serve while sizes grow. */
export function places(all: Line[], items: Sized[], w: number, h: number): Map<string, Rect> {
  const size = new Map(items.map((i) => [i.key, i.size])), out = new Map<string, Rect>();
  const sum = (l: Line) => l.keys.reduce((n, k) => n + (size.get(k) ?? 0), 0);
  let left = all.reduce((n, l) => n + sum(l), 0), x = 0, y = 0;
  for (const l of all) {
    const mine = sum(l), deep = left > 0 ? ((l.wide ? h : w) * mine) / left : 0;
    let on = 0;
    for (const k of l.keys) {
      const part = mine > 0 ? ((l.wide ? w : h) * (size.get(k) ?? 0)) / mine : 0;
      out.set(k, l.wide ? { x: x + on, y, w: part, h: deep } : { x, y: y + on, w: deep, h: part });
      on += part;
    }
    if (l.wide) { y += deep; h -= deep; } else { x += deep; w -= deep; }
    left -= mine;
  }
  return out;
}

/** The big blocks in fixed columns (rows on a phone) while a look goes on: each grows where it stands, and none passes over another. */
export function columns(w: number, h: number): Line[] {
  return [["apps", "games"], ["windows", "caches", "rest"], ["videos", "documents", "photos"], ["clips", "downloads", "music", "life"]].map((l) => ({ wide: w < h, keys: l.map((b) => `b${Object.keys(BLOCKS).indexOf(b) + 1}`) }));
}

export const SMALL = "small";
export type Cell = { key: string; item: Item | null; size: number; rect: Rect };
export type Map1 = { cells: Cell[]; lines: Line[]; /** those without a block of their own */ few: Item[] };

/** The picture of what is open. A block that would be too narrow to press goes into "Smaller things", which stands last. `floor`:
    the big blocks of a disk all stay, and the smallest get this much of the room. `old`: the lines from before, while it grows.
    `fixed`: they stay whatever comes. */
export function picture(open: Pick<Open, "parts" | "small">, w: number, h: number, least: number, floor = 0, old?: Line[], fixed = false): Map1 {
  const total = open.parts.reduce((n, p) => n + p.size, open.small[0]);
  if (!(total > 0) || !(w > 0) || !(h > 0)) return { cells: [], lines: [], few: [] };
  for (let n = open.parts.length; ; n--) {
    const own = open.parts.slice(0, n), few = open.parts.slice(n);
    const items: Sized[] = own.map((p) => ({ key: p.key, size: Math.max(p.size, floor * total) }));
    const rest = few.reduce((s, p) => s + p.size, open.small[0]);
    // The sum of the small ones can be larger than a block. Below a hundredth it is only in the list.
    if (rest > total / 100 && !floor) items.push({ key: SMALL, size: rest });
    const same = old && (fixed || old.reduce((c, l) => c + l.keys.length, 0) === items.length) && items.every((i) => old.some((l) => l.keys.includes(i.key)));
    let ways = same ? old : lines(items, w, h), at = places(ways, items, w, h);
    const worst = () => Math.max(...[...at.values()].map((r) => ratio(r.w, r.h)));
    if (same && !fixed && worst() > 5) { ways = lines(items, w, h); at = places(ways, items, w, h); }
    const thin = !fixed && items.some((i) => { const r = at.get(i.key)!; return Math.min(r.w, r.h) < least; });
    if (thin && !floor && n > 1) continue;
    return { cells: items.map((i, k) => ({ key: i.key, item: own[k] ?? null, size: i.key === SMALL ? rest : own[k].size, rect: at.get(i.key)! })), lines: ways, few };
  }
}

// ---- The move into a block, and out of it ----

const mix = (a: number, b: number, x: number) => a + (b - a) * x;
/** Is this the folder, or one it is in? */
export const holds = (chain: string | null, deep: string) => chain !== null && (chain === "" || deep === chain || deep.startsWith(`${chain}-`));
/** The block that a folder opens out of: itself, or the one it is in. Without one the middle. */
export function hole(cells: Cell[], deep: string, w: number, h: number): Rect {
  const c = cells.find((c) => c.item && holds(c.item.chain, deep)) ?? cells.find((c) => c.key === SMALL);
  return c?.rect ?? { x: w * 0.4, y: h * 0.4, w: w * 0.2, h: h * 0.2 };
}
/** Where a block of the outer picture is when the pressed one has grown by `x`: 0 is its own place, 1 fills it all. The others go
    out of the view with it, as if one came closer. */
export function outer(r: Rect, hole: Rect, w: number, h: number, x: number): Rect {
  const kx = mix(1, w / hole.w, x), ky = mix(1, h / hole.h, x), ox = mix(hole.x, 0, x), oy = mix(hole.y, 0, x);
  return { x: ox + (r.x - hole.x) * kx, y: oy + (r.y - hole.y) * ky, w: r.w * kx, h: r.h * ky };
}
/** And a block of what is inside: at 0 all of it lies in the pressed one. */
export function inner(r: Rect, hole: Rect, w: number, h: number, x: number): Rect {
  const kx = mix(hole.w / w, 1, x), ky = mix(hole.h / h, 1, x);
  return { x: mix(hole.x, 0, x) + r.x * kx, y: mix(hole.y, 0, x) + r.y * ky, w: r.w * kx, h: r.h * ky };
}
/** A block as a cut out of the whole picture: its corners stay round whatever it does, and nothing in it is stretched. */
export function cut(r: Rect, w: number, h: number, gap = 1.5, round = 10): string {
  const n = (v: number) => `${v.toFixed(2)}px`, g = Math.min(gap, r.w / 2, r.h / 2);
  return `inset(${n(r.y + g)} ${n(w - r.x - r.w + g)} ${n(h - r.y - r.h + g)} ${n(r.x + g)} round ${n(Math.max(0, Math.min(round, r.w / 2 - g, r.h / 2 - g)))})`;
}

/** The block next to one, for the arrow keys: the nearest whose middle lies that way. */
export function next(cells: Cell[], from: string, dx: number, dy: number): string | null {
  const a = cells.find((c) => c.key === from)?.rect;
  if (!a) return cells[0]?.key ?? null;
  const mid = (r: Rect) => [r.x + r.w / 2, r.y + r.h / 2], [ax, ay] = mid(a);
  let best: string | null = null, least = Infinity;
  for (const c of cells) {
    const [bx, by] = mid(c.rect), on = (bx - ax) * dx + (by - ay) * dy, off = Math.abs((bx - ax) * dy) + Math.abs((by - ay) * dx);
    if (c.key === from || on <= 1) continue;
    const far = on + off * 2;
    if (far < least) { least = far; best = c.key; }
  }
  return best;
}

// ---- The bar of the whole disk ----

export type Piece = { key: Block | "unseen" | "free"; name: string; color: string; size: number; /** from 0 to 1 */ from: number; to: number };
/** What is used from the left, block by block, then what the look could not see, and what is free at the right end. */
export function pieces(s: Pick<State, "blocks" | "unseen">, d: Disk): Piece[] {
  const out: Piece[] = [], used = Math.max(0, d.total - d.free);
  let at = 0;
  const put = (key: Piece["key"], name: string, color: string, size: number) => { const to = Math.min(1, at + size / (d.total || 1)); if (size > 0) out.push({ key, name, color, size, from: at, to }); at = to; };
  for (const b of s.blocks) put(b.block, BLOCKS[b.block].name, BLOCKS[b.block].color, b.size);
  // Free is what Windows says now, not what it said on the day of the look.
  const seen = s.blocks.reduce((n, b) => n + b.size, 0), other = Math.max(0, Math.min(used - seen, seen ? Infinity : used));
  put("unseen", seen ? "Not seen" : "In use", "color-mix(in oklab, var(--ink) 26%, var(--card))", other);
  at = Math.max(at, 1 - d.free / (d.total || 1));
  out.push({ key: "free", name: "Free", color: "var(--bar-free)", size: d.free, from: Math.min(at, 1), to: 1 });
  return out;
}

// ---- Words ----

export const share = (part: number, all: number) => { const p = all > 0 ? (part / all) * 100 : 0; return p > 0 && p < 1 ? "<1%" : `${Math.round(p)}%`; };
export const count = (n: number) => Math.round(n).toLocaleString("en-GB");
export const files = (n: number) => (n === 1 ? "1 file" : `${count(n)} files`);

/** When the picture was made. */
export function made(at: number, now: Date): string {
  const d = new Date(at), day = (x: Date) => Math.round(Date.UTC(x.getFullYear(), x.getMonth(), x.getDate()) / 864e5), ago = day(now) - day(d);
  const time = `${d.getHours()}:${String(d.getMinutes()).padStart(2, "0")}`;
  return ago <= 0 ? `today at ${time}` : ago === 1 ? `yesterday at ${time}` : `${ago} days ago`;
}
/** The line under the title. How much is free stands in the card under it. */
export function sentence(s: State, now: Date): string {
  const d = s.disks.find((d) => d.id === s.disk);
  if (!d) return "";
  if (s.looking) return `${s.looking.quiet ? "Looking again" : "Looking"}: ${files(s.looking.files)} so far, ${room(s.looking.bytes)}.`;
  if (s.part) return `The look was stopped, so this is only a part.`;
  return s.at ? `Last checked ${made(s.at, now)}.` : "";
}
/** How far a look is, 0 to 1. What is shut to it is never reached, so it stays under the end. */
export const far = (s: State) => { const d = s.disks.find((d) => d.id === s.disk); return s.looking && d ? Math.min(0.98, s.looking.bytes / Math.max(1, d.total - d.free)) : 0; };
/** What the look could not see. */
export function hidden(s: State): string {
  if (!s.at || s.unseen < 1024 ** 3 / 10) return "";
  return `Windows keeps ${room(s.unseen)} to itself.`;
}
/** Where an app of the picture stands among all apps. The block of all of them leads to the whole list. */
export const inApps = (i: Pick<Item, "name" | "app">) => (i.app ? `/pc/apps?app=${encodeURIComponent(i.name)}` : "/pc/apps");
/** The folder a file is in, without its own name. */
export const place = (path: string | null) => path?.replace(/\\[^\\]*$/, "") ?? "";
/** What the question says before something goes to the Recycle Bin. */
export function warns(a: Ask): string {
  const what = a.folder ? `${room(a.size)}, ${files(a.files)}.` : `${room(a.size)}.`;
  return [what, a.cloud ? "It is in OneDrive or Dropbox, so it goes on your other computers too." : "", a.crowded ? "The bin is nearly full: its oldest things go for good to make room." : ""].filter(Boolean).join(" ");
}
