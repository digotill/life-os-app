// Pure rules for the page switches and the Today card order. No Tauri or $lib imports, so node can test it.

export type SubLike = { href: string };
export type AreaLike = { id: string; subs: SubLike[]; gap?: true; one?: true };

const under = (path: string, href: string) => path === href || path.startsWith(href + "/");

/** The area a page stands in: the one with its tab, whatever the address (/shopping is a tab of Money), else the one its address starts with. */
export const homeOf = <A extends AreaLike>(areas: A[], path: string): A | undefined =>
  areas.find((a) => a.subs.some((s) => (s.href === "/" ? path === "/" : under(path, s.href)))) ?? areas.find((a) => under(path, "/" + a.id));

/** The areas left after the switches: a hidden area, or one whose sub-pages are all hidden, goes; so do hidden sub-pages. Overview itself stays.
    The room above a group stays when its first name is off: it goes to the next name of the group. */
export function visibleAreas<A extends AreaLike>(areas: A[], hidden: string[]): A[] {
  const left: A[] = [];
  let gap: true | undefined;
  for (const a of areas) {
    gap ||= a.gap;
    const subs = a.subs.filter((s) => s.href === "/" || !hidden.includes(s.href));
    if (!subs.length || (a.id !== "overview" && hidden.includes(a.id))) continue;
    left.push(gap && !a.gap ? { ...a, subs, gap } : { ...a, subs });
    gap = undefined;
  }
  return left;
}

/** What stands in the settings for a name that is hidden whole: its tabs one by one, so one that joins it later still shows.
    A name of one's own goes by its sections: it may be called otherwise later. */
export const switchesOf = (a: AreaLike): string[] => (a.one || (a.subs.length < 2 && !a.id.startsWith("own-")) ? [a.id] : a.subs.map((s) => s.href));
/** The hidden pages after a name or a tab, `what`, goes or comes back. */
export function hiddenAfter(areas: AreaLike[], hidden: string[], what: string, off: boolean): string[] {
  const a = areas.find((a) => a.id === what), own = a ? switchesOf(a) : [what];
  const left = hidden.filter((h) => h !== what && !own.includes(h));
  return off ? [...left, ...own] : left;
}

/** What is hidden, by name: a name that is gone whole once, else each of its tabs. */
export const hiddenNames = (areas: { id: string; label: string; subs: (SubLike & { label: string })[] }[], hidden: string[]): { what: string; label: string }[] =>
  areas.flatMap((a) => (!visibleAreas([a], hidden).length ? [{ what: a.id, label: a.label }] : a.subs.filter((s) => s.href !== "/" && hidden.includes(s.href)).map((s) => ({ what: s.href, label: `${a.label}, ${s.label}` }))));

/** True when a page's area or the page itself is switched off. Overview, Settings and unknown paths are never off.
    A page with no name in the menu has a switch of its own. */
export function isOff(areas: AreaLike[], hidden: string[], href: string): boolean {
  href = href.split("#")[0]; // a place on a page goes with its page
  const area = homeOf(areas, href);
  if (!area) return hidden.includes(href);
  const left = visibleAreas([area], hidden)[0];
  if (!left) return true;
  const sub = area.subs.filter((s) => under(href, s.href)).sort((a, b) => b.href.length - a.href.length)[0]; // /notes/lists is Lists, not Notes
  return !!sub && !left.subs.some((s) => s.href === sub.href);
}

/** Moves the item at `from` to `to`, clamped; a copy. */
export function move<T>(list: T[], from: number, to: number): T[] {
  const out = [...list];
  if (from < 0 || from >= out.length) return out;
  const [x] = out.splice(from, 1);
  out.splice(Math.max(0, Math.min(out.length, to)), 0, x);
  return out;
}

/** A settings.json value as a list of strings; anything else is empty, so a hand edit cannot break the app. */
export const strings = (v: unknown): string[] => (Array.isArray(v) ? v.filter((x): x is string => typeof x === "string") : []);

/** settings.json `calendar_colors`: calendar id to #rrggbb; anything else is dropped. */
export const hexMap = (v: unknown): Record<string, string> =>
  Object.fromEntries(Object.entries(v && typeof v === "object" ? v : {}).filter((e): e is [string, string] => typeof e[1] === "string" && /^#[0-9a-f]{6}$/i.test(e[1])));

/** Switches by name; anything that is not a yes or no is left out. */
export const flags = (v: unknown): Record<string, boolean> =>
  Object.fromEntries(Object.entries(v && typeof v === "object" ? v : {}).filter((e): e is [string, boolean] => typeof e[1] === "boolean"));

/** The calendars left after the user's switches. The main calendar (primary) has no switch, so it always stays. */
export const shownCals = <C extends { id: string; primary: boolean }>(cals: C[], off: string[]): C[] => cals.filter((c) => c.primary || !off.includes(c.id));

/** His town: its own name in the settings file, else the first city of Updates. An empty name was taken out on purpose (updates/places.rs has the same rule). */
export const townOf = (s: Record<string, unknown>): string => {
  if (typeof s.weather_town === "string") return s.weather_town.trim();
  const first = Array.isArray(s.updates_cities) ? (s.updates_cities[0] as { name?: unknown } | undefined)?.name : "";
  return typeof first === "string" ? first : "";
};

/** Text size (Settings > Appearance): the whole app is zoomed by it. A hand edit outside the steps falls back to 1. */
export const TEXT_SIZES = [["0.9", "Small"], ["1", "Normal"], ["1.1", "Large"], ["1.25", "Larger"]] as const;
export const textSize = (v: unknown): number => (TEXT_SIZES.some(([k]) => Number(k) === v) ? (v as number) : 1);

/** The file's settings, with the changes that are still on their way to it: an older answer does not undo a newer change. */
export const withPending = (file: Record<string, unknown>, pending: Map<string, { v: unknown }>): Record<string, unknown> => ({ ...file, ...Object.fromEntries([...pending].map(([k, p]) => [k, p.v])) });

/** How long animations take, as a factor of the lengths in the code: Calm is slowest. settings.json holds the name. */
export const SPEEDS = [["calm", "Calm", 1.9], ["normal", "Normal", 1.4], ["quick", "Quick", 1]] as const;
/** Before the names, the file held a factor: Calm 1.4, Normal 1, Quick 0.7. Each choice keeps its name. */
const OLD_SPEEDS: Record<number, string> = { 1.4: "calm", 1: "normal", 0.7: "quick" };
export const speedOf = (v: unknown): string => (SPEEDS.some(([k]) => k === v) ? (v as string) : (typeof v === "number" && OLD_SPEEDS[v]) || "normal");
/** The playback rate for a speed: a 1.4 times longer animation plays at 1 / 1.4. */
export const rateOf = (speed: string) => Math.round(1000 / (SPEEDS.find(([k]) => k === speed) ?? SPEEDS[1])[2]) / 1000;

/** Where the pages are listed on the laptop. A phone always has the bottom bar. */
export const MENUS = [["top", "Top bar"], ["side", "Sidebar"]] as const;
export const menuOf = (v: unknown): string => (v === "side" ? "side" : "top");

/** What blurs the screen behind the pill. The background process reads it each time the pill shows. */
export const PILL_BLURS = [{ v: "auto", label: "Auto" }, { v: "windows", label: "Windows" }, { v: "own", label: "Life OS" }, { v: "off", label: "Off" }];
export const blurOf = (v: unknown): string => (PILL_BLURS.some((b) => b.v === v) ? (v as string) : "auto");
