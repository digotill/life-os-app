// Which of the three windows runs which check of e2e.mjs, so three parts run at the same time (all.sh).
// A check is { page, name, code }. Its key is "page | name", as the log prints it.
export const key = (s) => `${s.page} | ${s.name}`;

// A page belongs to the longest line here that it begins with. A new page needs a line: without one nothing starts.
export const AREAS = [
  ["/pc", "/learning", "/journal", "/notes", "/jarvis", "/plan", "/wellbeing", "/fitness", "/shopping"],
  ["/", "/updates", "/settings", "/calendar", "/people", "/overview"],
  ["/media", "/photos", "/money", "/plan/travel", "/wellbeing/meals"],
];
export const COUNT = AREAS.length;

// Windows has one keyboard focus, one clipboard and one window that is dragged. What uses them is in part 1, with the tray app and the PC pages.
export const ONE = /activeElement|\.focus\(|\.blur\(|execCommand|setSelectionRange|dispatchKeyEvent|clipboard|is_maximized|maxed\(/i;

// Checks that need each other. They stay in one part, that of the first line, and run in the order of e2e.mjs.
export const CHAINS = [
  ["/plan | goal: create", "/plan | goal: add a step", "/plan | goal: tick a step", "/plan | goal: a second Enter adds the step once", "/plan | goal: put away", "/pc/bin | put away: the Bin has the goal behind its line, and Restore brings it back"],
  ["/plan | undo: a deleted to-do comes back where it was", "/plan | undo: delete it again, Ctrl + Z brings it back", "/plan | undo: a third delete stays deleted", "/pc/bin | bin lists the deleted to-do and puts it back", "/plan | undo: clean up the e2e to-do"],
  ["@1", "/photos/screenshots | delete a screenshot", "/pc/bin | bin lists the deleted screenshot and restores it", "/photos/screenshots | rename a screenshot and undo it"],
  ["@1", ...["create", "pack add", "pack tick", "plan autosave", "plan second save", "the plan saves itself while the cursor stays in it", "the card shows the photo that was chosen for the trip, and a right click or the menu key on it opens the picker", "a trip gets a new name and new dates", "remove pack item", "put away trip"].map((n) => `/plan/travel | ${n}`)],
  ["/calendar/week | a running period is made for Overview", "/ | Overview shows a running period without its dash"],
  ["/plan/focus | start + finish", "/ | brief sections and visit counts"],
  ["/settings | my services: nothing is ticked at first, a tick saves, a wrong key is refused", "/media/watch | find a title on no list, add it, and say yes to the episode"],
  ["/settings | name", "/ | name in greeting", "/settings | name reset"],
  ["/ | search finds Learning", "/plan/travel | hide Learning", "/plan/travel | Learning gone from the menu", "/ | search omits Learning", "/plan/travel | show Learning"],
  ["/ | Edit: a minus takes Every day out", "/ | Edit: a plus brings Every day back"],
  ["/ | low day: three small things, saved in the file of the day", "/ | low day: the whole day comes back, and the lines stay in the file"],
  ["/media/music | a link: refused with its words kept, then added and kept in the file", "/media/music | a tile: the right button renames, moves and removes it, Undo brings it back"],
  // These hold the focus, and their neighbours made or clear away what they work on.
  ["/journal | type + autosave", "/journal | second save", "/journal | X pressed right after the last letter: the words are in the file", "/journal | and they are taken out again", "/journal | reload shows text", "/journal | autocorrect: fixes at the end of a word, one Ctrl+Z takes it back",
    "/journal | autocorrect: at a comma, a full stop, a question mark, and when the field is left", "/journal | right click: the app's own menu, with the word it should be, and Escape"],
  ["@1", "/ | add Top 3", "/ | with three lines in the Top 3, the next one becomes a to-do of today", "/ | Top 3 tick", "/ | Top 3: a line that came in meanwhile stays, and so does the tick", "/ | Top 3 edit", "/ | Top 3 remove"],
  ["@1", "/ | goals: add a goal in the app", "/ | goals: change its target and name", "/ | X pressed while a field that saves when it is left is typed in: the words are in the file", "/ | and back to its old name, the same way", "/ | goals: delete asks twice and goes to the bin"],
  // From the zips to an empty review, and what they left is cleared away.
  ["/photos/review | one line in Photos, one press reads the zips, and the tab comes with its number", "/photos/review | the wall by month: a pile is one tile, and doubles are only counted", "/photos/review | one I may have: both stand side by side, and it says which is larger", "/photos/review | large view: K keeps, Delete deletes, the next one comes at once, and Ctrl+Z goes back press by press", "/photos/review | pick: the round mark, Shift, a drag over many, the whole day, and Keep has its Undo", "/photos/review | Delete the rest of a month leaves the picked one, and Undo brings the others back", "/photos/review | a pile: Keep this, delete the rest keeps the shown shot, and one Undo brings all back", "/photos/review | filters: photos, films, screenshots, nearly the same", "/photos/review | Keep in album puts it into Photos and the album, and Undo takes it out of both", "/photos/review | Hide puts one behind the PIN straight from here, and the Undo bar does not name it", "/photos/review | a list that cannot be read is no empty review, and Try again brings it", "/photos/review | one that was taken away in Explorer leaves the wall, and the page does not ask for ever", "/photos/review | an Undo that does not bring all says why, and the next press brings the rest", "/photos/review | what you have already: larger ones first, then those of your photos", "/photos/review | what waits is nowhere else: not in Photos, not in Search, and no name of it in any file", "/photos/review | Stop stops, the next press goes on where it was, and new ones do not push into the wall", "/photos/review | to an empty review by hand: what was kept is in Photos, the rest in the bin, and the tab goes", "/photos/review | Bin lists what the review threw out, and puts it back where it waited", "/photos/review | the old Camera Roll: only what is new comes, and the folder stays as it is", "/photos/review | clean up"],
  ["@1", "/calendar/week | new event", "/calendar/week | edit event", "/calendar/week | delete event"],
  ...[["/media/watch", "watched"], ["/media/read", "read"], ["/media/games", "played"]].map(([page, kind]) => ["@1",
    ...["add with 4 stars", "change rating", "rate with the keyboard", "star filter and search", "no date or note to fill in", "delete asks once"].map((n) => `${page} | ${kind}: ${n}`)]),
];

const inArea = (page, a) => a === "/" ? page === "/" : page === a || page.startsWith(a + "/");
const area = (page) => AREAS.map((l, i) => [Math.max(-1, ...l.filter((a) => inArea(page, a)).map((a) => a.length)), i + 1]).filter(([n]) => n >= 0).sort((a, b) => b[0] - a[0])[0]?.[1];
const chain = (k) => CHAINS.find((c) => c.includes(k));

/** The part of a check, 1 to 3. Undefined for a page that no part knows. */
export function partOf(s) {
  const c = chain(key(s));
  if (c) return c[0] === "@1" ? 1 : area(c[0].split(" | ")[0]);
  return ONE.test(s.code) ? 1 : area(s.page);
}

/** The checks on the pages of these keys, with every check that one of them needs. In the order of `all`. */
export function around(all, keys) {
  const pages = new Set(keys.map((k) => k.slice(0, k.indexOf(" | ")))), take = new Set(all.filter((s) => pages.has(s.page)).map(key));
  for (const c of CHAINS) if (c.some((k) => take.has(k))) c.forEach((k) => take.add(k));
  return all.filter((s) => take.has(key(s)));
}
