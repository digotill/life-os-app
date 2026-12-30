<!-- "Add photos": the Windows picker, or files and folders that are dropped on the page. Rust (photoadd.rs) reads when each one was
     taken, copies it into its month and tells how far it is. This is the line for that: it counts, it can be stopped, and at the end it
     says what came, with Show, Undo and "Give a date": first for those that are not sure, and for the others when you ask. `secret`: the private part is open, and they stay hidden. -->
<script lang="ts">
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { whileShown } from "$lib/shell/keep.svelte";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import { pastDay, prettyDay } from "$lib/ui/date";
  import { onBack } from "$lib/ui/back";
  import { lift } from "$lib/ui/pop";
  import { undo } from "$lib/undo.svelte";
  import { flushSync } from "svelte";
  import { fade } from "svelte/transition";
  import { addedSays, bothSays, NOTHING, unsureSays, type Added, type Put } from "./add-logic";
  import { photosAdd, photosAddDate, photosAddPick, photosAddStop, photosAddUndo } from "./library";
  import Thumb from "./Thumb.svelte";

  let { album = "", secret = false, can, high = false, pic, onadded, onshow }: {
    /** the open album, or none */ album?: string; secret?: boolean;
    /** nothing lies over the page, and it takes photos */ can: boolean; /** another bar stands at the foot of the page */ high?: boolean;
    /** the small picture of a file */ pic: (path: string) => string;
    /** the page reads its files again */ onadded: () => Promise<unknown>; onshow: (files: Put[]) => void;
  } = $props();

  let busy = $state(false), done = $state(0), all = $state(0), over = $state(false);
  let got = $state.raw<Added>(), into = $state(""), hidden = $state(false), problem = $state("");
  let ask = $state.raw<Put[]>(); // the ones to date, while that list is open
  let forAll = $state(""); // the day that all of them got
  let run = 0; // a press that is over: what it still brings does not count
  let locks = 0; // how often the private part was locked
  const ROWS = 60; // more at once would only be slow: the field on top dates them all

  export async function pick(folders = false) {
    if (busy) return;
    const to = { album, secret, locks }; // as it is now: behind the picker the page may lock or change
    try { const paths = await photosAddPick(folders); if (paths.length) await add(paths, to); } catch (e) { got = NOTHING; problem = String(e); }
  }
  async function add(paths: string[], to = { album, secret, locks }) {
    if (busy) return;
    const n = ++run;
    done = all = 0; forAll = ""; got = undefined; ask = undefined; problem = ""; hidden = to.secret; into = to.secret ? "" : to.album;
    if (to.secret && to.locks !== locks) { got = NOTHING; problem = "It locked meanwhile. Nothing was added."; return; }
    busy = true;
    try {
      const a = await photosAdd(paths, to.album, to.secret);
      if (n !== run) return;
      await onadded(); // they are on the wall before the line says so
      if (n === run) got = a;
    } catch (e) { if (n === run) { got = NOTHING; problem = String(e); } }
    if (n === run) busy = false;
  }
  const stop = () => photosAddStop().catch(() => {});
  function close() { got = undefined; ask = undefined; problem = ""; }
  let atOnce = false;
  const rise = (...how: Parameters<typeof lift>) => (atOnce ? { duration: 0 } : lift(...how));
  /** The private part is locked: what was said about it goes in this moment, with no fade. */
  export function shut() {
    over = false; locks++;
    if (!hidden) return;
    run++; busy = hidden = false; atOnce = true;
    close();
    flushSync();
    atOnce = false;
  }

  async function takeBack() {
    const a = got!;
    problem = "";
    try { await photosAddUndo(a.undo); close(); } catch (e) { problem = String(e); }
    await onadded();
  }
  async function date(files: Put[], day: string) {
    const a = got, n = run;
    if (!a || !day) return;
    day = pastDay(day);
    problem = "";
    try {
      const d = await photosAddDate(a.undo, files.map((f) => f.path), day);
      if (n !== run) return;
      const to = new Map(files.map((f, i) => [f.path, d.files[i]])), next = (l: Put[]) => l.map((f) => to.get(f.path) ?? f);
      got = { ...a, files: next(a.files) }; ask = ask && next(ask); problem = d.why;
    } catch (e) { problem = String(e); }
    await onadded();
  }

  const DROPS = $derived(secret ? "Drop to add them, hidden" : album ? `Drop to add them to ${album}` : "Drop to add them to your photos");
  whileShown(() => {
    const off = [
      getCurrentWebview().onDragDropEvent(({ payload: p }) => {
        if (p.type === "leave") over = false;
        else if (p.type === "enter") over = can && !busy && p.paths.length > 0;
        else if (p.type === "drop") { over = false; if (can && !busy && p.paths.length) add(p.paths); }
      }),
      getCurrentWindow().listen<{ done: number; all: number }>("photos-add", ({ payload: p }) => { done = p.done; all = p.all; }),
    ];
    return () => { over = false; for (const f of off) f.then((f) => f(), () => {}); };
  });
  const dating = $derived(!!ask);
  $effect(() => (dating ? onBack(() => (ask = undefined)) : undefined));
  const unsure = $derived(got ? unsureSays(got.files) : "");
  const nameOf = (p: string) => p.split(/[\\/]/).at(-1)!;
</script>

{#if over}
  <div class="drop" transition:fade={{ duration: 120 }}><p class="float"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>{DROPS}</p></div>
{/if}

{#if busy || got}
  <div class="line float" data-still style:--n={+!!undo.key + +high} transition:rise>
    {#if busy}
      <p role="status">{all ? `Adding ${Math.min(done + 1, all).toLocaleString("en-GB")} of ${all.toLocaleString("en-GB")}` : "Looking for photos"}</p>
      <button class="btn sm" onclick={stop}>Stop</button>
    {:else if got}
      <div class="words">
        {#if !problem || got.files.length}<p role="status">{addedSays(got, prettyDay, into)}</p>{/if}
        {#if got.files.length}<p class="soft">Your originals stay where they are.</p>{/if}
        {#if got.both}<p class="soft">{bothSays(got.both)}</p>{/if}
        {#if unsure}<p class="soft">{unsure}</p>{/if}
        {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
      </div>
      {#if ask}
        <div class="days scrolls">
          {#if ask.length > 1}<label class="one all"><span>One day for all</span><input class="field" data-date use:dateField={[forAll, (v) => date(ask!, (forAll = v && pastDay(v)))]} aria-label="One day for all" /></label>{/if}
          {#each ask.slice(0, ROWS) as f, i (i)}
            <label class="one"><span class="pic"><Thumb fill src={pic(f.path)} /></span><span class="nm">{nameOf(f.path)}</span><input class="field" data-date use:dateField={[f.day, (v) => date([f], v)]} aria-label="Day of {nameOf(f.path)}" /></label>
          {/each}
          {#if ask.length > ROWS}<p class="soft">And {(ask.length - ROWS).toLocaleString("en-GB")} more. The day on top is for them too.</p>{/if}
          {#if ask.length < got.files.length}<button class="btn sm" onclick={() => (ask = got!.files)}>Show the sure ones too</button>{/if}
        </div>
      {/if}
      <div class="acts">
        {#if got.files.length}<button class="btn sm" aria-expanded={!!ask} onclick={() => (ask = ask ? undefined : unsure ? got!.files.filter((f) => !f.sure) : got!.files)}>{ask ? "Done" : "Give a date"}</button>{/if}
        {#if got.files.length || got.joined}<button class="btn sm" onclick={takeBack}>Undo</button>{/if}
        {#if got.files.length}
          <button class="btn pri sm" onclick={() => { const f = got!.files; close(); onshow(f); }}>Show</button>
        {/if}
        <button class="x" aria-label="Close" onclick={close}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .drop { position: fixed; inset: 0; z-index: 40; display: grid; place-items: center; background: color-mix(in srgb, var(--bg) 62%, transparent); pointer-events: none; }
  .drop p { display: flex; align-items: center; gap: 12px; margin: 0; padding: 20px 30px; border-radius: 26px; font-size: 19px; font-weight: 600; }
  svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  /* It stands where the bar of the picked ones stands, and over that when both are there. */
  .line { position: fixed; z-index: 8; left: 50%; bottom: calc(24px + var(--n) * 62px); translate: -50% 0; display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 8px 16px; width: max-content; max-width: min(720px, calc(100vw - 32px)); padding: 10px 12px 10px 22px; border-radius: 26px; font-size: 14.5px; font-variant-numeric: tabular-nums; transition: bottom 200ms var(--ease-out); }
  /* In the middle of the window, so beside the sidebar it stays as far from the right. */
  @media (min-width: 721px) { :global(.side .stage:not(.duo)) .line { max-width: min(720px, calc(100vw - 2 * var(--side) - 24px)); } }
  p { margin: 0; }
  .words { flex: 1 1 260px; }
  .soft { color: var(--ink-soft); }
  .problem { color: var(--accent); }
  .acts { display: flex; align-items: center; gap: 8px; }
  .btn { min-height: 36px; padding: 4px 14px; font-size: 14px; }
  .x { display: grid; place-items: center; width: 32px; height: 32px; padding: 0; border-radius: 50%; color: var(--ink-soft); }
  .x:hover { background: var(--hover); color: var(--ink); }
  .days { flex-basis: 100%; order: 1; display: grid; gap: 6px; max-height: min(320px, 40vh); overflow-y: auto; padding: 4px 6px 4px 0; }
  .days .btn { justify-self: start; }
  .one { display: flex; align-items: center; gap: 12px; }
  .one .field { width: 148px; }
  .one > span:not(.pic) { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .pic { flex: none; width: 52px; height: 40px; border-radius: 9px; overflow: hidden; }
  @media (max-width: 720px) {
    .line { bottom: calc(var(--bottom, 44px) + var(--n) * 62px); width: calc(100vw - 16px); max-width: none; padding-left: 16px; }
    .btn, .one .field { min-height: 44px; }
    .x { width: 44px; height: 44px; }
  }
</style>
