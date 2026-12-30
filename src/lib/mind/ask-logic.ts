// Pure helpers for Ask (no Tauri or $lib imports, so `npm test` runs it).

/** One line that may answer the question, from ask.rs. `parts` is the line cut where a word matched. */
export type Passage = {
  file: string; line: number; route: string; source: string; title: string;
  date: string; edited: boolean; done: boolean | null;
  before: string; parts: [text: string, hit: boolean][]; after: string;
  find: string; score: number; sure: boolean;
};

/** The page of a passage, open at its day, note, list, person, project, trip or lesson. A note or list that was put away opens the line where it can come back; other things put away have only their page. */
export function hrefOf(p: Passage): string {
  const name = p.file.split("/").pop()!.replace(/\.md$/, "");
  const at: Record<string, [string, string]> = {
    journal: ["day", name], notes: ["note", name], people: ["person", p.title], "people.md": ["person", p.find],
    projects: ["project", p.file], trips: ["trip", p.file], lists: ["list", p.file], learning: ["lesson", p.find],
  };
  const o: [string, string] | undefined = /^(notes|lists)\/archive\//.test(p.file) ? ["away", p.file] : p.file.includes("/archive/") ? undefined : at[p.file.split("/")[0]];
  return o ? `${p.route}?${o[0]}=${encodeURIComponent(o[1])}` : p.route;
}

/** The page shows this text in a box to type in. */
export const inBox = (p: Passage) => /^(journal|notes|people|trips)\/[^/]+$/.test(p.file);

/** What to mark on the page after it opens. Those that open one thing by its name need no mark for it. */
export const markOf = (p: Passage) => (p.file === "learning" ? "" : p.find);
