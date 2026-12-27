// Draws the app icon: three cards in a tray. Every small size is drawn on whole pixels, not shrunk from a big one.
//   node scripts/icons.mjs [edge debug port, 9500]   writes src-tauri/icons: icon.svg, icon.png, 32x32, 128x128, 128x128@2x, icon.ico and tray/<size>.png
import fs from "node:fs";
const DIR = new URL("../src-tauri/icons/", import.meta.url), TRAY = [16, 20, 24, 28, 32, 36, 42, 48, 56, 64], ICO = [32, 16, 20, 24, 28, 36, 42, 48, 56, 64, 128, 256];

export function svg(s) {
  const r = Math.round, even = (x) => { const w = r(x); return (s - w) % 2 ? w + 1 : w; }; // centred on whole pixels
  const card = (w, y, h, from, to, light) => {
    const x = (s - w) / 2, rad = Math.max(2, s * 0.085), line = Math.max(1, s / 90), id = "g" + y;
    return `<linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${from}"/><stop offset="1" stop-color="${to}"/></linearGradient>`
      + `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${rad}" fill="url(#${id})"/>`
      + `<path d="M${x + rad} ${y + line / 2}H${x + w - rad}" stroke="#fff" stroke-opacity="${light}" stroke-width="${line}" stroke-linecap="round"/>`;
  };
  const shade = (w, y) => { const h = Math.max(1, r(s * 0.03)); return `<rect x="${(s - w) / 2 + 1}" y="${y - h}" width="${w - 2}" height="${h}" fill="#2a0a12" opacity="0.28"/>`; };
  const w1 = even(s * 0.78), w2 = even(s * 0.65), w3 = even(s * 0.52), y3 = r(s * 0.15), y2 = r(s * 0.29), y1 = r(s * 0.44), end = r(s * 0.85);
  const hw = even(s * 0.24), hh = Math.max(2, r(s * 0.07)), hy = y1 + r((end - y1 - hh) * 0.45), b = s < 24 ? 0 : Math.max(1, s / 96);
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${s} ${s}" width="${s}" height="${s}">`
    + `<linearGradient id="t" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fffaf2"/><stop offset="1" stop-color="#f0e4d6"/></linearGradient>`
    + `<rect x="${b / 2}" y="${b / 2}" width="${s - b}" height="${s - b}" rx="${s * 0.24}" fill="url(#t)"${b ? ` stroke="#e0d2c0" stroke-width="${b}"` : ""}/>`
    + card(w3, y3, y1 - y3, "#e8cd92", "#cda55c", 0.4) + shade(w3, y2) + card(w2, y2, end - y2 - 2, "#c04c7a", "#93305a", 0.35) + shade(w2, y1)
    + card(w1, y1, end - y1, "#742538", "#4a1321", 0.18) + `<rect x="${(s - hw) / 2}" y="${hy}" width="${hw}" height="${hh}" rx="${hh / 2}" fill="#f0d9a8"/></svg>`;
}

const edge = process.argv[2] ?? 9500, { webSocketDebuggerUrl } = await (await fetch(`http://127.0.0.1:${edge}/json/version`)).json();
const ws = new WebSocket(webSocketDebuggerUrl); await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; });
let id = 0; const wait = new Map();
ws.onmessage = (m) => { const d = JSON.parse(m.data); wait.get(d.id)?.(d.result ?? d); wait.delete(d.id); };
const call = (method, params = {}, sessionId) => new Promise((r) => { wait.set(++id, r); ws.send(JSON.stringify({ id, method, params, sessionId })); });
const { targetId } = await call("Target.createTarget", { url: "about:blank" }), { sessionId } = await call("Target.attachToTarget", { targetId, flatten: true });
async function png(s) {
  const src = "data:image/svg+xml," + encodeURIComponent(svg(s));
  const r = await call("Runtime.evaluate", { awaitPromise: true, returnByValue: true, expression: `(async () => { const i = new Image(); i.src = ${JSON.stringify(src)}; await i.decode(); const c = document.createElement("canvas"); c.width = c.height = ${s}; c.getContext("2d").drawImage(i, 0, 0, ${s}, ${s}); return c.toDataURL("image/png").split(",")[1]; })()` }, sessionId);
  return Buffer.from(r.result.value, "base64");
}
fs.mkdirSync(new URL("tray/", DIR), { recursive: true });
const all = {}; for (const s of new Set([...TRAY, ...ICO, 512])) all[s] = await png(s);
await call("Target.closeTarget", { targetId }); ws.close();
for (const s of TRAY) fs.writeFileSync(new URL(`tray/${s}.png`, DIR), all[s]);
fs.writeFileSync(new URL("icon.svg", DIR), svg(512));
for (const [f, s] of [["icon.png", 512], ["32x32.png", 32], ["128x128.png", 128], ["128x128@2x.png", 256]]) fs.writeFileSync(new URL(f, DIR), all[s]);
const head = Buffer.alloc(6 + 16 * ICO.length); head.writeUInt16LE(1, 2); head.writeUInt16LE(ICO.length, 4);
let at = head.length;
ICO.forEach((s, i) => { const o = 6 + 16 * i; head[o] = head[o + 1] = s % 256; head.writeUInt16LE(1, o + 4); head.writeUInt16LE(32, o + 6); head.writeUInt32LE(all[s].length, o + 8); head.writeUInt32LE(at, o + 12); at += all[s].length; });
fs.writeFileSync(new URL("icon.ico", DIR), Buffer.concat([head, ...ICO.map((s) => all[s])]));
console.log("icons written");
