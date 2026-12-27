// Made-up music for the page server (mock.ts). `mock.music`: "none", "player" (one player and nothing of your own), "off" (nothing plays, one player
// is open), or nothing for all of it. `mock.songs` = so many songs more. The sound is a quiet tone made here, no service is asked.
import { emit } from "@tauri-apps/api/event";

type A = Record<string, any>;
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
const how = () => (typeof localStorage === "undefined" ? "" : localStorage.getItem("mock.music") ?? "");
const hash = (s: string) => [...s].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7);

const tones = new Map<number, string>();
/** A soft tone of so many seconds, as a sound file. */
function tone(sec: number): string {
  const had = tones.get(sec);
  if (had) return had;
  const rate = 8000, n = rate * sec, v = new DataView(new ArrayBuffer(44 + n));
  const word = (at: number, s: string) => [...s].forEach((c, i) => v.setUint8(at + i, c.charCodeAt(0)));
  word(0, "RIFF"); v.setUint32(4, 36 + n, true); word(8, "WAVEfmt "); v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, 1, true);
  v.setUint32(24, rate, true); v.setUint32(28, rate, true); v.setUint16(32, 1, true); v.setUint16(34, 8, true); word(36, "data"); v.setUint32(40, n, true);
  for (let i = 0; i < n; i++) v.setUint8(44 + i, 128 + Math.round(6 * Math.sin((i / rate) * 2 * Math.PI * 220)));
  const at = URL.createObjectURL(new Blob([v.buffer], { type: "audio/wav" }));
  tones.set(sec, at);
  return at;
}
function pic(name: string): string {
  const h = hash(name) % 360, r = 40 + (hash(name) % 60);
  return `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="400" height="400"><rect width="400" height="400" fill="hsl(${h} 48% 38%)"/><circle cx="${120 + r}" cy="150" r="${70 + r}" fill="hsl(${(h + 40) % 360} 62% 62%)"/><path d="M0 400V${250 + r}Q120 ${190 + r} 220 ${270 - r / 2}T400 230V400z" fill="hsl(${(h + 200) % 360} 40% 26%)"/></svg>`)}`;
}

// ---- Links and stations ----

let line = 1;
const row = (more: A) => ({ line: line++, raw: "", ...more }) as A;
const told = (l: A) => ({ ...l, raw: `- ${l.name} · ${l.url}` });
const lists: { links: A[]; stations: A[] } = {
  links: [
    row({ name: "Morning run", url: "https://open.spotify.com/playlist/made1", service: "Spotify", art: pic("run"), plain: false }),
    row({ name: "Slow Sunday", url: "https://music.youtube.com/playlist?list=made2", service: "YouTube Music", art: pic("sunday"), plain: false }),
    row({ name: "Deep work", url: "spotify:playlist:made3", service: "Spotify", art: "", plain: true }),
    row({ name: "Songs for a very long drive along the coast", url: "https://soundcloud.com/made/four", service: "SoundCloud", art: "", plain: true }),
  ],
  stations: [
    row({ name: "Harbour FM", url: "tone", country: "Portugal", kind: "jazz" }),
    row({ name: "Night Owl Radio", url: "tone2", country: "Ireland", kind: "ambient" }),
    row({ name: "Quiet Hill", url: "https://quiet.invalid/live", country: "Norway", kind: "classical" }),
  ],
};
const kindOf = (a: A) => ([...lists.links].includes(a) ? lists.links : lists.stations);
const at = (l: number, raw: string) => {
  const x = [...lists.links, ...lists.stations].find((r) => r.line === l && told(r).raw === raw);
  if (!x) throw "The file changed meanwhile. Look again.";
  return x;
};
const SERVICES: [string, string][] = [["music.youtube.com", "YouTube Music"], ["youtube.com", "YouTube"], ["spotify.com", "Spotify"], ["soundcloud.com", "SoundCloud"], ["deezer.com", "Deezer"]];
const named = (name: string) => { const n = String(name ?? "").replace(/\s+/g, " ").replaceAll("·", "-").trim(); if (!n) throw "Give it a name."; return n; };

// ---- Your own songs ----

const NAMES: [string, string, string[]][] = [
  ["Low Tide", "Ana Maré", ["Salt on the Window", "Low Tide", "Two Boats", "The Ferry Is Late", "Lanterns", "Home by Water"]],
  ["Paper Planets", "The Small Hours", ["Orbit", "Paper Planets", "Gravity, Mostly", "Mission Control Sleeps", "Re-entry"]],
  ["Garden Tapes", "Mori Lane", ["Seed", "Rain Gauge", "Bees at Noon", "Compost", "First Frost"]],
  ["Night Bus", "Kilo Harbour", ["Route 9", "Top Deck", "Last Stop"]],
  ["Winter Letters", "Ana Maré", ["Dear January", "Snow on the Line", "Stamps", "Yours"]],
];
let albums: A[] = [];
function shelf(): A[] {
  if (albums.length) return albums;
  albums = NAMES.map(([name, by, songs], i) => ({ id: `a${i}`, name, by, cover: i === 3 ? "" : pic(name), songs: songs.map((title, k) => ({ path: `${tone(150 + (k % 3) * 25)}#${i}-${k}`, title, artist: by })) }));
  const more = Number(localStorage.getItem("mock.songs") ?? 0);
  for (let i = 0; i < more; i++) {
    if (i % 12 === 0) albums.push({ id: `m${i}`, name: `Made-up album ${i / 12 + 1}`, by: `Band ${(i / 12) % 40}`, cover: "", songs: [] });
    albums.at(-1)!.songs.push({ path: `${tone(150)}#m${i}`, title: `Song ${i % 12 + 1} of ${i / 12 + 1 | 0}`, artist: "" });
  }
  return albums;
}
const FIRST = "C:\\Users\\sample\\Music";
let folders: A[] | undefined;
const chosen = () => (folders ??= /none|player/.test(how()) ? [] : [{ path: FIRST, there: true }]);
const told2 = () => ({ chosen: chosen(), first: chosen().some((f) => f.path === FIRST) ? "" : FIRST });
let read = -1; // songs read so far, in a first look

// ---- The players of this PC ----

const can = { play: true, pause: true, next: true, prev: true };
let players: A[] | undefined;
let heard = false;
const pcNow = () => (players ??= how() === "none" ? [] : [
  { id: "Chrome", app: "Chrome", title: "Coastline (live at the pier)", artist: "Ana Maré", album: "", cover: "c1", playing: how() !== "off", pos: 71, len: 244, at: Date.now(), rate: 1, can },
  ...(how() ? [] : [{ id: "Spotify", app: "Spotify", title: "Gravity, Mostly", artist: "The Small Hours", album: "Paper Planets", cover: "c2", playing: false, pos: 12, len: 190, at: Date.now(), rate: 1, can: { ...can, prev: false } }]),
]);
/** Another player begins or stops, as Windows would tell it: for the checks. */
export const say = (list: A[]) => { players = list; if (heard) emit("music-now", list); };
if (typeof window !== "undefined") (window as unknown as { mockMusic: typeof say }).mockMusic = say;

export const answers = {
  /** The sounds of Focus. `mock.beats` = "none": none is saved. */
  beats: () => (localStorage.getItem("mock.beats") === "none" ? {} : { "wdDhTr_M7kA": `${tone(60)}#flow`, "aqKdwOkFu9Y": `${tone(60)}#rain`, "S_MOd40zlYU": `${tone(60)}#ambient` }),
  lists: () => (how() && how() !== "off" ? { links: lists.links.filter((l) => l.added).map(told), stations: lists.stations.filter((l) => l.added).map(told) } : { links: lists.links.map(told), stations: lists.stations.map((s) => told({ ...s, url: s.url.startsWith("tone") ? `${tone(600)}#${s.url}` : s.url })) }),
  startAdd: async (a: A) => {
    await wait(120);
    const name = named(a.name), url = String(a.url).trim(), known = /^https:\/\/[^/\s]+\.[^/\s]+/i.test(url) || /^spotify:[a-z]+:\w+/i.test(url);
    if (!known) throw "That is not a link Life OS can open. It begins with https:// or spotify:";
    const old = lists.links.find((l) => l.url === url);
    if (old) throw `This link is here already: ${old.name}.`;
    const host = url.startsWith("spotify:") ? "spotify.com" : new URL(url).host.replace(/^www\./, "");
    lists.links.push(row({ name, url, service: SERVICES.find(([h]) => host.endsWith(h))?.[1] ?? host, art: "", plain: false, added: true }));
  },
  startPicture: async (a: A) => { await wait(700); const l = lists.links.find((x) => x.url === a.url); if (!l || /soundcloud/.test(a.url)) return ""; return (l.art = pic(l.name)); },
  stationAdd: (a: A) => { if (!lists.stations.some((s) => s.url === a.url)) lists.stations.push(row({ name: named(a.name), url: a.url, country: a.country, kind: a.kind, added: true })); },
  rename: (a: A) => { const x = at(a.line, realRaw(a.raw)); x.name = named(a.name); return told(x).raw; },
  move: (a: A) => { const x = at(a.line, realRaw(a.raw)), y = at(a.to, realRaw(a.toRaw)), l = kindOf(x), i = l.indexOf(x), k = l.indexOf(y); [l[i], l[k]] = [y, x]; [x.line, y.line] = [y.line, x.line]; },
  /** Takes it off, and gives what puts it back. */
  remove: (a: A) => { const x = at(a.line, realRaw(a.raw)), l = kindOf(x), i = l.indexOf(x); l.splice(i, 1); return { name: x.name as string, back: () => l.splice(i, 0, x) }; },
  open: async (a: A) => { await wait(100); if (/four/.test(a.url)) throw "Windows found no program for it."; },
  folders: told2,
  folderAdd: async (a: A) => { await wait(200); const path = a.first ? FIRST : `D:\\Songs ${chosen().length}`; if (!chosen().some((f) => f.path === path)) { chosen().push({ path, there: true }); read = 0; } return told2(); },
  folderRemove: (a: A) => { folders = chosen().filter((f) => f.path !== a.folder); return told2(); },
  songs: async () => {
    if (!chosen().length) return { folders: 0, gone: [], albums: [], all: 0, left: 0 };
    const list = shelf(), all = list.reduce((n, x) => n + x.songs.length, 0);
    if (read >= 0 && read < all) { await wait(300); read = Math.min(all, read + 8); if (read < all) return { folders: 1, gone: [], albums: [], all, left: all - read }; }
    return { folders: chosen().length, gone: chosen().filter((f) => !f.there).map((f) => f.path), albums: list, all, left: 0 };
  },
  now: () => { heard = true; return pcNow(); },
  stop: () => { heard = false; },
  cover: async (a: A) => { await wait(60); return pic(a.key); },
  press: async (a: A) => {
    await wait(120);
    const p = pcNow().find((x) => x.id === a.id) ?? (a.id ? undefined : pcNow()[0]);
    if (!p || localStorage.getItem("mock.deaf")) throw "The player did not answer.";
    const t = Date.now();
    if (p.playing) p.pos += (t - p.at) / 1000;
    p.at = t;
    if (a.what === "play" || a.what === "pause") p.playing = a.what === "play";
    else Object.assign(p, { title: p.title === "Two Boats" ? "Lanterns" : "Two Boats", artist: "Ana Maré", album: "Low Tide", cover: `c${t % 9}`, pos: 0, len: 201 });
    if (heard) emit("music-now", pcNow());
    return p.id;
  },
  find: async (a: A) => {
    const q = String(a.text).trim().toLowerCase();
    if (q.length < 2) throw "Write 2 letters or more.";
    await wait(350);
    if (q === "offline") throw "The list of stations did not answer. Try again.";
    if (q === "nothing") return { list: [], mute: 0 };
    const list = Array.from({ length: q === "jazz" ? 34 : 3 }, (_, i) => ({ name: `${["Harbour", "Old Town", "Blue Door", "Late", "Riverside"][i % 5]} ${q[0].toUpperCase()}${q.slice(1)}${i > 4 ? ` ${i}` : ""}`, url: `${tone(600)}#found${i}${q}`, country: ["Portugal", "Brazil", "Ireland"][i % 3], kind: i % 4 ? "jazz" : "", rate: 128 }));
    return { list, mute: q === "jazz" ? 6 : 0 };
  },
};
/** The page has the address of a tone where the list has its short name. */
const realRaw = (raw: string) => raw.replace(/· blob:\S+#(tone2?)$/, "· $1");
