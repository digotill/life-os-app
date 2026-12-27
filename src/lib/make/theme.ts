// What a tool gets of the look of Life OS: the colours by simple names, which the instruction in src-tauri/src/make/write.rs names
// too, and the letters. Values only: a tool never learns which page it stands on.
import { FONTS } from "$lib/look/font-logic";
import { prefs } from "$lib/prefs.svelte";
import type { Theme } from "./frame";

/** The name in a tool, and the colour of the app behind it. */
export const COLOURS = {
  bg: "--card", card: "--soft", field: "--card-2", line: "--card-line", ink: "--ink", soft: "--ink-soft", accent: "--accent", "accent-ink": "--accent-ink",
  gold: "--gold", good: "--good", warn: "--warn", bad: "--bad",
} as const;

type Face = Theme["fonts"][number];
let fonts: Face[] = [];
/** The font that was picked, as text: its two files, by how their names begin. */
const PICKED = import.meta.glob<string>("$lib/look/fonts/*.woff2", { query: "?inline", import: "default" });
const gaegu = () => Promise.all([
  import("@fontsource/gaegu/files/gaegu-latin-400-normal.woff2?inline"), import("@fontsource/gaegu/files/gaegu-latin-700-normal.woff2?inline"),
  import("$lib/fonts/gaegu-accents-400.ttf?inline"), import("$lib/fonts/gaegu-accents-700.ttf?inline"),
]).then((f) => f.map((m, i): Face => ["Life", i % 2 ? "700" : "400", m.default]));
const picked = (file: string) => Promise.all(["400", "700"].map(async (w): Promise<Face> => ["Life", w, await Object.entries(PICKED).find(([p]) => p.endsWith(`/${file}-${w}.woff2`))![1]()]));
/** The letters of the app, as part of the message: a tool may load nothing, not even from here. Once for each font, when a tool opens:
    one that is open keeps its letters until it is opened again. */
export function letters(): Promise<unknown> {
  if (loading?.id === prefs.font) return loading.done;
  const id = prefs.font, { file } = FONTS.find((f) => f.id === id)!;
  const done = Promise.all([file ? picked(file) : gaegu(), import("@fontsource/instrument-serif/files/instrument-serif-latin-400-normal.woff2?inline")])
    .then(([f, serif]) => { fonts = [...f, ["Life Serif", "400", serif.default]]; }, () => (loading = undefined));
  loading = { id, done };
  return done;
}
let loading: { id: string; done: Promise<unknown> } | undefined;

/** The colours as they are on the page now, or in the other scheme. Each is worked out by the engine: a tool has no token of ours. */
export function theme(other = false): Theme {
  const root = document.documentElement, dark = (root.dataset.scheme === "dark") !== other;
  const box = document.createElement("i");
  Object.assign(box.dataset, { palette: root.dataset.palette, scheme: dark ? "dark" : "light" });
  box.style.cssText = "position:absolute;visibility:hidden;transition:none";
  document.body.append(box);
  const of = getComputedStyle(box), colours: Record<string, string> = {};
  for (const [name, token] of Object.entries(COLOURS)) { box.style.color = `var(${token})`; colours[name] = of.color; }
  box.remove();
  return { dark, colours: { ...colours, font: `"Life", "Segoe Print", "Comic Sans MS", sans-serif`, serif: `"Life Serif", Georgia, serif` }, fonts };
}

/** Runs `change` when the look of the app changed: light, dark or another palette. */
export function onLook(change: () => void) {
  const seen = new MutationObserver(change);
  seen.observe(document.documentElement, { attributeFilter: ["data-scheme", "data-palette"] });
  return () => seen.disconnect();
}
