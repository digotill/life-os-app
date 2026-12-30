// The day of a photo, the countdown ticket and the weather in a word. No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { between } from "../plan-logic.ts";
// @ts-expect-error same
import { DAWN } from "../calendar-time.ts";

const day = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;

/** The day a photo was taken: the date in its name, else its file time. Null when that is outside its month folder (a copy time). */
export function takenOn(p: { name: string; game: string; mtime: number }) {
  const m = p.name.match(/(?<!\d)(20\d\d|19\d\d)[-_]?(0[1-9]|1[0-2])[-_]?(0[1-9]|[12]\d|3[01])(?!\d)/);
  const d = m ? `${m[1]}-${m[2]}-${m[3]}` : day(new Date(p.mtime));
  return d.startsWith(p.game) ? d : null;
}

export type Marked = { id: string; title: string; date: string; place: string };
export type Ticket = { kind: "Trip" | "Event"; name: string; from: string; to: string; days: number };

/** What the ticket shows: the event the user marked until its day has passed, else the running trip until its last day, else the next one. */
export function ticketFor(trips: { name: string; from: string; to: string }[], marked: Marked | null, today: string): Ticket | null {
  if (marked && marked.date >= today) return { kind: "Event", name: marked.title, from: marked.date, to: "", days: between(today, marked.date) };
  const t = trips.filter((t) => t.from && (t.to || t.from) >= today).sort((a, b) => a.from.localeCompare(b.from))[0];
  return t ? { kind: "Trip", name: t.name, from: t.from, to: t.to, days: Math.max(0, between(today, t.from)) } : null;
}

/** The weather in a word, from the WMO code open-meteo sends. */
export function sky(code: number) {
  if (code === 0) return "Clear";
  if (code <= 2) return "Some cloud";
  if (code === 3) return "Cloudy";
  if (code <= 48) return "Fog";
  if (code <= 57) return "Drizzle";
  if (code <= 67 || (code >= 80 && code <= 82)) return "Rain";
  if (code <= 86) return "Snow";
  return "Thunder";
}
