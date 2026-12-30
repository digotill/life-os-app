// Search that does things: "add milk", "start 25 minutes", "tick read". Only reads the words and says what Enter would do; do.ts does it.
// The words are those of the spoken ones in capture.rs. No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { typedDay } from "../typed-day.ts";
// @ts-expect-error the same
import { fmtDate } from "../fmt.ts";
// @ts-expect-error the same
import { place } from "../shopping/place.ts";
// @ts-expect-error the same
import { isLink } from "../home/home-logic.ts";
// @ts-expect-error the same
import { alarmWords, short, timerWords } from "../alarms/logic.ts";

type Line = { text: string; done: boolean; date: string | null };
export type Act<T extends Line = Line> = { label: string; where: string; /** its page: a hidden one is not offered */ href: string } & (
  | { kind: "grocery"; items: string[] }
  | { kind: "shop"; /** what goes to the groceries */ items: string[]; /** `album` "" waits on the page for one */ things: { name: string; album: string }[] }
  | { kind: "todo"; text: string; date: string }
  | { kind: "list"; file: string; name: string; text: string }
  | { kind: "focus"; minutes: number; what: string }
  | { kind: "timer"; secs: number }
  | { kind: "alarm"; time: string; name: string }
  | { kind: "open" }
  | { kind: "habit"; name: string }
  | { kind: "done"; item: T }
  | { kind: "find"; words: string }
  | { kind: "event"; title: string; /** as Date.toISOString gives them */ start: string; end: string; /** the whole day: `2027-01-10` and the day after */ allDay?: boolean }
  | { kind: "money"; date: string; amount: number; what: string; /** no statement will have it */ cash?: true }
  | { kind: "note"; title: string; body: string }
  | { kind: "make" }
  | { kind: "ask"; words: string }
);
/** What the files say, read when a verb needs it. */
export type Known<T extends Line = Line> = { habits: string[]; /** those of today */ ticked: string[]; todos: T[]; lists: { file: string; name: string }[]; /** those of Shopping */ albums: { name: string; role: string }[]; /** the groceries: an open one is not added twice, and one of before is food */ food?: { text: string; done: boolean }[] };

export type Said = { verb: "buy" | "add" | "todo" | "tick"; rest: string } | { verb: "start"; minutes: number; rest: string }
  | { verb: "timer"; secs: number } | { verb: "alarm"; time: string; name: string };

/** "Add this into my calendar: coffee 3:40" and "put lunch on Friday in my diary": what goes there. Null when the calendar is not named. */
export function forCalendar(q: string): string | null {
  const s = q.trim().replace(/\s+/g, " "), where = String.raw`(?:in|into|to|on|onto)\s+(?:my|the)\s+(?:calendar|diary|agenda)`;
  const front = new RegExp(String.raw`^(?:please\s+|can you\s+|could you\s+)*(?:add|put|write|save)(?:\s+(?:this|that|it|these))?\s+${where}(?:\s*[.,:;–-]\s*|\s+)(.+)$`, "i").exec(s);
  const back = front ?? new RegExp(String.raw`^(?:please\s+|can you\s+|could you\s+)*(?:add|put|write|save)\s+(.+?)\s+${where}(?:\s+please)?[.!]?$`, "i").exec(s);
  return back ? back[1].replace(/[.!]$/, "").trim() : null;
}

/** The thing that is asked for, or null when the words are only a search. A verb alone is a search too. */
export function said(q: string): Said | null {
  const s = q.trim().replace(/\s+/g, " "), start = /^(?:start|focus)(?: for)? (\d{1,3}) ?(?:m|mins?|minutes?)?(?: (?:on|for|of) (.+))?$/i.exec(s);
  if (start) return +start[1] >= 1 && +start[1] <= 180 ? { verb: "start", minutes: +start[1], rest: start[2] ?? "" } : null;
  const secs = timerWords(s), alarm = secs ? null : alarmWords(s);
  if (secs) return { verb: "timer", secs };
  if (alarm) return { verb: "alarm", ...alarm };
  if (forCalendar(q)) return null; // guess.ts reads those
  const m = /^(add|buy|to-?do|remind me to|tick):? (.+)$/i.exec(s);
  if (!m) return null;
  const verb = m[1].toLowerCase();
  return { verb: verb === "add" || verb === "buy" || verb === "tick" ? verb : "todo", rest: m[2] };
}

/** Whether the files have to be read before the answer is known. */
export const needs = (s: Said | null) => !!s && (s.verb === "tick" || s.verb === "add" || s.verb === "buy");

export const plain = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().trim();
/** The to-do that a found line of todo.md is, so it can be ticked there. `line` counts from 1. None when it is not sure which one: two of the same words, or a line that was cut. */
export function todoOf<T extends { line: number; raw: string }>(text: string, line: number, todos: T[]): T | undefined {
  const same = todos.filter((t) => t.raw.replace(/^\s*[-*+]\s+(?:\[[ xX]\]\s+)?/, "").trim() === text.trim());
  return same.length > 1 ? same.find((t) => t.line === line - 1) : same[0];
}
/** Each typed word starts a word of the name: "read" is "Read 10 pages" and not "Bake bread". */
function fits(name: string, words: string) {
  const have = plain(name).split(/[^\p{L}\p{N}]+/u);
  return plain(words).split(/[^\p{L}\p{N}]+/u).filter(Boolean).every((w) => have.some((h) => h.startsWith(w)));
}
const GROCERIES = /^(?:the |my )?grocer(?:y|ies)(?: list)?$/i, SHOPPING = /^(?:the |my )?shopping(?: list)?$/i, TODOS = /^(?:the |my )?to-?dos?(?: list)?$/i;
export const quote = (s: string) => `\u201c${s}\u201d`;

/** What Enter can do, the best one first. `ask`: the words fit more than one thing just as well, so none is picked. */
export function acts<T extends Line>(s: Said | null, known: Known<T> | null, now: Date, running = false, off: (href: string) => boolean = () => false): { list: Act<T>[]; ask: boolean } {
  if (!s) return { list: [], ask: false };
  const only = (list: Act<T>[], ask = false) => { const l = list.filter((a) => !off(a.href)); return { list: l, ask: ask && l.length > 1 }; };
  if (s.verb === "start") {
    const href = "/plan/focus", n = `${s.minutes} ${s.minutes === 1 ? "minute" : "minutes"}`;
    return only([running ? { kind: "open", label: "A focus timer runs already. Open it", where: "", href }
      : { kind: "focus", minutes: s.minutes, what: s.rest, label: `Start ${n} of focus${s.rest ? ` on ${quote(s.rest)}` : ""}`, where: "", href }]);
  }
  if (s.verb === "timer") return only([{ kind: "timer", secs: s.secs, label: `Start a timer, ${short(s.secs)}`, where: "", href: "/plan/clock" }]);
  if (s.verb === "alarm") return only([{ kind: "alarm", time: s.time, name: s.name, label: `Set an alarm for ${s.time}${s.name ? `, ${quote(s.name)}` : ""}`, where: "", href: "/plan/clock" }]);
  if (s.verb === "tick") {
    if (!known) return only([]);
    const habits = known.habits.filter((h) => !known.ticked.includes(h)), todos = known.todos.filter((t) => !t.done);
    const pick = (ok: (name: string) => boolean): Act<T>[] => [
      ...habits.filter(ok).map((name) => ({ kind: "habit" as const, name, label: `Tick ${quote(name)} for today`, where: "Habit", href: "/overview/habits" })),
      ...todos.filter((t) => ok(t.text)).map((item) => ({ kind: "done" as const, item, label: `Tick ${quote(item.text)}`, where: "To-do", href: "/plan" })),
    ];
    const same = pick((n) => plain(n) === plain(s.rest)), open = (same.length ? same : pick((n) => fits(n, s.rest))).slice(0, 8);
    const was = known.ticked.find((h) => fits(h, s.rest));
    return only(open.length || !was ? open : [{ kind: "open", label: `${quote(was)} is ticked already`, where: "Habit", href: "/overview/habits" }], true);
  }
  const last = s.rest.toLowerCase().lastIndexOf(" to "), mine = s.verb !== "todo" && last > 0 && TODOS.test(s.rest.slice(last + 4).trim()); // "add call the bank to my to-do list"
  const t = typedDay(mine ? s.rest.slice(0, last) : s.rest, now);
  const day = t.date && fmtDate(new Date(`${t.date}T12:00`), { weekday: "short", day: "numeric", month: "short" });
  const todo: Act<T> = { kind: "todo", text: t.text, date: t.date, label: `Add ${quote(t.name)} as a to-do${day ? `, ${day}${t.time && ` ${t.time}`}` : ""}`, where: "", href: "/plan" };
  if (s.verb === "todo" || mine) return only([todo]);
  const albums = known?.albums ?? [], href = "/shopping";
  const split = (words: string) => (isLink(words) ? [words.trim()] : words.split(/,| & | and /i).map((x) => x.trim()).filter(Boolean));
  /** Each thing goes where its name fits, or all of them to `to`. */
  const buy = (words: string, to?: { name: string; role: string }): Act<T>[] => {
    const items: string[] = [], things: { name: string; album: string }[] = [];
    for (const name of split(words)) {
      const p = to ? { groceries: to.role === "groceries", album: to.name } : isLink(name) ? { groceries: false, album: "" } : place(name, albums);
      if (p.groceries) items.push(name); else things.push({ name, album: p.album });
    }
    const into = new Map<string, string[]>(items.length ? [["the groceries", items]] : []);
    for (const t of things) into.set(t.album || "Shopping", [...(into.get(t.album || "Shopping") ?? []), t.name]);
    const label = `Add ${[...into].map(([name, all]) => `${all.map(quote).join(", ")} to ${name}`).join(" and ")}`;
    return !into.size ? [] : things.length ? [{ kind: "shop", items, things, label, where: "", href }] : [{ kind: "grocery", items, label, where: "", href }];
  };
  const find: Act<T> = { kind: "find", words: s.rest, label: `Find ${quote(s.rest)}`, where: "", href: "" };
  // "add padella to restaurants": the last " to " that names a list.
  const at = last, what = s.rest.slice(0, at).trim(), into = s.rest.slice(at + 4).trim();
  if (at > 0 && GROCERIES.test(into)) return only(buy(what, { name: "", role: "groceries" }));
  if (at > 0 && SHOPPING.test(into)) return only(buy(what));
  const album = at > 0 ? albums.find((a) => plain(a.name) === plain(into.replace(/^(?:the|my) | (?:list|album)$/gi, ""))) : undefined;
  if (album) return only([...buy(what, album), find]);
  const named = at > 0 && known ? known.lists.filter((l) => fits(l.name, into.replace(/^(?:the|my) | list$/gi, ""))) : [];
  const lists = named.map((l): Act<T> => ({ kind: "list", file: l.file, name: l.name, text: what, label: `Add ${quote(what)} to ${l.name}`, where: "", href: "/notes/lists" }));
  if (lists.length > 1) return only([...lists, todo], true);
  return only([...lists, ...(t.date || lists.length ? [todo, ...buy(s.rest)] : [...buy(s.rest), todo]), find]);
}
