// Dev only: made-up numbers for PC > Activity that move from second to second, with the shapes of src-tauri/src/pc/activity.rs.
// localStorage "mock.activity": "none" (nothing runs), "busy", "plugged", "still" (no battery), "small" (the window is minimised), "broken" or "reading".
import type { Now, Row } from "../pc/activity-logic";

const GB = 1024 ** 3, MB = 1024 ** 2;
const app = (key: string, name: string, mem: number, cpu: number, more: Partial<Row> = {}): Row => ({ key, icon: null, name, kind: "app", part: "", tool: false, cpu, mem: mem * MB, disk: 0, gpu: 0, count: 1, end: true, asked: null, ends: 0, ...more });
let rows: Row[] = [
  app("m64:Web Browser", "Web Browser", 3420, 4.2, { count: 31, gpu: 6, disk: 2.1e6 }), app("m64:Studio", "Studio One of the very long names, Community Edition 2026 with extras", 2210, 1.4, { count: 6 }),
  app("e:Kart", "Kart Night", 1890, 11, { gpu: 48, disk: 8.4e6 }), app("u:Chatter", "Chatter", 960, 0.7, { count: 7, gpu: 1.2 }), app("m64:Notes for Trips", "Notes for Trips", 610, 0.2, { count: 4 }),
  app("life", "Life OS", 540, 0.6, { kind: "life", end: false, count: 6 }), app("linux", "Linux", 1240, 0.9, { kind: "other", end: false }),
  // The zip tool runs for the command line, and the music has no window: no button.
  app("m64:Video Player", "Video Player", 320, 2.1, { gpu: 9, disk: 1.2e6 }), app("m64:Zip Tool", "Zip Tool", 44, 0, { disk: 61e6, tool: true, end: false }), app("m64:Music", "Music", 285, 0.4, { end: false }), app("m64:Cloud (service)", "Cloud Drive", 210, 0.3, { part: "service", end: false }),
  app("windows", "Windows", 4100, 3.1, { kind: "windows", end: false, count: 168, disk: 0.6e6, gpu: 2 }),
];
const born = Date.now(), at = () => (Date.now() - born) / 1000;
/** A slow walk with a little noise: each name has its own way, and no jump is large. */
const wave = (seed: number, size: number, t = at()) => size * (0.55 * Math.sin(t / 5 + seed) + 0.3 * Math.sin(t / 2.1 + seed * 3) + 0.15 * Math.sin(t * 1.7 + seed * 7));
const asked = new Map<string, number>(); // when, by key
const mode = () => globalThis.localStorage?.getItem("mock.activity") ?? "";

export function now(): Now | null {
  if (mode() === "small") return null;
  if (mode() === "broken") throw "Windows did not give the numbers.";
  const t = at(), busy = mode() === "busy" ? 58 : 0;
  // An app closes a second after it was asked. "Chatter" stays in the corner of the screen, as such apps do.
  for (const [key, when] of asked) if (key !== "u:Chatter" && Date.now() - when > 1200) { rows = rows.filter((r) => r.key !== key); asked.delete(key); }
  const all = mode() === "none" ? rows.filter((r) => r.kind === "windows") : rows;
  const live = all.map((r, i) => ({
    ...r, cpu: Math.max(0, r.cpu + wave(i, r.cpu * 0.7)), mem: Math.round(r.mem + wave(i * 2 + 1, Math.min(r.mem * 0.22, 420 * MB), t / 3)), disk: Math.max(0, Math.round(r.disk + wave(i + 4, r.disk))),
    gpu: Math.max(0, r.gpu + wave(i + 2, r.gpu * 0.4)), asked: asked.has(r.key) ? Date.now() - asked.get(r.key)! : null, ends: asked.has(r.key) ? r.count : 0,
  }));
  const sum = (k: "cpu" | "disk" | "gpu") => live.reduce((n, r) => n + r[k], 0);
  const plugged = mode() === "plugged";
  return {
    cpu: Math.min(100, sum("cpu") + busy), cpu_name: "Example Chip 7 8845", mem: live.reduce((n, r) => n + r.mem, 0) + (busy ? 5 * GB : 0.4 * GB), mem_total: 23.3 * GB,
    disk: Math.min(100, Math.max(0, 9 + wave(1, 9) + busy)), disk_read: sum("disk") * 0.7, disk_write: sum("disk") * 0.3,
    net_down: Math.max(0, 2.4e6 + wave(3, 2.3e6) + (t % 45 > 30 ? 9e6 : 0)), net_up: Math.max(0, 260e3 + wave(6, 240e3)), gpu: Math.min(100, sum("gpu")), gpu_name: "Example Graphics 780M",
    battery: mode() === "still" ? null : { percent: plugged ? 64 + t / 60 : Math.max(1, 71 - t / 60), plugged, charging: plugged, watts: 14.2 + wave(2, 3), left: plugged ? 3100 : 11_400 },
    rows: mode() === "reading" ? null : live,
  };
}
export function close(key: string) {
  const r = rows.find((r) => r.key === key);
  if (!r) throw "It is not running any more.";
  if (!r.end) throw `Life OS does not end ${r.name}.`;
  asked.set(key, Date.now());
}
export function force(key: string) {
  if (!asked.has(key)) throw "Ask it to close first.";
  rows = rows.filter((r) => r.key !== key);
  asked.delete(key);
}
