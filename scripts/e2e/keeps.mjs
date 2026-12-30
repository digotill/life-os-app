// Is each thing that was added still there after a crash and a sync at the same moment? For the real app in the cloud
// (.claude/skills/cloud-job/real-app.sh, first run once), on made-up data. Each round adds one of everything, all at once, and ends the app in
// the middle, at another moment each time. What the app said yes to must be in a file, whole and once, and no file may be broken.
//   node scripts/e2e/keeps.mjs <data folder> <its start.bat> [rounds]
import fs from "node:fs";
import path from "node:path";
import { execSync, spawn } from "node:child_process";
import { connect } from "./cdp.mjs";

const [D, BAT, ROUNDS = "12"] = process.argv.slice(2), sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const link = process.env.LINK_PORT ?? 47655, wine = path.join(process.env.LIFEOS_CLOUD ?? `${process.env.HOME}/.cache/life-os-cloud`, `app-${link}`, "wine");
const L = path.join(D, "01_Personal", "Life OS"), day = (n = 0) => new Date(Date.now() + n * 864e5).toLocaleDateString("en-CA");
const kinds = {
  event: (k) => ["calendar_create", { calendarId: "primary", title: k, start: `${day(1)}T10:00:00Z`, end: `${day(1)}T11:00:00Z`, allDay: false, location: "", more: null }],
  "repeating event": (k) => ["calendar_create", { calendarId: "primary", title: k, start: `${day(1)}T12:00:00Z`, end: `${day(1)}T13:00:00Z`, allDay: false, location: "", more: { note: k, repeat: "week", zone: "Europe/London" } }],
  calendar: (k) => ["calendar_add", { name: k, color: "#7986cb" }],
  "to-do": (k) => ["plan_item_add", { file: "todo.md", text: k, date: day(2) }],
  "quick line": (k) => ["append_inbox", { text: k }],
  goal: (k) => ["goals_add", { name: k, target: 3 }],
  habit: (k) => ["plan_habit_add", { name: k }],
  "focus time": (k) => ["plan_focus_log", { date: day(), time: `1${k.split("q").at(-1) % 10}:${10 + (Date.now() % 49)}`, minutes: 25, what: k }],
  note: (k) => ["notes_save", { file: "", title: k, body: `${k} body`, pinned: false, since: null }],
  list: (k) => ["life_list_create", { name: k }],
  trip: (k) => ["life_trip_create", { name: k, from: day(20), to: day(25) }],
  person: (k) => ["life_person_new", { name: k }],
  birthday: (k) => ["life_person_add", { name: k, born: "1990-03-04" }],
  project: (k) => ["proj_create", { folder: "projects", title: k, fields: [] }],
  bill: (k) => ["money_plan_add", { section: "Bills", line: `${k} · £12.50` }],
  account: (k) => ["money_account_add", { name: k, day: day(), amount: 10 }],
  "thing to buy": (k) => ["shopping_add", { album: "", thing: { name: k } }],
  "shopping album": (k) => ["shopping_album_add", { name: k }],
  "photo album": (k) => ["album_add", { name: k, rels: [] }],
  film: (k) => ["media_add", { file: "watch", title: k, tag: "movie" }],
  "watched film": (k) => ["history_add", { kind: "watched", title: k, tag: "", rating: 4, date: day(), note: "" }],
  recipe: (k) => ["wb_recipe_create", { name: k, tags: "", time: 20, ingredients: "Rice", method: "Cook" }],
  groceries: (k) => ["wb_grocery_add", { items: [{ aisle: "Other", text: k }] }],
  "usual shop": (k) => ["wb_usual_add", { items: [{ aisle: "Other", text: k }] }],
  "self-care step": (k) => ["wb_sc_add", { section: "Ideas", text: k }],
  "cleaning job": (k) => ["home_job_add", { room: "Kitchen", name: k, n: 1, unit: "weeks" }],
  "reset step": (k) => ["reset_step_add", { name: k }],
  course: (k) => ["learning_course_new", { name: k, section: "" }],
  "music link": (k) => ["music_start_add", { name: k, url: `https://open.spotify.com/playlist/${k}` }],
  journal: (k) => ["journal_save", { date: day(-40 - Number(k.split("q").at(-1))), text: k, grateful: [], since: 0 }],
  setting: (k) => ["settings_set", { key: "user_name", value: k, was: null }],
};
const files = (dir) => fs.readdirSync(dir, { withFileTypes: true }).flatMap((f) => (f.isDirectory() ? files(path.join(dir, f.name)) : [path.join(dir, f.name)]));
const data = () => [...files(path.join(D, "01_Personal")), ...files(path.join(D, "02_Files")), ...files(path.join(D, "local")).filter((f) => /settings\.json$/.test(f))].filter((f) => /\.(md|json)$/.test(f));
const env = { ...process.env, WINEPREFIX: wine, WINEDEBUG: "-all" };
delete env.TMPDIR;
const up = () => fetch(`http://127.0.0.1:${link}/who`, { signal: AbortSignal.timeout(1500) }).then(() => true, () => false);
// By its number, as the Task Manager does: `wineserver -k9` leaves the app alive, and then nothing has crashed.
const alive = () => { try { return execSync(`pgrep -f "life-os.exe --link-test ${link}$"`, { encoding: "utf8" }).split("\n").filter(Boolean).map(Number); } catch { return []; } };
const kill = () => { for (const n of alive()) try { process.kill(n, "SIGKILL"); } catch { /* it is gone */ } try { execSync("wineserver -k9", { env }); } catch { /* it is gone too */ } if (alive().length) throw new Error("the app still runs"); };
async function start() {
  if (alive().length || (await up())) kill();
  spawn("xvfb-run", ["-a", "wine", "cmd", "/c", `Z:${BAT.replaceAll("/", "\\")}`], { env, detached: true, stdio: "ignore" }).unref();
  for (let i = 0; i < 90 && !(await up()); i++) await sleep(500);
  const c = await connect();
  await c.ev(`location.href = "http://127.0.0.1:${link}/plan"`).catch(() => {});
  let ready = 0;
  for (let i = 0; i < 90; i++) { if (await c.ev(`!!window.__TAURI_INTERNALS__?.invoke && document.readyState === "complete"`).catch(() => false)) { if (++ready > 2) return c; } else ready = 0; await sleep(400); } // the page can load once more
  throw new Error("the page did not come back");
}

let bad = 0, asked = 0, sure = 0;
const is = (ok, what) => { if (!ok) { bad++; console.log("FAIL", what); } };
for (let r = 0; r < Number(ROUNDS); r++) {
  const c = await start(), tag = `zk${Date.now().toString(36)}`, list = Object.entries(kinds).map(([kind, f], i) => { const k = `${tag}q${r}q${i}`; return { kind, k, call: f(k) }; });
  const old = new Map(data().map((f) => [f, fs.statSync(f).size]));
  await c.ev(`(() => { window.__yes = []; window.__no = []; for (const [k, cmd, args] of ${JSON.stringify(list.map((x) => [x.k, ...x.call]))}) window.__TAURI_INTERNALS__.invoke(cmd, args).then(() => __yes.push(k), (e) => __no.push([k, String(e?.message ?? e)])); })()`);
  const last = r === Number(ROUNDS) - 1;
  // A sync at the same moment: another program keeps putting a new time stamp on the files that are being written.
  const until = Date.now() + (last ? 15_000 : 40 + r * 90);
  for (let i = 0; Date.now() < until; i++) { if (r % 2) for (const f of ["todo.md", "people.md", "calendar/Demo.md"]) try { fs.utimesSync(path.join(L, f), new Date(), new Date()); } catch { /* it is being replaced */ } await sleep(15); }
  const { yes, no } = await c.ev(`({ yes: __yes, no: __no })`);
  kill();
  c.close?.();
  const texts = new Map(data().map((f) => [f, fs.readFileSync(f, "utf8")])), all = [...texts.values()].join("\n") + [...texts.keys()].join("\n");
  for (const x of list) if (yes.includes(x.k)) is(all.includes(x.k), `${x.kind}: the app said yes and it is in no file`);
  for (const [f, size] of old) is(texts.has(f) && (texts.get(f).length > 0 || !size), `${path.relative(D, f)}: was there before, and is ${texts.has(f) ? "empty" : "gone"}`);
  for (const [f, t] of texts) { is(!t.includes("\0"), `${f}: has empty bytes`); if (f.endsWith(".json")) try { JSON.parse(t); } catch { is(false, `${f}: broken`); } }
  asked += list.length; sure += yes.length;
  console.log(`round ${r + 1}: ended after ${Math.round(last ? 15_000 : 40 + r * 90)} ms, ${yes.length} of ${list.length} said yes`);
  for (const [k, why] of no) console.log("   no:", list.find((x) => x.k === k).kind, "|", why.slice(0, 160));
}
const c = await start(); // it opens on what is left
console.log(await c.ev(`(async () => { const { invoke } = window.__TAURI_INTERNALS__; const out = []; for (const cmd of ["calendar_list", "notes_list", "money_plan"]) out.push(cmd + ": " + await invoke(cmd, {}).then(() => "ok", (e) => String(e).slice(0, 90))); return out.join(", "); })()`));
c.close?.();
kill();
console.log(`${sure} of ${asked} were answered before the crash. ${bad ? `${bad} FAIL` : "All of them are in the files, and no file is broken."}`);
process.exit(bad ? 1 : 0);
