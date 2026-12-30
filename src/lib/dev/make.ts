// Stand-in for src-tauri/src/make in the hidden browser. The tools are real pages in the real locked frame: scripts/dev/tool-frame.mjs
// serves them. The words of a wish pick the case: "slow" never ends, "long" goes on after its longest length, "broken" needs one
// repair, "never" stays wrong after two, "loop" runs in circles when its button is pressed, "refuse" makes no tool.
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Job, Tool, Version } from "../make/make-logic";

type A = Record<string, any>;
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
const store = globalThis.localStorage;

/** A stand-in for src-tauri/src/term.rs: a few coloured lines, then it repeats what is typed. "exit" ends it. */
const terminal = () => {
  let live: { key: string; say: (t: string) => void; line: string } | undefined, n = 0;
  const mine = (key: string) => { if (!live || live.key !== key) throw "This terminal has ended."; return live; };
  const ask = "\r\n\x1b[36m>\x1b[0m ";
  return {
    term_apps: () => { const a = store?.getItem("mock.apps2"); return { claude: a !== "none", opencode: !a }; },
    term_open: async (a: A) => {
      await wait(200);
      if (!a.folder || /01_Personal/i.test(a.folder)) throw "No terminal opens in 01_Personal. Choose a folder with code.";
      let index = 0;
      const id = +String(a.out).split(":")[1], run = (window as unknown as { __TAURI_INTERNALS__: { runCallback: (id: number, m: unknown) => void } }).__TAURI_INTERNALS__;
      const say = (t: string) => run.runCallback(id, { index: index++, message: new TextEncoder().encode(t).buffer });
      live = { key: `key${++n}`, say, line: "" };
      setTimeout(() => say(`\x1b[1m${a.app === "claude" ? "Claude Code" : "OpenCode"}\x1b[0m \x1b[90mmade up, ${a.cols} by ${a.rows}${a.again ? ", goes on from last time" : ""}\x1b[0m\r\n\x1b[90m${a.folder}\x1b[0m\r\n\x1b[32m+ a new line\x1b[0m  \x1b[31m- an old line\x1b[0m\r\n${ask}`), 50);
      return live.key;
    },
    term_write: (a: A) => {
      const l = mine(a.key);
      for (const c of a.text as string) {
        if (c === "\r") { const said = l.line; l.line = ""; if (said === "exit") { live = undefined; l.say("\r\n"); l.say(""); return; } l.say(`\r\nYou typed: ${said}${ask}`); }
        else if (c === "\x7f") { if (l.line) { l.line = l.line.slice(0, -1); l.say("\b \b"); } }
        else { l.line += c; l.say(c === "\n" ? "\r\n  " : c === "\x1b" ? "^[" : c < " " ? `^${String.fromCharCode(c.charCodeAt(0) + 64)}` : c); }
      }
    },
    term_size: (a: A) => void mine(a.key),
    term_end: (a: A) => { const l = mine(a.key); live = undefined; l.say(""); },
  };
};

const page = (title: string, about: string, body: string, big = 88) => `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>${title}</title><meta name="description" content="${about}">
<style>
body { margin: 0; padding: 20px; background: var(--bg); color: var(--ink); font: 17px/1.45 var(--font); }
main { max-width: 640px; margin: 0 auto; display: grid; gap: 18px; justify-items: center; }
h1 { margin: 0; font: 400 34px/1.1 var(--serif); }
.big { font: 400 ${big}px/1 var(--serif); font-variant-numeric: tabular-nums; }
.row { display: flex; flex-wrap: wrap; gap: 10px; justify-content: center; }
button { min-height: 44px; padding: 8px 20px; border: 1px solid var(--line); border-radius: 999px; background: none; color: inherit; font: inherit; }
button.main { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); }
:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
label { display: grid; gap: 4px; width: 100%; } input { min-height: 44px; padding: 8px 14px; border: 0; border-radius: 12px; background: var(--field); color: inherit; font: inherit; }
.soft { color: var(--soft); margin: 0; }
</style></head><body><main>${body}</main></body></html>`;

const timer = (big = 88, more = "") => page("Tea timer", "Counts down for black, green or herbal tea, and says when it is ready.", `<h1>Tea timer</h1><div class="big" role="timer" id="t">4:00</div>
<div class="row"><button data-m="4">Black</button><button data-m="2">Green</button><button data-m="7">Herbal</button></div>
<div class="row"><button class="main" id="go">Start</button><button id="no">Reset</button></div><p class="soft" id="say" role="status">Pick a tea, then press Start.</p>
<script>let left = 240, full = 240, run; const show = () => t.textContent = Math.floor(left / 60) + ":" + String(left % 60).padStart(2, "0");
lifeos.kept().then((k) => { if (+k) { left = full = +k; show(); } });
for (const b of document.querySelectorAll("[data-m]")) b.onclick = () => { left = full = b.dataset.m * 60; clearInterval(run); run = 0; go.textContent = "Start"; show(); lifeos.keep(String(full)); say.textContent = b.textContent + " tea, " + b.dataset.m + " minutes."; };
go.onclick = () => { if (run) { clearInterval(run); run = 0; go.textContent = "Go on"; return; } go.textContent = "Pause"; run = setInterval(() => { left--; show(); if (left <= 0) { clearInterval(run); run = 0; say.textContent = "Your tea is ready."; } }, 1000); };
no.onclick = () => { clearInterval(run); run = 0; left = full; go.textContent = "Start"; show(); };${more}</script>`, big);
const bill = page("Split the bill", "Shares a bill between friends, with a tip.", `<h1>Split the bill</h1><label>Bill<input id="b" inputmode="decimal"></label><label>Friends<input id="f" type="number" value="2"></label><div class="big" id="o" role="status">0.00</div><p class="soft" id="s">Type the bill first.</p>
<script>const go = () => { const n = +b.value.replace(",", "."), k = Math.floor(+f.value); const ok = n > 0 && k > 0; o.textContent = ok ? (n / k).toFixed(2) : "0.00"; s.textContent = ok ? "for each of " + k : "Type the bill first."; }; b.oninput = f.oninput = go;</script>`);
const loops = page("Loop", "Runs in circles when its button is pressed.", `<h1>Loop</h1><button class="main" id="x">Run in circles</button><script>x.onclick = () => setTimeout(() => { for (;;); });</script>`);

const day = (n: number) => { const d = new Date(Date.now() - n * 864e5), p = (x: number) => String(x).padStart(2, "0"); return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`; };
const v = (n: number, from: number, wish: string, said: string, points: string[], bad: string[] = [], ago = 0): Version => ({ n, from, day: day(ago), wish, said, points, bad });
const P = ["It opens without an error.", "An empty field gives no error.", "5 buttons were pressed, none gave an error.", "It fits a narrow window, 360 px wide."];
const LONG = "A list of every small thing that has to be in the bag before the long trip north with the train and the boat, sorted by day";

type Mine = Tool & { pages: Record<number, string>; kept: string; at?: number };
/** localStorage "mock.make": "none" has no tool, "many" has 130, "broken" cannot read the folder, "old" has a WebView2 that is too old. */
const how = store?.getItem("mock.make") ?? "";
let tools: Mine[] = how === "none" ? [] : [
  { name: "Tea timer", version: 2, dollars: 0.31, used: `${day(0)} 08:10`, kept: "", pages: { 1: timer(64), 2: timer(96) }, versions: [v(1, 0, "A timer for tea with three buttons", "Counts down for black, green or herbal tea, and says when it is ready.", [P[0], P[2], P[3]], [], 3), v(2, 1, "Make the numbers bigger", "The numbers are half as big again.", [P[0], P[2], P[3]])] },
  { name: "Split the bill", version: 1, dollars: 0.12, used: `${day(1)} 21:40`, kept: "", pages: { 1: bill }, versions: [v(1, 0, "Split a bill between friends", "Shares a bill between friends, with a tip.", [P[0], P[1], P[3]], [], 1)] },
  { name: "Packing for the long trip north", version: 1, dollars: 0.2, used: `${day(24)} 10:00`, kept: "", pages: { 1: bill }, versions: [v(1, 0, LONG, LONG, [P[0]], ["the words \"Day 3\" are hard to read, contrast 2.1 to 1"], 24)] },
  { name: "Loop", version: 1, dollars: 0.05, used: `${day(40)} 10:00`, kept: "", pages: { 1: loops }, versions: [v(1, 0, "Something that loops", "Runs in circles when its button is pressed.", [], [], 40)] },
];
if (how === "many") tools = Array.from({ length: 130 }, (_, i) => ({ ...tools[i % 3], name: `${tools[i % 3].name} ${i + 1}` }));

const GONE = "That tool is not there any more. Reload the page.";
const of = (name: string) => { const t = tools.find((x) => x.name === name); if (!t) throw GONE; return t; };
const plain = ({ pages: _, kept: __, ...t }: Mine): Tool => t;
/** The same rules for a name as `safe` in make/files.rs. */
const safe = (n: string) => n.replace(/[<>:"/\\|?*\s]+/g, " ").trim().slice(0, 60).replace(/^[._ ]+|[. ]+$/g, "") || "Tool";
const free = (n: string) => { const has = (x: string) => tools.some((t) => t.name.toLowerCase() === x.toLowerCase()); if (!has(n)) return n; for (let i = 2; ; i++) if (!has(`${n} ${i}`)) return `${n} ${i}`; };
const sort = () => tools.sort((a, b) => b.used.localeCompare(a.used));

let job: Job | null = null, ids = 0, stop = false, seen: ((l: { points: string[]; bad: string[] } | null) => void) | null = null;
const tell = (more: Partial<Job>) => { job = { ...job!, ...more }; getCurrentWindow().emit("make", job); };
const done = (problem = "") => tell({ step: "done", tail: "", problem });

async function write(html: string, step: "writing" | "repairing", long: boolean) {
  tell({ step, letters: 0, tail: "", more: 0 });
  await wait(store?.getItem("mock.slow") ? 1500 : 500);
  const all = html.length * (long ? 3 : 1);
  for (let i = 0; i <= 14; i++) {
    if (stop) throw "Stopped.";
    const n = Math.floor((html.length * i) / 14);
    tell({ letters: Math.floor((all * i) / 14), more: long && i > 7 ? 1 : 0, tail: html.slice(Math.max(0, n - 900), n), ...(step === "writing" && i > 1 && { title: /<title>(.*?)</.exec(html)?.[1] ?? "" }) });
    await wait(store?.getItem("mock.fast") ? 5 : 110);
  }
}

async function make(tool: string, wish: string, cost: (d: number) => void) {
  try {
    if (/slow/i.test(wish)) { while (!stop) await wait(50); throw "Stopped."; }
    const wrong = /never/i.test(wish) ? 3 : /broken/i.test(wish) ? 1 : 0;
    const old = tool ? of(tool) : null, bigger = /big/i.test(wish) ? 132 : 88;
    const good = /bill|split/i.test(wish) ? bill : /loop/i.test(wish) ? loops : old && !old.name.startsWith("Tea") ? old.pages[old.version] : timer(bigger);
    const at = (n: number) => (n < wrong ? good.replace("</main>", "</main><script>setTimeout(() => missing.start())</script>") : good);
    await write(at(0), "writing", /long/i.test(wish));
    if (/refuse/i.test(wish)) throw "Claude made no tool. It said: I need to know more. Which tea do you drink?";
    const title = /<title>(.*?)</.exec(good)![1], said = old ? "It is changed as you asked." : /content="([^"]*)"><?/.exec(good.slice(good.indexOf("description")))![1];
    const t: Mine = old ?? { name: free(safe(title)), version: 0, dollars: 0, used: "", versions: [], pages: {}, kept: "" };
    if (!old) tools.push(t);
    const n = Math.max(0, ...t.versions.map((x) => x.n)) + 1;
    t.versions = [...t.versions, v(n, t.version, wish, said, [])];
    Object.assign(t, { version: n, used: `${day(0)} ${new Date().toTimeString().slice(0, 5)}`, dollars: t.dollars + 0.14 });
    cost(0.14);
    t.pages[n] = at(0);
    sort();
    for (let look = 1; ; look++) {
      const got = new Promise<{ points: string[]; bad: string[] } | null>((r) => (seen = r));
      tell({ step: "looking", tail: "", tool: t.name, title, version: n, said, look, dollars: 0.14 });
      const l = await Promise.race([got, wait(60_000).then(() => null)]);
      if (stop) throw "Stopped.";
      if (!l) throw "It is made, but the look at it did not end. Try it yourself.";
      t.versions = t.versions.map((x) => (x.n === n ? { ...x, ...l } : x));
      tell(l);
      if (!l.bad.length || look > 2) break;
      await write(at(look), "repairing", false);
      t.pages[n] = at(look);
      tell({ points: [], bad: [] });
    }
    done();
  } catch (e) { done(String(e)); }
}

export const makes = (needKey: () => unknown, keep: (file: string, from: string, back: () => void) => string, settings: () => A, cost: (d: number) => void): Record<string, (a: A) => unknown> => ({
  make_list: () => { if (how === "broken") throw "The folder is held by another program."; return tools.map(plain); },
  make_job: () => job,
  make_send: (a) => {
    const wish = String(a.wish).trim();
    if (!wish) throw "Say what it should be.";
    needKey();
    if (how === "old") throw "A tool needs WebView2 152 or newer to be locked in, and this is 149.0.1. Windows brings it up to date by itself. Restart the laptop and try again.";
    if (a.tool) of(a.tool);
    if (job && job.step !== "done") throw "A tool is being made right now. Stop it first, or wait until it is done.";
    stop = false;
    const now: Job = { id: ++ids, tool: a.tool ?? "", title: "", wish, step: "writing", letters: 0, tail: "", more: 0, version: 0, said: "", look: 0, points: [], bad: [], problem: "", dollars: 0 };
    job = now;
    make(a.tool ?? "", wish, cost);
    return now;
  },
  make_stop: () => { stop = true; seen?.(null); },
  make_looked: (a) => { const j = job; if (j && j.id === a.id && j.look === a.look && j.step === "looking") seen?.({ points: a.points, bad: a.bad }); },
  make_show: async (a) => {
    const t = of(a.name);
    if (!a.probe) t.used = `${day(0)} ${new Date().toTimeString().slice(0, 5)}`;
    return (await fetch("/__tool", { method: "POST", body: JSON.stringify({ html: t.pages[t.version], probe: a.probe }) })).text();
  },
  make_kept: (a) => { if (localStorage.getItem("mock.kept") === "held") throw "Could not read kept.json: another program uses the file."; const t = of(a.name); return { text: t.kept, since: t.at ?? 0, odd: false }; },
  make_keep: (a) => { const t = of(a.name); if (a.since !== (t.at ?? 0)) throw "Changed on disk. Reload to see it."; t.kept = a.text; return (t.at = (t.at ?? 0) + 1); },
  make_step: (a) => { const t = of(a.name); if (!t.pages[a.to]) throw "That version is not there any more."; t.version = a.to; return plain(t); },
  make_rename: (a) => {
    const t = of(a.name), to = safe(a.to);
    if (to.toLowerCase() !== t.name.toLowerCase() && tools.some((x) => x.name.toLowerCase() === to.toLowerCase())) throw `There is a tool "${to}" already. Choose another name.`;
    return (t.name = to);
  },
  make_copy: (a) => { const t = of(a.name), name = free(t.name); tools.push({ ...structuredClone(t), name, dollars: 0, used: `${day(0)} 23:59` }); sort(); return name; },
  make_remove: (a) => { const t = of(a.name); tools = tools.filter((x) => x !== t); return keep(t.name, "01_Personal/Life OS/tools", () => { tools.push(t); sort(); }); },
  // localStorage "mock.apps2": "none" has neither app, "one" has Claude alone.
  make_apps: () => { const a = store?.getItem("mock.apps2"); return { claude: a !== "none", opencode: !a, folders: settings().make_folders ?? [] }; },
  ...terminal(),
  // localStorage "mock.pick" is the folder he picks next, "" closes the picker.
  make_folder_pick: () => {
    const next = store?.getItem("mock.pick"), n = (settings().make_folders ?? []).length, f = next ?? ["C:\\Users\\sample\\code", "D:\\Work\\web pages", "D:\\Old\\code", "C:\\Users\\sample\\OneDrive"][Math.min(n, 3)];
    if (/OneDrive$/.test(f)) throw "OneDrive can't be used, because your Life OS files are inside it. Pick one folder in it that holds only the work, or make a new one.";
    return f || null;
  },
  make_open: async (a) => { await wait(200); if (!(settings().make_folders ?? []).includes(a.folder)) throw "Choose that folder in Jarvis, Settings first."; if (a.words.length > 1800) throw `These words are too long to hand over to ${a.app === "claude" ? "Claude" : "OpenCode"}. Copy them, open it with an empty box and paste them there.`; },
});
