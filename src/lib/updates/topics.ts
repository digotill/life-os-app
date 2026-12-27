// The topics of the page Updates. The setting `updates_topics` has the ones that are on, in the order of the page.
// The engine has the same names (src-tauri/src/updates/topics.rs, a test holds the two together). No Tauri or $lib imports, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { FIRST_COUNTRIES, landOf, partOf } from "./countries.ts";

/** `accent`: the second word of its title, in the other letter. `own`: a topic with its own two stories, not a part that was always there. */
export type Topic = { id: string; name: string; title?: string; accent?: string; own?: true };
export const TOPICS: Topic[] = [
  { id: "news", name: "News" },
  { id: "ai", name: "AI", accent: "news" },
  { id: "out", name: "Big games and sales", title: "New for", accent: "you" },
  { id: "good", name: "Good to know", title: "Good to", accent: "know" },
  { id: "picture", name: "Picture of the day", title: "Picture of", accent: "the day" },
  { id: "anime", name: "Anime", own: true },
  { id: "games", name: "Games", own: true },
  { id: "films", name: "Films and series", own: true },
  { id: "music", name: "Music", own: true },
  { id: "tech", name: "Tech", own: true },
  { id: "science", name: "Science", own: true },
  { id: "space", name: "Space", own: true },
  { id: "football", name: "Football", own: true },
  { id: "f1", name: "Formula 1", own: true },
  { id: "books", name: "Books", own: true },
  { id: "phones", name: "Phones and PCs", own: true },
];
/** On until the user chooses: all there was, and the two he named. */
export const FIRST = ["news", "ai", "out", "anime", "games", "good", "picture"];

export const topic = (id: string) => TOPICS.find((t) => t.id === id);
/** The setting as a list: only topics that exist, each once. No setting yet: the first ones. */
export const topicsOf = (v: unknown): string[] => (Array.isArray(v) ? [...new Set(v)].filter((t): t is string => typeof t === "string" && !!topic(t)) : FIRST);
/** The ones that are off, in the order of the list. */
export const offOf = (on: string[]) => TOPICS.map((t) => t.id).filter((id) => !on.includes(id));
/** A topic on or off. A new one goes to the end, where the finger is and where it can be moved from. */
export const flip = (on: string[], id: string) => (on.includes(id) ? on.filter((t) => t !== id) : [...on, id]);

/** The parts of the engine's page that belong to these topics: "news" is the big one, the world and one for each country. */
export const partsOf = (on: string[], countries: string[] = FIRST_COUNTRIES): string[] => on.flatMap((t) => (t === "news" ? ["one", "world", ...countries.map(partOf)] : [t]));

/** "Anime, Games and 5 more" for the closed card. */
export function shortList(on: string[], most = 3): string {
  const n = on.map((id) => topic(id)?.name ?? `News from ${landOf(id)}`);
  if (!n.length) return "Nothing is on";
  if (n.length <= most + 1) return n.length > 1 ? `${n.slice(0, -1).join(", ")} and ${n.at(-1)}` : n[0];
  return `${n.slice(0, most).join(", ")} and ${n.length - most} more`;
}

type Spot = { left: number; top: number; width: number; height: number };
/** Where a chip belongs that is held at `x`, `y`: how many of the others stand before it, line after line as one reads. */
export const slotOf = (others: Spot[], x: number, y: number) => others.filter((s) => s.top + s.height < y || (s.top <= y && s.left + s.width / 2 < x)).length;
