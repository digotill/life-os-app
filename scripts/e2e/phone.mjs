// The phone link end to end: a test build serves a copy of tests/sample, and the hidden browser is a paired large Android phone.
//   scripts/dev/browser.sh; node scripts/e2e/phone.mjs <life-os.exe built with identifier com.lifeos.e2e> [--shots <folder>] [--w 360 --h 740 --port 47656]
// Never the real folder: OneDrive, LOCALAPPDATA and USERPROFILE all point into the copy. Stops only the process it started.
import { routesOf } from "../../src/lib/search-text.ts";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawn, execFileSync } from "node:child_process";
import { HELPERS } from "./cdp.mjs";

const a = process.argv.slice(2), opt = (n, d) => { const i = a.indexOf("--" + n); return i < 0 ? d : a[i + 1]; };
const root = path.resolve(import.meta.dirname, "../.."), exe = path.resolve(a[0]), shots = opt("shots");
const PORT = +opt("port", 47655), BASE = `http://127.0.0.1:${PORT}`, W = +opt("w", 412), H = +opt("h", 891);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const until = async (fn, ms = 8000) => { for (const end = Date.now() + ms; ; await sleep(100)) { const v = await fn(); if (v || Date.now() > end) return v; } };

const D = fs.mkdtempSync(path.join(os.tmpdir(), "life-os-phone-"));
fs.cpSync(path.join(root, "tests/sample"), D, { recursive: true });
execFileSync("python", [path.join(root, "scripts/e2e/shift-dates.py"), D]);
for (const d of ["local", "home"]) fs.mkdirSync(path.join(D, d));
const LINK = path.join(D, "local/LifeOSDesktop/link"), DATA = path.join(D, "01_Personal/Life OS");
const f = (p) => { try { return fs.readFileSync(path.join(DATA, p), "utf8"); } catch { return ""; } };
const env = { ...process.env, OneDrive: D, LOCALAPPDATA: path.join(D, "local"), USERPROFILE: path.join(D, "home"), LIFEOS_CALENDAR_MOCK: "events" };
const app = spawn(exe, ["--link-test", String(PORT)], { env, stdio: "ignore", windowsHide: true });
const config = (more) => { const p = path.join(LINK, "link.json"); fs.writeFileSync(p, JSON.stringify({ ...JSON.parse(fs.readFileSync(p, "utf8")), ...more })); };
const open = () => fetch(`${BASE}/who`).then((r) => r.ok, () => false);

let bad = 0;
const say = (ok, name, more = "") => { if (!ok) bad++; console.log(`${ok ? "ok  " : "FAIL"} ${name}${more ? `: ${more}` : ""}`); };

const ws = new WebSocket((await (await fetch("http://127.0.0.1:9500/json/version")).json()).webSocketDebuggerUrl);
await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
let id = 0, errs = []; const wait = new Map();
ws.onmessage = (m) => {
  const d = JSON.parse(m.data);
  if (d.id) { wait.get(d.id)?.(d); wait.delete(d.id); }
  if (d.method === "Runtime.exceptionThrown") errs.push(d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text);
  if (d.method === "Log.entryAdded" && d.params.entry.level === "error") errs.push(`${d.params.entry.text} ${decodeURIComponent(d.params.entry.url ?? "").slice(-120)}`);
  if (d.method === "Page.fileChooserOpened") call("DOM.setFileInputFiles", { files: toSend, backendNodeId: d.params.backendNodeId });
};
const raw = (method, params = {}, sessionId) => new Promise((r) => { const n = ++id; wait.set(n, r); ws.send(JSON.stringify({ id: n, method, params, sessionId })); });
let toSend = [];
const { browserContextId } = (await raw("Target.createBrowserContext")).result;
const { targetId } = (await raw("Target.createTarget", { url: "about:blank", browserContextId })).result;
const { sessionId } = (await raw("Target.attachToTarget", { targetId, flatten: true })).result;
const call = (m, p) => raw(m, p, sessionId);
const ev = async (x) => {
  const r = await call("Runtime.evaluate", { expression: `(async () => { ${x} })()`, awaitPromise: true, returnByValue: true });
  if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description ?? r.result.exceptionDetails.text);
  return r.result?.result?.value;
};
const go = async (p, ms = 900) => { await call("Page.navigate", { url: BASE + p }); await sleep(ms); await ev(HELPERS); };
const shot = async (n) => { if (shots) { fs.mkdirSync(shots, { recursive: true }); fs.writeFileSync(path.join(shots, n + ".png"), Buffer.from((await call("Page.captureScreenshot", { format: "png" })).result.data, "base64")); } };
const step = async (name, fn) => { try { const r = await fn(); say(r === true || r === undefined, name, typeof r === "string" ? r : r === false ? "no" : ""); } catch (e) { say(false, name, e.message.split("\n")[0]); } };
const text = () => ev("return document.body.innerText");

try {
  if (!(await until(open, 20000))) throw new Error("the test app does not answer");
  for (const m of ["Runtime.enable", "Page.enable", "Log.enable", "DOM.enable"]) await call(m);
  await call("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: 2, mobile: true });
  await call("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
  await call("Emulation.setUserAgentOverride", { userAgent: "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Mobile Safari/537.36" });

  await step("a phone that is not paired sees only the pairing page", async () => {
    await go("/money");
    await shot("pair");
    return /Pair this phone/.test(await text()) && !(await ev("return 'web' in document.documentElement.dataset"));
  });
  await step("a wrong code is refused, the right one pairs", async () => {
    const pair = (code) => ev(`document.getElementById("code").value = ${JSON.stringify(code)}; document.getElementById("name").value = "S25+"; document.querySelector("form").requestSubmit(); await T.sleep(700); return document.getElementById("said")?.textContent ?? ""`);
    const code = await until(() => fs.existsSync(path.join(LINK, "code.txt")) && fs.readFileSync(path.join(LINK, "code.txt"), "utf8"));
    if (!/Wrong code/.test(await pair(code === "000000" ? "111111" : "000000"))) return "the wrong code was not refused";
    await pair(code).catch(() => {}); // the page leaves
    await sleep(2500); await ev(HELPERS);
    await ev(`localStorage.setItem("start.seen", "1")`);
    return ev("return 'web' in document.documentElement.dataset && !window.isTauri");
  });
  await step("the token is locked away from scripts, and only its hash is on the laptop", async () => {
    if (await ev("return document.cookie")) return "a script can read the cookie";
    const c = (await call("Network.getCookies", { urls: [BASE] })).result.cookies.find((x) => x.name === "__Host-lifeos");
    if (!c?.httpOnly || !c.secure || c.sameSite !== "Strict") return JSON.stringify(c);
    const kept = fs.readdirSync(path.join(LINK, "phones")).map((n) => fs.readFileSync(path.join(LINK, "phones", n), "utf8")).join("");
    return !kept.includes(c.value);
  });

  errs = [];
  // Every page there is.
  const PAGES = fs.readdirSync(path.join(root, "src/routes"), { recursive: true }).filter((n) => n.endsWith("+page.svelte"))
    .flatMap((n) => routesOf("/src/routes/" + n.replaceAll("\\", "/"))).sort();
  for (const p of PAGES) {
    errs = [];
    await step("opens " + p, async () => {
      await go(p);
      const r = await ev(`return { problem: T.problem(), long: (document.querySelector("main") ?? document.body).innerText.trim().length, wide: document.documentElement.scrollWidth }`);
      await shot(p.replaceAll("/", "_") || "home");
      return [r.problem, r.long < 20 && "nearly empty", r.wide > W + 1 && `${r.wide} wide`, ...errs].filter(Boolean).join(" | ") || true;
    });
  }

  await step("screen capture and start-up stay on the laptop", async () => {
    await go("/pc/apps");
    if (await ev(`return T.all(".main [role=switch]").length > 0`)) return "a switch on Apps";
    return ev(`const no = []; for (const c of ["capture_state", "startup_list", "updates_run", "app_uninstall", "jarvis_mic_start"]) await window.__TAURI_INTERNALS__.invoke(c, { id: "x" }).then(() => no.push(c), () => {}); return no.join() || true`);
  });
  await step("no Media page offers what only the laptop can do", async () => {
    const no = [];
    for (const p of ["/media/watch", "/media/read", "/media/games", "/media/music", "/photos/clips", "/photos/screenshots", "/photos"]) { await go(p, 1800); no.push(...(await ev(`return T.all("button, input").map((b) => T.label(b) || b.placeholder || "").filter((t) => /playable|Fresh picks|Find a station|Add (movie|series|anime|manga|comic)|YouTube link|${/clips|shots/.test(p) ? "" : "^Play |"}private photos|^Hide|^Copy/.test(t))`))); }
    return !no.length || no.join(", ");
  });
  await step("no other page does so either", async () => {
    const no = [], look = async (p, re) => no.push(...(await ev(`return T.all("button, input, [role=switch]").map((b) => T.label(b)).filter((t) => ${re}.test(t)).map((t) => "${p}: " + t)`)));
    await go("/settings", 1800); await look("Settings", /^(Sign (in|out)|Open|Change folder|Back up|Check|Make it|Set up|Update|Add fix|Autocorrect|Type while|Clean up|Let Claude|Start Life OS|Show a code)/);
    await shot("settings-phone");
    await go("/plan/focus"); await look("Focus", /^(Play|Pause|Volume|Lo-fi)/);
    await go("/learning", 1500); await ev(`await T.btn("Coding"); await T.sleep(400); await T.click(document.querySelector("button.course")); await T.sleep(400); await T.click(document.querySelector("button.lrow")); await T.until(() => { if (!/on the laptop/.test(document.body.innerText)) throw new Error("no code problem"); })`);
    await look("Learning", /^(Run|Ask Claude|Reset to starter)/); await shot("learning-phone");
    if (await ev(`await T.btn(/^Waiting for you/); await T.sleep(400); return /No backup yet/.test(document.body.innerText)`)) no.push("the bell asks for a backup");
    return !no.length || no.join(", ");
  });
  await step("a web link opens in the phone's own browser, and nothing else does", () => ev(`
    const went = [], real = window.open, inv = window.__TAURI_INTERNALS__.invoke; window.open = (u) => { went.push(u); };
    await inv("open_link", { url: "https://example.com/a" }); const no = await inv("open_link", { url: "file:///C:/" }).then(() => "a file link opened", () => ""); window.open = real;
    return no || went.join() === "https://example.com/a" || went.join()`));
  await step("Jarvis' words reach the page while he writes", async () => {
    await go("/jarvis");
    await ev(`window.said = []; const i = window.__TAURI_INTERNALS__; i.invoke("plugin:event|listen", { event: "jarvis", target: { kind: "Any" }, handler: i.transformCallback((e) => window.said.push(e.payload.n)) })`);
    for (const n of [1, 2, 3]) { fs.writeFileSync(path.join(LINK, "tell.txt"), JSON.stringify({ id: "1", n })); await until(() => !fs.existsSync(path.join(LINK, "tell.txt"))); }
    return (await until(() => ev("return window.said.join() === '1,2,3'"), 4000)) || JSON.stringify(await ev("return window.said"));
  });
  await step("a to-do is saved", async () => { await go("/plan"); await ev(`T.input("New task", "Phone todo"); await T.btn("Add"); await T.sleep(700)`); return /- \[ \] Phone todo/.test(f("todo.md")); });
  await step("a habit tick is saved", async () => {
    await go("/overview/habits");
    const name = await ev(`const b = T.all("button[role=checkbox][aria-checked=false]").at(-1); await T.click(b); await T.sleep(700); return T.label(b)`);
    return fs.readdirSync(path.join(DATA, "today")).some((n) => f("today/" + n).includes(`[x] ${name.split(",")[0]}`)) || name;
  });
  await step("a note is saved", async () => { await go("/notes"); await ev(`await T.btn("New note"); await T.sleep(400); T.input("Title", "Phone note"); T.input("Note", "from the phone")`); await sleep(1800); return /from the phone/.test(f("notes/Phone note.md")); });
  await step("photos show", async () => { await go("/photos", 2500); await shot("photos"); return ev(`const i = [...document.images].filter((x) => x.src.includes("/file/")); return i.length > 0 && i.every((x) => x.complete && x.naturalWidth > 0) || i.length + " pictures, some broken"`); });
  await step("a video plays and seeks", () => ev(`
    const inv = window.__TAURI_INTERNALS__; const clips = await inv.invoke("clips_scan", { kind: "clips" });
    const c = (Array.isArray(clips) ? clips : clips.clips)[0]; const v = document.createElement("video"); v.muted = true; v.src = inv.convertFileSrc(c.path, "stream"); document.body.append(v);
    await new Promise((ok, no) => { v.onloadeddata = ok; v.onerror = () => no(new Error("video error " + v.error?.message)); });
    v.currentTime = v.duration * 0.6; await new Promise((ok) => (v.onseeked = ok)); await v.play(); await T.sleep(200); const at = v.currentTime; v.remove(); return at > 0`));

  await step("a photo sent in pieces lands in its month, and never twice", async () => {
    const big = path.join(D, "home", "IMG_9001.jpg");
    fs.writeFileSync(big, Buffer.concat([fs.readFileSync(path.join(D, "02_Files/Pictures/Photos/2024/2024-03/IMG_0001.jpg")), Buffer.alloc(9 << 20, 7)]));
    fs.utimesSync(big, new Date("2025-08-03T10:00:00"), new Date("2025-08-03T10:00:00"));
    toSend = [big];
    await call("Page.setInterceptFileChooserDialog", { enabled: true });
    await go("/photos", 1500);
    const add = async () => { await call("Runtime.evaluate", { expression: `T.btn("Add photos")`, userGesture: true }); return until(async () => /Copied 1 file|there already/.exec(await text())?.[0], 15000); };
    const first = await add();
    const all = () => fs.readdirSync(path.join(D, "02_Files/Pictures/Photos"), { recursive: true }).filter((n) => n.endsWith("IMG_9001.jpg"));
    if (first !== "Copied 1 file" || all().length !== 1) return `${first} ${all()}`;
    if (fs.statSync(path.join(D, "02_Files/Pictures/Photos", all()[0])).size !== fs.statSync(big).size) return "not whole";
    await go("/photos", 1500);
    await add();
    return all().length === 1 || `twice: ${all()}`;
  });

  await step("a share is asked about before it is added", async () => {
    const share = () => ev(`const f = document.createElement("form"); f.method = "post"; f.action = "/share"; f.enctype = "multipart/form-data"; for (const [k, v] of [["title", "Shared page"], ["text", "read this"], ["url", "https://example.com/a"]]) { const i = document.createElement("input"); i.name = k; i.value = v; f.append(i); } document.body.append(f); f.submit()`);
    await share(); await sleep(2500); await ev(HELPERS);
    await shot("share");
    if (/Shared page/.test(f("todo.md"))) return "added without asking";
    if (!/Add to Life OS\?/.test(await text())) return "did not ask";
    await ev(`await T.btn("Add to to-do")`);
    if (!(await until(() => /- \[ \] Shared page read this https:\/\/example.com\/a/.test(f("todo.md"))))) return "not added";
    return (await until(() => ev(`return !document.querySelector("dialog[open]")`))) || `still open: ${await ev(`return document.querySelector("dialog[open]").innerText`)}`;
  });
  await step("a shared page can go to Shopping, where it waits for its album", async () => {
    await ev(`const f = document.createElement("form"); f.method = "post"; f.action = "/share"; f.enctype = "multipart/form-data"; for (const [k, v] of [["title", "Green kettle"], ["url", "https://no-answer.invalid/kettle"]]) { const i = document.createElement("input"); i.name = k; i.value = v; f.append(i); } document.body.append(f); f.submit()`);
    await sleep(2500); await ev(HELPERS); await ev(`await T.btn("Add to Shopping")`); await shot("share-shopping");
    return !!(await until(() => /^- \[ \] Green kettle · https:\/\/no-answer\.invalid\/kettle · added/m.test(f("shopping.md").split(/^## /m)[0]))) || "not in Shopping: " + f("shopping.md").slice(0, 300);
  });

  await step("a change sent twice with one number is done once", async () => {
    await ev(`const send = () => fetch("/api/plan_item_add", { method: "POST", headers: { "Content-Type": "application/json", "X-LifeOS": "1", "X-Once": "same-number" }, body: JSON.stringify({ args: { file: "todo.md", text: "Only once", date: "" } }) }); await send(); await send()`);
    return f("todo.md").split("Only once").length === 2;
  });

  // The laptop goes away while the phone writes.
  const today = new Date(Date.now() - new Date().getTimezoneOffset() * 60000).toISOString().slice(0, 10);
  await go("/"); await go("/plan", 3000); // both kept, and the app itself
  await step("the helper keeps the app", () => until(() => ev(`return !!(await (await caches.open("life-app")).match("/kept-version"))`), 20000));
  config({ on: false });
  await step("off means nothing listens", () => until(async () => !(await open()), 5000));
  await step("away: the app opens with the last data and one line says so", async () => {
    await go("/plan", 6000);
    await shot("away");
    const t = await text();
    return (/Laptop away, as of/.test(t) && /Phone todo/.test(t)) || t.slice(0, 200);
  });
  await step("away: an add and a day's change wait and show", async () => {
    await ev(`T.input("New task", "Added while away"); await T.btn("Add"); await T.sleep(900)`);
    if (!/Added while away/.test(await text())) return "not shown";
    await ev(`const inv = window.__TAURI_INTERNALS__.invoke; const d = await inv("read_day", { date: "${today}" }); await inv("write_day", { date: "${today}", day: { ...d, top: [{ text: "Phone wrote this", done: false }] } })`);
    await shot("away-waiting");
    return /as of [^.]+\. 2 waiting/.test(await text()) || (await text()).slice(0, 160);
  });
  await step("away: a delete is refused in plain words", () => ev(`try { await window.__TAURI_INTERNALS__.invoke("journal_save", { date: "${today}", text: "x", grateful: [], since: 0 }); return "it went through"; } catch (e) { return /laptop is away/i.test(e) || String(e); }`));
  // Meanwhile the laptop writes the same day.
  const dayFile = path.join(DATA, "today", `${today}.md`), before = fs.existsSync(dayFile) ? fs.readFileSync(dayFile, "utf8") : "";
  await ev("window.stayed = true");
  const laptop = before.replace(/(## Top 3[^\n]*\n+)(- \[.\][^\n]*\n)?/, "$1- [ ] Laptop wrote this\n");
  fs.mkdirSync(path.dirname(dayFile), { recursive: true });
  fs.writeFileSync(dayFile, laptop !== before ? laptop : `# Day\n\n## Top 3\n\n- [ ] Laptop wrote this\n`);
  config({ on: true });
  await step("back: the add is sent once", async () => { await until(() => /Added while away/.test(f("todo.md")), 25000); await sleep(1500); return f("todo.md").split("Added while away").length === 2 || f("todo.md").slice(-300); });
  await step("back: a day changed on both keeps both texts", async () => {
    if (!/Laptop wrote this/.test(fs.readFileSync(dayFile, "utf8"))) return "the laptop's text is gone";
    if (!(await until(async () => /1 change not taken/.test(await text()), 8000))) return `no word of it: ${(await text()).slice(0, 120)}`;
    await ev(HELPERS); await ev(`await T.btn(/not taken/); await T.sleep(300)`);
    await shot("not-taken");
    return /Phone wrote this/.test(await text());
  });

  await step("pages may not run a script of their own making", () => ev(`window.ran = false; const s = document.createElement("script"); s.textContent = "window.ran = true"; document.head.append(s); await T.sleep(100); return window.ran === false`));
  await step("a removed phone is refused and forgets everything", async () => {
    const id = fs.readdirSync(path.join(LINK, "phones")).find((n) => n.endsWith(".json")).slice(0, 16);
    fs.writeFileSync(path.join(LINK, "remove.txt"), id);
    const shut = () => ev(`return (await fetch("/api/plan_todos", { method: "POST", headers: { "X-LifeOS": "1" }, body: "{}" })).status === 401`).catch(() => false);
    if (!(await until(shut, 3000))) return "it still gets an answer";
    // A page whose line was cut asks again after 10 seconds.
    if (!(await until(async () => /Pair this phone/.test(await text().catch(() => "")), 15000))) return "still open";
    await sleep(1500);
    await shot("removed");
    const left = await ev(`return { caches: await caches.keys(), kept: Object.keys(localStorage), helpers: (await navigator.serviceWorker.getRegistrations()).length, api: (await fetch("/api/plan_todos", { method: "POST", headers: { "X-LifeOS": "1" }, body: "{}" })).status }`);
    return (!left.caches.length && !left.kept.length && !left.helpers && left.api === 401) || JSON.stringify(left);
  });
} catch (e) { say(false, "run", e.stack); }
finally {
  await raw("Target.closeTarget", { targetId }); await raw("Target.disposeBrowserContext", { browserContextId });
  ws.close();
  app.kill();
  console.log(bad ? `${bad} failed. Data: ${D}` : `all fine. Data: ${D}`);
  process.exit(bad ? 1 : 0);
}
