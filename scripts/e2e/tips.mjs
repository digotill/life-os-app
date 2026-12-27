// Hovers every chart mark on each page and checks the tooltip: right text, inside its card, gone on leave; also scans for NaN.
// Usage: E2E_PORT=9411 node tips.mjs [path ...]
import { connect, HELPERS } from "./cdp.mjs";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const PAGES = ["/", "/plan", "/overview/habits", "/plan/vision", "/plan/focus", "/fitness", "/wellbeing/self-care", "/wellbeing/meals", "/wellbeing/cleaning", "/money", "/shopping", "/shopping/have", "/plan/travel", "/learning", "/media/watch", "/media/read", "/media/games", "/media/music", "/photos/clips", "/photos", "/notes/lists", "/journal", "/notes", "/jarvis", "/journal/reset", "/overview/today", "/calendar/month", "/calendar/year"];
const c = await connect();
const { ev, call } = c;
await ev(HELPERS);
await ev(`(() => { if (window.__tagged) return; window.__tagged = 1; const o = EventTarget.prototype.addEventListener; EventTarget.prototype.addEventListener = function (t, ...r) { if (t === "pointerenter" && this.nodeType === 1) this.setAttribute("data-tipmark", "1"); return o.call(this, t, ...r); }; })()`);
const mouse = (x, y) => call("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, button: "none" });
const bad = /NaN|Infinity|undefined|\bnull\b/;
for (const p of process.argv.slice(2).length ? process.argv.slice(2) : PAGES) {
  await ev(`T.go("/")`); await sleep(500); await ev(`T.go(${JSON.stringify(p)})`); await sleep(1600);
  const n0 = c.errors.length;
  const scan = await ev(`(() => { const out = []; const t = document.body.innerText; const m = t.match(/.{0,20}(NaN|Infinity|undefined|\\bnull\\b).{0,20}/g); if (m) out.push("text: " + m.slice(0, 3).join(" / ")); for (const e of document.querySelectorAll("main *")) { for (const a of ["width","height","x","y","cx","cy","r","d","viewBox","stroke-dashoffset","stroke-dasharray","points"]) { const v = e.getAttribute && e.getAttribute(a); if (v && /NaN|Infinity|undefined/.test(v)) out.push(e.tagName + " " + a + "=" + v); } const s = e.getAttribute && e.getAttribute("style"); if (s && /NaN|Infinity|undefined|(width|height):\\s*-/.test(s)) out.push("style " + s.slice(0, 80)); } return out; })()`);
  const marks = await ev(`(() => { const main = document.querySelector("main"); const list = [...document.querySelectorAll("[data-tipmark]")].filter((e) => T.vis(e)); return list.map((e, i) => { e.setAttribute("data-i", i); return i; }); })()`);
  const probs = [...scan.map((s) => "SCAN " + s)];
  const seenTxt = new Set();
  for (const i of marks) {
    const r = await ev(`(() => { const e = document.querySelector('[data-i="${i}"]'); e.scrollIntoView({ block: "center" }); const q = e.getBoundingClientRect(); return [q.left + q.width / 2, q.top + q.height / 2, q.width, q.height]; })()`);
    await sleep(60);
    const r2 = await ev(`(() => { const e = document.querySelector('[data-i="${i}"]'); const q = e.getBoundingClientRect(); return [q.left + q.width / 2, q.top + q.height / 2, q.width, q.height]; })()`);
    if (r2[2] < 1 || r2[3] < 1) { probs.push(`mark ${i} has no size ${r2}`); continue; }
    await mouse(r2[0], r2[1]); await sleep(260);
    const t = await ev(`(() => { const b = document.querySelector("[role=tooltip]"); if (!b) return null; const q = b.getBoundingClientRect(); const e = document.querySelector('[data-i="${i}"]'); const card = e.closest(".card, .stat"); const cr = card && card.getBoundingClientRect(); return { text: b.textContent, op: b.style.opacity, l: q.left, r: q.right, t: q.top, b: q.bottom, card: cr && [cr.left, cr.right, cr.top, cr.bottom], vw: innerWidth, vh: innerHeight, cls: e.className && e.className.baseVal === undefined ? e.className : "" }; })()`);
    if (!t || t.op !== "1") { if (t === null || t.text !== "") probs.push(`mark ${i} no tooltip (${r2.map(Math.round)})`); continue; }
    if (bad.test(t.text)) probs.push(`tip text "${t.text}"`);
    if (t.l < -1 || t.r > t.vw + 1 || t.t < -1 || t.b > t.vh + 1) probs.push(`tip "${t.text}" outside window ${[t.l, t.r, t.t, t.b].map(Math.round)}`);
    if (t.card && (t.l < t.card[0] - 1 || t.r > t.card[1] + 1 || t.t < t.card[2] - 1 || t.b > t.card[3] + 1)) probs.push(`tip "${t.text}" outside card ${[t.l, t.r, t.t, t.b].map(Math.round)} vs ${t.card.map(Math.round)}`);
    seenTxt.add(t.text);
    await mouse(2, 2); await sleep(220);
    const op = await ev(`document.querySelector("[role=tooltip]").style.opacity`);
    if (op !== "0") probs.push(`tip "${t.text}" stuck after leave`);
  }
  // scroll with the bubble open, then change page
  const errs = c.errors.slice(n0);
  console.log(p, "marks", marks.length, "tips", seenTxt.size, probs.length ? "\n   " + [...new Set(probs)].join("\n   ") : "ok", errs.length ? "\n   ERR " + errs.join("; ") : "");
}
process.exit(0);
