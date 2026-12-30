// The door of a paired phone: the same `invoke` and `convertFileSrc` the window has, as requests to the
// laptop (src-tauri/src/link). No page knows. `window.isTauri` stays unset, so the shell shows no window buttons.
import { mount } from "svelte";
import Notice from "./Notice.svelte";
import { link, type Share } from "./link.svelte";
import { sure } from "./sure";
import { READS, WAITS, checked, keyOf, narrow, enqueue, rebase, patch, describe, type Args, type Change, type Read } from "./queue";

const ANSWERS = "life-answers", SHARED = "life-shared";
const QUEUE = "life.queue", LOST = "life.lost", AT = "life.at";
/** After this long without the laptop the phone lets go of what it kept. Changes that wait stay. */
const KEEP_MS = 14 * 24 * 3600_000;
const JSON_HEAD = { "Content-Type": "application/json" };
const AWAY = "The laptop is away. This can be done when it is back.";
type Reply = { ok?: unknown; err?: string; changed?: boolean };
type Kept = { key: string; read: Read; value: unknown };

// Answered here: the laptop keeps these to itself, and the pages ask for them on their own.
const HERE: Record<string, unknown> = {
  window_glass: false, tasks_waiting: 0, dictation_recording: false, private_state: { has_pin: true, open: false, lock: "off", left: 0, why: "" }, private_lock: null,
  spell_other: [], foryou_playing: null, phone_info: { exists: false, waiting: 0, filed: [] }, tasks_admin_info: { set: false, current: false }, pill_over: null,
  pet_state: null, pet_do: null,
  convert_status: { busy: false, current: "", pct: 0, queued: [], failed: [], done: [] },
  yt_status: { busy: false, current: "", title: "", pct: 0, speed: "", eta: "", queued: [], failed: [], done: [] },
  yt_check: "", capture_last: 0, pill_say: false, pill_unsay: null, pill_said: [], health_check: [], backup_info: { dir: "", last: null },
  music_now: [], music_now_stop: null,
};
const ACCEPT: Record<string, string> = { photos: "image/*,video/*", clips: "video/*", shots: "image/*" };

const load = <T>(k: string, none: T): T => { try { return JSON.parse(localStorage.getItem(k) ?? "") as T; } catch { return none; } };
const store = (k: string, v: unknown) => localStorage.setItem(k, JSON.stringify(v));
const waiting = () => load<Change[]>(QUEUE, []);
function show() {
  link.waiting = waiting().length;
  link.lost = load<Change[]>(LOST, []).map((c) => ({ id: c.id, text: describe(c), why: c.why ?? "" }));
}
function lose(c: Change, why: string) { store(LOST, [...load<Change[]>(LOST, []), { ...c, why }]); show(); }
export function forget(id: string) { store(LOST, load<Change[]>(LOST, []).filter((c) => c.id !== id)); show(); }

/** Changes go one at a time, in the order they were made. */
let last: Promise<unknown> = Promise.resolve();
function one<T>(job: () => Promise<T>): Promise<T> {
  const run = last.then(job);
  last = run.catch(() => {});
  return run;
}

async function wipe(): Promise<never> {
  localStorage.clear();
  sessionStorage.clear();
  for (const k of await caches.keys()) await caches.delete(k);
  for (const r of (await navigator.serviceWorker?.getRegistrations()) ?? []) await r.unregister();
  location.replace("/");
  return new Promise(() => {}); // the page is leaving
}

let probing: Promise<boolean> | null = null;
/** Is the laptop there? A removed phone learns it here. */
function probe(): Promise<boolean> {
  return (probing ??= (async () => {
    try {
      const res = await fetch("/who", { cache: "no-store", signal: AbortSignal.timeout(4000) });
      if (!res.ok) return false;
      const who = await res.json();
      if (who.removed) await wipe();
      else if (!who.paired) location.replace("/");
      return true;
    } catch { return false; } finally { probing = null; }
  })());
}

/** null: the laptop did not answer. Every request here is safe to send twice, so a dropped one is sent once more. */
async function send(path: string, body: BodyInit, headers: Record<string, string> = {}, again = true): Promise<Reply | null> {
  if (!navigator.onLine) return null;
  const retry = async () => (again && (await probe()) ? send(path, body, headers, false) : null);
  const stop = new AbortController();
  // A slow answer is fine, a scan takes a while. A laptop that answers nothing at all is not waited for.
  const slow = setInterval(() => probe().then((here) => here || stop.abort()), 3000);
  try {
    const res = await fetch(path, { method: "POST", headers: { "X-LifeOS": "1", ...headers }, body, signal: stop.signal });
    if (res.status === 401) { await probe(); return null; }
    if (res.status >= 502) return retry();
    return res.ok ? await res.json() : { err: await res.text() };
  } catch { return retry(); } finally { clearInterval(slow); }
}

const typing = () => !!document.activeElement?.closest("input, textarea, [contenteditable='true'], .cm-editor");
let later = false;
/** Pages read again on focus. Not while a field is being written in. */
function reload() {
  if (!typing()) { window.dispatchEvent(new Event("focus")); return; }
  if (later) return;
  later = true;
  document.addEventListener("focusout", () => setTimeout(() => { later = false; reload(); }, 300), { once: true });
}

function setAway(away: boolean) {
  if (!away) { link.at = Date.now(); store(AT, link.at); }
  if (link.away === away) return;
  link.away = away;
  if (!away) one(flush).then(reload);
}

// ---- The kept answers ----

const seen = new Map<string, unknown>();
const place = (key: string) => `/kept/${encodeURIComponent(key)}`;
async function keep(read: Read, value: unknown) {
  const key = keyOf(read.cmd, read.args);
  seen.set(key, value);
  await (await caches.open(ANSWERS)).put(place(key), new Response(JSON.stringify({ key, read, value } satisfies Kept)));
}
async function kept(key: string): Promise<Kept | undefined> {
  return (await (await caches.open(ANSWERS)).match(place(key)))?.json();
}
/** A change that waits shows in the answers it touches. */
async function patchKept(c: Change) {
  const cache = await caches.open(ANSWERS);
  for (const req of await cache.keys()) {
    const k: Kept = await (await cache.match(req))!.json();
    const next = patch(c, k.read, k.value);
    if (next !== undefined) await keep(k.read, next);
  }
}
/** The answer as the laptop has it now, kept. */
async function fresh(read: Read): Promise<unknown> {
  const r = await send(`/api/${read.cmd}`, JSON.stringify({ args: read.cmd === "gym_sessions" ? {} : read.args }), JSON_HEAD);
  if (!r || r.err != null) return undefined;
  await keep(read, r.ok);
  return r.ok;
}

/** Lists of photos, clips, screenshots and albums can name one that is private by now, so at each start they go and are asked again. */
async function freshPhotos() {
  if (!(await probe())) return;
  const cache = await caches.open(ANSWERS);
  for (const req of await cache.keys()) {
    const { read }: Kept = await (await cache.match(req))!.json();
    if (!/^(photo|album|clips_)/.test(read.cmd)) continue;
    await cache.delete(req);
    if (read.cmd !== "photo_preview") await fresh(read);
  }
}

// ---- Reads and changes ----

async function read(cmd: string, args: Args) {
  const key = keyOf(cmd, args);
  if (!link.away && waiting().length) await one(flush); // send what waits first, so the answer has it
  if (!link.away) {
    const r = await send(`/api/${cmd}`, JSON.stringify({ args }), JSON_HEAD);
    if (r) {
      setAway(false);
      if (r.err != null) throw r.err;
      await keep({ cmd, args: cmd === "gym_sessions" ? {} : args }, r.ok);
      return r.ok;
    }
    setAway(true);
  } else probe().then((here) => here && setAway(false));
  const k = await kept(key);
  if (!k) throw "The laptop is away.";
  seen.set(key, k.value);
  return k.value;
}

async function flush() {
  let list = waiting();
  while (list.length) {
    const c = { ...list[0], sent: true };
    store(QUEUE, [c, ...list.slice(1)]);
    const r = await send(`/api/${c.cmd}`, JSON.stringify({ args: c.args, expect: c.expect }), { ...JSON_HEAD, "X-Once": c.id });
    if (!r) { setAway(true); break; }
    list = waiting().filter((x) => x.id !== c.id);
    if (r.err != null) lose(c, r.err);
    else if (c.expect) {
      const now = await fresh(c.expect);
      if (now !== undefined) list = rebase(list, c, now);
    }
    store(QUEUE, list);
    show();
  }
  show();
}

function write(cmd: string, args: Args) {
  return one(async () => {
    if (args.line === -1) throw "This is not on the laptop yet. Try when it is back.";
    const read = checked(cmd, args);
    const { was, ...rest } = args; // a page that sends what it was puts its change into what stands there now. `expect` is the check here
    if (read) args = rest;
    const had = read && keyOf(read.cmd, read.args);
    const expect = read && had && seen.has(had) ? { ...read, value: narrow(read, seen.get(had)) } : undefined;
    const change: Change = { id: crypto.randomUUID(), cmd, args, expect };
    if (waiting().length && !link.away) await flush();
    if (!link.away && !waiting().length) {
      const r = await send(`/api/${cmd}`, JSON.stringify({ args, expect }), { ...JSON_HEAD, "X-Once": change.id });
      if (r) {
        setAway(false);
        if (r.changed && was) { await fresh(read!); throw "Changed on disk. Reload to see it."; }
        // Changed on both: the phone's text is kept in the notice, the page shows the laptop's.
        if (r.changed) { lose(change, r.err!); await fresh(read!); reload(); }
        if (r.err != null) throw r.err;
        if (read) await fresh(read);
        return r.ok;
      }
      change.sent = true; // it may have arrived: the same id keeps it from being done twice
      setAway(true);
    }
    if (!WAITS.has(cmd) || (read && !expect)) throw AWAY;
    store(QUEUE, enqueue(waiting(), change));
    await patchKept(change);
    show();
    return null;
  });
}

/** Claude thinks for up to a minute and nothing is written: a change made meanwhile does not wait for it. */
async function ask(cmd: string, args: Args) {
  const r = await send(`/api/${cmd}`, JSON.stringify({ args }), { ...JSON_HEAD, "X-Once": crypto.randomUUID() });
  if (!r) throw AWAY;
  if (r.err != null) throw r.err;
  return r.ok;
}

// ---- Files from the phone ----

function pick(accept: string): Promise<File[]> {
  return new Promise((done) => {
    const input = Object.assign(document.createElement("input"), { type: "file", multiple: true, accept, hidden: true });
    const end = (files: File[]) => { input.remove(); done(files); };
    input.onchange = () => end([...(input.files ?? [])]);
    input.oncancel = () => end([]);
    document.body.append(input);
    input.click();
  });
}

async function must(path: string, body: BodyInit, headers: Record<string, string> = {}): Promise<any> {
  const r = await send(path, body, headers);
  if (!r) throw "The laptop went away. Add the rest when it is back.";
  if (r.err != null) throw r.err;
  return r.ok;
}

/** Sends each file in pieces. A piece that does not arrive is sent again, and so is the last word: the file may be there and only the answer lost. */
export async function add(files: File[], kind: string, game = "") {
  const total = { copied: 0, skipped: 0, into: "" };
  try {
    for (const [i, f] of files.entries()) {
      const say = (pct: number) => (link.progress = `Adding ${i + 1} of ${files.length} · ${pct}%`);
      say(0);
      const { id, piece } = await must("/upload/start", JSON.stringify({ kind, game, name: f.name, size: f.size, modified: f.lastModified }), JSON_HEAD);
      for (let at = 0; at < f.size; ) {
        at = (await sure(() => send(`/upload/${id}`, f.slice(at, at + piece), { "X-Offset": String(at) }))).got;
        say(Math.floor((at * 100) / f.size));
      }
      const done = await sure(() => send(`/upload/${id}/done`, ""));
      total.copied += done.copied;
      total.skipped += done.skipped;
      total.into = done.into;
    }
  } finally { link.progress = ""; }
  return total;
}

// ---- Shared from another app (sw.js stores it, Notice.svelte asks) ----

export async function nextShare() {
  const cache = await caches.open(SHARED);
  const meta = (await cache.keys()).find((r) => r.url.endsWith("/meta"));
  if (!meta) { link.share = null; return; }
  const base = meta.url.slice(0, -"/meta".length);
  const m = await (await cache.match(meta))!.json();
  const files: File[] = [];
  for (const [i, f] of (m.files as { name: string; modified: number }[]).entries()) {
    const blob = await (await cache.match(`${base}/${i}`))?.blob();
    if (blob) files.push(new File([blob], f.name, { type: blob.type, lastModified: f.modified }));
  }
  const text = [...new Set([m.title, m.text, m.url].filter(Boolean))].join(" ").replace(/\s+/g, " ").trim();
  link.share = { id: base, text, files };
}
export async function dropShare(share: Share) {
  const cache = await caches.open(SHARED);
  for (const r of await cache.keys()) if (r.url.startsWith(share.id + "/")) await cache.delete(r);
  await nextShare();
}

// ---- The stand-in for Tauri ----

let ids = 1;
type Heard = { event: string; id: number; payload: unknown };
const calls = new Map<number, (e: Heard) => void>(); // by the number transformCallback gave
const ears = new Map<number, { event: string; handler: number }>(); // by the number `listen` got
async function invoke(cmd: string, args: Args = {}): Promise<unknown> {
  if (cmd === "plugin:event|emit") return tell(args.event, args.payload);
  if (cmd.startsWith("plugin:")) return /\|is_(maximized|fullscreen)$/.test(cmd) ? false : cmd === "plugin:event|listen" ? hear(args) : null;
  if (cmd in HERE) return structuredClone(HERE[cmd]);
  if (cmd === "open_link") { // in the phone's own browser
    if (!/^https?:\/\//i.test(args.url)) throw "Only http and https links open";
    window.open(args.url, "_blank", "noopener");
    return null;
  }
  if (cmd === "music_open") { // a playlist: in its app on the phone, or in the browser there
    if (!/^(https:\/\/|spotify:)/i.test(args.url)) throw "Only https and spotify links open";
    window.open(args.url, "_blank", "noopener");
    return null;
  }
  if (/^(cover_|thumb_save)/.test(cmd)) throw "Only on the laptop."; // a page asks this once per game or film
  // The laptop's dictation pill, and which Claude answers: the second goes with each question, so it holds for this visit.
  if (cmd === "settings_set" && ["pill", "jarvis_model"].includes(args.key)) return { ...JSON.parse(localStorage.getItem("prefs") ?? "{}"), [args.key]: args.value }; // the whole file, as settings_set answers
  if (cmd === "media_add_files") {
    const accept = ACCEPT[args.kind];
    if (!accept) throw "Add films and shows on the laptop.";
    // Before any wait: the picker only opens straight from the tap.
    return pick(accept).then((files) => (files.length ? add(files, args.kind, args.game) : null));
  }
  if (/^jarvis_(now|plan)$/.test(cmd)) return ask(cmd, args);
  return READS.has(cmd) ? read(cmd, args) : write(cmd, args);
}

const tell = (name: string, payload: unknown) => { for (const [id, ear] of [...ears]) if (ear.event === name) calls.get(ear.handler)?.({ event: name, id, payload }); };
function hear({ event, handler }: Args) {
  ears.set(ids, { event, handler });
  return ids++;
}

function listen() {
  const events = new EventSource("/events");
  events.onmessage = (e) => {
    const { type, name, payload } = JSON.parse(e.data);
    if (type === "event") return tell(name, payload);
    if (type === "removed") { events.close(); wipe(); return; }
    setAway(false);
    if (type === "change") reload();
  };
  events.onerror = () => {
    const closed = events.readyState === EventSource.CLOSED; // else it tries again by itself
    probe().then((here) => here || setAway(true));
    if (closed) setTimeout(listen, 10_000);
  };
}

/** Android colours its status bar from this. */
function themeColor() {
  const colour = getComputedStyle(document.documentElement).getPropertyValue("--bg").trim();
  if (colour) document.querySelector("meta[name=theme-color]")?.setAttribute("content", colour);
}

export async function install() {
  const metadata = { currentWindow: { label: "main" }, currentWebview: { windowLabel: "main", label: "main" } };
  Object.assign(window, {
    __TAURI_INTERNALS__: { invoke, metadata, convertFileSrc: (path: string) => `/file/${encodeURIComponent(path)}`, transformCallback: (call: (e: Heard) => void) => (calls.set(ids, call), ids++), unregisterCallback: (id: number) => calls.delete(id) },
    __TAURI_EVENT_PLUGIN_INTERNALS__: { unregisterListener: (_: string, id: number) => { calls.delete(ears.get(id)?.handler ?? 0); ears.delete(id); } },
  });
  document.documentElement.dataset.web = "";
  link.at = load(AT, 0);
  link.away = !navigator.onLine;
  if (link.at && Date.now() - link.at > KEEP_MS) for (const k of [ANSWERS, "life-pics"]) await caches.delete(k);
  show();
  mount(Notice, { target: document.body, props: { add, dropShare, forget } });
  listen();
  window.addEventListener("online", () => probe().then((here) => setAway(!here)));
  window.addEventListener("offline", () => setAway(true));
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) probe().then((here) => { setAway(!here); if (here) one(flush); });
  });
  new MutationObserver(themeColor).observe(document.documentElement, { attributes: true });
  window.addEventListener("load", themeColor);
  // Keeps the app for when the laptop is away. Pages work without it.
  navigator.serviceWorker?.register("/sw.js").then(() => navigator.serviceWorker.ready).then((r) => r.active?.postMessage("fill")).catch(() => {});
  if (new URLSearchParams(location.search).get("shared") === "lost") link.note = "The share did not arrive. Share it once more.";
  if (location.search.startsWith("?shared=")) history.replaceState(history.state, "", "/");
  nextShare().catch(() => {});
  freshPhotos().catch(() => {});
}
