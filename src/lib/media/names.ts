// What a clip, screenshot or photo is called on screen. The file keeps its own name. No Tauri or $lib imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { fmtDate, fmtTime } from "../fmt.ts";

/** `14 March 2025, 22:06`, or `14 Mar 2025, 22:06`. */
export const whenSays = (ms: number, month: "long" | "short" = "long") => {
  const d = new Date(ms);
  return `${fmtDate(d, { day: "numeric", month, year: "numeric" })}, ${fmtTime(d, { hour: "2-digit", minute: "2-digit" })}`;
};

/** `14 Mar 2025`, for a tile on the phone. */
export const dayShort = (ms: number) => fmtDate(new Date(ms), { day: "numeric", month: "short", year: "numeric" });

// The date and time recorders and cameras write in a name. Each gives [year, month, day, hour, minute, second].
const STAMPS: [RegExp, (m: string[]) => number[]][] = [
  // 2026-11-30 22-10-05, 2026.11.30 - 22.10.05.12, 2026-11-30 221005
  [/(\d{4})[-._](\d\d)[-._](\d\d)[ _T-]+(\d\d)[-_.:]?(\d\d)[-_.:]?(\d\d)(?!\d)(?:[ .]\d{1,3}(?!\d))?(?:\.DVR)?/, (m) => m.map(Number)],
  // 17_09_2026 12_10_05, day first; the Xbox app writes 11_30_2026 10_10_05 PM, month first
  [/(\d{1,2})_(\d{1,2})_(\d{4})[ _](\d{1,2})_(\d\d)_(\d\d)(?!\d)(?: ?([AP])M\b)?/, ([a, b, y, h, mi, s, half]) => {
    const [d, mo] = half || +b > 12 ? [b, a] : [a, b];
    return [+y, +mo, +d, half ? (+h % 12) + (half === "P" ? 12 : 0) : +h, +mi, +s];
  }],
  // MedalTVGame20261130221005123, 20261130221005_1, IMG_20261130_221005
  [/(20\d\d)(0[1-9]|1[0-2])([0-2]\d|3[01])[_-]?([01]\d|2[0-3])([0-5]\d)([0-5]\d)\d{0,3}(?!\d)/, (m) => m.map(Number)],
];

/** The date and time in a name (local time) and the text before and after it, or undefined when there is none. */
function stamp(name: string) {
  for (const [re, read] of STAMPS) {
    const m = re.exec(name);
    if (!m) continue;
    const [y, mo, d, h, mi, s] = read(m.slice(1)), t = new Date(y, mo - 1, d, h, mi, s);
    if (t.getMonth() === mo - 1 && t.getDate() === d && h < 24 && mi < 60 && s < 60) return { at: t.getTime(), before: name.slice(0, m.index), after: name.slice(m.index + m[0].length) };
  }
}
export const stampOf = (name: string) => stamp(name)?.at;

const MEDIA = /\.(jpe?g|png|webp|gif|bmp|hei[cf]|avif|jxr|tiff?|mp4|m4v|mov|webm|mkv|avi|3gp|mp3|m4a)$/i;
const PICTURE = /\.(png|jpe?g|webp|bmp|jxr)$/i;
/** Without the hidden marks some games put in a window title, underscores, a leading "(16) " and loose dashes at the ends. */
const tidy = (s: string) => s.replace(/[\u200b-\u200f\u2060\ufeff]/g, "").replace(/[_\s]+/g, " ").replace(/^[\s-]*\(\d+\) /, "").replace(/^[\s-]+|[\s-]+$/g, "");
/** For comparing with the game: letters and digits, without what stands in brackets and without version numbers. */
const bare = (s: string) => s.replace(/[([][^)\]]*[)\]]?/g, " ").replace(/\d+(\.\d+)+/g, " ").toLowerCase().replace(/[^\p{L}\p{N}]/gu, "").replace(/^the(?=.)/, "");
// Words that only say what made the file.
const RECORDER = /^(medaltv|screen|recordings?|screenshots?|untitled|video|replay|bandicam|obs|\d)*$/;
// The record key writes this word before the date: `Siege Recording 2026-07-01 09-08-07`. The page leaves it out.
// A clip made while no game runs is `Clip 2026-07-01 09-08-07`, and "Clip" says nothing there.
const RECORDED = /(^|\s)Recording\s*$|^Clip\s*$/;

/** The name of a clip or screenshot: the title the user gave it, else the game. Never the recorder's numbers, nor a window title with a version such as "1.21.11". */
export function clipName(c: { game: string; name: string; path?: string }) {
  const s = stamp(c.name), game = bare(c.game);
  const own = [s?.before.replace(RECORDED, ""), s ? s.after : c.name].map((x) => tidy(x ?? "")).filter((x) => {
    const b = bare(x).replace(/^medaltv/, "");
    const [long, short] = b.length > game.length ? [b, game] : [game, b];
    return !RECORDER.test(b) && !/\d\.\d+\.\d/.test(x) && !(short && long.startsWith(short) && /^\d*$/.test(long.slice(short.length)));
  });
  // An edited copy without a title of its own would be called just like its original.
  return own.join(" ") || (c.game === "Other" ? (PICTURE.test(c.path ?? "") ? "Screenshot" : "Clip") : c.game) + (/ \(edited\)(?: \(\d+\))?$/.test(c.name) ? " (edited)" : "");
}

// A clip folder is often called by a short form, and some shops add a word to a game's name. The full name comes first: the Games page
// calls it that, so its art is kept under it. The short forms the app writes itself are in src-tauri/src/pc/files.rs.
const SIEGE = ["Tom Clancy's Rainbow Six Siege", "Tom Clancy's Rainbow Six Siege X"], STRIKE = ["Counter-Strike 2", "Counter-Strike: Global Offensive"], GTA = ["Grand Theft Auto V", "Grand Theft Auto V Enhanced", "Grand Theft Auto V Legacy"];
const FULL: Record<string, string[]> = {
  siege: SIEGE, r6: SIEGE, r6s: SIEGE, rainbowsix: SIEGE, rainbowsixsiege: SIEGE, tomclancysrainbowsixsiege: SIEGE, tomclancysrainbowsixsiegex: SIEGE,
  csgo: STRIKE, cs2: STRIKE, counterstrike2: STRIKE, counterstrikeglobaloffensive: STRIKE,
  gtav: GTA, gta5: GTA, grandtheftautov: GTA, destiny: ["Destiny 2"], overwatch: ["Overwatch", "Overwatch 2"], apex: ["Apex Legends"], repo: ["R.E.P.O."],
  rdr2: ["Red Dead Redemption 2"], pubg: ["PUBG: BATTLEGROUNDS"], lol: ["League of Legends"], tft: ["Teamfight Tactics"], witcher3: ["The Witcher 3: Wild Hunt"],
};
/** The names a game can have elsewhere, its full name first. */
export const gameNames = (folder: string): string[] => [...new Set([...(FULL[folder.toLowerCase().replace(/[^\p{L}\p{N}]/gu, "")] ?? []), folder])];

// Words cameras, phones and apps write. A name with nothing else is only numbers to a person.
const CAMERA = /^(img|image|dscn?|dscf|dji|mimo|fly|gopr|gp|pxl|mvimg|mvi|vid|video|mov|movie|pano|sam|photo|picture|hdr|richtone|portrait|top|lls|burst|cover|collage|compose|export|resized|edited|motion|snow|smile|ios|iphone|fb|received|signal|snapchat|whatsapp|strk|gptempdownload|screenshot|screen|recording|jpe?g|png|heic|mp|copy|am|pm)$/;
const numbers = (name: string) => !name.toLowerCase().replace(/[0-9a-f]*\d[0-9a-f]{7,}|[0-9a-f]{8,}\d[0-9a-f]*/g, " ").split(/[^\p{L}]+/u).some((w) => w.length > 2 && !CAMERA.test(w));
/** The name of a photo without its date and file ending, or "" when it is only camera numbers. */
export function photoTitle(name: string) {
  if (numbers(name)) return "";
  const s = stamp(name);
  return tidy(s ? `${s.before} ${s.after}` : name);
}
export const photoName = (c: { name: string; mtime: number }) => photoTitle(c.name) || whenSays(c.mtime);

/** What a file is called where only its path is known: the undo bar, the bin, the last capture. */
export function fileSays(path: string) {
  const p = path.replace(/\\/g, "/"), file = p.split("/").pop()!, name = file.replace(MEDIA, "");
  const s = stamp(name), when = s && whenSays(s.at);
  const g = /(?:^|\/)(?:Clips|Screenshots)\/(?:([^/]+)\/(?:.*\/)?)?[^/]+$/.exec(p);
  // Windows keeps older screenshots in a folder for each month.
  if (g) return [clipName({ game: (/^\d{4}-\d\d$/.test(g[1]) ? "Screenshot" : g[1]) ?? (tidy(s?.before ?? "") || "Other"), name, path: file }), when].filter(Boolean).join(" · ");
  if (!/(?:^|\/)Pictures\/Photos\//.test(p)) return name;
  const m = /\/(\d{4})-(\d\d)\/[^/]+$/.exec(p);
  return photoTitle(name) || when || (m ? `Photo from ${fmtDate(new Date(+m[1], +m[2] - 1), { month: "long", year: "numeric" })}` : "Photo");
}
