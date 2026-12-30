<!-- Edits a plain list of lines in place: rename by typing, delete with two clicks, add at the end. The page saves each change. -->
<script lang="ts">
  import { onDestroy } from "svelte";
  import { saving } from "$lib/run";
  import { Sure } from "$lib/sure.svelte";
  import { undo } from "$lib/undo.svelte";

  let { items, what = "item", placeholder = "Add one", onadd, onrename, onremove }: {
    items: string[]; what?: string; placeholder?: string;
    onadd: (text: string) => Promise<unknown>; onrename: (old: string, text: string) => Promise<unknown>; onremove: (text: string) => Promise<unknown>;
  } = $props();
  let fresh = $state("");
  let problem = $state("");
  const sure = new Sure();
  const tidy = (s: string) => s.trim().replace(/\s+/g, " ");
  const go = (job: Promise<unknown>) => saving(job).then(() => { problem = ""; return true; }, (e) => { problem = String(e); return false; });

  function rename(old: string, el: HTMLInputElement) {
    const t = tidy(el.value);
    if (!t) { el.value = old; return; }
    if (t !== old) go(onrename(old, t));
  }
  async function add(e: SubmitEvent) {
    e.preventDefault();
    const t = tidy(fresh);
    if (!t) return;
    fresh = "";
    if (!(await go(onadd(t)))) fresh = fresh.trim() ? `${t} ${fresh}` : t; // the save failed: the words come back
  }
  // The list is closed with a line still in the box: it is added, as Lists does.
  onDestroy(() => { const t = tidy(fresh); if (t) saving(onadd(t)).catch(() => (undo.problem = `Not saved: ${t}`)); });
</script>

<div class="le">
  {#each [...new Set(items)] as it (it)}<!-- a line written twice by hand shows once -->
    <div class="er">
      <input class="field" data-prose value={it} aria-label="{what}: {it}" onchange={(e) => rename(it, e.currentTarget)} />
      <button class="x" class:ask={sure.key === it} aria-label={sure.key === it ? `Confirm: delete ${it}` : `Delete ${it}`} onclick={() => sure.hit(it, () => go(onremove(it)))} onblur={() => sure.key === it && (sure.key = "")}>
        {#if sure.key === it}Delete?{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg>{/if}
      </button>
    </div>
  {/each}
  <form class="er" onsubmit={add}>
    <input class="field" data-prose {placeholder} aria-label="New {what}" bind:value={fresh} />
    <button class="btn sm pri" disabled={!fresh.trim()}>Add</button>
  </form>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
</div>

<style>
  .le { display: grid; gap: 6px; }
  .er { display: flex; align-items: center; gap: 8px; }
  input { flex: 1; }
  .x { flex: none; min-width: 28px; height: 28px; border-radius: 14px; display: grid; place-items: center; color: var(--ink-faint); }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .x.ask { padding: 0 8px; font-size: 12px; font-weight: 600; color: var(--accent); }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: var(--hover); color: var(--accent); } }
  .problem { margin: 2px 0 0; font-size: 12px; color: var(--accent); }
</style>
