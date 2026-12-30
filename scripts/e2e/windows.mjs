// Every window, sheet, menu, pop-up, player and large view of the app, and how a hand opens it with the made-up data of src/lib/dev/mock.ts.
// `node scripts/e2e/hits.mjs <port> --windows` opens each of them in the narrowest half at the left and at the right and in the smallest
// window, and looks whether every button of it lies inside. tests/windows.test.mjs fails when a file with a window is not on this list.
//   whole: what a person watches, reads or looks at as a whole. It covers the window and both pages.
//   frame: it belongs to the frame of the app, not to a page, so it may lie over both.
//   flows: it stands in the page and goes on under its end, so only its sides count.
//   loose: the frame draws it, but it belongs to a field of the page and has to stay in its half.
//   wide: a narrow half does not have it, as a phone has not.
//   open: code in the page. P.btn, P.find, P.fill and P.right (the right button) look in the page of the window only, T is the hand of cdp.mjs.
const PIN = `for (const i of P.all("form[aria-label='Open Documents'] input")) T.fill(i, null, "2468"); await P.btn("Save PIN"); await T.until(() => P.find("button", "Add"), 8000); `;
const photo = `await T.click(await T.until(() => P.all(".jt")[0])); await T.until(() => P.find("button", "Close")); `;
const menuOn = (sel) => `await P.right(await T.until(() => P.one(${JSON.stringify(sel)}))); `;

export const WINDOWS = [
  // Updates
  ["Story of Updates", "updates/Look", "/updates", `await T.click(await T.until(() => P.one("[data-story=one]")))`, ".sheet"],
  ["Weather of Updates", "updates/Look", "/updates", `await T.click(await T.until(() => P.one(".sky")))`, ".sheet"],
  ["Topics of Updates", "updates/Look", "/updates", `await P.btn("Topics")`, ".sheet"],
  // Calendar
  ["Event card", "calendar/EventPopover", "/calendar/week", `await P.btn(/Deep work: Life OS/)`, ".popwrap .pop"],
  ["New event", "calendar/EventPopover", "/calendar/week", `await P.btn("New")`, ".popwrap .pop"],
  ["Event card in the month", "calendar/EventPopover", "/calendar/month", `await P.btn(/Deep work: Life OS/)`, ".popwrap .pop"],
  ["To-do card of the calendar", "calendar/TodoCard", "/calendar/month", `await T.click(P.all(".task button.t")[0])`, ".todocard"],
  ["Birthday card", "calendar/BirthdayCard", "/calendar/details", `await P.btn("Birthdays"); await P.btn(/Mum/)`, ".birthcard"],
  ["Card of a period", "calendar/Periods", "/calendar/details", `await P.btn(/^Periods/); await P.btn(/Add period/)`, ".percard"],
  ["Colours of a calendar", "calendar/Swatches", "/calendar/details", `await P.btn("Demo"); await P.btn(/^Colour/)`, ".pick"],
  ["Keys of the calendar", "calendar/CalendarPage", "/calendar/week", `await P.btn("Keys")`, ".sheet", { wide: true }],
  // Media
  ["Film", "media/Player", "/media/watch", `await P.btn("Tiny Film"); await P.btn(/^(Start|Continue|Watch again) Tiny Film$/)`, ".film", { whole: true }],
  ["Trailer", "media/Trailer", "/media/watch", `await P.btn("Show all of watch later"); await P.btn(/^Open /); await P.btn(/^Trailer /)`, ".film", { whole: true }],
  ["Clip", "media/Player", "/photos/clips", `await P.btn(/^Open Tiny Game/); await T.sleep(500); await T.until(() => P.one(".jt")); await P.still(); await T.click(P.one(".jt"))`, ".film", { whole: true }],
  ["Comic", "media/Reader", "/media/read", `await P.btn(/^Tiny Comic/); await P.btn("Issue 1")`, ".reader", { whole: true }],
  ["Cover picker", "media/CoverPicker", "/media/watch", menuOn(".face .open"), "[aria-label^='Picture for']", { frame: true }],
  ["Add a film", "media/AddBox", "/media/watch", `await P.btn("Add"); await T.until(() => P.one(".adds")); await T.click(P.all(".adds button")[0])`, ".panel"],
  ["What to add", "media/Room", "/media/watch", `await P.btn("Add")`, ".adds", { flows: true }],
  ["Found titles", "media/Find", "/media/watch", `P.fill(/^Find a film/, "dune")`, ".out", { flows: true }],
  ["New playlist", "media/MusicBox", "/media/music", `await P.btn("New playlist")`, ".panel"],
  ["Folders with songs", "media/MusicBox", "/media/music", `await P.btn("Folders")`, ".panel"],
  ["Screenshot of a game", "media/OnePic", "/games", `await P.btn(/Valley Farm/); await T.click(await T.until(() => P.all(".caps button.one").find((b) => !b.querySelector(".len")) ?? (() => { throw new Error("no screenshot"); })(), 8000))`, ".view", { whole: true }],
  ["Time played", "media/Time", "/games", `await P.btn(/^Time played/)`, ".panel"],
  ["Did you watch it", "media/AskWatched", "/media/watch", ``, ".ask", { ls: { "watchon.asked": JSON.stringify({ title: "A film with a very long name for one line", kind: "movie", service: "Netflix", season: 0, number: 0, last: false, at: Date.now() - 36e5 }) } }],
  // Photos
  ["Edit a clip", "media/ClipEdit", "/photos/clips", `await P.btn(/^Open Tiny Game/); await T.sleep(500); await T.until(() => P.one(".jt")); await P.still(); await T.click(P.one(".jt")); await T.sleep(700); await T.btn("Cut")`, ".clipedit", { whole: true }],
  ["Post to YouTube", "media/PostBox", "/photos/clips", `await P.btn(/^Open Tiny Game/); await T.sleep(500); await T.until(() => P.one(".jt")); await P.still(); await T.click(P.one(".jt")); await T.sleep(700); await T.btn("Post to YouTube")`, ".panel", { ls: { "mock.post": "on" } }],
  ["Photo", "../routes/photos/[[view=albums]]/+page", "/photos", photo, ".view", { whole: true }],
  ["Photo of a person", "people/Wall", "/people", `await P.btn(/Mum/); ` + photo, ".view", { whole: true }],
  ["Edit a photo", "media/edit/Editor", "/photos", photo + `await P.btn("Edit")`, ".editor", { whole: true }],
  ["Menu of a picture", "media/PicMenu", "/photos", menuOn(".jt"), "[role=menu]"],
  ["Another day for a photo", "media/FileBox", "/photos", menuOn(".jt") + `await P.btn("Another day")`, ".panel"],
  ["Another game for a clip", "media/FileBox", "/photos/clips", `await P.btn(/^Open Tiny Game/); await T.sleep(500); await T.until(() => P.one(".jt")); await P.still(); ` + menuOn(".jt") + `await P.btn("Another game")`, ".panel"],
  ["Sort and size", "media/ViewMenu", "/photos", `await P.btn("Sort and size")`, ".pop"],
  ["Add photos", "media/AddMenu", "/photos", `await P.btn("Add photos")`, ".adds .pop"],
  ["Photos that come in", "media/AddPhotos", "/photos", `await P.btn("Add photos"); await P.btn("Some photos")`, ".line"],
  ["Scan your photos", "media/ScanMenu", "/photos", `await P.btn(/^Scan/)`, ".pop"],
  ["Picked photos", "../routes/photos/[[view=albums]]/+page", "/photos", `await P.btn("Select"); await T.click(P.all(".chk")[0])`, ".selbar"],
  ["Double photos in large", "media/DoublesBig", "/photos/doubles", `await T.until(() => P.one(".twin .pics")); await P.still(); await T.click(P.one(".twin .pics"))`, ".twins", { whole: true }],
  ["Slideshow", "media/PhotoFrame", "/photos/albums", `await P.btn("Slideshow")`, ".pf", { whole: true }],
  ["Picked clips", "../routes/photos/clips/+page", "/photos/clips", `await P.btn(/^Open Tiny Game/); await P.btn("Select"); await T.click(P.one(".jt"))`, ".selbar"],
  // Mind, money, life
  ["Note", "mind/Sheet", "/notes", `await P.btn("Open Gift ideas")`, ".sheet"],
  ["List", "mind/Sheet", "/notes/lists", `await P.btn("Open Films to see")`, ".sheet"],
  ["Hands free", "wellbeing/HandsFree", "/wellbeing/meals", `if (!T.all(".recipe").length) await T.click(await T.until(() => P.one(".book li button"))); await T.sleep(400); await P.btn("Hands free")`, ".hands", { whole: true }],
  ["Groceries in Lists", "mind/Sheet", "/notes/lists", `await P.btn("Open Groceries")`, ".sheet"],
  ["What next", "shopping/NextSheet", "/shopping", `await P.btn("What next?")`, ".sheet"],
  ["Will I regret it", "shopping/Regret", "/shopping", `await P.btn("Open album Tech"); await P.btn("Headphones"); await T.sleep(400); await P.btn("Will I regret it?")`, ".sheet"],
  ["Bank statement", "money/Statement", "/money", `await P.btn("Add a bank statement")`, ".panel"],
  ["Every statement", "money/Papers", "/money", `await P.btn("Statements")`, ".papers"],
  ["Payments you downloaded", "money/Waiting", "/money", ``, ".offer", { ls: { "mock.money": "came" } }],
  ["Document", "documents/Sheet", "/photos/albums/documents", PIN + `await T.click(P.all("button.doc")[0])`, ".sheet", { whole: true }],
  ["Names after @", "life/AtNames", "/journal", `{ const t = P.one("textarea"); t.focus(); T.fill(t, null, "With @M"); }`, "[role=listbox]", { loose: true }],
  ["Ask Jarvis", "mind/AskJarvis", "/learning", `await P.btn("Read it now"); await T.sleep(700); await T.click(await T.until(() => T.find("button", "Ask Jarvis")))`, ".helper", { frame: true }],
  ["Lesson with its code field", "life/ProblemBox", "/learning", `await P.btn("Read it now")`, ".page"],
  ["New course", "life/CourseSheet", "/learning", `await P.btn("New course")`, ".sheet"],
  ["Course of your own", "life/CourseSheet", "/learning", `await T.click(P.one("[data-course=my_guitar] .course")); await T.sleep(400); await P.btn("Edit course")`, ".sheet"],
  ["Lesson of your own", "life/LessonSheet", "/learning", `await T.click(P.one("[data-course=my_guitar] .course")); await T.sleep(400); await P.btn("New lesson"); await T.sleep(400); await P.btn("Add question")`, ".sheet"],
  // Projects, gym, home
  ["Evening page", "mind/EveningPage", "/plan/dump", `await P.btn("Evening")`, ".evening", { whole: true, frame: true }],
  ["Treat after a tick", "shell/TreatBar", "/plan", `await T.click(P.all("button.text[aria-haspopup=dialog]")[0]); { const i = await T.until(() => { const e = T.all("input.treat")[0]; if (!e) throw new Error("no field"); return e; }); T.fill(i, null, "Hades II"); i.dispatchEvent(new Event("change", { bubbles: true })); i.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true })); } await T.click((await T.until(() => P.one("[data-task] .treat"))).closest(".row").querySelector(".tick"))`, ".treat.float", { frame: true }],
  ["Card of a to-do", "projects/TaskPop", "/plan", `await T.click(P.all("button.text[aria-haspopup=dialog]")[0])`, ".pop"],
  ["What is due by day", "projects/DueLine", "/plan", `await T.click(P.one("button.sum"))`, ".pop"],
  ["Add an exercise", "gym/Pick", "/fitness", `await P.btn("Change Push"); await T.sleep(500); await P.btn("+ Add exercises")`, ".sheet"],
  ["Your exercises", "gym/Match", "/fitness", `await P.btn("Exercises"); await T.sleep(700); await P.btn("Your exercises")`, ".sheet"],
  ["How an exercise goes", "gym/MoveSheet", "/fitness", `await P.btn("Change Push"); await T.sleep(500); await P.btn("How Bench press goes")`, ".sheet"],
  ["Kind of a set", "media/PicMenu", "/fitness", `await P.btn(/^Continue/); await T.sleep(400); await P.btn(/^Kind of set 1/)`, "[role=menu]"],
  ["Rest between two sets", "gym/RestTimer", "/fitness", `await P.btn(/^Continue/); await T.sleep(400); await P.btn("Set 3 done"); await T.sleep(300); await P.btn("Set 3 done")`, ".rest"],
  // This PC, Jarvis
  ["Card of an app", "pc/AppMenu", "/pc/apps", `await P.btn("Chatter")`, ".menu"],
  ["What can be done with a file", "pc/Pop", "/pc/storage", menuOn(".cell"), ".menu"],
  ["Force it to close", "pc/Pop", "/pc/activity", `await P.btn(/^End Chatter/); await T.until(() => P.find("button", /^Force/), 9000); await P.btn(/^Force/)`, ".menu"],
  ["Look into the bin", "pc/BinLook", "/pc/bin", `await P.btn(/^Open Screenshot/)`, ".view", { whole: true }],
  ["Picked in the bin", "../routes/pc/bin/+page", "/pc/bin", `await P.btn(/^Select/)`, ".selbar"],
  ["Menu of a tool", "make/Tiles", "/jarvis", `await P.btn(/^Rename, copy/)`, "[role=menu]"],
  ["Menu of a chat", "mind/Chats", "/jarvis", `await P.btn(/^Earlier/); await P.btn(/^Rename or delete/)`, "[role=menu]", { ls: { "mock.chats": "4" } }],
  // Sections you made yourself
  ["Menu of a section", "own/Room", "/own/installers", `await P.btn("More for Installers")`, "[role=menu]", { ls: { "mock.own": "sample" } }],
  ["New section", "own/Make", "/own/installers", `await P.btn("More for Installers"); await P.btn(/^Change name/)`, ".sheet", { ls: { "mock.own": "sample" }, frame: true }],
  // Fields
  ["Choices of a field", "ui/Select", "/money", `document.querySelector(".lines .pickbtn").click(); await new Promise((r) => setTimeout(r, 300)); await P.btn("Which lines")`, "[role=listbox]"],
  ["Pick a date", "ui/DatePop", "/plan", `{ const i = P.find("input", /^Day of the new task/); await T.click(i); }`, ".datepop", { loose: true }],
  ["Words that fit", "ui/Combo", "/money", `await P.btn("Add a kind"); { const i = await T.until(() => P.one("[data-combo=cats]")); await T.click(i); T.fill(i, null, "o"); }`, "[role=listbox]"],
  ["A long paste", "typing/PasteCap", "/journal", `{ const t = P.one("textarea"); t.focus(); const d = new DataTransfer(); d.setData("text/plain", "word ".repeat(9000)); t.dispatchEvent(new ClipboardEvent("paste", { clipboardData: d, bubbles: true, cancelable: true })); }`, ".cap", { frame: true }],
  ["Menu of a text", "typing/WordMenu", "/journal", menuOn("textarea"), "[role=menu]", { frame: true }],
  // The frame of the app
  ["Anything", "shell/Search", "/plan", `document.dispatchEvent(new KeyboardEvent("keydown", { key: "k", ctrlKey: true, bubbles: true }))`, ".search", { frame: true }],
  ["Bell", "shell/Bell", "/plan", `await T.click(".bell")`, ".bellbox", { frame: true }],
  ["Menu of a tab", "shell/TwoPages", "/plan", `{ const e = T.all(".halftabs a, .chrome a[data-sub]")[0], b = T.box(e); e.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2, clientX: b.left + 9, clientY: b.top + 9 })); }`, "[role=menu]", { frame: true }],
  ["First questions", "setup/Setup", "/settings/start", `await P.btn("Set up again")`, ".setup", { frame: true }],
];
