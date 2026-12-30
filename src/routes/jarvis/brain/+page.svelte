<!-- Second brain: a map of the notes that stand in Dropbox and of what Claude wrote down in OneDrive (brain.rs), and the memory files the user writes
     for Jarvis (brain/memory.rs). The notes are only read. The list at the left says the same as the map, and each folder says if Jarvis sees it.
     What is pressed opens over the right side of the map. -->
<script lang="ts">
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { isTauri } from "@tauri-apps/api/core";
  import { tick, untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { ask } from "$lib/ahead";
    import { fmtDate } from "$lib/fmt";
  import { inDialog } from "$lib/idle/dialogs";
  import AboutMe from "$lib/mind/AboutMe.svelte";
  import BrainMap from "$lib/mind/BrainMap.svelte";
  import MemoryFile from "$lib/mind/MemoryFile.svelte";
  import { ABOUT, blocks, inside, linksIn, nameOf, namesOf, OWN, under, type Page } from "$lib/mind/brain-logic";
  import { onPhone } from "$lib/phone";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { whenStill } from "$lib/motion";
  import { remember, sameOr } from "$lib/remember";
  import Switch from "$lib/settings/Switch.svelte";
  import { elementAt } from "$lib/shell/half-place";
  import { closes } from "$lib/shell/first.svelte";
  import { whileShown } from "$lib/shell/keep.svelte";
  import { onBack } from "$lib/ui/back";
  import { takeFocus } from "$lib/run";
  import { fly } from "svelte/transition";
  import Problem from "$lib/ui/Problem.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { binned } from "$lib/undo.svelte";

  type Brain = { places: [name: string, path: string][]; pages: Page[]; shut: string[] };
  type Line = { file: string; line: number; text: string };
  type Lines = { files: string[]; links: [number, number][] };
  const kept: { brain?: Brain | null; folder?: string; words?: string; links?: Lines | null } = remember("brain", () => ({ brain, folder, words, links }));
  let brain: Brain | null = $state.raw(kept.brain ?? null);
  let folder: string = $state(kept.folder ?? ""); // "" shows the places
  let words: string = $state(kept.words ?? "");
  let hits = $state.raw<Line[] | null>(null);
  let file = $state(""), text = $state<string | null>(null), line = $state("");
  let trail: string[] = $state([]); // the notes that led here, for Back
  let problem = $state("");
  let more = $state(1); // so many pages of a long list or a long note
  const STEP = 100;
  const fail = (e: unknown) => (problem = String(e));

  const load = () => (onPhone() ? undefined : ask<Brain>("brain_list").then((b) => { brain = brain ? sameOr(brain, b) : b; lines(); problem = ""; if (folder && !b.pages.some((p) => p.folder === folder || p.folder.startsWith(folder + "/"))) folder = ""; }, fail));
  $effect(() => { untrack(load); window.addEventListener("focus", load); return () => window.removeEventListener("focus", load); });

  /** The files whose name has the words come first, then the lines in the files. */
  const allNamed = $derived.by(() => { const w = words.trim().toLowerCase().split(/\s+/); return words.trim().length < 2 ? [] : (brain?.pages ?? []).filter((p) => w.every((x) => p.name.toLowerCase().includes(x))); });
  const named = $derived(allNamed.slice(0, 8));

  // ---- The map ----
  let links = $state.raw<Lines | null>(kept.links ?? null);
  /** Which note leads to which. All notes are read for it the first time, so it comes once the page stands. */
  function lines() { whenStill(() => void invoke<Lines>("brain_map").then((m) => { links = links ? sameOr(links, m) : m; }, () => { links ??= { files: [], links: [] }; })); }
  const pages = $derived(brain?.pages ?? []);
  const drawn = $derived(links ? linksIn(pages, links) : []);
  let map = $state<BrainMap>(), stage = $state<HTMLElement>(), panel = $state(0), wide = $state(0);
  const cover = $derived(file && wide > 760 ? panel + 12 : 0);
  const lit = $derived(words.trim().length > 1 ? new Set([...allNamed.map((p) => p.file), ...(hits ?? []).map((h) => h.file)]) : folder ? new Set(pages.filter((p) => p.folder === folder || p.folder.startsWith(folder + "/")).map((p) => p.file)) : null);
  $effect(() => { const f = folder; if (f) untrack(() => map?.show([...(lit ?? [])])); });
  /** The notes that lead to the open one, and those it leads to. */
  const beside = $derived.by(() => { const i = pages.findIndex((p) => p.file === file); return i < 0 ? [] : drawn.flatMap(([a, b]) => (a === i ? [pages[b]] : b === i ? [pages[a]] : [])); });

  // ---- The memory files ----
  const mine = $derived(pages.filter((p) => p.folder === OWN && p.file !== ABOUT).sort((a, b) => a.name.localeCompare(b.name)));
  const isMine = $derived(file.startsWith(OWN + "/") && file !== ABOUT);
  let memory = $state<MemoryFile>(), making = $state<string | null>(null), fresh = $state(""), over = $state(false), pick = $state<HTMLInputElement>();
  const path = (name: string) => `${OWN}/${name}.md`;
  async function made(name: string, text = "") {
    try { const got = await invoke<string>("memory_new", { name, text }); await load(); fresh = path(got); await read(path(got)); return true; } catch (e) { fail(e); return false; }
  }
  async function make(e: Event) { e.preventDefault(); const n = making?.trim(); if (!n) making = null; else if (await made(n)) making = null; }
  function said(names: string[], bad: string[]) { problem = bad.join(" "); if (names.length) return Promise.resolve(load()).then(() => read(path(names[0]))); }
  const dropped = (paths: string[]) => invoke<[string[], string[]]>("memory_take", { paths }).then(([n, b]) => said(n, b), fail);
  /** Chosen in the window of Windows: the page reads them itself. */
  async function chose(files: FileList | null) {
    const names: string[] = [], bad: string[] = [];
    for (const f of files ?? []) {
      if (!/\.(md|txt|markdown)$/i.test(f.name)) { bad.push(`${f.name} is no text file. A memory file is .md or .txt.`); continue; }
      if (f.size > 2 << 20) { bad.push(`${f.name} is too long for a memory file.`); continue; }
      try { names.push(await invoke<string>("memory_new", { name: f.name.replace(/\.\w+$/, ""), text: await f.text() })); } catch (e) { bad.push(String(e)); }
    }
    if (pick) pick.value = "";
    await said(names, bad);
  }
  whileShown(() => {
    if (!isTauri() || onPhone()) return;
    const here = (p: { x: number; y: number }) => !!elementAt(p.x / devicePixelRatio, p.y / devicePixelRatio)?.closest(".brain");
    const off = getCurrentWebview().onDragDropEvent(({ payload: p }) => {
      if (p.type === "leave") over = false;
      else if (p.type === "drop") { over = false; if (here(p.position) && p.paths.length) void dropped(p.paths); }
      else over = here(p.position);
    });
    return () => { over = false; off.then((f) => f(), () => {}); };
  });

  // The words are looked for when the typing rests. An answer for older words is dropped.
  $effect(() => {
    const w = words.trim();
    if (w.length < 2) { hits = null; return; }
    let old = false;
    const t = setTimeout(() => invoke<Line[]>("brain_find", { words: w }).then((h) => { if (!old) hits = h; }, (e) => { if (!old) fail(e); }), 220);
    return () => { old = true; clearTimeout(t); };
  });

  const list = $derived(inside(brain?.pages ?? [], folder));
  const crumbs = $derived(folder.split("/").map((name, i, all) => ({ name, path: all.slice(0, i + 1).join("/") })));
  const doc = $derived.by(() => { const b = blocks(text ?? ""); return b[0]?.kind === "h" && plain(b[0]).toLowerCase() === nameOf(file).replace(/\.\w+$/, "").toLowerCase() ? b.slice(1) : b; }); // its name stands above it already
  const day = (at: number) => fmtDate(new Date(at), { day: "numeric", month: "short", year: "numeric" });
  const files = (n: number) => `${n} ${n === 1 ? "file" : "files"}`;

  let reader = $state<HTMLElement>(), opened = $state(0), asked = 0; // `opened` counts, so a memory file begins anew each time
  async function read(f: string, find = "", back = false) {
    const turn = ++asked;
    if (f !== file && memory && !(await memory.flush())) return; // what was typed is not in its file yet: it stays open
    if (turn !== asked) return;
    if (!back && file && file !== f) trail.push(file);
    try {
      const t = f.startsWith(OWN + "/") ? "" : await invoke<string>("brain_read", { file: f }); // About me and a memory file read themselves
      if (turn !== asked) return;
      file = f; text = t; opened++; line = find; more = 1; problem = "";
      // The line that was found can stand far down.
      if (find) { const at = blocks(t).findIndex((b) => plain(b).includes(clean(find))); if (at > 3 * STEP) more = Math.ceil((at + 1) / (3 * STEP)); }
      await tick();
      (reader?.querySelector(".hit") ?? reader)?.scrollIntoView({ block: find ? "center" : "nearest" });
    } catch (e) { if (turn === asked) fail(e); }
  }
  const clean = (s: string) => s.replace(/^[\s#>*+-]+|\[\[|\]\]|\*\*/g, "").trim();
  const plain = (b: { parts: { t: string; to?: string }[] }) => b.parts.map((p) => p.t).join("");
  async function shut() { if (memory && !(await memory.flush())) return; asked++; file = ""; text = null; trail = []; more = 1; }
  const back = () => { const f = trail.pop(); if (f) void read(f, "", true); else void shut(); };
  /** [[Name]] leads to the note with that name, the one nearest to this first. */
  function follow(to: string) {
    const want = nameOf(to).toLowerCase().replace(/\.md$/, ""), all = (brain?.pages ?? []).filter((p) => p.name.toLowerCase() === want);
    const near = all.find((p) => p.folder === file.slice(0, file.lastIndexOf("/"))) ?? all.find((p) => p.file.toLowerCase().endsWith(`${to.toLowerCase().replace(/\.md$/, "")}.md`)) ?? all[0];
    if (near) void read(near.file); else problem = `There is no note with the name ${to}.`;
  }
  function into(f: string) { folder = f; more = 1; }
  closes(() => file || folder, () => { void shut(); folder = ""; });
  $effect(() => (file ? onBack(back) : undefined));

  const shutBy = $derived(folder && brain ? under(folder, brain.shut) : undefined);
  /** Jarvis sees this folder, or he does not. */
  const see = (on: boolean) => setPref("brainShut", on ? brain!.shut.filter((s) => s !== shutBy) : [...brain!.shut, folder]).then(load).catch(fail);
  async function add() {
    try { const f = await inDialog(invoke<string | null>("make_folder_pick")); if (f && !prefs.brainFolders.includes(f)) { await setPref("brainFolders", [...prefs.brainFolders, f]); await load(); } } catch (e) { fail(e); }
  }
  const take = (f: string) => setPref("brainFolders", prefs.brainFolders.filter((x) => x !== f)).then(load).catch(fail);
</script>

<header class="page-head">
  <div><h1 class="page-title rise">Second brain</h1></div>
</header>
<Problem text={problem} />

<div class="brain rise" class:drop={over} style="--d: 60ms">
  <div class="left nobar">
    <input class="field find" type="search" bind:value={words} placeholder="Look through all of it" aria-label="Look through your notes" />
    {#if !brain}{#if !problem}<Skeleton id="brain" lines={8} h={360} />{/if}
    {:else if words.trim().length > 1}
      <ul class="list">
        {#each named as p (p.file)}<li><button class="it" class:on={file === p.file} onclick={() => read(p.file)}><b>{p.name}</b><small>{p.folder}</small></button></li>{/each}
        {#each (hits ?? []).slice(0, more * STEP) as h (h.file + h.line)}<li><button class="it" onclick={() => read(h.file, h.text)}><span class="line">{clean(h.text)}</span><small>{h.file}</small></button></li>{/each}
      </ul>
      {#if hits && !hits.length && !named.length}<p class="soft">No note has all of these words.</p>{/if}
      {#if hits && hits.length > more * STEP}<button class="btn sm" onclick={() => more++}>Show more</button>{/if}
    {:else}
      {#if !folder}
        <section class="know">
          <h2>What Jarvis knows</h2>
          <ul class="list">
            <li><button class="it" class:on={file === ABOUT} onclick={() => read(ABOUT)}><b>About me</b></button></li>
            {#each mine as p (p.file)}<li><button class="it" class:on={file === p.file} onclick={() => read(p.file)}><b>{p.name}</b></button></li>{/each}
          </ul>
          {#if making !== null}
            <form onsubmit={make}><input class="field" bind:value={making} placeholder="What is it about?" aria-label="Name of the new memory file" use:takeFocus onkeydown={(e) => { if (e.key === "Escape") { e.stopPropagation(); making = null; } }} /><button class="btn sm pri" disabled={!making.trim()}>Make</button></form>
          {:else}<div class="acts"><button class="btn sm" onclick={() => (making = "")}>New memory file</button><button class="btn sm" onclick={() => pick?.click()}>Add files</button></div>{/if}
          <input type="file" accept=".md,.txt,.markdown" multiple hidden bind:this={pick} onchange={(e) => chose(e.currentTarget.files)} />
          {#if !mine.length}<p class="soft">Write a file for each thing Jarvis should know, or drop text files here.</p>{/if}
        </section>
        <section>
          <h2>Folders of notes</h2>
          {#if brain.places.length < 2}<p class="soft">No notes were found on this laptop. Choose the folder they are in.</p>{/if}
          <ul class="list">
            {#each brain.places.filter(([name]) => name !== OWN) as [name, path] (name)}
              <li class="place"><button class="it" onclick={() => into(name)}><b>{name}</b><small>{path.split("\\").slice(-2).join("\\")}, {files(pages.filter((p) => p.file.startsWith(name + "/")).length)}</small></button>
                {#if prefs.brainFolders.includes(path)}<button class="btn sm" aria-label="Remove {name}" onclick={() => take(path)}>Remove</button>{/if}</li>
            {/each}
          </ul>
          <button class="btn sm" onclick={add}>Add a folder</button>
          <p class="soft">Life OS only reads the notes, and never changes one. Jarvis gets the lines a question needs, and no line with a password or a key.</p>
        </section>
      {:else}
        <nav class="crumbs" aria-label="Folder"><button onclick={() => into("")}>All</button>{#each crumbs as c, i (c.path)}<span aria-hidden="true">/</span><button aria-current={i === crumbs.length - 1 ? "page" : undefined} onclick={() => into(c.path)}>{c.name}</button>{/each}</nav>
        {#if shutBy && shutBy.toLowerCase() !== folder.toLowerCase()}<p class="soft">Jarvis does not see this folder, as {nameOf(shutBy)} is off.</p>
        {:else}<div class="sees"><span>Jarvis sees this folder</span><Switch label="Jarvis sees {folder}" on={!shutBy} onchange={see} /></div>{/if}
        <ul class="list">
          {#each list.folders as f (f.path)}<li><button class="it" onclick={() => into(f.path)}><b>{f.name}</b><small>{files(f.n)}{#if under(f.path, brain.shut)}, not for Jarvis{/if}</small></button></li>{/each}
          {#each list.pages.slice(0, more * STEP) as p (p.file)}<li><button class="it" class:on={file === p.file} onclick={() => read(p.file)}><span>{p.name}</span><small>{day(p.at)}</small></button></li>{/each}
        </ul>
        {#if list.pages.length > more * STEP}<button class="btn sm" onclick={() => more++}>Show more</button>{/if}
      {/if}
    {/if}
  </div>

  <div class="card stage" bind:this={stage} bind:clientWidth={wide}>
    {#if brain && links}<BrainMap bind:this={map} {pages} links={drawn} {lit} chosen={file} {cover} onpick={(f) => read(f)} />{/if}
    <div class="zooms" role="group" aria-label="The map">
      <button aria-label="Closer" onclick={() => map?.zoom(1.4)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg></button>
      <button aria-label="Farther" onclick={() => map?.zoom(1 / 1.4)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 8h10" /></svg></button>
      <button aria-label="Show the whole map" onclick={() => map?.fit()}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 6V3h3M10 3h3v3M13 10v3h-3M6 13H3v-3" /></svg></button>
    </div>
    {#if over}<p class="here float">Drop your text files. Jarvis gets a copy.</p>{/if}
    {#if file && text !== null}
      <article class="float reader" bind:clientWidth={panel} aria-label={namesOf(file)} in:fly={{ x: 40, duration: 260 }} out:fly={{ x: 40, duration: 160 }}>
        <div class="tops">{#if trail.length}<button aria-label="Back to {namesOf(trail.at(-1)!)}" onclick={back}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3L5 8l5 5" /></svg></button>{/if}<button aria-label="Close {namesOf(file)}" onclick={shut}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button></div>
        {#if isMine}
          {#key opened}<MemoryFile bind:this={memory} name={namesOf(file)} fresh={fresh === file} onname={(to) => { file = path(to); void load(); }} ongone={(key) => { const was = namesOf(file); memory = undefined; void shut().then(load); binned(was)(key); }} ontext={() => void load()} />{/key}
        {:else}
          <div class="words scrolls" bind:this={reader}>
            {#if file === ABOUT}<AboutMe />
            {:else}
              <header><h2>{namesOf(file)}</h2><small>{file}</small></header>
              {#each doc.slice(0, more * 3 * STEP) as b, i (i)}
                <svelte:element this={b.kind === "h" ? "h3" : b.kind === "code" ? "pre" : "p"} class={b.kind} class:big={b.kind === "h" && b.n < 3} class:hit={!!line && plain(b).includes(clean(line))} style:--in={b.n}>
                  {#each b.parts as p, j (j)}{#if p.to}<button class="link" onclick={() => follow(p.to!)}>{p.t}</button>{:else if p.b}<strong>{p.t}</strong>{:else}{p.t}{/if}{/each}
                </svelte:element>
              {:else}<p class="soft">Nothing stands in it yet.</p>{/each}
              {#if doc.length > more * 3 * STEP}<button class="btn sm" onclick={() => more++}>Show more</button>{/if}
            {/if}
          </div>
        {/if}
        {#if beside.length}<div class="beside nobar" role="group" aria-label="Notes beside this one">{#each beside.slice(0, 40) as p (p.file)}<button class="btn sm" onclick={() => read(p.file)}>{p.name}</button>{/each}</div>{/if}
      </article>
    {/if}
  </div>
</div>

<style>
  .brain { container-type: inline-size; display: grid; grid-template-columns: 300px minmax(0, 1fr); gap: 20px; height: calc(100dvh - var(--top) - 68px - 44px); min-height: 460px; }
  .left { display: grid; align-content: start; justify-items: start; gap: 14px; min-width: 0; min-height: 0; overflow-y: auto; overscroll-behavior: contain; }
  .left section { display: grid; grid-template-columns: minmax(0, 1fr); justify-items: start; gap: 8px; width: 100%; }
  .left form { display: flex; align-items: center; gap: 8px; width: 100%; }
  .left form input { flex: 1; min-width: 0; }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; }
  .stage { position: relative; min-width: 0; min-height: 0; padding: 0; }
  .zooms { position: absolute; left: 14px; bottom: 14px; display: grid; gap: 4px; }
  .zooms button, .tops button { display: grid; place-items: center; width: 40px; height: 40px; border-radius: 50%; color: var(--ink-soft); }
  .zooms svg, .tops svg { width: 17px; height: 17px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .here { position: absolute; left: 50%; top: 18px; translate: -50% 0; margin: 0; padding: 12px 20px; border-radius: 999px; font-weight: 600; }
  .drop .stage { outline: 2px dashed var(--accent); outline-offset: -8px; }
  h2 { margin: 0; font-size: 21px; overflow-wrap: anywhere; }
  .find { width: 100%; }
  .list { width: 100%; margin: 0; padding: 0; list-style: none; }
  .list li { content-visibility: auto; contain-intrinsic-height: auto 48px; }
  .list li + li { border-top: 1px solid var(--card-line); }
  .place { display: flex; align-items: center; gap: 10px; }
  .it { display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 12px; width: 100%; min-width: 0; min-height: 44px; padding: 9px 10px; border-radius: 10px; font-size: 15.5px; text-align: left; overflow-wrap: anywhere; }
  .it.on { background: var(--hover); }
  .line { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; overflow: hidden; }
  small, .soft { font-size: 13.5px; line-height: 1.45; color: var(--ink-soft); overflow-wrap: anywhere; }
  p.soft { margin: 0; }
  .crumbs { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 4px; color: var(--ink-faint); }
  .crumbs button { min-height: 32px; padding: 2px 6px; border-radius: 8px; color: var(--ink-soft); }
  .crumbs [aria-current] { font-weight: 650; color: var(--ink); }
  .sees { display: flex; align-items: center; justify-content: space-between; gap: 12px; width: 100%; min-height: 40px; font-size: 14.5px; }
  .reader { position: absolute; right: 12px; top: 12px; bottom: 12px; display: flex; flex-direction: column; width: min(520px, 48%); padding: 16px 20px; border-radius: 20px; }
  .tops { position: absolute; right: 10px; top: 12px; z-index: 1; display: flex; }
  .words { flex: 1; min-height: 0; margin: 0 -8px; padding: 0 8px; overflow-y: auto; overscroll-behavior: contain; }
  .reader header { margin-bottom: 12px; padding-right: 76px; }
  .beside { flex: none; display: flex; gap: 6px; margin: 8px -20px 0; padding: 2px 20px; overflow-x: auto; }
  .beside .btn { flex: none; max-width: 220px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .reader h3 { margin: 18px 0 4px; font-size: 16px; overflow-wrap: anywhere; }
  .reader h3.big { font-size: 19px; }
  .reader :is(.p, .li) { margin: 0 0 7px; max-width: 74ch; font-size: 16px; line-height: 1.55; overflow-wrap: anywhere; }
  .reader .li { position: relative; margin-left: calc(18px + 18px * var(--in)); }
  .reader .li::before { content: ""; position: absolute; left: -13px; top: 0.68em; width: 5px; height: 5px; border-radius: 50%; background: var(--ink-faint); }
  .reader pre { margin: 6px 0 12px; padding: 10px 14px; border-radius: 12px; background: var(--hover); font-size: 13.5px; line-height: 1.5; white-space: pre-wrap; overflow-wrap: anywhere; }
  .hit { border-radius: 6px; background: color-mix(in oklab, var(--accent) 20%, transparent); box-shadow: 0 0 0 4px color-mix(in oklab, var(--accent) 20%, transparent); }
  .link { padding: 0; border-radius: 4px; font: inherit; color: var(--accent); text-align: left; text-decoration: underline; text-underline-offset: 3px; }
  @media (hover: hover) and (pointer: fine) { .it:hover, .crumbs button:hover, .zooms button:hover, .tops button:hover { background: var(--hover); } }
  @container (max-width: 820px) { .left { max-height: 320px; } .reader { width: calc(100% - 24px); } }
  @media (max-width: 900px) { .brain { grid-template-columns: minmax(0, 1fr); grid-template-rows: minmax(420px, 62dvh) auto; height: auto; } .stage { order: -1; } .left { overflow: visible; max-height: none; } }
  @media (max-width: 720px) { .zooms button, .tops button { width: 44px; height: 44px; } }
</style>
