// Dates that come near: papers that end (papers.md). Words for them, and which ones to show where.
// No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { between, plus } from "./plan-logic.ts";

/** From near.rs. `name` is the paper and its country. */
export type Near = { kind: "paper"; name: string; date: string; from: string };

const months = (a: string, b: string) => {
  const [y, m, d] = a.split("-").map(Number), [Y, M, D] = b.split("-").map(Number);
  return (Y - y) * 12 + M - m - (D < d ? 1 : 0);
};

/** How far apart two days are, in the unit a person would use, rounded down: 9 days, 3 weeks, 5 months, 2 years. */
export function apart(a: string, b: string): { n: number; unit: string } {
  const [from, to] = a <= b ? [a, b] : [b, a];
  const d = between(from, to), m = months(from, to);
  const [n, unit] = d < 14 ? [d, "day"] : m < 2 ? [Math.floor(d / 7), "week"] : m < 24 ? [m, "month"] : [Math.floor(m / 12), "year"];
  return { n, unit: n === 1 ? unit : `${unit}s` };
}

/** "today", "in 9 days", "in 5 months"; "yesterday", "3 weeks ago". */
export function inWords(date: string, today: string): string {
  const days = between(today, date);
  if (Math.abs(days) < 2) return days === 0 ? "today" : days === 1 ? "tomorrow" : "yesterday";
  const { n, unit } = apart(today, date);
  return days > 0 ? `in ${n} ${unit}` : `${n} ${unit} ago`;
}

/** Where a paper leads: Documents lists these days and can end them. */
export const nearHref = (_: Near) => "/photos/albums/documents";
export const nearTag = (_: Near) => "Paper";
export const nearText = (n: Near, today: string) => `${n.name} ${n.date < today ? "ended" : "ends"}`;

/** Two that say the same are one line. */
export const once = (all: Near[]) => [...new Map(all.map((n) => [`${n.kind} ${n.name} ${n.date}`, n])).values()];

/** For Due soon: the last `within` days before the day, 3 days after it, and the first week after its reminder started. */
export const nearDue = (all: Near[], today: string, within: number) => once(all).filter((n) => {
  const days = between(today, n.date), since = between(n.from, today);
  return days >= -3 && (days <= within || (since >= 0 && since < 7));
});

/** For the bell: from the day the reminder starts, until a month after the paper ended.
    `stage` is part of what Hide remembers, so a line put away comes back two weeks before the day, and once it has passed. */
export const nearNow = (all: Near[], today: string) => once(all)
  .filter((n) => n.from <= today && between(n.date, today) <= 30)
  .map((n) => ({ ...n, stage: n.date < today ? "past" : between(today, n.date) <= 14 ? "close" : "early" }));

export type NearEvent = { id: string; calendar_id: "papers"; title: string; start: string; end: string; all_day: true; location: "" };

/** For the calendar: the last day itself, and the day its reminder starts. */
export function nearEvents(all: Near[]): NearEvent[] {
  const on = (n: Near, day: string, title: string): NearEvent =>
    ({ id: `near:${n.kind}:${n.name}:${n.date}:${day}`, calendar_id: "papers", title, start: day, end: plus(day, 1), all_day: true, location: "" });
  return once(all).flatMap((n) => [
    on(n, n.date, `${n.name} ends`),
    ...(n.from && n.from < n.date ? [on(n, n.from, `${n.name} ends ${inWords(n.date, n.from)}`)] : []),
  ]);
}
