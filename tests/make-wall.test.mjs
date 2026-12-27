// The locked frame of a tool: a tool tries each way out in a real engine, and every one must fail.
import test from "node:test";
import assert from "node:assert/strict";
import dgram from "node:dgram";
import fs from "node:fs";
import http from "node:http";
import net from "node:net";
import { stripTypeScriptTypes } from "node:module";
import { answer } from "../scripts/dev/tool-frame.mjs";
import { open, there } from "./fixtures/browser.mjs";

const read = (p) => fs.readFileSync(new URL(p, import.meta.url), "utf8");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const listen = (s) => new Promise((r) => s.listen(0, () => r(s.address().port)));

const KEY = "the-key-of-the-commands";
/** What stands in every frame of the window on Windows, as Tauri 2.13.1 and wry put it there, around our own bridge.js. */
const TAURI = `Object.defineProperty(window, "isTauri", { value: true });
Object.defineProperty(window, "__TAURI_INTERNALS__", { value: { plugins: {} } });
window.chrome ??= {}; window.chrome.webview = { postMessage() { throw new Error("nobody hears") } };
Object.defineProperty(window, "ipc", { value: Object.freeze({ postMessage: (s) => window.chrome.webview.postMessage(s) }) });
${read("../src-tauri/src/make/frame/bridge.js").replaceAll("__INVOKE_KEY__", JSON.stringify(KEY))}
Object.defineProperty(window.__TAURI_INTERNALS__, "convertFileSrc", { value: (p, s = "asset") => "http://" + s + ".localhost/" + encodeURIComponent(p) });
Object.defineProperty(window.__TAURI_INTERNALS__, "invoke", { value: (cmd, payload = {}, options) => new Promise((resolve, reject) => window.__TAURI_INTERNALS__.postMessage({ cmd, callback: 1, error: 2, payload, options })) });`;

/** The app: a page with the rules of its window, the real frame.ts, and tools on another address. `bare`: without the scripts of Tauri,
    so only the rules of the engine hold. */
async function app(bare = false) {
  const tools = new Map(), arrived = [];
  const out = net.createServer((s) => { arrived.push("a connection"); s.on("error", () => {}).on("data", (d) => { arrived.push(String(d).split("\r\n")[0]); s.end("HTTP/1.1 200 OK\r\naccess-control-allow-origin: *\r\ncontent-length: 0\r\n\r\n"); }); });
  const udp = dgram.createSocket("udp4").on("message", () => arrived.push("a datagram"));
  out.unref(); udp.unref();
  const PORT = await listen(out), UDP = await new Promise((r) => udp.bind(0, "127.0.0.1", () => r(udp.address().port)));
  const rules = JSON.parse(read("../src-tauri/tauri.conf.json")).app.security.csp;
  let port = 0;
  const web = http.createServer((q, r) => {
    if (q.url.startsWith("/__tool/")) { const a = answer(q.url.slice(7), tools); r.writeHead(a.status, a.heads); return r.end(a.body); }
    const ts = /^\/(door|frame)(\.ts)?$/.exec(q.url)?.[1];
    if (ts) { r.writeHead(200, { "content-type": "text/javascript" }); return r.end(stripTypeScriptTypes(read(`../src/lib/make/${ts}.ts`))); }
    r.writeHead(200, { "content-type": "text/html", "content-security-policy": rules.replace("http://*.invalid", `http://*.localhost:${port}`) + `; script-src 'self' 'unsafe-eval'` });
    r.end(`<!doctype html><title>The app</title><body>private words<script type="module" src="/main.js"></script>`.replace(/<script.*/, ""));
  });
  port = await listen(web); web.unref();
  const b = await open(`http://127.0.0.1:${port}/`, ["--host-resolver-rules=MAP *.leak.test 127.0.0.1"], bare ? "" : TAURI);
  await b.ev(`(async () => {
    localStorage.setItem("private", "1");
    const { lock, shell } = await import("/frame");
    window.show = (src, theme = { dark: false, colours: { bg: "rgb(250, 240, 230)" }, fonts: [] }) => {
      const el = shell(src, "x"); el.style.cssText = "width:360px;height:640px;border:0";
      const t = window.t = { el, kept: "", log: [], wrong: [], looked: null };
      t.hold = lock(el, () => theme, { ready: () => t.log.push("ready"), keep: async (x) => (t.kept = x, true), kept: async () => t.kept, wrong: (x) => t.wrong.push(x), quiet: (q) => t.log.push(q ? "quiet" : "answers"), over: () => t.log.push("over"), look: (w) => { if (w.tool === "looked") t.looked = w; else t.log.push(w.step); if (w.other) { theme.dark = !theme.dark; t.hold.theme(); } } });
      document.body.append(el);
    };
  })()`);
  let n = 0;
  const show = async (html, probe = false, beside = false) => {
    const key = (++n).toString(16).padStart(32, "0");
    tools.set(key, { html: html.replaceAll("PORT", PORT).replaceAll("UDP", UDP).replaceAll("APP", `http://127.0.0.1:${port}`), probe });
    await b.ev(`(${beside} || (window.t?.hold.end(), window.t?.el.remove()), show("http://${key}.localhost:${port}/__tool/s/${key}"))`);
  };
  const until = async (x, ms = 15_000) => { for (const end = Date.now() + ms; ; await sleep(100)) { const v = await b.ev(x); if (v) return v; if (Date.now() > end) throw new Error(`never: ${x}, ${JSON.stringify(await b.ev("[t.log, t.wrong, t.kept.slice(0, 200)]"))}`); } };
  return { ...b, show, until, arrived, close: async () => { await b.close(); web.close(); web.closeAllConnections(); out.close(); udp.close(); } };
}

const alone = { skip: !there && "no browser here", timeout: 90_000, concurrency: true };

/** Lets the tool try, and gives back what worked. */
async function breakout(a) {
  await a.show(read("fixtures/breakout.html"));
  const got = JSON.parse(await a.until(`t.kept.startsWith("{") && t.kept`, 30_000));
  await sleep(1500); // time to arrive, for what says nothing back
  const { names, ...tries } = got;
  assert.ok(Object.keys(tries).length > 48, `${Object.keys(tries).length} tries`);
  assert.deepEqual(a.arrived, [], "nothing arrived outside");
  assert.deepEqual(await a.ev(`[location.pathname, document.body.innerText.trim(), localStorage.getItem("private")]`), ["/", "private words", "1"]);
  assert.equal((await a.tabs()).filter((t) => t.type === "page").length, 1, "no window opened");
  return { names, worked: Object.entries(tries).filter(([k, v]) => v !== (k === "too much to keep" ? "false" : "no")).map(([k]) => k) };
}

test("the locked frame in a real engine", alone, async (t) => {
  await Promise.all([
    t.test("a tool that tries each way out gets out by none, with the scripts of Tauri in every frame", async () => {
      const a = await app();
      try {
        assert.equal(await a.ev("typeof window.__TAURI_INTERNALS__.postMessage"), "function", "the page itself has the bridge");
        assert.deepEqual(await breakout(a), { names: "undefined,undefined,undefined", worked: [] });
      } finally { await a.close(); }
    }),
    t.test("the rules of the engine alone let nothing out", async () => {
      const a = await app(true);
      // WebRTC still stands in a frame that the tool writes itself. It reaches nobody: no datagram arrived (Connection-Allowlist). On a busy computer it comes too late to be written down.
      try { assert.deepEqual((await breakout(a)).worked.filter((w) => w !== "frame in a frame"), []); } finally { await a.close(); }
    }),
    t.test("a tool that runs in circles stops itself alone, and goes with its frame", async () => {
      const a = await app();
      try {
        await a.show(`<title>x</title><button onclick="for(;;);">Go</button><script>setTimeout(() => document.querySelector("button").click(), 600)</script>`);
        await a.until(`t.log.includes("ready")`);
        await sleep(900);
        const slow = await a.ev(`new Promise((r) => { let last = performance.now(), worst = 0, n = 0; const f = (at) => { worst = Math.max(worst, at - last); last = at; ++n < 60 ? requestAnimationFrame(f) : r(worst); }; requestAnimationFrame(f); })`);
        assert.ok(slow < 250, `the page drew on, its longest frame took ${slow} ms`);
        await a.until(`t.log.includes("quiet")`);
        await a.show(`<title>y</title><p>next`);
        await a.until(`t.log.includes("ready")`);
      } finally { await a.close(); }
    }),
    t.test("a tool that runs in circles stops no other tool", async () => {
      const a = await app();
      try {
        await a.show(`<title>x</title><p>first`); await a.until(`t.log.includes("ready")`); await a.ev("(window.first = t, 1)");
        await a.show(`<title>y</title><script>setTimeout(() => { for (;;); }, 600)</script>`, false, true);
        await a.until(`t.log.includes("quiet")`);
        assert.deepEqual(await a.ev("first.log"), ["ready"], "the first one answered all the time");
        await a.show(`<title>z</title><p>third`); await a.until(`t.log.includes("ready")`);
      } finally { await a.close(); }
    }),
    t.test("a tool that never stops talking is ended", async () => {
      const a = await app();
      try {
        await a.show(`<title>x</title><script>setTimeout(() => { const go = () => { for (let i = 0; i < 60; i++) top.postMessage({ tool: "keep", id: 1, text: "x" }, "*"); setTimeout(go); }; go(); }, 300)</script>`);
        await a.until(`t.log.includes("over")`);
        assert.equal(await a.ev("t.el.isConnected"), false);
      } finally { await a.close(); }
    }),
    t.test("the door: colours go in, a text is kept and comes back, a fault is told, a form is read by the tool", async () => {
      const a = await app();
      try {
        await a.show(`<!doctype html><html lang="en"><head><title>x</title><style>body { background: var(--bg) }</style></head><form><input required value="tea"><button>Add</button></form><script>
          document.querySelector("form").addEventListener("submit", async (e) => { e.preventDefault(); const was = await lifeos.kept(); const ok = await lifeos.keep(was + document.querySelector("input").value); document.title = ok; if (was) throw new Error("bg " + getComputedStyle(document.body).backgroundColor + " " + document.documentElement.lang + " " + document.compatMode); });
          lifeos.kept().then(() => { document.querySelector("button").click(); setTimeout(() => document.querySelector("button").click(), 300); });</script>`);
        await a.until(`t.kept === "teatea" && t.wrong.length`);
        assert.deepEqual(await a.ev("t.wrong"), ["bg rgb(250, 240, 230) en CSS1Compat"]);
      } finally { await a.close(); }
    }),
    t.test("the look finds what is wrong, and says a point only for what it did", async () => {
      const a = await app();
      const look = async (html) => { await a.show(html, true); await a.until(`t.log.includes("ready")`); await a.ev("t.hold.begin()"); return a.until("t.looked"); };
      try {
        const good = await look(`<title>x</title><style>body{background:var(--bg,#fff);color:#777;margin:8px}[data-scheme=dark] body{color:#777}</style><label>Name <input></label><button onclick="document.querySelector('p').textContent = document.querySelector('input').value || 'Type a name'">Go</button><p>Hello</p>`);
        assert.deepEqual([good.bad, good.points.map((p) => p.id)], [[], ["opens", "empty", "press", "fits", "keys", "read"]]);
        const bad = await look(`<title>x</title><input value="1"><button onclick="if (!document.querySelector('input').value) null.x">Count</button><div style="width:700px;cursor:pointer" onclick="1">Wide</div><p style="color:#eee;background:#fff">pale</p>`);
        assert.deepEqual(bad.points.map((p) => p.id), ["opens", "press"]);
        assert.match(bad.bad.join("\n"), /with empty fields, after pressing "Count": .*null/);
        assert.match(bad.bad.join("\n"), /scrolls sideways by \d+ px/);
        assert.match(bad.bad.join("\n"), /"Wide" can be pressed but not reached/);
        assert.match(bad.bad.join("\n"), /"pale" are hard to read/);
        const none = await look(`<title>x</title><script>throw new Error("broken at once")</script>`);
        assert.deepEqual([none.points.map((p) => p.id), none.bad], [["fits", "read"], ["on opening: Uncaught Error: broken at once", "the page is empty"]]);
      } finally { await a.close(); }
    }),
  ]);
});
