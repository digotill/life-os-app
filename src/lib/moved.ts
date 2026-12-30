// Where the pages of the old menu are now. Every old address goes through here: a link, a line in the bell, a press on the pill,
// the tab kept for the next visit, and the hidden pages in settings.json. No imports, so node can test it.

/** Old address > new one, a place on a page after its "#". An address of an area alone opens its first tab. */
export const MOVED: Record<string, string> = {
  "/overview": "/",
  "/calendar": "/calendar/week", "/calendar/today": "/", "/overview/today": "/",
  "/goals": "/plan#projects", "/goals/steps": "/plan#projects", "/goals/habits": "/overview/habits", "/goals/vision": "/plan",
  "/productivity": "/plan", "/productivity/todo": "/plan", "/productivity/focus": "/plan/focus", "/productivity/projects": "/plan#projects",
  "/productivity/work": "/plan#projects", "/productivity/projects/work": "/plan#projects",
  "/plan/todo": "/plan",
  "/plan/projects": "/plan#projects",
  "/plan/goals": "/plan#projects", "/plan/vision": "/plan", // each open goal is a project now
  "/plan/documents": "/photos/albums/documents",
  "/plan/travel": "/travel", "/wellbeing/fitness": "/fitness",
  // Pages that went. Their files stay on the disk, and an old link opens what stands beside them.
  "/wellbeing": "/fitness", "/wellbeing/health": "/wellbeing/self-care", "/wellbeing/health/doctor": "/wellbeing/self-care", "/notes/papers": "/photos/albums/documents",
  "/life/people": "/people", "/life/journal": "/journal", "/life/journal/reset": "/journal/reset", "/life/reset": "/journal/reset",
  "/photos/people": "/people", "/notes/journal": "/journal", "/notes/journal/reset": "/journal/reset", // the names they stood under before Life
  "/home": "/wellbeing/self-care", "/home/cleaning": "/wellbeing/self-care", "/wellbeing/cleaning": "/wellbeing/self-care", "/home/closet": "/shopping", "/wellbeing/closet": "/shopping", "/shopping/have": "/shopping", "/shopping?album=Groceries": "/wellbeing/meals", "/shopping/?album=Groceries": "/wellbeing/meals", "/home/money": "/money",
  "/life": "/journal", "/life/travel": "/travel", "/life/learning": "/learning", "/life/papers": "/photos/albums/documents",
  "/media": "/media/watch", "/media/games": "/games", "/media/clips": "/photos/clips", "/media/photos": "/photos", "/media/lists": "/notes/lists",
  "/mind": "/journal", "/mind/journal": "/journal", "/mind/journal/reset": "/journal/reset", "/mind/reset": "/journal/reset",
  "/mind/notes": "/notes", "/mind/notes/lists": "/notes/lists", "/mind/lists": "/notes/lists", "/mind/jarvis": "/jarvis", "/jarvis/make": "/jarvis",
  "/pc": "/pc/apps", "/pc/capture": "/pc/settings", "/pc/updates": "/pc/apps", "/pc/startup": "/pc/apps#start-up", "/pc/playtime": "/games", "/media/games/playtime": "/games",
  "/start": "/settings/start", "/settings/capture": "/pc/settings", "/settings/pc": "/pc/settings", "/pc/apps/updates": "/pc/apps",
  // Parts of Settings that stand on another page now. The page of Settings asks here too, for a link that came straight to it.
  "/settings#s-capture": "/pc/settings#s-capture", "/settings#s-pill": "/pc/settings#s-pill", "/settings#s-start": "/pc/apps#start-up", "/pc/settings#s-start": "/pc/apps#start-up", "/settings#s-look": "/settings/wallpapers",
};

/** Places on a page that is still there, which stand on another page now. */
const SPOTS: Record<string, string> = { "/settings#s-feeds": "/updates", "/plan#goals": "/plan#projects", "/settings#s-jarvis": "/jarvis/settings", "/settings#s-key": "/jarvis/settings#s-key", "/settings#s-make": "/jarvis/settings#s-make", "/jarvis#s-key": "/jarvis/settings#s-key", "/jarvis#s-make": "/jarvis/settings#s-make", "/jarvis#s-shopping": "/shopping", "/settings#s-shopping": "/shopping", "/settings#s-cat": "/pc/cat", "/pc/settings#s-cat": "/pc/cat", "/pc/settings#s-pet": "/pc/cat", "/settings#s-talk": "/pc/settings#s-talk", "/settings#s-pages": "/settings", "/settings#s-phone": "/settings" };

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
  goals: [], // each open one is a project of Plan now
  productivity: ["/plan", "/plan/focus"],
  home: ["/money"],
  // Fitness and Shopping were names of their own: Wellbeing or Money hidden whole did not mean them.
  fitness: ["/fitness"], shopping: ["/shopping"], money: ["/money"], wellbeing: ["/wellbeing/self-care", "/wellbeing/meals"],
  "/wellbeing/cleaning": [], "/home/cleaning": [], // a part of Self-care now, and Self-care was not the one hidden
  "/wellbeing/closet": [], "/home/closet": [], "/shopping/have": [], // the clothes went, and Shopping was not the one hidden
  travel: ["/travel"], // it was a name of its own
  "/wellbeing": [], "/wellbeing/health": [], "/wellbeing/health/doctor": [], "/notes/papers": [], "/life/papers": [], // they went: what stands beside them was not hidden
  notes: ["/notes", "/notes/lists"], // tabs of Plan since 19.2
  // Names of their own before the 12 of 18.1, tabs now. Photos and Life have no line here: this is read at each start, so hiding one whole would not last.
  updates: ["/updates"], people: ["/people"], journal: ["/journal", "/journal/reset"],
  mind: ["/notes", "/notes/lists"], // and Jarvis, which left the menu: nobody could bring it back there
  "/mind/jarvis": [], // hidden when it was a tab of Mind
  "/jarvis/make": [], // a part of Jarvis now, and Jarvis was not the one hidden
  "/pc/capture": [], "/settings/capture": [], // a part of Settings in PC, which nobody hid
  "/pc/updates": [], "/pc/startup": [], // parts of Apps now, and Apps was not the one hidden
  "/mind/journal": ["/journal", "/journal/reset"], "/mind/notes": ["/notes", "/notes/lists"],
  "/media": [], // the Home of Media went, and Watch was not the one hidden
  "/media/games": ["/games", "/games/discover"], // Games was one page, so it was the whole of it that was hidden
  "/media/photos": ["/photos", "/photos/albums"], "/media/clips": ["/photos/clips", "/photos/screenshots"],
};

/** The hidden pages of settings.json by their names of today. `known` are the switches there are: a page without one is never hidden,
    or nothing could bring it back. */
export function hiddenNow(hidden: string[], known: string[]): string[] {
  const own = (h: string) => h.startsWith("/own/"); // a section of one's own: the menu may not know it yet
  const all = hidden.filter((h) => !own(h)).flatMap((h) => HELD[h] ?? [nowAt(h)]).map((h) => (known.includes(h) ? h : h.slice(1))); // an area with one page has the area's switch
  return [...new Set(all)].filter((h) => known.includes(h)).concat([...new Set(hidden.filter(own))]);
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
