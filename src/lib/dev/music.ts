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

// ---- Links ----

let line = 1;
const row = (more: A) => ({ line: line++, raw: "", ...more }) as A;
const told = (l: A) => ({ ...l, raw: `- ${l.name} · ${l.url}` });
const lists: { links: A[] } = {
  links: [
    row({ name: "Morning run", url: "https://open.spotify.com/playlist/made1", service: "Spotify", art: pic("run"), plain: false }),
    row({ name: "Slow Sunday", url: "https://music.youtube.com/playlist?list=made2", service: "YouTube Music", art: pic("sunday"), plain: false }),
    row({ name: "Deep work", url: "spotify:playlist:made3", service: "Spotify", art: "", plain: true }),
    row({ name: "Songs for a very long drive along the coast", url: "https://soundcloud.com/made/four", service: "SoundCloud", art: "", plain: true }),
  ],
};
const at = (l: number, raw: string) => {
  const x = lists.links.find((r) => r.line === l && told(r).raw === raw);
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
  albums = NAMES.map(([name, by, songs], i) => ({ id: `a${i}`, name, by, cover: i === 3 ? "" : pic(name), web: i === 2 ? "album-mori-lane-garden-tapes" : "", songs: songs.map((title, k) => ({ path: `${tone(150 + (k % 3) * 25)}#${i}-${k}`, title, artist: by })) }));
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

const VERSE: [number, string][] = [
  [0, "There's a lamp on in the kitchen"], [3, "and you whisper that you'll stay"], [6.2, "The walls begin to shake"], [8.8, "and all my careful towers fall"], [12, "Fly over the rooftops with me"],
  [14.8, "We were two matches on fire"], [17.8, "Now the harbour is so cold"], [20.8, "Go slow"], [24, "Say it loud!"], [26.2, "Hold on to the morning"], [28.4, "Hold on to the light"],
  [31, "My heart is a paper boat"], [33.8, "and the river turns around"], [36.8, "Break the silence in half"], [40.2, "Hold on to the morning"], [42.4, "Hold on to the light"], [45, "My heart is a paper boat"], [47.8, "and the river turns around"], [51, ""],
];

/** The cover of an album from the web is taken off. */
export const bareAlbum = (slug: string) => { albums = shelf().map((a) => (a.web === slug ? { ...a, cover: "", web: "" } : a)); };

export const answers: Record<string, (a: A) => any> = {
  /** The sounds of Focus. `mock.beats` = "none": none is saved. */
  beats: () => (localStorage.getItem("mock.beats") === "none" ? {} : Object.fromEntries(["wdDhTr_M7kA", "Dx5qFachd3A", "5yx6BWlEVcY", "S_MOd40zlYU", "aqKdwOkFu9Y", "cI0zN1nG3PQ", "4xDzrJKXOOY", "Hlp6aawXVoY"].map((id) => [id, `${tone(60)}#${id}`]))),
  lists: () => ({ links: lists.links.filter((l) => l.added || !how() || how() === "off").map(told) }),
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
  rename: (a: A) => { const x = at(a.line, a.raw); x.name = named(a.name); return told(x).raw; },
  move: (a: A) => { const x = at(a.line, a.raw), y = at(a.to, a.toRaw), l = lists.links, i = l.indexOf(x), k = l.indexOf(y); [l[i], l[k]] = [y, x]; [x.line, y.line] = [y.line, x.line]; },
  /** Takes it off, and gives what puts it back. */
  remove: (a: A) => { const x = at(a.line, a.raw), l = lists.links, i = l.indexOf(x); l.splice(i, 1); return { name: x.name as string, back: () => l.splice(i, 0, x) }; },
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
  /** Words made up for the check. `mock.lyrics`: "none", "plain", "quiet" or "offline". */
  words: async (a: A) => {
    await wait(200);
    const how = localStorage.getItem("mock.lyrics") ?? "", none = { id: 0, found: false, quiet: false, plain: "", lines: [] as A[] };
    if (how === "offline") throw "No words came. Is there internet?";
    if (how === "none") return none;
    if (how === "quiet") return { ...none, id: 3, found: true, quiet: true };
    if (how === "plain") return { ...none, id: 2, found: true, plain: VERSE.map(([, l]) => l).join("\n") };
    const lines = [0, 1, 2, 3, 4].flatMap((n) => VERSE.map(([at, text], i) => ({ at: 2 + n * 54 + at, end: 0, text: n && text && (i < 9 || i === 13) ? `${["", "And ", "Oh, ", "Well, ", "So "][n]}${text}` : text, words: [] })));
    return { ...none, id: a.other ? 4 : 1, found: true, lines };
  },
  // ---- Playlists. `mock.playlists` = "none": none yet. `mock.link` = "offline": YouTube does not answer.
  playlists: () => plays().map(shownList),
  listMake: async (a: A) => { await wait(80); const name = named(a.name); let id = name; for (let n = 2; plays().some((l) => l.id === id); n++) id = `${name} (${n})`; plays().push({ id, name, from: a.from, songs: [] }); answers.listAdd({ id, songs: a.songs }); return id; },
  listAdd: (a: A) => {
    const l = listOf(a.id), key = (s: A) => [s.title, s.artist, s.album].join("|").toLowerCase(), had = new Set(l.songs.map(key)), out: string[] = [];
    for (const s of a.songs) { const t = { title: String(s.title).replaceAll("·", "-").trim(), artist: s.artist ?? "", album: s.album ?? "", link: s.link ?? "" }; if (!t.title || had.has(key(t))) continue; had.add(key(t)); l.songs.push(t); out.push(rawOf(t)); }
    return { lines: out, had: a.songs.length - out.length };
  },
  listOut: (a: A) => { const l = listOf(a.id); for (const g of a.gone) { const i = l.songs.findLastIndex((s: A) => rawOf(s) === g); if (i >= 0) l.songs.splice(i, 1); } },
  listRename: (a: A) => { listOf(a.id).name = named(a.name); },
  listMove: (a: A) => { const l = listOf(a.id), [s] = l.songs.splice(lineAt(l, a.line, a.raw), 1); l.songs.splice(a.to - 4, 0, s); },
  listTake: (a: A) => { const l = listOf(a.id), i = lineAt(l, a.line, a.raw), [s] = l.songs.splice(i, 1); return { name: s.title as string, back: () => l.songs.splice(i, 0, s) }; },
  listDelete: (a: A) => { const l = listOf(a.id), i = plays().indexOf(l); plays().splice(i, 1); return { name: l.name as string, back: () => plays().splice(i, 0, l) }; },
  look: async (a: A) => {
    await wait(900);
    if (localStorage.getItem("mock.link") === "offline") throw "YouTube did not answer. Look at your internet.";
    if (/private/.test(a.url)) throw "YouTube shows this playlist to you alone. Set it to Unlisted there, then try again.";
    return { name: "Rainy window seat", from: a.url, songs: [["Low Tide (Official Audio)", "Ana Maré"], ["Orbit", "The Small Hours"], ["Glass Harbour", "Nils Oda"], ["Bees at Noon", "Mori Lane"], ["Umbrella Weather", "Pia Sol"], ["Last Stop", "Kilo Harbour"], ["A Lighthouse Keeper's Very Long Night Before the Storm", "Nils Oda"]].map(([title, artist], i) => ({ title, artist, album: "", link: `https://music.youtube.com/watch?v=made${i}` })) };
  },
  spotify: async () => { await wait(200); return [["Morning run", 42], ["Focus", 118], ["Liked songs", 640]].map(([name, n]) => ({ name, from: "", songs: Array.from({ length: n as number }, (_, i) => (i % 9 ? { title: `${name} ${i + 1}`, artist: `Band ${i % 30}`, album: "", link: "" } : { title: NAMES[i % 5][2][i % 3], artist: NAMES[i % 5][1], album: "", link: "" })) })); },
  bring: async () => { await wait(300); if (!chosen().length) chosen().push({ path: FIRST, there: true }); return { copied: 3, skipped: 1, into: FIRST }; },
  ideas: async (a: A) => {
    const how = localStorage.getItem("mock.ideas");
    await wait(a.look ? (how === "slow" ? 60_000 : 1200) : 40);
    if (a.look && how === "key") throw "Claude needs a key of your own first.";
    if (a.look && how === "broken") throw "Claude cannot be reached. Look at your internet.";
    const l = ideas[a.id] ?? [];
    if (a.look) ideas[a.id] = how === "none" ? l : [...l, ...IDEAS.slice(l.length, l.length + 6)];
    return { items: ideas[a.id] ?? [], due: !ideas[a.id] };
  },
};

const ideas: Record<string, A[]> = {};
const IDEAS = ["Paper Lantern|Pia Sol|Same slow drums and sea sounds", "Two in the Morning|Nils Oda|Quiet piano, close to Low Tide", "Orbit|The Small Hours|You play this band often", "Stairwell|Ivo Kern|Soft voice over a tape loop", "North Pier|Ana Maré|Her newer album, a little faster", "Salt|Mora & Finn|Two voices, one guitar",
  "Window Seat|Ada Lund|Calm, for the end of the list", "Ferry Lights|Nils Oda|From the album before", "Cold Tea|Pia Sol|Short and warm", "Tin Roof|Kasimir Bay|Rain, and not much else", "Slow Lift|The Small Hours|Their calmest song", "Harvest Moon Motel|Ivo Kern|A long outro to walk home to"].map((s) => { const [title, artist, why] = s.split("|"); return { title, artist, why }; });
let lists2: A[] | undefined;
const plays = () => (lists2 ??= localStorage.getItem("mock.playlists") === "none" || how() === "none" || how() === "player" ? [] : [
  { id: "Slow evening", name: "Slow evening", from: "https://music.youtube.com/playlist?list=PLmade1", songs: ["Low Tide|Ana Maré", "Glass Harbour|Nils Oda", "Orbit|The Small Hours", "Seed|Mori Lane", "Umbrella Weather|Pia Sol", "Dear January|Ana Maré", "Last Stop|Kilo Harbour"].map((s) => { const [title, artist] = s.split("|"); return { title, artist, album: "", link: "" }; }) },
  { id: "On the bus", name: "On the bus", from: "", songs: ["Route 9|Kilo Harbour", "Top Deck|Kilo Harbour"].map((s) => { const [title, artist] = s.split("|"); return { title, artist, album: "Night Bus", link: "" }; }) },
]);
const rawOf = (s: A) => ["- " + s.title, s.artist && `by ${s.artist}`, s.album && `album ${s.album}`, s.link && `link ${s.link}`].filter(Boolean).join(" · ");
const shownList = (l: A) => ({ ...l, songs: l.songs.map((s: A, i: number) => ({ ...s, line: i + 4, raw: rawOf(s) })) });
const listOf = (id: string) => { const l = plays().find((x) => x.id === id); if (!l) throw "This playlist is not there any more."; return l; };
const lineAt = (l: A, line: number, raw: string) => { if (!l.songs[line - 4] || rawOf(l.songs[line - 4]) !== raw) throw "The file changed. Reload and try again."; return line - 4; };
