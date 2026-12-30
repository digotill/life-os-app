// Pure helpers for the Games page. No Tauri or $lib imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { clipDate, hours, span } from "./lib-logic.ts";
// @ts-ignore the same
import { LAUNCHERS } from "../pc/app-rows.ts";
// @ts-ignore the same
import { fmtDate } from "../fmt.ts";
// @ts-ignore the same
import { slug } from "./cover-logic.ts";
// @ts-ignore the same
import { gameNames } from "./names.ts";

type Time = { game: string; week: number; total: number; last: string; days?: number[] };
type Game = { name: string; shop: string | null; played: string };

/** The rows of the Games page, in their order. */
export const SHOPS = [...Object.entries(LAUNCHERS).map(([v, title]) => ({ v, title })), { v: "", title: "Other games" }];

/** The time played, with what the list of apps knows of a game, such as Steam's hours: the larger one holds. Seconds; by `app`, its row there. */
export function withUsed(times: Time[], games: { app: string; played: string }[], used: Record<string, { secs: number; week: number; last: string }>): Time[] {
  const by = new Map(times.map((t) => [t.game, t]));
  for (const g of games) {
    const u = used[g.app], t = by.get(g.played);
    if (u && u.secs >= 60 && u.last && u.secs > (t?.total ?? 0)) by.set(g.played, { ...t, game: g.played, total: u.secs, week: Math.max(t?.week ?? 0, u.week), last: u.last > (t?.last ?? "") ? u.last : t!.last });
  }
  return [...by.values()].sort((a, b) => b.week - a.week || b.total - a.total);
}

/** The games with the time played beside each, the one played last on top. Those with no time come after, in their own order.
    A game of a shop that is not on this computer is left out: nothing here can start it. */
export function gamesWithTime<G extends Game>(games: G[], times: Time[]) {
  const by = new Map(times.map((t) => [t.game, t]));
  return games.filter((g) => g.shop !== null).map((g) => {
    const time = by.get(g.played);
    return { ...g, of: g.shop ?? "", time, said: !time ? "" : time.week ? `${hours(time.week)} this week` : `${hours(time.total)} in all` };
  }).sort((a, b) => (b.time?.last ?? "").localeCompare(a.time?.last ?? "") || (b.time?.week ?? 0) - (a.time?.week ?? 0));
}

/** The line of the game on top: `6 hours this week, last played yesterday`. */
export function sinceWords(t: Time, now = new Date()) {
  const days = Math.round((new Date(now.getFullYear(), now.getMonth(), now.getDate(), 12).getTime() - new Date(`${t.last}T12:00:00`).getTime()) / 864e5);
  const when = days <= 0 ? "today" : days === 1 ? "yesterday" : days < 7 ? `${days} days ago` : `on ${new Date(`${t.last}T12:00:00`).toLocaleDateString("en-GB", { day: "numeric", month: "long", ...(days > 300 && { year: "numeric" }) })}`;
  return `${t.week ? `${hours(t.week)} this week` : `${hours(t.total)} in all`}, last played ${when}`;
}

const flat = (s: string) => s.toLowerCase().normalize("NFD").replace(/[^\p{L}\p{N}]/gu, "");
export type By = "played" | "time" | "name";
/** The list at the left: `all` stands in the order of `gamesWithTime`. `q` finds a name without looking at accents, spaces and dots. */
export function listed<G extends { name: string; time?: Time }>(all: G[], by: By, q = ""): G[] {
  const got = flat(q) ? all.filter((g) => flat(g.name).includes(flat(q))) : [...all];
  if (by === "time") return got.sort((a, b) => (b.time?.total ?? 0) - (a.time?.total ?? 0));
  if (by === "name") return got.sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true, sensitivity: "base" }));
  return got;
}

/** The time in all beside a name: `38 h`, or `40 min` under an hour. */
export const shortHours = (sec: number) => (sec < 3570 ? span(sec) : `${Math.round(sec / 3600).toLocaleString("en-GB")} h`);

/** The day a game was played last: `Today`, `Yesterday`, `Thursday`, `14 December`, and with its year when that is long ago. */
export function lastDay(last: string, now = new Date()) {
  const d = new Date(`${last}T12:00:00`), days = Math.round((new Date(now.getFullYear(), now.getMonth(), now.getDate(), 12).getTime() - d.getTime()) / 864e5);
  if (days < 2) return days === 1 ? "Yesterday" : "Today";
  return fmtDate(d, days < 7 ? { weekday: "long" } : { day: "numeric", month: "long", ...(days > 300 && { year: "numeric" }) });
}

const DAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
/** The seven bars of this week. None when the days are not known or hold nothing. */
export const weekBars = (days: number[] | undefined) => (days?.length === 7 && days.some((s) => s > 0) ? days.map((value, i) => ({ value, label: DAYS[i][0], tip: `${DAYS[i]}: ${value ? span(value) : "not played"}`, hi: value > 0 })) : []);

const letters = (s: string) => slug(s).replaceAll("-", "");
/** What was captured in a game, the newest first. A folder of clips can have a shorter name than the game: `rdr2`. */
export function capturesOf<C extends { game: string; name: string; mtime: number }>(all: C[], name: string): C[] {
  const mine = new Set(gameNames(name).map(letters).filter(Boolean)), known = new Map<string, boolean>();
  const is = (game: string) => { let y = known.get(game); if (y === undefined) known.set(game, (y = gameNames(game).some((n: string) => mine.has(letters(n))))); return y; };
  return all.filter((c) => is(c.game)).map((c) => ({ c, at: clipDate(c) })).sort((a, b) => b.at - a.at).map((x) => x.c);
}
