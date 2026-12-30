// Made-up games for Games > Discover in a hidden browser. localStorage "mock.discover": "none" is before the first answer, "offline" without
// internet, "first" fetches for some seconds, "real" reads the answer of a real run from static/_real, which is never committed.
import type { Game, Row, View } from "$lib/discover/api";

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms)), D = (n: number) => { const d = new Date(); d.setDate(d.getDate() + n); return d.toLocaleDateString("sv"); };
const NAMES = "Moss Harbor 2,Iron Lantern,Paper Kingdoms,The Quiet Lighthouse,Duskfall,Copper & Crow,Ninth Floor,Neon Orchard,Frostline,Lumen,Old Salt,Pocket Raiders,Quarry,Red Kite,Sable Night,Tin Soldiers Remembered,Umbra,Velvet Rails,Wild Signal,A Very Long Road Home Through the Sleeping Mountains of the North,Yonder,Zephyr Station,Little Gods,Orbit Diner,Rust and Rain,Coldwater,Glass Coast,Night Ferry,Hollow Pines,Skyhook,Gravel Road,Bit Smith".split(",");
const TAGS: Record<number, string> = { 19: "Action", 21: "Adventure", 122: "Role playing", 1742: "Good story", 1716: "Roguelike", 1664: "Puzzle", 97376: "Cosy", 9: "Strategy" }, KEYS = Object.keys(TAGS).map(Number);
const game = (i: number, more: Partial<Game> = {}): Game => {
  const pics = Object.fromEntries(["wide", "tall", "hero", ...Array.from({ length: 7 }, (_, n) => `shot${n}`)].map((k) => [k, "x"]));
  return { id: 100 + i, name: NAMES[i % NAMES.length], text: "Row out to the last lamp on the coast and find out who still lights it. Build, trade and sleep under the stars, alone or with a friend.", maker: "Sample Works", date: D(-900 + i * 9), about: "", soon: false, early: i % 9 === 4,
    tags: [KEYS[i % 8], KEYS[(i + 3) % 8], KEYS[(i + 5) % 8]], percent: 80 + (i * 7) % 20, reviews: 900 + i * 3127, price: `£${8 + ((i * 5) % 40)}.99`, was: "", off: 0, until: "", free: false, mac: i % 3 === 0, linux: i % 2 === 0, deck: i % 4 === 0, ways: [2, ...(i % 2 ? [1, 28] : [9])], pics, film: i % 5 === 3 ? "" : "https://film.invalid/a.m3u8", clip: "", why: "", here: {}, url: "", planned: false, ...more };
};
const cheap = { off: 60, was: "£24.99", price: "£9.99", until: D(6) }, soon = { soon: true, percent: 0, reviews: 0, price: "" };
const few = (from: number, n: number, more: (i: number) => Partial<Game>) => Array.from({ length: n }, (_, i) => game(from + i, more(i)));

const page = (): View => ({
  made: D(0), today: D(0), busy: false, tags: TAGS,
  top: [game(0, { why: "like Hades" }), game(1, { date: D(-6) }), game(3, { ...soon, date: D(18) }), game(4, cheap), game(5, { why: "like Celeste" }), game(19, { date: D(-2) })],
  rows: [
    { id: "like", cards: [game(26, { ...cheap, why: "plan" }), ...few(6, 14, (i) => ({ why: i % 3 ? "like Hades" : "like Celeste", ...(i % 4 === 1 && cheap) }))] },
    { id: "cheap", cards: [game(27, { why: `free ${D(4)}`, url: "https://store.epicgames.com/p/sample", price: "", text: "", tags: [], reviews: 0, film: "", pics: { wide: "x" } }), ...few(100, 12, () => cheap)] },
    { id: "new", cards: few(40, 12, (i) => ({ date: D(-i * 3) })) },
    { id: "soon", cards: few(60, 12, (i) => ({ ...soon, date: D(3 + i * 9), about: i > 8 ? "2027" : i > 6 ? "March 2027" : "", price: i % 3 ? "" : "£29.99" })) },
    { id: "played", cards: few(80, 12, (i) => ({ why: `played ${931204 >> i}`, ...(i < 2 && { free: true, price: "" }) })) },
  ],
  kinds: KEYS.map((id, i) => ({ id, name: TAGS[id], n: 90 - i })),
});

/** A drawn picture: hills under a sky, another one for each game and place. */
const drawn = new Map<string, string>();
function draw(id: number, what: string) {
  const key = `${id}-${what}`, had = drawn.get(key);
  if (had) return had;
  const [w, h] = what === "tall" ? [300, 450] : what === "hero" ? [1240, 400] : [616, 353], c = Object.assign(document.createElement("canvas"), { width: w, height: h }), g = c.getContext("2d")!;
  const hue = (id * 47 + what.length * 9 + (what.charCodeAt(4) || 0) * 31) % 360, sky = g.createLinearGradient(0, 0, 0, h);
  sky.addColorStop(0, `hsl(${hue} 40% 22%)`); sky.addColorStop(1, `hsl(${(hue + 40) % 360} 60% 62%)`);
  g.fillStyle = sky; g.fillRect(0, 0, w, h);
  g.fillStyle = "#fff4d6"; g.beginPath(); g.arc(w * (0.2 + ((id * 13) % 60) / 100), h * 0.3, h * 0.09, 0, 7); g.fill();
  for (let k = 0; k < 4; k++) { g.fillStyle = `hsl(${(hue + 190) % 360} 30% ${38 - k * 8}%)`; g.beginPath(); g.moveTo(0, h); for (let x = 0; x <= w; x += 8) g.lineTo(x, h * (0.5 + k * 0.12) + Math.sin(x / (50 + k * 21) + id + k * 2) * h * 0.07); g.lineTo(w, h); g.fill(); }
  const src = c.toDataURL("image/jpeg", 0.8);
  drawn.set(key, src);
  return src;
}

const how = () => localStorage.getItem("mock.discover") ?? "";
type Real = { view: View; pages: Record<number, unknown>; kinds: Record<number, Game[]> };
let real: Promise<Real> | undefined, since = 0;
const truth = () => (real ??= fetch("/_real/discover.json").then((r) => r.json()));
const none = (): View => ({ ...page(), made: "", top: [], rows: [], kinds: [], tags: {} });

/* eslint-disable @typescript-eslint/no-explicit-any */
export const discover: Record<string, (a: any) => unknown> = {
  discover_list: async () => {
    if (how() === "real") return (await truth()).view;
    if (/none|offline/.test(how())) return none();
    if (how() === "first") { const on = since && Date.now() - since > 6000; return on ? page() : { ...none(), busy: !!since }; }
    await wait(120);
    return page();
  },
  discover_fresh: () => { if (how() === "offline") throw "You are offline."; if (how() === "first" && !since) since = Date.now(); return how() === "none" || (how() === "first" && Date.now() - since < 6000); },
  discover_kind: async ({ tag }) => { await wait(150); return how() === "real" ? ((await truth()).kinds[tag] ?? []) : few(tag % 50, 40, (i) => (i % 5 === 2 ? cheap : {})); },
  discover_find: async ({ q }) => { const v = how() === "real" ? (await truth()).view : page(), had = new Set<number>(); return v.rows.flatMap((r: Row) => r.cards).filter((g: Game) => g.name.toLowerCase().includes(q.trim().toLowerCase()) && !had.has(g.id) && had.add(g.id)).slice(0, 5); },
  discover_game: async ({ id }) => {
    if (how() === "real") { const r = await truth(); return r.pages[id] ?? { needs: { size: "40 GB", memory: "16 GB", graphics: "" }, like: r.view.rows[0].cards.slice(4, 14), tags: [] }; }
    await wait(500);
    return { needs: { size: "12 GB", memory: "8 GB", graphics: "Any with 4 GB" }, like: few(id % 20, 10, () => ({})), tags: ["Adventure", "Cosy"] };
  },
  discover_picture: async ({ id, what }) => { if (how() === "real") return `/_real/${id}-${what}.jpg`; await wait(60); return id % 23 === 7 ? null : draw(id, what); },
};
