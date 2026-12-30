// Dev only: a made-up Recycle Bin for PC > Bin, with the shapes of src-tauri/src/pc/bin.rs. The bin of Life OS beside it is that of
// mock.ts. localStorage "mock.bin": "few" (three things), "empty", "broken" (no disk lets us in), "many" (20,000), "odd" (a disk that
// does not answer, and notes that cannot be read), "stuck" (nothing goes back, and one thing stays when it is emptied). Without it 230 things, and three that are private.
import type { Back, Peek, Thing } from "../pc/bin-logic";

const how = globalThis.localStorage?.getItem("mock.bin") ?? "";
const HOUR = 36e5, DAY = 24 * HOUR;
let made = 0;
const key = () => `C-${(++made).toString(36).toUpperCase().padStart(6, "0")}`;
const thing = (name: string, from: string, ago: number, size: number, more: Partial<Thing> = {}): Thing =>
  ({ key: `${key()}${/\.[a-z0-9]+$/i.exec(name)?.[0] ?? ""}`, name, from, at: Date.now() - ago, size, folder: false, day: "", left: null, text: "", lines: 0, ...more });
const row = (n: number, make: (i: number) => Thing) => Array.from({ length: n }, (_, i) => make(i));
const two = (n: number) => String(n).padStart(2, "0");

function full(n: number): Thing[] {
  return [
    thing("Screenshot 2026-12-24 204512.png", "Pictures/Screenshots", 20 * 6e4, 1_840_000),
    thing("Garden plan with every bed, the shed, the pond and the path that goes round it (final version 3).jpg", "Desktop", 26 * HOUR, 5_200_000),
    ...row(n, (i) => thing(i % 7 === 3 ? `IMG_${4000 + i}.HEIC` : i % 5 === 1 ? `photo ${two(i)}.jpg` : `Screenshot ${two((i % 28) + 1)} ${1000 + i}.png`, ["Pictures/Screenshots", "Downloads", "Pictures/Trips/2024", "Desktop"][i % 4], (i + 2) * 7 * HOUR, 300_000 + ((i * 7919) % 61) * 90_000)),
    thing("drawing for the wall.psd", "Documents/Drawings", 9 * DAY, 88_000_000),
    ...row(9, (i) => thing(["Beach walk.mp4", "Kart Night 12.mp4", "old camera.avi", "IMG_5120.MOV", "talk about bees.mkv", "clip 3.mp4", "clip 4.mp4", "clip 5.webm", "rain.mp4"][i], ["Videos", "Downloads", "Videos/Captures"][i % 3], (i * 2 + 1) * DAY, 48_000_000 + i * 310_000_000)),
    thing("Song of the harbour.mp3", "Music", 5 * DAY, 8_100_000), thing("rain on the roof.flac", "Downloads", 40 * DAY, 31_000_000), thing("voice note.m4a", "Desktop", 41 * DAY, 900_000),
    thing("Lease, page by page.pdf", "Documents/Flat", 3 * DAY, 2_400_000), thing("shopping for the trip.txt", "Desktop", 4 * HOUR, 640), thing("Budget 2026.xlsx", "Documents", 12 * DAY, 48_000), thing("letter to the council about the street lamp in front of number twelve.docx", "Documents/Letters", 33 * DAY, 31_000), thing("notes.md", "Downloads", 380 * DAY, 4_100),
    thing("setup of a player 3.1.exe", "Downloads", 2 * DAY, 92_000_000), thing("editor.msi", "Downloads", 15 * DAY, 210_000_000), thing("Web Browser.lnk", "Desktop", 16 * DAY, 2_200),
    thing("Old project", "Documents", 6 * DAY, 640_000_000, { folder: true }), thing("Empty one", "Desktop", 8 * DAY, 0, { folder: true }), thing("Fonts to try", "D:/Things", 20 * DAY, 12_000_000, { folder: true }),
    thing("2026-12-10", "OneDrive/_trash", 7 * DAY, 18_000_000, { folder: true, day: "2026-12-10" }),
    thing("backup of the phone.zip", "Downloads", 11 * DAY, 1_400_000_000), thing("system image.iso", "Downloads", 60 * DAY, 6_300_000_000), thing("no ending", "Downloads", 61 * DAY, 1_200),
  ];
}
const FEW = () => [thing("cat on the roof.jpg", "Pictures/Trips", 3 * HOUR, 3_100_000), thing("ticket.pdf", "Downloads", 2 * DAY, 180_000), thing("Old project", "Documents", 6 * DAY, 640_000_000, { folder: true })];
let list: Thing[] = how === "empty" || how === "broken" ? [] : how === "few" ? FEW() : full(how === "many" ? 19_970 : 200);
let hidden: Thing[] = how === "empty" || how === "few" || how === "broken" ? [] : [thing("a picture that is private.jpg", "Pictures/Photos/_private", 2 * DAY, 2_900_000), thing("A document", "Documents", 5 * DAY, 1_900_000), thing("body.md", "OneDrive/01_Personal/Life OS/_body", 9 * DAY, 800)];
let changes = 0;

/** `life`: what the bin of Life OS of this browser has. */
export type Life = { list: () => Thing[]; back: (key: string) => { name: string; from: string } | undefined };
const lines = (t: Thing) => (t.text ? `${t.text}\n${Array.from({ length: t.lines - 1 }, (_, i) => `The line after it, number ${i + 2}`).join("\n")}` : "");

export const windows = (seen: string) => {
  if (how === "broken") throw "Access is denied.";
  const stamp = `${changes}-${list.length}`;
  return { stamp, things: seen === stamp ? null : list, odd: how === "odd" ? 2 : 0, shut: hidden.length, failed: how === "odd" ? ["The bin of D: cannot be read. The device is not ready."] : [] };
};
export const secret = () => hidden;
/** False when something stays. */
export function empty() { list = how === "stuck" ? list.slice(0, 1) : []; hidden = []; changes++; return how !== "stuck"; }
export function peek(k: string, open: boolean, life: Life): Peek {
  const t = [...list, ...(open ? hidden : []), ...life.list()].find((x) => x.key === k);
  if (!t) throw "It is not in the bin any more.";
  const no: Peek = { kind: "", text: "", cut: false, pages: 0, items: [], count: 0, more: false, shut: 0 };
  if (t.text) return { ...no, kind: "text", text: lines(t) };
  if (t.name === "A document") return no;
  if (t.folder) return t.size ? { ...no, kind: "folder", count: 214, shut: 1, items: row(200, (i) => thing(i ? `part ${two(i)}.ts` : "read me first.md", "", 0, 2_000 + i * 431)).map(({ name, size }, i) => ({ name, size, from: i % 3 ? "source/lib" : "" })) } : { ...no, kind: "folder" };
  if (/\.pdf$/i.test(t.name)) return { ...no, kind: "pdf", pages: 3 };
  if (/\.(txt|md)$/i.test(t.name)) return { ...no, kind: "text", text: "Tent, the small one\nTwo sleeping bags\nTorch and batteries\n\nBread, apples, tea\nA map, in case there is no signal", cut: t.name === "notes.md" };
  return no;
}
export async function back(keys: string[], open: boolean, life: Life): Promise<Back[]> {
  if (keys.length > 50) throw "Too many at once."; // the real one takes 50 and leaves the rest
  await new Promise((r) => setTimeout(r, 120));
  return keys.map((k) => {
    const no = (error: string) => ({ key: k, name: "", folder: "", error });
    if (how === "stuck") return no("The disk it was on is not there. It is still in the bin.");
    const own = life.back(k);
    if (own) return { key: k, name: own.name, folder: own.from, error: "" };
    const t = [...list, ...(open ? hidden : [])].find((x) => x.key === k);
    if (!t) return no("It is not in the bin any more.");
    list = list.filter((x) => x !== t); hidden = hidden.filter((x) => x !== t); changes++;
    return { key: k, name: t.name === "photo 01.jpg" ? "photo 01 (2).jpg" : t.name, folder: t.from, error: "" }; // its old place is taken
  });
}

/** A made-up picture for `bin://`, by what the key ends with. "" is one that Windows cannot make. */
export function picture(path: string): string {
  const [what, ...rest] = path.split("/"), k = rest.at(-1)!, n = [...k].reduce((s, c) => (s * 31 + c.charCodeAt(0)) >>> 0, 7);
  if (/\.(psd|avi)$/i.test(k) || what === "film") return "/none";
  const pick = (l: string[], by: number) => l[(n >>> by) % l.length], page = what === "page";
  const [w, h] = page ? [600, 848] : /\.(heic|jpg)$/i.test(k) && n % 3 === 0 ? [300, 400] : [480, 300];
  const svg = page
    ? `<rect width="600" height="848" fill="#fff"/><rect x="60" y="70" width="300" height="26" fill="#333"/>${Array.from({ length: 24 }, (_, i) => `<rect x="60" y="${140 + i * 26}" width="${300 + ((n + i * 97) % 180)}" height="9" fill="#bbb"/>`).join("")}`
    : /\.png$/i.test(k)
      ? `<rect width="480" height="300" fill="${pick(["#22303c", "#f2f0eb", "#e8eef4", "#2b2633"], 2)}"/><rect width="480" height="26" fill="${pick(["#445566", "#cfc8bb", "#88a", "#a65"], 4)}"/><rect x="24" y="52" width="${120 + (n % 200)}" height="14" fill="${pick(["#c96", "#69c", "#6a8"], 6)}"/>${Array.from({ length: 6 }, (_, i) => `<rect x="24" y="${88 + i * 28}" width="${180 + ((n + i * 71) % 240)}" height="8" fill="#8a8f98"/>`).join("")}`
      : `<rect width="${w}" height="${h}" fill="${pick(["#9cc3d5", "#e8c39e", "#d9a7a0", "#a9b8c9"], 1)}"/><circle cx="${60 + (n % 200)}" cy="${50 + (n % 60)}" r="24" fill="#fbeec1"/><path d="M0 ${h}L${w * 0.35} ${h * 0.45}L${w * 0.6} ${h * 0.72}L${w * 0.8} ${h * 0.5}L${w} ${h * 0.66}V${h}z" fill="${pick(["#5d7566", "#7a5c4b", "#41586b", "#8c7a4f"], 3)}"/>`;
  return `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}">${svg}</svg>`)}`;
}
