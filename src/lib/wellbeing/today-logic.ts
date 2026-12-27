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

const low = (s: string) => s.trim().toLowerCase();
export const COLD = 15; // degrees: under it a coat comes along
/** Something to wear: a piece of each kind, another one each day, and a coat when it is cold. Without weather no coat.
    shortcut: it knows the kind and not the cloth, so a thin top can come on a cold day; when a piece says how warm it is, pick by that. */
export function wearToday<P extends { category: string }>(items: P[], degrees: number | null, day: number): P[] {
  return ["Outerwear", "Tops", "Bottoms", "Shoes"].flatMap((c) => {
    const all = c === "Outerwear" && !(degrees !== null && degrees < COLD) ? [] : items.filter((p) => low(p.category) === low(c));
    return all.length ? [all[day % all.length]] : [];
  });
}

export const everyText = (j: { every: number; unit: string }) => (j.every === 1 ? `every ${j.unit === "weeks" ? "week" : "day"}` : `every ${j.every} ${j.unit}`);
