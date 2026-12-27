import { nowAt } from "$lib/moved";
export const match = (p: string) => nowAt("/" + p) !== "/" + p; // also with a slash at the end, as links from Search have it
