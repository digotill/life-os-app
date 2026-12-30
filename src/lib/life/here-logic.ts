// What a new country means (WhereNow.svelte). Pure, so tests/here.test.mjs runs it.

/** "Portugal", "United Kingdom": the name on its own, without the "the" that stands in a sentence. */
export const bare = (country: string) => country.replace(/^the /, "");

/** The laptop is in `now` and was in another country. `trip` and `mine`: the countries of the trip that runs and of the town at home, "" when not known.
    "known": the trip already says it. "home": back again. "trip": ask for a plan. */
export const moveOf = (now: { code: string }, trip: string, mine: string): "known" | "home" | "trip" => (trip === now.code && mine !== trip ? "known" : mine === now.code ? "home" : "trip");

/** The days a loose idea can go on: from today, or from the first day when that is later. A trip with no last day gives a week. 14 at most. */
export function daysOf(from: string, to: string, today: string, plus: (d: string, n: number) => string): string[] {
  const first = from > today ? from : today, last = to || plus(first, 6), out: string[] = [];
  for (let d = first; d <= last && out.length < 14; d = plus(d, 1)) out.push(d);
  return out;
}
