// Dev only: makes the answers of mock.ts enormous, strange or late, to find where a page breaks (scripts/e2e/limits.mjs). In localStorage:
// "mock.huge" = "1": thousands of rows, and a share of that with a smaller number ("0.1"). Photos, songs, the Windows bin, apps and chats have their own switches.
// "mock.odd" = "1": every fourth name is strange: 300 letters without a space, Arabic, emoji, HTML, nothing at all.
// "mock.twice" = "1": each line of a file that a hand can change stands there twice.
// "mock.net" = "fail", "never", "slow" (30 s) or "rubbish": what the internet says. Read at each call, so it can come back.
// "mock.locked" = a regular expression: these commands say that the file is open somewhere else.
/* eslint-disable @typescript-eslint/no-explicit-any */
type A = Record<string, any>;
const has = (k: string) => globalThis.localStorage?.getItem(k) ?? "";
const share = Number(has("mock.huge")) || 0;
const n = (many: number) => Math.max(1, Math.round(many * share));
const day = (k: number) => { const d = new Date(); d.setDate(d.getDate() + k); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`; };

let line = 1_000_000;
/** A row like `x` with a name, a line and an address of its own. */
function twin(x: any, i: number): any {
  if (typeof x === "string") return `${x} ${i}`;
  const y: A = { ...x };
  for (const k of ["name", "text", "title", "desc"]) if (typeof y[k] === "string") y[k] = `${y[k]} ${i}`;
  for (const k of ["id", "key", "path", "kept", "rel", "raw"]) if (y[k] && typeof y[k] === "string") y[k] = `${y[k]}~${i}`;
  if (typeof y.url === "string") y.url += `#${i}`;
  if (Array.isArray(y.items) && y.items[0]?.rel) y.items = y.items.map((e: A) => ({ ...e, rel: `${e.rel}~${i}` })); // the episodes of a series
  if (typeof y.id === "number") y.id += i * 1000;
  if (typeof y.file === "string") y.file = y.file.replace(/(\.md)?$/, ` ${i}$1`);
  if (typeof y.line === "number") y.line = ++line;
  return y;
}
const kept = new Map<string, any[]>(), grown = new WeakSet<object>();
/** The list `l` filled up to `many` rows, in its place. A list that is a copy each time gets the same rows each time. */
export function fill(name: string, l: any[] | undefined, many: number, more: (row: any, i: number) => void = () => {}) {
  if (!l?.length || grown.has(l)) return;
  let rows = kept.get(name);
  if (!rows) { rows = Array.from({ length: Math.max(0, n(many) - l.length) }, (_, i) => { const y = twin(l[i % l.length], i + 1); more(y, i); return y; }); kept.set(name, rows); }
  for (const y of rows) l.push(y);
  grown.add(l);
}
const WORDS = "the river was calm and we walked for an hour before it rained, then soup and a long talk about the summer. ";

/** What each command gets more of. `out` is what mock.ts gives, and often its own list, so a write finds the row again. */
const more: Record<string, (out: any, a: A) => void> = {
  plan_todos: (o) => fill("todos", o, 10_000, (y, i) => { y.done = i % 3 === 0; y.date = i % 4 ? day((i % 400) - 200) : null; }),
  plan_habits: (o) => fill("habits", o, 40),
  plan_habit_ticks: (o, a) => { for (let k = 0; k < 1830 && share; k++) { const d = day(-k); if (d >= a.from && d <= a.to) o[d] ??= ["Stretch", "Walk 20 minutes"].slice(k % 3 ? 0 : 1); } },
  plan_focus: (o) => fill("focus", o, 5000, (y, i) => { y.date = day(-(i % 1800)); }),
  notes_list: (o) => fill("notes", o, 3000, (y, i) => { y.pinned = i % 100 === 0; y.mtime -= i * 1e6; if (i === 0) Object.assign(y, { title: "The very long note", pinned: true, body: Array.from({ length: Math.round((2 << 20) / 107) }, (_, k) => (k % 9 ? WORDS : WORDS + "\n\n")).join("") }); }),
  life_lists: (o) => { fill("lists", o, 150); for (const l of o.slice(0, 2)) fill(l.file, l.items, 5000); },
  life_people: (o) => fill("people", o, 1000, (y, i) => { y.born = `${1950 + (i % 60)}-${String((i % 12) + 1).padStart(2, "0")}-${String((i % 28) + 1).padStart(2, "0")}`; }),
  life_trips: (o) => fill("trips", o, 500, (y, i) => { const k = (i - 100) * 12; y.from = day(k); y.to = day(k + 6); y.packing = y.packing.map((x: A, j: number) => twin(x, i * 100 + j)); }),
  proj_list: (o, a) => a.folder === "projects" && !a.archived && (fill("projects", o, 100, (y, i) => { y.items = y.items.map((x: A, j: number) => twin(x, i * 100 + j)); }), fill("steps", o.find((e: A) => e.title === "Paint the hall")?.items, 1000)),
  calendar_events: (o, a) => { const s = +new Date(a.from), e = +new Date(a.to); for (const x of events()) if (+new Date(x.end) > s && +new Date(x.start) < e && a.calendars.includes(x.calendar_id)) o.push(x); },
  money_all: (o) => fill("money", o, 20_000, (y, i) => { y.date = day(-(i % 1500)); }),
  shopping: (o) => { fill("shop albums", o.albums, 60); },
  wb_groceries: (o) => fill("groceries", o, 1000),
  wb_usual: (o) => fill("usual", o, 1000),
  wb_food: (o) => fill("food", o, 1000),
  wb_recipes: (o) => fill("recipes", o, 1000),
  wb_selfcare: (o) => { fill("ideas", o.ideas, 500); },
  gym_sessions: (o) => { fill("gym", o, 1500, (y, i) => { y.date = day(-(i % 1825)); y.n = 1000 + i; }); o.sort((x: A, y: A) => x.date.localeCompare(y.date)); }, // oldest first
  history_list: (o, a) => fill(`history ${a.kind}`, o, 5000, (y, i) => { y.date = day(-(i % 3000)); }),
  media_list: (o, a) => fill(`media ${a.file}`, o, 2000),
  library_scan: (o) => { for (const k of ["movies", "youtube"]) fill(k, o[k], 2000); for (const k of ["series", "anime", "manga", "comics"]) fill(k, o[k], 200); },
  games_installed: (o) => fill("games", o, 3000),
  playtime_list: (o) => fill("playtime", o, 3000),
  journal_list: (o) => { const had = new Set(o.map((x: A) => x.date)); for (let k = 1; k < n(1825); k++) if (!had.has(day(-k))) o.push({ date: day(-k), first: WORDS, words: 22 }); o.sort((x: A, y: A) => y.date.localeCompare(x.date)); },
  home_cleaning: (o) => fill("jobs", o, 500),
  clips_scan: (o, a) => fill(`clips ${a.kind}`, o, a.kind === "clips" ? 50_000 : 60_000, (y, i) => { y.mtime = Date.now() - i * 5e5; y.game = `Game ${i % 200}`; y.name = `Scene ${i}`; y.size = 1000 + i; }), // about 5,000 a month
  albums_list: (o) => { for (let i = o.length; i < n(500); i++) o.push({ name: `Album ${i}`, cover: "", items: [] }); },
  documents_list: (o) => fill("documents", o.list, 2000),
  bin_list: (o) => fill("bin", o, 3000),
  shelf_list: (o) => fill("shelf", o, 1000),
  near_dates: (o) => fill("near", o, 500),
  pill_said: (o) => fill("said", o, 500),
  tasks_waiting: (o) => { if (Array.isArray(o)) fill("waiting", o, 100); },
  faces_page: (o) => { fill("faces", o.people, 400); fill("strangers", o.strangers, 1000); },
  startup_list: (o) => fill("startup", o, 600),
  updates_last: (o) => { if (Array.isArray(o.items)) fill("updates", o.items, 400); },
  music_lists: (o) => { fill("links", o.links, 500); fill("stations", o.stations, 500); },
  learning_index: (o) => { fill("courses", o.courses, 60); for (const c of o.courses.slice(0, 2)) fill(c.id, c.lessons, 1000); },
  theory_state: (o) => { if (Array.isArray(o.tests)) fill("tests", o.tests, 1000); },
  dict_words: (o) => { fill("fixes", o.fixes, 2000); fill("spelling", o.spelling, 2000); },
  discover_list: (o) => { for (const r of o.rows) fill(`row ${r.id ?? r.title ?? r.name}`, r.cards, 400); },
  jarvis_list: (o) => fill("remembers", o, 500),
  walls_list: (o) => fill("walls", o, 1000),
  search_data: (o) => fill("search", o, 5000),
  services_places: (o) => fill("places", o, 1000),
};
/** 20,000 events: 200 of them today, the others over six years. */
let made: A[] | undefined;
const events = () => (made ??= Array.from({ length: n(20_000) }, (_, i) => {
  const d = day(i < n(200) ? 0 : (i % 2200) - 1100), h = String(i % 23).padStart(2, "0"), all = i % 25 === 0;
  return { id: `huge-${i}`, calendar_id: ["demo", "uni", "gym"][i % 3], title: `Event number ${i}`, start: all ? d : new Date(`${d}T${h}:15`).toISOString(), end: all ? d : new Date(`${d}T${h}:55`).toISOString(), all_day: all, location: "", recurring_id: "", note: "", zone: "" };
}));

const ODD = ["W".repeat(300), "مرحبا بالعالم هذا اسم طويل جدا", "漢字仮名交じり文がとても長く続く名前", "👨‍👩‍👧‍👦🏳️‍🌈👩🏽‍🚀", "Z̷̢̛͎̀̍a̶͚͗l̸̳͆g̵̱̈o̴̼̚".repeat(4), "a\u200bb\u200d\u2060c", '<img src=x onerror="window.ranHtml=1">', "**bold** [x](javascript:alert(1)) <b>raw</b>", "", "1e308"];
const NAMES = /^(name|title|text|desc|first|note|what|body|location|by|artist|album|details|gift)$/;
let odd = 0;
/** The same answer, with strange words in place of every fourth name. */
function strange(v: any): any {
  if (Array.isArray(v)) return v.map(strange);
  if (!v || typeof v !== "object") return v;
  return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, typeof x === "string" && NAMES.test(k) && odd++ % 4 === 0 ? ODD[(odd >> 2) % ODD.length] : strange(x)]));
}

const NET = /^(weather|updates_(today|make|more|weather|check|last)|cover_|covers_|services_(find|search|picture)|title_blurb|trailer_find|discover_|music_(lyrics|radio_find|now_cover)|foryou_|free_games|sponsor_find|library_subs)/;
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
/** What goes wrong before the answer: throws, waits, or gives `{ rubbish }`. */
export async function trouble(cmd: string): Promise<{ rubbish: unknown } | undefined> {
  const locked = has("mock.locked"), net = NET.test(cmd) && has("mock.net");
  if (locked && new RegExp(locked).test(cmd)) throw "The file is open in another program. Close it there and try again.";
  if (net === "fail") throw "No answer from the internet.";
  if (net === "never") await new Promise(() => {});
  if (net === "slow") await wait(30_000);
  if (net === "rubbish") return { rubbish: ["<html>502 Bad Gateway</html>", null, 0, {}, []][cmd.length % 5] };
}
/** Files that a hand can write in: a line may stand there twice. plan.rs reads a habit once, gym.rs numbers its workouts. */
const BY_HAND = /^(plan_todos|read_goals|life_people|life_lists|wb_(usual|food|groceries)|media_list|history_list|money_all|home_cleaning|services_places)$/;
/** The answer of mock.ts, made bigger and stranger. */
export function swell(cmd: string, a: A, out: unknown): unknown {
  if (share && out) more[cmd]?.(out, a);
  if (has("mock.twice") && BY_HAND.test(cmd) && Array.isArray(out)) out = out.flatMap((x) => [cmd === "life_lists" ? { ...x, items: x.items.flatMap((y: A) => [y, { ...y, line: ++line }]) } : x, ...(cmd === "life_lists" ? [] : [typeof x === "object" && "line" in x ? { ...x, line: ++line } : x])]);
  return has("mock.odd") && !/^(settings|prefs|photos_|preview)/.test(cmd) ? strange(out) : out;
}
/** Time spent here and in `JSON` is the mock's and not the page's: limits.mjs takes it off. */
export const spent: [number, number][] = ((globalThis as any).mockSpent = []);
