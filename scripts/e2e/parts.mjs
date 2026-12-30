// Which of the three windows runs which check of e2e.mjs, so three parts run at the same time (all.sh).
// A check is { page, name, code }. Its key is "page | name", as the log prints it.
export const key = (s) => `${s.page} | ${s.name}`;

// A page belongs to the longest line here that it begins with. A new page needs a line: without one nothing starts.
export const AREAS = [
  ["/pc", "/learning", "/journal", "/notes", "/jarvis", "/plan", "/wellbeing", "/fitness", "/shopping"],
  ["/", "/updates", "/settings", "/calendar", "/people", "/overview"],
  ["/media", "/games", "/photos", "/money", "/travel", "/map", "/wellbeing/meals"],
];
export const COUNT = AREAS.length;

// Windows has one keyboard focus, one clipboard and one window that is dragged. What uses them is in part 1, with the tray app and the PC pages.
export const ONE = /activeElement|\.focus\(|\.blur\(|execCommand|setSelectionRange|dispatchKeyEvent|clipboard|is_maximized|maxed\(/i;

// Checks that need each other. They stay in one part, that of the first line, and run in the order of e2e.mjs.
export const CHAINS = [
  ["/plan | undo: a deleted to-do comes back where it was", "/plan | undo: delete it again, Ctrl + Z brings it back", "/plan | undo: a third delete stays deleted", "/pc/bin | bin lists the deleted to-do and puts it back", "/plan | undo: clean up the e2e to-do"],
  ["@1", "/photos/screenshots | delete a screenshot", "/pc/bin | bin lists the deleted screenshot and restores it", "/photos/screenshots | rename a screenshot and undo it"],
  ["@1", ...["create", "a press on a trip in the Calendar opens that trip", "pack add", "pack tick", "plan autosave", "plan second save", "the plan saves itself while the cursor stays in it", "a thing to do gets a day and an hour, and stands in the file", "a thing to do ticks, changes its hour and goes to the bin", "the card shows the photo that was chosen for the trip, and a right click or the menu key on it opens the picker", "a trip gets a new name and new dates", "remove pack item", "put away trip"].map((n) => `/travel | ${n}`)],
  ["/plan/focus | start + finish", "/ | brief sections and visit counts"],
  ["/settings | name", "/ | name in greeting", "/settings | name reset"],
  ["/ | search finds Learning", "/travel | hide Learning", "/travel | Learning gone from the menu", "/ | search omits Learning", "/travel | show Learning"],
  ["/ | Edit: a minus takes Every day out", "/ | Edit: a plus brings Every day back"],
  ["/ | low day: three small things, saved in the file of the day", "/ | low day: the whole day comes back, and the lines stay in the file"],
  ["/media/music | a link: refused with its words kept, then added and kept in the file", "/media/music | a tile: the right button renames, moves and removes it, Undo brings it back"],
  ["/media/music | a playlist: made, own songs found and added, played, one moved and taken off with Undo, and a new name", "/media/music | a song goes into a playlist from its album, and only once", "/media/music | a song of your own gets another name, its playlist still plays it, and Undo gives the old one back", "/media/music | a playlist is deleted from its tile, and Undo brings it back", "/media/music | songs that fit stand under a playlist, and More brings others"],
  // These hold the focus, and their neighbours made or clear away what they work on.
  ["/journal | type + autosave", "/journal | second save", "/journal | X pressed right after the last letter: the words are in the file", "/journal | and they are taken out again", "/journal | reload shows text", "/journal | autocorrect: fixes at the end of a word, one Ctrl+Z takes it back",
    "/journal | autocorrect: at a comma, a full stop, a question mark, and when the field is left", "/journal | right click: the app's own menu, with the word it should be, and Escape"],
  ["@1", "/ | add Top 3", "/ | with three lines in the Top 3, the next one becomes a to-do of today", "/ | Top 3 tick", "/ | Top 3: a line that came in meanwhile stays, and so does the tick", "/ | Top 3 edit", "/ | Top 3 remove"],
  ["@1", "/ | goals: add a goal in the app", "/ | goals: change its target and name", "/ | X pressed while a field that saves when it is left is typed in: the words are in the file", "/ | and back to its old name, the same way", "/ | goals: delete asks twice and goes to the bin"],
  // The papers one check puts in are the ones the next opens. In two windows they are not there.
  ["@1", ...["a photo and a PDF go in, with a small picture, and no file on the disk has their name", "a name, a kind and a last day are saved at once, and the bell says no more than that something ends", "Search, Ask and the clipboard get no name of a document",
    "it locks when the page is left, a wrong PIN opens nothing, and the names are back after the right one", "it locks from outside the page too: the papers go off the screen and nothing can be read", "two pages: Documents asks for the PIN in its half, the other half stays, and a new page there locks it",
    "a deleted paper stands in the list of what can come back, and comes back", "delete, and Undo brings it back", "encrypted after the rescue file is saved: papers and a photo stand locked on the disk, open with the PIN, come back with Unhide, and open with the rescue file"].map((n) => `/photos/albums/documents | ${n}`)],
  // From the zips into Photos and back, and what they left is cleared away.
  ["/photos | new: one press reads the zips and brings them into their months, what is there already stays out, and a better copy takes its place", "/photos | new: Review: a card shows only those from Google, with the way back", "/photos | new: Take them out again puts all back where they waited, and one press brings them in again", "/photos | new: the phone: only what is new comes, a screenshot goes to Screenshots, and the folder stays as it is", "/photos | new: clean up"],
  ["@1", "/calendar/week | new event", "/calendar/week | edit event", "/calendar/week | delete event"],
  ...[["/media/watch", "watched"], ["/media/read", "read"], ["/games", "played"]].map(([page, kind]) => ["@1",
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
