// What a tool gets of the look of Life OS: the colours by simple names, which the instruction in src-tauri/src/make/write.rs names
// too, and the letters. Values only: a tool never learns which page it stands on.
import type { Theme } from "./frame";

/** The name in a tool, and the colour of the app behind it. */
export const COLOURS = {
  bg: "--card", card: "--soft", field: "--card-2", line: "--card-line", ink: "--ink", soft: "--ink-soft", accent: "--accent", "accent-ink": "--accent-ink",
  gold: "--gold", good: "--good", warn: "--warn", bad: "--bad",
} as const;

let fonts: Theme["fonts"] = [];
/** The letters of the app, as part of the message: a tool may load nothing, not even from here. Once, when the first tool opens. */
export const letters = (): Promise<unknown> => (loading ??= Promise.all([
  import("@fontsource/gaegu/files/gaegu-latin-400-normal.woff2?inline"), import("@fontsource/gaegu/files/gaegu-latin-700-normal.woff2?inline"),
  import("$lib/fonts/gaegu-accents-400.ttf?inline"), import("$lib/fonts/gaegu-accents-700.ttf?inline"),
  import("@fontsource/instrument-serif/files/instrument-serif-latin-400-normal.woff2?inline"),
]).then((f) => { const [a, b, c, d, e] = f.map((m) => m.default); fonts = [["Life", "400", a], ["Life", "700", b], ["Life", "400", c], ["Life", "700", d], ["Life Serif", "400", e]]; }, () => (loading = undefined)));
let loading: Promise<unknown> | undefined;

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
