// Pure helpers for title pictures: the slug a title is saved under, the words to search for, and how well a picture fits.
// Which picture a title gets by itself is decided in src-tauri/src/covers/find.rs.

/** Lower case letters and digits joined by single dashes, at most 80 characters: `Cyberpunk: Edgerunners` is `cyberpunk-edgerunners`. */
export function slug(title: string): string {
  const s = title.trim().toLowerCase().normalize("NFC").replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-+|-+$/g, "");
  return [...s].slice(0, 80).join("").replace(/-+$/, "");
}

/** A file name as a title: `Heat.1995.1080p.BluRay.x264-GRP` is `Heat 1995`, `[Group] Show (BD 1080p)` is `Show`. */
export function clean(name: string): string {
  let s = name.replace(/\[[^\]]*\]/g, " ").trim();
  if (!/\s/.test(s)) s = s.replace(/[._]+/g, " ");
  s = s.replace(/[\s(-]*\b(480p|576p|720p|1080p|2160p|4k|uhd|blu-?ray|bdrip|brrip|bd|web-?dl|web-?rip|hdtv|dvdrip|x26[45]|h\.?26[45]|hevc|remux|10bit)\b.*$/i, "");
  return s.replace(/\s+/g, " ").trim() || name.trim();
}

const KEPT = { place: "my trip", recipe: "recipe" } as const;
/** The title a picture of a trip or a recipe is kept under: by its file, so `Lisbon` the trip and `Lisbon` the film each have their own. */
export const keptAs = (kind: keyof typeof KEPT, file: string) => `${file.replace(/^.*[\\/]/, "").replace(/\.md$/, "")} ${KEPT[kind]}`;
/** Until v17 a photo of the place came by itself and stood under this title, with those he chose. The card asks before it shows one again. */
export const keptBefore = (file: string) => keptAs("place", file).replace(/ my trip$/, " trip");
/** These pictures always lie: they have no poster. */
export const lies = (kind: string) => kind in KEPT;

// What the name of a trip says besides the place, and the small words that are left around it.
const NO_PLACE = /\b(new year('?s)?( eve)?|city break|road trip|((long|short|family|work) )?(weekend|break|week|trip|visit|holidays?|vacation|getaway)|summer|spring|autumn|winter|christmas|easter|january|february|march|april|may|june|july|august|september|october|november|december|birthday|wedding|conference|friends|days?|weeks|\d+(st|nd|rd|th)?)\b/gi;
const SMALL = /^((a|an|the|our|my|in|to|at|on|of|and|from)\s+)+|(\s+(a|an|the|in|to|at|on|of|and|from))+$/gi;
/** The place in the name of a trip: `Lisbon long weekend` is Lisbon, `Trip to New York with Sam` is New York. "" when none is left. */
export function placeIn(name: string): string {
  const said = name.replace(/\p{L}+['’]s\s+/gu, " ").replace(/\s+(with|for|before|after)\s.*$/i, "").replace(NO_PLACE, "|");
  const raw = said.split(/[|,:;()&+]|\s-\s/).map((p) => p.trim());
  const parts = raw.map((p) => (p.match(/(?:^|\s)(?:in|to|at)\s+(\p{Lu}.*)$/u)?.[1] ?? p).replace(SMALL, "").trim());
  const there = parts.find((p, i) => /^(in|to|at)\s/i.test(raw[i]) && /^\p{Lu}/u.test(p)); // `Two weeks in Japan` is Japan
  return there ?? parts.find((p) => /^\p{L}/u.test(p) && !/^(a|an|the|our|my|in|to|at|on|of|and|from)$/i.test(p)) ?? "";
}

const WHAT: Record<string, string> = { movie: "movie", show: "tv series", series: "tv series", anime: "anime", manga: "manga", comic: "comic", game: "game" };

/** What to search for: `Dune movie poster`, or for a wide picture `Dune movie 16:9 wallpaper`. */
export function query(title: string, kind: string, wide: boolean): string {
  if (kind === "place") return `${placeIn(title) || title} travel photo`;
  if (kind === "recipe") return `${title.trim()} food photo`;
  return [clean(title), WHAT[kind], wide ? "16:9 wallpaper" : "poster"].filter(Boolean).join(" ");
}

/** Milliseconds until a title that got no answer is looked up again, 0 for not before the next start. A source that needs a rest
    (AniList takes 20 questions a minute from Life OS) gets its minute, and is asked five times at most. With no internet it does not go in circles. */
export const restFor = (error: unknown, tries: number) => (/short rest/.test(String(error)) && tries < 5 ? 65_000 : 0);

/** 0 when width / height is exactly the shape (2:3 poster, 16:9 wide), larger the further off; unknown sizes go last. */
export function misfit(w: number, h: number, wide: boolean): number {
  if (!w || !h) return 9;
  return Math.abs(Math.log(w / h / (wide ? 16 / 9 : 2 / 3)));
}

/** The picker's pictures in order: the open sources' own ones of this title in the right shape, then what the web has for the words, then the rest of the open sources.
    With words of the user's own (`typed`) the web comes first. */
export function inOrder<T extends { full: string; w: number; h: number; sure: boolean }>(open: T[], web: T[], wide: boolean, typed: boolean): T[] {
  const exact = typed ? [] : open.filter((h) => h.sure && (h.w ? misfit(h.w, h.h, wide) <= 0.3 : !wide)); // one of no known size is a poster
  const all = [...exact, ...web, ...open];
  return [...new Map(all.map((h) => [h.full, h])).values()];
}
