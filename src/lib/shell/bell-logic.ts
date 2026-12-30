// What the bell in the top bar lists: all that the day still holds, grouped, and calm. Plain functions, no app calls, so tests/bell.test.mjs can run them.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { countdown } from "../overview/brief.ts";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { between } from "../plan-logic.ts";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { inWords, nearHref, nearNow, nearText, type Near } from "../near-logic.ts";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { bellLine, type Due } from "../documents/logic.ts";

/** One line in the bell. `key` is what a dismiss remembers: it changes when the thing itself changes, so a new one shows again.
    `calm`: nice to know. It never counts, comes without a word, and goes once it was opened. `task`: a tick does it, `habits`: the ones to tick.
    `done`: ticked a moment ago, it stays until the bell is shut. */
export type Item = {
  key: string; group: "now" | "today" | "pc"; calm?: true; title: string; sub: string; href: string; icon?: string;
  kind: "event" | "birthday" | "dates" | "document" | "backup" | "due" | "habits" | "reset" | "journal" | "cleaning" | "deadline" | "trip" | "weather" | "updates" | "free" | "paper";
  task?: Todo; habits?: string[]; done?: true; all?: string[];
};
type Todo = { file: string; line: number; raw: string; text: string; done: boolean; date: string | null; goal?: string };
export type Now = {
  now: Date; today: string;
  events: { id: string; title: string; start: string; all_day: boolean }[];
  births: { name: string; days: number; date: string }[];
  dates?: Near[]; // papers that end
  papers?: Due[]; // days on which a document ends, and nothing about which one
  failed?: number; // since when the daily backup does not work, in ms. 0: it does
  tasks?: Todo[]; habits?: { left: string[]; of: number }; kept?: string[]; // `kept`: what was ticked while the bell is open: habits by name, to-dos by `todoKey`
   reset?: number | null; journal?: boolean; // `journal`: he writes one, and not yet today
  cleaning?: number;
  deadline?: { name: string; date: string; href: string } | null; trip?: { name: string; from: string } | null;
  moved?: { was: string; country: string } | null; // the laptop came into another country
  weather?: { code: number; min: number; max: number } | null;
  apps?: { doing: string; ready: string[]; names: string[] }; // new versions: the one that goes in now, and the ids that wait
  free?: { title: string; until: string }[]; minutes?: number; // `minutes`: today's Updates, not opened yet
  off: (href: string) => boolean; // a page hidden in Settings sends nothing
};

const SOON = 60 * 60_000; // an event is near an hour before it starts
const FAILED = 3; // days: one bad day is no reason to say it
const TODOS = 5; // so many stand here with their tick, the rest is one line
const hm = (d: Date) => `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
const day = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
const many = (n: number, one: string, more = `${one}s`) => `${n} ${n === 1 ? one : more}`;
export const todoKey = (x: { file: string; text: string; date: string | null }) => `${x.file}|${x.date}|${x.text}`;
/** The words of the weather that change what he takes with him. */
export const wet = (code: number) => (code >= 95 ? "Thunder" : (code >= 71 && code <= 77) || code === 85 || code === 86 ? "Snow" : code >= 51 && code <= 82 ? "Rain" : "");

/** Most urgent first: what starts now, what the day holds, then this PC. Scripts are not here: they come with their own Run and Don't run. */
export function items(o: Now): Item[] {
  const out: Item[] = [], ms = o.now.getTime(), h = o.now.getHours(), add = (i: Item) => out.push(i);
  const words = (date: string) => cap(inWords(date, o.today)), t = o.today;
  let tomorrow = false;
  for (const e of [...o.events].sort((a, b) => +new Date(a.start) - +new Date(b.start))) {
    const at = new Date(e.start), left = at.getTime() - ms, here = day(at) === t, href = `/calendar/day/?day=${day(at)}`, key = `event ${e.id} ${e.start}`;
    if (e.all_day) { if (here) add({ key, group: "today", calm: true, kind: "event", title: e.title, sub: "All day", href }); continue; }
    if (left <= -60_000) continue;
    if (left <= SOON) add({ key, group: "now", kind: "event", title: e.title, sub: left < 60_000 ? "Starts now" : `Starts ${countdown(left)}`, href });
    else if (here) add({ key: `later ${key}`, group: "today", calm: true, kind: "event", title: e.title, sub: left < 3 * SOON ? `${hm(at)}, ${countdown(left)}` : hm(at), href });
    else if (h >= 20 && !tomorrow) { tomorrow = true; add({ key: `later ${key}`, group: "today", calm: true, kind: "event", title: e.title, sub: `Tomorrow, ${hm(at)}`, href }); }
  }
  for (const b of o.births) {
    if (b.days >= 0 && b.days <= 1) add({ key: `birthday ${b.name} ${t} ${b.days}`, group: "today", kind: "birthday", title: `${b.name}'s birthday`, sub: b.days ? "Tomorrow" : "Today", href: `/calendar/day/?day=${b.date}`, icon: "/people" });
  }
  const kept = o.kept ?? [], due = (o.tasks ?? []).filter((x) => x.date && x.date <= t && (!x.done || kept.includes(todoKey(x)))).sort((a, b) => a.date!.localeCompare(b.date!));
  for (const x of due.slice(0, TODOS)) add({ key: `due ${t} ${todoKey(x)}`, group: "today", kind: "due", title: x.text, sub: x.date === t ? x.goal || "Today" : words(x.date!), href: "/plan", task: x, ...(x.done ? { done: true as const } : {}) });
  if (due.length > TODOS) add({ key: `due ${t} more`, group: "today", kind: "due", title: `${due.length - TODOS} more to do`, sub: "", href: "/plan" });
  if (o.reset) add({ key: `reset ${t}${h >= 18 ? " evening" : ""}`, group: "today", kind: "reset", title: "It's Sunday: the reset", sub: `${many(o.reset, "step")} left`, href: "/journal/reset" });
  // The day has time for them. From five o'clock on they count.
  if (o.habits && (o.habits.left.length || kept.some((k) => !k.includes("|")))) add({ key: `habits ${t}${h >= 17 ? " evening" : ""}`, group: "today", ...(h < 17 ? { calm: true as const } : {}), kind: "habits", title: !o.habits.left.length ? "All habits done" : h >= 17 ? `${many(o.habits.left.length, "habit")} left today` : "Habits", sub: `${o.habits.of - o.habits.left.length} of ${o.habits.of} done`, href: "/overview/habits", habits: [...new Set([...o.habits.left, ...kept.filter((k) => !k.includes("|"))])] });
  if (o.journal && h >= 20) add({ key: `journal ${t}`, group: "today", kind: "journal", title: "Write about today", sub: "", href: "/journal" });
  if (o.cleaning) add({ key: `cleaning ${t}`, group: "today", calm: true, kind: "cleaning", title: "Cleaning", sub: `${many(o.cleaning, "job")} due`, href: "/wellbeing/self-care" });
  const to = o.deadline ? between(t, o.deadline.date) : -1;
  if (o.deadline && to >= 0 && to <= 7) add({ key: `deadline ${o.deadline.name} ${o.deadline.date} ${to > 3 ? "week" : to}`, group: "today", ...(to > 3 ? { calm: true as const } : {}), kind: "deadline", title: o.deadline.name, sub: `Due ${inWords(o.deadline.date, t)}`, href: o.deadline.href, icon: "/plan" });
  for (const n of nearNow(o.dates ?? [], t)) add({ key: `dates ${n.kind} ${n.name} ${n.date} ${n.stage}`, group: "today", kind: "dates", title: nearText(n, t), sub: words(n.date), href: nearHref(n) });
  const paper = bellLine(o.papers ?? [], t);
  if (paper) add({ ...paper, group: "today", kind: "document", href: "/photos/albums/documents" });
  if (o.moved && !o.off("/travel")) add({ key: `moved ${o.moved.country}`, group: "today", kind: "trip", title: `You are in ${o.moved.country} now`, sub: "Make a travel plan?", href: "/travel" });
  const away = o.trip ? between(t, o.trip.from) : -1;
  if (o.trip && away >= 0 && away <= 14) add({ key: `trip ${o.trip.name} ${away > 7 ? "far" : away > 1 ? "week" : away}`, group: "today", ...(away > 1 ? { calm: true as const } : {}), kind: "trip", title: o.trip.name, sub: words(o.trip.from), href: "/travel" });
  const sky = o.weather && h < 17 ? wet(o.weather.code) : "";
  if (sky) add({ key: `weather ${t} ${sky}`, group: "today", calm: true, kind: "weather", title: `${sky} today`, sub: `${Math.round(o.weather!.min)} to ${Math.round(o.weather!.max)}°`, href: "/updates" });
  if (o.minutes) add({ key: `paper ${t}`, group: "today", calm: true, kind: "paper", title: "Today's Updates", sub: `${o.minutes} min to read`, href: "/updates" });
  for (const g of (o.free ?? []).filter((g) => g.until === t || g.until === day(new Date(ms + 864e5)))) add({ key: `free ${g.title} ${g.until}`, group: "today", ...(g.until === t ? {} : { calm: true as const }), kind: "free", title: `${g.title} is free`, sub: g.until === t ? "Last day" : "Until tomorrow", href: "/games/discover", icon: "/games" });
  if (o.apps?.doing) add({ key: `updating ${o.apps.doing}`, group: "pc", calm: true, kind: "updates", title: `Updating ${o.apps.doing}`, sub: "", href: "/pc/apps" });
  else if (o.apps?.ready.length) add({ key: `updates ${o.apps.names.join(" ")}`, group: "pc", calm: true, kind: "updates", title: o.apps.names.length === 1 ? `${o.apps.names[0]} has a new version` : `${o.apps.names.length} apps have a new version`, sub: o.apps.names.length === 1 ? "" : `${o.apps.names.slice(0, 3).join(", ")}${o.apps.names.length > 3 ? " and more" : ""}`, href: "/pc/apps", all: o.apps.ready });
  // Put away, it comes back a week later.
  const bad = o.failed ? Math.floor((ms - o.failed) / 864e5) : 0;
  if (bad >= FAILED) add({ key: `backup ${Math.floor(ms / (7 * 864e5))}`, group: "pc", kind: "backup", title: "The backup does not work", sub: `Not for ${bad} days`, href: "/settings#s-data" });
  return out.filter((i) => !o.off(i.href.split("?")[0])).sort((a, b) => GROUPS.indexOf(a.group) - GROUPS.indexOf(b.group));
}
const GROUPS = ["now", "today", "pc"];
/** Good to know, and nothing to do: it stands in the second column. */
export const aside = (i: Item) => i.group === "pc" || (!!i.calm && i.kind !== "habits");

/** What the pill said (said.rs). `shown` is false when a game or a film kept it away. */
export type Said = { topic: string; kind: string; title: string; line: string; page: string; at: number; shown: boolean; /** Life OS was in front, so its own window says it */ here?: boolean };

/** "Earlier": today's and yesterday's, newest first, one line for each topic. */
export function earlier(all: Said[], now: Date, most = 12): Said[] {
  const from = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1).getTime(), had = new Set<string>();
  return all.filter((s) => s.at >= from && !had.has(s.topic) && !!had.add(s.topic)).slice(0, most);
}

/** The ones the pill never showed since the bell was last open. */
export const missed = (list: Said[], seen: number) => list.filter((s) => !s.shown && s.at > seen).length;

/** What the pill left to the window, not older than a minute and not said by it yet. The oldest first: each gets its turn. */
export const large = (all: Said[], told: number, now: number) => all.filter((s) => s.here && s.at > told && now - s.at < 60_000).pop();

/** The keys that are new since the last look. The first look tells nothing: what was there when the window opened is not news. */
export const fresh = (before: Set<string> | null, keys: string[]) => (before ? keys.filter((k) => !before.has(k)) : []);

/** Dismissed keys, newest last, cut to a length so the list never grows for ever. */
export const dismissed = (old: string[], key: string, keep = 60) => [...old.filter((k) => k !== key), key].slice(-keep);
