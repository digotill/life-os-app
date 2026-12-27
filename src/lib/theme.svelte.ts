// Look = a palette (accent colours) + a scheme (light or dark neutrals). app.css derives every token from the pair.
// Scheme: "auto" follows Windows. Motion is always on (the user).
import { tick } from "svelte";
import { sound } from "$lib/delight";
import { endSwap } from "$lib/motion";
import { boxOf, windowSize } from "$lib/shell/half-place";
import { choices, ids, PALETTES, poolOf, type PaletteId } from "$lib/palettes";

export type SchemePick = "auto" | "light" | "dark";

const dark = window.matchMedia("(prefers-color-scheme: dark)");

function read<T extends string>(key: string, ok: readonly string[], fallback: T): T {
  try {
    const v = localStorage.getItem(key);
    if (v && ok.includes(v)) return v as T;
  } catch {}
  return fallback;
}
function save(key: string, v: string) {
  try { localStorage.setItem(key, v); } catch {}
}

// v1 kept one theme per scheme. The one in use becomes the palette, a dark one by its colour family (same rule in app.html).
const oldDark: Record<string, PaletteId> = { dark: "honey", merlot: "cream", midnight: "cobalt", moss: "forest" };
const oldPick = read<string>("theme", ["auto", ...ids, ...Object.keys(oldDark)], "auto");
const oldPalette = oldDark[oldPick] ?? (ids.includes(oldPick) ? (oldPick as PaletteId) : read<PaletteId>("theme.light", ids, "cream"));

export const theme = $state({
  palette: read<PaletteId>("palette", ids, ids.includes(oldPalette) ? oldPalette : "cream"),
  scheme: read<SchemePick>("scheme", ["auto", "light", "dark"], oldPick === "auto" ? "auto" : oldPick in oldDark ? "dark" : "light"),
  windowsDark: dark.matches,
  picks: 0, // goes up with each pick by hand, also of the look in use
});

const first = theme.palette;
/** What Settings shows: the list, and one that left it while you still have it, or had it when the window opened. */
export const palettes = () => choices(theme.palette, first);

export const schemeIsDark = () => (theme.scheme === "auto" ? theme.windowsDark : theme.scheme === "dark");

function apply() {
  const el = document.documentElement;
  el.dataset.palette = theme.palette;
  el.dataset.scheme = schemeIsDark() ? "dark" : "light";
}

let running: ViewTransition | undefined;
/** What has to be there before a look can come, such as the wallpaper of it (look/wall.svelte.ts). */
let ahead: (dark: boolean) => Promise<unknown> = () => Promise.resolve();
export const onLook = (run: typeof ahead) => { ahead = run; };
/** The pointer is on the switch of light and dark: the other look gets ready. */
export const readyLook = () => void ahead(!schemeIsDark());

const COVER = 180; // ms, a little more than `under` in app.css
let cover: Promise<unknown> = Promise.resolve();
/** Windows may change the Mica behind the page now: at once, or as soon as the cover of a light/dark change is closed. */
export const covered = () => cover;

/** Recolour with a view transition of the root (app.css): a circle that grows from (x, y) when a point is given
    (light/dark), else a slow crossfade (palette). Colour fades are cut while it runs, so the new snapshot is final.
    A click during a running one skips it first, so every click applies at once. Resolves when the new look stands. */
export function reveal(change: () => void, at?: [number, number]): Promise<void> {
  const el = document.documentElement;
  if (!document.startViewTransition) { change(); return Promise.resolve(); }
  turning?.back?.(); // it was closing: its look is the one that this change starts from
  turning = undefined;
  running?.skipTransition();
  endSwap(); // a page change under it would show through the pictures of the two looks
  el.dataset.recolor = at ? "circle" : "";
  if (at) {
    const [x, y] = at, { w, h } = windowSize();
    el.style.setProperty("--rx", `${x}px`);
    el.style.setProperty("--ry", `${y}px`);
    el.style.setProperty("--rr", `${Math.hypot(Math.max(x, w - x), Math.max(y, h - y))}px`);
  }
  // The picture of the old look is taken see-through, as it stands. The new one is solid, and a cover closes under the old one.
  const t = (running = document.startViewTransition(() => { if (at) el.dataset.under = el.dataset.scheme; change(); return tick(); })); // tick: the new picture hears of its wallpaper
  const ready = t.ready.then(() => new Promise((r) => setTimeout(r, COVER)), () => {}); // a skipped fade rejects `ready`; that is expected
  if (at) cover = ready;
  // The skipped one finishes after the new one starts: only the latest clears the flag.
  return t.finished.catch(() => {}).then(() => {
    if (running !== t) return;
    running = turning = undefined;
    delete el.dataset.recolor;
    delete el.dataset.under;
  });
}

/** A circle of light and dark that is on its way. The next press turns it round where it is: `back` runs once it has closed, unseen. */
let turning: { dark: boolean; t: ViewTransition; back?: () => void } | undefined;
const circleOf = () => document.documentElement.getAnimations({ subtree: true }).filter((a) => (a.effect as KeyframeEffect | null)?.pseudoElement?.startsWith("::view-transition") && a.playState !== "finished");
async function turnRound(set: () => void) {
  const me = turning!, on = !me.back;
  me.back = on ? set : undefined;
  await me.t.ready.catch(() => {});
  if (turning !== me || !!me.back !== on) return;
  const all = circleOf();
  for (const a of all) { a.reverse(); }
  if (!on) return;
  // Shut again: the circle is held at nothing while the page under it takes its old look back, so no picture of the new one is left to blink.
  const look = () => {
    if (turning !== me || !me.back) return;
    if (all.length && all.some((a) => a.playState === "running" && (a.currentTime as number) > 0.5)) return void requestAnimationFrame(look);
    for (const a of all) { a.pause(); a.currentTime = 0; }
    me.back();
    turning = undefined;
    void tick().then(() => requestAnimationFrame(() => requestAnimationFrame(() => me.t.skipTransition())));
  };
  requestAnimationFrame(look);
}

function showPalette(id: PaletteId, from?: [number, number]) {
  reveal(() => { save("palette", (theme.palette = id)); apply(); }, from);
}
/** A palette picked by hand stays its full time: the rotation timer starts again from now.
    With a click, the new colours spread out from it. */
export function choosePalette(id: PaletteId, e?: MouseEvent) {
  theme.picks++;
  if (id === theme.palette && !running) save("palette", id); // the one in use: kept as the pick, with nothing to show
  else showPalette(id, e ? at(e) : undefined);
  schedule();
}

/** The centre of the clicked control, or the top middle of the window when there is none. */
const at = (e?: MouseEvent): [number, number] => {
  const b = e?.currentTarget instanceof Element ? boxOf(e.currentTarget) : undefined;
  return b ? [b.left + b.width / 2, b.top + b.height / 2] : [windowSize().w / 2, 0];
};

let presses = 0, waits: boolean | undefined; // the look whose wallpaper is on its way
export async function setScheme(pick: SchemePick, e?: MouseEvent) {
  const now = pick === "auto" ? theme.windowsDark : pick === "dark", from = at(e), me = ++presses; // `e` knows its button only now
  const set = () => { save("scheme", (theme.scheme = pick)); theme.picks++; apply(); };
  waits = undefined;
  const goes = turning && (turning.back ? !turning.dark : turning.dark); // the look that the circle on its way ends in
  if (now !== (goes ?? schemeIsDark())) sound(now ? "dark" : "light");
  else if (!running) return set(); // "Match Windows" that looks the same: nothing to show
  if (turning && now !== goes) return turnRound(set);
  if (turning) return;
  waits = now;
  await ahead(now);
  if (me === presses) waits = undefined;
  if (me !== presses) return; // pressed again while the wallpaper was on its way
  const done = reveal(set, from);
  turning = { dark: now, t: running! };
  if (!running) turning = undefined;
  return done;
}

/** The top bar's one-click light/dark switch. Leaves auto. */
export function flipScheme(e?: MouseEvent) {
  const dark = turning ? (turning.back ? !turning.dark : turning.dark) : waits ?? schemeIsDark();
  void setScheme(dark ? "light" : "dark", e);
}

// Palette rotation: every `rotate` minutes the palette moves to the next ticked one, with the slow crossfade.
export const ROTATE = [{ min: 0, label: "Off" }, { min: 15, label: "15 min" }, { min: 30, label: "30 min" }, { min: 60, label: "1 hour" }] as const;
export const rotation = $state({
  min: Number(read("palette.rotate", ["0", "15", "30", "60"], "0")),
  pool: ((): PaletteId[] => { try { return poolOf(localStorage.getItem("palette.pool") ?? ""); } catch { return poolOf(""); } })(), // the ticked ones
});

let timer: ReturnType<typeof setInterval> | undefined;
function schedule() {
  clearInterval(timer);
  if (!rotation.min || rotation.pool.length < 2) return;
  timer = setInterval(() => {
    if (document.hidden) return;
    const order: PaletteId[] = PALETTES.map((p) => p.id);
    const i = order.indexOf(theme.palette);
    const next = [...order.slice(i + 1), ...order.slice(0, i + 1)].find((id) => rotation.pool.includes(id));
    if (next && next !== theme.palette) showPalette(next);
  }, rotation.min * 60_000);
}

export function setRotate(min: number) {
  save("palette.rotate", String((rotation.min = min)));
  schedule();
}

/** "Each start": src/app.html picks the palette before the first paint. */
export const launch = $state({ on: read<string>("palette.launch", ["0", "1"], "0") === "1" });
export function setLaunch(on: boolean) {
  save("palette.launch", (launch.on = on) ? "1" : "0");
}

/** Tick or untick a palette. The last ticked one stays. */
export function togglePool(id: PaletteId) {
  const on = rotation.pool.includes(id);
  if (on && rotation.pool.length === 1) return;
  rotation.pool = PALETTES.map((p): PaletteId => p.id).filter((p) => (p === id ? !on : rotation.pool.includes(p)));
  save("palette.pool", rotation.pool.join(","));
  schedule();
}
schedule();

dark.addEventListener("change", () => {
  const set = () => { theme.windowsDark = dark.matches; apply(); };
  if (theme.scheme === "auto") void ahead(dark.matches).then(() => reveal(set, at())); else set();
});
apply();
