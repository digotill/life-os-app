// The menu: 14 names. A name with more than one page shows them as tabs (ui/PageTabs.svelte), the same everywhere.
// A page shows only once it exists: no dead buttons. An address that moved goes into moved.ts, never away.
import type { Fx } from "$lib/motion";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { homeOf } from "./prefs-logic.ts";

/** `shut`: it stands behind the PIN, so it is never kept or shown in two halves. */
export type Sub = { href: string; label: string; shut?: true; /** other words that Search finds it by */ words?: string };
/** Each area, page and tab has an icon in lib/icons/drawings.ts. `fx` is the change from tab to tab (DESIGN.md, Motion).
    `opens`: the tab it opens on when that is not the first. `gap`: a little room above it in the sidebar.
    `one`: its tabs are views of one page, which moves them itself, and none can be hidden. `always`: it and its tabs cannot be hidden. */
export type Area = { id: string; label: string; fx: Fx; subs: Sub[]; opens?: string; gap?: true; one?: true; always?: true };

const ALL: Area[] = [
  { id: "overview", label: "Overview", fx: "morph", subs: [{ href: "/", label: "Overview" }, { href: "/updates", label: "Updates" }] },
  {
    id: "calendar", label: "Calendar", fx: "slide", opens: "/calendar/week", one: true,
    subs: [{ href: "/calendar/day", label: "Day" }, { href: "/calendar/week", label: "Week" }, { href: "/calendar/month", label: "Month" }, { href: "/calendar/year", label: "Year" }, { href: "/calendar/details", label: "Details" }],
  },
  {
    id: "plan", label: "Plan", fx: "stack",
    subs: [{ href: "/plan", label: "To-do" }, { href: "/notes", label: "Notes" }, { href: "/notes/lists", label: "Lists" }, { href: "/plan/dump", label: "Brain dump" }, { href: "/plan/focus", label: "Focus" }, { href: "/plan/clock", label: "Clock" }],
  },
  { id: "jarvis", label: "Jarvis", fx: "stack", subs: [{ href: "/jarvis", label: "Jarvis" }, { href: "/jarvis/brain", label: "Second brain", words: "notes obsidian about me memory" }, { href: "/jarvis/settings", label: "Settings", words: "claude key calendar picture memory remembers folders" }] },
  { id: "media", label: "Media", fx: "still", gap: true, subs: [{ href: "/media/watch", label: "Watch" }, { href: "/media/read", label: "Read" }] },
  { id: "music", label: "Music", fx: "still", subs: [{ href: "/media/music", label: "Music" },
    { href: "/media/lyrics", label: "Lyrics" },
  ] },
  { id: "games", label: "Games", fx: "fade", subs: [{ href: "/games", label: "Games" }] },
  {
    id: "photos", label: "Photos", fx: "circle",
    subs: [{ href: "/photos", label: "Photos", words: "add phone camera roll slideshow" }, { href: "/photos/screenshots", label: "Screenshots" }, { href: "/photos/clips", label: "Clips" }, { href: "/photos/albums", label: "Albums" }, { href: "/photos/review", label: "Review" }],
  },
  {
    id: "life", label: "Life", fx: "morph",
    subs: [{ href: "/journal", label: "Journal" }, { href: "/journal/reset", label: "Sunday reset" }, { href: "/travel", label: "Travel" }, { href: "/map", label: "Map", words: "places where home leave way" }, { href: "/people", label: "People" }],
  },
  {
    id: "wellbeing", label: "Wellbeing", fx: "breath", gap: true,
    subs: [{ href: "/fitness", label: "Fitness" }, { href: "/wellbeing/self-care", label: "Self-care" }, { href: "/wellbeing/meals", label: "Meals" }],
  },
  { id: "money", label: "Money", fx: "fade", subs: [{ href: "/money", label: "Spending" }, { href: "/shopping", label: "Shopping" }] },
  { id: "learning", label: "Learning", fx: "fade", subs: [{ href: "/learning", label: "Learning" },
    { href: "/learning/driving", label: "Driving test" },
  ] },
  { id: "pc", label: "PC", fx: "slide", gap: true, subs: [{ href: "/pc/apps", label: "Apps" }, { href: "/pc/activity", label: "Activity" }, { href: "/pc/storage", label: "Storage" }, { href: "/pc/bin", label: "Bin", words: "deleted photos trash recycle" }, { href: "/pc/settings", label: "Settings" }] },
  { id: "settings", label: "Settings", fx: "fade", always: true, subs: [{ href: "/settings/wallpapers", label: "Wallpapers" }, { href: "/settings/screensaver", label: "Screensaver" }, { href: "/settings", label: "General" }] },
];

for (const a of ALL) if (a.id === "games") { a.subs[0].label = "Installed"; a.subs.push({ href: "/games/discover", label: "Discover" }); }
for (const a of ALL) if (a.id === "pc") a.subs.splice(-1, 0, { href: "/pc/cat", label: "Cat" });

/** What a right click can hide (shell/hide.ts): the names and the tabs under them. Overview itself always shows, and so does Settings. */
export const SWITCHES = [...ALL.filter((a) => a.id !== "overview" && !a.always).map((a) => a.id), ...ALL.filter((a) => a.subs.length > 1 && !a.one && !a.always).flatMap((a) => a.subs.map((s) => s.href)).filter((h) => h !== "/")];

// A paired phone (lib/link/door.ts) never sees documents, faces, private photos, nor what starts with this computer.
const onPhone = typeof document !== "undefined" && "web" in document.documentElement.dataset;
if (onPhone) for (const a of ALL) a.subs = a.subs.filter((s) => !["/pc/settings", "/people", "/jarvis/brain", "/map"].includes(s.href));
if (onPhone) for (const a of ALL) a.subs = a.subs.filter((s) => s.href !== "/media/lyrics");
if (onPhone) for (const a of ALL) a.subs = a.subs.filter((s) => s.href !== "/pc/cat");
/** The names in the menu, in its order. The sections of one's own are among them (`setOwn`). */
export const AREAS = ALL.filter((a) => a.subs.length);

const under = (path: string, href: string) => path === href || path.startsWith(href + "/");

/** The area of a path; undefined for a page with no name in the menu. The tabs say it: /shopping stands under Money. */
export const areaOf = (path: string) => homeOf(AREAS, path);

/** The index of the tab a path is on, -1 when none: the longest address that fits, so /notes/lists is Lists and not Notes. */
export const subIndex = (a: Area, path: string) => a.subs.reduce((best, s, i) => (under(path, s.href) && s.href.length > (a.subs[best]?.href.length ?? 0) ? i : best), -1);

/** Where a name opens before a tab was kept, and where a press on the open name goes back to. */
export const startOf = (a: Area) => a.subs.find((s) => s.href === a.opens)?.href ?? a.subs[0].href;
/** Where a name of the menu leads: `spot`, the page of it that was left in this visit, such as the habits of Overview, else `tab`, the one
    kept from the last time, else its first. `off`: a page that is hidden by now. */
export function leadsTo(a: Area, spot: string | undefined, tab: string | undefined, off: (path: string) => boolean): string {
  const ok = (p: string | undefined): p is string => !!p && areaOf(p)?.id === a.id && !off(p);
  return ok(spot) ? spot : ok(tab) && a.subs.some((s) => s.href === tab) ? tab : startOf(a);
}

/** A page for Search. `part`: a place on another page, after its "#". */
export type Page = Sub & { area: string; part?: true };
const tabs = (a: Area): Page[] => a.subs.map((s) => ({ ...s, area: a.subs.length > 1 ? a.label : "" }));
/** Every page, for Search. */
export const PAGES: Page[] = [
  ...AREAS.flatMap(tabs),
  // Pages with no tab of their own: they open from the page they belong to, and from Search.
  { href: "/overview/habits", label: "Habits", area: "Overview" },
  { href: "/plan#projects", label: "Projects", area: "Plan", part: true },
  ...(onPhone ? [] : [{ href: "/pc/apps#start-up", label: "Start-up", area: "PC", part: true as const }]),
  ...(onPhone ? [] : [{ href: "/photos/private", label: "Private photos", area: "Photos", shut: true as const }, { href: "/photos/albums/documents", label: "Documents", area: "Photos", shut: true as const }]),
  ...(onPhone ? [] : [{ href: "/photos/doubles", label: "Double photos", area: "Photos" }]),
  { href: "/settings/start", label: "Start here", area: "Settings" },
];

// ---- Sections of one's own (lib/own): each is a page, a tab under a name of the menu or a name itself ----
export type OwnTab = { id: string; name: string; /** the name in the menu it stands under, "" for one of its own */ under: string };
export const OWN = "/own/";
export const ownHref = (id: string) => OWN + encodeURIComponent(id);
const BUILT = [...AREAS], BUILT_PAGES = [...PAGES], flat = (s: string) => s.trim().toLowerCase();
/** The names a section can stand under. The Calendar is one page with views, and Settings always stays as it is. */
export const HOMES = BUILT.filter((a) => !a.one && !a.always).map((a) => a.label);
/** Puts the sections into the menu, in place: whoever holds AREAS or PAGES has them. A tab comes last, but for one that ends with Settings. */
export function setOwn(all: OwnTab[]) {
  const mine = new Map<string, Area>(), under = new Map<string, Sub[]>(), pages: Page[] = [];
  for (const s of all) {
    const at = BUILT.find((a) => !a.one && !a.always && [a.id, flat(a.label)].includes(flat(s.under))), sub: Sub = { href: ownHref(s.id), label: s.name };
    if (at) under.set(at.id, [...(under.get(at.id) ?? []), sub]);
    else {
      const label = s.under.trim() || s.name.trim(), id = `own-${flat(label)}`, a = mine.get(id) ?? { id, label, fx: "fade", subs: [] };
      a.subs.push(sub);
      mine.set(id, a);
    }
    pages.push({ ...sub, area: at?.label ?? (flat(s.under) === flat(s.name) ? "" : s.under.trim()) });
  }
  const put = (a: Area): Area => {
    const more = under.get(a.id), end = a.subs.at(-1)?.label === "Settings" ? -1 : a.subs.length;
    return more ? { ...a, subs: [...a.subs.slice(0, end), ...more, ...a.subs.slice(end)] } : a;
  };
  const areas = BUILT.map(put), pc = areas.findIndex((a) => a.id === "pc");
  areas.splice(pc < 0 ? areas.length : pc, 0, ...mine.values());
  AREAS.splice(0, AREAS.length, ...areas);
  PAGES.splice(0, PAGES.length, ...BUILT_PAGES, ...pages);
}

/** The name of the page at a path: the longest address that fits. The window title, so a screen reader says where a page change went. */
export const titleOf = (path: string) => {
  const p = PAGES.filter((p) => under(path, p.href)).sort((a, b) => b.href.length - a.href.length)[0];
  return p ? `${p.label} · Life OS` : "Life OS";
};
