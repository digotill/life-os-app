// The topics of the page Updates. The setting `updates_topics` has the ones that are on, in the order of the page.
// The engine has the same names (src-tauri/src/updates/topics.rs, a test holds the two together). No Tauri or $lib imports, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { FIRST_COUNTRIES, landOf, partOf } from "./countries.ts";

/** `accent`: the second word of its title, in the other letter. `own`: a topic with its own stories, not a part that was always there. */
export type Topic = { id: string; name: string; title?: string; accent?: string; own?: true };
export const TOPICS: Topic[] = [
  { id: "news", name: "News" },
  { id: "ai", name: "AI", accent: "news" },
  { id: "github", name: "GitHub", own: true },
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
  { id: "politics", name: "UK politics", own: true },
  { id: "london", name: "London", own: true },
  { id: "business", name: "Business", own: true },
  { id: "students", name: "Students", own: true },
  { id: "happy", name: "Good news", own: true },
  { id: "climate", name: "Climate", own: true },
  { id: "code", name: "Programming", own: true },
  { id: "windows", name: "Windows", own: true },
  { id: "robots", name: "Robots", own: true },
  { id: "security", name: "Cyber security", own: true },
  { id: "startups", name: "Start-ups", own: true },
  { id: "crypto", name: "Crypto", own: true },
  { id: "threed", name: "3D and animation", own: true },
  { id: "creators", name: "YouTube creators", own: true },
  { id: "health", name: "Health", own: true },
  { id: "fitness", name: "Gym and fitness", own: true },
  { id: "mind", name: "Mind and brain", own: true },
  { id: "nature", name: "Animals", own: true },
  { id: "history", name: "History", own: true },
  { id: "art", name: "Art and design", own: true },
  { id: "photo", name: "Photography", own: true },
  { id: "theatre", name: "Theatre", own: true },
  { id: "comics", name: "Comics", own: true },
  { id: "kpop", name: "K-pop", own: true },
  { id: "fashion", name: "Fashion", own: true },
  { id: "food", name: "Food", own: true },
  { id: "travel", name: "Travel", own: true },
  { id: "cars", name: "Cars", own: true },
  { id: "planes", name: "Planes", own: true },
  { id: "lego", name: "LEGO", own: true },
  { id: "esports", name: "Esports", own: true },
  { id: "basketball", name: "Basketball", own: true },
  { id: "tennis", name: "Tennis", own: true },
  { id: "fighting", name: "Boxing and MMA", own: true },
  { id: "cricket", name: "Cricket", own: true },
  { id: "rugby", name: "Rugby", own: true },
  { id: "cycling", name: "Cycling", own: true },
  { id: "athletics", name: "Athletics", own: true },
  { id: "golf", name: "Golf", own: true },
  { id: "chess", name: "Chess", own: true },
];
/** On until the user chooses: all there was, and the two he named. */
export const FIRST = ["news", "ai", "github", "out", "anime", "games", "good", "picture"];
/** What the news puts first, until the user writes their own words. The engine has the same (taste.rs), a test holds the two together. */
export const LIKES = "science, space, music, films, design, Windows apps";
export const likesOf = (v: unknown): string => (typeof v === "string" ? v.slice(0, 200) : LIKES);
/** The topics of a file that was saved before there was GitHub in the news: it comes after AI. */
export const withGithub = (on: string[]): string[] => (on.includes("github") ? on : on.toSpliced(on.indexOf("ai") + 1 || on.length, 0, "github"));
/** Parts that the page had before: never on, and not offered. */
const MOVED = ["good", "picture", "out"];

export const topic = (id: string) => TOPICS.find((t) => t.id === id);
/** The setting as a list: only topics that exist, each once. No setting yet: the first ones. */
export const topicsOf = (v: unknown): string[] => (Array.isArray(v) ? [...new Set(v)].filter((t): t is string => typeof t === "string" && !!topic(t)) : FIRST).filter((t) => !MOVED.includes(t));
/** How the window Topics puts the ones that are off, each under its heading. */
export const GROUPS: [string, string[]][] = [
  ["World", ["news", "politics", "london", "business", "students", "happy", "climate"]],
  ["Tech", ["ai", "github", "tech", "phones", "windows", "code", "robots", "security", "startups", "crypto", "threed", "creators"]],
  ["Culture", ["anime", "games", "films", "music", "books", "comics", "kpop", "art", "photo", "theatre", "fashion"]],
  ["Life and science", ["science", "space", "nature", "history", "health", "fitness", "mind", "food", "travel", "cars", "planes", "lego"]],
  ["Sport", ["football", "f1", "basketball", "tennis", "fighting", "cricket", "rugby", "cycling", "athletics", "golf", "chess", "esports"]],
];
/** All that are off, group by group. A group that is on as a whole has no heading. */
export const offered = (on: string[]): [string, string[]][] => GROUPS.map(([name, ids]): [string, string[]] => [name, ids.filter((id) => !on.includes(id))]).filter(([, ids]) => ids.length);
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
