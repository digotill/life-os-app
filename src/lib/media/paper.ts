// The cut-paper covers: one drawing for a film, a series, a manga or comic, a game, an album, a link and a station, in six looks (art/art.css). Each drawing
// stands in the page once and every cover points to it, so hundreds of covers cost no more than their letter.
import "$lib/art/art.css";
import film from "$lib/art/covers/film.svg?raw";
import series from "$lib/art/covers/series.svg?raw";
import manga from "$lib/art/covers/manga.svg?raw";
import game from "$lib/art/covers/game.svg?raw";
import record from "$lib/art/covers/record.svg?raw";
import tape from "$lib/art/covers/tape.svg?raw";
import radio from "$lib/art/covers/radio.svg?raw";

/** Where the letter stands in each drawing, and its size. */
export const LETTER = { film: [156, 132], series: [177, 108], manga: [154, 118], game: [184, 104] } as const;
export type Shape = keyof typeof LETTER;
/** The drawing for a kind of title, as the lists write it. */
export const shapeOf = (kind: string): Shape =>
  kind === "game" ? "game" : ["manga", "comic", "read"].includes(kind) ? "manga" : ["series", "show", "anime"].includes(kind) ? "series" : "film";

/** The square ones of Music: an album, a link to a list, and a station. */
export const SQUARE = { record: [77, 122, 104], tape: [100, 98, 52], radio: [74, 144, 84] } as const;
export type Square = keyof typeof SQUARE;

let there = false;
/** Puts the drawings in the page, before the first cover that needs one. */
export function drawings() {
  if (there) return;
  there = true;
  document.body.insertAdjacentHTML("beforeend", `<svg width="0" height="0" style="position:absolute" aria-hidden="true">${film}${series}${manga}${game}${record}${tape}${radio}</svg>`);
}
