<!-- One paper, large, with its name, kind and last day beside it. What he changes is saved at once. -->
<script lang="ts">
  import { fade } from "svelte/transition";
  import { fmtDate } from "$lib/fmt";
  import { dialog, stands } from "$lib/media/dialog";
  import { portal } from "$lib/media/portal";
  import { parse } from "$lib/plan-logic";
  import { saving } from "$lib/run";
  import { Sure } from "$lib/sure.svelte";
  import { onBack } from "$lib/ui/back";
  import { badDay, dateField } from "$lib/ui/DatePop.svelte";
  import Select from "$lib/ui/Select.svelte";
  import { copyOut, pagesOf, pictureOf, setDoc } from "./api";
  import { endsSays, KINDS, near, type Doc } from "./logic";

  let { doc, today, onclose, ondelete, onsaved }: { doc: Doc; today: string; onclose: () => void; ondelete: (d: Doc) => void; onsaved: () => void } = $props();

  // ---- The picture ----
  let src = $state(""), at = $state(0), pages = $state(1), whole = $state(true), problem = $state("");
  $effect(() => { if (doc.what === "pdf") pagesOf(doc.id).then((n) => (pages = n)).catch((e) => (problem = String(e))); });
  $effect(() => {
    let mine = "", left = false;
    pictureOf(doc, at).then((u) => { if (left) URL.revokeObjectURL(u); else src = mine = u; }, (e) => { if (!left) problem = String(e); });
    return () => { left = true; if (mine) URL.revokeObjectURL(mine); };
  });
  const turn = (by: number) => { if (at + by >= 0 && at + by < pages) at += by; };

  // ---- The words: a draft of its own, so a list that is read again never replaces a word he is typing ----
  // svelte-ignore state_referenced_locally
  let name = $state(doc.name), kind = $state(doc.kind), ends = $state(doc.ends);
  let said = $state(""), queue: Promise<boolean> = Promise.resolve(true);
  // svelte-ignore state_referenced_locally
  const id = doc.id; // its own: `doc` is gone when the page locks before a save is through
  // svelte-ignore state_referenced_locally
  let kept = JSON.stringify([doc.name, doc.kind, doc.ends]);
  let side = $state<HTMLElement>();
  let over = false; // a field that is taken off the page says `blur` once more, and may have old words by then
  /** Saves what changed, one save after the other; false when it did not work. */
  function save(): Promise<boolean> {
    if (over) return queue;
    const now = [name.trim() || doc.name, kind, ends] as const, key = JSON.stringify(now);
    if (key === kept) return queue;
    const was = kept, had = JSON.parse(was) as string[];
    const [n, k, e] = now.map((x, i) => (x === had[i] ? null : x));
    kept = key;
    return (queue = saving(queue.then(() => setDoc(id, n, k, e)).then(
      () => { problem = ""; said = "Saved"; onsaved(); return true; }, // not waited for: the lock waits for this save
      (e) => { problem = `Not saved. ${e}`; if (kept === key) kept = was; return false; }, // the words stay in the fields
    )));
  }
  /** The page calls it before it locks: the last words are saved, and nothing after them. */
  export function last() { const done = save(); over = true; return done; }
  const close = async () => { if (!badDay(side) && await save()) { over = true; onclose(); } };
  $effect(() => onBack(() => { close(); return false; }));

  const sure = new Sure();
  let copying = $state(false);
  async function copy() {
    copying = true;
    try { await save(); await copyOut(doc.id); said = "An open copy is in Downloads"; } catch (e) { problem = String(e); }
    copying = false;
  }
  function keys(e: KeyboardEvent) {
    if ((e.target as Element).closest("input, .selmenu, [aria-haspopup]")) return;
    if (e.key === "ArrowRight") turn(1); else if (e.key === "ArrowLeft") turn(-1);
  }
  function word(e: KeyboardEvent & { currentTarget: HTMLInputElement }) {
    if (e.key === "Enter") e.currentTarget.blur();
    if (e.key === "Escape") { name = doc.name; e.preventDefault(); e.currentTarget.blur(); } // his way to throw the new words away
  }
  const stop = (e: Event) => e.preventDefault();
</script>

<svelte:window onkeydown={keys} />

<div class="sheet view nobar" use:portal use:stands use:dialog role="dialog" tabindex="-1" aria-modal="true" aria-label={doc.name} oncopy={stop} oncut={stop} ondragstart={stop} in:fade={{ duration: 150 }}>
  <button class="ground" aria-label="Close" tabindex="-1" onclick={close}></button>
  <div class="paper" class:whole>
    {#if src || doc.small}
      <button class="pic" aria-label={whole ? "Show it larger" : "Show all of it"} onclick={() => (whole = !whole)}><img src={src || doc.small} alt="" draggable="false" class:wait={!src} /></button>
    {:else}<p class="none">{problem ? "No picture of this one here." : "Opening…"}</p>{/if}
  </div>
  {#if pages > 1}
    <div class="turn float">
      <button aria-label="Page before" disabled={!at} onclick={() => turn(-1)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8 10 12.5" /></svg></button>
      <span role="status">Page {at + 1} of {pages}</span>
      <button aria-label="Next page" disabled={at + 1 >= pages} onclick={() => turn(1)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5L10.5 8 6 12.5" /></svg></button>
    </div>
  {/if}
  <div class="side float" bind:this={side}>
    <label>Name<input class="field" aria-label="Name" bind:value={name} maxlength="80" autocomplete="off" spellcheck="false" onkeydown={word} onblur={save} /></label>
    <div class="f"><span>Kind</span><Select bind:value={kind} options={[{ value: "", label: "No kind" }, ...KINDS]} label="Kind" onchange={save} /></div>
    <label>Last day<input class="field" data-date use:dateField={[ends, (v) => { ends = v; save(); }]} placeholder="It has none" /></label>
    {#if doc.ends}
      <p class="when" class:near={near(doc, today)}>{endsSays(doc.ends, today)}.{#if !near(doc, today)} The bell says so from {fmtDate(parse(doc.from), { day: "numeric", month: "long", year: "numeric" })}, and not which paper it is.{/if}</p>
    {/if}
    <p class="said" role="status">{said}</p>
    {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
    <div class="acts">
      <button class="btn" disabled={copying} onclick={copy}>Save a copy</button>
      <button class="btn" aria-label={sure.key ? "Confirm: delete it" : "Delete"} onclick={() => sure.hit("it", () => { over = true; ondelete(doc); })}>{sure.key ? "Sure?" : "Delete"}</button>
      <button class="btn pri" onclick={close}>Close</button>
    </div>
    <p class="tip">A deleted paper can come back for 7 days.</p>
  </div>
</div>

<style>
  .sheet { position: fixed; inset: 0; z-index: 50; display: grid; grid-template-columns: minmax(0, 1fr) 320px; gap: 22px; padding: 62px 26px 26px; background: rgb(12 6 8 / 0.9); box-shadow: var(--over) rgb(12 6 8 / 0.9); -webkit-user-select: none; user-select: none; }
  .ground { position: absolute; inset: 0; cursor: default; }
  .paper { position: relative; grid-area: 1 / 1; display: grid; min-height: 0; overflow: auto; border-radius: 16px; pointer-events: none; }
  .paper.whole { overflow: hidden; }
  .pic { display: block; place-self: safe center; width: max-content; padding: 0; border-radius: 16px; pointer-events: auto; cursor: zoom-in; }
  .paper:not(.whole) .pic { cursor: zoom-out; }
  .pic img { display: block; border-radius: 14px; background: #fff; }
  .whole .pic img { max-width: calc(100vw - 394px); max-height: calc(100vh - 88px); object-fit: contain; }
  .paper .wait { width: 520px; } /* the small one, until the large one is here */
  .none { place-self: center; color: rgb(255 255 255 / 0.75); }
  .turn { position: relative; justify-self: center; align-self: end; grid-area: 1 / 1; display: flex; align-items: center; gap: 4px; padding: 4px 6px; border-radius: 999px; font-size: 14px; font-variant-numeric: tabular-nums; margin-bottom: 14px; }
  .turn button { display: grid; place-items: center; width: 36px; height: 36px; border-radius: 50%; }
  .turn button:disabled { opacity: 0.35; }
  .turn svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .side { --glass-float: var(--glass-solid); position: relative; align-self: start; display: grid; gap: 14px; padding: 20px; border-radius: 20px; color: var(--ink); }
  label, .f { display: grid; gap: 5px; font-size: 13.5px; font-weight: 600; color: var(--ink-soft); }
  label input { width: 100%; min-height: 40px; font-size: 15px; font-weight: 400; }
  .f :global(.sel) { width: 100%; min-height: 40px; --sel-bg: var(--field); }
  .when { margin: 0; font-size: 14px; color: var(--ink-soft); }
  .when.near { font-weight: 600; color: var(--accent); }
  .said { min-height: 20px; margin: 0; font-size: 13.5px; color: var(--ink-soft); }
  .bad { margin: 0; font-size: 14px; color: var(--bad); }
  .tip { margin: -4px 0 0; font-size: 13.5px; text-align: center; color: var(--ink-soft); }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; }
  .acts .btn { flex: 1 1 auto; }
  .acts .pri { flex-basis: 100%; }
  @media (max-width: 720px) {
    .sheet { grid-template-columns: 1fr; grid-template-rows: minmax(40vh, 1fr) auto; gap: 12px; padding: 12px; overflow-y: auto; overscroll-behavior: contain; }
    .whole .pic img { max-width: calc(100vw - 24px); max-height: 46vh; }
    .turn button { width: 44px; height: 44px; }
  }
</style>
