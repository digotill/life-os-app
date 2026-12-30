// Pure helpers for the Watch and Games pages. No Tauri or $lib imports, so `npm test` runs it.

export type Entry = {
  section: string; line: number; raw: string; title: string; tag: string;
  progress: string | null; hours: number | null; rating: number; date: string | null; extra: string[];
};
export type Filter = "all" | "movie" | "show";

/** Entries in a section, narrowed by the chips. */
export const inSection = (all: Entry[], section: string, f: Filter = "all") =>
  all.filter((e) => e.section === section && (f === "all" || e.tag.toLowerCase() === f));

/** `S2E4` into [2, 4], else null. */
export const parseProgress = (p: string | null): [number, number] | null => {
  const m = /^S(\d+)E(\d+)$/.exec(p ?? "");
  return m ? [Number(m[1]), Number(m[2])] : null;
};

/** The label shown for a show's place; a show with no progress counts as S1E1. */
export const place = (p: string | null) => { const [s, e] = parseProgress(p) ?? [1, 1]; return `S${s} · E${e}`; };

/** Hours as a short label like `76h`. */
export const hoursLabel = (h: number | null) => (h == null ? "" : `${Math.round(h * 10) / 10}h`);

/** A name for each line that stays the same when a line above it goes, which its number does not: the rows then move, and are not built anew.
    Two lines of one title are told apart by which of them comes first. */
export function idsOf<T extends { title: string; tag: string }>(all: T[]): (e: T) => string {
  const by = new Map<T, string>(), n = new Map<string, number>();
  for (const e of all) { const k = `${e.title}:${e.tag}`, i = (n.get(k) ?? 0) + 1; n.set(k, i); by.set(e, `${k}:${i}`); }
  return (e) => by.get(e) ?? `${e.title}:${e.tag}:1`;
}
