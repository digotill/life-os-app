// The fonts of the whole app. Gaegu is the one it comes with. The names in italics and the big numbers keep Instrument Serif with each.
// No imports, so `npm test` runs it. A new one needs its files and its lines in fonts.css, and its id in settings.rs.

/** `family`: its name in fonts.css. `file`: how its files in fonts/ begin. */
export const FONTS = [
  { id: "gaegu", label: "Gaegu", family: "Gaegu", file: "" },
  { id: "comic", label: "Comic Sans", family: "Life Comic", file: "comic-relief" },
  { id: "neue", label: "Comic Neue", family: "Life Neue", file: "comic-neue" },
  { id: "shantell", label: "Shantell Sans", family: "Life Shantell", file: "shantell-sans" },
  { id: "playpen", label: "Playpen Sans", family: "Life Playpen", file: "playpen-sans" },
  { id: "bubbles", label: "Fuzzy Bubbles", family: "Life Bubbles", file: "fuzzy-bubbles" },
  { id: "gummy", label: "Sour Gummy", family: "Life Gummy", file: "sour-gummy" },
  { id: "dyna", label: "DynaPuff", family: "Life Dyna", file: "dynapuff" },
  { id: "klee", label: "Klee One", family: "Life Klee", file: "klee-one" },
  { id: "inter", label: "Inter", family: "Life Inter", file: "inter" },
] as const;
export type FontId = (typeof FONTS)[number]["id"];
/** settings.json `font`: anything that is not on the list is Gaegu. */
export const fontOf = (v: unknown): FontId => FONTS.find((f) => f.id === v)?.id ?? "gaegu";
/** What has to be read before the font can be shown, for `document.fonts.load`. */
export const facesOf = (id: string): string[] => { const { family } = FONTS.find((f) => f.id === id) ?? FONTS[0]; return [`400 16px "${family}"`, `700 16px "${family}"`]; };
