// Where the pages of the old menu are now. Every old address goes through here: a link, a line in the bell, a press on the pill,
// the tab kept for the next visit, the hidden pages in settings.json and the place in the tutorial. No imports, so node can test it.

/** Old address > new one, a place on a page after its "#". An address of an area alone opens its first tab. */
export const MOVED: Record<string, string> = {
  "/overview": "/",
  "/calendar": "/calendar/week", "/calendar/today": "/", "/overview/today": "/",
  "/goals": "/plan#goals", "/goals/steps": "/plan#goals", "/goals/habits": "/overview/habits", "/goals/vision": "/plan/vision",
  "/productivity": "/plan", "/productivity/todo": "/plan", "/productivity/focus": "/plan/focus", "/productivity/projects": "/plan#projects",
  "/productivity/work": "/plan#projects", "/productivity/projects/work": "/plan#projects",
  "/plan/todo": "/plan",
  "/plan/projects": "/plan#projects",
  "/plan/goals": "/plan#goals",
  "/travel": "/plan/travel", "/wellbeing/fitness": "/fitness",
  // Pages that went. Their files stay on the disk, and an old link opens what stands beside them.
  "/wellbeing": "/wellbeing/self-care", "/wellbeing/health": "/wellbeing/self-care", "/wellbeing/health/doctor": "/wellbeing/self-care", "/notes/papers": "/plan/documents",
  "/life/people": "/people",
  "/home": "/wellbeing/cleaning", "/home/cleaning": "/wellbeing/cleaning", "/home/closet": "/shopping/have", "/wellbeing/closet": "/shopping/have", "/home/money": "/money",
  "/life": "/plan/travel", "/life/travel": "/plan/travel", "/life/learning": "/learning", "/life/papers": "/plan/documents",
  "/media/clips": "/photos/clips", "/media/photos": "/photos", "/media/lists": "/notes/lists",
  "/mind": "/journal", "/mind/journal": "/journal", "/mind/journal/reset": "/journal/reset", "/mind/reset": "/journal/reset",
  "/mind/notes": "/notes", "/mind/notes/lists": "/notes/lists", "/mind/lists": "/notes/lists", "/mind/jarvis": "/jarvis", "/jarvis/make": "/jarvis",
  "/pc": "/pc/apps", "/pc/capture": "/settings/pc", "/pc/updates": "/pc/apps", "/pc/startup": "/pc/apps#start-up", "/pc/playtime": "/media/games", "/media/games/playtime": "/media/games",
  "/start": "/settings/start", "/settings/capture": "/settings/pc", "/pc/apps/updates": "/pc/apps",
  // Parts of Settings that stand on another tab now. The page of Settings asks here too, for a link that came straight to it.
  "/settings#s-capture": "/settings/pc#s-capture", "/settings#s-pill": "/settings/pc#s-pill", "/settings#s-start": "/settings/pc#s-start", "/settings#s-look": "/settings/wallpapers",
};

/** Places on a page that is still there, which stand on another page now. */
const SPOTS: Record<string, string> = { "/settings#s-jarvis": "/jarvis#s-key", "/settings#s-key": "/jarvis#s-key", "/settings#s-make": "/jarvis#s-make", "/settings#s-shopping": "/jarvis#s-shopping" };

/** The address today: what stands after `?` or `#` comes along, and an address that did not move stays as it is. */
export function nowAt(href: string): string {
  if (MOVED[href]) return MOVED[href];
  if (SPOTS[href]) return SPOTS[href];
  const [, path, rest] = /^([^?#]*)(.*)$/s.exec(href)!;
  const to = MOVED[path.replace(/(.)\/+$/, "$1")];
  if (!to) return href;
  const [now, place] = to.split("#");
  return place && !rest.includes("#") ? `${now}${rest}#${place}` : now + rest;
}

/** What an old area held, for one that was hidden whole, and the pages that are two tabs now. The areas that kept their name keep
    their switch, for what they hold now. */
const HELD: Record<string, string[]> = {
  goals: [], // it is a part of Plan and of Overview now
  productivity: ["/plan", "/plan/focus"],
  home: ["/wellbeing/cleaning", "/money"],
  // Fitness and Shopping were names of their own: Wellbeing or Money hidden whole did not mean them.
  fitness: ["/fitness"], shopping: ["/shopping"], money: ["/money"], wellbeing: ["/wellbeing/self-care", "/wellbeing/meals", "/wellbeing/cleaning"],
  "/wellbeing/closet": [], "/home/closet": [], // the clothes are a tile of Shopping now, and Shopping was not the one hidden
  life: ["/plan/travel", "learning"],
  travel: ["/plan/travel"], // it was a name of its own
  "/wellbeing": [], "/wellbeing/health": [], "/wellbeing/health/doctor": [], "/notes/papers": [], "/life/papers": [], // they went: what stands beside them was not hidden
  // Names of their own before the 12, tabs now. Notes and Photos have no line here: this is read at each start, so hiding one whole would not last.
  updates: ["/updates"], people: ["/people"], journal: ["/journal", "/journal/reset"],
  mind: ["notes", "jarvis"],
  "/jarvis/make": [], // a part of Jarvis now, and Jarvis was not the one hidden
  "/pc/updates": [], "/pc/startup": [], // parts of Apps now, and Apps was not the one hidden
  "/mind/journal": ["/journal", "/journal/reset"], "/mind/notes": ["/notes", "/notes/lists"],
  "/media/photos": ["/photos", "/photos/albums"], "/media/clips": ["/photos/clips", "/photos/screenshots"],
};

/** The hidden pages of settings.json by their names of today. `known` are the switches there are: a page without one is never hidden,
    or nothing could bring it back. */
export function hiddenNow(hidden: string[], known: string[]): string[] {
  const all = hidden.flatMap((h) => HELD[h] ?? [nowAt(h)]).map((h) => (known.includes(h) ? h : h.slice(1))); // an area with one page has the area's switch
  return [...new Set(all)].filter((h) => known.includes(h));
}

/** The tab each name was left on, from the menu before this one. The Calendar starts anew, on the week. */
export function tabsNow(old: Record<string, string>, areaOf: (path: string) => string | undefined): Record<string, string> {
  const out: Record<string, string> = {};
  for (const href of Object.values(old)) {
    const to = nowAt(String(href)), a = areaOf(to);
    if (a && a !== "calendar") out[a] ??= to;
  }
  return out;
}
