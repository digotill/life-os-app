// The page Bin (PC > Bin): the section and the format of a thing, its order, its words, and where it stands on the long page.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtDate } from "../fmt.ts";
// @ts-expect-error the same
import { room } from "./activity-logic.ts";

/** One thing of either bin (src-tauri/src/pc/bin.rs). `key` is all that goes back to Rust: a path never leaves it. */
export type Thing = {
  key: string; name: string; /** the folder it was in */ from: string; /** when it was deleted, 0 when that is not known */ at: number; size: number; folder: boolean;
  /** a day of the bin of Life OS that went to Windows */ day: string;
  /** in the bin of Life OS: the days it still stays there; null in the bin of Windows */ left: number | null;
  /** deleted lines: the first one, and how many */ text: string; lines: number;
};
/** A row of the bin of Life OS, as `bin_list` gives it (recycle.rs). It is all that a paired phone gets. */
export type Binned = { id: string; name: string; from: string; day: string; time: string; left: number; kept: string; size: number; /** a tool of Make */ folder?: boolean; text: string; lines: number };
/** What `bin_windows` answers. `things` is null when nothing changed since the list with that stamp. */
export type Windows = { stamp: string; things: Thing[] | null; odd: number; shut: number; failed: string[] };
/** Where one thing went, or why it stays. */
export type Back = { key: string; name: string; folder: string; error: string };
export type Item = { name: string; from: string; size: number };
export type Peek = { kind: "text" | "pdf" | "folder" | "cloud" | ""; text: string; cut: boolean; pages: number; items: Item[]; count: number; more: boolean; shut: number };

/** The data folder, below the folder of all files: OneDrive, or the one that was chosen. */
const LIFE = /^[^/]+\/01_Personal\/Life OS(?=\/|$)/;

export const ofLife = (b: Binned): Thing => ({
  key: b.id, name: b.name, from: b.from ? `OneDrive/${b.from}` : "OneDrive", at: new Date(`${b.day}T${b.time || "12:00"}`).getTime() || 0,
  size: b.size, folder: !!b.folder, day: "", left: b.left, text: b.text ?? "", lines: b.lines ?? 0,
});

// ---- What it is ----

export type Kind = "photos" | "videos" | "music" | "documents" | "apps" | "folders" | "life" | "other";
/** `kind` paints the icon with the colour that Storage gives it. */
export const KINDS: Record<Kind, { title: string; color: string }> = {
  photos: { title: "Photos", color: "var(--ring-3)" }, videos: { title: "Videos", color: "var(--area-media)" }, music: { title: "Music", color: "var(--updates)" },
  documents: { title: "Documents", color: "var(--gold)" }, apps: { title: "Apps and installers", color: "var(--ring-4)" }, folders: { title: "Folders", color: "var(--accent)" },
  life: { title: "From Life OS", color: "var(--area-notes)" }, other: { title: "Other", color: "var(--ink-soft)" },
};
const ORDER = Object.keys(KINDS) as Kind[];
// The same lists as in pc/bin/pics.rs (tests/bin.test.mjs compares them).
export const PICTURES = ["png", "jpg", "jpeg", "jfif", "webp", "gif", "bmp", "avif", "ico", "svg", "heic", "heif", "hif", "tif", "tiff", "dng", "cr2", "cr3", "nef", "arw", "raf", "orf", "rw2", "raw", "jxl", "psd"];
export const FILMS = ["mp4", "m4v", "mov", "webm", "mkv", "avi", "wmv", "mpg", "mpeg", "3gp", "mts", "m2ts", "flv"];
const ENDS = new Map<string, Kind>([
  ...PICTURES.map((e) => [e, "photos"] as const), ...FILMS.map((e) => [e, "videos"] as const),
  ..."mp3 m4a flac wav ogg opus aac wma aiff aif alac mid midi m3u m3u8".split(" ").map((e) => [e, "music"] as const),
  ..."pdf doc docx docm dot dotx odt rtf txt md tex xls xlsx xlsm xlsb ods csv tsv ppt pptx pptm ppsx odp epub mobi azw3 djvu xps pages numbers key one eml msg ics vcf cbz cbr".split(" ").map((e) => [e, "documents"] as const),
  ..."exe msi msix msixbundle appx appxbundle appinstaller lnk apk jar com scr bat cmd ps1".split(" ").map((e) => [e, "apps"] as const),
]);

export const endOf = (name: string) => { const i = name.lastIndexOf("."); return i > 0 || (i === 0 && name.length > 1) ? name.slice(i + 1).toLowerCase() : ""; };
export function kindOf(t: Thing): Kind {
  if (t.day || t.lines || t.text || (t.left !== null && LIFE.test(t.from))) return "life";
  return t.folder ? "folders" : (ENDS.get(endOf(t.name)) ?? "other");
}
/** Its format as a small label: PNG, HEIC, ZIP, folder. An end that is no format, such as in "Notes 3. draft two", is none. */
export function formatOf(t: Thing): string {
  if (t.folder) return "Folder";
  if (t.lines || t.text) return t.lines > 1 ? `${t.lines} lines` : "Line";
  const e = endOf(t.name);
  return /^[a-z0-9_+-]{1,10}$/.test(e) && !/^\d{4,}$/.test(e) ? e.toUpperCase() : "File";
}
/** Windows can make a small picture of it. */
export const hasPicture = (t: Thing) => !t.folder && !t.lines && !t.day && (PICTURES.includes(endOf(t.name)) || FILMS.includes(endOf(t.name)));
export const isFilm = (t: Thing) => !t.folder && FILMS.includes(endOf(t.name));

// ---- Its words ----

const dayOf = (at: number | Date) => { const d = new Date(at); return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime(); };
export function titleOf(t: Thing): string {
  if (t.day) return `Deleted in Life OS on ${fmtDate(new Date(`${t.day}T12:00`), { day: "numeric", month: "long", year: "numeric" })}`;
  return t.text || t.name;
}
const short = (from: string) => from.replace(LIFE, "Life OS");
/** The place it was in. A line was in a file: that is its place. */
export const placeOf = (t: Thing) => (t.lines || t.text ? `${short(t.from)}/${t.name.replace(/\.md$/, "")}` : short(t.from));
/** The same for a small place: a long one loses its first folders, so the folder that it was in stays. */
export function nearOf(t: Thing, room = 24): string {
  const all = placeOf(t).split("/");
  let l = all;
  while (l.length > 1 && l.join("/").length > room) l = l.slice(1);
  return l === all ? all.join("/") : `…/${l.join("/")}`;
}
/** "today 14:05", "yesterday 09:12", "3 Dec", "3 Dec 2025". `brief`: no time for yesterday, under a small picture. */
export function whenOf(at: number, now: number, brief = false): string {
  if (!at) return "day not known";
  const days = Math.round((dayOf(now) - dayOf(at)) / 864e5), d = new Date(at);
  if (days === 1 && brief) return "yesterday";
  if (days === 0 || days === 1) return `${days ? "yesterday" : "today"} ${fmtDate(d, { hour: "2-digit", minute: "2-digit" })}`;
  return fmtDate(d, { day: "numeric", month: "short", ...(d.getFullYear() === new Date(now).getFullYear() ? {} : { year: "numeric" }) });
}
/** The whole day, where there is room for it. */
export const whenLong = (at: number) => (at ? `${fmtDate(new Date(at), { weekday: "long", day: "numeric", month: "long", year: "numeric" })}, ${fmtDate(new Date(at), { hour: "2-digit", minute: "2-digit" })}` : "Not known");
export const leftOf = (left: number) => (left <= 0 ? "goes today" : left === 1 ? "1 day left" : `${left} days left`);
/** Which bin it is in, in words. */
export const binOf = (t: Thing) => (t.left === null ? "In the Windows bin" : `In the bin of Life OS, ${t.left <= 0 ? "it goes to the Windows bin today" : leftOf(t.left)}`);
export const many = (n: number, one = "thing") => `${n.toLocaleString("en-GB")} ${one}${n === 1 ? "" : "s"}`;
/** A long name is cut in its middle, so its end stays: the part before the cut, and the part that always stands, three signs and the format. */
export function halves(name: string): [string, string] {
  const e = endOf(name), n = (e && e.length < 6 ? e.length + 1 : 0) + 3;
  return name.length > n + 8 ? [name.slice(0, -n), name.slice(-n)] : [name, ""];
}

/** The calm line after things went back. */
export function backLine(done: Back[], all: Map<string, Thing>): string {
  const ok = done.filter((d) => !d.error), no = done.filter((d) => d.error), out: string[] = [];
  const said = (d: Back) => { const t = all.get(d.key); return t ? titleOf(t) : d.name; };
  const renamed = ok.filter((d) => { const t = all.get(d.key); return t && !t.day && !t.lines && !t.text && d.name !== t.name; });
  if (ok.length === 1) {
    const t = all.get(ok[0].key), place = t && (t.lines || t.text) ? placeOf(t) : short(ok[0].folder);
    out.push(`“${said(ok[0])}” is back${place ? ` in ${place}` : ""}${renamed.length ? ` as “${ok[0].name}”, because its old name is taken` : ""}.`);
  } else if (ok.length) {
    const places = [...new Set(ok.map((d) => short(d.folder)))];
    out.push(`${many(ok.length)} are back${places.length === 1 && places[0] ? ` in ${places[0]}` : " where they were"}.`);
    if (renamed.length) out.push(`${renamed.length} got a new name, because the old one is taken.`);
  }
  // The reason says itself whether it is still in the bin.
  if (no.length === 1) out.push(`“${said(no[0])}”: ${no[0].error}`);
  else if (no.length) out.push(`${many(no.length)} did not go back. The first one, “${said(no[0])}”: ${no[0].error}`);
  return out.join(" ");
}

/** The question before both bins are emptied: all that goes, whatever is on the screen. `shut`: the private ones, whose size nobody knows here.
    `unread`: a bin could not be read. It is emptied too, so no number is right then. */
export function emptyAsk(n: number, size: number, shut: number, unread = false): [string, string] {
  if (unread) return ["Delete everything in the bin for good?", "The Windows bin and the bin of Life OS are emptied. One of them could not be read now, so there can be more in it than you see here. This cannot be undone."];
  const all = n + shut;
  return [`Delete ${all === 1 ? "the one thing" : `all ${many(all)}`} in the bin for good?`,
    `${size ? `${shut ? "More than " : ""}${room(size)}. ` : ""}The Windows bin and the bin of Life OS are emptied${shut ? `, with ${many(shut, "private thing")}` : ""}. This cannot be undone.`];
}
/** What the page says after that. */
export const emptyLine = (left: number) => (left ? `${many(left)} ${left === 1 ? "stays, because another program uses it" : "stay, because another program uses them"}. Close it and empty the bin again.` : "The bin is empty now.");

// ---- The sections ----

export type Sec = { id: Kind | "secret" | "secrets"; title: string; line?: string; /** a wall of pictures, else rows */ wall: boolean; items: Thing[]; size: number };

const plain = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
/** What the search field looks at: the name, the place and the format. Made once for a list. */
export const wordsOf = (l: Thing[]) => l.map((t) => plain(`${titleOf(t)} ${t.name} ${placeOf(t)} ${formatOf(t)}`));
export function find(l: Thing[], words: string[], q: string): Thing[] {
  const all = plain(q).split(/\s+/).filter(Boolean);
  return all.length ? l.filter((_, i) => all.every((w) => words[i].includes(w))) : l;
}

/** The newest first. */
export const inOrder = (l: Thing[]): Thing[] => l.toSorted((a, b) => b.at - a.at || (a.key < b.key ? -1 : 1));
const sum = (l: Thing[]) => l.reduce((n, t) => n + t.size, 0);
const pictured = (t: Thing) => { const k = kindOf(t); return k === "photos" || k === "videos"; };
/** The sections that have something in them. `walls`: small pictures can be had, which a phone cannot. `secret`: what the PIN opened, first. */
export function sections(l: Thing[], walls: boolean, secret: Thing[] = []): Sec[] {
  const parts = new Map<Kind, Thing[]>(ORDER.map((k) => [k, []]));
  for (const t of inOrder(l)) parts.get(kindOf(t))!.push(t);
  const s = inOrder(secret), seen = walls ? s.filter(pictured) : [], rest = walls ? s.filter((t) => !pictured(t)) : s;
  return [
    { id: "secret" as const, title: "Private pictures", wall: true, items: seen, size: sum(seen) },
    { id: "secrets" as const, title: "Private files", wall: false, items: rest, size: sum(rest) },
    ...ORDER.map((id) => ({ id, title: KINDS[id].title, wall: walls && (id === "photos" || id === "videos"), items: parts.get(id)!, size: sum(parts.get(id)!), ...(id === "life" ? { line: "Lines, notes and lists from the app." } : {}) })),
  ].filter((s) => s.items.length);
}

// ---- Where all of it stands ----

/** One section on the long page: `top` of its heading, then lines of `cols` cells, each `w` by `h`, `step` from one line to the next. */
export type Stand = { sec: Sec; top: number; body: number; cols: number; w: number; h: number; step: number; from: number; end: number };
const GAP = 14, HEAD = 46, LINE = 20, AFTER = 30;
/** The words under a small picture, the height of a row, and how narrow a cell may get. */
export const CAPTION = 68, ROW = 74, LEAST = { wall: 200, rows: 380 };
/** Plain sums, no list of 20,000 places: the cells of a section are all alike. */
export function stand(secs: Sec[], width: number): { at: Stand[]; total: number } {
  let y = 0, n = 0;
  const at = secs.map((sec) => {
    const gap = sec.wall ? GAP : 10, least = sec.wall ? Math.min(LEAST.wall, (width - gap) / 2) : LEAST.rows;
    const cols = Math.max(1, Math.floor((width + gap) / (least + gap))), w = Math.floor((width - gap * (cols - 1)) / cols);
    const h = sec.wall ? Math.round((w * 3) / 4) + CAPTION : ROW, step = h + (sec.wall ? 12 : 4);
    const body = y + HEAD + (sec.line ? LINE : 0), end = body + Math.ceil(sec.items.length / cols) * step;
    const s = { sec, top: y, body, cols, w, h, step, from: n, end };
    y = end + AFTER; n += sec.items.length;
    return s;
  });
  return { at, total: Math.max(0, y - AFTER) };
}
/** The cells of one section between two heights: the first, and the one after the last. */
export function inSight(s: Stand, top: number, bottom: number): [number, number] {
  const n = s.sec.items.length, line = (y: number) => Math.max(0, y) / s.step;
  if (s.end < top || s.body > bottom) return [0, 0];
  return [Math.min(n, Math.floor(line(top - s.body)) * s.cols), Math.min(n, Math.ceil(line(bottom - s.body)) * s.cols)];
}
/** Where cell `i` of a section stands. */
export const spot = (s: Stand, i: number) => ({ x: (i % s.cols) * (s.w + (s.sec.wall ? GAP : 10)), y: s.body + Math.floor(i / s.cols) * s.step });
/** The section that is being read at this height. */
export const readAt = (at: Stand[], y: number) => at.findLast((s) => s.top <= y) ?? at[0];

/** Several at once: Rust takes 50 with one call. */
export const AT_ONCE = 50;
export const chunks = <T>(l: T[], n = AT_ONCE): T[][] => Array.from({ length: Math.ceil(l.length / n) }, (_, i) => l.slice(i * n, (i + 1) * n));
