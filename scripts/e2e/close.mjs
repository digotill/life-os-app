// The real X on the real window: he types and presses it at once. e2e.mjs cannot do that, its window has to live on.
// Usage, about 20 seconds, on a test window of its own:
//   D=$(E2E_PORT=9345 bash scripts/e2e/launch.sh "$EXE" | head -1); sleep 10; E2E_PORT=9345 node scripts/e2e/close.mjs "$D"
// First with a file that cannot be written: the window comes back and says so. Then with one that can: the words are in it and the process is gone.
import fs from "node:fs";
import path from "node:path";
import { connect, HELPERS, testData } from "./cdp.mjs";

const D = testData(process.argv[2]), port = process.env.E2E_PORT ?? 9344, sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const day = path.join(D, "01_Personal", "Life OS", "journal", `${new Date().toLocaleDateString("en-CA")}.md`);
const alive = () => fetch(`http://127.0.0.1:${port}/json`, { signal: AbortSignal.timeout(800) }).then(() => true, () => false);
const c = await connect();
await c.ev(HELPERS);
const type = async (text) => {
  await c.ev(`(async () => { const t = T.find("textarea", "Journal entry"); await T.click(t); t.setSelectionRange(t.value.length, t.value.length); })()`);
  await c.call("Input.insertText", { text });
};
const X = () => c.ev(`(() => { const b = T.box(document.querySelector("button.close[aria-label=Close]")); return [(b.left + b.right) / 2, (b.top + b.bottom) / 2]; })()`)
  .then(async ([x, y]) => { for (const kind of ["mousePressed", "mouseReleased"]) await c.call("Input.dispatchMouseEvent", { type: kind, x, y, button: "left", clickCount: 1 }); });
let bad = 0;
const is = (ok, what) => { console.log(`${ok ? "PASS" : "FAIL"} ${what}`); if (!ok) bad++; };

await c.ev(`(async () => { document.querySelector(".morning .go")?.click(); await T.sleep(1000); T.go("/journal"); await T.sleep(1500); })()`);
const had = fs.existsSync(day) ? fs.readFileSync(day) : null;
if (had) fs.renameSync(day, day + ".had");
fs.mkdirSync(day, { recursive: true }); // a folder of that name: Windows refuses the save
await type("Words that cannot be saved. ");
await X();
await sleep(4000);
is(await alive(), "a save that fails: the process is still there");
is(await c.ev(`document.visibilityState === "visible" && /not saved yet\\. Press X again/.test(T.problem())`), "and the window is back and says so");
is(await c.ev(`T.find("textarea", "Journal entry").value.includes("Words that cannot be saved.")`), "and the words still stand in the field");
fs.rmdirSync(day);
if (had) fs.renameSync(day + ".had", day);
await type("The last words before X.");
await X().catch(() => {}); // the window can be gone before it answers
const at = Date.now();
while ((await alive()) && Date.now() - at < 8000) await sleep(50);
const text = fs.existsSync(day) ? fs.readFileSync(day, "utf8") : "";
is(!(await alive()), `the process ended after ${Date.now() - at} ms`);
is(/The last words before X\./.test(text), "the last words are in the file");
is(/Words that cannot be saved\./.test(text), "and so are the ones that could not be saved before");
process.exit(bad ? 1 : 0);
