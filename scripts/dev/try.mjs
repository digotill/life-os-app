// The real app on made-up data: `npm run try`. It builds Life OS, makes a copy of tests/sample with the dates of this week, and opens a window
// on that copy. Your own files and settings are never opened. Closing the window ends it and takes the copy away.
//   --check <picture.png>   for GitHub: waits until the page stands, saves a picture of it and closes.
import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const DAY = 864e5, BASE = Date.UTC(2026, 11, 19); // the "today" of tests/sample
/** Every date in a text, some days later. */
export const later = (text, days) => text.replace(/\b(\d{4})-(\d{2})-(\d{2})\b/g, (all, y, m, d) => {
  const t = new Date(Date.UTC(+y, m - 1, +d));
  return t.toISOString().slice(0, 10) === all ? new Date(+t + days * DAY).toISOString().slice(0, 10) : all;
});
export function move(dir, days) {
  // From the newest name to the oldest, so a file never takes the name of one that has yet to move.
  for (const e of fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? 1 : -1) * Math.sign(days || 1))) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) { move(p, days); continue; }
    if (/\.(md|json|txt|csv)$/.test(e.name)) fs.writeFileSync(p, later(fs.readFileSync(p, "utf8"), days));
    if (later(e.name, days) !== e.name) fs.renameSync(p, path.join(dir, later(e.name, days)));
  }
}

async function main() {
  const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../.."), picture = process.argv[2] === "--check" ? path.resolve(process.argv[3]) : "";
  if (process.platform !== "win32") return stop("The real app needs Windows 11. On this computer, `npm run demo` shows it in your browser.");
  if (spawnSync("cargo --version", { shell: true }).status !== 0) return stop("Rust is missing. Step 1 in README.md says how to install it. Then open a new Command Prompt and try again.");
  console.log("Building Life OS. The first time takes 5 to 15 minutes, later about one.\n");
  if (spawnSync("npx tauri build --debug --no-bundle", { cwd: root, shell: true, stdio: "inherit" }).status !== 0) return stop("The build did not finish. The lines above say why. Often a part of step 1 in README.md is missing.");

  const copy = fs.mkdtempSync(path.join(os.tmpdir(), "life-os-try-")), local = path.join(copy, "local"), now = new Date();
  fs.cpSync(path.join(root, "tests/sample"), copy, { recursive: true });
  move(copy, Math.round((Date.UTC(now.getFullYear(), now.getMonth(), now.getDate()) - BASE) / DAY));
  fs.mkdirSync(local);
  // The app takes its files from OneDrive and its settings from LOCALAPPDATA: here both are the copy. The last three keep it off your calendar, apps and start-up list.
  const env = { ...process.env, OneDrive: copy, LOCALAPPDATA: local, LIFEOS_CALENDAR_MOCK: "events", LIFEOS_STARTUP_TEST: "try", LIFEOS_APPS_TEST: "try" };
  if (picture) env.WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9377";
  const target = process.env.CARGO_TARGET_DIR ? path.resolve(process.env.CARGO_TARGET_DIR) : path.join(root, "src-tauri/target");
  const app = spawn(path.join(target, "debug/life-os.exe"), ["--ui"], { env, stdio: "inherit" });
  const ended = new Promise((done) => { app.on("exit", (code) => done(code ?? 1)); app.on("error", (e) => { console.error(String(e)); done(1); }); });
  console.log("\nLife OS is open, with made-up data. Close its window to end it.");
  process.on("SIGINT", () => app.kill());
  let code;
  if (picture) { try { await Promise.race([look(picture), ended.then((c) => { throw new Error(`the app ended by itself, with ${c}`); })]); code = 0; } catch (e) { console.error(e); code = 1; } app.kill(); await ended; } else code = await ended;
  for (let i = 0; i < 20; i++) try { fs.rmSync(copy, { recursive: true, force: true }); break; } catch { await new Promise((r) => setTimeout(r, 500)); } // the web part lets go of its files a moment later
  process.exitCode = code;
}
function stop(why) { console.error(`\n${why}`); process.exitCode = 1; }

/** Through the debug door of the web part: what the page says, and how it looks. */
async function look(picture) {
  let page;
  for (let i = 0; i < 120 && !page; i++) {
    await new Promise((r) => setTimeout(r, 1000));
    page = await fetch("http://127.0.0.1:9377/json").then((r) => r.json()).then((l) => l.find((x) => x.type === "page")).catch(() => undefined);
  }
  if (!page) throw new Error("no window came");
  const ws = new WebSocket(page.webSocketDebuggerUrl), waits = new Map();
  await new Promise((ok, no) => { ws.onopen = ok; ws.onerror = no; });
  ws.onmessage = (m) => { const d = JSON.parse(m.data); waits.get(d.id)?.(d.result); };
  let n = 0;
  const call = (method, params = {}) => new Promise((ok) => { waits.set(++n, ok); ws.send(JSON.stringify({ id: n, method, params })); });
  await new Promise((r) => setTimeout(r, 15000));
  const words = (await call("Runtime.evaluate", { expression: "document.body.innerText", returnByValue: true })).result.value;
  fs.writeFileSync(picture, Buffer.from((await call("Page.captureScreenshot")).data, "base64"));
  ws.close();
  console.log(`\nThe window says:\n${words.slice(0, 600)}`);
  if (words.length < 40) throw new Error("the page is empty");
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
