// Pure helpers for the For you shelves (foryou.rs makes the lists).

// @ts-ignore node strips types, so the test needs the .ts extension
import { slug } from "./cover-logic.ts";

export type Page = "games" | "watch" | "read";
export type Pick = { title: string; kind: string; why: string; date: string | null; link: string };
export type List = { page: Page; title: string; from: "new" | "claude"; made: string; picks: Pick[] };
export type View = { lists: List[]; today: string; claude: boolean; /** Claude would pick, and has no key */ no_key?: boolean; test: boolean };
export type Status = { busy: boolean; step: string; problem: string; new?: number[] | null };

const day = (s: string) => new Date(`${s}T12:00:00`);

/** The small line under a cover: when it comes out, or why it is here. A date far ahead is only a month. */
export function small(p: Pick, today: string): string {
  if (p.date && p.date > today) {
    const left = Math.round((+day(p.date) - +day(today)) / 86400000);
    if (left === 1) return "Out tomorrow";
    return day(p.date).toLocaleDateString("en-GB", left > 180 ? { month: "long", year: "numeric" } : { day: "numeric", month: "long" });
  }
  if (p.date === today) return "Out today";
  return p.why || (p.date ? `Out since ${day(p.date).getFullYear()}` : "");
}

/** The Steam app id in a store link, for Steam's own cover; "" for none. */
export const steamId = (link: string) => /^https:\/\/store\.steampowered\.com\/app\/(\d+)\//.exec(link)?.[1] ?? "";

/** The list file and the type word a title gets when he plans it (media.rs). */
export function planAs(kind: string): { file: "games" | "watch" | "reading"; tag: string } {
  if (kind === "game") return { file: "games", tag: "" };
  if (kind === "manga" || kind === "comic" || kind === "read") return { file: "reading", tag: kind === "read" ? "" : kind };
  return { file: "watch", tag: kind === "series" ? "show" : kind };
}

/** What the page calls the plan of a kind. In the files and the code it stays the plan. */
export const LATER = { watch: "Watch later", reading: "Read later", games: "Play later" } as const;
export const laterOf = (kind: string) => LATER[planAs(kind).file];

/** The name of a title in the list of what is planned. A film and a series can have one name, so a film says that it is one. */
export const planKey = (title: string, kind: string) => slug(title) + (kind === "movie" ? " film" : "");
/** The same for a line of the plan. An old one in Watch without a kind may be either. */
export const planKeys = (e: { title: string; tag: string }, file: string) => (file === "watch" && !e.tag ? [planKey(e.title, ""), planKey(e.title, "movie")] : [planKey(e.title, e.tag)]);

/** The kind of a title in words, the same on every shelf. In the files a film is a `movie`, and a series in the plan a `show`. */
export const kindWord = (tag: string) => ({ movie: "Film", show: "Series" } as Record<string, string>)[tag] ?? tag.replace(/^./, (c) => c.toUpperCase());

/** What the third button says: where its link goes. */
export const linkWord = (p: Pick) => (p.kind === "game" ? "Steam" : planAs(p.kind).file === "watch" ? "Trailer" : "Look it up");

/** The same lists with the same titles: then there is nothing new to show. */
export const same = (a: List[] = [], b: List[] = []) => JSON.stringify(a.map((l) => [l.title, l.picks.map((p) => p.title)])) === JSON.stringify(b.map((l) => [l.title, l.picks.map((p) => p.title)]));

/** The video in a YouTube watch or youtu.be link; "" for a search or any other page. */
export const videoId = (link: string) => /^https:\/\/(?:www\.youtube\.com\/watch\?v=|youtu\.be\/)([\w-]{11})(?![\w-])/.exec(link)?.[1] ?? "";

/** Where to look for a title that came with no link of its own: a shop, a place that tells about it, or trailers. Never a search of the
    whole web, which finds copies nobody paid for. */
export function searchLink(title: string, kind: string): string {
  const { file } = planAs(kind);
  const [base, key, words] = file === "games" ? ["https://store.steampowered.com/search/", "term", title]
    : kind === "comic" ? ["https://en.wikipedia.org/w/index.php", "search", `${title} comic`]
    : file === "reading" ? ["https://anilist.co/search/manga", "search", title]
    : ["https://www.youtube.com/results", "search_query", `${title} ${kind === "movie" ? "film " : ""}trailer`];
  return `${base}?${new URLSearchParams({ [key]: words })}`;
}

/** The line beside the button once a run has ended: its problem, else how many titles are new on this page. */
export function ended(s: Status, page: Page): string {
  if (s.problem || !s.new) return s.problem;
  const n = s.new[["games", "watch", "read"].indexOf(page)];
  return n ? `Done. ${n} new.` : "Done. Nothing new this time.";
}
