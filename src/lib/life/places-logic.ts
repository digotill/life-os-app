// The words of the map's list. Pure, so tests/map.test.mjs runs it.
type Way = { from: string; mins: number; about: boolean; leave: string };
type Stop = { title: string; start: string; all_day: boolean; at: string; way: Way | null };

/** "35 min", "1 h 10 min". */
export const long = (m: number) => (m < 60 ? `${m} min` : `${Math.floor(m / 60)} h${m % 60 ? ` ${m % 60} min` : ""}`);
/** "Leave at 09:20", or how soon when it is close. */
export function leaveWords(w: Way, now: Date): string {
  const at = new Date(w.leave), left = Math.ceil((+at - +now) / 60_000), hm = `${String(at.getHours()).padStart(2, "0")}:${String(at.getMinutes()).padStart(2, "0")}`;
  return left <= 0 ? "Leave now" : left <= 60 ? `Leave in ${left} min` : `Leave at ${hm}`;
}
export const wayWords = (w: Way) => `${w.about ? "about " : ""}${long(w.mins)}${w.from ? ` from ${w.from}` : ""}`;

/** The events of each day, in order. */
export function byDay<S extends Stop>(all: S[]): { day: string; stops: S[] }[] {
  const out: { day: string; stops: S[] }[] = [];
  for (const s of all) {
    const d = new Date(s.all_day ? `${s.start}T00:00` : s.start), day = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
    const at = out.find((o) => o.day === day);
    if (at) at.stops.push(s); else out.push({ day, stops: [s] });
  }
  return out;
}
/** The names of events with a time and no place, each once. `never`: those that have none for good. */
export const placeless = (all: Stop[], never: string[] = []) => [...new Map(all.filter((s) => !s.at && !s.all_day && !never.includes(s.title.toLowerCase())).map((s) => [s.title.toLowerCase(), s.title])).values()];

/** Both ends in London: only there the minutes can be looked up. As `london` in places.rs. */
export const inLondon = (p: { lat: number; lon: number }) => p.lat >= 51.25 && p.lat < 51.72 && p.lon >= -0.56 && p.lon < 0.32;
/** The minutes between two places, whichever of them holds the number. */
export const waysOf = (a: { name: string; ways: Record<string, number> }, b: { name: string; ways: Record<string, number> }) => a.ways[b.name] ?? b.ways[a.name] ?? 0;
