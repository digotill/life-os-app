<!-- The comic reader, over the whole window: one page at a time, or a webtoon as one long strip (Strip.svelte), kept for each series.
     The page is as large as the window, and the bars over it go without the mouse (bars.svelte.ts). On a phone they stand beside it. A chapter is a .cbz (read in place with ranged fetches) or a folder of images. -->
<script lang="ts">
  import { flushSync, onDestroy, untrack } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import { chapterPages, url, type Entry } from "./library";
  import { prog } from "./progress.svelte";
  import { startPage } from "./lib-logic";
  import { extract, mimeOf, openZip, pageEntries, type Reader } from "./zip";
  import { portal } from "./portal";
  import { dialog, stands } from "./dialog";
  import { comesOut, goesIn } from "./case";
  import { Bars } from "./bars.svelte";
  import { swipeView } from "./swipeview";
  import Strip from "./Strip.svelte";
  import { isTall, kept } from "./strip-logic";
  import { onBack } from "$lib/ui/back";
  import { onPhone } from "$lib/phone";
  import { tintOf, schemeOf } from "./tints.svelte";
  import { fade } from "svelte/transition";
  import { leaves } from "$lib/shell/keep.svelte";

  let { title, chapters, start = 0, onclose }: { title: string; chapters: Entry[]; start?: number; onclose: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let i = $state(start);
  let page = $state(0);
  let count = $state(0);
  let src = $state("");
  let err = $state("");
  const cur = $derived(chapters[i]);
  const thin = new MediaQuery("max-width: 720px"); // of the window: it never stands in a half
  const hand = onPhone(), bars = new Bars(() => hand || !!err);
  const tint = $derived(tintOf(title)); // the ground around the page takes its cover's colours

  // A series with tall pages opens as a strip by itself. The button changes it, and the series keeps that.
  const KEY = "reader.strip";
  // svelte-ignore state_referenced_locally
  let way = $state<boolean | undefined>(kept(localStorage.getItem(KEY))[title]);
  let roll = $state<Strip>();
  function setWay(strip: boolean) {
    way = strip;
    localStorage.setItem(KEY, JSON.stringify({ ...kept(localStorage.getItem(KEY)), [title]: strip }));
    if (!strip && count) show();
  }

  let token = 0; // a newer chapter or page wins over an older load
  let get: (n: number) => Promise<string> = async () => "";
  const pending = new Map<number, Promise<HTMLImageElement>>(); // pages that are read and drawn ahead, with their picture
  let timer: ReturnType<typeof setTimeout> | undefined, rest: ReturnType<typeof setTimeout> | undefined;
  let fromEnd = false; // the next chapter to open shows its last page: he came back into it
  let over = $state(false), gone: ReturnType<typeof setTimeout> | undefined; // he pressed on past the very last page

  const ranged = (u: string): Reader => async (a, b) => {
    if (b <= a) return new Uint8Array();
    const r = await fetch(u, { headers: { Range: `bytes=${a}-${b - 1}` } });
    if (!r.ok) throw new Error(`Could not read the file (${r.status})`);
    const buf = new Uint8Array(await r.arrayBuffer());
    return r.status === 206 ? buf : buf.subarray(a, b); // a server without ranges sends the whole file
  };
  const forget = (keep?: (n: number) => boolean) => {
    for (const [n, p] of pending) if (!keep?.(n)) { p.then((i) => URL.revokeObjectURL(i.src), () => {}); pending.delete(n); }
  };

  async function open(c: Entry) {
    const t = ++token, last = fromEnd;
    fromEnd = over = false;
    clearTimeout(rest);
    err = ""; src = ""; count = 0; page = 0;
    forget();
    try {
      if (c.kind === "dir") {
        const pages = await chapterPages(c.path);
        if (!pages.length) throw new Error("There are no pages in this folder.");
        get = async (n) => url(pages[n]);
        count = pages.length;
      } else if (c.kind === "cbz") {
        const read = ranged(url(c.path));
        const pages = pageEntries(await openZip(c.size, read));
        if (!pages.length) throw new Error("There are no pages in this file.");
        get = async (n) => URL.createObjectURL(new Blob([(await extract(pages[n], read)) as BlobPart], { type: mimeOf(pages[n].name) }));
        count = pages.length;
      } else throw new Error("CBR files are not supported. Convert this one to CBZ.");
      if (t === token) turn(last ? count - 1 : startPage(prog.map[c.rel], count), false);
    } catch (e) { if (t === token) err = says(e); }
  }
  $effect(() => { const c = cur; untrack(() => open(c)); });
  const says = (e: unknown) => String(e).replace(/^\w*Error: /, "");

  /** A page as a picture that is ready to show. One that failed is tried again when he comes back to it. */
  function load(n: number) {
    let p = pending.get(n);
    if (!p) {
      p = get(n).then(async (u) => { const i = new Image(); i.src = u; await i.decode().catch((e) => { URL.revokeObjectURL(u); throw e; }); return i; });
      pending.set(n, p);
      p.catch(() => { if (pending.get(n) === p) pending.delete(n); });
    }
    return p;
  }
  /** `fast`: a held key. Only the number runs on, and the page he stops at is read. */
  function turn(n: number, save = true, fast = false) {
    page = Math.min(Math.max(n, 0), count - 1);
    over = false;
    if (save) { clearTimeout(timer); timer = setTimeout(flush, 500); }
    clearTimeout(rest);
    if (fast && !pending.has(page)) rest = setTimeout(show, 80); else show();
  }
  async function show() {
    if (way) return; // the strip loads its own
    const [t, at] = [token, page], here = () => t === token && at === page;
    try {
      const i = await load(at);
      if (!here()) return;
      if (way === undefined && isTall(i.naturalWidth, i.naturalHeight)) return setWay(true);
      src = i.src; err = "";
    } catch { if (here()) { src = ""; err = "This page could not be shown. Turn to go on."; } }
    if (!here()) return;
    for (const k of [at + 1, at + 2, at - 1]) if (k >= 0 && k < count) load(k).catch(() => {});
    forget((k) => Math.abs(k - at) <= 4);
  }
  /** Saves the page now; the last page marks the chapter read, and a read chapter stays read. */
  function flush() {
    clearTimeout(timer);
    if (!cur || !count) return;
    const was = prog.map[cur.rel], done = page + 1 >= count || !!was?.done;
    if (was?.pos !== page + 1 || was.done !== done || Object.keys(prog.map).at(-1) !== cur.rel) prog.set(cur.rel, page + 1, done); // closing asks twice
  }
  function chapter(n: number) {
    if (n < 0 || n >= chapters.length) return;
    flush();
    count = page = 0; err = ""; // from this moment on, so the next key does not count for the chapter he leaves
    i = n;
  }
  /** The page in front of him in the strip. */
  function rolled(n: number) { page = n; clearTimeout(timer); timer = setTimeout(flush, 500); forget((k) => Math.abs(k - n) <= 4); }
  const opening = () => !count && !err; // a second quick press while a chapter opens would skip that chapter
  function next(fast = false) {
    if (opening()) return;
    if (page + 1 < count) return turn(page + 1, true, fast);
    if (fast) return; // a held key stops at the end of a chapter
    if (i + 1 < chapters.length) return chapter(i + 1);
    if (!count) return;
    flush();
    over = true;
    clearTimeout(gone);
    gone = setTimeout(() => (over = false), 2600);
  }
  function prev(fast = false) {
    if (opening()) return;
    if (page > 0) return turn(page - 1, true, fast);
    if (!fast && i > 0) { fromEnd = true; chapter(i - 1); }
  }
  let all = $state<HTMLElement>();
  const close = () => { flush(); flushSync(); goesIn(all); onclose(); };
  onDestroy(() => { flush(); clearTimeout(rest); clearTimeout(gone); token++; forget(); });
  leaves(flush);
  $effect(() => onBack(close));

  function onkey(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const k = e.key;
    if (k === " " && e.target instanceof HTMLButtonElement && e.target.tabIndex >= 0) return; // Space on a button he tabbed to presses it
    if (way && roll && count) {
      const on = (by: number | "page", dir: 1 | -1) => () => { if (!roll!.move(by, dir, e.repeat) && dir > 0 && !e.repeat) chapter(i + 1); };
      const go = ({ " ": on(0.85, e.shiftKey ? -1 : 1), PageDown: on(0.85, 1), PageUp: on(0.85, -1), ArrowDown: on(0.15, 1), ArrowUp: on(0.15, -1), ArrowRight: on("page", 1), ArrowLeft: on("page", -1), Home: () => roll!.jump(false), End: () => roll!.jump(true) } as Record<string, () => void>)[k];
      if (go) { e.preventDefault(); return go(); }
    }
    const go = k === " " ? (e.shiftKey ? prev : next) : ({ ArrowRight: next, ArrowDown: next, PageDown: next, ArrowLeft: prev, ArrowUp: prev, PageUp: prev, Home: () => count && turn(0), End: () => count && turn(count - 1), "]": () => e.repeat || chapter(i + 1), "[": () => e.repeat || chapter(i - 1), Escape: close } as Record<string, (fast?: boolean) => unknown>)[k];
    if (go) { e.preventDefault(); go(e.repeat); }
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="reader" bind:this={all} class:tinted={!!tint} class:hand class:calm={bars.calm} data-scheme={schemeOf(tint)} style={tint} use:portal use:stands use:comesOut={".stage"} use:dialog onpointermove={bars.move} onpointerdown={(e) => e.pointerType !== "mouse" && bars.wake()} onfocusin={bars.wake} use:swipeView={{ key: `${i}:${page}`, can: (d) => (d > 0 ? page + 1 < count || i + 1 < chapters.length : page > 0 || i > 0), go: (d) => (d > 0 ? next() : prev()), close, zoom: true }} role="dialog" tabindex="-1" aria-modal="true" aria-label={`${title}, ${cur.name}`}>
  {#if tint}<div class="wash" transition:fade={{ duration: 240 }}></div>{/if}
  <header class="bar" bind:this={bars.head} data-tauri-drag-region="deep">
    <div class="ttl"><span class="name">{title}</span><span class="sub">{cur.sub ? `${cur.sub} · ` : ""}{cur.name}</span></div>
    <button class="x" aria-label="Close" onclick={close}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
  </header>
  <div class="stage">
    {#if err}<p class="msg" data-swipe role="alert">{err}</p>
    {:else if way && count}{#key i}<Strip bind:this={roll} {count} {page} {load} onpage={rolled} after={chapters[i + 1]?.name} onafter={() => chapter(i + 1)} />{/key}
    {:else if src}<img data-swipe {src} alt={`Page ${page + 1}`} draggable="false" />
    {:else}<p class="msg" data-swipe>Opening</p>{/if}
    {#if count && !way}
      <button class="half l" tabindex="-1" aria-label="Previous page" onclick={() => prev()}></button>
      <button class="half r" tabindex="-1" aria-label="Next page" onclick={() => next()}></button>
    {/if}
    {#if over}<p class="over float" role="status" transition:fade={{ duration: 160 }}>That was the last page.</p>{/if}
  </div>
  <div class="bar foot" bind:this={bars.foot}>
    <button class="btn sm" disabled={i === 0} aria-label="Previous chapter" onclick={() => chapter(i - 1)}>{thin.current ? "‹ Chapter" : "Previous chapter"}</button>
    <span class="count">{count ? `${thin.current ? "" : "Page "}${page + 1} of ${count}` : ""}</span>
    <button class="btn sm" aria-pressed={!!way} aria-label="Read {title} as one long strip" onclick={() => setWay(!way)}>{thin.current ? "Strip" : "Long strip"}</button>
    <button class="btn sm" disabled={i === chapters.length - 1} aria-label="Next chapter" onclick={() => chapter(i + 1)}>{thin.current ? "Chapter ›" : "Next chapter"}</button>
  </div>
</div>

<style>
  .reader { position: fixed; inset: 0; z-index: 50; display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr); background: var(--bg); box-shadow: var(--over) var(--bg); }
  .btn[aria-pressed="true"], .btn[aria-pressed="true"]:enabled:hover { background: var(--accent); color: var(--accent-ink); border-color: var(--accent); }
  .stage { position: relative; min-height: 0; display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr); place-items: center; } /* a definite cell, so 100% is the window */
  img { width: 100%; height: 100%; object-fit: contain; user-select: none; }
  .half { position: absolute; top: 0; bottom: 0; width: 50%; cursor: default; }
  .l { left: 0; } .r { right: 0; }
  .calm, .calm .half { cursor: none; }
  .msg { color: var(--ink-soft); }
  .over { position: absolute; z-index: 1; left: 50%; bottom: 72px; margin: 0; padding: 8px 18px; border-radius: 999px; transform: translateX(-50%); font-size: 15px; pointer-events: none; }

  /* The bars lie over the page, on its own paper. What is not a button of them lets a press through to the page. */
  .bar { position: absolute; z-index: 2; left: 0; right: 0; display: flex; align-items: center; gap: 8px; transition: opacity 200ms var(--ease-out); }
  .calm .bar { opacity: 0; pointer-events: none; }
  header { top: 0; padding: 10px 14px 32px 18px; background: linear-gradient(color-mix(in srgb, var(--bg) 94%, transparent) 55%, transparent); }
  .foot { bottom: 0; justify-content: center; gap: 12px; padding: 36px 14px 14px; background: linear-gradient(transparent, color-mix(in srgb, var(--bg) 94%, transparent) 45%); pointer-events: none; }
  .foot .btn { min-height: 34px; padding-inline: 16px; pointer-events: auto; }
  .calm .foot .btn { pointer-events: none; }
  .ttl { flex: 1; min-width: 0; display: flex; align-items: baseline; gap: 10px; }
  .name { font-size: 17px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sub, .count { font-size: 13px; color: var(--ink-soft); white-space: nowrap; font-variant-numeric: tabular-nums; }
  .count { min-width: 104px; text-align: center; }
  .x { flex: none; display: grid; place-items: center; width: 44px; height: 44px; border-radius: 50%; background: color-mix(in srgb, var(--card) 80%, transparent); }
  .x svg { width: 18px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: var(--card); } }
  @media (max-width: 720px) {
    .foot { gap: 8px; }
    .foot .btn { min-height: 44px; padding-inline: 12px; }
    .count { flex: none; min-width: 0; }
  }
  /* A finger has no hover: the bars stand above and below the page. Swipes turn the pages. */
  .hand { grid-template-rows: auto minmax(0, 1fr) auto; gap: 6px; height: 100dvh; padding: calc(4px + env(safe-area-inset-top)) 6px calc(8px + env(safe-area-inset-bottom)); }
  .hand .bar { position: static; padding: 0 8px; background: none; }
  .hand .over { bottom: 20px; }
</style>
