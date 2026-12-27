// Dev only: a made-up disk for PC > Storage, with the shapes of src-tauri/src/pc/storage.rs. A look takes 14 seconds and grows.
// localStorage "mock.storage": "none" (no look yet, on the battery), "first" (none, on the charger: it looks by itself), "old" (9 days),
// "part" (stopped halfway), "one" (one disk), "broken" or "full" (the bin takes nothing).
import type { Ask, Block, Item, Open, State } from "../pc/storage-logic";

const GB = 1024 ** 3, DAY = 864e5;
type Node = { name: string; block: Block; path: string | null; size: number; files: number; kids: Node[]; file?: boolean; app?: string; cloud?: boolean; closed?: boolean; why?: string; key: string };
const ORDER: Block[] = ["apps", "games", "clips", "photos", "videos", "music", "documents", "downloads", "life", "caches", "windows", "rest"];
const PROGRAMS = "Programs keep their parts there.", WINDOWS = "It belongs to Windows.", APPS = "It belongs to an app. Apps go through the Apps page.", WHOLE = "It is a whole folder of yours, or it holds one.", LIFE = "It belongs to Life OS.", BACKUPS = "A trash or a backup folder is in it or around it.", GIT = "A project with a history (.git) is in it or around it.";

let n = 0;
const hash = () => (n++).toString(16).padStart(4, "0");
const dir = (name: string, kids: Node[], more: Partial<Node> = {}): Node => ({ name, block: "rest", path: null, kids, size: 0, files: 0, key: hash(), ...more });
const file = (name: string, gb: number, more: Partial<Node> = {}): Node => ({ name, block: "rest", path: null, kids: [], size: gb * GB, files: 1, file: true, key: hash(), ...more });
/** Many files of falling size, as a folder has them. */
const many = (stem: string, ext: string, count: number, gb: number, more: Partial<Node> = {}) => Array.from({ length: count }, (_, i) => file(`${stem} ${String(i + 1).padStart(2, "0")}.${ext}`, gb / (1 + i * 0.35), more));

function grow(node: Node, block: Block, path: string | null, over: Partial<Node>): Node {
  node.block = block;
  node.path ??= path;
  for (const k of ["why", "cloud", "closed"] as const) if (node[k] === undefined && over[k] !== undefined) (node as Record<string, unknown>)[k] = over[k];
  for (const k of node.kids) grow(k, block, node.path ? `${node.path}\\${k.name}` : null, { why: node.why === WHOLE ? undefined : node.why, cloud: node.cloud });
  if (!node.file) { node.size = node.kids.reduce((s, k) => s + k.size, 0); node.files = node.kids.reduce((s, k) => s + k.files, 0) + (node.files || 0); }
  return node;
}
const me = "C:\\Users\\test", od = `${me}\\OneDrive`;
function disk(id: string): Node {
  n = id === "C:" ? 0 : 9000;
  const app = (name: string, gb: number, path = `C:\\Program Files\\${name}`) => dir(name, [file("app.dll", gb * 0.4), dir("resources", many("pack", "bin", 5, gb * 0.2)), dir("locales", many("text", "pak", 12, gb * 0.01))], { app: `m64:${name}`, path, why: APPS });
  const blocks: Partial<Record<Block, Node[]>> = id === "C:" ? {
    apps: [app("Web Browser", 3.1), app("Studio One of the very long names, Community Edition 2026", 21), app("Notes for Trips", 1.1), app("Video Player", 0.6), dir("Program Files", [dir("Common Files", many("shared", "dll", 9, 0.4)), dir("Printer", many("driver", "dll", 4, 0.3))], { path: "C:\\Program Files", why: PROGRAMS }),
      dir("App data", [dir("Web Browser", many("profile", "db", 14, 1.4)), dir("Chatter", many("media", "db", 8, 0.8)), dir("Studio", many("index", "db", 6, 2.2))], { path: `${me}\\AppData\\Local`, why: PROGRAMS })],
    games: [app("Kart Night", 62, "C:\\Play\\Kart Night"), app("Castle Builder", 38, "C:\\Play\\Castle Builder"), app("Word Garden", 2.4, "C:\\Play\\Word Garden")],
    clips: [dir("Clips", [dir("Kart Night", many("race", "mp4", 34, 1.9)), dir("Castle Builder", many("tower", "mp4", 18, 1.1)), file("desktop.mp4", 0.7)], { path: `${od}\\03_Gaming\\Clips`, why: WHOLE, cloud: true })],
    photos: [dir("Photos", [dir("2024", [dir("2024-06", many("beach", "heic", 40, 0.02)), dir("2024-09", many("hills", "jpg", 60, 0.02))]), dir("2025", many("day", "jpg", 90, 0.03)), dir("Private", [], { closed: true, why: "Only its size shows here.", files: 212 })], { path: `${od}\\02_Files\\Pictures\\Photos`, why: WHOLE, cloud: true })],
    videos: [dir("Media", [dir("Films", many("example film", "mkv", 14, 7.2)), dir("Series", [dir("Example Show", many("episode", "mkv", 24, 1.6))])], { path: `${od}\\02_Files\\Media`, why: WHOLE, cloud: true }), dir("Videos", many("screen", "mp4", 6, 0.9), { path: `${me}\\Videos`, why: WHOLE })],
    music: [dir("Music", many("song", "flac", 30, 0.05), { path: `${me}\\Music`, why: WHOLE })],
    documents: [dir("Documents", [dir("Tax papers", many("paper", "pdf", 20, 0.02)), dir("Old laptop", [dir("Desktop", many("thing", "zip", 9, 1.2)), file("everything.zip", 14)]), dir("Code", [dir("app", [dir(".git", many("pack", "pack", 3, 0.6)), dir("target", many("build", "rlib", 12, 0.9))], { why: GIT })], { why: GIT })], { path: `${me}\\Documents`, why: WHOLE }),
      dir("OneDrive", [dir("Trips", many("plan", "pdf", 8, 0.03)), dir("Scans", many("scan", "pdf", 30, 0.04))], { path: od, why: WHOLE, cloud: true })],
    downloads: [dir("Downloads", [file("system image.iso", 6.3), file("a very long name of a file that nobody would ever type by hand but the internet did (1) (2).zip", 4.1), ...many("setup", "exe", 22, 0.8), dir("Unpacked", many("part", "bin", 9, 0.5))], { path: `${me}\\Downloads`, why: WHOLE })],
    life: [dir("Your data", [dir("notes", many("note", "md", 40, 0.0001)), dir("focus", many("beat", "m4a", 9, 0.05))], { path: `${od}\\01_Personal\\Life OS`, why: LIFE, cloud: true }), dir("Backups", many("backup", "zip", 5, 0.9), { path: `${me}\\Life OS Desktop backups`, why: BACKUPS }), dir("Bin of Life OS", [], { closed: true, why: "Only its size shows here.", files: 48 })],
    caches: [dir("Web Browser", [dir("Default, Cache", many("data", "bin", 5, 1.1)), dir("Default, Code Cache", many("js", "bin", 5, 0.3))], { why: "It is a sum of several places." }), dir("Temp", many("left over", "tmp", 60, 0.4), { path: `${me}\\AppData\\Local\\Temp`, why: PROGRAMS }), dir("Windows updates", many("update", "cab", 4, 1.2), { path: "C:\\Windows\\SoftwareDistribution\\Download", why: WINDOWS }), dir("Cargo", many("crate", "crate", 40, 0.03), { path: `${me}\\.cargo\\registry`, why: PROGRAMS })],
    windows: [dir("Windows", [dir("System32", many("system", "dll", 60, 0.5)), dir("WinSxS", many("part", "manifest", 60, 0.6)), dir("Installer", many("installer", "msi", 12, 0.7))], { path: "C:\\Windows", why: WINDOWS }), file("pagefile.sys", 9.5, { path: "C:\\pagefile.sys", why: WINDOWS }), file("hiberfil.sys", 6.8, { path: "C:\\hiberfil.sys", why: WINDOWS })],
    rest: [dir("Recycle Bin", [], { closed: true, why: "Only its size shows here.", files: 19 }), dir("Things", [dir("From the camera", many("card", "mov", 12, 2.6)), file("disk copy.vhdx", 31)], { path: "C:\\Things" }), file("old log.txt", 0.004, { path: "C:\\old log.txt" })],
  } : {
    games: [app("Space Farm", 88, "D:\\SteamLibrary\\Space Farm")], videos: [dir("Films", many("long film", "mkv", 9, 21), { path: "D:\\Films" })], rest: [dir("Backups of the laptop", many("image", "vhdx", 4, 60), { path: "D:\\Backups of the laptop" }), dir("Recycle Bin", [], { closed: true, why: "Only its size shows here.", files: 2 })],
  };
  const root = dir(id, ORDER.map((b, i) => { const k = dir("", blocks[b] ?? [], { key: `b${i + 1}`, block: b }); return grow(k, b, null, {}); }), { path: id, key: "" });
  const priv = root.kids.flatMap(function all(k: Node): Node[] { return [k, ...k.kids.flatMap(all)]; });
  for (const k of priv) if (k.closed) k.size = (k.files / 40) * GB;
  const sum = (k: Node): number => { if (!k.file && !k.closed) { k.size = k.kids.reduce((s, x) => s + sum(x), 0); k.files = k.kids.reduce((s, x) => s + x.files, 0); } return k.size; };
  sum(root);
  return root;
}

const mode = () => globalThis.localStorage?.getItem("mock.storage") ?? "";
const roots = new Map<string, Node>();
const root = (id: string) => { let r = roots.get(id); if (!r) roots.set(id, (r = disk(id))); return r; };
const looks = new Map<string, { from: number; quiet: boolean }>(), done = new Map<string, number>(), stopped = new Map<string, number>();
const TAKES = 14_000;
const kept = (id: string) => done.get(id) ?? (["none", "first", "broken"].includes(mode()) || mode() === "part" && id === "C:" ? 0 : Date.now() - (mode() === "old" ? 9 : 2) * DAY - 3.2e6);
function busy(id: string) {
  const l = looks.get(id);
  if (l && Date.now() - l.from >= TAKES) { looks.delete(id); stopped.delete(id); done.set(id, Date.now()); return undefined; }
  return l;
}
/** How much of each block a look has seen: each at its own pace, all of it at the end. */
function seen(id: string): (n: Node) => number {
  const l = busy(id), part = l && !l.quiet ? (Date.now() - l.from) / TAKES : kept(id) || l?.quiet ? 1 : stopped.get(id) ?? (mode() === "part" ? 0.4 : 0);
  return (n) => { const i = parseInt(n.key.replace(/^b/, ""), 16) || 0; return part >= 1 ? 1 : Math.min(1, Math.max(0, part * 1.5 - ((i * 7) % 10) / 20)); };
}

export function state(want: string | null): State {
  if (mode() === "broken") throw "Life OS cannot see a disk.";
  const disks = [{ id: "C:", name: "Windows", total: 952 * GB, free: 951 * GB - root("C:").size - 14 * GB }, { id: "D:", name: "Big one", total: 931 * GB, free: 928 * GB - root("D:").size }].slice(0, mode() === "one" ? 1 : 2);
  const id = disks.some((d) => d.id === want) ? want! : "C:", l = busy(id), at = kept(id), sees = seen(id);
  const any = at || (l && !l.quiet) || stopped.has(id) || mode() === "part";
  const blocks = any ? root(id).kids.map((b) => ({ block: b.block, size: Math.round(b.size * sees(b)) })) : [];
  return {
    disks, disk: id, at: l && !l.quiet ? at : at, part: !at && !l && !!any, blocks, unseen: at ? (id === "C:" ? 15 : 0) * GB : 0, shut: at ? 1841 : 0, charger: mode() !== "none", error: null,
    looking: l ? { bytes: Math.round(root(id).size * Math.min(1, (Date.now() - l.from) / TAKES)), files: Math.round(((Date.now() - l.from) / TAKES) * 412_000), quiet: l.quiet } : null,
  };
}

const kids = (r: Node, chain: string) => {
  const way = [r];
  let at = r, c = "";
  for (const k of chain.split("-").filter(Boolean)) { const x = at.kids.find((n) => !n.file && n.key === k); if (!x) break; c = c ? `${c}-${k}` : k; at = x; way.push(x); }
  if (way.length === 2 && one(at)) { at = at.kids[0]; c += `-${at.key}`; way.push(at); }
  return { at, way, chain: c };
};
/** A block with one folder in it opens into that folder. */
const one = (n: Node) => !n.name && n.kids.length === 1 && !n.kids[0].file && !n.kids[0].closed;
export function open(id: string, chain: string): Open | null {
  if (!kept(id) && !busy(id) && !stopped.has(id) && mode() !== "part") return null;
  const r = root(id), sees = seen(id), { at, way, chain: base } = kids(r, chain);
  const scale = way[1] ? sees(way[1]) : 1;
  const it = (x: Node, c: string, s: number): Item => ({ chain: x.file ? null : one(x) && !x.name ? `${c}-${x.kids[0].key}` : c, key: x.file ? `f-${c}` : c, name: x.name, size: Math.round(x.size * s), files: x.files, block: x.block, path: x.closed ? null : x.path, app: x.app ?? null, cloud: !!x.cloud, closed: !!x.closed, why: x.why ?? (x.path ? null : "It is a sum of several places.") });
  const sub = (c: string, x: Node) => (c ? `${c}-${x.key}` : x.key);
  const mine = at.kids.map((k) => it(k, sub(base, k), at === r ? sees(k) : scale)).filter((i) => i.size > 0).sort((a, b) => b.size - a.size);
  return {
    way: way.map((x, i) => ({ chain: base.split("-").slice(0, i).join("-"), name: x.name, block: i ? x.block : null })).filter((_, i) => i !== 1 || !one(way[1])), path: at.closed ? null : at.path, size: at === r ? mine.reduce((n, i) => n + i.size, 0) : Math.round(at.size * scale), files: at.files,
    parts: mine.slice(0, 24), small: mine.slice(24).reduce<[number, number]>((s, i) => [s[0] + i.size, s[1] + 1], [0, 0]),
  };
}
export function look(id: string, alone: boolean): boolean {
  if (alone && (mode() === "none" || Date.now() - kept(id) < 7 * DAY)) return false;
  if (!busy(id)) looks.set(id, { from: Date.now(), quiet: alone && !!kept(id) });
  return true;
}
export function stop(id: string) {
  const l = busy(id);
  if (l && !kept(id)) stopped.set(id, (Date.now() - l.from) / TAKES);
  looks.delete(id);
}
function find(path: string) {
  let hit: { up: Node; at: Node } | null = null;
  for (const id of ["C:", "D:"]) (function walk(x: Node) { for (const k of x.kids) { if (k.path === path) hit = { up: x, at: k }; walk(k); } })(root(id));
  return hit as { up: Node; at: Node } | null;
}
export function ask(path: string): Ask {
  const h = find(path)?.at;
  if (!h) throw "It is not there any more.";
  if (h.why) throw h.why;
  if (mode() === "full" || h.size > 25 * GB) throw "It is too large for the Recycle Bin, so it would be gone for good.";
  return { name: h.name, folder: !h.file, size: h.size, files: h.files, cloud: !!h.cloud, crowded: h.size > 12 * GB };
}
export function bin(path: string, was: Ask): boolean {
  if (ask(path).size !== was.size) throw "It changed since the question, so it stays where it is. Ask again.";
  const h = find(path)!, r = root(path.slice(0, 2)), into = r.kids.at(-1)!.kids.find((k) => k.name === "Recycle Bin")!;
  h.up.kids = h.up.kids.filter((k) => k !== h.at);
  into.size += h.at.size; into.files += h.at.files;
  const sum = (k: Node): number => { if (!k.file && !k.closed) { k.size = k.kids.reduce((s, x) => s + sum(x), 0); k.files = k.kids.reduce((s, x) => s + x.files, 0); } return k.size; };
  sum(r);
  return true;
}
