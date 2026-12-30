// Hidden browser check for the vite dev mock. Usage:
//   node scripts/dev/page.mjs <vitePort> <route> [--shot out.png] [--js file.js] [--w 1420 --h 890] [--dark] [--wait 1800] [--ls key=value, as many as you like] [--scale 1.25] [--phone]
// It waits until the page has text, 20 s at most, then --wait ms more for data and motion.
// --phone stands in for the user's large Android phone: 412 x 891 (--w 360 --h 740 for a small one), touch, Android Chrome, its gesture line.
// The --js file is an async function body run in the page, with the e2e helpers as window.T; what it returns is printed.
import fs from "node:fs";
const a = process.argv.slice(2), opt = (n, d) => { const i = a.indexOf("--" + n); return i < 0 ? d : a[i + 1]; };
const port = a[0], EDGE = 9500;
// Git Bash turns "/media/watch" into "C:/Program Files/Git/media/watch": take that back out.
const route = "/" + a[1].replace(/^[A-Za-z]:[\\/].*?[\\/]Git(?=[\\/]|$)/, "").replace(/^[\\/]+/, "");
const { HELPERS } = await import("../e2e/cdp.mjs");
const ctx = await (await fetch(`http://127.0.0.1:${EDGE}/json/version`)).json();
const ws = new WebSocket(ctx.webSocketDebuggerUrl); await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
let id = 0; const wait = new Map(), errs = [];
ws.onmessage = (m) => { const d = JSON.parse(m.data); if (d.id) { wait.get(d.id)?.(d); wait.delete(d.id); return; }
  if (d.method === "Runtime.bindingCalled" && d.params.name === "e2eMouse") { const { id: n, step } = JSON.parse(d.params.payload); void call("Input.dispatchMouseEvent", step, d.sessionId).then(() => call("Runtime.evaluate", { expression: `{ const h = window.e2eHand, r = h?.done[${n}]; if (r) { delete h.done[${n}]; r(); } }` }, d.sessionId)); } // the real mouse of T.move, T.down and T.up
  if (d.method === "Runtime.exceptionThrown") errs.push(d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text);
  if (d.method === "Runtime.consoleAPICalled" && d.params.type === "error") errs.push(d.params.args.map((x) => x.value ?? x.description ?? "").join(" ")); };
const call = (method, params = {}, sessionId) => new Promise((r) => { const n = ++id; wait.set(n, r); ws.send(JSON.stringify({ id: n, method, params, sessionId })); });
const { browserContextId } = (await call("Target.createBrowserContext")).result; // a clean profile each run, so agents never share localStorage
const { targetId } = (await call("Target.createTarget", { url: "about:blank", browserContextId })).result;
const { sessionId } = (await call("Target.attachToTarget", { targetId, flatten: true })).result;
const c = (m, p) => call(m, p, sessionId);
const kill = setTimeout(() => { console.log("TIMEOUT 90 s"); process.exit(2); }, 90000);
try {
  await c("Runtime.enable"); await c("Runtime.addBinding", { name: "e2eMouse" }); await c("Page.enable");
  const phone = a.includes("--phone");
  await c("Emulation.setDeviceMetricsOverride", { width: +opt("w", phone ? 412 : 1420), height: +opt("h", phone ? 891 : 890), deviceScaleFactor: phone ? 2.625 : +opt("scale", 1), mobile: phone });
  if (phone) {
    await c("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
    await c("Emulation.setUserAgentOverride", { userAgent: "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Mobile Safari/537.36" });
    await c("Emulation.setSafeAreaInsetsOverride", { insets: { bottom: 24 } }); // an older Edge says no, and the insets stay 0
  }
  const seed = { scheme: a.includes("--dark") ? "dark" : "light", "start.seen": "1", ...Object.fromEntries(a.flatMap((x, i) => (a[i - 1] === "--ls" ? [x.split(/=(.*)/s).slice(0, 2)] : []))) };
  await c("Page.addScriptToEvaluateOnNewDocument", { source: Object.entries(seed).map(([k, v]) => `localStorage.setItem(${JSON.stringify(k)},${JSON.stringify(v)})`).join(";") });
  const nav = await c("Page.navigate", { url: `http://127.0.0.1:${port}${route}` });
  if (nav.error || nav.result?.errorText) throw new Error(`could not open http://127.0.0.1:${port}${route}: ${nav.error?.message ?? nav.result.errorText}`);
  const ev = async (x) => { const r = await c("Runtime.evaluate", { expression: x, awaitPromise: true, returnByValue: true }); if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description ?? "eval failed"); return r.result?.result?.value; };
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  for (const end = Date.now() + 20000; !(await ev(`document.querySelector(".main")?.innerText.trim().length`)); await sleep(100)) if (Date.now() > end) throw new Error("the page is blank after 20 s, check the server");
  await sleep(+opt("wait", 1800));
  if (errs.some((e) => e.includes("SvelteKitError: Not found"))) throw new Error("no page at " + route); // its 404 has text too
  await ev(HELPERS);
  const js = opt("js"); if (js) console.log(JSON.stringify(await ev(`(async () => { ${fs.readFileSync(js, "utf8")} })()`), null, 1));
  const shot = opt("shot"); if (shot) { const r = await c("Page.captureScreenshot", { format: "png" }); fs.writeFileSync(shot, Buffer.from(r.result.data, "base64")); console.log("shot " + shot); }
} catch (e) { console.log("ERROR " + e.message); process.exitCode = 1; }
finally { clearTimeout(kill); if (errs.length) console.log("PAGE ERRORS:\n" + errs.slice(0, 8).join("\n").slice(0, 2500)); await call("Target.closeTarget", { targetId }); await call("Target.disposeBrowserContext", { browserContextId }); ws.close(); }
