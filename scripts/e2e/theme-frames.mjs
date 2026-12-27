// Frame timeline of N theme toggles: node theme-frames.mjs [port] [n]
import { connect } from "./cdp.mjs";
const port = Number(process.argv[2] ?? 9344), n = Number(process.argv[3] ?? 4), sleep = (ms) => new Promise((r) => setTimeout(r, ms));
await sleep(Number(process.env.SETTLE ?? 1000));
const { ev, close } = await connect(port);
console.log("nodes", await ev("document.querySelectorAll('*').length"), "dpr", await ev("devicePixelRatio"), await ev("innerWidth+'x'+innerHeight"));
for (let i = 0; i < n; i++) {
  const r = await ev(`(async () => { const ts = []; let on = true; const t0 = performance.now(); const loop = (t) => { ts.push(t - t0); if (on) requestAnimationFrame(loop); }; requestAnimationFrame(loop);
    const cards = [...document.querySelectorAll("button.tc")]; const b = ${process.env.PAL ? "cards[(window.__p = ((window.__p ?? 0) + 1) % cards.length)]" : 'document.querySelector(\'button[aria-label^="Use "]\')'}; b.click(); await new Promise((r) => setTimeout(r, 1300)); on = false;
    const gaps = ts.map((t, k) => [Math.round(t), Math.round(t - (ts[k - 1] ?? 0))]).filter(([, g], k) => g > 24); return { frames: ts.length, gaps }; })()`);
  console.log(`toggle ${i + 1}: frames ${r.frames} slow(at,gap): ${JSON.stringify(r.gaps)}`);
  await sleep(400);
}
process.exit(0);
