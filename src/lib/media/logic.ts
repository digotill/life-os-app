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
