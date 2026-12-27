// Page audit: screenshot every page and list layout problems (overflow, cut text, tiny hit targets, error lines).
// Usage: E2E_PORT=9355 node audit.mjs <shots folder> [path ...]
import fs from "node:fs";
import path from "node:path";
import { connect, HELPERS } from "./cdp.mjs";

const out = process.argv[2];
fs.mkdirSync(out, { recursive: true });
const PAGES = process.argv.slice(3).length ? process.argv.slice(3) : ["/", "/settings/start", "/updates", "/calendar/day", "/calendar/week", "/calendar/month", "/calendar/year", "/calendar/details", "/plan", "/overview/habits", "/plan/vision", "/plan/focus", "/fitness", "/wellbeing/self-care", "/wellbeing/meals", "/wellbeing/cleaning", "/money", "/shopping", "/shopping/have", "/plan/travel", "/learning", "/media/watch", "/media/read", "/media/games", "/media/music", "/notes/lists", "/journal", "/notes", "/jarvis", "/journal/reset"];
const { call, ev, errors } = await connect();
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
await ev(HELPERS);
if (process.env.W) await call("Emulation.setDeviceMetricsOverride", { width: +process.env.W, height: 760, deviceScaleFactor: 1, mobile: false }); // a narrow window
const LINT = `(() => {
  const vis = (e) => { const r = e.getBoundingClientRect(); const s = getComputedStyle(e); return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && s.opacity !== "0"; };
  const name = (e) => (e.tagName.toLowerCase() + (e.className && typeof e.className === "string" ? "." + e.className.split(" ")[0] : "") + " " + (e.getAttribute("aria-label") || e.textContent || "").trim().replace(/\\s+/g, " ").slice(0, 30));
  const main = document.querySelector("main") || document.body;
  const res = { overflow: [], cut: [], small: [], problem: T.problem(), hscroll: document.documentElement.scrollWidth > innerWidth + 1, empty: [] };
  for (const e of main.querySelectorAll("*")) {
    if (!vis(e)) continue;
    const s = getComputedStyle(e);
    if (e.closest("[inert]")) continue;
    if (e.scrollWidth > e.clientWidth + 2 && e.clientWidth > 0 && s.overflowX === "visible" && !/^(svg|path|circle|line|rect|g)$/i.test(e.tagName) && e.children.length === 0 && e.textContent.trim()) res.overflow.push(name(e));
    if (s.textOverflow === "ellipsis" && e.scrollWidth > e.clientWidth + 1) res.cut.push(name(e));
    if (/^(BUTTON|A|SELECT|INPUT)$/.test(e.tagName) && e.type !== "hidden" && e.type !== "file" && e.type !== "checkbox") { const r = e.getBoundingClientRect(); if (r.height < 24 || r.width < 24) res.small.push(name(e) + " " + Math.round(r.width) + "x" + Math.round(r.height)); }
    if (e.tagName === "BUTTON" && !(e.getAttribute("aria-label") || e.textContent.trim())) res.empty.push(name(e));
    const r = e.getBoundingClientRect();
    if (r.right > innerWidth + 1 && !e.closest(".rack,.track,.strip,.scroller")) res.overflow.push("offscreen " + name(e));
  }
  for (const k of ["overflow","cut","small","empty"]) res[k] = [...new Set(res[k])].slice(0, 12);
  return res;
})()`;
for (const p of PAGES) {
  await ev(`T.go(${JSON.stringify(p)})`);
  await sleep(1600);
  const [w, h] = await ev("[innerWidth, innerHeight]"); const r = await call("Page.captureScreenshot", { format: "png", clip: { x: 0, y: 0, width: w, height: h, scale: 0.6 } });
  const file = path.join(out, (p === "/" ? "overview" : p.slice(1).replace(/\//g, "-")) + ".png");
  fs.writeFileSync(file, Buffer.from(r.result.data, "base64"));
  const lint = await ev(LINT);
  const bad = Object.entries(lint).filter(([, v]) => (Array.isArray(v) ? v.length : v));
  console.log(p, bad.length ? JSON.stringify(Object.fromEntries(bad)) : "ok");
}
if (errors.length) console.log("ERRORS", [...new Set(errors)].join("\n"));
if (process.env.W) await call("Emulation.clearDeviceMetricsOverride");
process.exit(0);
