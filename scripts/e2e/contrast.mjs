// Text contrast on every page of the vite dev mock, in light and dark, on each background asked for. Lists text under 3:1.
//   npx vite dev --port 1501, a browser with --remote-debugging-port=9500 --headless, then:
//   node scripts/e2e/contrast.mjs 1501 [--edge 9500] [--min 3] [--palette cobalt] [--bg plain,scratched-panel] [--kind liquid] [--only /settings] [--click "Continue "] [--width 390]
// --click presses the first button whose label starts with that, so what opens on the page is read: a series, the player, the reader.
// It reads the real pixels: one picture with the text made clear, then each text's colour against the pixels behind it.
import fs from "node:fs";
import { routesOf } from "../../src/lib/search-text.ts";
const a = process.argv.slice(2), opt = (n, d) => { const i = a.indexOf("--" + n); return i < 0 ? d : a[i + 1]; };
const port = a[0], min = +opt("min", 3), W = +opt("width", 1420), H = 2600;
if (!/^\d+$/.test(port ?? "")) { console.log("Give the vite port first"); process.exit(2); }
const walk = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(d + "/" + e.name) : e.name === "+page.svelte" ? [d] : []));
const base = new URL("../../src/routes", import.meta.url).pathname.replace(/^\/(?=\w:)/, "");
const routes = opt("only") ? ["/" + opt("only").replace(/^.*Git\//, "").replace(/^\//, "")] : walk(decodeURIComponent(base)).map((d) => d.slice(decodeURIComponent(base).length)).flatMap((r) => routesOf(`/src/routes${r}/+page.svelte`));

const v = await (await fetch(`http://127.0.0.1:${opt("edge", 9500)}/json/version`)).json();
const ws = new WebSocket(v.webSocketDebuggerUrl); await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
let id = 0; const wait = new Map();
ws.onmessage = (m) => { const d = JSON.parse(m.data); wait.get(d.id)?.(d); wait.delete(d.id); };
const call = (method, params = {}, sessionId) => new Promise((r) => { const n = ++id; wait.set(n, r); ws.send(JSON.stringify({ id: n, method, params, sessionId })); });

// In the page: every visible text with its colour and place.
const TEXTS = `(() => {
  const cv = document.createElement("canvas"); cv.width = cv.height = 1; const g = cv.getContext("2d", { willReadFrequently: true });
  const rgba = (c) => { g.clearRect(0, 0, 1, 1); g.fillStyle = "#000"; g.fillStyle = c; g.fillRect(0, 0, 1, 1); const d = g.getImageData(0, 0, 1, 1).data; return [d[0], d[1], d[2], d[3] / 255]; };
  const out = [];
  const within = (l, r) => { const was = l.style.pointerEvents; l.style.pointerEvents = "auto"; const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2); l.style.pointerEvents = was; return !!hit && l.contains(hit); };
  const add = (el, text, r, color) => {
    if (r.width < 4 || r.height < 6 || r.bottom < 0 || r.top > innerHeight || r.right < 0 || r.left > innerWidth) return;
    if (el instanceof SVGElement && el.closest("[aria-hidden=true]")) return; // the letter in a drawn cover: a picture, the title stands beside it
    if (el.checkVisibility && !el.checkVisibility()) return; // in a fold that is shut
    // The same word once more over it, in other colours and cut to its place (the switch of the calendar): that one is read.
    const over = [...document.querySelectorAll("[aria-hidden=true][style*='clip-path']")].find((l) => !l.contains(el) && l.innerText?.includes(text.trim()) && within(l, r));
    if (over) color = getComputedStyle(over).color;
    let o = 1; for (let p = el; p; p = p.parentElement) { const s = getComputedStyle(p); if (s.visibility === "hidden") return; o *= +s.opacity; }
    if (o < 0.15 || el.closest("[disabled], [aria-disabled=true]")) return;
    const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
    if (!hit || !(el.contains(hit) || hit.contains(el))) return;
    const c = rgba(el instanceof SVGElement ? getComputedStyle(el).fill : color); c[3] *= o;
    if (c[3] < 0.15) return; // clear on purpose: it only keeps the room for what lies over it
    out.push({ text: text.trim().slice(0, 40), who: el.tagName.toLowerCase() + [...el.classList].filter((x) => !x.startsWith("svelte-")).map((x) => "." + x).join("") + " < " + (el.parentElement?.className ?? "").toString().replace(/svelte-\\w+/g, "").trim(), size: parseFloat(getComputedStyle(el).fontSize), c, x: r.left, y: r.top, w: r.width, h: r.height });
  };
  const tw = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let n; (n = tw.nextNode()); ) { if (!n.data.trim() || !n.parentElement) continue; const q = document.createRange(); q.selectNodeContents(n); const r = q.getClientRects()[0]; if (r) add(n.parentElement, n.data, r, getComputedStyle(n.parentElement).color); }
  for (const i of document.querySelectorAll("input, textarea")) { const t = i.value || i.placeholder; if (t && !["checkbox", "radio", "range"].includes(i.type)) add(i, t, i.getBoundingClientRect(), getComputedStyle(i, i.value ? null : "::placeholder").color); }
  const s = document.createElement("style"); s.textContent = "*, ::placeholder { color: transparent !important; -webkit-text-fill-color: transparent !important; transition: none !important; }"; document.head.append(s);
  return out;
})()`;
// In the page: the contrast of each text against the middle of the pixels behind it.
const JUDGE = (png, list) => `(async () => {
  const img = new Image(); img.src = "data:image/png;base64,${png}"; await img.decode();
  const cv = document.createElement("canvas"); cv.width = img.width; cv.height = img.height; const g = cv.getContext("2d", { willReadFrequently: true }); g.drawImage(img, 0, 0);
  const lin = (n) => ((n /= 255) <= 0.03928 ? n / 12.92 : ((n + 0.055) / 1.055) ** 2.4), lum = (c) => 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2]);
  return ${JSON.stringify(list)}.map((t) => {
    const k = [];
    for (let i = 0; i < 9; i++) for (let j = 0; j < 3; j++) {
      const d = g.getImageData(Math.min(cv.width - 1, Math.max(0, t.x + (t.w * (i + 0.5)) / 9)), Math.min(cv.height - 1, Math.max(0, t.y + (t.h * (j + 0.5)) / 3)), 1, 1).data;
      const f = [0, 1, 2].map((n) => t.c[n] * t.c[3] + d[n] * (1 - t.c[3])), A = lum(f), B = lum(d); k.push((Math.max(A, B) + 0.05) / (Math.min(A, B) + 0.05));
    }
    return Math.round(k.sort((x, y) => x - y)[13] * 100) / 100;
  });
})()`;

async function run(scheme, background) {
  const { browserContextId } = (await call("Target.createBrowserContext")).result;
  const { targetId } = (await call("Target.createTarget", { url: "about:blank", browserContextId })).result;
  const { sessionId } = (await call("Target.attachToTarget", { targetId, flatten: true })).result;
  const c = (m, p) => call(m, p, sessionId);
  const ev = async (x) => { const r = (await c("Runtime.evaluate", { expression: x, awaitPromise: true, returnByValue: true })).result; if (r?.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? "eval failed"); return r?.result?.value; };
  await c("Page.enable"); await c("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: 1, mobile: false });
  const seed = { scheme, "start.seen": "1", palette: opt("palette", "cream"), prefs: JSON.stringify({ background, glass_kind: opt("kind", "frosted") }) };
  await c("Page.addScriptToEvaluateOnNewDocument", { source: Object.entries(seed).map(([k, x]) => `localStorage.setItem(${JSON.stringify(k)},${JSON.stringify(x)})`).join(";") });
  const bad = [];
  let seen = 0;
  for (const r of routes) {
    await c("Page.navigate", { url: `http://127.0.0.1:${port}${r}` });
    for (let i = 0; i < 40 && !(await ev(`!!document.querySelector(".main .page")?.innerText.trim()`)); i++) await new Promise((k) => setTimeout(k, 250));
    await new Promise((k) => setTimeout(k, 2500)); // the mock answers and the entrance ends, on a busy computer a little later
    for (let i = 0; i < 40 && (await ev(`document.getAnimations().some((a) => a.playState === "running" && a.effect.getComputedTiming().endTime !== Infinity)`)); i++) await new Promise((k) => setTimeout(k, 250));
    if (opt("click")) {
      await new Promise((k) => setTimeout(k, 2500)); // the covers, whose colours the opened page takes
      if (!(await ev(`(() => { const b = [...document.querySelectorAll("button")].find((x) => (x.getAttribute("aria-label") ?? x.textContent.trim()).startsWith(${JSON.stringify(opt("click"))})); b?.click(); return !!b; })()`))) bad.push(`${r}  no button "${opt("click")}"`);
      await new Promise((k) => setTimeout(k, 1500));
    }
    const list = (await ev(TEXTS)) ?? [];
    if (!list.length) { bad.push(`${r}  no text at all: the page did not open`); continue; }
    seen += list.length;
    const png = (await c("Page.captureScreenshot", { format: "png" })).result.data;
    const k = await ev(JUDGE(png, list));
    list.forEach((t, i) => { if (k[i] < min) bad.push(`${r}  ${k[i]}:1  ${t.size}px  "${t.text}"  ${t.who}`); });
  }
  await call("Target.disposeBrowserContext", { browserContextId });
  return { name: `${scheme}, ${background}`, seen, bad: [...new Set(bad)] };
}
const all = [];
for (const b of opt("bg", "plain,scratched-panel").split(",")) for (const s of ["light", "dark"]) all.push(await run(s, b)); // one after the other: a wallpaper needs the drawing to itself
for (const r of all) console.log(`\n${r.name}: ${r.bad.length} under ${min}:1 of ${r.seen} texts on ${routes.length} pages\n${r.bad.map((b) => "  " + b).join("\n")}`);
ws.close();
process.exitCode = all.some((r) => r.bad.length) ? 1 : 0;
