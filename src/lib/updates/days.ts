// Made-up days for the browser (`npm run dev`) and for looking at the page: localStorage "mock.updates" is
//   full (as standard), quiet, making, making:3 (stands still after 3 parts), offline, long, old (yesterday's page while today's is made), none (no page and no internet).
// Every place, person, company and story here is invented.
import { getCurrentWindow } from "@tauri-apps/api/window";
import { blank, pageDay } from "./logic";
import { FIRST, topic } from "./topics";
import { FIRST_COUNTRIES, isCountry, labelOf, partOf } from "./countries";
import type { Air, Airs, FeedLine, Find } from "./types";
import type { AiStory, CityWeather, Edition, Story } from "./types";

const DAY = 864e5, HOUR = 36e5;
const kind = () => { try { return localStorage.getItem("mock.updates") || "full"; } catch { return "full"; } };
const is = (k: string) => kind().split(":")[0] === k;
const dayOf = (back = 0) => pageDay(new Date(Date.now() - back * DAY));
const link = (s: string) => `https://example.com/${s}`;

// ---- Pictures: small drawn views, so nothing is fetched ----

type Look = [sky: string, low: string, far: string, near: string, sun: string];
const LOOKS: Record<string, Look> = {
  night: ["#1c2a4a", "#4a5f8a", "#24375a", "#131d33", "#f4ecd2"],
  sea: ["#bcd9de", "#e9efe6", "#5e95a3", "#2f6272", "#fff6da"],
  field: ["#d9e4c8", "#f4ecd0", "#8fa96b", "#566f42", "#f3c766"],
  dusk: ["#e8b28f", "#f6dcc0", "#a9665b", "#5b3a45", "#fff1cf"],
  town: ["#c9d3e2", "#eee8e2", "#8795ad", "#4b5872", "#ffe3a8"],
};
function view(name: keyof typeof LOOKS, seed: number, w = 480, h = 320): string {
  const [sky, low, far, near, sun] = LOOKS[name], r = (n: number) => ((Math.sin(seed * 97 + n * 31) + 1) / 2);
  const hill = (y: number, k: number) => `M0 ${h}V${y + r(k) * 30}C${w * 0.25} ${y - 40 * r(k + 1)} ${w * 0.4} ${y + 60 * r(k + 2)} ${w * 0.6} ${y}S${w * 0.85} ${y + 40 * r(k + 3)} ${w} ${y - 20 * r(k + 4)}V${h}Z`;
  const stars = name === "night" ? Array.from({ length: 60 }, (_, i) => `<circle cx='${Math.round(r(i + 9) * w)}' cy='${Math.round(((i * 53) % 100) / 100 * h * 0.62)}' r='${(0.6 + r(i) * 1.3).toFixed(1)}' fill='#fff' opacity='${(0.4 + r(i + 4) * 0.6).toFixed(2)}'/>`).join("") : "";
  const svg = `<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 ${w} ${h}' preserveAspectRatio='xMidYMid slice'><defs><linearGradient id='g' x2='0' y2='1'><stop stop-color='${sky}'/><stop offset='1' stop-color='${low}'/></linearGradient></defs><rect width='${w}' height='${h}' fill='url(#g)'/>${stars}<circle cx='${w * (0.25 + r(1) * 0.5)}' cy='${h * 0.32}' r='${name === "night" ? 13 : 30}' fill='${sun}'/><path d='${hill(h * 0.62, 2)}' fill='${far}'/><path d='${hill(h * 0.78, 6)}' fill='${near}'/></svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

// ---- A full day ----

const one: Story = { id: "one", line: "Tonight has the most shooting stars of the year. Look up after 21:00.", topic: "The night sky", url: link("stars"), source: "Merrow Sky Club", picture: view("night", 3) };
const world: Story[] = [
  { id: "w1", line: "Two countries at Lake Orrin end a fight about water after 40 years", topic: "Lake Orrin", url: link("orrin"), source: "The Merrow Post", picture: view("sea", 1) },
  { id: "w2", line: "The island of Tamsin turns off its last coal plant", topic: "Clean power", url: link("tamsin"), source: "Sample Herald", picture: view("field", 5), isNew: "New since Monday: the plant closed at noon, one week early." },
  { id: "w3", line: "12 people died in a storm at Port Sorrel. Help comes by sea.", topic: "Port Sorrel storm", url: link("sorrel"), source: "Sample Herald", picture: view("sea", 11), photo: { what: "The coast at Merrow", by: "Sam Ple", licence: "CC BY-SA 4.0", url: link("photo") } },
  { id: "w4", line: "A vaccine against river fever works in its large test", topic: "River fever", url: link("fever"), source: "Example Science", picture: view("town", 2) },
  { id: "w5", line: "The first full map of the Halden deep sea is free for everybody", topic: "Halden sea", url: link("halden"), source: "Example Science", picture: view("sea", 7) },
];
const brazil: Story[] = [
  { id: "b1", line: "Vale Claro opens a free bike path along its whole river", topic: "Vale Claro", url: link("vale"), source: "Jornal Exemplo", picture: view("field", 9) },
  { id: "b2", line: "Small payments by phone stay free in 2027", topic: "Phone payments", url: link("pay"), source: "Folha de Amostra", picture: view("dusk", 4) },
];
const uk: Story[] = [
  { id: "u1", line: "Night buses come to Little Fernley from January", topic: "Night buses", url: link("bus"), source: "Fernley Echo", picture: view("night", 8) },
  { id: "u2", line: "Student rent in Eastmere may rise by only 2% next year", topic: "Student rent", url: link("rent"), source: "Eastmere Times", picture: view("town", 6) },
];
const ai: AiStory[] = [
  { id: "a1", kind: "model", line: "Pebble 12B reads a whole book at once on a home PC", topic: "Pebble", url: link("pebble"), source: "Otter Lab", sizeGb: 12.4, fits: true },
  { id: "a2", kind: "model", line: "Lantern 70B writes code in nine languages", topic: "Lantern", url: link("lantern"), source: "Lantern Works", sizeGb: 41.5, fits: false },
  { id: "a3", kind: "tool", line: "Tidywave turns a voice note into a short list, with no account", topic: "Tidywave", url: link("tidywave"), source: "Example Tools", fits: true },
  { id: "a4", kind: "news", line: "Harbor 2 answers in half the time, for the same price", topic: "Harbor", url: link("harbor"), source: "Harbor Notes", cloud: true },
  { id: "a5", kind: "make", line: "Make this: a lamp that changes colour with your music, in one evening", topic: "Things to make", url: link("lamp"), source: "Sample Workshop" },
];
/** The stories of a topic. One that is not here has three made-up headlines, and theatre has nothing new today. */
const big = (id: string, line: string, source: string, picture?: string): Story => ({ id, line, topic: "", url: link(id), source, picture });
const repo = (id: string, topic: string, line: string, picture?: string): Story => ({ id, line, topic, url: link(id), source: "GitHub", picture });
const TOLD: Record<string, () => Story[]> = {
  github: () => [repo("r1", "Gym projects", "lifts-3d: 680 gym exercises in 3D, with a player for the web.", view("dusk", 31)), repo("r2", "For your PC", "fast-files: A fast file manager for Windows that never freezes.", view("town", 32)), repo("r3", "Pictures and video", "brush: Draws anime scenes from a sentence, on your own card.")],
  anime: () => [big("t1", "Copper Moon Season 2 starts today", "AniList", view("dusk", 21)), big("t2", "Paper Lantern gets a film on April 5", "Sample Anime News")],
  games: () => [big("t3", "Harbour Lights 3 comes out on March 5, 2027", "Example Games", view("sea", 22))],
  films: () => [big("t4", "The Lighthouse Keepers wins the Golden Reel for best film", "The Merrow Post", view("town", 23)), big("t5", "Season 4 of Orrin starts tonight", "TVmaze")],
  science: () => [big("t6", "The oldest tree in the world has a new record: 5,200 years", "Example Science", view("field", 24))],
  space: () => [big("t7", "The probe Lantern lands on the moon", "Merrow Sky Club", view("night", 25))],
  football: () => [big("t8", "Sampleton beats Exampton and wins the League Cup", "Sample Sport")],
  phones: () => [big("t9", "The Pebble Phone 9 is out today", "Example Tools", view("town", 26))],
};
const sampleOf = (id: string): Story[] => (id === "theatre" ? [] : [`${topic(id)!.name}: a small club in Merrow wins a big prize`, "The plan for next year is out, and it is longer than ever", "What changed in one quiet week"]
  .map((line, i) => big(`${id}-${i}`, line, ["Sample Herald", "The Merrow Post", "Example News"][i], i ? undefined : view((["town", "sea", "field", "dusk", "night"] as const)[id.length % 5], id.length + 50))));
/** What the videos of the week told about. */
const finds = (): Find[] => ([["Pebble Paint 4", "Pebble Paint 4 draws pictures in 4K and changes only what you ask for.", "art", "04:08"], ["Orrin Anime", "An open model that turns a drawing into a short anime scene, with the same face in each picture.", "art", "06:20"], ["Lantern Video 3", "Makes videos of 30 seconds with sound.", "art", "09:12"], ["Clip Sharp", "", "art", "10:01"], ["Harbor Voice", "Talks with you and stops when you do.", "sound", "12:43"], ["Tidywave Songs", "Writes a whole song from two lines of text.", "sound", "14:50"], ["Tamsin Worlds", "Turns one photo into a 3D world that you can walk through.", "space", "15:34"], ["Mesh Mill", "Makes a clean 3D model from a sentence.", "space", "17:02"], ["Pebble 5 Flash", "A quick model for everyday work that reads a whole book at once.", "model", "19:55"], ["Otter 9B", "Image-Text-to-Text model with 9B parameters.", "model", "21:02"], ["The robot on a skateboard", "", "more", "25:13"]] as [string, string, Find["kind"], string][])
  .map(([name, what, kind, at], i) => ({ name, what, kind, at, url: link(`find/${i}`), watch: link(`watch?t=${i}`), day: dayOf(1), picture: i % 4 === 3 ? undefined : view((["dusk", "sea", "night", "town", "field"] as const)[i % 5], i + 70) }));
const airing = (): Air[] => ([["Copper Moon", "5", 9, true], ["The Lantern Keeper of the Very Long Northern Road Season 3", "11", 21, true], ["Sea Town", "12", 6], ["Pebble Heroes", "1 to 3", 14], ["Moss Kingdom", "398", 16], ["Skyhook", "7", 17], ["Night Bakery", "2", 18], ["Paper Sails", "13", 19], ["Red Kite", "4", 22], ["Old Salt", "9", 23]] as [string, string, number, boolean?][])
  .map(([title, episode, h, mine = false], i) => ({ title, episode, at: new Date(new Date().setHours(h, 30, 0, 0)).toISOString(), url: link(`air/${i}`), picture: i === 5 ? undefined : view((["night", "sea", "field", "dusk", "town"] as const)[i % 5], i + 40, 320, 480), mine }));
/** What the row "Airing today" on Watch asks for. */
export const airs = (): Airs => ({ day: dayOf(), list: is("none") || is("quiet") ? [] : airing() });
/** The lines of the feeds that he added in Settings. */
const feedLines = (urls: string[]): FeedLine[] => urls.flatMap((u, i) => ["A small tool that names your files", "What I learned from a year without a car, two bikes and one very patient neighbour", "Version 2 is here", "Notes on a quiet week"].map((title, k) => ({ title, url: `${u}#${k}`, source: new URL(u).host, at: new Date(Date.now() - (k * 7 + i) * HOUR - 6e5).toISOString() }))).sort((a, b) => b.at.localeCompare(a.at));
const full = (): Edition => ({
  finds: finds(),
  date: dayOf(), madeAt: `${dayOf()}T07:02:00`, minutes: 3,
  warning: { line: "Strong wind until 22:00 today. Trains may be late.", url: link("wind"), from: "Merrow Weather Office" },
  one, world, brazil, uk, ai,
  waiting: [], failed: [],
});

// ---- The other days ----

const quiet = (): Edition => ({
  ...full(), minutes: 1, failed: ["ai", "Example Tools"], warning: undefined, world: [world[4]], brazil: [], uk: [uk[0]], ai: [], finds: [],
  one: { id: "q1", line: "Nothing big happened. Have a slow morning.", topic: "", url: "", source: "Life OS" },
});
const yesterday = (): Edition => ({ ...full(), date: dayOf(1), madeAt: `${dayOf(1)}T07:10:00`, warning: undefined });

const LONG = "Donaudampfschifffahrtselektrizitätenhauptbetriebswerkbauunterbeamtengesellschaft";
const longer = (s: Story, i: number): Story => ({ ...s, line: `${s.line.replace(/\.$/, "")}, and the people who live there say that this is the most important thing that has happened to them in a very long time${i % 2 ? "" : ", more than anybody expected"}`, topic: `${s.topic} and everything that belongs to it`, source: i === 1 ? LONG : `The ${s.source.replace("The ", "")} of the North and the South, Morning Edition` });
const long = (): Edition => {
  const e = full();
  return {
    ...e, minutes: 9,
    warning: { line: `Very strong wind, heavy rain and high water until tomorrow evening in all places along the coast. Do not go near the sea. ${LONG} is closed.`, url: link("wind"), from: "Merrow Weather Office, Department of Wind and Water" },
    one: { ...one, line: `The bridge between ${LONG} and the old harbour of Port Sorrel opens again after eleven years, three months and four days of work, and from tonight everybody may walk over it for free until the end of the year.`, picture: view("dusk", 2) },
    world: world.map(longer), brazil: brazil.map(longer), uk: uk.map(longer),
    ai: ai.map((a, i) => ({ ...longer(a, i), kind: a.kind, sizeGb: i === 1 ? 1234.56 : a.sizeGb, fits: a.fits, cloud: a.cloud })),
  };
};

const PARTS = [["one"], ["weather", "world"], ["brazil", "uk"], ["ai"]] as const;
/** Today's page after `n` steps of the work. */
function step(n: number): Edition {
  const e = full(), done = new Set<string>(PARTS.slice(0, n).flat());
  const got = blank(e.date) as Record<string, any>;
  for (const id of done) if (id !== "weather") got[id] = (e as Record<string, any>)[id];
  return { ...(got as Edition), madeAt: e.madeAt, minutes: 3, waiting: PARTS.slice(n).flat() };
}

// ---- The answers ----

const tell = (what: string) => { try { getCurrentWindow().emit(what); } catch { /* no window to tell */ } };
let began = 0; // when today's page was started, for the days that are being made
const EACH = 1600;
const steps = () => (kind().includes(":") ? +kind().split(":")[1] : began ? Math.min(PARTS.length, Math.floor((Date.now() - began) / EACH)) : 0);
function start() {
  if (began) return;
  began = Date.now();
  if (!kind().includes(":")) PARTS.forEach((_, i) => setTimeout(() => { tell("updates-changed"); if (i === 1) tell("updates-weather"); }, EACH * (i + 1) + 30));
}
/** The topics with their own two stories: the first ones are there from the start, one that is turned on later takes a moment. */
const since: Record<string, number> = Object.fromEntries([...FIRST, ...FIRST_COUNTRIES].map((id) => [id, 0]));
const SLOW = 2200;
/** The news of a country that was chosen, but for the first two. */
const homeOf = (id: string): Story[] => [["h1", `The trains of ${labelOf(id)} get new times in January`], ["h2", `${labelOf(id)} opens forty new libraries`]].map(([n, line]) => ({ id: `${id}-${n}`, line, topic: labelOf(id), url: link(`${id}/${n}`), source: "Sample Herald" }));
function follow(on: string[]) {
  const now = on.filter((id) => (topic(id)?.own || isCountry(id)) && since[id] === undefined);
  for (const id of now) since[id] = Date.now();
  if (now.length) setTimeout(() => tell("updates-changed"), SLOW + 30);
}
const withTopics = (e: Edition, on: string[], countries: string[]): Edition => {
  const lands = countries.filter((c) => partOf(c) === c && since[c] !== undefined && !gone.has(labelOf(c)));
  const mine = on.filter((id) => topic(id)?.own && since[id] !== undefined), ready = (id: string) => Date.now() - since[id] >= SLOW && !(is("making") && steps() < 6);
  return {
    ...e, topics: mine.filter(ready).map((id) => ({ id, stories: is("quiet") ? [] : (TOLD[id]?.() ?? sampleOf(id)).map((s, i) => (is("long") ? { ...longer(s, i), topic: "" } : s)) })),
    home: lands.filter(ready).map((id) => ({ id, stories: homeOf(id) })),
    waiting: [...e.waiting, ...[...mine, ...lands].filter((id) => !ready(id))], made: ["one", "world", "brazil", "uk", "ai", ...Object.keys(since)],
  };
};
const gone = new Set<string>(); // topics the user wants less of
const less = (e: Edition): Edition => {
  const some = <S extends Story>(l: S[]) => l.filter((s) => !gone.has(s.topic));
  return { ...e, one: e.one && !gone.has(e.one.topic) ? e.one : undefined, world: some(e.world), brazil: some(e.brazil), uk: some(e.uk), ai: some(e.ai), topics: e.topics?.map((t) => ({ ...t, stories: some(t.stories) })) };
};

export function today(on: string[], countries: string[], feeds: string[] = []): Edition | null {
  const e = page();
  if (e) e.feeds = feedLines(feeds);
  return e && withTopics(e, on, countries);
}
function page(): Edition | null {
  if (is("none")) return null;
  if (is("offline")) return less(yesterday());
  if (is("old")) return less(began && steps() >= PARTS.length ? full() : yesterday());
  if (is("making")) { start(); return less(step(steps())); }
  return less(is("quiet") ? quiet() : is("long") ? long() : full());
}
export function begin(on: string[]) {
  if (is("none") || is("offline")) throw "No internet. The last page stays.";
  follow(on);
  start();
}
export const lessOf = (topic: string, back = false) => { back ? gone.delete(topic) : gone.add(topic); };

const FOUR: Record<string, string[]> = {
  one: ["The best time is between 21:00 and 02:00. Look to the east, away from street lights.", "In a dark place you can see one or two each minute.", "They are small pieces of dust from an old comet. They burn high up in the air.", "You need no telescope. Give your eyes 15 minutes to get used to the dark."],
  w3: ["The storm came in the night, faster than the forecast said.", "About 800 people sleep in schools and sports halls.", "Three ships with food, water and doctors arrive today.", "The wind is weaker now. The road to the north is still closed."],
  a1: ["It is 12.4 GB, so it should fit on your card with a little room left.", "It reads about 300 pages at once. The one before read 60.", "In the maker's own test it is a little better than Pebble 8B at long texts.", "It is free, also for work. Nobody tried it on your PC yet."],
};
/** Four more lines. One story has none, to see how that looks. */
export async function more(id: string): Promise<string[]> {
  await new Promise((r) => setTimeout(r, id === "w4" ? 900 : 30)); // one is slow, to see the bars
  if (id === "u2" || id === "q1") return [];
  const four = FOUR[id] ?? ["This is what happened, in one short line.", "This is why it matters to people there.", "This is what both sides say about it.", "This is what comes next, and when."];
  return is("long") ? four.map((l, i) => (i === 1 ? `${l} ${LONG}` : `${l} ${l} ${l}`)) : four;
}

// ---- Weather: a winter day in three real cities, the numbers are invented ----

const SKY: Record<string, { zone: string; low: number; high: number; icon: string; rise: string; set: string; wet: [number, number] | null; rain: string; note?: string }> = {
  bristol: { zone: "Europe/London", low: 3, high: 9, icon: "cloudy", rise: "08:13", set: "16:06", wet: [5, 8], rain: "", note: "3 degrees colder than yesterday. Take a warm coat." },
  salvador: { zone: "America/Bahia", low: 24, high: 31, icon: "sunny", rise: "05:03", set: "17:57", wet: null, rain: "Dry all day. Very strong sun until 16:00." },
  lisbon: { zone: "Europe/Lisbon", low: 9, high: 15, icon: "partly-cloudy", rise: "07:51", set: "17:19", wet: [9, 11], rain: "Dry today, some rain late in the evening." },
};
const OTHER = { zone: "Europe/London", low: 6, high: 12, icon: "sunny", rise: "07:58", set: "16:31", wet: null, rain: "Dry all day." };
let towns = ["Bristol", "Salvador", "Lisbon"];
const known = new Set(towns);
const localHour = (t: number, zone: string) => new Date(t).toLocaleString("sv-SE", { timeZone: zone }).slice(0, 13).replace(" ", "T");
function city(name: string, here: boolean): CityWeather {
  const s = SKY[name.toLowerCase()] ?? OTHER, old = is("offline") ? 19 * HOUR : 0, first = Date.now() - old;
  const temp = (h: number) => (s.low + s.high) / 2 + ((s.high - s.low) / 2) * Math.cos(((h - 15) / 24) * 2 * Math.PI);
  const hours = Array.from({ length: 24 }, (_, i) => {
    const at = localHour(first + i * HOUR, s.zone);
    return { at: `${at}:00`, t: Math.round(temp(+at.slice(11)) * 10) / 10, rain: s.wet && i >= s.wet[0] && i <= s.wet[1] ? 60 + 9 * ((i * 7) % 4) : 5 + ((i * 11) % 22) };
  });
  const clock = (i: number) => hours[i].at.slice(11, 16);
  return {
    name, zone: s.zone, here, now: Math.round(hours[0].t), feels: Math.round(hours[0].t) - (s.high > 20 ? -3 : 3), icon: s.icon,
    rain: s.rain || `Dry until ${clock(s.wet![0])}, then take a coat.`, hours,
    days: Array.from({ length: 7 }, (_, i) => ({ date: new Date(first + i * DAY).toLocaleDateString("sv-SE", { timeZone: s.zone }), min: s.low + (i % 3) - 1, max: s.high - (i % 2) * 2, icon: ["cloudy", "rain", "sunny"][i % 3], rain: [25, 80, 5, 40, 90, 0, 15][i] })),
    note: here ? s.note : undefined, sunrise: s.rise, sunset: s.set, at: new Date(first).toISOString(),
  };
}
const LONG_TOWN = "Llanfairpwllgwyngyllgogerychwyrndrobwllllantysiliogogogoch";
const names = () => (is("long") && towns.length === 3 ? [LONG_TOWN, ...towns, "Tokyo", "Santiago de Compostela", "São José do Rio Preto", "Reykjavík"] : towns);
export function weather(): CityWeather[] {
  if (is("none") || (is("making") && steps() < 2)) return [];
  return names().map((n, i) => city(n, i === 0)).filter((c) => !towns.includes(c.name) || known.has(c.name));
}
export const cities = () => names();
/** The town in the settings file changed: it is the first city here too (updates/places.rs). */
export function town(old: string, now: string) {
  towns = [...(now ? [now] : []), ...towns.filter((t) => t.toLowerCase() !== (now || old).toLowerCase())];
  known.add(now);
}
/** A word with no letters is no city, like the engine's answer for a place it cannot find. */
export function setCities(list: string[]) {
  const bad = list.find((n) => !/\p{L}{2}/u.test(n) || /^(nowhere|xx+)$/i.test(n));
  if (bad) throw `No city called ${bad}.`;
  if (is("offline")) throw "No internet. Try again later.";
  towns = list.map((n) => n[0].toUpperCase() + n.slice(1));
  setTimeout(() => { for (const n of towns) known.add(n); tell("updates-weather"); }, 700); // the weather of a new city comes a moment later
}
