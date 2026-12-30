/** So many rows stand in one part of a long list (Lots.svelte). */
export const SIZE = 40;
/** A list in parts of `size`. */
export const parts = <T>(list: T[], size = SIZE): T[][] => Array.from({ length: Math.ceil(list.length / size) }, (_, n) => list.slice(n * size, (n + 1) * size));
