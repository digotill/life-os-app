// Pure helpers for the Games page. No Tauri or $lib imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { hours } from "./lib-logic.ts";
// @ts-ignore the same
import { LAUNCHERS } from "../pc/app-rows.ts";

type Time = { game: string; week: number; total: number; last: string };
type Game = { name: string; shop: string | null; played: string };

/** The rows of the Games page, in their order. */
export const SHOPS = [...Object.entries(LAUNCHERS).map(([v, title]) => ({ v, title })), { v: "", title: "Other games" }];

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
