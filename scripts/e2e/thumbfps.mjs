// Scroll the clips grid for 12 s while previews are being made and report the frame gaps.
// Usage: node thumbfps.mjs [debug port]. Start the exe on a copy of tests/sample with ~60 extra clips (see run notes in README).
import { connect } from "./cdp.mjs";
const { ev, close } = await connect(Number(process.argv[2] ?? 9356));
await ev(`location.href = "/photos/clips"; 0`);
await new Promise((r) => setTimeout(r, 400));
const { ev: e2, close: c2 } = await connect(Number(process.argv[2] ?? 9356));
await new Promise((r) => setTimeout(r, 1500));
const r = await e2(`new Promise((done) => {
  const sc = (() => { for (let e = document.querySelector(".grid"); e; e = e.parentElement) if (e.scrollHeight > e.clientHeight + 20 && /auto|scroll/.test(getComputedStyle(e).overflowY)) return e; return document.scrollingElement; })();
  const ts = [], made0 = document.querySelectorAll(".th img").length; let dir = 1, n = 0;
  const loop = (t) => { ts.push(t); sc.scrollTop += dir * 30; if (++n % 60 === 0) dir = -dir; if (t - ts[0] < 12000) requestAnimationFrame(loop); else {
    const g = ts.slice(1).map((x, i) => x - ts[i]).sort((a, b) => a - b), q = (p) => Math.round(g[Math.floor(g.length * p)]);
    done({ frames: ts.length, p50: q(0.5), p95: q(0.95), p99: q(0.99), max: Math.round(g.at(-1)), over50: g.filter((x) => x > 50).length, thumbsBefore: made0, thumbsAfter: document.querySelectorAll(".th img").length, scrollable: sc.scrollHeight - sc.clientHeight });
  } };
  requestAnimationFrame(loop);
})`);
console.log(JSON.stringify(r));
c2(); close();
