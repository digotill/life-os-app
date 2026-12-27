// What the bell in the top bar lists. Plain functions, no app calls, so tests/bell.test.mjs can run them.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { countdown } from "../overview/brief.ts";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { inWords, nearHref, nearNow, nearText, type Near } from "../near-logic.ts";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { bellLine, type Due } from "../documents/logic.ts";

/** One line in the bell. `key` is what a dismiss remembers: it changes when the thing itself changes, so a new one shows again. */
export type Item = { key: string; kind: "script" | "event" | "journal" | "habits" | "birthday" | "dates" | "document" | "backup" | "setup"; title: string; sub: string; href: string };
export type Now = {
  now: Date; today: string;
  events: { id: string; title: string; start: string; all_day: boolean }[];
  journalToday: boolean; habitsLeft: string[];
  births: { name: string; days: number; date: string }[];
  dates?: Near[]; // papers that end
  papers?: Due[]; // days on which a document ends, and nothing about which one
  setup?: string[]; // the steps of Start here that are left
  backup: number | null; backupKnown: boolean; // when the last one was made, in ms
  off: (href: string) => boolean; // a page hidden in Settings sends nothing
};

const SOON = 60 * 60_000; // an event shows an hour before it starts
const EVENING = 18;
export const BACKUP_DAYS = 14;

/** Most urgent first. Scripts are not here: they come with their own Run and Don't run. */
export function items(o: Now): Item[] {
  const out: Item[] = [], ms = o.now.getTime(), late = o.now.getHours() >= EVENING;
  for (const e of o.events) {
    const left = new Date(e.start).getTime() - ms;
    if (!e.all_day && left > -60_000 && left <= SOON) out.push({ key: `event ${e.id} ${e.start}`, kind: "event", title: e.title, sub: left < 60_000 ? "Starts now" : `Starts ${countdown(left)}`, href: "/" });
  }
  for (const b of o.births) {
    if (b.days >= 0 && b.days <= 1) out.push({ key: `birthday ${b.name} ${o.today} ${b.days}`, kind: "birthday", title: `${b.name}'s birthday`, sub: b.days ? "Tomorrow" : "Today", href: `/calendar/day/?day=${b.date}` });
  }
  for (const n of nearNow(o.dates ?? [], o.today)) {
    const words = inWords(n.date, o.today);
    out.push({ key: `dates ${n.kind} ${n.name} ${n.date} ${n.stage}`, kind: "dates", title: nearText(n, o.today), sub: words[0].toUpperCase() + words.slice(1), href: nearHref(n) });
  }
  const paper = bellLine(o.papers ?? [], o.today);
  if (paper) out.push({ ...paper, kind: "document", href: "/plan/documents" });
  if (late && !o.journalToday) out.push({ key: `journal ${o.today}`, kind: "journal", title: "Write today's journal", sub: "Not written yet", href: "/journal" });
  const h = o.habitsLeft;
  if (late && h.length) out.push({ key: `habits ${o.today}`, kind: "habits", title: h.length === 1 ? "1 habit left today" : `${h.length} habits left today`, sub: h.slice(0, 3).join(", ") + (h.length > 3 ? ` and ${h.length - 3} more` : ""), href: "/overview/habits" });
  if (o.backupKnown) {
    const days = o.backup === null ? null : Math.floor((ms - o.backup) / 864e5);
    if (days === null || days >= BACKUP_DAYS) out.push({ key: `backup ${o.backup ?? "none"} ${Math.floor(ms / (7 * 864e5))}`, kind: "backup", title: days === null ? "No backup yet" : "Your backup is old", sub: days === null ? "Make the first one in Settings" : `The last one is ${days} days old`, href: "/settings#s-data" });
  }
  const s = o.setup ?? [];
  if (s.length) out.push({ key: `setup ${s.length}`, kind: "setup", title: `Setup, ${s.length} left`, sub: s[0], href: "/settings/start" });
  return out.filter((i) => !o.off(i.href));
}

/** What the pill said (said.rs). `shown` is false when a game or a film kept it away. */
export type Said = { topic: string; kind: string; title: string; line: string; page: string; at: number; shown: boolean };

/** "Earlier": today's and yesterday's, newest first, one line for each topic. */
export function earlier(all: Said[], now: Date, most = 12): Said[] {
  const from = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1).getTime(), had = new Set<string>();
  return all.filter((s) => s.at >= from && !had.has(s.topic) && !!had.add(s.topic)).slice(0, most);
}

/** The ones the pill never showed since the bell was last open. */
export const missed = (list: Said[], seen: number) => list.filter((s) => !s.shown && s.at > seen).length;

/** The pill says this line itself, while its switch in Settings is on. */
export const onPill = (key: string, says: Record<string, boolean>) => { const word = key.split(" ")[0], kind = word === "dates" ? "todo" : word; return ["script", "event", "birthday", "todo"].includes(kind) && says[kind] !== false; };

/** It only stands in the list: no small message comes up for it, because others may look at the screen. */
export const quiet = (key: string) => key.startsWith("document ");

/** The keys that are new since the last look. The first look tells nothing: what was there when the window opened is not news. */
export const fresh = (before: Set<string> | null, keys: string[]) => (before ? keys.filter((k) => !before.has(k)) : []);

/** Three calls a day: what can wait comes together at these hours, as in remind.rs. Only an event comes at once. */
const CALLS = [9, 14, 20];
export const canWait = (key: string) => !key.startsWith("event ");
/** A call came between two looks. */
export const called = (before: Date, now: Date) => CALLS.some((h) => { const at = new Date(now).setHours(h, 0, 0, 0); return +before < at && at <= +now; });

/** Dismissed keys, newest last, cut to a length so the list never grows for ever. */
export const dismissed = (old: string[], key: string, keep = 60) => [...old.filter((k) => k !== key), key].slice(-keep);
