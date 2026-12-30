// Dev only (hooks.client.ts): every Tauri command answered in memory with sample data, so `npm run dev` runs in a browser.
// Shapes follow the Rust structs; data follows the Life OS sample notes. Writes change memory and are gone on reload.
import { discover } from "./mock-discover";
import { emit } from "@tauri-apps/api/event";
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { slug } from "../media/cover-logic";
import { kindOfFile, relOf } from "../media/album-logic";
import * as paper from "../updates/days";
import { topicsOf } from "../updates/topics";
import { countriesOf } from "../updates/countries";
import * as pcDisk from "./pc-disk";
import * as pcBin from "./pc-bin";
import { ofLife } from "../pc/bin-logic";
import * as pcNow from "./pc-now";
import { answers as music, bareAlbum } from "./music";
import { makes } from "./make";
import { townOf } from "../prefs-logic";
import { recipesMock } from "./mock-recipes";
import { shoppingMock } from "./shopping";
import { spent, swell, trouble } from "./huge";
import { ownBack, ownMock } from "./own-mock";
import drivingLessons from "../life/theory/lessons.json";
import { isoDay } from "../ui/date";

type A = Record<string, any>;
const pad = (n: number) => String(n).padStart(2, "0");
const ymd = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const day = (k: number, base = new Date()) => { const d = new Date(base); d.setDate(d.getDate() + k); return d; };
const D = (k: number) => ymd(day(k));
const T = (k: number) => +day(-k); // the time of a file that changed k days ago
const touched = new Map<string, number>();
/** Lists and projects with the time their file changed last. */
const stamped = <X extends A>(all: X[]) => all.map((x, i) => ({ ...x, mtime: touched.get(x.file) ?? T(2 + ((i * 5 + 3) % 7)) }));
let talk: { name: string; from: number; on: boolean; lines: A[] } | undefined; // the made-up microphone of the Brain dump
// The made-up alarms of Plan > Clock. `mock.clock` = "none" has no alarm, "off" no background that rings.
type MockAlarm = { line: number; time: string; name: string; on: boolean; days: number[]; before: number; gap: number; skip: string | null };
const rang: { alarms: MockAlarm[]; timer: { name: string; secs: number; ends: number | null; left: number } | null; last: number[] } = {
  alarms: typeof localStorage !== "undefined" && localStorage.getItem("mock.clock") === "none" ? [] : [
    { line: 4, time: "06:15", name: "Wake up", on: true, days: [0, 1, 2, 3, 4], before: 3, gap: 5, skip: null },
    { line: 5, time: "09:00", name: "Airport, check the passport and the tickets", on: true, days: [], before: 1, gap: 30, skip: null },
    { line: 6, time: "22:30", name: "Alarm", on: false, days: [6], before: 0, gap: 5, skip: null },
  ],
  timer: null, last: [600, 900, 1800],
};
const clockRaw = (a: MockAlarm) => `[${a.on ? "x" : " "}] ${a.time} · ${a.name} · ${a.days.join(" ")} · ${a.before} ${a.gap} · ${a.skip}`;
const theAlarm = (a: A) => { const it = rang.alarms.find((x) => x.line === a.line); if (!it || clockRaw(it) !== a.raw) throw "That alarm changed since. Reload."; return it; };
function clockNow() {
  const now = Date.now(), t = rang.timer;
  if (t?.ends && t.ends <= now) rang.timer = null;
  return { rings: localStorage.getItem("mock.clock") !== "off", last: [...rang.last], timer: rang.timer && { ...rang.timer }, alarms: rang.alarms.map((a) => {
    let due: number | null = null;
    for (let i = 0; a.on && due === null && i < 9; i++) {
      const d = new Date(); d.setDate(d.getDate() + i); d.setHours(+a.time.slice(0, 2), +a.time.slice(3), 0, 0);
      if (+d > now && (!a.days.length || a.days.includes((d.getDay() + 6) % 7)) && a.skip !== D(i)) due = +d;
    }
    const first = due && Array.from({ length: a.before + 1 }, (_, i) => due! - (a.before - i) * a.gap * 60_000).find((x) => x > now);
    return { ...a, raw: clockRaw(a), date: a.days.length ? null : D(0), due, next: first ?? null };
  }) };
}
const dumped: A[] = [
  { file: `${D(-1)} 21-40`, at: `${D(-1)} 21:40`, body: "The clock on Overview is late by a minute. I want a bigger font for the timer. Also call the dentist, and the plant in the kitchen needs a new pot.", sorted: { tasks: [{ text: "Call the dentist", done: true }, { text: "Get a new pot for the kitchen plant", done: false }], bugs: [{ text: "The clock on Overview is a minute late", done: false }], ideas: [{ text: "A bigger font for the timer", done: false }] }, mtime: T(1) },
  { file: `${D(-6)} 09-05`, at: `${D(-6)} 09:05`, body: "Ideas for the essay\nStart with the bridge, then the two maps.", sorted: null, mtime: T(6) },
];
/** What Jarvis found to do in a dump, as dump/steps.rs keeps it. */
const dumpSteps: Record<string, A> = {
  "Meet Grandma": { said: "oh and I'm meeting my grandma on Friday", tool: "add_event", args: { title: "Meet Grandma", date: D(4) }, need: ["title", "date"], ask: [{ key: "time", ask: "What time?", choices: ["12:00", "15:00"] }, { key: "place", ask: "Where?", choices: [] }] },
  "Book the dentist": { said: "call the dentist, sometime next week or so", tool: "add_event", args: { title: "Dentist" }, need: ["title", "date"], ask: [{ key: "date", ask: "Which day?", choices: [D(7), D(9)] }] },
  "Buy new running shoes": { said: "I need to buy new running shoes", tool: "add_shopping", args: { name: "Running shoes" }, need: ["name"], ask: [] },
  "Get coffee and oat milk": { said: "add coffee in there, and oat milk", tool: "add_grocery", args: { items: ["Coffee", "Oat milk"] }, need: ["items"], ask: [] },
  "Find out when term 2 starts": { said: "look when term two starts and put it in", tool: "ask_jarvis", args: { question: "Look up when term 2 of my university starts and put it into my calendar." }, need: ["question"], ask: [] },
};
const dumpStep = (text: string): A => ({ text, said: "", card: "", out: false, tool: "add_todo", args: { text }, need: ["text"], ask: [], ...dumpSteps[text] });
let loud: ReturnType<typeof setInterval>; // the made-up microphone of Jarvis
let ln = 100; // every item gets its own line number, so writes find it by `line`
const L = () => ++ln;
const item = (text: string, done = false, date: string | null = null) => ({ line: L(), raw: `- [${done ? "x" : " "}] ${text}`, text, done, date });
const byLine = <T extends A>(list: T[], a: A) => list.find((x) => x.line === a.line);
/** As plan.rs: a line is only changed when it still reads as the page saw it. */
const sameLine = <T extends A>(list: T[], a: A) => { const it = byLine(list, a); if (!it || it.raw !== a.raw) throw "The file changed. Reload and try again."; return it; };
const drop = <T extends A>(list: T[], a: A) => { const i = list.findIndex((x) => x.line === a.line); if (i >= 0) list.splice(i, 1); };

// ---- Learning ----
const study: { read: string[]; answers: string[]; last: Record<string, string>; time: Record<string, number> } = { read: ["client-1-01#0", "client-1-01#1"], answers: [], time: {}, last: { client: "client-1-01#2" } };
/** The words in the texts of a lesson, as learning.rs counts them. */
const studyWords = (v: unknown): number => typeof v === "string" ? v.split(/\s+/).filter(Boolean).length : v && typeof v === "object" ? Object.values(v).reduce((n: number, x) => n + studyWords(x), 0) : 0;
const drivingHead = (l: { id: string; topic: string; title: string; tasks: unknown[]; body?: unknown[] }) => ({ key: `driving#${l.id}`, id: l.topic, title: l.title, en: l.title, video: "", tasks: l.tasks.length, words: studyWords([l.body, l.tasks]), code: 0 });
/** theory.md, as learning/theory.rs keeps it. */
const theory: { tests: A[]; answers: Record<string, string>; again: Record<string, A> } = { tests: [{ at: "2026-12-20 18:05", kind: "mock", points: 38, of: 50, seconds: 2710 }, { at: "2026-12-23 20:40", kind: "mock", points: 44, of: 50, seconds: 2204 }, { at: "2026-12-24 10:12", kind: "hazard", points: 41, of: 65, seconds: null }], answers: { "margins1-01": "+", "margins1-02": "+-", "margins1-03": "-+", "signs1-01": "++", "signs1-02": "-" }, again: { "margins1-02": { due: "2026-12-26", days: 1, ease: 2.5 }, "margins1-03": { due: "2026-12-27", days: 3, ease: 2.3 } } };
const studyLessons: Record<string, A[]> = {
  client: [
    { id: "00.01", title: "Tutorial OBS", en: "OBS recording tutorial", video: "Video 003", body: [{ p: "The teacher records with **Streamlabs Desktop** (window title `Streamlabs Desktop`)." }, { h: "Video resolution" }, { ul: ["Set base and output resolution to `1920x1080`.", "Match the Windows screen resolution while you record."] }, { note: "Test a filter: change a value, close the window, speak." }], tasks: [] },
    { id: "00.02", title: "Primeiros passos", en: "First steps in the engine", video: "Video 004", body: [{ p: "A script runs once per frame." }, { h: "A first loop", src: "Client/Main.cpp, line 12" }, { code: "for (int i = 0; i < 3; ++i) {\n  update(i);\n}" }, { ol: ["Open the file.", "Find `update`."] }], tasks: [{ q: "Why does the loop run **three** times?", code: "i < 3", answer: [{ p: "`i` starts at 0, so it takes the values 0, 1 and 2." }] }, { q: "Name the loop variable.", answer: [{ p: "It is `i`." }] }] },
    { id: "01.01", title: "Janelas", en: "Windows and input", video: "Video 005", body: [{ p: "Input arrives as events." }], tasks: [] },
  ],
  lua: [
    { id: "1.1", title: "Functions and tables", en: "Functions and tables", body: [{ p: "A **function** returns a value." }], tasks: [], problems: [{ id: "lua-1-1-a", lang: "lua", title: "Add two numbers", q: "Write `add(a, b)` that returns the sum.", starter: "function add(a, b)\n  -- your code\nend\n", tests: "test(\"small\", function() eq(add(1, 2), 3) end)\n", hint: "Use `return a + b`.", solution: "function add(a, b)\n  return a + b\nend\n", why: "`+` adds the two numbers, and `return` gives the result back.", steps: "function add(a, b)\n  local sum = a + b  -- keep the result\n  return sum\nend\n" }] },
  ],
  server: [
    { id: "01.01", title: "Servidor", en: "Server start", video: "Video 010", body: [{ p: "The server listens on one port." }], tasks: [{ q: "Which call opens the port?", answer: [{ p: "`listen`." }] }] },
  ],
};
studyLessons.abc107 = ["Big O", "Sorting", "Trees", "Heaps", "Graphs", "Shortest paths", "Greedy choices", "Dynamic programming", "Hashing", "Strings", "Flows", "Randomness", "Hard problems", "Past paper 2024"].map((en, i) => ({ id: `${Math.floor(i / 4) + 1}.${(i % 4) + 1}`, title: en, en, video: "", body: [{ p: `The idea of **${en}** in one page.` }], tasks: [{ q: "Say it in your own words.", answer: [{ p: "Short is good." }] }] }));
/** Your own courses, as learning/own.rs keeps them. localStorage "mock.learning": "none" = nothing at all, "own" = only courses of your own. */
type OwnLesson = { id: string; title: string; video: string; text: string; asks: { q: string; answer: string }[] };
const studyCase = globalThis.localStorage?.getItem("mock.learning");
const own: { id: string; name: string; section: string; at: number; lessons: OwnLesson[] }[] = studyCase === "none" ? [] : [
  { id: "my_guitar", name: "Guitar", section: "Music", at: 1, lessons: [
    { id: "g1", title: "Open chords", video: "https://example.org/open-chords", text: "Start with **E minor** and G.\nPlay each one slowly.\n\n## Four bars\n\n- E minor\n- G\n\n```\ne|---0---|\nB|---0---|\n```\n\nMore on [the chord page](https://example.org/chords).", asks: [{ q: "Which fingers hold **E minor**?", answer: "The middle and the ring finger." }] },
    { id: "g2", title: "Changing without looking", video: "", text: "Count to four, then change.", asks: [] },
    { id: "g3", title: "", video: "", text: "", asks: [] },
  ] },
];
let ownIds = 0;
const tidyText = (s: string) => String(s).replace(/\r\n?/g, "\n").replace(/^(?:[^\S\n]*\n)+/, "").trimEnd(), oneLine = (s: string) => String(s).trim().replace(/\s+/g, " ");
const ownCourse = (id: string) => own.find((c) => c.id === id) ?? (() => { throw "That course is gone. Reload the page."; })();
const ownLesson = (key: string) => { const [c, id] = key.split("#"), course = ownCourse(c), i = course.lessons.findIndex((l) => l.id === id); if (i < 0) throw "That lesson is gone. Reload the page."; return { course, i, l: course.lessons[i] }; };
const ownHead = (c: string, l: OwnLesson, i: number) => ({ key: `${c}#${l.id}`, id: `${i + 1}`, title: l.title, en: l.title, video: l.video, tasks: l.asks.length, words: studyWords([l.text, l.asks]), code: 0 });
const ownSection = (s: string) => (["coding", "work", "uni"].includes(s.toLowerCase()) ? s.toLowerCase() : s);
const codeFiles: Record<string, string> = {}, codeTimes: Record<string, number> = {};
const skippedIds: string[] = [];
const studyHead = (file: string, i: number, l: A) => ({ key: `${file}#${i}`, id: l.id, title: l.title, en: l.en, video: l.video, tasks: (l.tasks ?? []).length, words: studyWords([l.body, l.tasks]), code: (l.problems ?? []).length });

// ---- Plan ----
const todos = [
  item("Book flights", true, D(-2)), item("Send the quarterly report", false, D(0)), item("Pick up dry cleaning", false, D(0)),
  item("Choose paint colours", false, D(2)), item("Pay car tax", false, D(22)), item("Call the plumber", true, D(-4)),
  item("Renew the passport before the Kyoto trip, the form needs a new photo", false, D(-3)), item("Learn sourdough"),
];
const habits = ["Stretch", "Walk 20 minutes", "Read 10 pages", "No phone in bed"];
const ticks: Record<string, string[]> = {};
for (let k = -120; k <= 0; k++) ticks[D(k)] = habits.filter((_, i) => (k * 7 + i * 3) % (i + 3) !== 0 && k !== -5);
const lowDays: Record<string, { on: boolean; list: { text: string; done: boolean }[] }> = { [D(-5)]: { on: true, list: [{ text: "Drink some water", done: true }, { text: "One small thing", done: false }] } };
const songNames: Record<string, string> = {}; // names the user gave songs
const focus = [
  { date: D(0), time: "09:00", minutes: 25, what: "Quarterly report" }, { date: D(-1), time: "10:00", minutes: 45, what: "Reading" },
  { date: D(-3), time: "14:00", minutes: 60, what: "Uni work" }, { date: D(-5), time: "09:00", minutes: 25, what: "" },
];
const years: Record<number, { word: string; note: string }> = { [new Date().getFullYear()]: { word: "Calm", note: "Slow mornings. Strong body." } };
const days: Record<string, A> = { [D(0)]: { top: [{ text: "Send the quarterly report", done: false }, { text: "Long run 8k", done: true }, { text: "Call Mum", done: false }], goals: [{ name: "Water", done: 5, target: 8 }] } };

/** What the day files say was ticked and cooked. A day without `done` is one from before that was written down. */
const dayLog: Record<string, { done?: string[]; cooked: string[] }> = {
  [D(-1)]: { done: ["Post the birthday cards", "Send the last invoice of the year", "Water the plants"], cooked: ["Veggie chilli"] },
  [D(-7)]: { done: ["Buy fresh bread"], cooked: ["Lemon chicken traybake", "Pancakes"] },
};

// ---- Projects and work ----
const entries: Record<string, A[]> = {
  projects: [
    { file: "projects/Leo's 7th birthday.md", title: "Leo's 7th birthday", fields: { area: "Event", status: "Doing", due: D(14), budget: "3350", spent: "618" }, items: [item("Book the hall", true, D(-2)), item("Send invites", false, D(3)), item("Order the cake", false, D(9))] },
    { file: "projects/Paint the hall.md", title: "Paint the hall", fields: { area: "Home", status: "Planning" }, items: [item("Pick colours", false, D(5)), item("Buy paint")] },
    // They were big goals once.
    { file: "projects/Pass algorithms exam.md", title: "Pass algorithms exam", fields: { area: "Uni", due: D(34) }, items: [item("Finish problem sheet 8", false, D(4)), item("Past paper 2024", false, D(26)), item("Revise graphs", true, D(-9))] },
    { file: "projects/Run my first 10k.md", title: "Run my first 10k", fields: { area: "Health", due: D(60) }, items: [item("Buy running shoes", true, D(-18)), item("Sign up for the October 10k", false, D(3)), item("Long run 8k", true, D(0))] },
    { file: "projects/Save an emergency fund.md", title: "Save an emergency fund", fields: { area: "Money", due: D(11) }, items: [item("Set up automatic transfer", false, D(1)), item("Open a savings account")] },
  ],
  work: [
    { file: "work/Marketing team.md", title: "Marketing team", fields: { type: "Work", details: "Mon–Thu, office Tue + Wed" }, items: [item("Due: Q1 plan", false, D(11)), item("Send weekly report", false, D(2))] },
    { file: "work/UX Design Certificate.md", title: "UX Design Certificate", fields: { type: "Course", details: "Online · Module 4 of 8" }, items: [item("Module 4 quiz", false, D(5)), item("Exam: Final", false, D(3)), item("Read chapter 5")] },
    { file: "work/Algorithms.md", title: "Algorithms", fields: { type: "Class" }, items: [item("Exam: Final", false, D(7))] },
  ],
};
const shelved: Record<string, A[]> = { projects: [], work: [] }; // archived entries
/** A project by its file. Pass `change` when it is about to change: an old Work file moves to projects/ then, like the Rust. */
const project = (file: string, change = false) => {
  const i = entries.work.findIndex((e) => e.file === file);
  if (i >= 0 && !change) return entries.work[i];
  const now = file.replace(/^work\//, "projects/");
  if (change) touched.set(now, Date.now());
  if (i >= 0) entries.projects.push({ ...entries.work.splice(i, 1)[0], file: now });
  return entries.projects.find((e) => e.file === now);
};
/** The lines of a list, by its file: the main list or a project. */
const itemsOf = (file: string): A[] | undefined => (file === "todo.md" ? todos : project(file, true)?.items);
const allItems = () => [...todos, ...Object.values(entries).flat().flatMap((e) => e.items)];

// ---- Library: paths start with "/", so the page loads the sample files that Vite serves from tests/sample ----
const SAMPLE = "/tests/sample/";
const libEntry = (rel: string, name: string, sub: string, kind: string, size: number) =>
  ({ name, sub, rel, path: `${SAMPLE}02_Files/Media/${rel}`, size, mtime: Date.now(), kind, bad: "", art: "", key: kind === "mp4" ? `video-${rel}` : "", thumb: "", cloud: false });
const library = {
  root: "C:\\Users\\demo\\OneDrive\\02_Files\\Media",
  movies: [libEntry("Movies/Tiny Film.mp4", "Tiny Film", "", "mp4", 16502), { ...libEntry("Movies/Old Rip.mkv", "Old Rip", "", "mkv", 9e8), bad: "MKV container, HEVC video" },
    ...["Arrival", "Dune Part Two", "Heat", "Past Lives", "The Grand Budapest Hotel", "Whiplash"].map((n, i) => ({ ...libEntry(`Movies/${n}.mp4`, n, "", "mp4", 7e8 + i * 3e8), path: `${SAMPLE}02_Files/Media/Movies/Tiny Film.mp4` }))],
  // one with a saved thumbnail, one older download that shows a frame of the video
  youtube: [{ ...libEntry("YouTube/Lo-fi mix.mp4", "Lo-fi mix", "", "mp4", 16502), path: `${SAMPLE}02_Files/Media/Movies/Tiny Film.mp4`, art: `${SAMPLE}02_Files/Pictures/Photos/2023/2023-12/IMG_0003.jpg` },
    { ...libEntry("YouTube/Speedrun guide.mp4", "Speedrun guide", "", "mp4", 16502), path: `${SAMPLE}02_Files/Media/Movies/Tiny Film.mp4` }],
  series: [{ name: "Tiny Show", items: [libEntry("Series/Tiny Show/Season 1/E1.mp4", "E1", "Season 1", "mp4", 6500), libEntry("Series/Tiny Show/Season 1/E2.mp4", "E2", "Season 1", "mp4", 6500)] },
    // two seasons, one episode online only and one that will not play
    { name: "The Couple", items: ["The invitation", "Two chairs", "What the maid saw", "A letter from Seville", "Black velvet", "The painter comes back"].flatMap((_, i, all) => [1, 2].map((s) => ({ ...libEntry(`Series/The Couple/Season ${s}/${i + 1}.mp4`, s === 1 ? all[i] : `S02E0${i + 1}`, `Season ${s}`, "mp4", 11e8), path: `${SAMPLE}02_Files/Media/Movies/Tiny Film.mp4`, cloud: i === 4, ...(s === 1 && i === 5 ? { kind: "mkv", bad: "MKV container, HEVC video" } : {}) }))).sort((a, b) => (a.sub < b.sub ? -1 : a.sub > b.sub ? 1 : 0)) }],
  anime: ["Cyberpunk Edgerunners", "Psycho-Pass"].map((name, k) => ({ name, items: Array.from({ length: 10 + k * 12 }, (_, i) => ({ ...libEntry(`Anime/${name}/E${i + 1}.mp4`, `Episode ${i + 1}`, "", "mp4", 3e8), path: `${SAMPLE}02_Files/Media/Movies/Tiny Film.mp4` })) })),
  manga: [{ name: "Tiny Manga", items: [
    libEntry("Manga/Tiny Manga/Chapter 1.cbz", "Chapter 1", "", "cbz", 1169),
    libEntry("Manga/Tiny Manga/Chapter 2", "Chapter 2", "", "dir", 0),
    libEntry("Manga/Tiny Manga/Chapter 10.cbz", "Chapter 10", "", "cbz", 680),
    libEntry("Manga/Tiny Manga/Old chapter.cbr", "Old chapter", "", "cbr", 4),
  ] }, { name: "Paper Tower", items: [1, 2].map((n) => libEntry(`Manga/Paper Tower/Floor ${n}`, `Floor ${n}`, "", "dir", 0)) }, // a webtoon: its pages are tall
    { name: "Long Road", items: Array.from({ length: 640 }, (_, i) => libEntry(`Manga/Long Road/Chapter ${i + 1}.cbz`, `Chapter ${i + 1}`, "", "cbz", 1169)) }],
  comics: [{ name: "Tiny Comic", items: [libEntry("Comics/Tiny Comic/Issue 1.cbz", "Issue 1", "", "cbz", 949)] }],
};
// ---- YouTube channels and playlists. localStorage "mock.tubes": "none" for no channels, "pc" for a computer that downloads nothing, "many" for a playlist of 400 ----
const TUBE_TITLES = ["Why the moon looks bigger at night", "I built a telescope from cardboard", "The quietest place on Earth", "What a black hole sounds like", "Ten minutes with Saturn", "A very long title that goes on and on, about stars, planets and everything in between, part two", "Stars you can see from a city", "The night sky in December"];
let tubeSeq = 0;
function tubeSource(id: string, kind: string, name: string, n: number, state = "here") {
  const videos = Array.from({ length: n }, (_, i) => {
    const vid = `v${String(++tubeSeq).padStart(10, "0")}`, at = new Date(Date.now() - (i * 2.4 + tubeSeq % 3) * 864e5).toISOString();
    const v: A = { id: vid, title: kind === "playlist" ? `${name}, lesson ${i + 1}` : TUBE_TITLES[(tubeSeq * 3) % TUBE_TITLES.length], at: kind === "playlist" ? "" : `${at.slice(0, 10)} ${at.slice(11, 16)}`, secs: 240 + ((tubeSeq * 397) % 2400), mark: "", rel: `Channels/${vid}`, art: drawn(tubeSeq * 5, 160, 90, ""), state, why: "", path: "", size: 0, leaves: 0 };
    if (state === "here" && kind === "channel" && i > 4) v.state = "gone";
    if (v.state === "here") Object.assign(v, { path: `${SAMPLE}02_Files/Media/Movies/Tiny Film.mp4`, size: v.secs * 150000 });
    return v;
  });
  return { id, kind, name, first: 3, most: 10, why: "", videos };
}
const tubes = { sources: [] as ReturnType<typeof tubeSource>[], others: [] as A[], here: true, checked: Math.floor(Date.now() / 1000) - 5400, note: "", used: 12.4e9, room: 37.6e9, live: "", stamp: 1 };
const vids = (id: string) => [...tubes.sources.flatMap((s) => s.videos), ...tubes.others].filter((v) => v.id === id);
function fillTubes() {
  const how = localStorage.getItem("mock.tubes");
  if (how === "none") { Object.assign(tubes, { checked: 0, used: 0, stamp: 0 }); return; }
  tubes.sources = [tubeSource("UCnight0000000000000000a", "channel", "Night Sky Lab", 15), tubeSource("UCwood00000000000000000b", "channel", "Slow Wood Workshop", 9), tubeSource("UCcity00000000000000000c", "channel", "Walks Without Words", 12), tubeSource("PLspanish000000000000000d", "playlist", "Spanish in 40 lessons", 40)];
  const [sky, wood, walks, lessons] = tubes.sources, S = Math.floor(Date.now() / 1000);
  sky.videos[0].state = "wait"; sky.videos[0].path = ""; tubes.live = sky.videos[0].id;
  Object.assign(sky.videos[3], { leaves: S + 2 * 86400 });
  Object.assign(sky.videos[6], { mark: "short", secs: 42 }); Object.assign(sky.videos[7], { mark: "live", secs: 0 }); Object.assign(sky.videos[8], { mark: "long", secs: 14210 });
  Object.assign(sky.videos[9], { state: "failed", why: "Only for members of the channel. Life OS uses no account, so this one cannot come." });
  Object.assign(wood.videos[2], { mark: "kept" });
  tubes.others = tubeSource("UCold000000000000000000e", "channel", "Old Channel", 2).videos;
  for (const v of walks.videos) Object.assign(v, { state: "gone", path: "", size: 0 });
  for (const v of lessons.videos.slice(25)) Object.assign(v, { state: v === lessons.videos[25] ? "wait" : "gone", path: "", size: 0 });
  marks.push({ rel: sky.videos[3].rel, pos: 0, done: true }, { rel: sky.videos[1].rel, pos: 190, done: false }, ...lessons.videos.slice(0, 5).map((v) => ({ rel: v.rel, pos: 0, done: true })));
  if (how === "many") tubes.sources.push(tubeSource("PLmany00000000000000000f", "playlist", "Four hundred songs", 400));
  if (how === "pc") { tubes.here = false; tubes.live = ""; tubes.used = 0; for (const v of tubes.sources.flatMap((s) => s.videos)) Object.assign(v, { state: "gone", path: "", size: 0, leaves: 0, why: "" }); }
}
const clip = (game: string, name: string, file: string, dir: string, size: number, k: number) => {
  const path = `${SAMPLE}03_Gaming/${dir}/${file}`;
  return { game, name, path, size, mtime: Date.now() - k * 86400000, key: String(k).padStart(16, "0"), thumb: file.endsWith(".png") ? path : "", cloud: false }; // a png is its own preview here
};
/** One that another program saved: `head` is what its name in an album begins with, as captures.rs gives it. */
const saved = (head: string, dir: string, file: string, ext: string, k: number) => { const c = clip("Desktop", file.split("/").pop()!, "", "", 4389, k); return { ...c, path: `${SAMPLE}02_Files/${dir}${file}${ext}`, named: `${head}${file}${ext}`, thumb: ext === ".png" ? `${SAMPLE}03_Gaming/Screenshots/Tiny Game/shot one.png` : "" }; };
const gaming: Record<string, A[]> = {
  clips: [clip("Tiny Game", "clip one", "Tiny Game/clip one.mp4", "Clips", 4389, 1), clip("Other Game", "clip two", "Other Game/clip two.mp4", "Clips", 4389, 3), clip("Tiny Game", "Tiny Game 2026-11-30 20-00-00", "Tiny Game 2026-11-30 20-00-00.mp4", "Clips", 4389, 9),
    /* the dots make each path its own */ ...[2, 4, 11].map((k) => clip("Valley Farm", `Valley Farm 2026-12-${String(24 - k).padStart(2, "0")} 21-0${k % 10}-00`, `Tiny Game/${"./".repeat(k)}clip one.mp4`, "Clips", 4389, 200 + k)),
    saved("clips/~Screen Recordings/", "Videos/Screen Recordings/", "Screen Recording 2026-11-26 101112", ".mp4", 21), saved("clips/~Clipchamp/", "Videos/Clipchamp/", "Trip/Exports/Trip to the sea", ".mp4", 22)],
  shots: [clip("Other Game", "Other Game 2026-12-01 10-00-00", "Other Game 2026-12-01 10-00-00.png", "Screenshots", 608, 2), clip("Tiny Game", "shot one", "Tiny Game/shot one.png", "Screenshots", 606, 5),
    ...[3, 6, 7, 9].map((k) => clip("Valley Farm", `Valley Farm 2026-12-${String(24 - k).padStart(2, "0")} 20-1${k}-00`, `${"./".repeat(k)}${k % 2 ? "Tiny Game/shot one" : "Other Game 2026-12-01 10-00-00"}.png`, "Screenshots", 606, 200 + k)),
    saved("shots/~Windows/", "Pictures/Screenshots/", "2026-11/Screenshot 2026-11-27 101112", ".png", 20)],
};
let clipPct = 0, clipStop = false;
const posts = { how: localStorage.getItem("mock.post") ?? "", channel: "", leave: false, job: null as A | null };
const captureFolders = {
  shots: [{ path: "OneDrive\\03_Gaming\\Screenshots", own: false }, { path: "OneDrive\\02_Files\\Pictures\\Screenshots", own: false }],
  clips: [{ path: "OneDrive\\03_Gaming\\Clips", own: false }, { path: "OneDrive\\02_Files\\Videos\\Screen Recordings", own: false }, { path: "OneDrive\\02_Files\\Videos\\Clipchamp", own: false }],
};
const PHOTOS = `${SAMPLE}02_Files/Pictures/Photos`;
const photo = (game: string, name: string, k: number, rel = "", target = "") => {
  const path = `${PHOTOS}/${rel ? `_review/${rel}` : `${game.slice(0, 4)}/${game}/${name}.jpg`}`;
  return { ...clip(game, name, "", "", 606, k), key: `f${String(k).padStart(15, "0")}`, path, thumb: path, rel, target };
};
const dayPhoto = (k: number, n: string) => { const d = D(-k); return { ...photo(d.slice(0, 7), `IMG_${d.replace(/-/g, "")}_${n}`, k), key: `f${n.padStart(15, "0")}`, thumb: `${SAMPLE}03_Gaming/Screenshots/${+n % 2 ? "Tiny Game/shot one" : "Other Game 2026-12-01 10-00-00"}.png` }; };
// localStorage "mock.live" = "1": a live photo, which is a picture and a film with one name, and a film of its own.
const edits: Record<string, A> = {}; // the photos before an edit took their place
const liveMock = globalThis.localStorage?.getItem("mock.live") === "1" ? [photo("2023-11", "IMG_0005", 50), ...["IMG_0005", "MVI_0006"].map((n, i) => ({ ...photo("2023-11", n, 51 + i), path: `${PHOTOS}/2023/2023-11/${n}.mp4`, thumb: `${PHOTOS}/2024/2024-03/IMG_000${i + 1}.jpg` }))].map((c, i) => (i ? c : { ...c, thumb: `${PHOTOS}/2024/2024-03/IMG_0001.jpg` })) : [];
// localStorage "mock.years" = "pics": photos of this day a year and two years ago, for the Journal.
const yearMock = globalThis.localStorage?.getItem("mock.years") === "pics" ? [1, 1, 1, 2].map((n, i) => { const d = `${+D(0).slice(0, 4) - n}${D(0).slice(4)}`; return { ...dayPhoto(1, `10150${i}`), ...photo(d.slice(0, 7), `IMG_${d.replace(/-/g, "")}_10150${i}`, 370 * n + i), thumb: `${SAMPLE}03_Gaming/Screenshots/Tiny Game/shot one.png` }; }) : [];
const album = { root: PHOTOS, library: [dayPhoto(1, "101502"), dayPhoto(1, "121503"), dayPhoto(1, "181504"), photo("2024-03", "IMG_0001", 1), photo("2024-03", "IMG_0002", 2), photo("2023-12", "IMG_0003", 40), ...liveMock, ...yearMock], review: [photo("blurry", "IMG_0004", 3, "blurry/IMG_0004.jpg", "x"), photo("screenshots", "Screenshot_1", 4, "screenshots/Screenshot_1.png", "x")] };
/** The list as photos.rs gives it, with the name of just this one. localStorage "mock.photo" = a photo that somebody put in the folder. */
const albumNow = () => {
  const name = globalThis.localStorage?.getItem("mock.photo"), p = name ? { ...album, library: [...album.library, photo("2018-02", name, 2800)] } : { ...album };
  let h = 5381;
  const big = p.library.length > 5000; // word by word took 0.8 s with very many, and that looked like a slow page
  for (const c of JSON.stringify(big ? { ...p, library: 0 } : p)) h = (h * 33 + c.charCodeAt(0)) | 0;
  if (big) for (const c of p.library) h = (h * 33 + c.size + c.mtime + c.path.length + c.path.charCodeAt(c.path.length - 5)) | 0;
  return { ...p, mark: String(h >>> 0) };
};
/** What a page hears of the photos, as photos.rs `news` does it: only what is not as in the list it has. */
let told: { mark: string; library: A[] } | undefined;
const tellAlbum = (p: A, mark?: string) => {
  if (mark === p.mark) return null;
  const was = mark && told?.mark === mark ? told.library : undefined, by = (l: A[]) => new Map(l.map((c) => [c.path, JSON.stringify(c)]));
  told = { mark: p.mark, library: p.library.map((c: A) => ({ ...c })) };
  if (!was) return { ...p, library: told.library };
  const old = by(was), now = by(p.library), same = (c: A) => old.get(c.path) === now.get(c.path);
  if (was.filter(same).map((c) => c.path).join() !== p.library.filter(same).map((c: A) => c.path).join()) return { ...p, library: told.library };
  return { mark: p.mark, gone: was.filter((c) => !same(c)).map((c) => c.path), came: told.library.flatMap((c, i) => (same(c) ? [] : [[i, c]])), review: p.review };
};
// localStorage "mock.photos" = a number: that many made-up photos, to measure the Photos page with a big library.
const many = +(globalThis.localStorage?.getItem("mock.photos") ?? 0);
if (many) {
  const wide = [[4, 3], [3, 4], [16, 9], [9, 16], [1, 1], [3, 2]];
  const art = wide.map(([w, h], i) => `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${w * 80}" height="${h * 80}"><rect width="100%" height="100%" fill="hsl(${i * 57} 35% 62%)"/></svg>`)}`);
  album.library = Array.from({ length: many }, (_, k) => {
    const m = Math.floor(k / 250), month = `${2026 - Math.floor(m / 12)}-${String(12 - (m % 12)).padStart(2, "0")}`;
    return { game: month, name: `IMG_${k}`, path: `${PHOTOS}/${month.slice(0, 4)}/${month}/IMG_${k}.jpg`, size: 1000 + k, mtime: Date.now() - k * 3600000, key: k.toString(16).padStart(16, "0"), thumb: art[(k * 7) % 6], cloud: false, rel: "", target: "" };
  });
}
// New photos on their way in. localStorage "mock.review": "zips" = 20 files of Google lie in Downloads, "roll" = the old Camera Roll was not read
// yet, "room" = the disk is nearly full, "broken" = one zip cannot be read, "came" = 12 came before, a number = that many are unpacked and wait.
const takeout = globalThis.localStorage?.getItem("mock.review") ?? "";
const picture = (n: number, w: number, h: number, soft = 0) => {
  const hue = (n * 67) % 360, x = 0.2 + ((n * 37) % 60) / 100;
  return `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${w / 5}" height="${h / 5}" viewBox="0 0 ${w} ${h}"><defs><linearGradient id="g" x2="0" y2="1"><stop stop-color="hsl(${hue} 46% 72%)"/><stop offset="1" stop-color="hsl(${(hue + 40) % 360} 40% 48%)"/></linearGradient><filter id="b"><feGaussianBlur stdDeviation="${soft * w / 200}"/></filter></defs><rect width="100%" height="100%" fill="url(#g)"/><g filter="url(#b)"><circle cx="${w * x}" cy="${h * 0.32}" r="${w * 0.07}" fill="hsl(${(hue + 180) % 360} 70% 86%)"/><path d="M0 ${h * 0.78}L${w * (x - 0.12)} ${h * 0.46}L${w * (x + 0.16)} ${h * 0.7}L${w * 0.86} ${h * 0.4}L${w} ${h * 0.62}V${h}H0z" fill="hsl(${(hue + 90) % 360} 30% 34%)"/></g></svg>`)}`;
};
const incomer = (k: number): A => ({ ...photo("2019-07", `OLD_${String(k).padStart(4, "0")}`, 2700 + k), key: `d${String(k).padStart(15, "0")}` });
const reviewing = { waiting: /^\d+$/.test(takeout) ? +takeout : 0, zips: ["zips", "room"].includes(takeout) ? 20 : 0, going: false, moving: false, stop: false, step: { zip: 0, of: 0, done: 0, all: 0 }, moved: 0, to_move: 0, why: "", came: [] as string[], n: 0 };
if (takeout === "came") bring(12);
/** So many come into the made-up library. */
function bring(n: number) { const l = Array.from({ length: n }, () => incomer(reviewing.n++) as (typeof album.library)[number]); album.library = [...album.library, ...l].sort((a, b) => (a.game < b.game ? 1 : a.game > b.game ? -1 : 0)); reviewing.came.push(...l.map((c) => c.path)); }
const incoming = { n: 0, stop: false, cut: null as [number, number] | null, jobs: [] as { made: A[]; twice: number; back: () => void }[] }; // what "Add photos" brought
// Double photos. localStorage "mock.doubles": "none" = nothing is here twice, "look" = still looking, "paused", "fail" = it cannot be read, a number = so many groups.
const twins = globalThis.localStorage?.getItem("mock.doubles") ?? "";
const doubles = {
  state: { on: twins !== "paused", step: twins === "look" ? "look" : "done", done: ["look", "paused"].includes(twins) ? 30_000 : 50_000, all: 50_000, left: 38, problem: "" } as A,
  gone: new Set<string>(), no: [] as string[],
  item(n: number, k: number, w: number, h: number, size: number, more: A = {}): A {
    const key = (n * 100 + k).toString(16).padStart(16, "d");
    const p = photo("2024-03", `IMG_${2100 + n}${k ? ` (${k + 1})` : ""}`, 900 + n);
    return { ...p, path: p.path.replace(/jpg$/, "heic"), key, thumb: picture(n, 800, Math.round((800 * h) / w), more.soft ?? 0).replace("%3Csvg%20", `%3Csvg%20${more.tint ? encodeURIComponent(`style="filter:${more.tint}" `) : ""}`), size, w, h, film: "", mtime: Date.now() - n * 7 * 3600_000 - 9e9 + k * 700, ...more };
  },
  same: [] as A[], near: [] as A[][], colour: [] as A[][],
  loose() { return [...this.near, ...this.colour].flat(); },
  there(l: A[]) { return l.filter((i) => !this.gone.has(i.key)); },
  wants(l: A[]) { return this.no.includes(l.map((i) => i.key).sort().join()); },
};
if (twins !== "none") {
  const n = +twins || 9, it = doubles.item.bind(doubles);
  doubles.same = Array.from({ length: n }, (_, i) => ({ loses: "", items: [it(i, 0, i % 4 === 1 ? 3024 : 4032, i % 4 === 1 ? 4032 : 3024, 3_200_000 + i * 90_000), ...Array.from({ length: i % 5 === 2 ? 4 : i % 3 === 1 ? 2 : 1 }, (_, k) => it(i, k + 1, i % 4 === 1 ? 1200 : 1600, i % 4 === 1 ? 1600 : 1200, 240_000 + k * 9_000))] }));
  doubles.same.push(...["film", "part", "edit", "day", "place", "size", "first", "more"].map((loses, i) => ({ loses, items: [it(n + i, 0, 4032, 3024, 2_900_000), it(n + i, 1, loses === "size" ? 0 : 2016, 1512, 700_000, { cloud: loses === "size", film: loses === "film" ? `${PHOTOS}/2024/2024-03/IMG.mov` : "" })] })));
  doubles.near = Array.from({ length: Math.max(4, Math.round(n / 3)) }, (_, i) => Array.from({ length: [3, 7, 2, 4][i % 4] }, (_, k) => it(5000 + i, k, i % 2 ? 3024 : 4032, i % 2 ? 4032 : 3024, 3_000_000 + k * 70_000, { soft: k % 3 })));
  const tints = ["", "grayscale(1)", "sepia(0.8)", "saturate(2) contrast(1.2)", "brightness(1.35) saturate(0.6)"];
  doubles.colour = Array.from({ length: Math.max(4, Math.round(n / 4)) }, (_, i) => Array.from({ length: [2, 3, 2, 5][i % 4] }, (_, k) => it(7000 + i, k, i % 3 === 1 ? 3024 : 4032, i % 3 === 1 ? 4032 : 3024, 3_000_000 - k * 400_000, { tint: tints[k && ((i + k - 1) % 4) + 1] })));
}
const relIn = (path: string) => relOf(path, PHOTOS);
let heads: Record<string, string> = {};
let albums: { name: string; cover: string; items: string[] }[] = [];
const albumBy = (name: string) => albums.find((x) => x.name.toLowerCase() === name.toLowerCase());
/** Deleted things leave their albums, and find their places again with what it gives back. */
function outOfAlbums(paths: string[]) {
  const rels = paths.map(relIn), were = albums.filter((x) => rels.some((r) => x.items.includes(r))).map((x) => ({ x, items: x.items, cover: x.cover }));
  for (const { x } of were) { x.items = x.items.filter((r) => !rels.includes(r)); if (rels.includes(x.cover)) x.cover = ""; }
  return () => { for (const { x, items, cover } of were) { x.items = [...items, ...x.items.filter((r) => !items.includes(r))]; x.cover ||= cover; } };
}
/** Renames a mock file in place, as the app does: the extension stays. */
const renameMock = (kind: string, path: string, name: string) => {
  const all: A[] = kind === "photos" ? [...album.library, ...album.review] : gaming[kind];
  const c = all.find((x) => x.path === path);
  if (!c) throw "That file is not there any more";
  if (/[\\/:*?"<>|]/.test(name)) throw 'A name cannot have \\ / : * ? " < > |';
  const ext = path.slice(path.lastIndexOf("."));
  Object.assign(c, { name, path: path.slice(0, path.lastIndexOf("/") + 1) + name + ext });
  for (const al of albums) { al.items = al.items.map((r) => (r === relIn(path) ? relIn(c.path) : r)); if (al.cover === relIn(path)) al.cover = relIn(c.path); }
  return { path: c.path, name, key: c.key, thumb: c.thumb, rel: c.rel ?? "", target: c.target ?? "" };
};
// For you: a release list and Claude's lists per page, as foryou.rs gives them.
const forYouList = (page: string, title: string, from: string, made: string, kind: string, picks: [string, string, string?][]) => ({ page, title, from, made, picks: picks.map(([title, why, date]) => ({ title, kind, why, date: date ?? null, link: kind === "game" ? "https://store.steampowered.com/app/367520/" : `https://www.youtube.com/results?search_query=${encodeURIComponent(title)}` })) });
const forYou: A[] = [
  forYouList("games", "Coming in January", "new", D(0), "game", [["Lantern Bay", "", D(1)], ["Metro of Ash", "", D(12)], ["Paper Knights", "", D(15)], ["Coldwater Station 2", "", D(18)], ["Little Gods", "", D(20)], ["Rust and Rain", "", D(24)], ["Orbit Diner", "", D(26)], ["A Very Long Name for a Very Small Game", "", D(30)], ["Tidewalkers", "", D(33)]]),
  forYouList("games", "If you liked Celeste", "claude", D(-1), "game", [["Hollow Knight", "Hard, deep, lovely world"], ["Ori and the Blind Forest", "Moving story, sharp jumps"], ["Neon White", "Speedruns with cards"], ["Pizza Tower", "Frantic speed, bold style"], ["Gris", "Calm, moving, beautiful"], ["Tunic", "Secrets and hard fights"], ["Katana ZERO", "Fast, stylish, sad story"], ["Cuphead", "Hard bosses, great art"]]),
  forYouList("watch", "Anime in January", "new", D(0), "anime", [["Shangri-La Frontier Season 3", "", D(19)], ["Sakamoto Days Season 2", "", D(28)], ["Mashle", "", D(19)], ["The One Piece", "", D(24)], ["Akane-banashi", "", D(18)], ["Sekiro: No Defeat", "", D(30)]]),
  forYouList("watch", "If you liked Heat", "claude", D(0), "movie", [["Collateral", "Night LA, cool killer"], ["Thief", "A lone safecracker"], ["Ronin", "Spies, heists, car chases"], ["The Town", "Bank crew, tense bonds"], ["Infernal Affairs", "Cop and mole"], ["Sicario", "Tense, grim, sharp"], ["Drive", "Cool driver, sudden violence"]]),
  forYouList("read", "Strange worlds to get lost in", "claude", D(-1), "manga", [["Vinland Saga", "Vikings, war, hard growth"], ["Vagabond", "Swordsman, grand art"], ["Made in Abyss", "Cute look, brutal depths"], ["Witch Hat Atelier", "Gorgeous art, magic craft"], ["Dandadan", "Wild ghosts and aliens"], ["Frieren", "Quiet, deep fantasy"]]),
];
const notForMe: string[] = [];
// Who has a title (services.rs), all made up. "nothing" in a name is not found, "offline" gives no answer, "nobody" has no service. localStorage "mock.tmdb" = "0": no TMDB key.
let tmdb = globalThis.localStorage?.getItem("mock.tmdb") !== "0";
// The key for Claude. localStorage "mock.claude": "none" has no key, "bad" has a wrong one, "spent" has no credits left.
const claude = globalThis.localStorage?.getItem("mock.claude") ?? "";
let claudeKey = claude !== "none";
const nearSent: A[] = []; // what the pages told beside a question, for the checks
let voiceLine: { left: number }[] = [], voiceRun = 0, voiceDone = 0, voiceTick: ReturnType<typeof setInterval> | undefined;
/** The microphone of a talk: a sentence of 1.5 s and then the room, three times, then nobody. Held: only the room, or with "mock.cuts" somebody after a second. */
let asked = 0;
function talks(held: boolean) {
  let n = 0;
  const mute = !held && localStorage.getItem("mock.mute") !== null, says = held ? localStorage.getItem("mock.cuts") !== null : !mute && asked++ < 3;
  loud = setInterval(() => { n++; getCurrentWindow().emit("jarvis-mic", (held ? says && n > 25 && n < 60 : says && n > 5 && n < 35) ? 0.75 + 0.2 * Math.random() : 0.05 + 0.03 * Math.random()); }, 50);
}
const noClaude = () => (!claudeKey ? "Claude needs a key of your own first." : claude === "bad" ? "Claude does not know this key." : claude === "spent" ? "The Claude credits are used up. Everything else in Life OS goes on." : undefined);
const needKey = () => { const why = noClaude(); if (why) throw why; };
const claudeUsed = [{ name: "Jarvis", asks: 214, tokens: 3_120_000, dollars: 4.37 }, { name: "Updates", asks: 24, tokens: 610_000, dollars: 1.52 }, { name: "For you", asks: 7, tokens: 402_000, dollars: 1.13 }, { name: "Lessons", asks: 9, tokens: 21_000, dollars: 0.08 }, { name: "Your day", asks: 1, tokens: 3_100, dollars: 0.004 }];
const brave = { on: globalThis.localStorage?.getItem("mock.brave") === "1", used: 312, of: 950 };
const places: A[] = [{ title: "Mashle", kind: "anime", season: 0, number: 4, service: "crunchyroll", date: D(-3) }, { title: "Vinland Saga", kind: "manga", season: 0, number: 51, service: "mangaplus", date: D(-6) }];
const service = (title: string, kind: string, more: A = {}): A => {
  const id = [...`${kind}${title}`].reduce((n, c) => (n * 31 + c.charCodeAt(0)) % 90000, 7) + 1000, on = kind === "anime" || kind === "manga", slug = encodeURIComponent(title.toLowerCase().replaceAll(" ", "-"));
  const l = (service: string, url = "", how = "", country = "") => ({ service, url, how, country, lang: "", note: "" }), other = (name: string, how = "", country = "") => ({ name, how, country });
  const none = /nothing/i.test(title), nobody = /nobody/i.test(title), key = !on && !tmdb;
  return {
    id: on ? `anilist:${id}` : `${kind === "movie" ? "movie" : "tv"}:${id}`, title, kind, name: title, state: key ? "key" : none ? "none" : "", year: 2010 + (id % 16), count: kind === "anime" ? 24 : 0, ended: kind !== "manga",
    seasons: kind === "series" ? [{ n: 1, episodes: 8 }, { n: 2, episodes: 10 }] : [],
    links: key || none || nobody ? [] : kind === "anime" ? [l("crunchyroll", `https://www.crunchyroll.com/${slug}`), l("netflix")] : kind === "manga" ? [l("mangaplus", `https://mangaplus.shueisha.co.jp/titles/${id}`), l("viz", `https://www.viz.com/${slug}`)]
      : kind === "movie" ? [l("prime", "", "sub", "gb"), l("mubi", "", "sub", "gb"), l("apple", "", "rent", "gb"), l("netflix", "", "sub", "br")] : [l("disney", "", "sub", "gb"), l("iplayer", "", "free", "gb"), l("globoplay", "", "sub", "br")],
    others: key || none || nobody ? [] : on ? [other("Bilibili TV")] : [other("Sky Go", "sub", "gb")],
    episodes: kind === "anime" ? [5, 6].map((n) => ({ n, service: "crunchyroll", url: `https://www.crunchyroll.com/${slug}/episode-${n}` })) : [],
    page: on ? `https://anilist.co/${kind}/${id}` : `https://www.themoviedb.org/${kind === "movie" ? "movie" : "tv"}/${id}/watch`, art: "", at: Math.floor(Date.now() / 1000), ...more,
  };
};
let picking = 0, picked: number[] | null = null;
// Title pictures: search answers with drawn pictures of mixed shapes, so the sorting by shape can be seen.
const covers: Record<string, { poster: string; wide: string; v: number; off?: boolean }> = {};
const drawn = (i: number, w: number, h: number, q: string) => {
  const hue = (i * 47) % 360, t = q.replace(/[<&"]/g, "").slice(0, 18);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="hsl(${hue} 55% 42%)"/><stop offset="1" stop-color="hsl(${(hue + 60) % 360} 50% 18%)"/></linearGradient></defs><rect width="100%" height="100%" fill="url(#g)"/><circle cx="${w * 0.72}" cy="${h * 0.3}" r="${Math.min(w, h) * 0.18}" fill="hsl(${(hue + 30) % 360} 70% 70% / .55)"/><text x="${w * 0.08}" y="${h * 0.88}" font-family="Georgia" font-style="italic" font-size="${Math.min(w, h) * 0.11}" fill="#fff">${t}</text></svg>`;
  return "data:image/svg+xml;base64," + btoa(unescape(encodeURIComponent(svg)));
};
const ENDLESS_WATCH = ["Films people love now", "Series in January", "Anime everyone finished", "Short ones for one evening", "Because you liked Deep Field", "Films about space", "Quiet series", "Anime with great fights", "Dark films", "Comedies", "Mysteries", "Slow and warm"];
const ENDLESS_READ = ["Manga people love now", "Because you liked Low Tide", "Finished manga", "Manhwa", "Dark manga", "Sports manga", "One volume only", "New this year"];
const ENDLESS_TITLES = ["The Glass Orchard", "Salt and Iron", "Nine Lanterns", "A House by the Sea", "Winter Line", "Paper Moon Radio", "Red Harbour", "The Long Way Down to the River", "Echo Park", "Moth", "Black Pines", "The Clockmaker's Daughter", "Low Orbit"];
const ENDLESS_PICS = "burning count couple deep dress far floors jungle keep king low moon mount north oath parade reed rings smoke snow stone tide tiger vero whirl".split(" ");
/** The picture of a made-up title: one of the folder "mock.media" when there is one, every ninth has none. */
const madeArt = (i: number) => { const base = localStorage.getItem("mock.media"); return i % 9 === 8 ? null : base?.startsWith("http") ? `${base}/c-${ENDLESS_PICS[i * 7 % ENDLESS_PICS.length]}.webp` : drawn(i, 342, 513, ENDLESS_TITLES[i % ENDLESS_TITLES.length]); };
const madeCard = (i: number, kind: string) => ({ id: `made:${i}`, title: ENDLESS_TITLES[i % ENDLESS_TITLES.length] + (i < 13 ? "" : ` ${Math.floor(i / 13) + 1}`), kind, year: 2026 - (i * 5) % 30, why: i % 3 ? "Drama" : "", link: "https://anilist.co/", art: "" });
const SHAPES: [number, number][] = [[1920, 1080], [1000, 1500], [800, 800], [1280, 720], [680, 1000], [1500, 1000], [2560, 1440], [600, 900], [1200, 1600], [1920, 800], [700, 1050], [1366, 768]];
// The PIN-locked folder; the mock keeps the PIN as plain text. A hidden file keeps its sample path and is known by the list it is in.
const vault = { pin: "", open: false, lock: "off", left: 0, wrong: 0, until: 0, items: [] as A[], albums: [] as typeof albums, undo: [] as (() => void)[] };
const HELD = /held/i; // a file with this word in its name is open in another program
// Documents: made-up papers, drawn here. localStorage "mock.documents": "none" for the first visit, "far" for locked ones of an older
// Life OS, a second copy, a missing piece and deleted ones.
const secretPapers = { list: [] as A[], gone: [] as A[] };
const madePaper = (name: string, kind: string, ends: string, what = "jpg") => ({ id: Math.random().toString(16).slice(2).padEnd(16, "0").slice(0, 16), name, kind, ends, what, size: 240_000, added: D(0), small: "", copy: false });
const paperFrom = (d: A) => { if (!d.ends) return ""; const t = new Date(`${d.ends}T12:00`), day = t.getDate(); t.setDate(1); t.setMonth(t.getMonth() - (d.kind === "Passport or ID" ? 9 : 2)); t.setDate(Math.min(day, new Date(t.getFullYear(), t.getMonth() + 1, 0).getDate())); return ymd(t); };
const madePaperOf = (id: string) => { openFirst(); const d = secretPapers.list.find((d) => d.id === id); if (!d) throw "That one is not there any more."; return d; };
/** A picture of a made-up paper: blocks and lines, and the word of its kind. */
async function paperPic(d: A, page: number, w: number) {
  const wide = /ID|card/i.test(d.kind), h = Math.round(w * (wide ? 0.66 : 1.41)), c = new OffscreenCanvas(w, h), g = c.getContext("2d")!, hue = (d.name.length * 47) % 360, u = w / 40;
  g.fillStyle = `hsl(${hue} 34% 93%)`; g.fillRect(0, 0, w, h);
  g.fillStyle = `hsl(${hue} 45% 34%)`; g.fillRect(0, 0, w, u * 5);
  g.fillStyle = "#fff"; g.font = `600 ${u * 2.2}px sans-serif`; g.fillText(`${d.kind || "Paper"}${page ? `, page ${page + 1}` : ""}`.toUpperCase(), u * 2, u * 3.3);
  g.fillStyle = `hsl(${hue} 22% 74%)`; if (wide) g.fillRect(u * 2, u * 8, u * 10, u * 13);
  for (let i = 0; i < (wide ? 6 : 17); i++) g.fillRect(wide ? u * 15 : u * 3, u * (8.5 + i * 2.6), u * ((i * 7) % 11 + (wide ? 10 : 20)), u * 0.8);
  return (await c.convertToBlob({ type: "image/jpeg", quality: 0.9 })).arrayBuffer();
}
const pinFirst = () => { if (!vault.pin) throw "Set a PIN first."; }, openFirst = () => { if (!vault.open) throw "Locked. Enter the PIN."; };
/** Moves files behind the PIN or back, as hide.rs does. What is held stays, with its place in the albums. */
function shiftMock(rels: string[], hide: boolean) {
  const walls = [() => album.library, () => gaming.clips, () => gaming.shots] as (() => A[])[], old = JSON.stringify([album.library, gaming.clips, gaming.shots, vault.items, albums, vault.albums]);
  const all: A[] = hide ? walls.flatMap((w) => w()) : vault.items, go = all.filter((c) => rels.includes(relIn(c.path))), gone = go.filter((c) => !HELD.test(c.name)), out = new Set(gone.map((c) => relIn(c.path)));
  if (hide) { for (const w of walls) { const l = w(); l.splice(0, l.length, ...l.filter((c) => !gone.includes(c))); } vault.items.push(...gone); }
  else { vault.items = vault.items.filter((c) => !gone.includes(c)); for (const c of gone) walls[["photos", "clips", "shots"].indexOf(kindOfFile(c.path))]().push(c); album.library.sort((x, y) => y.game.localeCompare(x.game)); }
  for (const al of hide ? albums : vault.albums) { al.items = al.items.filter((r) => !out.has(r)); if (out.has(al.cover)) al.cover = ""; }
  const undo = vault.undo.push(() => { const [l, c, s, v, a, p] = JSON.parse(old); album.library.splice(0, Infinity, ...l); gaming.clips.splice(0, Infinity, ...c); gaming.shots.splice(0, Infinity, ...s); vault.items = v; albums = a; vault.albums = p; });
  const n = go.length - gone.length, left = !n ? "" : `${go.length === 1 ? "It" : `${n} of ${go.length}`} ${hide ? (n === 1 ? "stayed where it was and is not hidden" : "stayed where they were and are not hidden") : n === 1 ? "is still hidden" : "are still hidden"}. Another program has ${n === 1 ? "it" : "them"} open.`;
  if (go.length && !gone.length) throw left;
  return { n: gone.length, left, undo };
}
const secretBy = (name: string) => vault.albums.find((x) => x.name.toLowerCase() === name.toLowerCase());
const marks: A[] = [ // where he stopped, in the order he opened them
  ...Array.from({ length: 51 }, (_, i) => ({ rel: `Manga/Long Road/Chapter ${i + 1}.cbz`, pos: 1, done: true })), { rel: "Manga/Long Road/Chapter 52.cbz", pos: 9, done: false },
  ...[1, 2, 3].map((n) => ({ rel: `Series/The Couple/Season 1/${n}.mp4`, pos: 0, done: true })), { rel: "Series/The Couple/Season 1/4.mp4", pos: 1740, done: false },
];
const dailyGoals = [{ name: "Water", target: 8 }, { name: "Read", target: 1 }];
const backups: A[] = [];
const adminTask = { set: false, current: false };
const pet = { on: true, who: "coal", size: 132, collar: "own", pace: "normal", ball: true, off: [] as string[], sizes: [55, 132, 168, 330], all: [["coal", "Coal"], ["ginger", "Ginger"], ["tuxedo", "Tuxedo"], ["calico", "Calico"], ["siamese", "Siamese"], ["storm", "Storm"], ["snow", "Snow"], ["fox", "Fox"], ["bunny", "Bunny"], ["bear", "Bear"], ["puppy", "Puppy"], ["panda", "Red panda"], ["own", "My own"]].map(([value, label]) => ({ value, label })) };
Object.assign(pet, {
  paces: [["calm", "Calm"], ["normal", "Normal"], ["lively", "Lively"]].map(([value, label]) => ({ value, label })),
  toys: [["yarn", "Ball of yarn"], ["mouse", "Toy mouse"], ["fish", "Fish"], ["feather", "Feathers"], ["butterfly", "Butterfly"]].map(([value, label]) => ({ value, label })),
  collars: [["own", "Its own"], ["none", "None"], ["red", "Red", "#d9485a"], ["orange", "Orange", "#f08a3c"], ["yellow", "Yellow", "#f0c043"], ["green", "Green", "#52a86c"], ["blue", "Blue", "#3f8fd6"], ["purple", "Purple", "#8e68cc"], ["pink", "Pink", "#e88aa2"], ["white", "White", "#f7f2ea"]].map(([value, label, colour]) => ({ value, label, colour: colour ?? null })),
  moves: [["talk", "On the pill", "You dictate"], ["volume", "Pull a string", "The volume changes"], ["sun", "Raise the sun", "Brightness changes"], ["letter", "Carry post", "A message comes"], ["timer", "Timer nap", "A focus session runs"], ["study", "Walk below", "A focus session runs"], ["knead", "Knead", "You type"], ["dance", "Dance", "Music plays"], ["tired", "Get tired", "Battery under 20%"], ["joy", "Jump for joy", "You plug it in"], ["hour", "Big stretch", "Each hour you sit"], ["sit", "Sit", "The mouse rests"], ["play", "Play", "A little later"], ["stretch", "Stretch", "Between two games"], ["sleep", "Sleep", "You stay away"], ["tap", "Tap", "You click"], ["print", "Paw print", "You click"], ["clap", "Both paws", "You double-click"], ["hang", "Pull", "You hold and drag"], ["roll", "Roll", "You scroll"], ["purr", "Purr", "You wiggle it"], ["dizzy", "Get dizzy", "You shake it hard"], ["think", "Wait", "Windows is busy"]].map(([value, label, when], i) => ({ value, label, when, part: i < 5 ? "pill" : i < 11 ? "day" : "mouse" })),
  daily: false, today: "fox", solid: 100, solids: [100, 90, 78, 40], wear: "none", dye: "own", games: true, own: { build: "cat", pattern: "socks", main: "lilac", more: "white", eye: "violet" },
  wears: [["none", "None"], ["bow", "Bow", "+"], ["santa", "Santa hat"], ["cape", "Cape", "+"], ["scarf", "Scarf", "+"], ["jumper", "Jumper", "+"], ["beanie", "Beanie", "+"], ["flowers", "Flowers"], ["frog", "Frog hat"], ["berry", "Strawberry"], ["party", "Party hat", "+"], ["wizard", "Wizard hat", "+"], ["crown", "Crown"], ["phones", "Headphones", "+"], ["wings", "Wings"], ["bag", "Backpack", "+"], ["daily", "One a day"]].map(([value, label, dyes]) => ({ value, label, dyes: !!dyes })),
  dyes: [["own", "Its own"], ["red", "Red", "#d63a48"], ["orange", "Orange", "#f08a3c"], ["yellow", "Yellow", "#f2c64c"], ["green", "Green", "#5baf74"], ["blue", "Blue", "#4c8fdb"], ["purple", "Purple", "#8e68cc"], ["pink", "Pink", "#f0587c"], ["white", "White", "#f7f2ea"], ["black", "Black", "#33323c"]].map(([value, label, colour]) => ({ value, label, colour: colour ?? null })),
  builds: [["cat", "Cat"], ["fox", "Fox"], ["bunny", "Bunny"], ["bear", "Bear"], ["puppy", "Puppy"], ["panda", "Red panda"]].map(([value, label]) => ({ value, label })), patterns: [["plain", "Plain"], ["stripes", "Stripes"], ["socks", "Socks"], ["patches", "Patches"], ["mask", "Mask"]].map(([value, label]) => ({ value, label })),
  furs: [["coal", "Black", "#17161b"], ["grey", "Grey", "#929ba9"], ["silver", "Silver", "#d5dae2"], ["white", "White", "#fffdf9"], ["cream", "Cream", "#f1e4cf"], ["yellow", "Yellow", "#f5ce62"], ["ginger", "Ginger", "#f6963c"], ["rust", "Rust", "#c9572e"], ["brown", "Brown", "#9a6844"], ["cocoa", "Cocoa", "#5a4438"], ["pink", "Pink", "#f4a6bc"], ["lilac", "Lilac", "#b79ce0"], ["blue", "Blue", "#7fa8e8"], ["mint", "Mint", "#8fd0b5"]].map(([value, label, colour]) => ({ value, label, colour })),
  eyes: [["amber", "Amber", "#f2c14b"], ["green", "Green", "#8ccb6e"], ["jade", "Jade", "#3fa583"], ["sky", "Sky", "#6cb8ea"], ["blue", "Blue", "#3f7fe0"], ["violet", "Violet", "#9a72e0"], ["pink", "Pink", "#ee7fa8"], ["copper", "Copper", "#c9743a"], ["silver", "Silver", "#c8d2dc"]].map(([value, label, colour]) => ({ value, label, colour })),
});
/** A coloured disc: the cat is drawn by Rust. */
const petStill = (look: A) => "data:image/svg+xml," + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"><circle cx=".5" cy=".5" r=".34" fill="hsl(${pet.all.findIndex((a) => a.value === look.who) * 30} 60% 55%)"/>${look.wear === "none" ? "" : '<circle cx=".5" cy=".25" r=".08" fill="#d9485a"/>'}</svg>`);
const petFaces = "data:image/svg+xml," + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 4 3">${pet.all.slice(0, 12).map((_, n) => `<circle cx="${(n % 4) + 0.5}" cy="${Math.floor(n / 4) + 0.5}" r=".34" fill="hsl(${n * 30} 60% 55%)"/>`).join("")}</svg>`);
const pillOver = { set: false, runs: false };
let closings = 0;
const phoneLink = { on: false, port: 47615, host: "", listening: false, error: "", phones: [{ id: "0123456789abcdef", name: "Phone", added: Date.now() / 1000 - 90000, seen: Date.now() / 1000 - 60 }], left: 0 };
const phoneInbox = { made: false };
const shelf = [
  { file: "goals/archive/Learn to juggle.md", kind: "Goal", title: "Learn to juggle", at: Date.now() - 864e5 * 3 },
  { file: "trips/archive/Paris 2026.md", kind: "Trip", title: "Paris long weekend", at: Date.now() - 864e5 * 40 },
  { file: "notes/archive/Old wifi.md", kind: "Note", title: "Old wifi", at: Date.now() - 864e5 * 90 },
];
const health = [
  { kind: "conflict", path: "todo-LAPTOP-7Q2.md", main: "todo.md", why: "OneDrive made this copy when two PCs changed the file at once.", size: 900, at: Date.now() - 864e5, text: "# To-do\n\n- [ ] Milk\n- [ ] Call Sam\n", main_text: "# To-do\n\n- [ ] Milk\n" },
  { kind: "temp", path: "money/2026-12.md.4120.3.tmp", main: "", why: "Left over from a save that did not finish. The real file is next to it.", size: 300, at: Date.now() - 2 * 864e5, text: "", main_text: "" },
];
/** An answer of a question for the web (online.rs) comes after a moment, unless it was stopped. `localStorage.online` can say "none", "broken" or "slow". */
let onlineRun = 0;
let onlineSoFar: () => A[] = () => [];
const online = async (items: A[], note = "") => {
  const run = ++onlineRun, how = localStorage.getItem("online"), from = Date.now();
  onlineSoFar = () => (how === "slow" ? items.slice(0, Math.floor((Date.now() - from) / 2000)) : []);
  await new Promise((r) => setTimeout(r, how === "slow" ? 60_000 : 1500));
  if (run !== onlineRun) throw "Stopped.";
  if (how === "broken") throw "Claude cannot be reached. Look at your internet.";
  return how === "none" ? { items: [], note: "Nothing fits." } : { items, note };
};
const waiting = [{ space: "onedrive", name: "2026-12-20-clean-temp.ps1", hash: "a".repeat(64), what: "Empties the old folder of temporary files.", admin: true, kind: "once", text: "# machines: all\n# admin: yes\nRemove-Item $env:TEMP\\old -Recurse", cut: false },
  { space: "dropbox", name: "every-tidy.py", hash: "b".repeat(64), what: "Puts old downloads in a folder of their own.", admin: false, kind: "every", text: "# machines: all\n# kind: every\nprint(1)", cut: false }]; // of every hour: only PC > Settings lists it
const refused: typeof waiting = [];

// ---- Wellbeing ----
const selfcare = {
  routines: [
    { name: "Morning glow", steps: ["Glass of water", "Cleanser", "Vitamin C serum", "SPF", "5 minutes of stretching"] },
    { name: "Evening wind-down", steps: ["Phone on charge outside the bedroom", "Double cleanse", "Retinol", "Read 10 pages"] },
  ],
  ideas: ["Bath with a book", "Walk without my phone", "Call a friend", "Fresh sheets"],
  away: [] as string[],
};
const scTicks: Record<string, string[]> = { [D(0)]: ["Morning glow: Glass of water", "Morning glow: SPF"] };
const food = ([["Breakfast", "Oats"], ["Breakfast", "Berries"], ["Lunch", "Tomato soup"], ["Dinner", "Pasta"], ["Dinner", "Veggie chilli"], ["Snacks", "Popcorn"]] as const).map(([aisle, text]) => ({ aisle: aisle as string, text: text as string, done: false }));
food.push(...["Olive oil", "Rice", "Flour", "Eggs"].map((text) => ({ aisle: "Cupboard", text, done: false })));
const usual = ([["Dairy + eggs", "Milk"], ["Dairy + eggs", "Eggs"], ["Produce", "Spinach"], ["Produce", "Apples"], ["Pantry", "Olive oil"], ["Bakery", "Bread"], ["Household", "Toilet paper"]] as const).map(([aisle, text]) => ({ aisle: aisle as string, text: text as string, done: false }));
const recipes = [
  { file: "Lemon chicken traybake.md", name: "Lemon chicken traybake", tags: ["quick", "family"], star: true, time: 35, ingredients: [["Lemons", "Produce"], ["Baby potatoes", "Produce"], ["Chicken thighs", "Meat + fish"], ["Olive oil", "Pantry"]].map(([text, aisle]) => ({ text, aisle })), method: ["Heat the oven to 200C.", "Toss everything in a tray.", "Roast for 30 minutes."] },
  { file: "Pancakes.md", name: "Pancakes", tags: ["weekend"], time: 20, ingredients: [["Flour", "Pantry"], ["Eggs", "Dairy + eggs"], ["Milk", "Dairy + eggs"]].map(([text, aisle]) => ({ text, aisle })), serves: 2, method: ["Whisk the batter for 1 minute.", "Rest it for 10 minutes.", "Fry in a hot pan, 90 seconds on each side."] },
  { file: "Veggie chilli.md", name: "Veggie chilli", tags: ["batch", "freezer"], time: 45, ingredients: [["Kidney beans", "Pantry"], ["Tinned tomatoes", "Pantry"], ["Peppers", "Produce"], ["Rice", "Pantry"]].map(([text, aisle]) => ({ text, aisle })), method: ["Fry the peppers.", "Add beans and tomatoes.", "Simmer for 30 minutes."] },
];
const aisles: A[] = [{ aisle: "Dairy + eggs", text: "Oat milk", done: false }]; // what the list knows by itself
let groceries = [
  ["Produce", "Lemons", false], ["Produce", "Apples", true], ["Produce", "Spinach", false], ["Dairy + eggs", "Milk", false], ["Dairy + eggs", "Eggs", false],
  ["Meat + fish", "Chicken thighs", false], ["Pantry", "Rice", false], ["Pantry", "Olive oil", true], ["Household", "Bin bags", false],
].map(([aisle, text, done]) => ({ aisle, text, done })) as { aisle: string; text: string; done: boolean }[];

// ---- Gym ----
const routines = [
  { name: "Push", when: "Tue, Thu 19:00", exercises: [{ name: "Bench press", target: "3 x 8" }, { name: "Overhead press", target: "3 x 10" }, { name: "Dips", target: "3 x 12, superset" }, { name: "Triceps pushdown", target: "3 x 12, rest 1:00" }] },
  { name: "Pull", when: null, exercises: [{ name: "Deadlift", target: "3 x 5" }, { name: "Pull-ups", target: "3 x 8" }, { name: "Rows", target: "3 x 10" }, { name: "Plank", target: "3 x 45s" }] },
  { name: "Legs", when: "Sun", exercises: [{ name: "Squat", target: "4 x 6" }, { name: "Lunges", target: "3 x 12" }] },
];
const gymNames: A[][] = [];
const sessions = [21, 16, 14, 11, 9, 7, 4, 2, 0].map((k, i) => { // oldest first, like the Rust list
  const r = routines[i % 3];
  return { date: D(-k), n: 0, routine: r.name, exercises: r.exercises.map((e, j) => ({ name: e.name, sets: [0, 1, 2].map((s) => ({ ...(e.name === "Plank" ? { kg: 0, reps: 0, secs: 45 + i * 5 } : { kg: 40 + j * 10 + i * 2.5, reps: 8 - s }), ...(j === 0 && s === 0 && i < 8 ? { kind: "warm", kg: 20 } : {}), ...(i === 8 && j === 0 && s === 0 ? { pr: true } : {}) })) })) };
});

// ---- Money ---- all made up, sums and names. localStorage "mock.money" shows the other cases: "none" (no lines), "many" (400 a month), "off"
// (a balance that does not fit), "twice" (two statements that overlap), "nosheet", "old" (the newest line is of three months ago) or "nobalance".
const bankLooks: A = {};
const moneyCase = () => globalThis.localStorage?.getItem("mock.money") ?? "";
const pl = <T extends A>(x: T) => ({ line: L(), raw: "", ...x });
const moneyPlan = {
  income: [pl({ name: "My pay", amount: 2850, every: "every 2 weeks", next: D(4) })],
  bills: [pl({ name: "Rent", amount: 1650, day: 1, group: "Home" }), pl({ name: "Phone", amount: 22, day: 5, group: "Home" }), pl({ name: "Streaming", amount: 11.99, day: 12, group: "Subscriptions" }), pl({ name: "Cloud space", amount: 7.99, day: 29, group: "Subscriptions" }), pl({ name: "Sports club", amount: 200, day: 14, group: "Health", every: "every year", next: D(270), words: "CLUB EXAMPLE" })],
  plan: [pl({ name: "Groceries", amount: 300 }), pl({ name: "Eating out", amount: 120 }), pl({ name: "Transport", amount: 90 }), pl({ name: "Fun + gifts", amount: 150 })],
  savings: 600,
  back: [],
} as Record<string, any>;
const planFields = (section: string, line: string) => {
  const [name, amt, c = "", d = ""] = line.split(" · ");
  const amount = Number(amt.replace("£", ""));
  if (section === "income") return { name, amount, every: c, next: d.replace("next ", "") };
  if (section === "bills") { // "every month" by its day, any other by the day it comes next
    const rest = line.split(" · ").slice(2), words = rest.find((x) => x.startsWith("as "))?.slice(3) ?? "", group = rest.find((x) => !/^(day |every |as )/.test(x)) ?? "";
    const m = /^(every .+), next (\S+)$/.exec(c);
    return { name, amount, day: m ? Number(m[2].slice(8)) : Number(c.replace("day ", "")), group, every: m?.[1] ?? "", next: m?.[2] ?? "", words };
  }
  return { name, amount };
};
const planRow = (a: A) => { for (const k of ["income", "bills", "plan"]) { const r = byLine(moneyPlan[k], a); if (r) return [k, r] as const; } return null; };
const mm = (k: number) => { const d = new Date(); d.setDate(1); d.setMonth(d.getMonth() - k); return ymd(d).slice(0, 7); };
const txs: Record<string, A[]> = {};
const tx = (date: string, amount: number, desc: string, cat: string, more: A = {}) => ({ line: L(), raw: `- ${date} · ${amount} · ${desc} · ${cat}`, date, amount, desc, cat, ...more });
const month = (m: string) => (txs[m] ??= (() => {
  const k = [3, 2, 1, 0].find((n) => mm(n) === m) ?? 0, d = (n: number) => `${m}-${String(n).padStart(2, "0")}`;
  const all = [
    tx(d(1), -1650, "HOME LET LTD", "Rent"), tx(d(2), -38.2 - k * 9, "VIS BASKETTO STORES 0001", "Groceries"), tx(d(3), 1000, "LOAN COMPANY", "Loan"), tx(d(4), -22, "DD PHONE CO", "Phone"),
    tx(d(5), -9.99 - (k < 2 ? 2 : 0), "DD MUSIC APP", "Fun + gifts"), tx(d(6), -24.1 + k * 7, "COFFEE CORNER", "Eating out"), tx(d(7), 250, "POT INVESTMENTS", "Savings", { guess: true }), tx(d(8), -300, "TFR …000 …678 OWN ACCOUNT", "Transfers"),
    tx(d(9), 1450, "ACME LTD PAYROLL", "Job"), tx(d(10), -400, "SAVER POT", "Savings"), tx(d(10), 300, "CR EXAMPLE LTD SALARY PAID", "Passed on", { guess: true }), tx(d(11), -300, "DD SJF NORTH FUND", "Passed on"), tx(d(11), 3.21 + k, "INTEREST REGULAR SAVER", "Savings interest", { guess: true }), tx(d(11), -12.6, "TRAMLINE TRAVEL CHARGE", "Transport"), tx(d(12), -11.99, "DD STREAMING", "Fun + gifts"), ...(k > 0 ? [tx(d(3), -8.99, "VIEWTUBE EXTRA", "Subscriptions")] : []), tx(d(2), -4.99, "RIDE ONE MEMBERSHIP", "Subscriptions"), tx(d(12), 18.5, "VIS LAMP SHOP", "Refund: Fun + gifts", { guess: true }),
    tx(d(14), -64.99 + k * 30, "MARKETPLACE GIFT ORDER", ""), tx(d(16), -29, "DD GYM CLUB", "Health"), tx(d(18), -71.4 - k * 20, "VIS BASKETTO STORES 0001", "Groceries"), tx(d(20 - k * 4), -46, "BISTRO", "Eating out", { guess: true }), tx(d(23), 35, "MARKET SALE", "Selling things"), tx(d(27), -18.3, "TRAMLINE TRAVEL CHARGE", "Transport"),
  ].filter((t) => t.date <= D(0));
  if (moneyCase() === "many") for (let i = 0; i < 400; i++) all.push(tx(d((i % 28) + 1), -(i % 37) - 0.5, `SHOP NUMBER ${i} WITH A LONG NAME IN THE BANK LINE`, `Kind ${i % 30}`));
  if (moneyCase() === "twice" && k === 1) all.push(...all.slice(5, 11).map((t) => ({ ...t, line: L(), ...(twiceSaid === null ? { maybe: `${all[5].date} to ${all[10].date}` } : twiceSaid ? { twice: true } : {}) })));
  return all.filter((t) => t.date <= D(0));
})());
let twiceSaid: boolean | null = null; // the answer to "stand twice"
const moneyRead = new Set<string>(); // the months that a statement brought
const moneyMonths = () => [...new Set([...(moneyCase() === "none" ? [] : moneyCase() === "old" ? [3] : [3, 2, 1, 0]).map(mm), ...moneyRead])].sort();
// The balances follow from the lines, so the page adds up.
const net = (m: string) => Math.round(month(m).reduce((a, t) => a + (t.cat === "Savings interest" ? 0 : t.amount), 0) * 100) / 100;
let accounts: { name: string; words: string[]; saver?: boolean; months: { month: string; day?: string; amount: number }[] }[] | null = null;
const balances = () => (accounts ??= (() => {
  const c = moneyCase(), saver = { name: "Savings", words: [], months: [{ month: mm(2), amount: 4200 }, { month: mm(1), amount: 4800 }, { month: mm(0), day: `${mm(0)}-01`, amount: 5400 }] };
  if (c === "none" || c === "nobalance") return [{ name: "Bank", words: [], months: [] }, { name: "Savings", words: [], months: [] }];
  const a = 2140.5, b = a + net(mm(2)), e = b + net(mm(1)) , r = (n: number) => Math.round(n * 100) / 100;
  return [{ name: "Bank", words: [], months: [{ month: mm(3), amount: r(a) }, { month: mm(2), amount: r(b) }, ...(c === "off" ? [{ month: mm(1), amount: r(e - 42) }] : c === "old" || c === "twice" ? [] : [{ month: mm(1), amount: r(e) }])] }, saver];
})());
const sheet = { kinds: [["Groceries", 300], ["Eating out", 60], ["Transport", 90], ["Fun + gifts", 120], ["Rent", 1650], ["Phone", 22], ["Clothes", 40], ["Health", null]].map(([name, target]) => ({ name, target, months: Array(12).fill(null) })), sources: ["Loan", "Investments", "Selling things", "Job"], months: Array(12).fill("") };
// What a year brings in: the plan, and what the lines show. As year.rs.
const moneyYear = () => {
  const per = (e: string) => (e === "every 2 weeks" ? 26 : e === "every week" ? 52 : e === "every 4 weeks" ? 13 : e === "every month" ? 12 : e === "3 times a year" ? 3 : 1);
  const off = (n: string) => moneyPlan.back.some((b: A) => b.name === n && b.what === "stop");
  const list = [...moneyPlan.income.map((i: A) => ({ ...i, found: false, last: "" })), ...[{ name: "Student finance", amount: 1100, every: "3 times a year", next: D(16), found: true, last: D(-90) }, { name: "Evening job", amount: 250, every: "every month", next: D(9), found: true, last: D(-21) }].filter((x) => moneyCase() !== "none" && !off(x.name))]
    .map((i: A) => ({ name: i.name, amount: i.amount, every: i.every, next: i.next, found: i.found, last: i.last, year: i.amount * per(i.every) }));
  const total = list.reduce((a: number, i: A) => a + i.year, 0);
  return { list, total, month: Math.round((total / 12) * 100) / 100 };
};
// The statements: two accounts, one kept file and one that nobody read yet.
const bankCsv = () => btoa([`${mm(1)}-04`, `${mm(1)}-19`].map((d, i) => `${d.split("-").reverse().join("/")},${["TRAMLINE TRAVEL", "BASKETTO STORES"][i]},-${i + 3}.75`).join("\r\n"));
const bankPapers: A[] = [2, 1].flatMap((k) => [
  { id: `day${k}`, name: `${mm(k)} statement.pdf`, kept: k === 1, fact: { account: "Bank Account …678", from: `${mm(k)}-02`, to: `${mm(k - 1)}-01`, end: null, lines: 21, saver: false, mine: true, bad: false } },
  { id: `other${k}`, name: `${mm(k)} other.pdf`, kept: false, fact: { account: "Second Account …321", from: `${mm(k)}-02`, to: `${mm(k - 1)}-01`, end: 310 + k * 40, lines: 3, saver: false, mine: false, bad: false } },
]).concat([{ id: "list", name: "TransHist.csv", kept: true }] as any);
/** A made-up page of a statement. */
async function bankPage(page: number, width: number): Promise<ArrayBuffer> {
  const c = new OffscreenCanvas(width, Math.round(width * 1.414)), g = c.getContext("2d")!;
  g.fillStyle = "#fff"; g.fillRect(0, 0, c.width, c.height); g.fillStyle = "#222"; g.font = `${width / 28}px sans-serif`; g.fillText(`Made-up statement, page ${page + 1}`, width / 14, width / 9);
  for (let i = 0; i < 24; i++) g.fillRect(width / 14, width / 5 + i * width / 22, width * (0.5 + ((i * 7) % 5) / 14), 5);
  return (await c.convertToBlob({ type: "image/png" })).arrayBuffer();
}

// ---- Media ----
const media = (section: string, title: string, tag: string, more: A = {}) => ({ section, line: L(), raw: `- ${title} · ${tag}`, title, tag, progress: null, hours: null, rating: 0, date: null, extra: [], ...more });
const shelves: Record<string, A[]> = {
  watch: [
    media("Watching", "Severance", "show", { progress: "S2E4" }), media("Watching", "Andor", "show", { progress: "S1E9" }), media("Watching", "Slow Horses", "show", { progress: "S3E2" }),
    media("To watch", "Dune: Part Two", "movie"), media("To watch", "The Bear", "show"), media("To watch", "Past Lives", "movie"), media("To watch", "Shogun", "show"),
    media("Watched", "Heat", "movie", { rating: 5, date: D(-19) }), media("Watched", "Arrival", "movie", { rating: 4, date: D(-68) }),
    media("Watched", "Fleabag", "show", { progress: "S2E6", rating: 5, date: D(-138) }), media("Watched", "Poor Things", "movie", { rating: 3, date: D(-273) }),
  ],
  games: [
    media("Playing", "Hades II", "PC", { hours: 12 }), media("Playing", "Elden Ring", "PC", { hours: 64.5 }),
    media("Backlog", "Hollow Knight: Silksong", "PC"), media("Backlog", "Balatro", "PC"), media("Backlog", "Outer Wilds", "PC"),
    media("Finished", "Valheim", "PC", { hours: 40, rating: 4, date: D(-47) }), media("Finished", "Celeste", "PC", { hours: 9, rating: 5, date: D(-157) }),
  ],
  reading: [media("To read", "Vagabond", "manga"), media("To read", "Dune", "book")],
};
const PLAN: Record<string, string> = { watch: "To watch", games: "Backlog", reading: "To read" };
const KIND: Record<string, string> = { watch: "watched", games: "played", reading: "read" };
const hist = (title: string, tag: string, rating: number, date: string | null, note = "") => ({ line: L(), raw: `- ${title} · ${tag}`, title, tag, rating, date, note });
const history: Record<string, A[]> = {
  watched: [hist("Heat", "movie", 5, D(-19), "rewatch soon"), hist("Paddington", "series", 4, D(-40)), hist("Spirited Away", "anime", 5, D(-90)), hist("Cats", "movie", 0, null)],
  read: [hist("Berserk", "manga", 5, D(-30)), hist("Saga", "comic", 4, D(-80), "vol 1 to 3")],
  played: [hist("Celeste", "", 5, D(-50)), hist("Valheim", "", 4, D(-120), "co-op")],
};

// ---- Journal and Notes ----
const written: Record<string, number> = {}; // when a day of the journal was saved
/** Today, `n` years ago. */
const Y = (n: number) => `${+D(0).slice(0, 4) - n}${D(0).slice(4)}`;
const journal: Record<string, { text: string; grateful: string[] }> = {
  [D(0)]: { text: "A slow Saturday. Tea, a walk by the river and a long call with Mum.", grateful: ["Warm socks", "The walk", "Mum's call"] },
  [D(-1)]: { text: "Finished the last work day before the break. Tired but light.", grateful: ["A finished week", "Soup", "Early night"] },
  [D(-2)]: { text: "Wrote cards for the family and wrapped two presents.", grateful: ["Quiet evening", "Good music", "Clean desk"] },
  [D(-7)]: { text: "Market in the morning, cooked for friends at night.", grateful: ["Friends", "Fresh bread", ""] },
  // This day in other years, for the Journal. localStorage "mock.years" = "none": nothing from before, "pics": with photos.
  ...(globalThis.localStorage?.getItem("mock.years") === "none" ? {} : {
    [Y(1)]: { text: "Everyone came for the leftovers. We walked to the lake before it got dark, and Leo fell asleep on the way back.\n\nMum told the story of the lost suitcase again. I laughed as if I had never heard it.", grateful: ["The lake", "Leo", ""] },
    [Y(4)]: { text: "First winter in the new flat. The heating works.", grateful: ["", "", ""] },
  }),
};
const notes = [
  { file: "Gift ideas", title: "Gift ideas", pinned: true, body: "Mum: scarf, tea sampler\nDad: book on sailing\nLeo: lego set", modified: D(-1), mtime: T(1) },
  { file: "Side business ideas", title: "Side business ideas", pinned: true, body: "Small run of printed planners. Etsy shop. Ask Sam about packaging.", modified: D(-3), mtime: T(3) },
  { file: "Books to read", title: "Books to read", pinned: false, body: "- The Overstory\n- Piranesi\n- Braiding Sweetgrass", modified: D(-6), mtime: T(6) },
  { file: "Questions for the flat", title: "Questions for the flat", pinned: false, body: "Which way does the bedroom face?\nHow old is the boiler?\nWho lives upstairs, and do they play the drums?\nIs the bike shed locked?\nWhat does the council tax come to?\n\nAsk for the last three energy bills. Look at the windows from inside, and open the tap in the kitchen and the shower at the same time.\n\nBring: the tape measure, the list of the furniture, a torch.", modified: D(-9), mtime: T(9) },
  { file: "Wi-Fi and house info", title: "Wi-Fi and house info", pinned: false, body: "Network: Home-5G\nBins: Tuesday green, Thursday grey\nBoiler service: March", modified: D(-30), mtime: T(30) },
];
const resetList = ["Look at next week in the calendar", "Check next week's appointments", "Check the food and write the grocery list", "Look at money: bills and spending", "Set the big three for next week", "Tidy for 15 minutes"];
const resets: Record<string, A> = {};
const reset = (date: string) => {
  const r = (resets[date] ??= { checklist: resetList.map((text, i) => ({ text, done: i < 2 })), wins: "Ran three times. Finished the wrapping early.", hard: "Late nights on the project.", next: "Rest, see friends, no screens after 9.", mtime: 1, steps: [] });
  // As merge_checklist does: the list's steps, plus ticked ones the list no longer has.
  r.checklist = [...resetList.map((text) => ({ text, done: !!r.checklist.find((t: A) => t.text === text)?.done })), ...r.checklist.filter((t: A) => t.done && !resetList.includes(t.text))];
  r.steps = [...resetList];
  return r;
};

// ---- Home ----
const job = (room: string, name: string, every: number, unit: string, ago: number | null) => ({ line: L(), raw: `- ${name}`, room, name, every, unit, days: Math.floor(every * ({ weeks: 7, months: 30.4375 }[unit] ?? 1)), last: ago === null ? null : D(-ago) });
const jobs = [
  job("Kitchen", "Wipe benches + stovetop", 2, "days", 1), job("Kitchen", "Mop floor", 1, "weeks", 9), job("Kitchen", "Clean oven", 4, "weeks", 18),
  job("Bathroom", "Scrub shower", 2, "weeks", 15), job("Bathroom", "Wash towels", 5, "days", 3), job("Bedroom", "Change sheets", 1, "weeks", 7),
  job("Bedroom", "Dust surfaces", 2, "weeks", 0), job("Bedroom", "Make the bed", 1, "days", 1), job("My partner", "Plan a date", 2, "weeks", 16), job("Me", "Dentist check-up", 6, "months", 171), job("Me", "Haircut", 6, "weeks", 20), job("Me", "Face mask", 1, "weeks", 12), job("Car", "Wash car", 2, "weeks", null),
];

// ---- Life ----
// The lines of people.md. localStorage "mock.people" = "none": nobody yet.
const personLine = (p: A) => `- ${[p.name, p.relation, p.born && `born ${p.born}`, p.seen && `seen ${p.seen}`, p.gift && `gift: ${p.gift}`].filter(Boolean).join(" · ")}`;
const person = (name: string, relation: string, born: string, seen = 0, gift = "") => { const p = { line: L(), raw: "", name, relation, born, seen: seen ? D(-seen) : "", gift, note: "", gifts: gift ? [{ text: gift, done: false }] : [] as A[], at: 1 }; return { ...p, raw: personLine(p) }; };
const oldPeople: Record<string, A> = {};
const people = globalThis.localStorage?.getItem("mock.people") === "none" ? [] : [person("Mum", "Family", "1965-12-28", 3, "cashmere scarf"), person("Sam", "Friend", "1992-01-08", 60, "pottery class"), person("Leo", "Kids", "2019-01-03", 7, "lego set"), person("Alex", "Partner", "1990-02-14", 1, "concert tickets"), person("Nina", "Friend", "03-02")];
const personBy = (name: string) => people.find((p) => p.name.toLowerCase() === String(name).trim().toLowerCase());
const giftsOf = (a: A, f: (l: A[]) => void) => { const p = personBy(a.name); if (!p) throw "That person is not in the list any more"; const l = p.gifts.map((g: A) => ({ ...g })); f(l); p.gifts = l; p.gift = ""; p.raw = personLine(p); };

// ---- Faces ----
// Drawn faces, nobody's photo. localStorage "mock.faces" = "none": not looked for yet, "all": every photo was looked at.
const faceCase = globalThis.localStorage?.getItem("mock.faces") ?? "";
const noFaces = () => ({ on: false, step: "", done: 0, all: 0, left: 0, problem: "" });
const faces = {
  state: faceCase === "none" ? noFaces() : { on: true, step: faceCase === "all" ? "done" : "look", done: faceCase === "all" ? 50_000 : 30_000, all: 50_000, left: faceCase === "all" ? 0 : 34, problem: "" } as A,
  found: faceCase !== "none", asked: false, rev: 1, was: undefined as unknown as { all: A[]; asked: boolean } | undefined,
  all: ([["Mum", 412], ["Alex", 1289], ["Sam", 96], ["", 64], ["", 41], ["", 12], ["", 5], ["", 3]] as const).map(([name, photos], i) => ({ id: i + 1, name: name as string, own: name as string, photos: photos as number, hidden: false }) as A),
  keep() { this.was = { all: this.all.map((w) => ({ ...w })), asked: this.asked }; this.rev++; },
};
const facesNow = () => {
  const show = (w: A) => ({ id: w.id, name: w.name, photos: w.photos, face: `${String(w.id).padStart(16, "0")}:0` });
  const all = faces.found ? faces.all.filter((w) => w.photos > 0).sort((a, b) => b.photos - a.photos) : [], seen = all.filter((w) => !w.hidden), mum = seen.find((w) => w.id === 1 && w.name), like = seen.find((w) => w.id === 6 && !w.name);
  return { people: seen.filter((w) => w.name).map(show), strangers: seen.filter((w) => !w.name).map(show), ask: mum && like && !faces.asked ? [[show(mum), show(like)]] : [], hidden: all.filter((w) => w.hidden).map(show) };
};
const photosOf = (id: number): A[] => { const w = faces.all.find((x) => x.id === id); return w ? album.library.filter((_, i) => (i + w.id) % 3 !== 0).slice(0, w.photos).filter((c) => !w.not?.includes(c.key)) : []; };
// ---- Things in photos ----
// localStorage "mock.things" = "none": not looked for yet, "look": still looking.
const thingCase = globalThis.localStorage?.getItem("mock.things") ?? "";
const things = { state: thingCase === "none" ? noFaces() : { on: true, step: thingCase === "look" ? "look" : "done", done: thingCase === "look" ? 15_000 : 50_000, all: 50_000, left: thingCase === "look" ? 75 : 0, problem: "" } as A, names: ["Snow", "Sea", "Dog", "Flowers", "Pizza", "Sunset", "Car", "Mountains"] };
/** Photo `i` of the wall shows things `i % 8` and `i % 3`. */
const thingsIn = (i: number) => [...new Set([things.names[i % 8], things.names[i % 3]])];
const withThing = (name: string) => { const n = things.names.findIndex((t) => t.toLowerCase() === name.trim().toLowerCase()); return n < 0 || !things.state.done ? [] : album.library.filter((_, i) => i % 8 === n || i % 3 === n).map((c) => c.key); };
// localStorage "mock.scan" = "5": so many new photos wait for their scan.
const scanCase = globalThis.localStorage?.getItem("mock.scan") ?? "", scanning = { on: false, done: false, speed: "away", auto: true };
const faceArt = (face: string) => {
  const n = +face.split(":")[0], skin = ["#e9bd9a", "#c98f66", "#8d5a3c", "#f0cdb0", "#a9714b"][n % 5], hair = ["#2d211c", "#6b4226", "#c79a4b", "#15161a", "#8a8480"][(n * 3) % 5], back = ["#7d8f78", "#b98a72", "#76869c", "#a78598", "#c2a45f"][(n * 2) % 5];
  return `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect width="100" height="100" fill="${back}"/><path d="M12 104C14 82 30 76 50 76S86 82 88 104z" fill="${hair}"/><ellipse cx="50" cy="${n % 2 ? 46 : 50}" rx="29" ry="${n % 2 ? 33 : 38}" fill="${hair}"/><rect x="42" y="66" width="16" height="16" fill="${skin}"/><ellipse cx="50" cy="52" rx="21" ry="26" fill="${skin}"/><circle cx="42" cy="51" r="2.4" fill="#241a18"/><circle cx="58" cy="51" r="2.4" fill="#241a18"/><path d="M42 63q8 6 16 0" fill="none" stroke="#7a3b34" stroke-width="2" stroke-linecap="round"/></svg>`)}`;
};
// Papers, with the day Rust works out: the reminder's first day.
const monthsBack = (date: string, n: number) => { const [y, m, d] = date.split("-").map(Number); return ymd(new Date(y, m - 1 - n, Math.min(d, new Date(y, m - n, 0).getDate()))); };
const paperOf = (kind: string, country: string, until: string, remind: number, link = "") => ({ line: L(), raw: `- ${kind}`, kind, country, until, remind, from: until && monthsBack(until, remind), link });
const papers = [
  paperOf("Passport", "Canada", D(158), 9, "https://www.canada.ca/passport"), paperOf("Travel insurance", "", D(21), 1), paperOf("Driving licence", "UK", D(1460), 3, "https://www.gov.uk/renew-driving-licence"),
  paperOf("Passport", "UK", D(2900), 9, "https://www.gov.uk/renew-adult-passport"), paperOf("Railcard", "UK", D(-19), 1, "https://www.railcard.co.uk"),
];
const nearAll = () => [
  ...papers.filter((p) => p.until).map((p) => ({ kind: "paper", name: [p.kind, p.country].filter(Boolean).join(", "), date: p.until, from: p.from })),
].sort((a, b) => a.date.localeCompare(b.date));
const trips = [
  { file: "trips/Lisbon long weekend.md", name: "Lisbon long weekend", from: D(18), to: D(21), packing: [item("Passport", true), item("Charger", true), item("Walking shoes"), item("Sunglasses"), item("Rain jacket"), item("Camera")], back: [] as ReturnType<typeof item>[], plan: "Fri: tram 28 and Alfama\nSat: Belem and pasteis de nata", mtime: 1 },
  { file: "trips/Kyoto in spring.md", name: "Kyoto in spring", from: D(99), to: D(108), packing: [item("Passport"), item("Rail pass")], back: [] as ReturnType<typeof item>[], plan: "Book the ryokan before February.", mtime: 1 },
  { file: "trips/Cornwall weekend.md", name: "Cornwall weekend", from: D(-99), to: D(-96), packing: [item("Swimming costume", true)], back: [] as ReturnType<typeof item>[], plan: "Done, lovely.", mtime: 1 },
];
const lists = [
  { file: "lists/Films to see.md", name: "Films to see", pinned: true, items: [item("Perfect Days"), item("The Red Turtle", true), item("Columbus"), item("Paterson"), item("Totoro", true), item("Past Lives"), item("Aftersun"), item("Ikiru")] },
  { file: "lists/For the new flat.md", name: "For the new flat", pinned: false, items: [item("Curtains for the bedroom"), item("A lamp for the desk"), item("Door mat", true)] },
  { file: "lists/Restaurants to try.md", name: "Restaurants to try", pinned: false, items: [item("Padella"), item("Brat"), item("Dishoom", true)] },
];
/** Things to do, as life.rs reads them from `## Days`. */
let stepLine = 500;
const stepOf = (a: A) => { const s = { done: false, day: "", start: "", end: "", title: "", place: "", why: "", tip: "", link: "", ...a, line: stepLine++ }; return { ...s, text: s.title as string, raw: `- [${s.done ? "x" : " "}] ${s.day} ${s.start} · ${s.title} · ${s.line}` }; };
const steps: Record<string, ReturnType<typeof stepOf>[]> = { "trips/Lisbon long weekend.md": [
  stepOf({ day: D(18), start: "17:00", end: "18:15", title: "Miradouro da Graça at sunset", place: "Miradouro da Graça", why: "The sun sets at 17:31 behind the castle, and on a Wednesday there is room on the wall.", tip: "Bring a jacket, it gets windy." }),
  stepOf({ day: D(19), start: "09:30", end: "11:00", title: "Tram 28 before the queues", place: "Martim Moniz", why: "Empty until about ten.", link: "https://example.com/tram-28" }),
  stepOf({ title: "Pasteis de nata in Belém" }),
] };
const inOrder = (s: ReturnType<typeof stepOf>[]) => [...s].sort((a, b) => (a.day ? 0 : 1) - (b.day ? 0 : 1) || a.day.localeCompare(b.day) || a.start.localeCompare(b.start));
const checks = (file: string, line?: number) => {
  const t = trips.find((t) => t.file === file);
  touched.set(file, Date.now());
  const own = steps[file]?.some((i) => i.line === line) && steps[file];
  if (own) return own as unknown as typeof trips[0]["packing"];
  return t ? (t.back.some((i) => i.line === line) ? t.back : t.packing) : lists.find((l) => l.file === file)!.items;
};

// ---- Calendar: like calendar/own.rs. localStorage "mock.calendar" shows the time before the copy: "google", "not signed in", "not set up" or
// "empty" (never used), "google off" and "google files" for a press that finds a fault, "done" for the counts after it, "twice" for two versions of OneDrive. ----
const at = (k: number, h: number, m: number) => { const d = day(k + Math.floor(h / 24)); d.setHours(h % 24, m, 0, 0); return d.toISOString(); };
const myZone = Intl.DateTimeFormat().resolvedOptions().timeZone;
const ev = (n: number, cal: string, title: string, k: number, [h1, m1]: number[], [h2, m2]: number[], recurring_id = "") =>
  ({ id: `mock-${n}`, calendar_id: cal, title, start: at(k, h1, m1), end: at(k, h2, m2), all_day: false, location: "", recurring_id, note: "", zone: myZone });
const allDay = (n: number, title: string, from: number, to: number) => ({ id: `mock-${n}`, calendar_id: "demo", title, start: D(from), end: D(to), all_day: true, location: "", recurring_id: "", note: "", zone: "" });
let events = [
  ev(1, "demo", "Deep work: Life OS", 0, [9, 0], [10, 30]), ev(2, "uni", "Algorithms lecture", 0, [11, 0], [12, 0]), ev(3, "demo", "Coffee with Sam", 0, [11, 30], [12, 15]),
  ev(4, "demo", "Lunch", 0, [13, 0], [13, 45]), ev(5, "uni", "Problem sheet 7", 0, [15, 0], [16, 30]), ev(6, "gym", "Push day", 0, [18, 0], [19, 15]),
  ev(7, "demo", "Call Mum", 0, [20, 30], [20, 45]), ev(8, "uni", "Seminar", 1, [10, 0], [11, 0]), ev(9, "gym", "Legs", 1, [17, 30], [18, 30]),
  ev(11, "uni", "Lab report due", -2, [9, 0], [10, 0]), ev(12, "demo", "Dentist", 3, [8, 30], [9, 15]), ev(13, "gym", "Pull day", 3, [18, 0], [19, 0]),
  ev(14, "demo", "Film night", 5, [20, 0], [23, 0]), ev(15, "uni", "Exam prep", 8, [10, 0], [12, 30]), ev(16, "demo", "Late call", 9, [23, 0], [24, 30]),
  ev(17, "gym", "Legs", 15, [17, 30], [18, 30]),
  allDay(10, "Bin day", 0, 1), allDay(18, "Trip to Porto", 2, 5), allDay(19, "Christmas holiday", 2, 16), allDay(20, "-Exam season", 24, 34), allDay(21, "*Mum", 20, 21),
  ...[0, 1, 2, 3, 4].map((k) => ev(30 + k, "gym", "Morning run", k + 1, [7, 0], [7, 45], "mock-run")),
  ...Array.from({ length: 12 }, (_, k) => ev(40 + k, "demo", "Shift", 1 + (k - 3) * 7, [16, 0], [20, 0], "mock-shift")),
];
events.find((e) => e.id === "mock-12")!.zone = "America/Sao_Paulo"; // made in Brazil
events.find((e) => e.id === "mock-4")!.note = "Bring the blue folder";
events.find((e) => e.id === "mock-8")!.note = 'Room 4<br>Read <a href="https://example.com">the paper</a> first';
const secs = (t: string) => new Date(t.length === 10 ? t + "T00:00" : t).getTime();
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
let evId = 100;
let tilesAt: Promise<string> | undefined;
let myPlaces: { name: string; lat: number; lon: number; home: boolean; events: string[]; ways: Record<string, number> }[] = localStorage.getItem("mock.map") === "none" ? [] : [
  { name: "Home", lat: 51.5308, lon: -0.1238, home: true, events: ["Problem sheet 7"], ways: { "Main campus": 25 } },
  { name: "Main campus", lat: 51.51, lon: -0.1, home: false, events: ["Algorithms lecture", "Seminar"], ways: {} },
  { name: "Gym", lat: 51.5353, lon: -0.1534, home: false, events: ["Push day", "Legs", "Pull day"], ways: {} },
  { name: "South campus", lat: 51.49, lon: -0.16, home: false, events: ["Exam prep", "Dentist"], ways: {} },
];
function putEvent(e: A, a: A) {
  if (a.calendarId) e.calendar_id = a.moveTo ?? (a.calendarId === "primary" ? mockCals[0].id : a.calendarId);
  if (a.title != null) e.title = a.title;
  if (a.location != null) e.location = a.location;
  if (a.start != null) { e.start = a.start; e.end = a.end; e.all_day = !!a.allDay; e.zone = a.allDay ? "" : e.zone || a.more?.zone || myZone; }
  if (a.more?.note != null) e.note = a.more.note;
  if (a.more?.repeat) startRepeat(e, a.more);
  return e;
}
const repeats: Record<string, string> = { "mock-run": "FREQ=DAILY;COUNT=5", "mock-shift": "FREQ=WEEKLY" };
const pauses: Record<string, [string, string][]> = {}; // first and last day
const skipped = new Map<string, A>(); // single days of a repeat that were taken out
const dayOf = (e: A) => e.zone ? new Intl.DateTimeFormat("en-CA", { timeZone: e.zone }).format(new Date(e.start)) : ymd(new Date(secs(e.start))); // by its own clock, as the file has it
const resting = (e: A) => !!pauses[e.recurring_id]?.some(([a, b]) => dayOf(e) >= a && dayOf(e) <= b);
const calState = () => globalThis.localStorage?.getItem("mock.calendar") ?? "";
const beforeCopy = () => /^(google|not |empty)/.test(calState());
// Two that another person owns: one to read, one to change.
const others = () => (beforeCopy() || calState() === "done" ? [{ id: "club", name: "Football club", color: "#616161", primary: false, writable: false, shared: beforeCopy() }, { id: "family", name: "Family", color: "#e67c73", primary: false, writable: true, shared: beforeCopy() }] : []);
let copied: A = { at: 0, done: false, say: "", rows: [], notes: [] };
const copyOf = (off: boolean): A => ({
  at: Math.floor(Date.now() / 1000), done: !off, say: off ? "Not everything would be the same here." : "",
  rows: [["Demo", 217, 733, off ? ["“Dentist” on 3 March 2027 is not the same here: the end, the note.", "“Rent” on 31 January 2027 is at Google, but not here."] : []], ["Uni", 58, 115, []], ["Gym", 9, 743, []], ["Family", 25, 145, []], ["Football club", 30, 27, off ? ["Google does not give this calendar any more. Take it out of your list in Google Calendar, then press again."] : []]].map(([name, n, days, bad]: any) => ({ name, google: n, here: n - bad.length, days_google: days, days_here: days - bad.length, off: bad })),
  notes: off ? [] : ["“Summer party” on 5 June 2024 in Family: Life OS does not know the rule BYWEEKNO=23. So it does not repeat here. Its 6 days from 24 December 2023 to 23 December 2029 are single events. Other days of it are only in Google."],
});
let mockCals = [{ id: "demo", name: "Demo", color: "#7986cb", primary: true, writable: true }, { id: "uni", name: "Uni", color: "#33b679", primary: false, writable: true }, { id: "gym", name: "Gym", color: "#f6bf26", primary: false, writable: true }];
const ruleEnd = (until: string) => (until ? `;UNTIL=${until.replaceAll("-", "")}` : "");
/** Each day of a repeat is an event of its own: the next 30 here, or up to its last day. */
function startRepeat(e: A, { repeat, until }: A) {
  const by: Record<string, number[]> = { day: [0, 1], week: [0, 7], month: [1, 0], year: [12, 0] }, [m, d] = by[repeat];
  const on = (t: string, n: number) => { const x = new Date(secs(t)); x.setMonth(x.getMonth() + m * n, x.getDate() + d * n); return t.length === 10 ? ymd(x) : x.toISOString(); };
  e.recurring_id = `${e.id}-r`;
  repeats[e.recurring_id] = `FREQ=${({ day: "DAILY", week: "WEEKLY", month: "MONTHLY", year: "YEARLY" } as A)[repeat]}${ruleEnd(until ?? "")}`;
  for (let n = 1; n < 30; n++) {
    const start = on(e.start, n);
    if (until && dayOf({ ...e, start }) > until) break;
    events.push({ ...e, id: `${e.recurring_id}-${n}`, start, end: on(e.end, n) } as any);
  }
}

// PC > Apps and App updates, and Media > Games > Playtime. localStorage "mock.apps" shows the other cases: "none", "many", "missing" (no winget), "copy" (a private registry) or "keep" (Windows keeps its Store apps).
const freePic = (hue: number) => `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="365" height="206"><rect width="365" height="206" fill="hsl(${hue} 40% 42%)"/><circle cx="260" cy="70" r="46" fill="hsl(${hue + 40} 60% 66%)"/><path d="M0 206 120 90l90 80 60-50 95 86z" fill="hsl(${hue} 45% 26%)"/></svg>`)}`;
const appCase = () => globalThis.localStorage?.getItem("mock.apps") ?? "";
const mockApp = (name: string, publisher: string, version: string, mb: number | null, more: A = {}) => ({ id: `m64:${name}`, name, publisher, version, size: mb && mb * 1e6, game: false, kind: "app", open: true, uninstall: true, from: "", tool: false, gone: false, hidden: false, icon: null as string | null, ...more });
let mockApps = [
  mockApp("Everything 1.4.1.1032 (x64)", "voidtools", "1.4.1.1032", 3), mockApp("Kart Night", "", "1.9", 24100, { game: true, kind: "epic", id: "e:Kart", from: "epic" }), mockApp("Notes for Trips", "Example Ltd", "2.10.0", null),
  mockApp("Paint", "Microsoft Corporation", "11.2610.40.0", 92, { kind: "store", id: "s:Paint" }), mockApp("Studio One of the very long names, Community Edition 2026 with extras", "A Company with a Long Name GmbH & Co. KG", "17.14.36717.8+canary", 9120, { open: false }), mockApp("Valley Farm", "Example Games", "1.6.15", 1840, { game: true, from: "steam" }),
  ...["Meadowfall", "River Town"].map((n) => mockApp(n, "", "", 3100, { game: true, from: "folder", uninstall: n === "Meadowfall" })), mockApp("Sky Boat", "Riot Games", "", 41000, { game: true, from: "riot" }), mockApp("Hub", "", "0.4.1", null, { gone: true, open: false, uninstall: false }),
  ...["Rustup: the Rust toolchain installer", "Python 3.13.2 (64-bit)", "yt-dlp"].map((n) => mockApp(n, n[0] === "P" ? "Python Software Foundation" : "", n[0] === "y" ? "2026.12.08" : "", 90, { tool: true })), mockApp("Old Printer Desk", "Example Ltd", "3.2", 18, { hidden: true }),
  mockApp("Discord", "Discord Inc.", "1.0.9180", 412), mockApp("Dropbox", "Dropbox, Inc.", "214.4.5031", 640), mockApp("Steam", "Valve Corporation", "2.10.91.91", 1210), mockApp("Microsoft OneDrive", "Microsoft Corporation", "26.205.1020.3", 388), mockApp("Life OS", "", "", null, { id: "l:Life OS", uninstall: false }), mockApp("Mouse Helper", "Example Ltd", "4.1", 61, { open: false }),
];
let gameFolders = [{ path: "C:\\Games", mine: false }, { path: "D:\\Old Games", mine: true }];
/** Made-up icons, drawn from the name. A few have none. */
const mockIcon = (name: string) => {
  if (/^(Rustup|yt-dlp|Studio|SecurityHealth|Old$|Music)/.test(name)) return null;
  const n = [...name].reduce((a, c) => (a * 33 + c.charCodeAt(0)) >>> 0, 5), hue = n % 360, shape = ['<circle cx="32" cy="32" r="15"/>', '<path d="M32 14l18 34H14z"/>', '<rect x="18" y="18" width="28" height="28" rx="6"/>', '<path d="M20 14l28 18-28 18z"/>'][n % 4];
  if (n % 3) return `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="14 14 36 36"><g fill="hsl(${hue} 62% 50%)">${shape}</g></svg>`)}`; // most have no square of their own
  return `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" rx="14" fill="hsl(${hue} 62% 46%)"/><g fill="hsl(${(hue + 40) % 360} 90% 90%)">${shape}</g></svg>`)}`;
};
const mockUpdate = (name: string, id: string, version: string, available: string, more: A = {}) => ({ id, name, version, available, held: false, running: false, admin: false, ok: null as boolean | null, result: "", ...more });
const checked = (by: string, ...names: string[]) => names.map((name) => ({ id: mockApps.find((m) => m.name === name)?.id ?? `${by}:${name}`, name, by, winget: by === "winget" ? `Example.${name.split(" ")[0]}` : "" }));
let mockUpdates = { at: 0, auto_at: 0, missing: false, apps: [...checked("winget", "Notes for Trips", "Zip Tool", "Everything 1.4.1.1032 (x64)", "Git", "OBS Studio", "Python 3.13.2 (64-bit)"), ...checked("store", "Paint", "Photos", "Terminal"), ...checked("steam", "Valley Farm"), ...checked("epic", "Kart Night"), ...checked("riot", "Sky Boat"), ...checked("", "Tile Quest", "Studio Parts of the very long names, Community Edition 2026")], items: [
  mockUpdate("Notes for Trips", "Example.Notes", "2.10.0", "2.11.0"), mockUpdate("Video Player", "Example.Player", "3.0.21", "3.0.23", { admin: true }), mockUpdate("Chatter", "Example.Chatter", "1.0.9273", "1.0.9301", { running: true }),
  mockUpdate("Studio One of the very long names, Community Edition 2026 with ext…", "Example.Studio", "17.14.36717.8+canary", "17.15.0-preview.20261222", { ok: false, result: "Windows did not get a yes, so nothing changed." }), mockUpdate("Zip Tool", "Example.Zip", "26.05", "26.06", { held: true }),
] };
const pause = <T>(ms: number, v: () => T) => new Promise<T>((r) => setTimeout(() => r(v()), ms));
/** What starts with Windows. `app`: its row in the list above, by its name. */
const starts = (id: string, name: string, place: string, on: boolean, more: A = {}) => { const app = mockApps.find((a) => a.name === name)?.id ?? ""; return { id, key: more.locked && place !== "none" ? id : `app ${app || id}`, app, name, maker: "", place, on, locked: "", asks: ["all", "all-folder", "task", "service"].includes(place) && !more.locked, gone: false, windows: false, out: ["user", "folder", "all", "all-folder", "task"].includes(place) && !more.windows && !more.locked, ...more }; };
const mine = ["Discord", "Dropbox", "Steam", "Microsoft OneDrive", "Life OS", "Mouse Helper", "Everything 1.4.1.1032 (x64)"];
let startup = [
  starts("run:Discord", "Discord", "user", true), starts("run:LifeOSDesktop", "Life OS", "user", true), starts("run:OneDrive", "Microsoft OneDrive", "user", true, { maker: "Microsoft Corporation" }), starts("dir:Tidy.lnk", "Tidy", "folder", true, { maker: "Example Ltd" }),
  starts("run:CustomCursor", "CustomCursor", "user", false, { gone: true }), starts("run:Everything", "Everything 1.4.1.1032 (x64)", "user", true, { gone: true }), starts("app:Notes_x\\Startup", "Notes", "app", false, { maker: "Example Ltd" }), starts("run:Steam", "Steam", "user", false),
  ...mockApps.filter((a) => a.open && !a.tool && !a.hidden && !mine.includes(a.name)).map((a) => starts(`new:${a.id}`, a.name, "none", false, { maker: a.publisher })),
  starts("all:SecurityHealth", "Windows Security", "all", true, { maker: "Microsoft Corporation", windows: true }), starts("all:Rtk", "Realtek HD Audio Universal Service", "all", true, { maker: "Realtek Semiconductor" }), starts("app:Guard\\MicrosoftDefender", "Microsoft Defender", "app", false), starts("all:Noise", "Noise Suppression", "all", false, { maker: "Advanced Micro Devices, Inc." }),
  starts("all:Dropbox", "Dropbox", "all", true), starts("svc:Google", "Google Updater Service", "service", true), starts("svc:Old", "Old Helper Service", "service", true, { gone: true }), starts("svc:Room", "Room Service", "service", true, { locked: "Part of its app" }), { ...starts("svc:DropUp", "Dropbox Updater Service", "service", true), app: mockApps.find((a) => a.name === "Dropbox")!.id }, starts("task:\\Edge", "MicrosoftEdgeUpdateTaskMachineCore", "task", true), starts("all32:Chat", "Chat Helper", "all", false),
  // Two entries of one app keep their own names.
  ...["Mouse Buttons", "Mouse Lights"].map((n, i) => ({ ...starts(`run:${n}`, n, "user", !i, { maker: "Example Ltd" }), app: "m64:Mouse Helper" })),
  ...["Python 3.13.2 (64-bit)", "Studio One of the very long names, Community Edition 2026 with extras", "yt-dlp"].map((n) => starts(`new:${n}`, n, "none", false, { locked: "No window to open" })),
];
let startupWas: { id: string; rows: typeof startup } | null = null;
const startupDo = (id: string, act: (rows: typeof startup) => typeof startup) => { startupWas = { id, rows: startup }; return (startup = act(startup)); };
let mockSettings: Record<string, unknown> = (() => { try { return JSON.parse(localStorage.getItem("prefs") ?? "{}") ?? {}; } catch { return {}; } })(); // a reload keeps them
const withTown = (): Record<string, unknown> => ({ ...mockSettings, updates_cities: paper.cities().map((name) => ({ name })) });
const ago = (n: number) => ymd(new Date(Date.now() - n * 864e5));
// Deleted lines, as the app keeps them in the bin: each one knows how to go back.
const putBack: Record<string, () => void> = {};
let cuts = 0;
/** Notes, trips and lists that were put away, and how each comes back. */
const away = new Map<string, () => void>([["notes/archive/Old wifi.md", () => notes.push({ file: "Old wifi", title: "Old wifi", pinned: false, body: "Network: Flat-3", modified: D(-90), mtime: T(90) })]]);
const putAway = (list: A[], file: string, kept: string) => {
  const i = list.findIndex((x) => x.file === file);
  if (i < 0) throw "It is not there any more. Reload.";
  const [one] = list.splice(i, 1);
  away.set(kept, () => list.splice(i, 0, one));
  shelf.unshift({ file: kept, kind: kept.startsWith("notes") ? "Note" : kept.startsWith("lists") ? "List" : "Trip", title: one.title ?? one.name, at: Date.now() });
  return kept;
};
const takeOut = (kept: string) => {
  const back = away.get(kept), i = shelf.findIndex((x) => x.file === kept);
  if (!back) return false;
  back(); away.delete(kept); if (i >= 0) shelf.splice(i, 1);
  return true;
};
const keep = (file: string, what: string, back: () => void) => {
  const kept = `${ago(0)}/01_Personal/Life OS/${file.replace(/\.md$/, "")}${++cuts > 1 ? ` (${cuts})` : ""}.lines.json`;
  binned.unshift({ name: file, from: "01_Personal/Life OS", day: ago(0), kept, why: "deleted in Life OS", size: 120, text: what, lines: 1 });
  putBack[kept] = back;
  return kept;
};
let unput: () => unknown = () => {}; // what "put away" put in the kitchen goes out again
const offList = (list: A[], items: A[], file: string) => {
  const was = [...list], gone = items.map((i) => list.findIndex((x) => x.aisle.toLowerCase() === i.aisle.toLowerCase() && x.text.toLowerCase() === i.text.toLowerCase())).filter((i) => i >= 0);
  if (!gone.length) throw "That line is gone. Reload.";
  for (const i of gone.sort((a, b) => b - a)) list.splice(i, 1);
  return keep(file, items[0].text, () => list.splice(0, list.length, ...was));
};
// A date that moves to today: the new line comes back, and the old line can be put back.
const dates: Record<string, string | null> = {};
const ticked = (x: A, key: string, a: A) => { dates[x.raw] = x[key]; x[key] = a.today; return (x.raw = `${x.raw.split(` · ${key} `)[0]} · ${key} ${a.today}`); };
const unticked = (list: A[], key: string, a: A) => { const x = list.find((y) => y.raw === a.raw); if (!x) throw "The file changed. Nothing was taken back."; x.raw = a.was; x[key] = dates[a.was]; };
const keepFile = (name: string, from: string, back: () => void) => {
  const kept = `${ago(0)}/${from}/${name}#${++cuts}`;
  binned.unshift({ name, from, day: ago(0), kept, why: "deleted in Life OS", size: 2_000_000, text: "", lines: 0 });
  putBack[kept] = back;
  return kept;
};
/** `drop`, kept in the bin: returns the key for Undo. */
const cut = <T extends A>(file: string, list: T[], a: A, what = (x: T) => String(x.text ?? x.title ?? x.name ?? x.desc ?? "Line")) => {
  const i = list.findIndex((x) => x.line === a.line);
  if (i < 0) throw "That line is gone. Reload.";
  const [x] = list.splice(i, 1);
  return keep(file, what(x), () => list.splice(Math.min(i, list.length), 0, x));
};
const binned: A[] = [
  { name: "clip one.mp4", from: "03_Gaming/Clips/Tiny Game", day: ago(1), kept: `${ago(1)}/03_Gaming/Clips/Tiny Game/clip one.mp4`, why: "deleted in Life OS clips", size: 48_200_000 },
  { name: "Old talk.mp4", from: "02_Files/Media/YouTube", day: ago(6), kept: `${ago(6)}/02_Files/Media/YouTube/Old talk.mp4`, why: "deleted in Life OS watch", size: 310_000_000 },
  { name: "todo.md", from: "01_Personal/Life OS", day: ago(2), kept: `${ago(2)}/01_Personal/Life OS/todo.lines.json`, why: "deleted in Life OS", size: 210, text: "Call the plumber about the tap in the bathroom", lines: 3 },
  { name: "Packing.md", from: "01_Personal/Life OS/lists", day: ago(4), kept: `${ago(4)}/01_Personal/Life OS/lists/Packing.md`, why: "deleted in Life OS lists", size: 940 },
];
if (/empty|few/.test(globalThis.localStorage?.getItem("mock.bin") ?? "")) binned.length = 0;
/** The bin of Life OS as recycle.rs gives it: a key without a name, the time, and the days that are left. */
const ownBin = (): A[] => binned.map((b, i) => ({ ...b, id: `L-${[...b.kept].reduce((s, c) => (s * 31 + c.charCodeAt(0)) >>> 0, 7).toString(16).padStart(8, "0")}${String(i).padStart(8, "0")}`, time: "14:05", left: 7 - Math.round((Date.now() - new Date(`${b.day}T12:00`).getTime()) / 864e5), text: b.text ?? "", lines: b.lines ?? 0 }));
const lifeBin: pcBin.Life = {
  list: () => ownBin().map((b) => ofLife(b as never)),
  back: (key) => { const b = ownBin().find((x) => x.id === key); if (!b) return; binned.splice(binned.findIndex((x) => x.kept === b.kept), 1); putBack[b.kept]?.(); delete putBack[b.kept]; return { name: b.name, from: `OneDrive/${b.from}` }; },
};
const dictWords = {
  path: "C:\\Users\\you\\OneDrive\\01_Personal\\Life OS\\words.txt",
  fixes: [
    { written: "Leovanna", heard: "leovana|reovana|tovana", line: "Leovanna = leovana|reovana|tovana" },
    { written: "Meadowfall", heard: "meadow fall|medowfall", line: "Meadowfall = meadow fall|medowfall" },
  ],
  prioritise: ["Meadowfall", "Life OS"],
  last: "can you open the PR for eracontos? i will ask tovana tomorrow.",
  typing: [{ typed: "bc", written: "because", line: "because = bc" }],
  spelling: ["Frieren"],
};
/** As typed_word in dictation/words.rs. */
const oneWord = (w: string) => { if (!/^[\p{L}'’]{1,60}$/u.test(w.trim())) throw "One word, letters only."; return w.trim(); };
const mockPicture = `data:image/svg+xml,${encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="240" height="135"><rect width="240" height="135" fill="#c9b8a8"/><circle cx="180" cy="45" r="20" fill="#f3e2b3"/><path d="M0 135L80 60l50 45 40-30 70 60z" fill="#6f7d68"/></svg>')}`;
// Chats with Jarvis, like jarvis.rs. localStorage "mock.chats" = a number: that many from before, the second with a very long name.
const jchats: A[] = Array.from({ length: +(globalThis.localStorage?.getItem("mock.chats") ?? 0) }, (_, i) => ({
  id: String(Date.now() - (i + 1) * 36e5),
  name: i === 1 ? "A very long name for a chat about the garden, the shed behind it, the seeds for the spring and every small thing left to do" : "",
  turns: [{ q: `What did I write about the garden on day ${i + 1}?`, a: "You planted **two rows of beans**.", doing: "", files: [], cards: [], problem: "", done: true }],
}));
const jgone = new Map<string, A>(); // deleted, the Undo still shows
const chatOf = (id: string) => { const c = jchats.find((x) => x.id === id); if (!c) throw "That chat is gone"; return c; };
let hereSeen = false;
const me = ["My name is Sam", "My birthday is on 5 March"];
const brainText: Record<string, string> = {
  "Notes/Index.md": "---\ntags: index\n---\n# Index\n\nWhere things stand. Start with [[Setup and Workflow]], then the **rules**.\n\n## Folders\n\n- Private: how things are done\n  - [[git]] for the code\n- _projects: one folder for each",
  "Notes/Setup and Workflow.md": "# Setup and Workflow\n\nA new laptop is ready in an hour.\n\n1. Sign in\n2. Copy the notes\n\n```\nwinget install Obsidian\n```\n\nBack to [[Index]].",
  "Notes/Private/rules/git.md": "# git\n\nOne branch for each thing.",
  "Notes/Private/people/Kim.md": "# Kim\n\nLikes long walks.",
  "Notes/_projects/garden/plan.md": "# The garden\n\nTomatoes by the wall, beans behind them.",
  "Claude/log.md": "# Log\n\n- The boiler was looked at in May",
};
const brainAt = Date.now();
let memories: Record<string, { text: string; mtime: number }> = { "How I like things": { text: "Short answers first.\nThe rules for code are in [[git]].\n", mtime: brainAt }, "My plants": { text: "The basil wants water each day. See [[plan]].\n", mtime: brainAt } };
// localStorage "mock.brain" = a number: that many notes more, in folders, each with some links, as a real second brain has.
let manyNotes: Record<string, string> | undefined;
function allNotes(): Record<string, string> {
  if (globalThis.localStorage?.getItem("mock.brain") === "real") manyNotes ??= Object.fromEntries([ // many notes with links, some with none
    ...Array.from({ length: 150 }, (_, i) => [`Notes/${["Private", "_projects", "Study", "Ideas", "Log"][i % 5]}/${"abcdef"[i % 6]}/Note ${i}.md`, i % 6 === 5 ? "Alone." : Array.from({ length: 5 }, (_, k) => `[[Note ${k < 2 ? (i % 5) + 5 * k : (i * (7 + k) + k * 5) % 150}]]`).join(" ")]),
    ...Array.from({ length: 40 }, (_, i) => [`Claude/${["", "plans/", "rules/", "log/"][i % 4]}Paper ${i}.md`, "Alone."]),
    ...Array.from({ length: 7 }, (_, i) => [`Memory/Fact ${i}.md`, `[[Fact ${(i + 1) % 7}]]`]),
  ]);
  manyNotes ??= Object.fromEntries(Array.from({ length: Number(globalThis.localStorage?.getItem("mock.brain")) || 0 }, (_, i) => {
    const part = i % 11, hub = part * 13, r = (i * 7919) % 101;
    return [`Notes/${["Private", "_projects", "Study", "Ideas", "Books", "Travel", "Code", "Music", "Log", "Home", "Loose"][part]}/${["a", "b", "c"][i % 3]}/Note ${i} on ${["bees", "maps", "tides", "bread", "clocks"][i % 5]}.md`, part === 10 ? "Alone." : `See [[Note ${hub} on ${["bees", "maps", "tides", "bread", "clocks"][hub % 5]}]]${r < 45 ? ` and [[Note ${Math.max(0, i - 11 * (1 + (r % 7)))} on ${["bees", "maps", "tides", "bread", "clocks"][Math.max(0, i - 11 * (1 + (r % 7))) % 5]}]]` : ""}${r > 96 ? " and [[Index]]" : ""}.`];
  }));
  return { "Jarvis/About me.md": me.map((l) => `- ${l}`).join("\n"), ...Object.fromEntries(Object.entries(memories).map(([n, m]) => [`Jarvis/${n}.md`, m.text])), ...brainText, ...manyNotes };
}
let jlist = ["I like short answers", "The week starts on Monday"]; // what Jarvis remembers

const handlers: Record<string, (a: A) => unknown> = {
  low_days: (a) => Object.fromEntries(Object.entries(lowDays).filter(([d, x]) => x.on && d >= a.from && d <= a.to).map(([d, x]) => [d, x.list])),
  low_day_set: (a) => { (lowDays[a.date] ??= { on: true, list: ["Drink some water", "One small thing", "Bed before 23:00"].map((text) => ({ text, done: false })) }).on = a.on; },
  low_day_tick: (a) => { const t = lowDays[a.date]?.list.find((x) => x.text === a.text); if (t) t.done = a.done; },
  overview_summary: () => ({
    habits: habits.length, habits_today: (ticks[ymd(new Date())] ?? []).length, habits_left: habits.filter((h) => !(ticks[ymd(new Date())] ?? []).includes(h)), week_done: 9, week_of: 16,
    due: 2, due_done: 0, focus_week: 155,
    deadline: { name: "Module 4 quiz", date: ymd(new Date(Date.now() + 5 * 864e5)), href: "/plan/projects" },
    money_left: 1571, money_set: true, jobs: 7, cleaning_due: 3,
    births: [{ name: "Mum", born: "1965-12-28" }], trip: { name: "Lisbon long weekend", from: ymd(new Date(Date.now() + 18 * 864e5)), to: ymd(new Date(Date.now() + 21 * 864e5)) },
    journal: 4, journal_today: false, reset_left: new Date().getDay() === 0 ? 5 : null, watching: ["Severance"], playing: ["Hades II"], dates: nearAll(),
  }),
  calendar_home: () => ({ own: !beforeCopy(), empty: calState() === "empty", ...(calState() === "done" && !copied.done ? copyOf(false) : copied), twice: calState() === "twice" ? ["Two computers changed Uni at the same time, and OneDrive kept 2 versions. They show as one calendar. An event that you deleted just before can be back.", "“Seminar” on 14 March 2027 in Uni is not the same in both versions, so it stands there twice. Delete the wrong one."] : [] }),
  calendar_copy: async () => {
    await wait(1200);
    if (calState() === "google files") { copied = { ...copied, at: 1, say: "There are calendar files that this computer did not write: Demo.md, Uni.md. Your other computer may be bringing the calendar in right now. Nothing was moved or changed. Wait until OneDrive is done, then look here again." }; throw copied.say; }
    copied = copyOf(calState() === "google off");
    if (copied.done) localStorage.setItem("mock.calendar", "done");
  },
  calendar_start_empty: async () => { await wait(300); events = []; mockCals = mockCals.slice(0, 1); localStorage.removeItem("mock.calendar"); },
  calendar_sign_in: async () => { await wait(800); localStorage.setItem("mock.calendar", "google"); },
  calendar_list: () => { if (/^(not |empty)/.test(calState())) throw calState() === "empty" ? "not set up" : calState(); return [...mockCals, ...others()].map((c) => ({ ...c })); },
  calendar_add: async (a) => {
    await wait(200);
    const name = a.name.trim();
    if (!name) throw "Give it a name";
    if (mockCals.some((c) => c.name.toLowerCase() === name.toLowerCase())) throw "There is one with this name already";
    mockCals.push({ id: `cal-${++evId}`, name, color: a.color, primary: false, writable: true });
    return { ...mockCals.at(-1)! };
  },
  calendar_rename: async (a) => { await wait(200); const c = mockCals.find((c) => c.id === a.id); if (!c) throw "That calendar is not there any more"; c.name = a.name.trim(); },
  calendar_remove: async (a) => { await wait(200); const i = mockCals.findIndex((c) => c.id === a.id && !c.primary); if (i < 0) throw "That calendar is not there any more"; const [c] = mockCals.splice(i, 1); return keep(`calendar/${c.name}.md`, c.name, () => mockCals.splice(i, 0, c)); },
  calendar_saved: () => null,
  calendar_events: async (a) => { await wait(60); return events.filter((e) => !resting(e) && a.calendars.includes(e.calendar_id) && secs(e.start) < secs(a.to) && secs(e.end) > secs(a.from)).map((e) => ({ ...e })); },
  calendar_create: async (a) => { await wait(300); const e = putEvent({ id: `mock-${++evId}`, recurring_id: "", location: "" }, a); events.push(e as any); return { ...e }; },
  calendar_update: async (a) => {
    await wait(300);
    const e = events.find((x) => x.id === a.id);
    if (!e) throw "This event is not there any more. Open the page again.";
    const s = secs(e.start), rest = a.later ? events.filter((x) => x !== e && x.recurring_id && x.recurring_id === e.recurring_id && secs(x.start) > s) : [];
    putEvent(e, a);
    const on = (x: string, ms: number) => (x.length === 10 ? ymd(new Date(secs(x) + ms)) : new Date(secs(x) + ms).toISOString());
    if (rest.length && a.later) {
      const id = `mock-${++evId}`, old = e.recurring_id;
      repeats[id] = repeats[old];
      for (const x of [e, ...rest]) x.recurring_id = id;
      for (const x of rest) { if (a.start) { x.start = on(x.start, secs(e.start) - s); x.end = on(x.start, secs(e.end) - secs(e.start)); } putEvent(x, { ...a, start: null }); }
    }
    return { ...e };
  },
  calendar_delete: async (a) => {
    await wait(200);
    if (beforeCopy()) { for (const [id, e] of [...skipped]) if (id === a.id || e.recurring_id === a.id) skipped.delete(id); return ""; }
    const e = events.find((x) => x.id === a.id);
    if (!e && a.later && events.some((x) => x.recurring_id === a.id)) { // the repeat itself
      const gone = events.filter((x) => x.recurring_id === a.id);
      events = events.filter((x) => x.recurring_id !== a.id);
      return keep("calendar/Demo.md", gone[0].title, () => { events.push(...gone); });
    }
    if (!e) throw "This event is not there any more. Open the page again.";
    if (e.recurring_id && !a.later) { events = events.filter((x) => x !== e); skipped.set(e.id, e); return ""; }
    const gone = events.filter((x) => x === e || (a.later && x.recurring_id === e.recurring_id && secs(x.start) >= secs(e.start)));
    events = events.filter((x) => !gone.includes(x));
    return keep("calendar/Demo.md", e.title, () => { events.push(...gone); });
  },
  calendar_repeat: async (a) => { await wait(150); return repeats[a.id] ?? ""; },
  calendar_repeat_end: async (a) => {
    await wait(300);
    if (!repeats[a.id]) throw "This event does not repeat any more";
    repeats[a.id] = repeats[a.id].replace(/;(UNTIL|COUNT)=[^;]*/g, "") + ruleEnd(a.until);
    if (a.until) events = events.filter((e) => e.recurring_id !== a.id || dayOf(e) <= a.until);
  },
  calendar_delete_later: (a) => { for (const e of events.filter((x) => x.id === a.id || x.recurring_id === a.id)) { events = events.filter((x) => x !== e); skipped.set(e.id, e); } }, // only before the copy
  calendar_undelete: (a) => { const all = [...skipped].filter(([id, e]) => id === a.id || (beforeCopy() && e.recurring_id === a.id)); if (!all.length) throw "This day is back already"; for (const [id, e] of all) { skipped.delete(id); events.push(e as any); } },
  calendar_pauses: (a) => (pauses[a.id] ?? []).map((p) => [...p]),
  calendar_left_out: (a) => beforeCopy() ? [] : [...skipped].filter(([, e]) => e.recurring_id === a.id && dayOf(e) >= D(0)).map(([id, e]) => [dayOf(e), id]),
  calendar_pause: async (a) => { await wait(200); if (a.to < a.from) throw "The last day is before the first"; (pauses[a.id] ??= []).push([a.from, a.to]); },
  calendar_pause_off: async (a) => { await wait(200); const l = pauses[a.id] ?? [], i = l.findIndex(([x, y]) => x === a.from && y === a.to); if (i < 0) throw "That pause is gone already"; l.splice(i, 1); },

  read_day: (a) => structuredClone(days[a.date] ?? { top: [], goals: [] }),
  day_look: (a) => ({ top: (days[a.date]?.top ?? []).filter((t: A) => t.done).map((t: A) => t.text), done: dayLog[a.date]?.done ?? null, cooked: dayLog[a.date]?.cooked ?? [] }),
  day_cooked: (a) => { const l = (dayLog[D(0)] ??= { cooked: [] }), rest = l.cooked.filter((n) => n.toLowerCase() !== a.name.toLowerCase()); l.cooked = a.on ? [...rest, a.name] : rest; },
  write_day: (a) => {
    const now = days[a.date] ?? { top: [], goals: [] };
    if (a.was && JSON.stringify(a.was) !== JSON.stringify(now)) throw "Changed on disk. Reload to see it.";
    return structuredClone((days[a.date] = structuredClone(a.day)));
  },
  read_goals: () => dailyGoals.map((g) => ({ ...g, done: 0 })),
  media_add_files: (a) => ({ copied: a.kind === "series" ? 12 : 2, skipped: 1, into: `C:\\Users\\you\\OneDrive\\${a.kind}${a.game ? "\\" + a.game : ""}` }),
  tasks_admin_info: () => adminTask,
  phone_info: () => ({ exists: phoneInbox.made, waiting: 0, filed: phoneInbox.made ? ["2026-12-21 09:12 · spent 4 on coffee → Spent £4.00 on Coffee"] : [] }),
  phone_create: () => { phoneInbox.made = true; },
  link_info: () => phoneLink,
  link_set: (a) => Object.assign(phoneLink, { on: a.on, listening: a.on, host: a.host || (a.on ? "laptop.tail12ab34.ts.net" : "") }),
  link_pair: () => { phoneLink.left = 120; return { code: "402917", seconds: 120, url: `https://${phoneLink.host}/` }; },
  link_pair_stop: () => { phoneLink.left = 0; },
  link_remove: (a) => { phoneLink.phones = phoneLink.phones.filter((p) => p.id !== a.id); return phoneLink; },
  tasks_admin_setup: () => { adminTask.set = true; adminTask.current = true; },
  task_admin_approve: () => {},
  pet_state: () => structuredClone(pet),
  pet_set: (a) => { if (a.change.who && !pet.all.some((c) => c.value === a.change.who)) throw "There is no such animal."; if (a.change.off?.some((o: string) => ![...(pet as A).moves, ...(pet as A).toys].some((m: A) => m.value === o))) throw "There is no such move."; const { own, ...rest } = a.change; Object.assign((pet as A).own, own); return structuredClone(Object.assign(pet, rest)); },
  pet_faces: () => petFaces, pet_do: () => null, pet_scene: () => null, pet_still: (a) => petStill(a.look),
  pill_over: () => ({ ...pillOver }),
  pill_over_set: (a) => Object.assign(pillOver, { set: a.on, runs: a.on }),
  shelf_list: () => shelf,
  shelf_restore: (a) => {
    if (ownBack(a.file)) return a.file.replace("/archive/", "/");
    if (takeOut(a.file)) return a.file.replace("/archive/", "/");
    for (const f of ["projects", "work"] as const) { const j = shelved[f].findIndex((e) => e.file === a.file); if (j >= 0) { const [e] = shelved[f].splice(j, 1); e.file = a.file.replace("/archive/", "/"); entries[f].push(e); return e.file; } }
    const i = shelf.findIndex((x) => x.file === a.file); if (i < 0) throw "It is not there any more. Reload."; shelf.splice(i, 1); if (a.file.startsWith("goals/")) { const title = a.file.split("/").pop()!.replace(/\.md$/, ""); entries.projects.push({ file: `projects/${title}.md`, title, fields: {}, items: [] }); return `projects/${title}.md`; } return a.file.replace("/archive/", "/"); },
  goals_add: (a) => { if (dailyGoals.some((g) => g.name.toLowerCase() === a.name.toLowerCase())) throw `${a.name} is already a goal`; dailyGoals.push({ name: a.name, target: a.target }); },
  goals_set: (a) => { const g = dailyGoals.find((x) => x.name.toLowerCase() === a.old.toLowerCase()); if (!g) throw "That goal is gone. Reload."; g.name = a.name; g.target = a.target ?? g.target; },
  goals_remove: (a) => { const i = dailyGoals.findIndex((x) => x.name.toLowerCase() === a.name.toLowerCase()); if (i < 0) throw "That goal is gone. Reload."; const [g] = dailyGoals.splice(i, 1); return keep("goals.md", g.name, () => dailyGoals.splice(i, 0, g)); },
  append_inbox: (a) => { handlers.plan_item_add({ file: "todo.md", text: a.text, date: "" }); return String(a.text).split(/\s+/).filter(Boolean).join(" "); },
  search_data: (a) => {
    const q = String(a.query).toLowerCase();
    const rows = [...todos.map((t) => ({ file: "todo.md", text: t.text, route: `/plan/todo/?tab=${t.done ? "done" : "open"}` })), ...entries.projects.flatMap((e) => e.items.map((t: A) => ({ file: e.file, text: t.text, route: "/plan/projects" }))), ...notes.map((n) => ({ file: `notes/${n.file}.md`, text: n.title, route: `/notes/?note=${encodeURIComponent(n.file)}` })), ...lists.flatMap((l) => l.items.map((t) => ({ file: l.file, text: t.text, route: `/notes/lists/?list=${encodeURIComponent(l.file)}` }))), ...people.map((p) => ({ file: "people.md", text: p.name, route: `/people/?person=${encodeURIComponent(p.name)}` })), ...[...entries.projects, ...entries.work].flatMap((e) => e.items.map((t: A) => ({ file: e.file, text: t.text, route: "/plan/projects" })))];
    return rows.filter((r) => r.text.toLowerCase().includes(q)).map((r, i) => ({ ...r, line: i + 3 }));
  },
  ask_examples: () => ["When did I last see Sam?", "When is Lisbon long weekend?", "What is in Wi-Fi and house info?"],
  // A stand-in for jarvis.rs. The words of a question pick the case: "add" and "change" make cards, "slow" never
  // ends, "limit" is too many questions at once, "no internet" is offline.
  // "birthday" adds one or changes it, "when" answers, and "long" writes many words, a few at a time.
  jarvis_send: (a) => {
    const q = String(a.text);
    if (/no internet/i.test(q)) throw "offline";
    if (!claudeKey) needKey();
    let c = a.chat ? chatOf(a.chat) : undefined;
    if (!c) jchats.unshift((c = { id: String(Date.now()), turns: [] }));
    const n = c.turns.length, id = c.id;
    const t: A = { q, a: "", doing: "Thinks", files: [], cards: [], problem: "", done: false };
    c.turns.push(t);
    const say = (ms: number, more: A) => setTimeout(() => { if (t.done) return; Object.assign(t, more); getCurrentWindow().emit("jarvis", { id, n, turn: t }); }, ms);
    say(120, { doing: "Looks in your notes" });
    if (/slow/i.test(q)) return c;
    if (/limit/i.test(q) || noClaude()) { say(300, { doing: "", done: true, problem: noClaude() ?? "Claude gets too many questions right now. Try again in a minute." }); return c; }
    const whose = people.find((p) => q.includes(p.name)), page = (born: string) => `/calendar/day/?day=${ymd(new Date(new Date().getFullYear() + 1, +born.slice(-5, -3) - 1, +born.slice(-2)))}`;
    const write = (all: string, more: A, step = 3) => {
      const words = all.split(/(?<= )/), times = Math.ceil(words.length / step);
      for (let i = 1; i <= times; i++) say(500 + i * 90, { a: words.slice(0, i * step).join(""), doing: i < times ? "Writes" : "", ...(i < times ? {} : { done: true, ...more }) });
      return c;
    };
    if (/^when.*birthday/i.test(q) && whose) return write(`${whose.name}'s birthday is on ${new Date(`2000-${whose.born.slice(-5)}T12:00`).toLocaleDateString("en-GB", { day: "numeric", month: "long" })}.`, { files: [{ name: "People", file: "people.md", route: "/people" }] });
    if (/birthday/i.test(q)) {
      const name = whose?.name ?? /\p{Lu}\p{L}+(?= has|'s)/u.exec(q)?.[0] ?? "Tom";
      return write("Here it is. Press Yes if it is right.", { cards: [{ id: "b" + Date.now(), title: `${whose ? "Change" : "Add"} ${name}'s birthday?`, before: whose ? "28 December 1965" : "", after: "4 May", state: "asks", page: page("05-04"), name }] });
    }
    if (/long/i.test(q)) return write("**This week was full.**\n" + Array.from({ length: 24 }, (_, i) => `${i % 3 ? "" : "- "}On day ${i + 1} you wrote about the garden, a walk by the river and the book that you finish soon.`).join("\n"), {}, 9);
    const card = /^add/i.test(q) ? { id: "a" + n, title: "Added to groceries", before: "", after: "- [ ] oat milk", state: "done", page: "/wellbeing/meals" }
      : /^change/i.test(q) ? { id: "c" + n, title: "Change notes/Gift ideas.md?", before: "Mum: scarf, tea sampler", after: "Mum: scarf, tea sampler, candle", state: "asks" } : null;
    if (/free/i.test(q) && mockSettings.jarvis_calendar !== true) { say(300, { doing: "Looks in your calendar", cards: [{ id: "ask" + n, title: "May Jarvis see your calendar?", before: "", after: "The names and times of your events go to Claude. No place, no note and no picture.", state: "asks" }] }); return c; }
    if (/free/i.test(q)) return write("You are free on Tuesday afternoon and on Friday.", {});
    if (/^remember/i.test(q)) return write("Press Yes if it is right.", { cards: [{ id: "r" + n, title: "Remember this?", before: "", after: "Tea, not coffee", state: "asks" }] });
    if (/^(build|make)/i.test(q)) { const wish = q.replace(/^(build|make)( me)?\s*/i, ""); setTimeout(() => { try { handlers.make_send({ wish, tool: null }); } catch { /* one at a time */ } }, 380); return write("That is a small tool. I am going to build it.", { cards: [{ id: "make" + n, title: "Going to build this", before: "", after: wish, state: "builds" }] }); }
    if (/^code/i.test(q)) return write("This counts lines:\n\n```python\n# every line that is not empty\ndef count(path):\n    with open(path) as f:\n        return sum(1 for l in f if l.strip())\n\nprint(count(\"a.txt\"))\n```\n\nMore is in the [Python guide](https://docs.python.org/3/tutorial/) and at https://www.example.org/lines.", {});
    if (/web/i.test(q)) { say(300, { cards: [{ id: "ask" + n, title: "Search the web for these words?", before: "", after: "sunset time Lisbon 22 December", state: "asks" }] }); return c; }
    say(250, { a: "Your **Gift ideas** note says:", doing: "" });
    say(400, {
      a: card ? (card.state === "asks" ? "The change is ready. Press Yes on the card." : "I added oat milk to your groceries.") : "Your **Gift ideas** note says:\n\n- Mum: a scarf and a tea sampler\n- Dad: a book on sailing\n- Leo: a lego set\n\nYou last saw Sam in your journal, at lunch by the river.",
      cards: card ? [card] : [], doing: "", done: true,
      files: card ? [] : [{ name: "Notes", file: "notes/Gift ideas.md", route: "/notes" }, { name: "Journal", file: `journal/${D(-20)}.md`, route: "/journal" }],
    });
    return c;
  },
  jarvis_stop: () => { const t = jchats[0]?.turns.at(-1); if (t && !t.done) Object.assign(t, { done: true, doing: "", problem: "Stopped" }); return jchats[0] ?? null; },
  jarvis_chats: () => jchats.map((c) => ({ id: c.id, title: c.name || c.turns[0].q.slice(0, 80), asked: c.turns[0].a && !c.turns[0].problem ? c.turns[0].q : "" })),
  jarvis_open: (a) => chatOf(a.id),
  jarvis_rename: (a) => { const c = chatOf(a.id); c.name = String(a.name).trim().replace(/\s+/g, " ").slice(0, 120); return c.name || c.turns[0].q.slice(0, 80); },
  // The real one takes the files away a little after the Undo is over (`sweep` in jarvis.rs).
  jarvis_delete: (a) => { const c = chatOf(a.id), t = c.turns.at(-1); if (!t.done) Object.assign(t, { done: true, doing: "", problem: "Stopped" }); jgone.set(c.id, c); jchats.splice(jchats.indexOf(c), 1); setTimeout(() => jgone.delete(c.id), 15_000); },
  jarvis_undelete: (a) => { const c = jgone.get(a.id); if (!c) throw "Too late: that chat is gone"; jgone.delete(a.id); jchats.push(c); jchats.sort((x, y) => +y.id - +x.id); },
  jarvis_card: (a) => {
    const c = jchats.find((x) => x.id === a.chat)!;
    for (const t of c.turns) for (const k of t.cards) if (k.id === a.card && k.id.startsWith("ask")) {
      if (k.title.includes("calendar") && a.yes) mockSettings = { ...mockSettings, jarvis_calendar: true };
      Object.assign(t, { a: k.title.includes("calendar") ? (a.yes ? "You are free on Tuesday afternoon and on Friday." : "I did not look at your calendar.") : a.yes ? "The sun sets at 17:19 in Lisbon today." : "I did not search.", doing: "", done: true });
      k.state = a.yes ? "yes" : "no";
    } else if (k.id === a.card) {
      const mine = k.name && people.findIndex((p) => p.name === k.name);
      if (k.name && k.before && mine >= 0) people[mine].born = a.yes ? "05-04" : "1965-12-28";
      else if (k.name && a.yes) people.push({ ...person(k.name, "", "05-04", 0), seen: "" });
      else if (k.name && k.state === "done") people.splice(mine, 1);
      k.state = k.state === "asks" ? (a.yes ? "done" : "no") : a.yes ? k.state : "undone";
    }
    return c;
  },
  ...makes(() => needKey(), keepFile, () => mockSettings, (d) => { const l = claudeUsed.find((x) => x.name === "Make"); if (l) l.dollars += d; else claudeUsed.push({ name: "Make", asks: 1, tokens: 21_000, dollars: d }); }),
  jarvis_mic_start: (a) => { clearInterval(loud); if (a.held !== undefined) return talks(!!a.held); let n = 0; loud = setInterval(() => getCurrentWindow().emit("jarvis-mic", Math.abs(Math.sin(n++ / 4))), 50); },
  // The made-up talk: 1.5 s of voice, then a quiet room; while it is held a word every now and then only with "mock.cuts". He says a letter in 45 ms.
  jarvis_ask: (a) => { nearSent.push(structuredClone(a.near)); (window as A).__near = nearSent; return handlers.jarvis_send(a); },
  jarvis_mic_go: () => { clearInterval(loud); talks(false); },
  voice_state: () => ({ ready: localStorage.getItem("mock.voice") !== "none", percent: null, problem: "" }),
  voice_get: () => {},
  voice_hush: () => { voiceLine = []; },
  voice_say: (a) => { if (voiceRun !== a.run) { voiceRun = a.run; voiceDone = 0; } voiceLine.push({ left: a.text.length * 45 }); if (voiceTick) return; voiceTick = setInterval(() => {
    const now = voiceLine[0];
    if (now && (now.left -= 50) <= 0) { voiceLine.shift(); voiceDone++; }
    getCurrentWindow().emit("voice", { run: voiceRun, done: voiceDone, level: now ? 0.4 + 0.2 * Math.random() : 0 });
    if (!voiceLine.length) { clearInterval(voiceTick); voiceTick = undefined; }
  }, 50); },
  jarvis_mic_stop: async (a) => { clearInterval(loud); await new Promise((r) => setTimeout(r, 500)); return a.keep ? "what is on my list today" : ""; },
  jarvis_send_picture: (a) => {
    if (!String(a.picture).startsWith("data:image/jpeg;base64,")) throw "This picture cannot be sent. Copy it again and paste it.";
    const c = handlers.jarvis_send(a) as A;
    c.turns.at(-1).pic = true;
    return c;
  },
  // Stand-ins for jarvis_more.rs. localStorage "mock.help" picks a case: "fail", "none" or "slow".
  jarvis_list: () => [...jlist],
  // Stand-ins for here.rs and brain.rs. localStorage "mock.here" picks a case: "off" (Windows says no) or "moved" (another country than before).
  here_now: () => { const c = localStorage.getItem("mock.here") ?? "", on = !!mockSettings.position; return { code: "PT", country: "Portugal", town: on && c !== "off" ? "Lisbon" : "", lat: 0, lon: 0, by: on && c !== "off" ? "position" : "clock", was: c === "moved" && !hereSeen ? "the United Kingdom" : "", off: on && c === "off", late: false }; },
  here_seen: () => { hereSeen = true; },
  here_of: (a) => (/lisbon/i.test(a.town) ? "PT" : /london/i.test(a.town) ? "GB" : ""),
  here_windows: () => {},
  // Stand-ins for places.rs. The spots are sights of London, nobody's address. localStorage "mock.map" = "off": no piece of the map comes, "none": no places yet.
  places_list: () => [...myPlaces],
  places_set: (a) => { const was = myPlaces.find((p) => p.name === a.was); if (myPlaces.some((p) => p !== was && p.name.toLowerCase() === a.place.name.toLowerCase())) throw `There is a place called ${a.place.name} already`; if (was) Object.assign(was, { name: a.place.name, lat: a.place.lat, lon: a.place.lon, home: a.place.home }); else myPlaces.push({ ...a.place }); return structuredClone(myPlaces); },
  places_remove: (a) => { myPlaces = myPlaces.filter((p) => p.name !== a.name); return structuredClone(myPlaces); },
  places_event: (a) => { for (const p of myPlaces) p.events = p.events.filter((e) => e.toLowerCase() !== a.title.toLowerCase()); myPlaces.find((p) => p.name === a.at)?.events.push(a.title); return structuredClone(myPlaces); },
  places_way: (a) => { const p = myPlaces.find((p) => p.name === a.from)!, q = myPlaces.find((p) => p.name === a.to)!; delete q.ways[a.from]; if (a.mins) p.ways[a.to] = a.mins; else delete p.ways[a.to]; return structuredClone(myPlaces); },
  places_days: async (a) => { await wait(60); const home = myPlaces.find((p) => p.home); return events.filter((e) => !resting(e) && !/^[-*]/.test(e.title) && secs(e.start) < secs(a.to) && secs(e.end) > secs(a.from)).sort((x, y) => secs(x.start) - secs(y.start)).map((e) => {
    const at = myPlaces.find((p) => p.events.some((t) => t.toLowerCase() === e.title.toLowerCase())), own = at && home && (at.ways[home.name] ?? home.ways[at.name]), mins = own || 25;
    return { id: e.id, title: e.title, start: e.start, end: e.end, all_day: e.all_day, at: at?.name ?? "", way: at && home && at !== home && !e.all_day && secs(e.start) > Date.now() ? { from: home.name, mins, about: !own, leave: new Date(secs(e.start) - (mins + 10) * 6e4).toISOString() } : null };
  }); },
  places_find: async (a) => { await wait(300); return /nothing/i.test(a.words) ? [] : [{ name: "Tower Bridge", line: "Tower Bridge, Tower Bridge Road, London, SE1 2UP", lat: 51.5055, lon: -0.0754 }, { name: "Greenwich Park", line: "Greenwich Park, London, SE10 8QY", lat: 51.4769, lon: 0.0005 }]; },
  places_look: async () => { await wait(500); return 32; },
  map_piece: async (a) => { if (localStorage.getItem("mock.map") === "off") throw "offline"; tilesAt ??= fetch("https://tiles.openfreemap.org/planet").then((r) => r.json()).then((j) => j.tiles[0]); const r = await fetch((await tilesAt)!.replace("{z}", a.z).replace("{x}", a.x).replace("{y}", a.y)); return r.arrayBuffer(); },
  brain_list: () => { const shut = (mockSettings.brain_shut as string[] | undefined) ?? ["Notes/Private/messages", "Notes/Private/people"]; return { places: [["Jarvis", "C:\\Users\\me\\OneDrive\\01_Personal\\Life OS\\memory"], ["Notes", "C:\\Users\\me\\Dropbox\\Notes"], ["Claude", "C:\\Users\\me\\OneDrive\\.claude\\brain"]], shut, pages: Object.keys(allNotes()).map((file, i) => ({ file, name: file.split("/").at(-1)!.replace(/\.\w+$/, ""), folder: file.slice(0, file.lastIndexOf("/")), at: brainAt - i * 9e7, shut: shut.some((s) => file.startsWith(s + "/")) })) }; },
  brain_read: (a) => allNotes()[a.file] ?? (() => { throw `There is no ${a.file} in the second brain.`; })(),
  brain_find: (a) => Object.entries(allNotes()).flatMap(([file, t]) => t.split("\n").map((text, i) => ({ file, line: i + 1, text }))).filter((l) => String(a.words).toLowerCase().split(/\s+/).every((w) => l.text.toLowerCase().includes(w))).slice(0, 200),
  brain_map: () => {
    const files = Object.keys(allNotes()), at = new Map(files.map((f, i) => [f.split("/").at(-1)!.replace(/\.\w+$/, "").toLowerCase(), i]));
    return { files, links: files.flatMap((f, i) => [...allNotes()[f].matchAll(/\[\[([^\]|#]+)/g)].flatMap((m) => { const j = at.get(m[1].toLowerCase()); return j === undefined || j === i ? [] : [[Math.min(i, j), Math.max(i, j)]]; })) };
  },
  memory_read: (a) => { const t = memories[a.name]; if (!t) throw `${a.name} is gone.`; return { ...t }; },
  memory_save: (a) => { const t = memories[a.name]; if (!t) throw `${a.name} is gone.`; if (a.since && a.since !== t.mtime) throw "Changed on disk. Reload to see it."; memories[a.name] = { text: a.text ? a.text + "\n" : "", mtime: Date.now() }; return memories[a.name].mtime; },
  memory_new: (a) => { const want = String(a.name).trim(); if (/^about me$/i.test(want)) throw "About me is there already."; let name = want, n = 1; while (memories[name]) name = `${want} ${++n}`; memories[name] = { text: a.text ?? "", mtime: Date.now() }; return name; },
  memory_rename: (a) => { if (memories[a.to]) throw `There is a file called ${a.to} already.`; memories[a.to] = memories[a.name]; delete memories[a.name]; return a.to; },
  memory_remove: (a) => { const was = memories[a.name]; delete memories[a.name]; return keep(`memory/${a.name}.md`, "", () => { memories[a.name] = was; }); },
  memory_take: () => [[], ["photo.png is no text file. A memory file is .md or .txt."]],
  me_list: () => [...me],
  me_set: (a) => {
    const line = String(a.new).trim(), i = me.indexOf(a.old);
    if (!a.old) me.push(line); else if (line) me[i] = line; else { me.splice(i, 1); return keep("me.md", a.old, () => me.splice(i, 0, a.old)); }
    return "";
  },
  jarvis_list_set: (a) => {
    const line = String(a.new).trim(), i = jlist.indexOf(a.old);
    if (a.old && i < 0) throw "The list changed. Open it again.";
    if (line && jlist.some((x, n) => n !== i && x.toLowerCase() === line.toLowerCase())) throw "That is on the list already.";
    if (!a.old) jlist.push(line);
    else if (line) jlist[i] = line;
    else { jlist = jlist.filter((x) => x !== a.old); return keep("_jarvis.md", a.old, () => jlist.splice(i, 0, a.old)); }
    return "";
  },
  jarvis_now: async (a) => {
    if (mockSettings.jarvis_now !== true) throw "ask first";
    needKey();
    const how = localStorage.getItem("mock.help");
    await wait(how === "slow" ? 30_000 : 700);
    if (how === "fail") throw "Claude did not answer. Check the internet and try again.";
    const t = how === "none" ? undefined : todos.find((t) => !t.done && !(a.skip as string[]).includes(t.text));
    return t ? { text: t.text, step: "Open the file and write the first line of the summary." } : { text: "", step: "" };
  },
  jarvis_plan: async () => {
    if (mockSettings.jarvis_plan !== true) throw "ask first";
    needKey();
    const how = localStorage.getItem("mock.help");
    await wait(how === "slow" ? 30_000 : 700);
    if (how === "fail") throw "Claude did not answer. Check the internet and try again.";
    const now = new Date(), from = Math.min(1200, Math.ceil((now.getHours() * 60 + now.getMinutes()) / 15) * 15 + 15);
    const puts = how === "none" ? [] : todos.filter((t) => !t.done).slice(0, 3).map((t, i) => ({ text: t.text, line: t.line, raw: t.raw, s: from + i * 65, e: from + i * 65 + [40, 30, 45][i], known: i === 0 }));
    return { puts, note: puts.length ? "" : "There are no free hours left today." };
  },
  // A stand-in for ask.rs: the words of the question in a few made-up lines, no ranking worth the name.
  ask_notes: (a) => {
    const line = (file: string, route: string, source: string, title: string, date: string, text: string, before = "", after = "", o: A = {}) => ({ file, line: 3, route, source, title, date, edited: false, done: null, before, text, after, find: text.split(" · ")[0], ...o });
    const rows = [
      line(`journal/${D(-20)}.md`, "/journal", "Journal", "", D(-20), "Went to the dentist, only a check-up.", "Slept well for once.", "Then lunch with Sam by the river."),
      line("people.md", "/people", "People", "", D(-60), `Sam · Friend · born 1992-01-08 · seen ${D(-60)} · gift: pottery class`),
      line("notes/Wi-Fi and house info.md", "/notes", "Notes", "Wi-Fi and house info", D(-3), "Boiler service: March", "Bins: Tuesday green, Thursday grey", "", { edited: true }),
      line("todo.md", "/plan/todo", "To-do", "", D(-6), "Call the dentist", "", "", { done: true }),
      line("trips/Lisbon long weekend.md", "/travel", "Travel", "Lisbon long weekend", D(16), `From: ${D(16)}`, "", `To: ${D(19)}`),
    ];
    const qs = String(a.question).toLowerCase().split(/[^\p{L}\d]+/u).filter((w) => w.length > 2 && !/^(what|when|where|did|last|the|for|and|was|who|how|see|got?|tall)$/.test(w));
    const hit = (t: string) => qs.some((w) => t.toLowerCase().startsWith(w));
    const all = rows.map((r) => ({ r, n: qs.filter((w) => `${r.title} ${r.text}`.toLowerCase().includes(w)).length })).filter((x) => x.n).sort((x, y) => y.n - x.n);
    return all.map(({ r: { text, ...r }, n }) => ({ ...r, parts: text.split(/([\p{L}\d]+)/u).filter(Boolean).map((t) => [t, hit(t)]), score: n / qs.length, sure: n / qs.length > 0.55 }));
  },

  gym_routines: () => ({ routines, mtime: 1 }),
  gym_save_routines: (a) => { routines.splice(0, routines.length, ...a.routines); },
  gym_sessions: () => { // an emptied one keeps its place, and a set that beats every workout before it is marked, as in gym.rs
    const best = new Map<string, number>(), worth = (x: A) => (x.kind === "warm" ? 0 : x.secs ? x.secs / 1e5 : x.kg * (1 + x.reps / 30) || x.reps / 1000);
    return sessions.filter((s) => s.exercises.length).map((s: A) => { const was = new Map(best); return { ...s, exercises: s.exercises.map((e: A) => { const k = e.name.toLowerCase(), top = Math.max(...e.sets.map(worth)), old = was.get(k); best.set(k, Math.max(best.get(k) ?? 0, top)); let one = old !== undefined && top > old + 1e-9; return { ...e, sets: e.sets.map((x: A) => { const pr = one && worth(x) === top; if (pr) one = false; return pr ? { ...x, pr } : { ...x, pr: undefined }; }) }; }) }; });
  },
  gym_save_session: (a) => { // as gym.rs: an edit in its place, a new one after the others of its day
    const day = sessions.filter((s) => s.date === a.session.date), at = sessions.indexOf(day.find((s) => a.session.n != null && s.n === a.session.n)!);
    const bare = (s: A) => s && JSON.stringify([s.routine, s.exercises.map((e: A) => [e.name, !!e.superset, e.sets.map((x: A) => [x.kg, x.reps, x.secs, x.kind])])]);
    if (a.was && a.session.n != null && bare(sessions[at]) !== bare(a.was)) throw "Changed on disk. Reload to see it.";
    if (at >= 0) sessions[at] = a.session; else sessions.push({ ...a.session, n: day.length });
    sessions.sort((x, y) => x.date.localeCompare(y.date) || x.n - y.n);
  },
  gym_rename: (a) => { // as gym.rs: two never become one
    const low = (s: string) => s.trim().toLowerCase(), lines: A[] = [...routines, ...sessions].flatMap((x: A) => x.exercises), used = new Set(lines.map((e) => low(e.name))), to = new Map<string, string>(a.all.map((r: A) => [low(r.from), r.to.trim()]));
    for (const r of a.all) if (used.has(low(r.to)) && !to.has(low(r.to))) throw `${r.to} is already another one of your exercises`;
    if (new Set([...to.values()].map(low)).size < to.size) throw "That is already another one of your exercises";
    for (const e of lines) e.name = to.get(low(e.name)) ?? e.name;
    gymNames.push(a.all); return `names-${gymNames.length}.json`;
  },
  gym_renamed: () => (gymNames.length ? `names-${gymNames.length}.json` : ""),
  gym_rename_back: () => { const was = gymNames.pop() ?? []; for (const e of [...routines, ...sessions].flatMap((x: A) => x.exercises)) e.name = was.find((r: A) => r.to.trim().toLowerCase() === e.name.trim().toLowerCase())?.from ?? e.name; },
  gym_review: async () => {
    await new Promise((r) => setTimeout(r, 1200));
    if (localStorage.getItem("mock.key") === "none") throw "Claude needs a key of your own first.";
    return { note: "A solid plan. Your back gets as much as your chest, but the backs of your legs get little, and nothing trains the sides of your shoulders.", changes: [
      { workout: "Legs", old: "", name: "Barbell Romanian Deadlift", target: "3x8", why: "Nothing trains your hamstrings yet." },
      { workout: "Push", old: "Dips", name: "Dumbbell Lateral Raise", target: "3x12, superset", why: "Your chest already gets two exercises." },
      { workout: "Pull", old: "Deadlift", name: "Deadlift", target: "2x5, rest 3:00", why: "It is heavy, so it needs a longer rest." },
      { workout: "Pull", old: "Plank", name: "", target: "", why: "Your core works in the deadlift already." },
    ] };
  },
  gym_summary: () => {
    const now = new Date();
    const mon = ymd(new Date(now.getFullYear(), now.getMonth(), now.getDate() - ((now.getDay() + 6) % 7)));
    const week = sessions.filter((s) => s.date >= mon);
    const volume = week.flatMap((s) => s.exercises.flatMap((e) => e.sets)).reduce((t, x) => t + x.kg * x.reps, 0);
    return { sessions_this_week: week.length, volume_this_week: volume, last_session_date: sessions.at(-1)!.date };
  },

  settings_info: () => ({
    settings: {}, model: "C:\\Users\\you\\AppData\\Local\\life-os\\model", model_found: true, dictation: true,
    background: true,
    tasks: localStorage.getItem("mock.jobs") === "none" ? { spaces: [], waiting: [], log: "" } : { spaces: [{ key: "pc", me: "pc", at: D(0) + " 08:02", lines: ["winget: up to date"] }], waiting, log: "" },
    version: "0.1.0", built: "19 Dec 2026, 08:00", debug: true, memory: 61_000_000,
  }),

  settings_open: () => {},
  tasks_waiting: () => (localStorage.getItem("mock.jobs") === "none" ? 0 : waiting.length), // "mock.jobs" = "none": no scripts on this computer
  backup_info: (a) => ({ dir: a.dir ?? "C:\\Users\\you\\Life OS Desktop backups", last: backups.at(-1) ?? null, failed: 0, why: "" }),
  backup_now: async () => { await wait(900); const b = { path: "C:\\Users\\you\\Life OS Desktop backups\\Life OS backup.zip", size: 2_400_000, at: Date.now(), files: 214 }; backups.push(b); return b; },
  backup_pick: () => "D:\\Backups",
  // localStorage "mock.home" = "none": a computer without OneDrive and with no files yet. What was chosen stays in "mock.home.path".
  home_folder: () => {
    const none = localStorage.getItem("mock.home") === "none", mine = localStorage.getItem("mock.home.path"), documents = "C:\\Users\\you\\Documents\\Life OS files", onedrive = none ? null : "C:\\Users\\you\\OneDrive";
    return { path: mine ?? onedrive ?? documents, chosen: !!mine, onedrive, documents, used: !none && (!mine || mine === onedrive) };
  },
  home_folder_pick: () => "D:\\Life OS files",
  home_folder_set: (a) => {
    if (a.path.startsWith("\\\\")) throw "That folder is on another computer. Choose one on this PC.";
    if (!/^[A-Za-z]:[\\/]/.test(a.path)) throw "Choose a whole folder path, such as D:\\Life OS files.";
    if (/^[A-Za-z]:[\\/]$/.test(a.path)) throw "Choose a folder, not a whole disk.";
    if (/^C:\\(Windows|Program Files)/i.test(a.path)) throw "Windows and other apps keep their files there. Choose a folder of its own, such as Documents\\Life OS files.";
    localStorage.setItem("mock.home.path", a.path);
    return handlers.home_folder({});
  },
  health_check: async () => { await wait(500); return health; },
  health_fix: (a) => { const i = health.findIndex((h) => h.path === a.path); if (i < 0) throw "That file is gone. Check again."; health.splice(i, 1); },
  task_decide: (a) => {
    if (a.run == null) { const w = refused.pop(); if (w) waiting.push(w); return; }
    const i = waiting.findIndex((w) => w.space === a.space && w.name === a.name);
    if (i < 0 || waiting[i].hash !== a.hash) throw `${a.name} changed since you opened it. Look again.`;
    refused.push(...waiting.splice(i, 1));
  },
  dict_words: () => ({ ...dictWords }),
  // The same as mine() in dictation/words.rs: added parts come to what is there, a changed word has only what is given.
  dict_mine_set: (a) => {
    const word = a.word.trim(), typed: string[] = a.typed.map(oneWord), heard: string[] = a.heard.split("|").map((x: string) => x.trim()).filter(Boolean);
    if (!word || /[=\n]|^[[#]/.test(word)) throw "Type the word first.";
    if (heard.some((h) => /^(\S[ .]?)+$/.test(h) && h.split(/[ .]+/).every((x) => x.length < 2))) throw `"${heard[0]}" is only letters. Type the whole word that it hears.`;
    if (/\//.test(word)) throw "A word or short phrase, without / or =.";
    const was = a.old ?? word, had = dictWords.fixes.filter((f) => f.written === was).flatMap((f) => f.heard.split("|"));
    const all = a.old ? heard : [...new Set([...had, ...heard])];
    dictWords.typing = [...dictWords.typing.filter((p) => !(a.old && p.written === was) && !typed.some((t) => t.toLowerCase() === p.typed.toLowerCase())), ...typed.map((t) => ({ typed: t, written: word, line: `${word} = ${t}` }))];
    dictWords.fixes = [...dictWords.fixes.filter((f) => f.written !== was), ...(all.length ? [{ written: word, heard: all.join("|"), line: `${word} = ${all.join("|")}` }] : [])];
    for (const l of ["spelling", "prioritise"] as const) dictWords[l] = [...new Set(dictWords[l].map((w) => (w === was ? word : w)))];
    if (!typed.length && !all.length && !dictWords.spelling.includes(word)) dictWords.spelling.push(word);
    return structuredClone(dictWords);
  },
  dict_mine_remove: (a) => {
    dictWords.typing = dictWords.typing.filter((p) => p.written !== a.word);
    dictWords.fixes = dictWords.fixes.filter((p) => p.written !== a.word);
    for (const l of ["spelling", "prioritise"] as const) dictWords[l] = dictWords[l].filter((w) => w !== a.word);
    return structuredClone(dictWords);
  },
  dict_mine_back: (a) => {
    for (const [s, line] of a.lines as [string, string][]) {
      const [written, rest] = line.split(" = ");
      if (s === "typing") dictWords.typing.push({ typed: rest, written, line });
      else if (s === "words") dictWords.fixes.push({ written, heard: rest, line });
      else if (!dictWords[s as "spelling" | "prioritise"].includes(line)) dictWords[s as "spelling" | "prioritise"].push(line);
    }
    return structuredClone(dictWords);
  },
  spell_other: (a) => (a.words as string[]).filter((w) => ["saudade", "obrigado", "amanhã", "trabalho"].includes(w.toLowerCase())),
  spell_suggest: (a) => ({ dont: ["don't", "font"], wrold: ["world", "wold", "word"], xqzvw: [] } as Record<string, string[]>)[a.word.toLowerCase()] ?? null,
  dict_spell_add: (a) => { const w = oneWord(a.word); if (!dictWords.spelling.includes(w)) dictWords.spelling.push(w); return { ...dictWords }; },
  dict_learn: (a) => {
    const f = dictWords.fixes.find((x) => x.written === a.written);
    if (f) { f.heard += "|" + a.heard.toLowerCase(); f.line = `${f.written} = ${f.heard}`; }
    else dictWords.fixes.push({ written: a.written, heard: a.heard.toLowerCase(), line: `${a.written} = ${a.heard.toLowerCase()}` });
    return dictWords;
  },
  walls_list: () => [...Array.from({ length: 9 }, (_, k) => ({ ...clip("Wallpapers", `Wall ${k + 1}`, "", `${picture(k + 3, 1600, 1000, 1)}`, 900, k), key: `w${String(k).padStart(15, "0")}`, path: picture(k + 3, 1600, 1000, 1), thumb: picture(k + 3, 1600, 1000, 1) })), { ...clip("Wallpaper Engine", "In the cloud", "", "", 900, 9), key: "w000000000000009", path: "C:/Pictures/cloud.jpg", thumb: "", cloud: true }, { ...clip("Wallpapers", "Moving rain", "", "", 900, 10), key: "w000000000000010", path: "C:/Pictures/rain.mp4", thumb: "" }],
  wall_save: () => "/wall/broken-slab-d.webp",
  // "mock.new": somebody who never opened the app, for the first-time setup.
  settings_get: () => withTown(),
  online_doing: () => "Searches the web",
  online_so_far: () => onlineSoFar(),
  online_stop: () => { onlineRun++; },
  weather: () => { const town = townOf(withTown()); return town ? { temp: 7.4, max: 9.1, min: 2.3, code: 2, town } : null; },
  settings_set: (a) => { if (a.key === "weather_town") paper.town(townOf(withTown()), a.value); mockSettings = { ...mockSettings, [a.key]: a.value }; return withTown(); },
  page_error: (a) => { ((window as any).pageErrors ??= []).push(a); return null; }, page_here: (a) => { document.documentElement.dataset.here = a.page; return null; },
  window_show: () => null, window_text: () => null,
  window_seen: async () => { const says = () => localStorage.getItem("mock.unseen"); while (says() === "late") await new Promise((r) => setTimeout(r, 50)); return says() !== "1"; }, window_rest: (a) => { ((window as any).rested ??= []).push(a.on); return null; }, // "mock.unseen": 1 = the window lies behind another one, "late" = no answer until it says something else
  window_glass: (a) => a.on && !!globalThis.localStorage?.getItem("mock.mica"),
  dictation_recording: () => false,
  apps_list: () => (appCase() === "none" ? [] : appCase() === "many" ? Array.from({ length: 400 }, (_, i) => ({ ...mockApps[i % mockApps.length], id: `many:${i}`, name: `${mockApps[i % mockApps.length].name} ${i}` })) : mockApps.filter((a) => !(a as A).out).sort((a, b) => a.name.localeCompare(b.name))),
  free_games: () => (appCase() === "none" ? [] : [
    ...[["Moss Harbor", 6, 150], ["The Quiet Lighthouse", 0, 30]].map(([title, n, hue]) => ({ title, until: D(n as number), kind: "", url: "https://store.epicgames.com/en-US/free-games", pic: freePic(hue as number) })),
    ...["Silver Arena,Shooter", "Paper Sails,Courses", "Iron Lantern Online: The Long Road Home Through the North,RPG", "Ninth Floor,Card Game", "Skyhook,Racing", "Old Salt,", "Red Kite,Strategy"].map((x, i) => { const [title, kind] = x.split(","); return { title, until: "", kind, url: `https://www.freetogame.com/open/${i}`, pic: i === 5 ? "" : freePic(200 + i * 40) }; }),
  ]),
  apps_used: () => ({ since: appCase() === "none" ? "" : D(-9), apps: appCase() === "none" ? {} : Object.fromEntries((Object.entries({
    "Kart Night": [96_300, 2400, 1], "Valley Farm": [431_000, 12_600, 0], "Sky Boat": [1_204_000, 0, 12], Meadowfall: [7300, 0, 400], "Notes for Trips": [21_200, 14_000, 0], Discord: [62_000, 41_000, 0],
    "Studio One of the very long names, Community Edition 2026 with extras": [38_800, 9000, 3], Paint: [2900, 0, 8], Steam: [5100, 5100, 1], "Everything 1.4.1.1032 (x64)": [40, 0, 5], "Life OS": [94_000, 52_000, 0],
  }) as [string, number[]][]).flatMap(([name, [secs, week, ago]]) => mockApps.filter((a) => a.name === name).map((a) => [a.id, { secs, week, last: D(-ago) }]))) }),
  apps_measure: () => pause(600, () => ({ "m64:Notes for Trips": 412e6 })),
  app_icons: (a) => pause(250, () => Object.fromEntries(a.ids.map((id: string) => [id, mockIcon(id.replace(/^((run|start):)?(\w+:)?/, ""))]))),
  apps_mark: (a) => {
    const name = mockApps.find((x) => x.id === a.id)?.name, now = ({ game: { game: true }, "not-game": { game: false }, hide: { hidden: true }, show: { hidden: false }, back: { out: false }, out: { out: true } } as Record<string, A>)[a.what];
    if (!name || !now) throw "It is not installed any more.";
    mockApps = mockApps.map((x) => (x.name === name ? { ...x, ...now } : x));
  },
  apps_folders: () => gameFolders,
  apps_folder_add: () => (gameFolders = [...gameFolders, { path: `E:\\More Games ${gameFolders.length}`, mine: true }]),
  apps_folder_remove: (a) => (gameFolders = gameFolders.filter((f) => f.path !== a.path)),
  app_open: () => null,
  // A Store app is gone when the answer comes. Another one only opens its uninstaller.
  app_uninstall: (a) => !a.id.startsWith("s:") ? null : pause(1500, () => {
    if (appCase() === "keep") return Promise.reject("It is a part of Windows, and Windows keeps it.");
    mockApps = mockApps.filter((x) => x.id !== a.id);
  }),
  apps_settings: () => null,
  playtime_list: () => (appCase() === "none" ? [] : [["Valley Farm", 12_600, 431_000, 0], ["Kart Night", 2400, 96_300, -1], ["Tom Clancy's Very Long Game Name: The Complete Definitive Edition", 0, 7300, -40], ["Tiles", 0, 90, -400]].map(([game, week, total, ago]) => ({ game, week, total, last: D(ago as number), ...(game !== "Kart Night" && { days: [0, 0.1, 0, 0.25, 0, 0.65, 0].map((x) => Math.round(x * (week as number))) }) }))),
  updates_last: () => (appCase() === "missing" ? { ...mockUpdates, missing: true, items: [] } : mockUpdates),
  updates_check: () => pause(700, () => appCase() === "missing" ? { ...mockUpdates, missing: true, items: [] } : (mockUpdates = { ...mockUpdates, at: Date.now(), items: appCase() === "none" ? [] : mockUpdates.items.filter((i) => i.ok !== true) })),
  updates_run: (a) => pause(900, () => (mockUpdates = { ...mockUpdates, items: mockUpdates.items.map((i) => (i.id === a.id ? { ...i, ok: true, result: `Updated to ${i.available}` } : i)) })),
  updates_hold: (a) => (mockUpdates = { ...mockUpdates, items: mockUpdates.items.map((i) => (i.id === a.id ? { ...i, held: a.on, ok: null, result: "" } : i)) }),
  capture_state: () => {
    const s = { shot: false, clip: false, record: false, shot_key: "F7", clip_key: "F8", record_key: "F9", seconds: 30, height: 1080, fps: 30, rate: 100, record_height: 1080, record_fps: 30, record_rate: 100, shot_height: 0, shot_kind: "png", clip_when: "game", ...((mockSettings as Record<string, any>).capture ?? {}) };
    return { settings: s, keys: ["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "Print Screen", "Pause", "Scroll Lock", "Insert"], running: true, ffmpeg: true, folders: captureFolders, cost: s.seconds === 120 ? [310, 120] : [250, 30], weight: [Math.round(s.seconds * s.rate / 103), Math.round(58 * s.record_rate / 100)],
      state: { taken: s.clip_key === "F10" ? ["F10"] : [], buffer: !s.clip ? "off" : s.clip_when === "game" ? "waiting" : "on", recording: null, problem: "", cpu: s.clip && s.clip_when === "always" ? 0.5 : null, mb: s.clip && s.clip_when === "always" ? 250 : null, last: { path: gaming.clips[2]?.path ?? "", kind: "clip", at: 1 } } };
  },
  capture_folder: (a) => { const l = captureFolders[a.kind as "shots"]; l.unshift({ path: `Mine\\New ${a.kind} ${l.length}`, own: true }); return true; },
  capture_folder_drop: (a) => { const l = captureFolders[a.kind as "shots"]; l.splice(l.findIndex((f) => f.path === a.path), 1); },
  capture_last: () => 0,
  clip_to_open: () => { const p = localStorage.getItem("mock.clip"); localStorage.removeItem("mock.clip"); return p; }, // the file a press on the pill asks for, given once
  pill_say: () => false,
  pill_unsay: () => false,
  pill_page: () => { const p = localStorage.getItem("mock.page") ?? ""; localStorage.removeItem("mock.page"); return p; }, // the page a press on the pill asks for, given once
  pill_said: () => {
    const ago = (min: number) => Date.now() - min * 60_000;
    const large = localStorage.getItem("mock.large"); // a reminder that falls due while Life OS is in front: its title
    localStorage.removeItem("mock.large");
    return [
      ...(large ? [{ topic: "habits", kind: "todo", title: large, line: "Read, Walk, Water", page: "/overview/habits", at: ago(0), shown: true, here: true }] : []),
      { topic: "event 1", kind: "event", title: "Dentist", line: `at ${new Date(ago(15)).toTimeString().slice(0, 5)}`, page: "/", at: ago(25), shown: true },
      { topic: "phone", kind: "phone", title: "3 photos from your phone", line: "", page: "/photos", at: ago(70), shown: true },
      { topic: "focus", kind: "timer", title: "Focus done", line: "25 minutes", page: "/plan/focus", at: ago(24 * 60), shown: true },
    ];
  },
  capture_open: () => null,
  startup_list: () => { if (appCase() === "copy") throw "Another app started Life OS, so it cannot see what starts with Windows. Quit Life OS from the icon near the clock and start it from Explorer, or sign in again."; return appCase() === "none" ? [] : appCase() === "many" ? [...startup.filter((e) => !e.app), ...Array.from({ length: 400 }, (_, i) => startup.filter((e) => e.app === mockApps[i % mockApps.length].id).map((e) => ({ ...e, id: `${e.id}:${i}`, key: `${e.key}:${i}`, app: `many:${i}`, name: `${e.name} ${i}` }))).flat()] : startup; },
  startup_set: (a) => { // a new app gets an entry, and with it another id
    if (!startup.some((e) => e.id === a.id)) throw "That entry is gone";
    if (a.id === "svc:Google" && !a.on) return pause(600, () => null).then(() => { throw "Windows did not get a yes, so nothing changed."; });
    return startupDo(a.id, (rows) => rows.map((e) => (e.id === a.id ? { ...e, on: a.on, ...(e.place === "none" ? { id: `run:${e.name}`, place: "user" } : {}) } : e)));
  },
  startup_take_out: (a) => startupDo(a.id, (rows) => rows.filter((e) => e.id !== a.id)),
  startup_undo: (a) => { if (startupWas?.id !== a.id) throw "There is nothing to take back"; startup = startupWas!.rows; startupWas = null; return startup; },
  activity_now: (a) => pause(40, () => null).then(() => pcNow.now(!!a?.rest)),
  activity_end: (a) => pause(300, () => pcNow.end(a.key)),
  activity_pulse: () => pause(40, () => pcNow.pulse()),
  activity_quit: () => null,
  activity_close: (a) => pcNow.close(a.key),
  activity_force: (a) => pcNow.force(a.key),
  storage_state: (a) => pause(30, () => null).then(() => pcDisk.state(a.disk ?? null)),
  storage_open: (a) => pause(30, () => null).then(() => pcDisk.open(a.disk, a.at)),
  storage_look: (a) => pcDisk.look(a.disk, a.alone),
  storage_stop: (a) => pcDisk.stop(a.disk),
  storage_ask: (a) => pause(250, () => null).then(() => pcDisk.ask(a.path)),
  storage_bin: (a) => pause(900, () => null).then(() => pcDisk.bin(a.path, a.ask)),
  storage_show: () => null,
  focus_beats: () => music.beats({}),
  music_lists: () => music.lists({}),
  music_start_add: (a) => music.startAdd(a),
  music_start_picture: (a) => music.startPicture(a),
  music_rename: (a) => music.rename(a),
  music_move: (a) => music.move(a),
  music_remove: (a) => { const { name, back } = music.remove(a); return keep("media/music.md", name, back); },
  music_open: (a) => music.open(a),
  music_folders: () => music.folders({}),
  music_folder_add: (a) => music.folderAdd(a),
  music_folder_remove: (a) => music.folderRemove(a),
  music_songs: async () => { const s = await music.songs({}); return { ...s, albums: s.albums.map((x: A) => ({ ...x, songs: x.songs.map((y: A) => (songNames[y.path] ? { ...y, title: songNames[y.path], was: y.title } : y)) })) }; },
  music_song_name: (a) => { if (a.name.trim()) songNames[a.song] = a.name.trim(); else delete songNames[a.song]; },
  music_now: () => music.now({}),
  music_now_stop: () => music.stop({}),
  music_now_cover: (a) => music.cover(a),
  music_now_do: (a) => music.press(a),
  music_playlists: (a) => music.playlists(a),
  music_playlist_make: (a) => music.listMake(a),
  music_playlist_add: (a) => music.listAdd(a),
  music_playlist_out: (a) => music.listOut(a),
  music_playlist_rename: (a) => music.listRename(a),
  music_playlist_move: (a) => music.listMove(a),
  music_playlist_take: (a) => { const { name, back } = music.listTake(a); return keep("media/playlists/list.md", name, back); },
  music_playlist_delete: (a) => { const { name, back } = music.listDelete(a); return keep("media/playlists/list.md", name, back); },
  music_import: (a) => music.bring(a),
  music_link_look: (a) => music.look(a),
  music_spotify_file: (a) => music.spotify(a),
  music_ideas: (a) => music.ideas(a),
  music_lyrics: (a) => music.words(a),

  money_plan: () => moneyPlan,
  money_plan_add: (a) => {
    const k = a.section.toLowerCase();
    moneyPlan[k].push(pl(planFields(k, a.line)));
  },
  money_plan_edit: (a) => { const r = planRow(a); if (r) Object.assign(r[1], planFields(r[0], a.text)); },
  money_plan_remove: (a) => { const r = planRow(a); return r ? cut("money/money.md", moneyPlan[r[0]] as A[], a) : ""; },
  money_all: () => moneyMonths().flatMap(month),
  money_remove: (a) => cut(`money/${a.month}.md`, month(a.month), a),
  money_edit: (a) => { const l = month(a.month), t = l.find((x) => x.line === a.line); if (!t?.cash) throw "Only a payment in cash can be changed"; Object.assign(t, { date: a.to.date, amount: a.to.amount, desc: a.to.desc }); },
  money_import: (a) => {
    const by = Map.groupBy(a.lines as A[], (l) => l.date.slice(0, 7)), known = moneyMonths();
    if (a.lines.some((l: A) => !l.amount || !l.desc.trim())) throw "A line has no amount or no name";
    for (const m of by.keys()) { if (!known.includes(m)) txs[m] = []; if (month(m).length !== (a.seen[m] ?? 0)) throw "Your lines changed since this list was made. Look at it again, then save."; }
    for (const [m, l] of by) { moneyRead.add(m); month(m).push(...l.map((x) => tx(x.date, x.amount, x.desc, x.cat || (/NORTH FUND/.test(x.desc) ? "Passed on" : ""), x.cash ? { cash: true } : {}))); }
    return a.lines.length;
  },
  // localStorage mock.money = "came": a list with two payments lies in Downloads
  money_waiting: () => ({ files: moneyCase() === "came" && !("came" in bankLooks) ? [{ id: "came", name: "TransHist.csv" }] : [], looks: bankLooks, first: false }),
  money_waiting_read: () => btoa([`${mm(0)}-01`, `${mm(0)}-02`].map((d, i) => `${d.split("-").reverse().join("/")},${["TRAMLINE TRAVEL", "BASKETTO STORES"][i]},-${i + 3}.75`).join("\r\n")),
  money_waiting_said: (a) => { Object.assign(bankLooks, a.looks); },
  money_accounts: () => balances(),
  money_more: () => ({ sheet: moneyCase() === "nosheet" ? null : sheet, note: moneyCase() === "nosheet" ? "There is no Cashflow.xlsx in your Money folder." : "", pay: "Job", travel: "Transport", year: moneyYear() }),
  money_papers: () => (moneyCase() === "none" ? [] : bankPapers.map((p) => ({ ...p }))),
  money_paper_keep: (a) => { const id = `kept${bankPapers.length}`; if (!bankPapers.some((p) => p.name === a.name)) bankPapers.push({ id, name: a.name, kept: true }); return bankPapers.find((p) => p.name === a.name)!.id; },
  money_papers_told: (a) => { for (const p of bankPapers) if (a.facts[p.id]) p.fact = a.facts[p.id]; },
  money_paper_read: () => bankCsv(),
  money_paper_pages: () => 2,
  money_paper_page: (a) => bankPage(a.page, a.width),
  money_paper_drop: (a) => { const at = bankPapers.findIndex((p) => p.id === a.id); if (at < 0 || !bankPapers[at].kept) throw "This file lies in your Money folder, so Life OS leaves it there."; const [gone] = bankPapers.splice(at, 1); return keep(`money/statements/${gone.name}`, gone.name, () => bankPapers.splice(at, 0, gone)); },
  money_back_set: (a) => { moneyPlan.back = [...moneyPlan.back.filter((b: A) => b.name !== a.name), pl({ name: a.name, what: a.what, date: a.date })]; },
  money_balance_set: (a) => {
    const acc = balances().find((x) => x.name === a.name)!;
    const month = a.month.slice(0, 7);
    acc.months = [...acc.months.filter((m) => m.month !== month), { month, ...(a.month.length > 7 ? { day: a.month } : {}), amount: a.amount }].sort((x, y) => x.month.localeCompare(y.month));
  },
  money_balance_drop: (a) => { const acc = balances().find((x) => x.name === a.name)!; acc.months = acc.months.filter((m) => m.month !== a.month); return ""; },
  money_account_words: (a) => { balances().find((x) => x.name === a.name)!.words = a.words; },
  money_account_add: (a) => { // cleans and refuses as the Rust does
    const name = a.name.trim().replace(/^#+/, "").split(/\s+/).filter(Boolean).join(" ").replaceAll(" · ", " - "), l = balances();
    if (!name) throw "Add a name and an amount";
    if (l.some((x) => x.name.toLowerCase() === name.toLowerCase())) throw `There is a balance with the name ${name} already.`;
    l.push({ name, saver: true, words: [], months: [{ month: a.day.slice(0, 7), day: a.day, amount: a.amount }] });
  },
  money_account_rename: (a) => { const x = balances().find((x) => x.name === a.name)!; Object.assign(x, { name: a.to, saver: true, words: x.words?.length ? x.words : [a.name] }); },
  money_account_drop: (a) => { const l = balances(), at = l.findIndex((x) => x.name === a.name), [gone] = l.splice(at, 1); return keep("money/accounts.md", a.name, () => l.splice(at, 0, gone)); },
  money_twice_set: (a) => { twiceSaid = a.once; for (const t of moneyMonths().flatMap(month)) if (t.maybe) { delete t.maybe; if (a.once) t.twice = true; } },
  money_set_cat: (a) => { // like the Rust: this line, every line with these words, or a whole kind
    const t = byLine(month(a.month), a), all = moneyMonths().flatMap(month); if (!t) throw "The file changed. Reload and try again.";
    const plain = (c: string) => c.replace(/^Refund: /, ""), put = (x: A, own: boolean) => {
      const said = /^(refund|income): (.+)$/i.exec(a.cat);
      if (said) { Object.assign(x, { cat: said[1].toLowerCase() === "refund" ? a.cat : said[2], guess: false, own }); return; }
      if (a.cat === "Pay or travel") { Object.assign(x, x.amount > 0 ? { cat: Number(x.date.slice(8)) < 4 ? "Job" : "Refund: Transport", guess: true, own } : { cat: "", own }); return; }
      const c = a.cat === "Own account" ? "Transfers" : a.cat, inn = x.amount > 0 && ![...sheet.sources, "Savings", "Transfers", "Passed on", "Savings interest"].includes(c);
      Object.assign(x, { cat: inn ? `Refund: ${c}` : c, guess: false, own });
    };
    if (!a.pattern) put(t, true);
    else if (a.pattern.startsWith("kind: ")) all.filter((x) => plain(x.cat) === a.pattern.slice(6)).forEach((x) => put(x, false));
    else all.filter((x) => !x.own && x.amount > 0 === t.amount > 0 && x.desc.toLowerCase().includes(a.pattern.toLowerCase())).concat(t).forEach((x) => put(x, false));
  },

  plan_todos: () => todos,
  plan_item_add: (a) => {
    const it = item(a.text, false, a.date || null);
    itemsOf(a.file)?.push(it);
  },
  plan_item_set: (a) => { project(a.file, true); const it = sameLine(allItems(), a); if (a.date && !/^\d{4}-\d{2}-\d{2}$/.test(a.date)) throw `Bad date: ${a.date}`; Object.assign(it, { text: a.text, date: a.date || null, raw: `- [${it.done ? "x" : " "}] ${a.text}` }); },
  plan_item_treat: (a) => { project(a.file, true); const it = sameLine(allItems(), a); it.treat = String(a.treat).split(/\s+/).filter(Boolean).join(" ") || null; it.raw = `- [${it.done ? "x" : " "}] ${it.text}${it.treat ? ` · treat: ${it.treat}` : ""}`; },
  plan_item_done: (a) => { project(a.file, true); const it = sameLine(allItems(), a); it.done = a.done; it.raw = `- [${a.done ? "x" : " "}] ${it.text}`; const l = (dayLog[D(0)] ??= { cooked: [] }), rest = (l.done ?? []).filter((t) => t !== it.text); l.done = a.done ? [...rest, it.text] : rest; },
  plan_item_remove: (a) => { project(a.file, true); sameLine(allItems(), a); for (const l of [todos, ...Object.values(entries).flat().map((e) => e.items)]) if (byLine(l, a)) return cut(a.file, l, a); return ""; },
  plan_habits: () => habits,
  plan_habit_add: (a) => { if (habits.some((h) => h.toLowerCase() === a.name.toLowerCase())) throw `${a.name} is already a habit`; habits.push(a.name); },
  plan_habit_remove: (a) => { const i = habits.indexOf(a.name); if (i < 0) return ""; habits.splice(i, 1); return keep("habits.md", a.name, () => habits.splice(i, 0, a.name)); },
  plan_habit_rename: (a) => { const i = habits.indexOf(a.old); if (i < 0) throw `${a.old} is not in the list any more`; habits[i] = a.new; for (const d in ticks) ticks[d] = ticks[d].map((n) => (n === a.old ? a.new : n)); },
  plan_habit_move: (a) => { const i = habits.indexOf(a.name); if (i < 0) throw `${a.name} is not in the list any more`; habits.splice(i, 1); const to = a.before ? habits.indexOf(a.before) : habits.length; habits.splice(to < 0 ? habits.length : to, 0, a.name); },
  plan_habit_ticks: (a) => Object.fromEntries(Object.entries(ticks).filter(([d]) => d >= a.from && d <= a.to)),
  plan_habit_set: (a) => { const l = (ticks[a.date] ??= []); ticks[a.date] = a.done ? [...new Set([...l, a.name])] : l.filter((n) => n !== a.name); },
  plan_focus: () => focus.map((s) => ({ ...s })),
  plan_focus_edit: (a) => { const s = focus.find((x) => x.date === a.date && x.time === a.time); if (!s) throw "That session is gone. Look again."; s.minutes = a.minutes; s.what = a.what; },
  plan_focus_remove: (a) => { const i = focus.findIndex((x) => x.date === a.date && x.time === a.time); if (i < 0) throw "That session is gone. Look again."; const [s] = focus.splice(i, 1); return keep("focus.md", `${s.minutes}m`, () => focus.splice(i, 0, s)); },
  plan_focus_log: (a) => { focus.push({ date: a.date, time: a.time, minutes: a.minutes, what: a.what }); },
  plan_year: (a) => ({ ...(years[a.year] ?? { word: "", note: "" }), mtime: 1 }),
  plan_year_save: (a) => { years[a.year] = { word: a.word, note: a.note }; return 1; },

  media_list: (a) => shelves[a.file].filter((e) => e.tag !== "book"),
  media_add: (a) => { shelves[a.file].push(media(PLAN[a.file], a.title, a.tag)); },
  media_hours: (a) => { const e = shelves[a.file].find((x) => x.line === a.line); if (!e) throw "That line is gone. Reload."; e.hours = a.hours; },
  media_remove: (a) => cut(a.file, shelves[a.file], a),
  media_tidy: (a) => {
    let n = 0;
    for (const e of shelves[a.file]) {
      if (e.section === PLAN[a.file]) continue;
      n++;
      const h = history[KIND[a.file]];
      if (e.date) { if (!h.some((x) => x.title === e.title)) h.push(hist(e.title, e.tag === "show" ? "series" : e.tag, e.rating, e.date)); e.section = ""; } else e.section = PLAN[a.file];
    }
    shelves[a.file] = shelves[a.file].filter((e) => e.section);
    return n;
  },
  media_done: (a) => { const e = byLine(shelves[a.file], a); if (e) { history[KIND[a.file]].push(hist(e.title, e.tag === "show" ? "series" : e.tag, 0, a.date)); drop(shelves[a.file], a); } return { e, title: e?.title }; },
  media_undone: (a) => { const h = history[KIND[a.file]], at = h.findLastIndex((x) => x.title === a.ticked.title); if (at >= 0) h.splice(at, 1); if (a.ticked.e) shelves[a.file].push(a.ticked.e); },

  history_list: (a) => history[a.kind].filter((e) => e.tag !== "book"),
  history_add: (a) => { history[a.kind].push(hist(a.title, a.tag, a.rating, a.date || null, a.note)); },
  history_edit: (a) => { const e = byLine(history[a.kind], a); if (e) Object.assign(e, { title: a.title, tag: a.tag, date: a.date || null, note: a.note }); },
  history_rate: (a) => { const e = byLine(history[a.kind], a); if (e) e.rating = a.rating; },
  history_remove: (a) => cut(`history/${a.kind}.md`, history[a.kind], a),

  library_scan: ({ part }) => ({ ...library, ...(part === "read" ? { movies: [], youtube: [], series: [], anime: [] } : part === "watch" ? { manga: [], comics: [] } : {}) }),
  library_pages: (a) => /Paper Tower/.test(a.path) ? Array.from({ length: 9 }, (_, i) => `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="800" height="${2400 + i * 200}"><rect width="100%" height="100%" fill="hsl(${i * 40} 45% 72%)"/><text x="60" y="200" font-size="150">Page ${i + 1}</text></svg>`)}`) : [1, 2].map((n) => `${a.path}/${n}.png`),
  show_kind: (a) => {
    const [from, to] = a.anime ? [library.series, library.anime] : [library.anime, library.series], i = from.findIndex((g) => g.name === a.name);
    if (i < 0) throw "That show is not in its folder any more";
    to.push(...from.splice(i, 1));
  },
  games_installed: async () => {
    await wait(500);
    if (appCase() === "none") return [];
    const game = (name: string, source: string, id: string) => ({ name, source, shop: ["steam", "epic", "riot"].includes(source) ? source : source === "ubisoft" ? null : "", id, art: null, icon: null, wide: name === "Valley Farm" ? drawn(31, 1920, 620, name) : null, size: mockApps.find((a) => a.name === name)?.size ?? 0, app: `${source}:${name}`, played: name });
    return [game("Hades II", "steam", "1145350"), game("Hollow Knight: Silksong", "steam", "1030300"), game("Fortnite", "epic", "fn:4fe7:Fortnite"), game("Snow Siege", "ubisoft", "ubisoft:635"), ...mockApps.filter((a) => a.game && !a.hidden).map((a) => ({ ...game(a.name, a.from, a.id), app: a.id }))];
  },
  games_launch: async () => { await wait(200); },
  games_store: async () => { await wait(200); return appCase() !== "none"; },
  bin_list: () => ownBin(),
  bin_windows: (a) => pause(60, () => null).then(() => pcBin.windows(a.seen)),
  bin_private: () => { openFirst(); return pcBin.secret(); },
  bin_peek: (a) => pause(120, () => null).then(() => pcBin.peek(a.key, vault.open, lifeBin)),
  bin_back: (a) => pcBin.back(a.keys, vault.open, lifeBin),
  bin_empty: async () => { await wait(900); if (pcBin.empty()) for (const b of binned.splice(0)) delete putBack[b.kept]; const w = pcBin.windows(""); return { left: w.things!.length + w.shut + w.odd + binned.length, failed: w.failed }; },
  // The X, as closing.rs does it: the page saves first, then says go or stay. What it said stands on the document.
  "plugin:window|close": () => { delete document.documentElement.dataset.closing; getCurrentWindow().emit("closing", ++closings); },
  window_closing: (a) => { if (a.turn === closings) document.documentElement.dataset.closing = a.go ? "go" : "stay"; },
  typed_left: () => localStorage.getItem("mock.typed") ?? "",
  typed_keep: (a) => { if (a.words) localStorage.setItem("mock.typed", a.words); else localStorage.removeItem("mock.typed"); },
  bin_restore_many: async (a) => { await wait(200); let stay = 0; for (const kept of a.kept) { const i = binned.findIndex((b) => b.kept === kept); if (i < 0) { stay++; continue; } binned.splice(i, 1); putBack[kept]?.(); delete putBack[kept]; } return stay; },
  bin_restore: async (a) => { await wait(200); const i = binned.findIndex((b) => b.kept === a.kept); if (i < 0) throw "That file is not in the bin any more"; const [b] = binned.splice(i, 1); putBack[a.kept]?.(); delete putBack[a.kept]; return `${b.from}\\${b.name}`; },
  youtube_delete: async (a) => { await wait(400); const old = library.youtube; library.youtube = old.filter((e) => e.path !== a.path); return [keepFile("video.mp4", "02_Files/Media/YouTube", () => (library.youtube = old))]; }, // both mock files share a path, so both go
  convert_start: () => {},
  convert_cancel: () => {},
  channels_list: () => ({ ...tubes, sources: tubes.sources.map((s) => ({ ...s })) }),
  channels_now: () => ({ note: "", id: tubes.live ? tubes.live : "", link: false, title: "", pct: tubes.live ? (Date.now() / 200) % 100 : 0, speed: "2.5MiB/s", eta: "01:20", stamp: tubes.stamp }),
  channels_check: async () => { await wait(500); tubes.checked = Math.floor(Date.now() / 1000); tubes.stamp++; },
  channels_here: (a) => { tubes.here = a.on; tubes.stamp++; },
  channels_look: async (a) => {
    await wait(700);
    if (/nothing/.test(a.link)) throw "yt-dlp did not find that channel or playlist.";
    const list = /list=/.test(a.link), id = list ? new URL(a.link).searchParams.get("list")! : "UC" + a.link.replace(/\W/g, "").slice(-22).padStart(22, "x");
    return { id, kind: list ? "playlist" : "channel", name: list ? "Piano from zero" : "New Channel", count: 24, size: /big/i.test(a.link) ? 61e9 : 3.4e9, room: tubes.room, had: tubes.sources.some((s) => s.id === id) };
  },
  channels_add: (a) => { const list = a.id.startsWith("PL"); tubes.sources.push(tubeSource(a.id, list ? "playlist" : "channel", list ? "Piano from zero" : "New Channel", list ? 24 : 0, "wait")); tubes.stamp++; },
  channels_set: (a) => { const s = tubes.sources.find((s) => s.id === a.id)!; Object.assign(s, { first: a.first ?? s.first, most: a.most ?? s.most }); },
  channels_get: (a) => { for (const v of vids(a.id)) v.state = "wait"; tubes.stamp++; },
  channels_all: (a) => { for (const v of tubes.sources.find((s) => s.id === a.id)!.videos) if (v.state !== "here") v.state = "wait"; tubes.stamp++; },
  channels_stop: (a) => { for (const v of [...vids(a.id), ...(tubes.sources.find((s) => s.id === a.id)?.videos ?? [])]) if (v.state === "wait") v.state = "gone"; tubes.live = ""; tubes.stamp++; },
  channels_drop: (a) => { tubes.others = tubes.others.filter((v) => v.id !== a.id); for (const v of vids(a.id)) Object.assign(v, { state: "gone", path: "", size: 0, leaves: 0 }); tubes.stamp++; },
  channels_keep: async (a) => { await wait(400); for (const v of vids(a.id)) Object.assign(v, { mark: "kept", leaves: 0 }); tubes.stamp++; },
  channels_remove: (a) => { const i = tubes.sources.findIndex((s) => s.id === a.id), [s] = tubes.sources.splice(i, 1), old = tubes.others; tubes.others = [...old, ...s.videos.filter((v) => v.state === "here")]; return keepFile(s.name, "01_Personal/Life OS/media", () => { tubes.sources.splice(i, 0, s); tubes.others = old; }); },
  yt_start: () => {},
  yt_cancel: () => {},
  yt_forget: () => {},
  yt_status: () => ({ busy: false, current: "", title: "", pct: 0, speed: "", eta: "", queued: [], failed: [], done: [] }),
  convert_status: () => ({ busy: false, current: "", pct: 0, queued: [], failed: [], done: [] }),
  clips_scan: async (a) => { await wait(1200); return [...gaming[a.kind]]; }, // the real scan takes a second or two
  media_rename: (a) => renameMock(a.kind, a.path, a.name),
  media_copy: () => "Copied",
  media_copy_many: () => null,
  // The finished picture is the body, the place of the original comes in the headers.
  media_cut: (a) => {
    const from = decodeURIComponent(heads.path ?? ""), over = heads.over === "1", kind = heads.kind, list: A[] = kind === "photos" ? album.library : gaming[kind], at = list.findIndex((x) => x.path === from), c = list[at];
    if (!c) throw "That file is not there any more";
    if (/\.(mp4|m4v|mov|webm|mkv|avi|ogv|gif)$/i.test(from)) throw "Only a photo can be edited.";
    const b = Object.values(a) as number[], png = b[0] === 0x89, src = `data:image/${png ? "png" : "jpeg"};base64,${btoa(b.map((x) => String.fromCharCode(x)).join(""))}`;
    if (over) { // its place, its name and its day: only what is in it is another one
      const kept = `cut-${Date.now()}`, now = { ...c, key: `f${kept.slice(-15).padStart(15, "0")}`, thumb: src, size: b.length };
      edits[kept] = c; list[at] = now;
      return { ...now, game: "", kept };
    }
    const stem = `${c.name.replace(/ \(edited\)$/, "")} (edited)`, dir = from.slice(0, from.lastIndexOf("/") + 1), ext = png ? ".png" : ".jpg";
    let name = stem; for (let n = 2; list.some((x) => x.path === `${dir}${name}${ext}`); n++) name = `${stem} (${n})`;
    const made = { ...c, name, path: `${dir}${name}${ext}`, key: `e${String(list.length).padStart(15, "0")}`, thumb: src, size: b.length };
    list.splice(at, 0, made);
    return { ...made, game: "", kept: "" };
  },
  media_uncut: (a) => {
    const list: A[] = a.kind === "photos" ? album.library : gaming[a.kind], at = list.findIndex((x) => x.path === a.path), was = edits[a.kept];
    if (at < 0 || !was) throw "The photo before the edit is not in the bin any more.";
    delete edits[a.kept]; list[at] = was;
    return { ...was, game: "" };
  },
  clip_edit: async (a) => {
    const list = gaming.clips, at = list.findIndex((x) => x.path === a.path), c = list[at];
    if (!c) throw `Not a file in the library: ${a.path}`;
    if (a.want.to - a.want.from < 0.5) throw "Keep at least half a second.";
    for (clipPct = 0, clipStop = false; clipPct < 99; clipPct += 11) { await wait(150); if (clipStop) throw "Stopped"; }
    const stem = `${c.name.replace(/ \(edited\)(?: \(\d+\))?$/, "")} (edited)`, dir = a.path.slice(0, a.path.lastIndexOf("/") + 1);
    let name = stem; for (let n = 2; list.some((x) => x.path.startsWith(`${dir}${name}.mp4`)); n++) name = `${stem} (${n})`;
    // No such file is there: the address ends in a mark, and the film is the one of the original.
    list.splice(at, 0, { ...c, name, path: `${a.path.split("#")[0]}#/${name}.mp4`, key: `c${String(list.length).padStart(15, "0")}`, size: Math.round(c.size / 2) });
    return list[at].path;
  },
  clip_edit_pct: () => clipPct,
  clip_edit_stop: () => { clipStop = true; },
  // Nothing leaves this browser. localStorage "mock.post": "app" has the ID, "on" is connected, "bad" fails on the way.
  post_state: () => ({ app: !!posts.how, on: ["on", "bad"].includes(posts.how), channel: posts.channel, job: posts.job && { ...posts.job } }),
  post_job: () => posts.job && { ...posts.job },
  post_app: (a) => { if (!a.id && !a.secret) { posts.how = ""; return; } if (!/^[\w.-]+\.apps\.googleusercontent\.com$/.test(a.id.trim())) throw "That is not a Client ID. Copy the whole one. It ends with .apps.googleusercontent.com."; if (!/^[\w.-]{10,200}$/.test(a.secret.trim())) throw "That is not a Client secret. Copy the whole one. It mostly starts with GOCSPX-."; posts.how = "app"; },
  post_connect: async () => { posts.leave = false; for (let n = 0; n < 10; n++) { await wait(150); if (posts.leave) throw "Stopped"; } posts.how = "on"; },
  post_connect_stop: () => { posts.leave = true; },
  post_off: () => { posts.how = "app"; posts.channel = ""; },
  post_start: (a) => {
    if (posts.job?.how === "going") throw "Another clip is on its way to YouTube. Wait until it is there.";
    const j: A = (posts.job = { path: a.post.path, title: a.post.title, how: "going", pct: 0, id: "", said: "" });
    const t = setInterval(() => { if (j.how !== "going") return clearInterval(t); j.pct = Math.min(99, j.pct + 7); if (j.pct > 50 && posts.how === "bad") Object.assign(j, { how: "failed", said: "YouTube takes no more videos today. Try again tomorrow." }); else if (j.pct === 99) { Object.assign(j, { how: "done", pct: 100, id: "made-up-id1" }); posts.channel = "My channel"; } }, 250);
  },
  post_stop: () => { if (posts.job?.how === "going") posts.job.how = "stopped"; },
  photos_scan: (a) => tellAlbum(albumNow(), a.mark),
  photos_cached: () => tellAlbum(albumNow()),
  photos_ready: (a) => { // in pieces, as photos.rs: all of it each time, and the page asked for ever
    if (a.first) readyLeft = { ...albumNow(), library: [...albumNow().library] };
    return readyLeft && { ...readyLeft, library: readyLeft.library.splice(0, 400) };
  },
  preview_shapes: (a) => a.keys.map(() => 0),
  // New photos from Google, that lie outside of OneDrive until they go in.
  review_state: () => ({ roll: takeout === "roll" ? 120 : 0, cloud: takeout === "roll" ? 12 : 0, roll_new: true, zips: reviewing.zips, bytes: reviewing.zips * 2_015_000_000, spent: 0, freed: 0, waiting: reviewing.waiting, have: 0, twice: 0, bad: 0,
    moving: reviewing.moving, moved: reviewing.moved, to_move: reviewing.to_move, came: reviewing.came.length > 0, stayed: "", broken: takeout === "broken" ? ["takeout-20260101T101010Z-1-017.zip"] : [], others: 0, kinds: [], going: reviewing.going, ...reviewing.step, why: reviewing.why }),
  review_start: () => {
    if (takeout === "room") { reviewing.why = "The disk is nearly full. Make 14 GB free, then go on."; return; }
    Object.assign(reviewing, { going: true, stop: false });
    (async () => {
      for (let i = 1; i <= 10 && !reviewing.stop; i++) { await wait(knob("mock.adding") || 250); reviewing.step = { zip: i, of: 10, done: i * 540, all: 5400 }; }
      reviewing.going = false;
      if (!reviewing.stop) { reviewing.zips = 0; reviewing.waiting += 40; handlers.review_add({}); }
    })();
  },
  review_stop: () => { reviewing.stop = true; },
  review_add: () => {
    Object.assign(reviewing, { moving: true, stop: false, moved: 0, to_move: reviewing.waiting });
    (async () => {
      const some = Math.max(1, Math.ceil(reviewing.to_move / 8));
      while (reviewing.waiting && !reviewing.stop) { await wait(knob("mock.adding") || 200); const n = Math.min(some, reviewing.waiting); bring(n); reviewing.waiting -= n; reviewing.moved += n; }
      reviewing.moving = false;
    })();
  },
  review_add_stop: () => { reviewing.stop = true; },
  review_add_back: () => { const gone = new Set(reviewing.came), n = album.library.length; album.library = album.library.filter((c) => !gone.has(c.path)); reviewing.waiting += n - album.library.length; reviewing.came = []; },
  review_came: () => reviewing.came.map(relIn),
  faces_strangers: () => ({ on: faces.state.on, looked: takeout ? Math.floor(album.library.length * 0.6) : 0, named: takeout ? 3 : 0, keys: takeout ? album.library.filter((c) => /IMG_/.test(c.path)).filter((_, k) => k % 3 === 0).map((c) => c.key) : [] }),
  // "Add photos": made-up files. In the name, "scan" has no sure date, "again" is in the library already, "held" is open in another
  // program, an .avi stays out, and the days go back from today. localStorage "mock.adding" = milliseconds for each file.
  photos_add_pick: () => ["IMG_7001.jpg", "IMG_7002.jpg", "IMG_7003 again.jpg", "IMG_7004.jpg", "scan one.jpg", "scan two.jpg", "IMG_7005 held.jpg", "MVI_7006.avi"].map((n) => `C:/Users/me/Camera/${n}`),
  photos_add_stop: () => { incoming.stop = true; },
  photos_add: async (a) => {
    if (a.secret) openFirst();
    const paths: string[] = a.paths.filter((p: string) => !/\.avi$/i.test(p)), others = a.paths.length - paths.length;
    const files: A[] = [], made: A[] = [], all = paths.length, list = () => (a.secret ? vault.items : album.library), rels: string[] = [];
    let same = 0, left = 0, both = 0;
    const had: string[] = []; // in the library already
    incoming.stop = false;
    for (const [i, p] of paths.entries()) {
      await emit("photos-add", { done: i, all });
      await wait(knob("mock.adding") || 60);
      if (incoming.stop) break;
      if (a.secret && !vault.open) { vault.items = [...made, ...vault.items]; incoming.cut = [files.length + same, all]; openFirst(); }
      const name = p.split("/").at(-1)!.replace(/\.\w+$/, "");
      const two = (a.secret ? album.library : vault.items).some((c) => c.name === name);
      if (/again/i.test(name) || list().some((c) => c.name === name)) { same++; if (a.secret && two) both++; const c = list().find((c) => c.name === name); if (c) had.push(relIn(c.path)); continue; }
      if (HELD.test(name)) { left++; continue; }
      if (two) both++;
      const day = D(-3 * i), c = { ...photo(day.slice(0, 7), name, 0), mtime: new Date(`${day}T12:00`).getTime(), key: `d${(++incoming.n).toString(16).padStart(15, "0")}`, thumb: `${PHOTOS}/2024/2024-03/IMG_0001.jpg` };
      const file = a.secret ? { ...c, path: c.path.replace("/Photos/", "/Photos/_private/") } : c;
      made.push(file); rels.push(relIn(c.path)); files.push({ path: file.path, day, sure: !/scan/i.test(name) });
    }
    const put = (l: A[]) => (a.secret ? (vault.items = l) : (album.library = l as typeof album.library));
    put([...made, ...list()].sort((x, y) => y.game.localeCompare(x.game)));
    const x = a.album ? (a.secret ? secretBy(a.album) : albumBy(a.album)) : undefined;
    const joins = x ? had.filter((r) => !x.items.includes(r)) : [];
    x?.items.push(...rels, ...joins);
    return { files, same, joined: joins.length, both: a.secret ? both : 0, left, why: left ? "Another program has it open" : "", others, kinds: others ? ["avi"] : [], links: 0, folders: 0, stopped: incoming.stop, undo: incoming.jobs.push({ made, twice: a.secret ? 0 : both, back: () => { put(list().filter((c) => !made.includes(c))); if (x) x.items = x.items.filter((r) => !joins.includes(r) && !made.some((c) => relIn(c.path) === r)); } }) };
  },
  photos_add_undo: (a) => { incoming.jobs[a.undo - 1].back(); incoming.jobs[a.undo - 1].twice = 0; },
  photos_add_heard: () => { openFirst(); incoming.cut = null; for (const j of incoming.jobs) j.twice = 0; },
  photos_day: ({ paths, day, back }) => {
    const files = paths.map((p: string) => {
      const c = album.library.find((x: A) => x.path === p || x.live?.path === p);
      if (!c) return null;
      const old = relIn(c.path), game = /\d{4}-\d\d(?=\/[^/]+$)/.exec(back)?.[0] ?? day.slice(0, 7);
      Object.assign(c, { game, mtime: new Date(`${day}T00:00`).getTime() + (c.mtime - new Date(c.mtime).setHours(0, 0, 0, 0)), path: c.path.replace(/\d{4}\/\d{4}-\d\d\/(?=[^/]+$)/, `${game.slice(0, 4)}/${game}/`) });
      for (const x of albums) x.items = x.items.map((r) => (r === old ? relIn(c.path) : r));
      return { path: c.path, day, sure: true };
    });
    album.library.sort((x: A, y: A) => y.game.localeCompare(x.game));
    return { files, why: files.includes(null) ? "One of them is not there any more" : "" };
  },
  media_game: (a) => { const c = gaming[a.kind].find((x: A) => x.path === a.path); if (!c) throw "That file is not there any more"; c.game = a.game; return { path: c.path, name: c.name, key: c.key, thumb: c.thumb, rel: "", target: "" }; },
  photos_add_date: ({ undo, paths, day }) => {
    const files = paths.map((p: string) => {
      const c = incoming.jobs[undo - 1].made.find((c) => c.path === p);
      if (!c) return null;
      const old = relIn(c.path), game = day.slice(0, 7);
      Object.assign(c, { game, mtime: new Date(`${day}T00:00`).getTime() + (c.mtime - new Date(c.mtime).setHours(0, 0, 0, 0)), path: c.path.replace(/\d{4}\/\d{4}-\d\d\/(?=[^/]+$)/, `${day.slice(0, 4)}/${game}/`) });
      for (const x of [...albums, ...vault.albums]) x.items = x.items.map((r) => (r === old ? relIn(c.path) : r));
      return { path: c.path, day, sure: true };
    });
    album.library.sort((x, y) => y.game.localeCompare(x.game));
    return { files, why: files.includes(null) ? "One of them is not there any more" : "" };
  },
  albums_list: () => albums.map((x) => ({ ...x, items: [...x.items] })).sort((a, b) => a.name.localeCompare(b.name)),
  album_add: (a) => { const x = albumBy(a.name) ?? albums[albums.push({ name: a.name, cover: "", items: [] }) - 1]; x.items.push(...a.rels.filter((r: string) => !x.items.includes(r))); },
  album_take: (a) => { const x = albumBy(a.name)!; x.items = x.items.filter((r) => !a.rels.includes(r)); if (a.rels.includes(x.cover)) x.cover = ""; },
  album_cover: (a) => { albumBy(a.name)!.cover = a.rel; },
  album_rename: (a) => { const x = albumBy(a.name)!; if (albumBy(a.to) && albumBy(a.to) !== x) throw "An album has that name already."; return (x.name = a.to); },
  album_delete: (a) => { const x = albumBy(a.name)!; albums = albums.filter((y) => y !== x); return keepFile(x.name, "01_Personal/Life OS/photos/albums", () => albums.push(x)); },
  photos_recycle: (a) => {
    const two = doubles.loose().filter((i) => a.paths.includes(i.path)); if (two.length) { for (const i of two) doubles.gone.add(i.key); return two.map((i) => keepFile("photo", "02_Files/Pictures/Photos", () => doubles.gone.delete(i.key))); }
    const old = album.library, back = outOfAlbums(a.paths), go = new Set(a.paths); album.library = old.filter((c) => !go.has(c.path)); return a.paths.map((_: string, i: number) => keepFile("photo", "02_Files/Pictures/Photos", () => { if (!i) { album.library = old; back(); } })); },
  foryou_list: async (a) => {
    await wait(120);
    const planned = [...shelves[a.page === "read" ? "reading" : a.page], ...history[a.page === "games" ? "played" : a.page === "watch" ? "watched" : "read"]].map((e) => e.title);
    return { today: D(0), claude: true, no_key: !claudeKey, test: false, lists: forYou.filter((l) => l.page === a.page).map((l) => ({ ...l, picks: l.picks.filter((p: A) => !planned.includes(p.title) && !notForMe.includes(p.title)) })) };
  },
  foryou_refuse: (a) => { if (a.back) notForMe.splice(notForMe.indexOf(a.title), 1); else notForMe.push(a.title); },
  foryou_fresh: () => { picking = Date.now(); },
  foryou_status: () => {
    const s = (Date.now() - picking) / 1000;
    if (s < 5) return { busy: true, step: s < 3 ? "Claude is picking" : "Checking the titles", problem: "" };
    if (picking) { picking = 0; picked = [8, 0, 0]; forYou[1] = { ...forYou[1], title: "Short ones for one evening", made: D(0), picks: [...forYou[1].picks].reverse() }; }
    return { busy: false, step: "", problem: "", new: picked };
  },
  foryou_playing: () => {},
  // Rows without an end: 40 a page, then it is over. "mock.endless" = "fail", "none" (no key) or "slow".
  endless_rows: async (a) => {
    const how = localStorage.getItem("mock.endless");
    await wait(how === "slow" ? 4000 : 250);
    if (how === "fail") throw "AniList did not answer. Try again in a minute.";
    const read = a.page === "read", names = read ? ENDLESS_READ : ENDLESS_WATCH;
    const rows = Array.from({ length: Math.max(0, Math.min(5, 40 - a.from)) }, (_, i) => {
      const n = a.from + i, title = names[n % names.length] + (n < names.length ? "" : ` from ${2025 - Math.floor(n / names.length)}`);
      return { key: `row-${n}`, title, cards: Array.from({ length: n === 3 ? 4 : 20 }, (_, j) => madeCard(n * 20 + j, read ? "manga" : ["movie", "series", "anime"][n % 3])) };
    });
    return { rows, end: a.from + 5 >= 40, key: how === "none" && !read };
  },
  endless_picture: async (a) => { await wait(200); return madeArt(+a.id.split(":")[1]); },
  endless_find: async (a) => {
    await wait(500);
    if (/offline/i.test(a.text)) throw "AniList did not answer. Try again in a minute.";
    if (/nothing/i.test(a.text)) return { cards: [], like: "", more: [], key: false, problem: "" };
    const read = a.page === "read", of = ["", ": The Movie", " Gold", " Stampede", ": Fan Letter", " Z", ", the Beginning", " and the Very Long Road That Never Comes to Its End"];
    const cards = Array.from({ length: 24 }, (_, i) => ({ ...madeCard(900 + i, read ? "manga" : ["anime", "movie", "series"][i % 3]), title: a.text + (of[i] ?? ` ${i - 5}`) }));
    return { cards, like: a.text, more: Array.from({ length: 12 }, (_, i) => madeCard(960 + i, read ? "manga" : "anime")), key: localStorage.getItem("mock.endless") === "none" && !read, problem: "" };
  },
  services_saved: (a) => (/offline/i.test(a.title) ? null : /old/i.test(a.title) ? service(a.title, a.kind, { at: Date.now() / 1000 - 9 * 86400 }) : null),
  services_find: async (a) => { await wait(350); if (/offline|old/i.test(a.title)) throw `No answer from ${a.kind === "anime" || a.kind === "manga" ? "AniList" : "TMDB"}. Look at your internet.`; return service(a.title, a.kind); },
  services_search: async (a) => {
    await wait(400);
    if (/offline/i.test(a.text)) throw "No answer from AniList. Look at your internet.";
    const t = a.text.trim(), name = t[0].toUpperCase() + t.slice(1);
    if (/nothing/i.test(t)) return { rows: [], key: a.page === "watch" && !tmdb, problem: "" };
    return { rows: a.page === "read" ? [service(name, "manga"), service(`${name}: The Long Way Home`, "manga")] : [service(name, "anime"), service(`${name} Season 2`, "anime"), ...(tmdb ? [service(name, "movie"), service(`${name}: The Series`, "series")] : [])], key: a.page === "watch" && !tmdb, problem: "" };
  },
  // "Heat" and "nothing" in a name are known to nobody.
  title_blurb: async (a) => {
    await wait(300);
    if (/offline/i.test(a.title)) throw "No answer from Wikipedia. Look at your internet.";
    const n = [...a.title].reduce((s, c) => s + c.charCodeAt(0), 0), none = /nothing|heat/i.test(a.title);
    return none ? { text: "", year: 0, genres: [], from: "", at: 0 } : { year: 1990 + (n % 36), from: "TVmaze", at: 0, genres: [["Drama", "Mystery"], ["Adventure", "History"], ["Crime", "Thriller"], ["Slice of life"]][n % 4],
      text: ["Two families share one big house by the river. When a letter from an uncle nobody knew arrives, each of them has a reason to hide it. What begins as a quiet summer turns into the longest winter of their lives.",
        "The harbour freezes every ninth year, and this is the ninth. A young pilot must bring the last ship home, with a crew that does not trust her and a map that does not agree with the stars.",
        "A careful thief wants one last calm job. A tired detective wants one night of sleep. Neither of them will get it."][n % 3] };
  },
  services_picture: () => { throw "No picture"; },
  services_places: () => places.map((p) => ({ ...p })),
  services_place_set: (a) => { const i = places.findIndex((p) => p.kind === a.kind && p.title.toLowerCase() === a.title.toLowerCase()), p = { ...a }; if (i >= 0) places.splice(i, 1, ...(a.number ? [p] : [])); else if (a.number) places.push(p); },
  services_key: () => tmdb,
  services_key_set: async (a) => { await wait(500); if (a.key && !/^[0-9a-f]{32}$/i.test(a.key)) throw "That is not a TMDB key. Copy the whole key from TMDB."; tmdb = !!a.key; },
  trailer_find: async (a) => { await wait(300); return /nothing/i.test(a.title) ? null : "aqz-KE-bpKQ"; },
  cover_keep: () => {},
  covers_list: () => ({ ...covers }),
  cover_search: async (a) => {
    await wait(500);
    if (/nothing/i.test(a.title)) return { hits: [], best: null, all: true };
    const fits = ([w, h]: [number, number]) => (a.wide ? w / h > 1.4 && w / h < 2.3 : w / h > 0.55 && w / h < 0.8);
    const hits = Array.from({ length: 40 }, (_, i) => SHAPES[i % SHAPES.length]).sort((x, y) => +fits(y) - +fits(x)).map(([w, h], i) => { const n = i + [...a.title].reduce((n: number, c: string) => n + c.charCodeAt(0), 0); return { small: drawn(n, w / 4, h / 4, a.title), full: drawn(n, w, h, a.title), title: `${a.title} ${i + 1}`, site: ["wikipedia.org", "tvmaze.com", "anilist.co", "steampowered.com"][i % 4], w, h, sure: i < 3 }; });
    return { hits, best: hits[0], all: true };
  },
  cover_web: async (a) => {
    await wait(500);
    if (a.source === "brave" && !brave.on) throw "A free Brave key finds many more pictures.";
    if (a.source === "brave") brave.used++;
    if (/nothing/i.test(a.words)) return [];
    return Array.from({ length: a.source === "commons" || a.source === "openverse" ? 12 : 24 }, (_, i) => { const [w, h] = SHAPES[i % SHAPES.length], d = drawn(i + ({ brave: 27, wallhaven: 7, commons: 47, openverse: 67 }[a.source as string]!), w / 4, h / 4, a.words); return { small: d, full: d, title: `${a.words} ${i + 1}`, site: { brave: "fanart.tv", wallhaven: "wallhaven.cc", commons: "commons.wikimedia.org", openverse: "openverse.org" }[a.source as string], w, h, sure: false }; });
  },
  cover_key: () => ({ ...brave }),
  claude_key: () => ({ on: claudeKey, month: claudeKey ? claudeUsed : [] }),
  claude_key_set: async (a) => { await wait(200); if (a.key && !/^sk-ant-[\w-]{13,393}$/.test(a.key.trim())) throw "That is not a key for Claude. Copy the whole key. It starts with sk-ant-."; claudeKey = !!a.key; },
  claude_key_check: async () => { await wait(700); needKey(); return "The key works."; },
  cover_key_set: async (a) => { await wait(500); if (a.key && !/^[\w-]{20,120}$/.test(a.key.trim())) throw "That is not a Brave key. Copy the whole key from Brave."; if (a.key) brave.used++; brave.on = !!a.key; },
  cover_thumb: async (a) => { await wait(60 + Math.random() * 500); if (/%23dead/.test(a.url)) throw "Not a picture"; return a.url; },
  cover_steam: () => null,
  cover_steam_art: async (a) => { await wait(200); const c = (covers[a.slug] ??= { poster: "", wide: "", v: 0 }); c.poster ||= drawn(Number(a.id) % 97 || 31, 200, 300, a.slug); if (!a.loose) c.wide ||= drawn(Number(a.id) % 97 || 31, 616, 353, a.slug); c.v++; },
  cover_save: async (a) => {
    await wait(500);
    if (/fail/.test(a.url)) throw "That picture would not download. Try another one.";
    const c = (covers[a.slug] ??= { poster: "", wide: "", v: 0 });
    if (a.auto && (c.wide || c.off || (c.poster && !a.wide))) return "";
    const pic = a.url.startsWith("data:") ? a.url : drawn(a.slug.length * 7 + c.v, a.wide ? 1920 : 200, a.wide ? 1080 : 300, a.slug); if (a.wide) c.wide = pic; else c.poster = pic; c.v++; return pic;
  },
  cover_save_bytes: () => "",
  cover_move: (a) => { const c = covers[a.from], to = covers[a.to]; if (c && !to?.wide && !to?.poster) { covers[a.to] = c; delete covers[a.from]; } },
  cover_remove: (a) => { bareAlbum(a.slug); const c = covers[a.slug]; if (c) { c.off = true; if (a.wide) c.wide = ""; else c.poster = ""; } },
  private_state: () => ({ has_pin: !!vault.pin, open: vault.open, lock: localStorage.getItem("mock.vault") ?? vault.lock, left: vault.open && vault.lock === "on" && vault.left > 0 ? vault.left-- : 0, why: "" }),
  private_rescue_save: async () => { openFirst(); await wait(200); vault.lock = "on"; vault.left = 3; return "C:\\Users\\you\\Downloads\\Life OS rescue.txt"; },
  private_rescue_use: async (a) => { await wait(200); localStorage.removeItem("mock.vault"); vault.lock = "on"; vault.pin = a.pin; vault.open = true; return true; },
  private_set_pin: (a) => { if (vault.pin && a.old !== vault.pin) throw "Wrong PIN. Wait 1 second, then try again."; if (a.new.length < 4) throw "Use at least 4 characters. Longer is safer."; vault.pin = a.new; vault.open = true; },
  private_unlock: (a) => {
    if (Date.now() < vault.until) throw `Wait ${Math.ceil((vault.until - Date.now()) / 1000)} seconds, then try again.`;
    if (a.pin !== vault.pin) { const s = 2 ** vault.wrong++; vault.until = Date.now() + s * 1000; throw `Wrong PIN. Wait ${s === 1 ? "1 second" : `${s} seconds`}, then try again.`; }
    vault.wrong = 0; vault.open = true;
  },
  private_lock: () => { vault.open = false; },
  private_shut: async () => { vault.open = false; await emit("private-lock"); },
  private_list: () => { openFirst(); const there = new Set(vault.items.map((c) => relIn(c.path))), walls = new Set([...album.library, ...gaming.clips, ...gaming.shots].map((c) => relIn(c.path))); return { items: vault.items.map((c) => ({ ...c })), albums: vault.albums.map((x) => ({ ...x, items: x.items.filter((r) => there.has(r) || !walls.has(r)), out: x.items.filter((r) => walls.has(r)) })), later: { cut: incoming.cut, twice: incoming.jobs.reduce((n, j) => n + j.twice, 0) } }; },
  private_hide: (a) => { pinFirst(); return shiftMock(a.paths.map(relIn), true); },
  private_restore: (a) => { openFirst(); return shiftMock(a.paths.map(relIn), false); },
  private_undo: (a) => { vault.undo[a.undo - 1](); },
  private_album_hide: (a) => { pinFirst(); const from = a.rest ? vault.albums : albums, x = from.find((y) => y.name === a.name)!, keep = { ...x, items: [...x.items] }; const d = shiftMock(keep.items, true); vault.albums = vault.albums.filter((y) => y !== x).concat(keep); albums = albums.filter((y) => y.name !== a.name); return d; },
  private_album_show: (a) => { openFirst(); const x = secretBy(a.name)!, keep = { ...x, items: [...x.items] }, d = shiftMock(keep.items, false); if (d.left) Object.assign(x, keep); else { vault.albums = vault.albums.filter((y) => y !== x); albums = [...albums, keep]; } return d; },
  private_album_delete: (a) => { openFirst(); const x = secretBy(a.name)!; vault.albums = vault.albums.filter((y) => y !== x); return { n: 0, left: "", undo: vault.undo.push(() => vault.albums.push(x)) }; },
  private_album_edit: ({ name, edit }) => {
    openFirst();
    if (edit.add) { const x = secretBy(name) ?? vault.albums[vault.albums.push({ name, cover: "", items: [] }) - 1]; x.items = [...new Set([...x.items, ...edit.add])]; }
    if (edit.take) { const x = secretBy(name)!; x.items = x.items.filter((r) => !edit.take.includes(r)); if (edit.take.includes(x.cover)) x.cover = ""; }
    if (edit.cover) secretBy(name)!.cover = edit.cover;
    if (edit.rename) { if (secretBy(edit.rename) && secretBy(edit.rename) !== secretBy(name)) throw "An album has that name already."; secretBy(name)!.name = edit.rename; return edit.rename; }
    return name;
  },
  documents_list: () => { openFirst(); const far = localStorage.getItem("mock.documents") === "far"; return { list: secretPapers.list.map((d) => ({ ...d, from: paperFrom(d) }) as A).sort((a, b) => a.name.localeCompare(b.name)), shut: far ? 2 : 0, lost: far ? 1 : 0, gone: secretPapers.gone.map((d, i) => ({ id: d.id, name: d.name, left: 7 - i })) }; },
  documents_add: async () => { openFirst(); await wait(300); const d = madePaper("scan 0412", "", "", "pdf"); secretPapers.list.push(d); return [d.id]; },
  documents_set: (a) => { const d = secretPapers.list.find((d) => d.id === a.id)!, name = (a.name ?? d.name).replace(/\s+/g, " ").trim().slice(0, 80); if (!name) throw "Give it a name."; Object.assign(d, { name, kind: a.kind ?? d.kind, ends: a.ends ?? d.ends }); },
  documents_small: (a) => { madePaperOf(a.id).small = a.small; },
  documents_picture: (a) => { const d = madePaperOf(a.id); return paperPic(d, a.page, Math.min(a.width, 1500)); },
  documents_pages: (a) => (madePaperOf(a.id).what === "pdf" ? 3 : 1),
  documents_copy_out: (a) => { madePaperOf(a.id); },
  documents_delete: (a) => { const d = madePaperOf(a.id); secretPapers.list = secretPapers.list.filter((x) => x !== d); secretPapers.gone.push(d); },
  documents_undelete: (a) => { const d = secretPapers.gone.find((x) => x.id === a.id); if (!d) throw "That one is not there any more."; secretPapers.gone = secretPapers.gone.filter((x) => x !== d); secretPapers.list.push(d); },
  documents_due: () => secretPapers.list.map((d) => ({ from: paperFrom(d), ends: d.ends })).filter((d) => d.ends && d.from <= D(0) && d.ends >= D(-30)),
  documents_screen: () => {},
  photos_review: (a) => { const old = album.review; album.review = old.filter((f) => !a.rels.includes(f.rel)); return a.keep ? [] : [keepFile(a.rels[0], "02_Files/Pictures/Photos/_review", () => (album.review = old))]; },
  thumb_save: (a) => `data:image/jpeg;base64,${btoa(Object.values(a).map((b) => String.fromCharCode(b as number)).join(""))}#`, // the # takes what the page adds after the name
  clips_recycle: (a) => { const l = gaming[a.kind]; return a.paths.flatMap((p: string) => { const i = l.findIndex((c) => c.path === p); if (i < 0) return []; const [c] = l.splice(i, 1), back = outOfAlbums([p]); return [keepFile(c.name, "03_Gaming", () => { l.push(c); back(); })]; }); },
  clip_delete: (a) => { const l = gaming[a.kind]; const i = l.findIndex((c) => c.path === a.path); if (i < 0) return ""; const [c] = l.splice(i, 1); return keepFile(c.name, "03_Gaming", () => l.push(c)); },
  progress_list: () => marks,
  progress_seen: (a) => {
    const rels = a.rels.filter((r: string) => !marks.some((m) => m.rel === r && m.done)), was = marks.flatMap((m, line) => (rels.includes(m.rel) ? [{ line, m: { ...m } }] : []));
    for (const rel of rels) { const i = marks.findIndex((m) => m.rel === rel); if (i >= 0) marks.splice(i, 1); marks.push({ rel, pos: 0, done: true }); }
    return { rels, was };
  },
  progress_unseen: (a) => {
    for (const rel of a.seen.rels) { const i = marks.findIndex((m) => m.rel === rel && m.done && !m.pos); if (i >= 0) marks.splice(i, 1); }
    for (const s of a.seen.was) if (!marks.some((m) => m.rel === s.m.rel)) marks.splice(s.line, 0, s.m);
  },
  progress_set: (a) => { const m = marks.find((p) => p.rel === a.rel); if (m) Object.assign(m, { pos: a.pos, done: a.done }); else marks.push({ rel: a.rel, pos: a.pos, done: a.done }); },

  wb_selfcare: (a) => ({ ...selfcare, ticked: scTicks[a.date] ?? [] }),
  wb_idea_away: (a) => { selfcare.away = selfcare.away.filter((t) => t !== a.text).concat(a.away ? [a.text] : []); },
  wb_selfcare_tick: (a) => { const l = scTicks[a.date] ?? []; scTicks[a.date] = a.done ? [...l, a.key] : l.filter((k) => k !== a.key); },
  wb_sc_add: (a) => { (a.section === "Ideas" ? selfcare.ideas : selfcare.routines.find((r) => r.name === a.section)?.steps)?.push(a.text); },
  wb_sc_remove: (a) => { const l = a.section === "Ideas" ? selfcare.ideas : selfcare.routines.find((r) => r.name === a.section)?.steps; if (!l) return ""; const i = l.indexOf(a.text); l.splice(i, 1); return keep("self-care.md", a.text, () => l.splice(i, 0, a.text)); },
  wb_sc_rename: (a) => { const l = a.section === "Ideas" ? selfcare.ideas : selfcare.routines.find((r) => r.name === a.section)?.steps; if (l) l[l.indexOf(a.old)] = a.new; },
  wb_sc_move: (a) => { const l = selfcare.routines.find((r) => r.name === a.section)?.steps, i = l?.indexOf(a.text) ?? -1; if (!l || i < 0) throw "That line is gone. Reload."; l.splice(i, 1); l.splice(a.before === null ? l.length : l.indexOf(a.before), 0, a.text); },
  wb_sc_routine_add: (a) => { selfcare.routines.push({ name: a.name, steps: [] }); },
  wb_sc_routine_drop: (a) => { const old = selfcare.routines; selfcare.routines = old.filter((r) => r.name !== a.name); return keep("self-care.md", a.name, () => (selfcare.routines = old)); },
  wb_food: () => food.map((f) => ({ ...f })),
  wb_food_add: (a) => { const f = food.find((x) => x.aisle === a.meal && x.text.toLowerCase() === a.text.toLowerCase()); if (f) f.done = false; else food.push({ aisle: a.meal, text: a.text, done: false }); },
  wb_food_set: (a) => { const f = food.find((x) => x.aisle === a.meal && x.text === a.text); if (f) f.done = a.done; },
  wb_food_remove: (a) => { const i = food.findIndex((x) => x.aisle === a.meal && x.text === a.text); if (i < 0) return ""; const [f] = food.splice(i, 1); return keep("meals/now.md", a.text, () => food.splice(i, 0, f)); },
  wb_food_clear: () => { const old = food.splice(0); return old.length ? keep("meals/now.md", "The food lists", () => food.push(...old)) : ""; },
  wb_recipes: () => recipes.map((r, i) => ({ star: false, serves: null, source: "", ...r, mtime: i + 1 })),
  ...recipesMock({ add: (r) => { if (recipes.some((x: A) => x.name === r.name)) throw `There is already a recipe called ${r.name}`; recipes.push(r as any); }, star: (file, on) => { const r = recipes.find((x: A) => x.file === file) as A; if (!r) throw "That recipe is gone. Reload."; r.star = on; }, online: online as any, noClaude }),
  wb_recipe_create: (a) => {
    const file = `${a.name}.md`;
    const lines = (t: string) => t.split("\n").map((l) => l.trim()).filter(Boolean);
    const ingredients = lines(a.ingredients).map((l) => { const m = /^(.*?)\s*\[(.+)\]$/.exec(l); return m ? { text: m[1], aisle: m[2] } : { text: l, aisle: "Other" }; });
    recipes.push({ file, name: a.name, tags: a.tags.split(",").map((t: string) => t.trim()).filter(Boolean), time: a.time, ingredients, method: lines(a.method) } as any);
    return file;
  },
  wb_recipe_save: (a) => {
    const r = recipes.find((x: A) => x.file === a.file); if (!r) throw "That recipe is gone. Reload.";
    const lines = (t: string) => t.split("\n").map((l) => l.trim()).filter(Boolean);
    Object.assign(r, { file: a.name, name: a.name, tags: a.tags.split(",").map((t: string) => t.trim()).filter(Boolean), time: a.time, method: lines(a.method),
      ingredients: lines(a.ingredients).map((l) => { const m = /^(.*?)\s*\[(.+)\]$/.exec(l); return m ? { text: m[1], aisle: m[2] } : { text: l, aisle: "Other" }; }) });
    return a.name;
  },
  wb_recipe_remove: (a) => { const i = recipes.findIndex((x: A) => x.file === a.file); if (i < 0) throw "That recipe is gone. Reload."; const [r] = recipes.splice(i, 1); return keepFile(r.file, "01_Personal/Life OS/meals/recipes", () => recipes.splice(i, 0, r)); },
  wb_groceries: () => groceries,
  // Like the Rust: an item already there is unticked, not added twice, and an aisle is remembered.
  wb_grocery_add: (a) => {
    const fresh: A[] = [];
    for (const i of a.items) {
      const own = i.aisle && i.aisle !== "Other" ? i.aisle : "", is = (x: A) => x.text.toLowerCase() === i.text.toLowerCase(), g = groceries.find(is);
      if (!i.text.trim() || (g && !g.done && !own)) continue;
      if (own) { const k = aisles.findIndex(is); if (k >= 0) aisles.splice(k, 1); aisles.push({ aisle: own, text: i.text, done: false }); }
      const aisle = own || (aisles.find(is) ?? usual.find(is))?.aisle || g?.aisle || "Other";
      if (!g || g.done) fresh.push({ aisle, text: i.text });
      if (g) Object.assign(g, { aisle, done: false }); else groceries.push({ aisle, text: i.text, done: false });
    }
    return fresh;
  },
  wb_aisles: () => aisles.map((x) => ({ ...x })),
  wb_grocery_set: (a) => { const g = groceries.find((x) => x.aisle === a.aisle && x.text === a.text); if (g) g.done = a.done; },
  wb_grocery_remove: (a) => offList(groceries, a.items, "groceries.md"),
  wb_put_away: () => {
    const old = groceries, was = food.map((f) => ({ ...f }));
    for (const g of old.filter((x) => x.done)) {
      const f = food.find((x) => x.text.toLowerCase() === g.text.toLowerCase() && (!x.done || x.aisle === "Cupboard"));
      if (f) f.done = false; else food.push({ aisle: "Cupboard", text: g.text, done: false });
    }
    groceries = groceries.filter((g) => !g.done);
    unput = () => food.splice(0, food.length, ...was);
    return { key: keep("groceries.md", "Ticked groceries", () => (groceries = old)), new: [], again: [] };
  },
  wb_put_back: () => { unput(); },
  wb_usual: () => usual.map((u) => ({ ...u })),
  wb_usual_add: (a) => { for (const i of a.items) if (!usual.some((u) => u.text.toLowerCase() === i.text.toLowerCase())) usual.push({ aisle: i.aisle || "Other", text: i.text, done: false }); },
  wb_reword: (a) => {
    const l = ({ groceries, usual, kitchen: food } as Record<string, A[]>)[a.list], x = l.find((g) => g.aisle === a.aisle && g.text === a.text);
    if (!x) throw "That line is gone. Reload.";
    if (l.some((g) => g !== x && g.aisle === a.aisle && g.text.toLowerCase() === a.to.toLowerCase())) throw `${a.to} is already there`;
    x.text = a.to;
  },
  wb_usual_remove: (a) => offList(usual, a.items, "meals/usual.md"),
  wb_grocery_clear: () => { const old = groceries; groceries = groceries.filter((g) => !g.done); return old.length === groceries.length ? "" : keep("groceries.md", "Ticked groceries", () => (groceries = old)); },

  proj_list: (a) => stamped((a.archived ? shelved : entries)[a.folder]),
  proj_create: (a) => {
    const file = `${a.folder}/${a.title}.md`;
    entries[a.folder].push({ file, title: a.title, fields: Object.fromEntries(a.fields.filter(([, v]: string[]) => v.trim()).map(([k, v]: string[]) => [k.toLowerCase(), v])), items: [] });
    return file;
  },
  proj_set: (a) => { const e = project(a.file, true); if (!e) throw "That file is gone. Reload."; if (a.key === "title") e.title = a.value; else if (a.value) e.fields[a.key.toLowerCase()] = a.value; else delete e.fields[a.key.toLowerCase()]; return e.file; },
  proj_archive: (a) => { const e = project(a.file, true); if (!e) throw "That project is gone. Reload."; entries.projects.splice(entries.projects.indexOf(e), 1); e.file = e.file.replace("/", "/archive/"); shelved.projects.push(e); return e.file; },
  proj_move: (a) => {
    const from = itemsOf(a.file), to = itemsOf(a.to), it = byLine(from ?? [], a);
    if (!from || !to || !it) throw "The file changed. Reload and try again.";
    if (a.above?.[0] === it.line) return;
    from.splice(from.indexOf(it), 1);
    const i = a.above ? to.findIndex((x: A) => x.line === a.above[0]) : -1;
    to.splice(i < 0 ? to.length : i, 0, it);
  },


  journal_list: (a) => Object.entries(journal).filter(([d]) => !a.since || d >= a.since).sort(([a], [b]) => b.localeCompare(a)).map(([date, e]) => ({ date, first: e.text.split("\n")[0], words: e.text.split(/\s+/).length })),
  journal_find: (a) => {
    const w = String(a.query).toLowerCase().split(/\s+/).filter(Boolean), has = (s: string) => w.some((x) => s.toLowerCase().includes(x));
    return (handlers.journal_list({}) as A[]).filter((p: A) => { const e = journal[p.date], all = `${e.text} ${e.grateful.join(" ")} ${new Date(p.date).toLocaleDateString("en-GB", { dateStyle: "full" })}`.toLowerCase(); return w.length && w.every((x) => all.includes(x)); })
      .map((p: A) => ({ ...p, first: [...journal[p.date].text.split("\n"), ...journal[p.date].grateful].find(has) ?? p.first }));
  },
  journal_read: (a) => ({ ...(journal[a.date] ?? { text: "", grateful: [] }), mtime: written[a.date] ?? 1 }),
  journal_save: (a) => { journal[a.date] = { text: a.text, grateful: a.grateful }; return (written[a.date] = Date.now()); },
  notes_list: () => notes,
  notes_save: (a) => {
    const n = notes.find((x) => x.file === a.file);
    if (n) Object.assign(n, { title: a.title, body: a.body, pinned: a.pinned, modified: D(0), mtime: Date.now() });
    else notes.unshift({ file: a.title || "Untitled", title: a.title, body: a.body, pinned: a.pinned, modified: D(0), mtime: Date.now() });
    return a.file || a.title || "Untitled";
  },
  notes_mtime: () => 1,
  notes_archive: (a) => putAway(notes, a.file, `notes/archive/${a.file}.md`),
  clock_get: () => clockNow(),
  clock_alarm_save: (a) => {
    const w = a.alarm, was = a.line === null ? undefined : theAlarm(a), it = was ?? { line: Math.max(3, ...rang.alarms.map((x) => x.line)) + 1, skip: null };
    Object.assign(it, w, { name: w.name.trim() || "Alarm", on: true, skip: null });
    if (!was) rang.alarms.push(it as MockAlarm);
  },
  clock_alarm_on: (a) => { Object.assign(theAlarm(a), { on: a.on, skip: null }); },
  clock_alarm_skip: (a) => { const it = theAlarm(a); it.skip = a.on ? D(1) : null; },
  clock_alarm_remove: (a) => cut("clock.md", rang.alarms, theAlarm(a) as unknown as A),
  clock_timer: (a) => {
    const t = rang.timer, left = t ? (t.ends ? Math.max(0, Math.ceil((t.ends - Date.now()) / 1000)) : t.left) : 0;
    if (a.act === "start") { rang.timer = { name: a.name || "Timer", secs: a.secs, ends: Date.now() + a.secs * 1000, left: 0 }; if (!rang.last.includes(a.secs)) rang.last = [a.secs, ...rang.last].slice(0, 3); }
    else if (a.act === "stop") rang.timer = null;
    else if (!t || !left) throw "No timer runs.";
    else if (a.act === "pause") Object.assign(t, { ends: null, left });
    else if (a.act === "go") Object.assign(t, { ends: Date.now() + left * 1000, left: 0 });
    else Object.assign(t, { secs: t.secs + a.secs }, t.ends ? { ends: t.ends + a.secs * 1000 } : { left: left + a.secs });
  },
  clock_quiet: () => null,
  dump_list: () => dumped.map((d): A => ({ ...d, steps: (d.sorted?.tasks ?? []).map((t: A) => dumpStep(t.text)) })).sort((a, b) => b.at.localeCompare(a.at) || b.file.localeCompare(a.file)),
  dump_save: (a) => {
    const one = dumped.find((x) => x.file === a.file), mtime = Date.now();
    if (a.file && !one) throw "That brain dump is gone. Reload.";
    if (one && a.since && a.since !== one.mtime) throw "Changed on disk. Reload to see it.";
    if (one) { Object.assign(one, { body: a.body.trim(), mtime }); return { file: one.file, mtime }; }
    const at = `${D(0)} ${new Date().toTimeString().slice(0, 5)}`, stem = at.replace(":", "-");
    let file = stem;
    for (let n = 2; dumped.some((x) => x.file === file); n++) file = `${stem} ${n}`;
    dumped.push({ file, at, body: a.body.trim(), sorted: null, mtime });
    return { file, mtime };
  },
  dump_delete: (a) => { const i = dumped.findIndex((x) => x.file === a.file); if (i < 0) throw "That brain dump is gone. Reload."; const [one] = dumped.splice(i, 1); return keep(`brain-dump/${a.file}.md`, "Brain dump", () => dumped.push(one)); },
  dump_sort: async (a) => {
    needKey();
    await new Promise((r) => setTimeout(r, 900));
    const d = dumped.find((x) => x.file === a.file); if (!d) throw "That brain dump is gone. Reload.";
    const had = (d.sorted?.tasks ?? []).filter((t: A) => t.done);
    d.sorted = { tasks: [...had, ...Object.keys(dumpSteps).filter((k) => !had.some((h: A) => h.text === k)).map((text) => ({ text, done: false }))], bugs: [{ text: "The save button on the trip page does nothing", done: false }], ideas: [{ text: "A week of the moon in the calendar", done: false }] };
    d.mtime = Date.now();
  },
  dump_do: (a) => {
    const d = dumped.find((x) => x.file === a.file), t = d?.sorted?.tasks.find((x: A) => x.text === a.text && !x.done), s = dumpStep(a.text);
    if (!d || !t) throw "That task is gone. Reload.";
    const all = { ...s.args, ...a.given } as Record<string, string>;
    if (all.trip === "Nowhere") throw "That trip is not in Travel. Make it there first.";
    t.done = true; d.mtime = Date.now();
    if (s.tool === "add_todo" || s.need.some((k: string) => !all[k])) handlers.plan_item_add({ file: "todo.md", text: a.text, date: all.date ?? "" });
    return { id: "dumpx1", title: "Added", before: "", after: a.text, state: "done" };
  },
  dump_undo: (a) => {
    const d = dumped.find((x) => x.file === a.file), t = d?.sorted?.tasks.find((x: A) => x.text === a.text && x.done);
    if (!d || !t) throw "That task is gone. Reload.";
    t.done = false; d.mtime = Date.now();
    const i = todos.findLastIndex((x) => x.text === a.text); if (i >= 0) todos.splice(i, 1);
  },
  dump_move: (a) => {
    const d = dumped.find((x) => x.file === a.file); if (!d?.sorted) throw "That one is gone. Reload.";
    if (a.from) { const all = d.sorted[a.from], i = all.findIndex((x: A) => x.text === a.text && !x.done); if (i < 0) throw "That one is gone. Reload."; all.splice(i, 1); }
    if (a.to) d.sorted[a.to].splice(a.at, 0, { text: a.text, done: false });
    if (a.from === "ideas") dumpSteps[a.text] ??= { tool: "add_event", args: { title: a.text }, need: ["title", "date"], ask: [{ key: "date", ask: "Which day?", choices: [] }, { key: "time", ask: "What time?", choices: [] }] };
    d.mtime = Date.now();
  },
  dump_mic_start: () => {
    clearInterval(loud);
    talk = { name: `${Math.floor(Date.now() / 1000)}-1-0`, from: Date.now(), on: true, lines: [] };
    let n = 0; loud = setInterval(() => getCurrentWindow().emit("dump-mic", Math.abs(Math.sin(n++ / 4))), 50);
    return talk.name;
  },
  cook_mic_start: () => { talk = { name: `0-${Math.floor(Date.now() / 1000)}-1-0`, from: Date.now(), on: true, lines: [] }; return talk.name; },
  dump_mic_stop: () => { clearInterval(loud); if (talk) talk.on = false; },
  dump_heard: (a) => {
    if (!talk || talk.name !== a.name) return { lines: [], on: false, over: false, why: "", fault: "", gone: true };
    const all = a.name.startsWith("0-") ? (localStorage.getItem("mock.cook") ?? "Next.|I like this song very much.|Timer.").split("|").filter(Boolean) : ["The save button on the trip page does nothing.", "I need to buy new running shoes.", "What if the calendar had a week of the moon?"];
    if (talk.on) talk.lines = all.slice(0, Math.floor((Date.now() - talk.from) / 600)).map((text, i) => ({ text, fresh: i > 1 }));
    return { lines: talk.lines.slice(a.from), on: talk.on, over: !talk.on, why: talk.on ? "" : "stop", fault: "", gone: false };
  },
  dump_left: () => (talk && !talk.name.startsWith("0-") ? [talk.name] : []),
  dump_forget: () => { if (talk?.on) throw "It still listens"; talk = undefined; },
  reset_read: (a) => reset(a.date),
  reset_step_add: (a) => { if (resetList.some((x) => x.toLowerCase() === a.name.toLowerCase())) throw `${a.name} is already on the list`; resetList.push(a.name); },
  reset_step_rename: (a) => { const i = resetList.indexOf(a.old); if (i < 0) throw "That step is gone. Reload."; resetList[i] = a.new; for (const r of Object.values(resets)) for (const t of r.checklist) if (t.text === a.old) t.text = a.new; },
  reset_step_remove: (a) => { const i = resetList.indexOf(a.name); if (i < 0) throw "That step is gone. Reload."; resetList.splice(i, 1); return keep("reset.md", a.name, () => resetList.splice(i, 0, a.name)); },
  reset_tick: (a) => { const t = reset(a.date).checklist.find((x: A) => x.text === a.name); if (t) t.done = a.done; return 1; },
  reset_save: (a) => { Object.assign(reset(a.date), { wins: a.wins, hard: a.hard, next: a.next }); return 1; },

  ...ownMock(keep),
  ...shoppingMock({
    D, L, keep, restore: (kept) => handlers.bin_restore({ kept }), groceries: () => groceries, setGroceries: (l) => (groceries = l as typeof groceries), setting: (k) => (mockSettings as A)[k], noClaude, have: () => ["Cream knit", "Striped shirt", "Wide-leg trousers", "Dark jeans", "Wool coat", "White sneakers", "Black boots", "Silk scarf"],
  }),
  home_cleaning: () => jobs,
  home_job_add: (a) => { jobs.push(job(a.room, a.name, a.n, a.unit, null)); },
  home_job_set: (a) => { const j = byLine(jobs, a); if (!j) throw "The file changed. Reload and try again."; Object.assign(j, job(a.room || j.room, a.name, a.n, a.unit, null), { line: j.line, last: a.last == null ? j.last : a.last || null }); return (j.raw = `- ${a.name}${j.last ? ` · last ${j.last}` : ""}`); },
  home_job_done: (a) => { const j = byLine(jobs, a); if (!j) throw "The file changed. Reload and try again."; return ticked(j, "last", a); },
  home_job_undone: (a) => unticked(jobs, "last", a),
  home_room_rename: (a) => { if (jobs.some((j) => j.room.toLowerCase() === a.new.toLowerCase() && j.room !== a.old)) throw `There is already a section called ${a.new}`; for (const j of jobs) if (j.room === a.old) j.room = a.new; },
  home_job_remove: (a) => cut("cleaning.md", jobs, a),
  open_link: (a) => { window.open(a.url, "_blank", "noopener"); },

  learning_index: () => ({
    courses: [...(studyCase ? [] : [
      { id: "client", name: "Client", section: "coding", lessons: studyLessons.client.map((l, i) => studyHead("client-1-01", i, l)) },
      { id: "lua", name: "Lua", section: "coding", lessons: studyLessons.lua.map((l, i) => studyHead("lua-1-01", i, l)) },
      { id: "server", name: "Server", section: "work", lessons: studyLessons.server.map((l, i) => studyHead("server-1-01", i, l)) },
      { id: "abc107", name: "ABC107 · Algorithms", section: "uni", lessons: studyLessons.abc107.map((l, i) => studyHead("abc107-1-01", i, l)) },
    ]),
      { id: "driving", name: "Driving theory", section: "Driving", own: false, lessons: drivingLessons.map(drivingHead) },
      ...own.map((c) => ({ id: c.id, name: c.name, section: ownSection(c.section), own: true, lessons: c.lessons.map((l, i) => ownHead(c.id, l, i)) }))],
    problems: studyCase ? [] : ["testserver-1-09.json: expected value at line 1 column 1"],
    progress: study,
  }),
  learning_lesson: (a) => {
    if (String(a.key).startsWith("my_")) { const { course, i, l: { id: _, ...words } } = ownLesson(a.key); return { head: ownHead(course.id, course.lessons[i], i), body: [], tasks: [], problems: [], own: { ...words, mtime: course.at } }; }
    const [file, i] = String(a.key).split("#");
    if (file === "driving") { const l = drivingLessons.find((l) => l.id === i); if (!l) throw `No such lesson: ${a.key}`; return { head: drivingHead(l), body: l.body, tasks: l.tasks, problems: [], sources: l.sources }; }
    const l = studyLessons[file.split("-")[0]]?.[+i];
    if (!l) throw `${file}.json has no lesson ${i} now. Go back and reopen.`;
    return { head: studyHead(file, +i, l), body: l.body, tasks: l.tasks ?? [], problems: l.problems ?? [] };
  },
  learning_time: (a) => { if (!(a.min > 0 && a.min <= 60)) throw "That is no time for a lesson."; study.time[a.key] = (study.time[a.key] ?? 0) + a.min; },
  learning_mark: (a) => {
    if (a.kind === "unread") { study.read = study.read.filter((k: string) => k !== a.key); return; }
    const list = a.kind === "read" ? study.read : a.kind === "answer" ? study.answers : null;
    if (list) { if (!list.includes(a.key)) list.push(a.key); } else study.last[String(a.key).split(/[-#]/)[0]] = a.key;
  },
  theory_state: () => structuredClone(theory),
  theory_save: (a) => {
    if (a.test) { const d = new Date(), two = (n: number) => String(n).padStart(2, "0"); theory.tests.push({ at: `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())} ${two(d.getHours())}:${two(d.getMinutes())}`, ...a.test }); }
    for (const { id, right } of a.answers as { id: string; right: boolean }[]) { theory.answers[id] = ((theory.answers[id] ?? "") + (right ? "+" : "-")).slice(-5); if (!right || theory.again[id]) theory.again[id] = { due: isoDay(new Date(Date.now() + (right ? 3 : 1) * 86_400_000)), days: right ? 3 : 1, ease: 2.5 }; }
    return structuredClone(theory);
  },
  learning_course_new: (a) => {
    const name = oneLine(a.name), slug = name.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, " ").trim().replace(/ /g, "_") || "course";
    if (!name) throw "Give the course a name.";
    let id = `my_${slug}`;
    for (let n = 2; own.some((c) => c.id === id); n++) id = `my_${slug}_${n}`;
    own.push({ id, name, section: oneLine(a.section), at: 1, lessons: [] });
    return id;
  },
  learning_course_set: (a) => { const c = ownCourse(a.id); if (a.name != null) { if (!oneLine(a.name)) throw "Give the course a name."; c.name = oneLine(a.name); } if (a.section != null) c.section = oneLine(a.section); c.at++; },
  learning_course_remove: (a) => { const i = own.indexOf(ownCourse(a.id)), [c] = own.splice(i, 1); return keep(`learning/${c.name}.md`, c.name, () => own.splice(i, 0, c)); },
  learning_lesson_save: (a) => {
    const [cid, lid] = String(a.key).split("#"), c = ownCourse(cid), old = c.lessons.find((l) => l.id === lid);
    if (old && a.since != null && a.since !== c.at) throw "Changed on disk. Reload to see it.";
    const w = { title: oneLine(a.words.title), video: oneLine(a.words.video), text: tidyText(a.words.text), asks: a.words.asks.map((x: A) => ({ q: tidyText(x.q), answer: tidyText(x.answer) })).filter((x: A) => x.q || x.answer) };
    const id = lid || `t${++ownIds}`;
    if (old) Object.assign(old, w); else c.lessons.push({ id, ...w });
    return { key: `${cid}#${id}`, mtime: ++c.at };
  },
  learning_lesson_move: (a) => { const { course, i, l } = ownLesson(a.key); course.lessons.splice(i, 1); course.lessons.splice(Math.max(0, i + a.by), 0, l); course.at++; },
  learning_lesson_remove: (a) => { const { course, i, l } = ownLesson(a.key); course.lessons.splice(i, 1); course.at++; return keep(`learning/${course.name}.md`, l.title || "Lesson", () => { course.lessons.splice(i, 0, l); course.at++; }); },

  code_load: (a) => { const k = `${a.lang}/${a.id}`; return { text: codeFiles[k] ?? null, since: codeTimes[k] ?? 0 }; },
  code_save: (a) => { const k = `${a.lang}/${a.id}`; if (a.since !== (codeTimes[k] ?? 0)) throw "Changed on disk. Reload to see it."; codeFiles[k] = a.text; return (codeTimes[k] = (codeTimes[k] ?? 0) + 1); },
  code_skipped: () => skippedIds,
  code_skip: (a) => { if (!skippedIds.includes(a.id)) skippedIds.push(a.id); },
  code_run: (a) => /return/.test(a.answer) ? "PASS small" : "FAIL small: expected 3, got nil",
  code_ask: () => needKey() ?? "## Correctness\nThe function returns the sum. Good.\n## Next steps\n- Try a test with negative numbers.",

  life_people: () => people.map((p) => ({ ...p })),
  life_person_add: (a) => {
    const name = a.name.trim(), has = people.find((p) => p.name.toLowerCase() === name.toLowerCase()); // like the Rust
    if (has?.born) throw `There is already a birthday of ${has.name}. Use another name.`;
    if (has) { has.born = a.born; has.raw = personLine(has); } else people.push(person(name, "", a.born));
  },
  life_person_set: (a) => {
    const p = byLine(people, a); if (!p || p.raw !== a.raw) throw "The file changed. Reload and try again.";
    oldPeople[a.raw] = { ...p };
    Object.assign(p, { name: a.name.trim(), born: a.born });
    return (p.raw = personLine(p));
  },
  life_person_back: (a) => { const p = people.find((x) => x.raw === a.raw); if (!p) throw "The file changed. Nothing was taken back."; Object.assign(p, oldPeople[a.was]); },
  life_person_remove: (a) => [cut("people.md", people, a)],
  life_person_tag: (a) => { const p = byLine(people, a); if (!p || p.raw !== a.raw) throw "The file changed. Reload and try again."; p.relation = a.tag.trim(); return (p.raw = personLine(p)); },
  life_person_new: (a) => { const name = a.name.trim(), has = personBy(name); if (has) throw `${has.name} is on the list already. Use another name.`; people.push(person(name, "", "")); return name; },
  life_person_note: (a) => { const p = personBy(a.name); if (!p) throw "That person is not in the list any more"; if (a.since && a.since !== p.at) throw "Changed on disk. Reload to see it."; p.note = a.text; return ++p.at; },
  life_gift_add: (a) => giftsOf(a, (l) => { const text = a.text.trim(); if (l.some((g) => g.text.toLowerCase() === text.toLowerCase())) throw `${text} is on the list already.`; l.splice(a.at ?? l.length, 0, { text, done: !!a.done }); }),
  life_gift_set: (a) => giftsOf(a, (l) => { const g = l.find((x) => x.text === a.text); if (!g) throw "Changed on disk. Reload to see it."; Object.assign(g, a.new !== undefined ? { text: a.new.trim() } : {}, a.done !== undefined ? { done: a.done } : {}); }),
  life_gift_remove: (a) => giftsOf(a, (l) => { const i = l.findIndex((x) => x.text === a.text); if (i < 0) throw "Changed on disk. Reload to see it."; l.splice(i, 1); }),
  doubles_state: () => ({ ...doubles.state }),
  doubles_hold: (a) => { Object.assign(doubles.state, { on: !a.on, step: "look" }); },
  doubles_list: async () => {
    await wait(120);
    if (twins === "fail") throw "Your photos could not be read.";
    const loose = (g: A[][]) => g.filter((l) => !doubles.wants(l)).map((l) => doubles.there(l).map((i, n) => ({ ...i, stays: !n || n === 5 }))).filter((l) => l.length > 1);
    return { same: doubles.same.filter((s) => !doubles.wants(s.items) && !doubles.gone.has(s.items[0].key)).map((s) => ({ ...s, sure: !s.loses, items: doubles.there(s.items).map((i, n) => ({ ...i, stays: !n })) })).filter((s) => s.items.length > 1), near: loose(doubles.near), colour: loose(doubles.colour) };
  },
  doubles_moments: () => { // "2,3,4 9,10" = photos 2, 3 and 4 are one moment, 9 and 10 another; a number alone = so many moments
    const l = globalThis.localStorage?.getItem("mock.bursts") ?? "", key = (i: number) => album.library[i]?.key ?? "-";
    return /^\d+$/.test(l) ? Array.from({ length: +l }, (_, k) => Array.from({ length: 2 + (k % 5) }, (_, j) => key(k * 11 + j))) : l.split(" ").filter(Boolean).map((x) => x.split(",").map((i) => key(+i)));
  },
  doubles_count: () => { const l = doubles.same.filter((s) => !s.loses).flatMap((s) => s.items.slice(1)); return [l.length, l.reduce((n, i) => n + i.size, 0), doubles.same.length + doubles.near.length + doubles.colour.length]; },
  doubles_keep: (a) => { const k = a.keys.toSorted().join(); doubles.no = doubles.no.filter((x) => x !== k); if (!a.undo) doubles.no.push(k); },
  doubles_clean: async (a) => {
    await wait(a.picks.length > 20 ? 700 : 60);
    const go = a.picks.flatMap((p: A) => p.go).filter((k: string) => !doubles.gone.has(k));
    return { kept: go.map((k: string) => (doubles.gone.add(k), keepFile("photo", "02_Files/Pictures/Photos", () => doubles.gone.delete(k)))), added: [], n: go.length, stayed: 0 };
  },
  doubles_back: (a) => { for (const k of a.kept) { putBack[k]?.(); delete putBack[k]; } const back = new Set(a.kept); for (let i = binned.length; i--;) if (back.has(binned[i].kept)) binned.splice(i, 1); return 0; },
  scan_state: () => {
    const f = faces.state, t = things.state, all = 50_000, gone = (x: A) => Math.max(0, all - (x.step === "get" ? 0 : x.done)), todo = scanCase && !scanning.done ? +scanCase : Math.max(gone(t), gone(f));
    const of = gone(t) ? "things" : "faces", s = of === "things" ? t : f, base = { todo, all, fresh: !t.done && !f.done, of, done: s.done, sum: all, of_two: true, far: (Math.min(t.done, all) + 1.6 * Math.min(f.done, all)) / 2.6 / all, left: s.left * 8, away: scanning.speed === "away", why: scanCase && !scanning.on ? "battery" : "", problem: s.problem, mb: t.done ? 0 : 1698, speed: scanning.speed, auto: scanning.auto };
    return !todo ? { ...base, step: "" } : scanCase ? { ...base, step: scanning.on ? "look" : "wait" } : { ...base, step: !s.on ? "off" : s.step };
  },
  scan_start: () => {
    if (scanCase) { scanning.on = true; setTimeout(() => (scanning.done = true), 5000); return; }
    for (const [s, half] of [[things.state, { done: 15_000, left: 75 }], [faces.state, { done: 30_000, left: 34 }]] as const) {
      if (s.done >= 50_000) continue;
      Object.assign(s, { on: true, problem: "", step: s.done ? "look" : "get", all: s.done ? s.all : 100 });
      setTimeout(() => { if (s.on) { Object.assign(s, { step: "look", all: 50_000, ...half }); if (s === faces.state) faces.found = true; } }, 900);
    }
  },
  scan_speed: (a) => { scanning.speed = a.to; },
  scan_auto: (a) => { scanning.auto = a.on; },
  scan_stop: () => { things.state.on = faces.state.on = false; },
  things_find: (a) => { if (!things.state.done) throw "Life OS has not looked at your photos yet. The bell in the top bar starts the scan."; const keys = withThing(a.words), near = keys.length ? withThing("Sea").filter((k) => !keys.includes(k)) : []; return { keys: [...keys, ...near], sure: keys.length }; },
  things_groups: () => things.names.map((name, i) => ({ name, key: album.library[i]?.key ?? "", n: withThing(name).length })).filter((t) => t.n > 1).sort((a, b) => b.n - a.n),
  things_top: () => things.names.map((name, i) => ({ name, key: album.library[i]?.key ?? "", n: withThing(name).length })).filter((t) => t.n > 1),
  photos_long: () => album.library.filter((c) => /\.(mp4|mov)$/i.test(c.path)).map((c, i) => [c.key, 45 + ((i * 173) % 900)]),
  things_of: (a) => { const i = album.library.findIndex((c) => c.key === a.key); return i < 0 || !things.state.done ? [] : thingsIn(i); },
  faces_state: () => ({ ...faces.state }),
  faces_clear: () => { Object.assign(faces, { found: false, state: noFaces() }); for (const w of faces.all) { w.name = w.own; w.hidden = false; } },
  faces_page: () => facesNow(),
  faces_photos: (a) => photosOf(a.id),
  faces_named: () => facesNow().people.map((w) => ({ ...w, keys: photosOf(w.id).map((c) => c.key) })),
  faces_in: (a) => (faces.found ? faces.all.filter((w) => !w.hidden && w.photos > 0 && photosOf(w.id).some((c) => c.key === a.key)).slice(0, 4).map((w) => ({ id: w.id, name: w.name, face: `${String(w.id).padStart(16, "0")}:0` })) : []),
  faces_who: (a) => { const w = faces.all.find((x) => x.id === a.id); return w ? { id: w.id, name: w.name, photos: w.photos, face: `${String(w.id).padStart(16, "0")}:0` } : null; },
  faces_face: (a) => faceArt(a.face),
  faces_name: (a) => {
    faces.keep();
    const name = a.name.trim(), other = faces.all.find((x) => x.id !== a.id && x.name.toLowerCase() === name.toLowerCase()), me = faces.all.find((x) => x.id === a.id);
    if (!me) throw "These faces were sorted anew. Look again.";
    if (!personBy(name)) people.push(person(name, "", ""));
    if (other) { other.photos += me.photos; faces.all.splice(faces.all.indexOf(me), 1); return [other.id, faces.rev]; }
    me.name = personBy(name)!.name;
    return [me.id, faces.rev];
  },
  faces_same: (a) => { faces.keep(); const x = faces.all.find((w) => w.id === a.a)!, y = faces.all.find((w) => w.id === a.b)!; if (a.yes) { x.photos += y.photos; faces.all.splice(faces.all.indexOf(y), 1); } faces.asked = true; return faces.rev; },
  faces_not: (a) => { faces.keep(); const w = faces.all.find((x) => x.id === a.id)!; w.photos -= a.keys.length; w.not = [...(w.not ?? []), ...a.keys]; return faces.rev; },
  faces_hide: (a) => { faces.keep(); faces.all.find((w) => w.id === a.id)!.hidden = a.on; return faces.rev; },
  faces_unname: (a) => { faces.keep(); for (const w of faces.all) if (w.name.toLowerCase() === a.name.toLowerCase()) w.name = ""; return faces.rev; },
  faces_back: (a) => { if (a.rev !== faces.rev || !faces.was) throw "Something else changed since. Nothing was taken back."; faces.all = faces.was.all; faces.asked = faces.was.asked; faces.was = undefined; faces.rev++; },
  near_dates: nearAll,
  near_remove: (a) => { const p = papers.find((p) => p.until === a.date && [p.kind, p.country].filter(Boolean).join(", ") === a.name); if (!p) throw "The file changed. Reload and try again."; return cut("papers.md", papers, p); },
  life_trips: () => trips.map((t) => ({ place: "", places: [], ...t, steps: inOrder(steps[t.file] ?? []) })),
  life_trip_steps_add: (a) => { const all = (steps[a.file] ??= []); for (const s of a.steps as A[]) if (!all.some((x) => x.day === (s.day ?? "") && x.start === (s.start ?? "") && x.title === s.title)) all.push(stepOf(s)); },
  life_trip_step_set: (a) => { const s = steps[a.file]?.find((x) => x.raw === a.raw); if (!s) throw "The file changed. Reload and try again."; Object.assign(s, stepOf(a.step)); },
  life_trip_place: (a) => { const t = trips.find((x) => x.file === a.file)! as A, all: string[] = t.places ?? []; t.places = a.gone ? all.filter((x) => x !== a.place) : all.includes(a.place) ? all : [...all, a.place]; t.place = t.places[0] ?? ""; },
  travel_zone: () => "Europe/Lisbon",
  shopping_find: () => {
    if (noClaude()) throw noClaude();
    return online([
      { name: "Dell P2422H 24\" 1080p", price: "£95", shop: "CeX", state: "Used, grade B", why: "A good screen for the money. CeX gives five years of guarantee.", but: "60 Hz, so it is not for fast games.", link: "https://uk.webuy.com/product-detail?id=1" },
      { name: "LG 24MP400", price: "£140", shop: "CeX", state: "Used, grade A", why: "Light and thin, with good colours.", but: "Blacks look grey in a dark room.", link: "https://uk.webuy.com/product-detail?id=2" },
      { name: "HP E24 G4", price: "", shop: "CeX", state: "Used", why: "The cheapest one here with a stand that turns.", but: "", link: "https://uk.webuy.com/search?stext=hp%20e24%20g4" },
    ], "The prices are from today, but used ones go fast: look at the shop first.");
  },
  protein_find: () => {
    if (noClaude()) throw noClaude();
    return online([
      { name: "Impact Whey, vanilla", price: "£24.99", grams: 1000, protein: 80, costs: "£3.12", shop: "Myprotein", but: "Delivery is £3.99 under £45.", link: "https://example.com/whey" },
      { name: "Whey protein, chocolate", price: "£13.99", grams: 450, protein: 74, costs: "£4.20", shop: "Holland & Barrett", but: "", link: "https://example.com/hb" },
    ], "Tesco, Asda, Aldi and Sainsbury's do not show their prices to programs.");
  },
  travel_plan: (a) => {
    if (noClaude()) throw noClaude();
    const d = (n: number) => { const t = new Date(`${a.from || D(0)}T12:00`); t.setDate(t.getDate() + n); return isoDay(t); };
    return online([
      { day: d(1), start: "08:00", end: "10:00", title: "The castle on the hill", place: "Alfama", why: "The first train goes at eight and Tuesdays are the quietest. The forecast says 10% cloud then, and it closes in after eleven.", tip: "Book the train the day before.", link: "https://example.com/castle" },
      { day: d(1), start: "15:00", end: "17:30", title: "The sea in the wind", place: "Praia de Carcavelos", why: "The wind is strongest from three to five, with gusts of 45 km/h.", tip: "Red flags mean no swimming.", link: "" },
      { day: d(2), start: "17:45", end: "19:00", title: "The sea at sunset", place: "Boca do Inferno", why: "The sun sets at 18:43 and the cliff is in the sun until then.", tip: "Stay behind the rail when the waves are high.", link: "https://example.com/carcavelos" },
      { day: d(3), start: "09:00", end: "11:30", title: "The peacocks in the garden", place: "Jardim da Estrela", why: "They come down to eat in the morning, before it is hot.", tip: "", link: "" },
    ].map((s) => ({ line: 0, raw: "", done: false, ...s })), "Go up to the castle first: it is the only clear morning.");
  },
  date_ideas: (a) => {
    if (!a.free.length) throw "No evening is free in the next two weeks.";
    if (localStorage.getItem("mock.town") === "none") throw "Life OS does not know your town yet. Pick it in Updates, beside the weather.";
    const on = (n: number) => a.free[Math.min(n, a.free.length - 1)], o = a.seen.length ? 1 : 0;
    const made = [["Skating under the lights", "Somerset House", "The rink is outside and it stays dry that evening.", "A ticket is £12, book it the day before."], ["Late night at the museum", "Victoria and Albert Museum", "It is open until ten that day, and the evening is quiet.", "Free."], ["Dumplings and a walk through Chinatown", "Gerrard Street", "It rains until six and is dry after.", ""], ["Stars at the observatory", "Royal Observatory", "The sky is clear from eight.", "Tickets cost £10."]];
    return online([0, 1, 2].map((n) => ({ line: 0, raw: "", done: false, ...on(n), title: made[n + o][0], place: made[n + o][1], why: made[n + o][2], tip: made[n + o][3], link: "https://example.com/date" })));
  },
  life_trip_create: (a) => {
    if (a.to && !a.from) throw "Pick the day it starts too"; // like the Rust
    if (a.to && a.to < a.from) throw "The trip ends before it starts";
    const file = `trips/${a.name}.md`; trips.push({ file, name: a.name, from: a.from, to: a.to, packing: [], back: [], plan: "", mtime: 1 }); return file;
  },
  life_trip_set: (a) => {
    const t = trips.find((x) => x.file === a.file); if (!t) throw "That trip is gone. Reload.";
    const { name, from, to } = { ...t, ...a }; // like the Rust
    if (to && !from) throw "Pick the day it starts too";
    if (to && to < from) throw "The trip ends before it starts";
    Object.assign(t, { name: name.trim(), from, to: to || from });
  },
  life_trip_archive: (a) => putAway(trips, a.file, a.file.replace("/", "/archive/")),
  life_trip_plan: (a) => { const t = trips.find((x) => x.file === a.file); if (t) t.plan = a.plan; return 1; },
  life_lists: () => stamped(lists).sort((a, b) => a.name.localeCompare(b.name)),
  life_list_create: (a) => { const file = `lists/${a.name}.md`; touched.set(file, Date.now()); lists.push({ file, name: a.name, pinned: false, items: [] }); return file; },
  life_list_rename: (a) => { const l = lists.find((x) => x.file === a.file); if (!l) throw "That list is gone. Reload."; l.name = a.name.trim(); },
  life_list_archive: (a) => putAway(lists, a.file, a.file.replace("/", "/archive/")),
  life_list_pin: (a) => { const l = lists.find((x) => x.file === a.file); if (!l) throw "That list is gone. Reload."; l.pinned = a.on; },
  life_list_clear: (a) => { const l = lists.find((x) => x.file === a.file); if (!l) throw "That list is gone. Reload."; const was = l.items; l.items = was.filter((i) => !i.done); return keep(a.file, "ticked lines", () => (l.items = was)); },
  life_swap: (a) => {
    const n = notes.find((x) => `notes/${x.file}.md` === a.file), l = lists.find((x) => x.file === a.file);
    if (n) { const file = `lists/${n.file}.md`; lists.push({ file, name: n.title, pinned: n.pinned, items: n.body.split("\n").filter((s) => s.trim()).map((s) => item(s.replace(/^\s*[-*+]\s+(\[[ xX]\]\s*)?/, ""), /\[x\]/i.test(s))) }); return [file, putAway(notes, n.file, `notes/archive/${n.file}.md`)]; }
    if (!l) throw "That list is gone. Reload.";
    notes.unshift({ file: l.name, title: l.name, pinned: l.pinned, body: l.items.map((i) => i.text).join("\n"), modified: D(0), mtime: Date.now() });
    return [`notes/${l.name}.md`, putAway(lists, l.file, l.file.replace("/", "/archive/"))];
  },
  life_put_back: (a) => { if (!takeOut(a.kept)) throw "It is not there any more"; },
  life_check_add: (a) => { checks(a.file).push(item(a.text)); },
  life_check_set: (a) => { const it = sameLine(checks(a.file, a.line), a); it.done = a.done; it.raw = it.raw.replace(/\[[ x]\]/, a.done ? "[x]" : "[ ]"); },
  life_check_edit: (a) => { const it = byLine(checks(a.file, a.line), a); if (!it) throw "The file changed. Reload and try again."; Object.assign(it, { text: a.text, raw: `- [${it.done ? "x" : " "}] ${a.text}` }); },
  life_check_remove: (a) => cut(a.file, checks(a.file, a.line), a),
  calendar_cached_at: () => 0,
  library_subs: (a) => (/E1\.mp4$/.test(a.path) ? "WEBVTT\n\n00:00.000 --> 00:20.000\nA line of the first episode\n" : null),
  sponsor_find: async (a) => { await wait(300); return /Tiny Film/.test(a.path) ? [{ from: 3, to: 12, of: 20 }] : []; },
  intro_find: async (a) => { await wait(300); return /^Anime\//.test(a.path.replace(/^.*Media\//, "")) || /Tiny Film/.test(a.path) ? [3, 12] : null; },
  photo_preview: (a) => {
    const two = [...doubles.same.flatMap((s) => s.items), ...doubles.loose()].find((i) => i.key === a.key); if (two) return { path: two.thumb, w: 0, h: 0 };
    return { path: a.path, w: 0, h: 0 };
  },
  previews_back: () => null,
  previews_rest: () => knob("mock.saver") > 0,
  life_trip_back: (a) => { const t = trips.find((x) => x.file === a.file)!; t.back.push(...(a.things as string[]).filter((s) => !t.back.some((i) => i.text.toLowerCase() === s.toLowerCase())).map((s) => item(s))); },

  updates_today: () => { const e = paper.today(topicsOf(mockSettings.updates_topics), countriesOf(mockSettings.news_countries), (mockSettings.rss_feeds as string[]) ?? []); return e && { ...e, claude: noClaude() }; },
  updates_make: () => paper.begin([...topicsOf(mockSettings.updates_topics), ...countriesOf(mockSettings.news_countries)]),
  updates_more: (a) => paper.more(a.id),
  airing_today: () => paper.airs(),
  updates_less: (a) => paper.lessOf(a.topic, a.back),
  updates_keep: () => "Gift ideas",
  updates_weather: () => paper.weather(),
  updates_cities: () => paper.cities(),
  updates_set_cities: (a) => { paper.setCities(a.names); mockSettings = { ...mockSettings, weather_town: paper.cities()[0] ?? "" }; },
};

let readyLeft: ReturnType<typeof albumNow> | undefined;
// For looking at slow loading and full folders: localStorage "mock.slow" is a delay in ms on every answer, "mock.many" a number of photos (and a tenth as many clips).
// localStorage "mock.big" = "1": a library the size of the user's, with real-size pictures, to measure page changes. More than 1: that many photos.
// The pictures come from /bench (scripts/e2e/bench-serve.mjs, scripts/e2e/bench-pics.py).
function bigLibrary() {
  const at = (letter: string, i: number, of: number) => `/bench/${letter}${String(i % of).padStart(2, "0")}.jpg`;
  let seq = 0;
  const cover = (title: string) => { seq++; covers[slug(title)] = { poster: at("p", seq, 24), wide: at("w", seq, 6), v: seq }; return title; };
  const names = (word: string, n: number) => Array.from({ length: n }, (_, i) => cover(`${word} ${i + 1}`));
  const files = (dir: string, name: string, n: number, kind: string) => Array.from({ length: n }, (_, i) => libEntry(`${dir}/${name}/${i + 1}.${kind}`, `Part ${i + 1}`, "", kind, 3e8));
  library.movies = names("Big Movie", 40).map((n) => libEntry(`Movies/${n}.mp4`, n, "", "mp4", 9e8));
  library.series = names("Big Series", 25).map((n) => ({ name: n, items: files("Series", n, 8, "mp4") }));
  library.anime = names("Big Anime", 15).map((n) => ({ name: n, items: files("Anime", n, 12, "mp4") }));
  library.youtube = names("Big Video", 30).map((n, i) => ({ ...libEntry(`YouTube/${n}.mp4`, n, "", "mp4", 4e8), art: at("t", i, 24) }));
  library.manga = names("Big Manga", 20).map((n) => ({ name: n, items: files("Manga", n, 30, "cbz") }));
  library.comics = names("Big Comic", 12).map((n) => ({ name: n, items: files("Comics", n, 6, "cbz") }));
  marks.push({ rel: "Movies/Big Movie 1.mp4", pos: 1500, done: false }, { rel: "Manga/Big Manga 1/3.cbz", pos: 4, done: false });
  for (const [file, tag, word] of [["watch", "movie", "Planned Film"], ["games", "PC", "Planned Game"], ["reading", "manga", "Planned Manga"]]) shelves[file].push(...names(word, 30).map((n) => media(PLAN[file], n, tag)));
  for (const [kind, tag, word] of [["watched", "movie", "Seen Film"], ["read", "manga", "Seen Manga"], ["played", "", "Seen Game"]]) history[kind].push(...names(word, 60).map((n, i) => hist(n, tag, (i % 5) + 1, D(-i - 1))));
  for (const l of forYou) for (const p of l.picks) cover(p.title);
  const games = names("Big Installed", 400).map((name, i) => ({ name, source: "steam", shop: "steam", id: String(1000 + i), art: null, icon: null, wide: null, size: 0, app: `steam:${name}`, played: name }));
  handlers.games_installed = () => games;
  const thumbs = (kind: string, n: number) => Array.from({ length: n }, (_, k) => {
    const game = `Game ${(k % 42) + 1}`, name = `${game} ${kind} ${k}`;
    return { game, name, path: `/fake/${kind}/${name}.mp4`, size: 4e7 + k, mtime: Date.now() - k * 36e5, key: `${kind}${k}`.padStart(16, "0"), thumb: `${at("t", k, 24)}?k=${kind}${k}`, cloud: false };
  });
  gaming.clips = thumbs("clip", 700);
  gaming.shots = thumbs("shot", 190);
  notes.push(...Array.from({ length: 300 }, (_, i) => ({ file: `Big note ${i}`, title: `Big note ${i}`, body: `- [ ] First line ${i}\n- Second line with **bold** words\n\n${"A sentence of a made-up note about nothing. ".repeat(3 + (i % 9))}`, pinned: i < 4, modified: D(-i), mtime: 1 })));
  album.library = Array.from({ length: knob("mock.big") > 1 ? knob("mock.big") : 29000 }, (_, k) => {
    const m = Math.floor(k / 250), month = `${2026 - Math.floor(m / 12)}-${String(12 - (m % 12)).padStart(2, "0")}`;
    return { game: month, name: `IMG_${k}`, path: `/fake/${month}/IMG_${k}.jpg`, size: 1000 + k, mtime: Date.now() - k * 36e5, key: k.toString(16).padStart(16, "0"), thumb: `${at("t", k * 7, 24)}?k=${k}`, cloud: false, rel: "", target: "" };
  });
}

/** localStorage "mock.media" = the address of a folder with pictures (couple.webp wide, c-couple.webp tall, and so on): Watch and Read as they
    look with real covers. All titles are made up. */
function mediaWith(base: string) {
  if (base === "fail") return void (handlers.library_scan = () => { throw "The folder Media could not be read."; });
  if (base === "none") { for (const l of [library.movies, library.youtube, library.series, library.anime, library.manga, library.comics, marks, forYou, shelves.watch, shelves.reading, history.watched, history.read, tubes.sources]) l.length = 0; return; }
  const at = (title: string, pic: string) => { covers[slug(title)] = { poster: `${base}/c-${pic}.webp`, wide: `${base}/${pic}.webp`, v: 1 }; return title; };
  const all = (list: string[][]) => list.map(([title, pic]) => at(title, pic));
  const files = (dir: string, name: string, n: number, kind = "mp4", word = "Episode", sub = "") => Array.from({ length: n }, (_, i) => libEntry(`${dir}/${name}/${sub}${i + 1}.${kind}`, `${word} ${i + 1}`, sub, kind, 7e8));
  const film = library.movies[1], couple = library.series[1];
  library.movies = all([["The Long Burning", "burning"], ["Countdown", "count"], ["Blue Dress", "dress"], ["Far Side", "far"], ["Under the Mountain", "mount"], ["Captain Vero", "vero"], ["Behind the Rings", "rings"], ["The Last Keep", "keep"], ["Stone Gods", "stone"], ["Tideline", "tide"]]).map((n, i) => libEntry(`Movies/${n}.mp4`, n, "", "mp4", 1.4e9 + i * 2e8));
  library.movies.splice(6, 0, { ...film, name: at("Old Rip", "smoke") });
  library.series = [couple, ...all([["Deep Field", "deep"], ["Green Teeth", "jungle"], ["Northern Sky", "north"], ["King of the Valley", "king"]]).map((n, i) => ({ name: n, items: files("Series", n, 6 + i * 2) }))];
  at("The Couple", "couple"); at("Long Road", "parade"); at("Tiny Manga", "tiger"); at("Paper Tower", "floors"); at("Tiny Comic", "burning");
  library.anime = all([["Night Parade", "parade"], ["Moon District", "moon"], ["Tiger Family", "tiger"], ["Snow Road", "snow"]]).map((n, i) => ({ name: n, items: files("Anime", n, 12 + i) }));
  library.manga.push(...all([["Low Tide", "low"], ["Whirlpool", "whirl"], ["Reed Boat", "reed"], ["Iron Oath", "oath"]]).map((n) => ({ name: n, items: files("Manga", n, 40, "cbz", "Chapter") })));
  library.comics.push(...all([["Ring Runner", "orbit"], ["Night Grid", "grid"], ["Ember Vale", "ember"]]).map((n) => ({ name: n, items: files("Comics", n, 8, "cbz", "Issue") })));
  marks.push({ rel: "Movies/Far Side.mp4", pos: 2900, done: false }, { rel: "Anime/Moon District/3.mp4", pos: 700, done: false }, { rel: "Series/Deep Field/2.mp4", pos: 900, done: false }, { rel: "Manga/Iron Oath/1.cbz", pos: 20, done: true }, { rel: "Manga/Iron Oath/2.cbz", pos: 9, done: false }, { rel: "Comics/Ember Vale/4.cbz", pos: 7, done: false }, { rel: "Manga/Reed Boat/18.cbz", pos: 3, done: false }, { rel: "Manga/Whirlpool/6.cbz", pos: 12, done: false }, { rel: "Comics/Ring Runner/2.cbz", pos: 5, done: false }, marks.splice(marks.findIndex((m) => m.rel.endsWith("Season 1/4.mp4")), 1)[0]);
  shelves.watch = all([["Valley Farm", "farm"], ["Iron Oath", "oath"], ["Ember Vale", "ember"], ["Low Tide", "low"], ["Ring Runner", "orbit"]]).map((n, i) => media("To watch", n, i % 2 ? "show" : "movie"));
  shelves.reading = all([["Stone Gods", "stone"], ["Green Teeth", "jungle"], ["The Last Keep", "keep"]]).map((n) => media("To read", n, "manga"));
  history.watched = all([["Stone Gods", "stone"], ["Snow Road", "snow"], ["Reed Boat", "reed"], ["Night Grid", "grid"], ["Forty Floors Down", "floors"]]).map((n, i) => hist(n, i % 2 ? "series" : "movie", 5 - (i % 3), D(-i * 9 - 4)));
  history.read = all([["Moon District", "moon"], ["Tideline", "tide"], ["Blue Dress", "dress"], ["Northern Sky", "north"]]).map((n, i) => hist(n, "manga", 5 - (i % 3), D(-i * 9 - 4)));
  const pick = [["Whirlpool", "whirl"], ["Captain Flint", "vero"], ["Small Orbit", "orbit"], ["The Reed Cutter", "reed"], ["Red Mountain", "mount"], ["Paper Moon", "moon"], ["Old Valley", "king"], ["Glass Tide", "tide"], ["Night Harbour", "grid"]];
  for (const l of forYou.filter((l) => l.page !== "games")) l.picks.forEach((p: A, i: number) => { const [title, pic] = pick[(i * 2 + (l.kind === "anime" ? 1 : 0)) % pick.length]; p.title = at(l.from === "claude" ? title : `${title} II`, pic); });
}

// localStorage "mock.groups" is a number of projects, to look at Plan with one, a few and many. "mock.todos" is a number of to-dos, and "none" is a Plan with nothing in it.
function manyGroups(n: number) {
  const now = [...entries.projects, ...entries.work], names = ["Garden", "Spanish course", "New website", "Flat move", "Statistics class", "Choir", "Band", "Allotment"];
  while (now.length < n) {
    const k = now.length, title = `${names[k % names.length]} ${k}`;
    now.push({ file: `projects/${title}.md`, title, fields: { area: ["Home", "Course", "Work", "Fun"][k % 4] }, items: Array.from({ length: (k * 5) % 13 }, (_, i) => item(["Read the plan", "Call the office", "Exam: Part", "Due: Report", "Buy what is missing", "Send the photos to everyone who asked for them last week"][(i + k) % 6] + ` ${i + 1}`, i % 4 === 3, i % 3 ? D(i * 4 + k - 6) : null)) });
  }
  entries.projects.splice(0, entries.projects.length, ...now.slice(0, n).filter((e) => e.file.startsWith("projects/")));
  entries.work.splice(0, entries.work.length, ...now.slice(0, n).filter((e) => e.file.startsWith("work/")));
}

/** localStorage "mock.shots" = "2000": that many screenshots, of a wide, a long, a square and an old screen too. The names are made up. */
function manyShots(n: number) {
  const cv = document.createElement("canvas"), g = cv.getContext("2d")!, long = [[320, 180], [320, 200], [320, 180], [148, 320], [320, 180], [420, 180], [320, 180], [240, 180], [320, 180], [200, 200]];
  const pics = long.map(([w, h], i) => {
    Object.assign(cv, { width: w, height: h });
    g.fillStyle = `hsl(${i * 37} 45% 46%)`; g.fillRect(0, 0, w, h); g.fillStyle = `hsl(${i * 37} 45% 72%)`; g.fillRect(10, 10, w - 20, 26); g.fillRect(10, 48, w / 2, h - 58);
    return cv.toDataURL("image/jpeg", 0.8);
  });
  gaming.shots = Array.from({ length: n }, (_, k) => {
    const c = clip(["Moss Harbor", "Desktop", "Star Courier"][k % 3], `Shot ${k}`, "Tiny Game/shot one.png", "Screenshots", 4e6 + k, 0);
    return { ...c, path: `${c.path}?${k}&.png`, mtime: Date.now() - k * 7 * 36e5, key: `5${k.toString(16).padStart(15, "0")}`, thumb: pics[(k * 7) % 10] };
  });
}

/** localStorage "mock.clips" = "1": as many clips and games as the user has, some with a black picture. The names are made up.
    "2": most games have art too, as the Games page keeps it: a poster, or for every third game a wide picture. */
function manyClips() {
  const names = "Moss Harbor,Iron Lantern,Star Courier,Paper Kingdoms,Duskfall,Tiny Racers,Hollow Pines,Skyhook,Copper & Crow,Ninth Floor,Gravel Road,Neon Orchard,Bit Smith,Frostline,Lumen,Old Salt,Pocket Raiders,Quarry,Red Kite,Sable,Tin Soldiers Remastered Edition,Umbra,Velvet Run,Wild Acres,X-Ray Alley,Yonder,Zero Hour,Amber Deep,Bramble,Cinder Pass,Drift Bay,Echo Vale,Fathom,Glasshouse,Hearthwood,Inkwell,Juno".split(",");
  const counts = [131, 80, 62, 51, 44, 33, 27, 13, 12, 11, 9, 8, 7, 6, 6, 5, 5, 4, 3, 3, 2, 2, 2, ...Array(14).fill(1)];
  const cv = Object.assign(document.createElement("canvas"), { width: 320, height: 180 }), g = cv.getContext("2d")!;
  const pics = Array.from({ length: 24 }, (_, i) => {
    const sky = g.createLinearGradient(0, 0, 0, 180), night = i % 8 === 3; // a dark game, not a black picture
    sky.addColorStop(0, `hsl(${i * 47} 45% ${night ? 4 : 42}%)`); sky.addColorStop(1, `hsl(${i * 47 + 40} 55% ${night ? 12 : 68}%)`);
    g.fillStyle = sky; g.fillRect(0, 0, 320, 180);
    for (let k = 0; k < 9; k++) { g.fillStyle = `hsl(${i * 47 + 180} 30% ${night ? 9 : 24 + k * 3}%)`; g.fillRect(k * 38 - 6, 100 + ((i * 31 + k * 53) % 50), 34, 90); }
    g.fillStyle = night ? "#ffe9a8" : "#fff"; g.beginPath(); g.arc(60 + ((i * 37) % 200), 44, night ? 7 : 16, 0, 7); g.fill();
    return cv.toDataURL("image/jpeg", 0.7);
  });
  // Screenshots of another shape: a phone's, an old screen, a very wide one.
  const odd = [[100, 180], [240, 180], [420, 180]].map(([w, h], i) => { const o = Object.assign(document.createElement("canvas"), { width: w, height: h }); o.getContext("2d")!.fillStyle = `hsl(${i * 90 + 200} 45% 45%)`; o.getContext("2d")!.fillRect(0, 0, w, h); o.getContext("2d")!.drawImage(cv, 0, 60, 320, 120, 0, h / 3, w, h / 2); return o.toDataURL("image/jpeg", 0.7); });
  g.fillStyle = "#000"; g.fillRect(0, 0, 320, 180);
  const black = cv.toDataURL("image/jpeg", 0.7), two = (n: number) => String(n).padStart(2, "0");
  let k = 0;
  const make = (game: string, n: number, shots: boolean) => Array.from({ length: n }, (_, i) => {
    const at = new Date(Date.now() - ((k * 7919) % 700) * 864e5 - k * 61e3), desk = game === "Desktop";
    const stem = shots ? (desk ? "Screenshot" : game) : desk ? (i % 9 ? "Screen Recording" : "Clip") : i % 12 === 2 ? `${game} Recording` : game;
    const name = `${stem} ${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())} ${two(at.getHours())}-${two(at.getMinutes())}-${two(at.getSeconds())}`;
    const c = clip(game, name, shots ? "Tiny Game/shot one.png" : "Tiny Game/clip one.mp4", shots ? "Screenshots" : "Clips", 4e6 + k * 91e4, 0);
    return { ...c, path: `${c.path}?${k}&.${shots ? "png" : "mp4"}`, mtime: +at, key: (++k).toString(16).padStart(16, "0"), thumb: k % 13 === 5 && !shots ? black : shots && k % 4 === 2 ? odd[k % 3] : pics[(k * 5) % 24] };
  });
  const all = (shots: boolean) => [["Desktop", shots ? 90 : 118] as const, ...names.map((n, i) => [n, shots ? counts[i] >> 2 : counts[i]] as const)].flatMap(([n, c]) => make(n, c, shots)).sort((a, b) => b.mtime - a.mtime);
  gaming.clips = all(false);
  gaming.shots = all(true);
  if (knob("mock.clips") > 1) names.forEach((n, i) => {
    if (i % 7 === 6) return;
    const wide = i % 3 === 0, [w, h] = wide ? [960, 540] : [480, 720], hue = i * 61;
    Object.assign(cv, { width: w, height: h });
    const sky = g.createLinearGradient(0, 0, w, h);
    sky.addColorStop(0, `hsl(${hue} 60% 46%)`); sky.addColorStop(1, `hsl(${hue + 50} 55% 16%)`);
    g.fillStyle = sky; g.fillRect(0, 0, w, h);
    g.fillStyle = `hsl(${hue + 30} 65% 74%)`; g.beginPath(); g.arc(w * 0.62, h * 0.32, Math.min(w, h) * 0.17, 0, 7); g.fill(); // a face in the upper half, the title low
    g.fillStyle = "#fff"; g.font = `italic ${Math.min(w, h) * 0.13}px Georgia`; g.fillText(n, w * 0.07, h * 0.86, w * 0.86);
    const pic = cv.toDataURL("image/jpeg", 0.8);
    covers[slug(n)] = { poster: wide ? "" : pic, wide: wide ? pic : "", v: 1 };
  });
}

const knob = (k: string) => Number(localStorage.getItem(k)) || 0;

export function install() {
  mockWindows("main");
  Object.assign(handlers, discover);
  // The browser stands in for the desktop app, window buttons and all, unless it stands in for the phone (page.mjs --phone).
  (globalThis as { isTauri?: boolean }).isTauri = !/iPhone|Android/i.test(navigator.userAgent);
  const slow = knob("mock.slow"), many = knob("mock.many");
  for (let i = 0; i < many; i++) {
    const at = Math.floor((i / many) * 180), month = `${2025 - Math.floor(at / 12)}-${String(12 - (at % 12)).padStart(2, "0")}`; // newest first, like the scan
    album.library.push(photo(month, `BIG_${i}`, 400 + at * 30));
    if (i % 10 === 0) gaming.clips.push(clip(`Game ${i % 9}`, `big ${i}`, `Game ${i % 9}/big ${i}.mp4`, "Clips", 4389, i % 400));
  }
  if (many) album.library.sort((a, b) => b.game.localeCompare(a.game));
  if (knob("mock.big")) bigLibrary();
  if (knob("mock.groups")) manyGroups(knob("mock.groups"));
  for (let i = todos.length; i < knob("mock.todos"); i++) todos.push(item(`Small thing number ${i + 1}`, i % 5 === 4, i % 3 ? D((i * 7) % 90 - 5) : null));
  if (localStorage.getItem("mock.focus") === "none") focus.length = 0;
  for (let i = 0; i < knob("mock.focus"); i++) focus.push({ date: D(-(i % 400)), time: "15:00", minutes: 15 + ((i * 7) % 46), what: "" });
  if (localStorage.getItem("mock.todos") === "none") todos.length = entries.projects.length = entries.work.length = 0;
  if (knob("mock.clips")) manyClips();
  if (knob("mock.shots")) manyShots(knob("mock.shots"));
  // The journal: "mock.journal" = a number of days before today, or "none".
  if (localStorage.getItem("mock.journal") === "none") for (const d in journal) delete journal[d];
  for (let i = 1; i <= knob("mock.journal"); i++) if (i % 9) journal[D(-i)] ??= { text: `Day ${i}. ${["Soup and an early night.", "A long walk in the rain, then tea.", "Worked late. The train was full, and I slept late."][i % 3]}${i % 40 ? "" : "\nThe green lamp stood in the hall."}`, grateful: ["Tea", "", ""] };
  fillTubes();
  if (localStorage.getItem("mock.media")) mediaWith(localStorage.getItem("mock.media")!);
  if (localStorage.getItem("mock.documents") !== "none") secretPapers.list = [madePaper("Passport", "Passport or ID", D(130)), madePaper("Bank card", "Bank card", D(900)), madePaper("Blood test, spring", "Medical", "", "pdf"), madePaper("Travel insurance", "Insurance", D(-6), "pdf"), madePaper("Flat contract", "Contract", D(420), "pdf")];
  if (localStorage.getItem("mock.documents") === "far") { secretPapers.list.push({ ...madePaper("Bank card", "Bank card", D(900)), copy: true }); secretPapers.gone = [madePaper("Old letter", "", ""), madePaper("Gym contract", "Contract", "")]; }
  mockIPC(async (cmd, args) => {
    // JSON both ways, like the real IPC: Svelte state proxies go in, and pages get copies they cannot change the store through.
    const json = (v: unknown) => v instanceof ArrayBuffer ? v : (v === undefined ? null : JSON.parse(JSON.stringify(v)));
    const h = handlers[cmd];
    // Window and plugin commands do nothing in a browser.
    if (!h) return cmd === "plugin:window|is_maximized" ? false : null;
    if (slow && !/^(settings_get|settings_set)$/.test(cmd)) await wait(slow);
    const bad = await trouble(cmd);
    if (bad) return bad.rubbish;
    const asked = performance.now(), answer = h(json(args ?? {}));
    spent.push([asked, performance.now()]);
    const got = await answer, from = performance.now(), out = json(swell(cmd, (args ?? {}) as A, got));
    spent.push([from, performance.now()]);
    return out;
  }, { shouldMockEvents: true });
  Object.assign((window as unknown as { __TAURI_INTERNALS__: object }).__TAURI_INTERNALS__, { convertFileSrc: (file: string) => file }); // a made-up file is an address already
  // A command whose body is a file gets its words in the headers.
  const inside = (window as unknown as { __TAURI_INTERNALS__: { invoke: (cmd: string, args?: unknown, options?: { headers?: Record<string, string> }) => Promise<unknown> } }).__TAURI_INTERNALS__, plain = inside.invoke;
  Object.assign(inside, { convertFileSrc: (file: string, how: string) => (how === "bin" ? pcBin.picture(file) : file) });
  inside.invoke = (cmd, args, options) => { if (options?.headers) heads = options.headers; return plain(cmd, args, options); };
}
