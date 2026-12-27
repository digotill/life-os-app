// The menu: 15 names. A name with more than one page shows them as tabs (ui/PageTabs.svelte), the same everywhere.
// A page shows only once it exists: no dead buttons. An address that moved goes into moved.ts, never away.
import type { Fx } from "$lib/motion";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { homeOf } from "./prefs-logic.ts";

/** `shut`: it stands behind the PIN, so the tutorial stays out. `some`: it is there only while something waits in it, with the number
    `n` (media/review.svelte.ts), so it has no switch. */
export type Sub = { href: string; label: string; shut?: true; some?: true; n?: number };
/** Each area, page and tab has an icon in lib/icons/drawings.ts. `fx` is the change from tab to tab (DESIGN.md, Motion).
    `opens`: the tab it opens on when that is not the first. `gap`: a little room above it in the sidebar.
    `one`: its tabs are views of one page, which moves them itself, and none can be hidden. `always`: it and its tabs cannot be hidden. */
export type Area = { id: string; label: string; fx: Fx; subs: Sub[]; opens?: string; gap?: true; one?: true; always?: true };

const ALL: Area[] = [
  { id: "overview", label: "Overview", fx: "morph", subs: [{ href: "/", label: "Overview" }] },
  { id: "updates", label: "Updates", fx: "fade", subs: [{ href: "/updates", label: "Updates" }] },
  {
    id: "calendar", label: "Calendar", fx: "slide", opens: "/calendar/week", one: true,
    subs: [{ href: "/calendar/day", label: "Day" }, { href: "/calendar/week", label: "Week" }, { href: "/calendar/month", label: "Month" }, { href: "/calendar/year", label: "Year" }, { href: "/calendar/details", label: "Details" }],
  },
  {
    id: "plan", label: "Plan", fx: "stack",
    subs: [{ href: "/plan", label: "To-do" }, { href: "/plan/focus", label: "Focus" }, { href: "/plan/travel", label: "Travel" }, { href: "/plan/documents", label: "Documents", shut: true }],
  },
  {
    id: "wellbeing", label: "Wellbeing", fx: "breath", gap: true,
    subs: [{ href: "/wellbeing/self-care", label: "Self-care" }, { href: "/wellbeing/meals", label: "Meals" }, { href: "/wellbeing/cleaning", label: "Cleaning" }, { href: "/fitness", label: "Fitness" }],
  },
  { id: "money", label: "Money", fx: "fade", subs: [{ href: "/money", label: "Spending" }, { href: "/shopping", label: "Shopping" }] },
  { id: "learning", label: "Learning", fx: "fade", subs: [{ href: "/learning", label: "Learning" }] },
  { id: "media", label: "Media", fx: "still", gap: true, subs: [{ href: "/media/watch", label: "Watch" }, { href: "/media/read", label: "Read" }, { href: "/media/games", label: "Games" }, { href: "/media/music", label: "Music" }] },
  {
    id: "photos", label: "Photos", fx: "circle",
    subs: [{ href: "/photos", label: "Photos" }, { href: "/photos/review", label: "Review", some: true }, { href: "/photos/screenshots", label: "Screenshots" }, { href: "/photos/clips", label: "Clips" }, { href: "/photos/albums", label: "Albums" }],
  },
  { id: "people", label: "People", fx: "fade", subs: [{ href: "/people", label: "People" }] },
  { id: "journal", label: "Journal", fx: "ink", gap: true, subs: [{ href: "/journal", label: "Journal" }, { href: "/journal/reset", label: "Sunday reset" }] },
  { id: "notes", label: "Notes", fx: "slide", subs: [{ href: "/notes", label: "Notes" }, { href: "/notes/lists", label: "Lists" }] },
  { id: "jarvis", label: "Jarvis", fx: "fade", subs: [{ href: "/jarvis", label: "Jarvis" }] },
  { id: "pc", label: "PC", fx: "slide", gap: true, subs: [{ href: "/pc/apps", label: "Apps" }, { href: "/pc/activity", label: "Activity" }, { href: "/pc/storage", label: "Storage" }, { href: "/pc/bin", label: "Bin" }] },
  { id: "settings", label: "Settings", fx: "fade", always: true, subs: [{ href: "/settings/wallpapers", label: "Wallpapers" }, { href: "/settings", label: "General" }, { href: "/settings/pc", label: "PC" }] },
];

/** What a right click can hide (shell/hide.ts): the names and the tabs under them. Overview itself always shows, and so does Settings. */
export const SWITCHES = [...ALL.filter((a) => a.id !== "overview" && !a.always).map((a) => a.id), ...ALL.filter((a) => a.subs.length > 1 && !a.one && !a.always).flatMap((a) => a.subs.filter((s) => !s.some).map((s) => s.href)).filter((h) => h !== "/")];

// A paired phone (lib/link/door.ts) never sees documents, faces, private photos or what waits in the review, nor what starts
// with this computer. `review.trial` is for the app test, whose pages come over the link too: only a test build answers it (link/table.rs).
const onPhone = typeof document !== "undefined" && "web" in document.documentElement.dataset;
if (onPhone) for (const a of ALL) a.subs = a.subs.filter((s) => !(["/plan/documents", "/settings/pc", "/people"].includes(s.href) || (s.some && localStorage.getItem("review.trial") !== "1")));
/** The names in the menu, in its order. */
export const AREAS = ALL.filter((a) => a.subs.length);

const under = (path: string, href: string) => path === href || path.startsWith(href + "/");

/** The area of a path; undefined for a page with no name in the menu. The tabs say it: /shopping stands under Money. */
export const areaOf = (path: string) => homeOf(AREAS, path);

/** The index of the tab a path is on, -1 when none: the longest address that fits, so /notes/lists is Lists and not Notes. */
export const subIndex = (a: Area, path: string) => a.subs.reduce((best, s, i) => (under(path, s.href) && s.href.length > (a.subs[best]?.href.length ?? 0) ? i : best), -1);

/** Where a name opens before a tab was kept, and where a press on the open name goes back to. */
export const startOf = (a: Area) => a.subs.find((s) => s.href === a.opens)?.href ?? a.subs[0].href;
/** Where a name of the menu leads: `spot`, the page of it that was left in this visit, such as the vision board of Plan, else `tab`, the one
    kept from the last time, else its first. `off`: a page that is hidden by now. */
export function leadsTo(a: Area, spot: string | undefined, tab: string | undefined, off: (path: string) => boolean): string {
  const ok = (p: string | undefined): p is string => !!p && areaOf(p)?.id === a.id && !off(p);
  return ok(spot) ? spot : ok(tab) && a.subs.some((s) => s.href === tab) ? tab : startOf(a);
}

/** A page for Search. `part`: a place on another page, after its "#". */
export type Page = Sub & { area: string; part?: true };
const tabs = (a: Area): Page[] => a.subs.map((s) => ({ ...s, area: a.subs.length > 1 ? a.label : "" }));
/** Every page, for Search and the tutorial. */
export const PAGES: Page[] = [
  ...AREAS.flatMap(tabs),
  // Pages with no tab of their own: they open from the page they belong to, and from Search.
  { href: "/overview/habits", label: "Habits", area: "Overview" },
  { href: "/plan#projects", label: "Projects", area: "Plan", part: true },
  { href: "/plan#goals", label: "Goals", area: "Plan", part: true },
  { href: "/plan/vision", label: "Vision board", area: "Plan" },
  ...(onPhone ? [] : [{ href: "/pc/apps#start-up", label: "Start-up", area: "PC", part: true as const }]),
  ...(onPhone ? [] : [{ href: "/photos/private", label: "Private photos", area: "Photos", shut: true as const }]),
  { href: "/shopping/have", label: "What you have", area: "Shopping" },
  { href: "/settings/start", label: "Start here", area: "Settings" },
];

/** The name of the page at a path: the longest address that fits. The window title, so a screen reader says where a page change went. */
export const titleOf = (path: string) => {
  const p = PAGES.filter((p) => under(path, p.href)).sort((a, b) => b.href.length - a.href.length)[0];
  return p ? `${p.label} · Life OS` : "Life OS";
};
