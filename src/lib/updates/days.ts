// Made-up days for the browser (`npm run dev`) and for looking at the page: localStorage "mock.updates" is
//   full (as standard), quiet, making, making:3 (stands still after 3 parts), offline, long, old (yesterday's page while today's is made), none (no page and no internet).
// Every place, person, company and story here is invented.
import { getCurrentWindow } from "@tauri-apps/api/window";
import { blank, pageDay } from "./logic";
import { FIRST, topic } from "./topics";
import { FIRST_COUNTRIES, isCountry, labelOf, partOf } from "./countries";
import type { AiStory, CityWeather, Edition, Line, Out, Story } from "./types";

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
  { id: "w3", line: "12 people died in a storm at Port Sorrel. Help comes by sea.", topic: "Port Sorrel storm", url: link("sorrel"), source: "Sample Herald" },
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
const good: Line[] = [
  { id: "g1", kind: "driver", line: "The graphics driver 26.12.1 is out. You have 26.11.1. AMD Software updates it." },
  { id: "g2", kind: "money", line: "1 pound buys 7.12 reais, up 1% in a week", url: link("money"), points: [7.01, 7.03, 6.99, 7.05, 7.04, 7.09, 7.12] },
  { id: "g3", kind: "space", line: "The space station flies over at 18:42, in the west, for 5 minutes" },
  { id: "g4", kind: "status", line: "The games shop Copper Cart is slow today", url: link("status") },
];
const soon = (n: number) => dayOf(-n);
const out: Out[] = [
  { id: "o1", kind: "out", title: "Moss Kingdom 2", line: "A big new game, out today.", url: link("moss"), cover: view("sea", 15, 300, 450) },
  { id: "o2", kind: "sale", title: "Steam Winter Sale", line: "Up to 90% off. The Quiet Orchard 75%, Harbour Lights 60%.", url: link("sale"), off: 90 },
  { id: "o3", kind: "cheaper", title: "The Quiet Orchard", line: "£12.49 on Steam, was £49.99.", url: link("orchard"), cover: view("field", 12, 300, 450), off: 75 },
];
/** Two stories at most for each topic. The ones that are not here had nothing big today. */
const big = (id: string, line: string, source: string, picture?: string): Story => ({ id, line, topic: "", url: link(id), source, picture });
const TOLD: Record<string, () => Story[]> = {
  anime: () => [big("t1", "Copper Moon Season 2 starts today", "AniList", view("dusk", 21)), big("t2", "Paper Lantern gets a film on April 5", "Sample Anime News")],
  games: () => [big("t3", "Harbour Lights 3 comes out on March 5, 2027", "Example Games", view("sea", 22))],
  films: () => [big("t4", "The Lighthouse Keepers wins the Golden Reel for best film", "The Merrow Post", view("town", 23)), big("t5", "Season 4 of Orrin starts tonight", "TVmaze")],
  science: () => [big("t6", "The oldest tree in the world has a new record: 5,200 years", "Example Science", view("field", 24))],
  space: () => [big("t7", "The probe Lantern lands on the moon", "Merrow Sky Club", view("night", 25))],
  football: () => [big("t8", "Sampleton beats Exampton and wins the League Cup", "Sample Sport")],
  phones: () => [big("t9", "The Pebble Phone 9 is out today", "Example Tools", view("town", 26))],
};
const full = (): Edition => ({
  date: dayOf(), madeAt: `${dayOf()}T07:02:00`, minutes: 3,
  warning: { line: "Strong wind until 22:00 today. Trains may be late.", url: link("wind"), from: "Merrow Weather Office" },
  one, world, brazil, uk, ai, good, out,
  picture: { line: "The valley of Halden just after sunrise, seen from a balloon.", file: view("dusk", 11, 1600, 900), credit: "Photo: Sample Pictures", url: link("picture") },
  night: { question: "Why is the sky dark at night when there are stars everywhere?", answer: "Because the universe has an age. Light from very far stars did not have the time to reach us yet, so between the stars we see dark.\n\nIt also grows. That stretches old light so far that our eyes cannot see it any more." },
  waiting: [], failed: [],
});

// ---- The other days ----

const quiet = (): Edition => ({
  ...full(), minutes: 1, failed: ["ai", "Example Tools"], warning: undefined, world: [world[4]], brazil: [], uk: [uk[0]], ai: [], good: [good[2]], out: [], picture: undefined, night: undefined,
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
    good: good.map((g) => ({ ...g, line: `${g.line.replace(/\.$/, "")}. ${g.kind === "status" ? LONG : "There is more to say about this than one line can hold, so it goes on."}` })),
    out: [{ ...out[0], title: "The Extraordinarily Long Adventures of Bartholomew Featherstonehaugh, Part 2", line: "A game on your list, with an even longer line under it" }, { ...out[1], title: LONG, until: soon(9) }, { id: "o4", kind: "cheaper", title: "Moss Kingdom", line: "£6.24 on Steam, was £24.99.", url: link("moss"), until: soon(3), off: 75 }],
    picture: { ...e.picture!, line: `${e.picture!.line} The people in the balloon waited three hours in the cold for this, and it was over in less than one minute.`, credit: `Photo: ${LONG}` },
    night: { question: "If I dig a hole straight through the middle of the earth and I jump into it, where do I come out, how long does it take and what do I feel on the way?", answer: Array.from({ length: 6 }, (_, i) => `${i + 1}. You fall faster and faster until the middle, then slower and slower. On the other side you stop for one moment at the edge of the hole. If nobody holds you, you fall back again.`).join("\n\n") },
  };
};

const PARTS = [["one"], ["weather", "world"], ["good"], ["brazil", "uk"], ["ai"], ["out"], ["picture"]] as const;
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
    ...e, topics: mine.filter(ready).map((id) => ({ id, stories: is("quiet") ? [] : (TOLD[id]?.() ?? []).map((s, i) => (is("long") ? { ...longer(s, i), topic: "" } : s)) })),
    home: lands.filter(ready).map((id) => ({ id, stories: homeOf(id) })),
    waiting: [...e.waiting, ...[...mine, ...lands].filter((id) => !ready(id))], made: ["one", "world", "brazil", "uk", "ai", "good", "out", "picture", ...Object.keys(since)],
  };
};
const gone = new Set<string>(); // topics the user wants less of
const less = (e: Edition): Edition => {
  const some = <S extends Story>(l: S[]) => l.filter((s) => !gone.has(s.topic));
  return { ...e, one: e.one && !gone.has(e.one.topic) ? e.one : undefined, world: some(e.world), brazil: some(e.brazil), uk: some(e.uk), ai: some(e.ai) };
};

export function today(on: string[], countries: string[]): Edition | null { const e = page(); return e && withTopics(e, on, countries); }
function page(): Edition | null {
  if (is("none")) return null;
  if (is("offline")) return less(yesterday());
  if (is("old")) return less(began && steps() > 0 ? step(steps()) : yesterday());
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
    days: Array.from({ length: 6 }, (_, i) => ({ date: new Date(first + i * DAY).toLocaleDateString("sv-SE", { timeZone: s.zone }), min: s.low + (i % 3) - 1, max: s.high - (i % 2) * 2, icon: ["cloudy", "rain", "sunny"][i % 3] })),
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
