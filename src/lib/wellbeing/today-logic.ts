// What Wellbeing > Today says about each part. No Tauri or $lib imports, so `npm test` runs it.

type Routine = { name: string; steps: string[] };
const EVENING = 17; // from this hour on a morning routine gives its place to an evening one

/** "morning", "evening" or "" from the name: "Morning glow", "Before bed". */
export const partOf = (name: string) => (/\b(morning|wake|breakfast)/i.test(name) ? "morning" : /\b(evening|night|bed|sleep)/i.test(name) ? "evening" : "");

/** The routine for this hour: the first with a step to do, else the first that is all done. The one on show, `held`, stays while it fits:
    it does not jump away under the last tick, which can still be taken back. */
export function routineNow<R extends Routine>(routines: R[], isOn: (routine: string, step: string) => boolean, hour: number, held = ""): R | null {
  const fits = routines.filter((r) => r.steps.length && partOf(r.name) !== (hour < EVENING ? "evening" : "morning"));
  return fits.find((r) => r.name === held) ?? fits.find((r) => r.steps.some((s) => !isOn(r.name, s))) ?? fits[0] ?? null;
}

export const everyText = (j: { every: number; unit: string }) => (j.every === 1 ? `every ${j.unit.replace(/s$/, "")}` : `every ${j.every} ${j.unit}`);

// ---- What comes back: sections to start from ----

type Offer = { name: string; every: number; unit: "days" | "weeks" | "months" };
const o = (name: string, every: number, unit: Offer["unit"]): Offer => ({ name, every, unit });
/** Sections offered while they are not there, with things to add by one press. Nothing of it is written by itself. */
export const SECTIONS: { name: string; fits: RegExp; things: Offer[] }[] = [
  { name: "Me", fits: /^(me|myself|body)$/i, things: [o("Haircut", 6, "weeks"), o("Face mask", 1, "weeks"), o("Cut nails", 2, "weeks"), o("A day without plans", 1, "months")] },
  { name: "My room", fits: /(?<!bath|wash|living |dining |laundry )room$/i, things: [o("Make the bed", 1, "days"), o("Clean the room", 1, "weeks"), o("Change the sheets", 2, "weeks"), o("Dust the shelves", 2, "weeks"), o("Clear the desk", 3, "days"), o("Wash the windows", 3, "months")] },
  { name: "My partner", fits: /girlfriend|boyfriend|partner|wife|husband/i, things: [o("Plan a date", 2, "weeks"), o("Bring flowers", 1, "months"), o("Write a small note", 1, "weeks"), o("Cook something special", 1, "months"), o("A day out together", 2, "months")] },
  { name: "Health", fits: /health|doctor/i, things: [o("Dentist check-up", 6, "months"), o("Eye test", 24, "months"), o("Order what runs out", 1, "months"), o("New toothbrush", 3, "months")] },
  { name: "Family", fits: /family|parents/i, things: [o("Call home", 1, "weeks"), o("Send some photos", 2, "weeks"), o("Plan a visit", 2, "months")] },
  { name: "Friends", fits: /friends/i, things: [o("Write to someone I miss", 1, "weeks"), o("Meet up", 2, "weeks"), o("Plan something bigger", 2, "months")] },
  { name: "Clothes", fits: /clothes|laundry|wardrobe/i, things: [o("Do the washing", 1, "weeks"), o("Clean the shoes", 1, "months"), o("Sort out the wardrobe", 3, "months")] },
  { name: "Laptop and files", fits: /laptop|computer|files/i, things: [o("Clean the screen and keys", 2, "weeks"), o("Clear the desktop and downloads", 1, "weeks"), o("Restart the laptop", 1, "weeks"), o("Look through old files", 3, "months")] },
];
/** "Change the sheets" and "Change sheets" are one thing. */
const bare = (s: string) => s.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter((w) => w && !/^(?:the|a|an|my|our|some|all|of|and|to|for|up|out)$/.test(w)).join(" ") || s.trim().toLowerCase();
/** What a section can still get by one press. */
export const offersFor = (section: string, have: string[]) => { const has = new Set(have.map(bare)); return (SECTIONS.find((s) => s.fits.test(section.trim()))?.things ?? []).filter((t) => !has.has(bare(t.name))); };
/** The sections that are not there yet. "Bedroom" is a room already, "Bathroom" is none to sleep in. */
export const newSections = (have: string[]) => SECTIONS.filter((s) => !have.some((h) => s.fits.test(h.trim()))).map((s) => s.name);

// ---- A date that is due: three ideas ----
/** "Plan a date" in the part of a partner, or a date night anywhere. "Expiry dates" is none. */
export const isDate = (section: string, name: string) => /\bdate night\b|\bplan a date\b/i.test(name) || (/\bdate\b/i.test(name) && /girlfriend|boyfriend|partner|wife|husband/i.test(section));

export type Evening = { day: string; start: string; end: string };
const two = (n: number) => String(n).padStart(2, "0");
/** The evenings of the next two weeks with two hours or more free between 18:00 and 23:00, each with its longest gap. A whole day in the calendar
    is a birthday or a holiday more often than not, so it takes no evening. Tonight counts from an hour from now. */
export function freeEvenings(events: { start: string; end: string; all_day: boolean }[], now: Date): Evening[] {
  const out: Evening[] = [];
  for (let i = 0; i < 14; i++) {
    const at = (m: number) => new Date(now.getFullYear(), now.getMonth(), now.getDate() + i, 0, m).getTime();
    const from = Math.max(at(18 * 60), i ? 0 : Math.ceil((now.getTime() + 3600e3) / 1800e3) * 1800e3), to = at(23 * 60);
    const busy = events.filter((e) => !e.all_day).map((e) => [new Date(e.start).getTime(), new Date(e.end).getTime()]).filter(([a, b]) => a < to && b > from).sort((x, y) => x[0] - y[0]);
    let best = [0, 0], free = from;
    for (const [a, b] of [...busy, [to, to]]) { if (a - free > best[1] - best[0]) best = [free, a]; free = Math.max(free, b); }
    if (best[1] - best[0] < 2 * 3600e3) continue;
    const d = new Date(at(0)), hm = (t: number) => { const x = new Date(t); return `${two(x.getHours())}:${two(x.getMinutes())}`; };
    out.push({ day: `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`, start: hm(best[0]), end: hm(best[1]) });
  }
  return out;
}
