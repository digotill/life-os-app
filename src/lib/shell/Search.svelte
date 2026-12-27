<!-- Search (Ctrl+F or Ctrl+K): what the words can do ("add milk"), pages, every line of the user's own files, then the text written on a page.
     It opens in the middle of the window. A press on a hit opens its page: the list folds away and the bar waits at the lower edge, and the
     words are marked on the page until it closes. The keys, or a press on the bar, bring it back up with its list. -->
<script module lang="ts">
  type Doc = { href: string; where: string; lines: string[] };
  let read: Promise<Doc[]> | undefined; // the text of every page, read from the source the first time Search opens
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { goto } from "$app/navigation";
  import { from as comesFrom, pop } from "$lib/ui/pop";
  import { phone } from "$lib/phone";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import { nowAt } from "$lib/moved";
  import { AREAS, PAGES } from "$lib/nav";
  import { prefs } from "$lib/prefs.svelte";
  import { isOff } from "$lib/prefs-logic";
  import { offNow } from "$lib/media/review.svelte";
  import { fmtDate } from "$lib/fmt";
  import { addressOf, around, fold, pageText, readable, routesOf, split } from "$lib/search-text";
  import { Marks } from "./find";
  import { asked } from "$lib/mind/ask.svelte";
  import { everywhere } from "$lib/mind/find.svelte";
  import { startTutorial } from "$lib/tutorial/tutorial.svelte";
  import { focus as clock } from "$lib/focus.svelte";
  import { undo } from "$lib/undo.svelte";
  import type { Item as Line } from "$lib/plan";
  import { acts, needs, said, type Act, type Known } from "./do-logic";

  /** `kept`: the page the bar came along to with a hit, "" before the first one. */
  let { onclose, button, kept = $bindable("") }: { onclose: () => void; button: () => Element | undefined; kept?: string } = $props();

  type Item = { href: string; label: string; where: string; file?: string; route?: string; text?: boolean; ask?: boolean; start?: boolean; act?: Act<Line> };
  type Data = { file: string; line: number; text: string; route: string };

  const off = (href: string) => isOff(AREAS, offNow(), href);
  let q = $state(everywhere.words); // what a page asked to look for, once
  everywhere.words = "";
  let at = $state(0);
  // The first frame holds the lines in view, the next one all of them: it opens as fast with icons as without.
  let whole = $state(false);
  $effect(() => { let f = requestAnimationFrame(() => (f = requestAnimationFrame(() => (whole = true)))); return () => cancelAnimationFrame(f); });
  let docs = $state.raw<Doc[]>([]);
  let data = $state.raw<Data[]>([]);
  let answered = $state(""); // the words `data` is for: until then it holds the lines of the words before, those that still fit
  let pressed = false; // Enter came before the answer

  const files = import.meta.glob(["/src/routes/**/+page.svelte", "/src/lib/settings/{Capture,PcParts,PillSays}.svelte"], { query: "?raw", import: "default" }) as Record<string, () => Promise<string>>;
  const nameOf = (href: string) => PAGES.find((p) => p.href === href)?.label ?? href;
  $effect(() => {
    read ??= Promise.all(Object.entries(files).map(async ([f, load]) => {
      const lines = pageText(await load());
      return routesOf(f).map((href) => ({ href, where: nameOf(href), lines }));
    })).then((d) => d.flat());
    read.then((d) => (docs = d), () => (read = undefined));
  });

  let timer: ReturnType<typeof setTimeout>;
  let ask = 0;
  $effect(() => {
    const s = q.trim();
    clearTimeout(timer);
    pressed = false;
    if (!s) { data = []; answered = ""; return; }
    const n = ++ask;
    const take = (r: Data[]) => {
      if (n !== ask) return;
      data = r;
      answered = s;
      if (pressed) enter();
    };
    timer = setTimeout(() => { invoke<Data[]>("search_data", { query: s }).then(take, () => take([])); }, 120);
    return () => clearTimeout(timer);
  });

  // "add milk", "start 25 minutes", "tick read": what they can do stands above the pages. do.ts loads with the first of them.
  const verb = $derived(said(q));
  let known = $state.raw<Known<Line> | null>(null), reading = false;
  let busy = $state(false), problem = $state("");
  const waits = $derived(needs(verb) && !known && !problem);
  $effect(() => {
    if (!waits || reading) return;
    reading = true;
    import("./do").then((d) => d.read()).then((k) => (known = k), (e) => (problem = `Life OS cannot read your lists. ${e}`)).then(() => { reading = false; if (pressed) enter(); });
  });
  const can = $derived(acts(verb, known, new Date(), clock.running, off));
  async function act(a: Act<Line>) {
    if (a.kind === "find") { q = a.words; return; }
    if (a.kind === "open") { onclose(); goto(a.href); return; }
    if (busy) return;
    busy = true; problem = "";
    try { await (await import("./do")).run(a); if (box) leave(); window.dispatchEvent(new Event("focus")); } // open pages read their file again
    catch (e) { problem = String(e); if (!box) undo.problem = `Not done: ${q.trim()}. ${e}`; } // the words stay in the field, or in the bar when Search is shut
    busy = false;
  }

  const hits = $derived.by((): Item[] => [...can.list.map((a) => ({ href: a.href, label: a.label, where: a.where, act: a })), ...found]);
  const found = $derived.by((): Item[] => {
    const words = q.trim(), s = fold(words), has = (l: string) => fold(l).includes(s);
    const pages: Item[] = PAGES.filter((p) => !off(p.href) && (!s || has(`${p.area} ${p.label}`)))
      .map((p) => ({ href: p.href, label: p.label, where: p.area && p.area !== p.label ? p.area : "Page" }));
    if (["start tutorial", "tutorial", "tour", "help", "guide"].some((w) => w.startsWith(s))) pages.push({ href: "", label: "Start tutorial", where: "Shows every page", start: true });
    if (!s) return pages;
    // search.rs finds the words in any order, with accents or without. Lines of the words before stay when they still fit.
    const fits = (l: string) => s.split(/\s+/).every((w) => fold(l).includes(w));
    const notes = data.filter((d) => !off(d.route) && (answered === words || fits(d.text))).map((d) => ({ href: addressOf(d.route, d.file, d.text), route: d.route, label: around(readable(d.text), words), where: "", file: d.file, text: true }));
    if (answered !== words) return [...pages, ...notes]; // what comes under the user's own lines waits for them
    const text = docs.filter((d) => !off(d.href)).flatMap((d) => d.lines.filter(has).map((l) => ({ href: d.href, label: around(l, words), where: d.where, text: true }))).slice(0, 30);
    const ask = off("/jarvis") ? [] : [{ href: "/jarvis", label: `Ask Jarvis: ${words}`, where: "Jarvis", ask: true }];
    return [...pages, ...notes, ...text, ...ask];
  });
  const matches = $derived(hits.filter((h) => h.text).length); // lines of text, not page names
  $effect(() => { q; at = can.ask ? -1 : 0; }); // two things fit: the keys have to pick one
  $effect(() => { q; problem = ""; });

  let far = false; // the list is scrolled: only then the first line can be out of view
  $effect(() => { hits; if (at || far) list?.querySelector(`#hit-${at}`)?.scrollIntoView({ block: "nearest" }); }); // the keys can go past the edge

  /** "Goals \u00b7 Run my first 10k": the page of a file, and its own name when the page has many. */
  function nameFor(file: string, route: string) {
    const [, , stem] = /^(.*)\/([^/]+)\.md$/i.exec(file) ?? [], page = PAGES.find((p) => p.href === nowAt(route.replace(/\/?\?.*/, "")))?.label;
    if (!page || (route === "/" && !/^(today\/|goals\.md$)/.test(file))) return file; // search.rs says "/" for a file it does not know
    if (!stem || file.startsWith("media/")) return page;
    return `${page} \u00b7 ${/^\d{4}-\d{2}-\d{2}$/.test(stem) ? fmtDate(new Date(`${stem}T12:00`), { day: "numeric", month: "short", year: "numeric" }) : stem}`;
  }
  const archived = (f: string) => /(^|\/)archive\//i.test(f);
  function open(h: Item | undefined) {
    if (!h) return;
    if (h.act) return void act(h.act);
    if (h.ask) asked.q = q.trim();
    if (h.start || h.ask || !q.trim()) { onclose(); return h.start ? startTutorial() : void goto(h.href && nowAt(h.href)); }
    const to = nowAt(h.href);
    kept = to.replace(/\/?([?#].*)?$/, "") || "/";
    folded = true;
    if (phone.current) (document.activeElement as HTMLElement | null)?.blur(); // the keyboard would cover the page
    goto(to, { keepFocus: !phone.current }).then(() => marks.set(q, true));
  }
  let folded = $state(false); // the list is out of the way of the page
  const marks = new Marks("find");
  $effect(() => () => marks.stop());
  $effect(() => { q; if (untrack(() => kept)) marks.set(q); }); // other words: other marks
  let box = $state<HTMLElement>();
  // From the middle to the lower edge and back up: one move of the whole bar.
  let top = 0, moved = false;
  $effect.pre(() => { folded; top = untrack(() => box)?.getBoundingClientRect().top ?? 0; });
  $effect(() => {
    folded;
    if (!moved) { moved = true; return; }
    const by = top - (box?.getBoundingClientRect().top ?? top);
    if (by) box?.animate([{ transform: `translateY(${by}px)` }, { transform: "none" }], { duration: 300, easing: "cubic-bezier(0.22, 1, 0.36, 1)" });
  });
  /** On the page again: the list goes, the bar stays. */
  const away = (e: PointerEvent) => { if (kept && !box?.contains(e.target as Node)) folded = true; };
  function key(e: KeyboardEvent) {
    if (folded && /^(Arrow|Page)(Up|Down)$/.test(e.key)) { folded = false; return e.preventDefault(); }
    const step = { ArrowDown: 1, ArrowUp: -1, PageDown: 8, PageUp: -8 }[e.key];
    if (step) at = Math.max(0, Math.min(at + step, hits.length - 1));
    else if (e.key !== "Enter") return;
    else enter();
    e.preventDefault();
  }
  function enter() {
    const h = hits[Math.max(at, 0)];
    pressed = waits || !(h || !q.trim() || answered === q.trim());
    if (pressed) return;
    if (can.ask && at < 0) at = 0;
    else open(h);
  }
  // Escape gives the keys back to what had them: a text half written on the page, or the Search button.
  const from = document.activeElement as HTMLElement | null;
  function back(e: KeyboardEvent) {
    if (e.key !== "Escape") return;
    e.preventDefault(); e.stopPropagation();
    leave();
  }
  function leave() {
    onclose();
    (from && from !== document.body ? from : document.querySelector<HTMLElement>(".search-btn"))?.focus({ preventScroll: true });
  }
  const focus = (el: HTMLElement) => el.focus();
  let list = $state<HTMLElement>();
</script>

<svelte:window onpointerdown={away} />

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="search palette float" class:folded role="dialog" aria-label="Search" tabindex="-1" onkeydown={back} bind:this={box} transition:comesFrom={button}>
  <div class="box-line">
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10.5 4a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13M15.5 15.5L20 20" /></svg>
    <input use:focus bind:value={q} onkeydown={key} oninput={() => (folded = false)} onpointerdown={() => (folded = false)} readonly={busy} placeholder={phone.current ? "Search, or \u201cadd milk\u201d" : "Search, or type \u201cadd milk\u201d"} aria-label="Search" role="combobox" aria-expanded={!folded} aria-controls="hits" aria-autocomplete="list" aria-activedescendant={hits[at] ? `hit-${at}` : undefined} />
    {#if q.trim() && (matches || !can.list.length)}<span class="count" aria-live="polite">{matches} {matches === 1 ? "match" : "matches"}</span>{/if}
    <button class="shut" aria-label="Close search" onclick={onclose}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg></button>
  </div>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  {#if !folded}<ul id="hits" class="scrolls whole" role="listbox" aria-label="Found" bind:this={list} onscroll={() => (far = true)} in:pop>
    {#each whole ? hits : hits.slice(0, 10) as h, i (i)}
      {#if h.file && h.file !== hits[i - 1]?.file}
        <li class="group" role="presentation">{nameFor(h.file, h.route!)}{#if archived(h.file)}<span>put away</span>{/if}</li>
      {:else if h.text && !h.file && (!i || hits[i - 1].file || !hits[i - 1].text)}
        <li class="group" role="presentation">Words on the pages</li>
      {:else if h.act && !i}
        <li class="group" role="presentation">{can.ask ? "Which one?" : "Enter does it"}</li>
      {:else if !h.act && !h.text && !h.ask && hits[i - 1]?.act}
        <li class="group" role="presentation">Found</li>
      {/if}
      <li role="option" id="hit-{i}" aria-selected={i === at}>
        <button tabindex="-1" class:on={i === at} data-file={h.file} onpointermove={() => (at = i)} onclick={() => open(h)}>
          <span class="label">{#if h.act?.kind === "find"}<svg class="glass" viewBox="0 0 24 24" aria-hidden="true"><path d="M10.5 4a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13M15.5 15.5L20 20" /></svg>{:else if !h.text}<TabIcon of={h.start ? "tutorial" : h.href} />{/if}{#each split(h.label, q) as p}{#if p.hit}<mark>{p.t}</mark>{:else}{p.t}{/if}{/each}</span>
          {#if h.where}<span class="where">{h.where}</span>{/if}
        </button>
      </li>
    {:else}
      {#if answered === q.trim()}<li class="none">Nothing matches "{q}".</li>{/if}
    {/each}
  </ul>{/if}
</div>

<style>
  .search.folded { top: auto; bottom: 24px; } /* on the page of a hit: out of the way, at the lower edge */
  .box-line { display: flex; align-items: center; gap: 12px; min-height: 60px; padding: 6px 12px 6px 20px; }
  .box-line svg { width: 20px; flex: none; fill: none; stroke: var(--ink-soft); stroke-width: 1.8; stroke-linecap: round; }
  input { flex: 1; min-width: 0; border: 0; background: none; font-size: 20px; outline: none; }
  input:focus-visible { outline: none; }
  ul { list-style: none; margin: 0; padding: 8px 14px 14px; --edge: 14px; max-height: var(--tall); overflow-y: auto; border-top: 1px solid var(--card-line); transform-origin: 50% -30px; }
  li button {
    width: 100%; display: flex; align-items: baseline; justify-content: space-between; gap: 12px;
    padding: 9px 12px; border-radius: 13px; font-size: 16.5px; text-align: left;
    transition: background-color 120ms var(--ease-out);
  }
  li button.on { background: var(--accent-tint); }
  .label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 700; }
  .glass { width: 16px; margin: 0 8px -3px 0; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .where { flex: none; font-size: 12.5px; color: var(--ink-soft); }
  .group { padding: 10px 12px 3px; font-size: 12.5px; color: var(--ink-soft); display: flex; gap: 8px; }
  .group span { padding: 0 6px; border-radius: 6px; background: var(--hover); }
  mark { background: var(--accent-tint); color: inherit; border-radius: 3px; box-shadow: 0 0 0 1px var(--accent-tint); }
  .problem { margin: 0; padding: 0 20px 14px; font-size: 14px; color: var(--bad); }
  .count { flex: none; font-size: 12.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .none { padding: 10px 12px; color: var(--ink-soft); }
  .shut { flex: none; display: grid; place-items: center; width: 32px; height: 32px; border-radius: 999px; color: var(--ink-soft); }
  .shut svg { width: 16px; stroke: currentColor; }
  @media (hover: hover) and (pointer: fine) { .shut:hover { background: var(--hover); } }
  /* Phone size: at the top of the window, so the keyboard does not cover it. */
  @media (max-width: 720px) {
    .search.folded { top: var(--top); bottom: auto; }
    .box-line { min-height: 52px; padding: 4px 12px 4px 16px; }
    input { font-size: 17px; }
    li button { min-height: 44px; align-items: center; }
    .shut { width: 44px; height: 44px; margin: -4px -8px -4px 0; }
  }
</style>
