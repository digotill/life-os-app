<!-- Asked once about each page: the ones that were not opened for a month may leave the menu. Search still finds them, and what they do on
     Overview, in the bell and in the calendar goes on. A press on a name keeps it. -->
<script lang="ts">
  import { AREAS } from "$lib/nav";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { offMenu } from "$lib/shell/hide";
  import { offerBack, undo } from "$lib/undo.svelte";
  import Ask from "./Ask.svelte";
  import { awayAfter, unused } from "./unused-logic";
  import { asked, readUsed } from "./visits";

  let list = $state.raw(unused(AREAS, offMenu(), readUsed()));
  let keep = $state<string[]>([]);
  const go = $derived(list.filter((x) => !keep.includes(x.what)));
  function done() { asked(list.map((x) => x.what)); list = []; }
  async function put() {
    const was = prefs.away, names = go.map((x) => x.label).join(", ");
    try { await setPref("away", awayAfter(AREAS, was, go.map((x) => x.what))); } catch (e) { undo.problem = `Not saved. ${e}`; return; }
    done();
    offerBack("Put away", names, () => setPref("away", was));
  }
</script>

{#if list.length}
  <section class="card putaway">
    <Ask title="Not opened for a month" text="Take {list.length === 1 ? "it" : "them"} out of the menu? Nothing is lost, and Search still finds {list.length === 1 ? "it" : "them"}.{list.length > 1 ? " Press a name to keep it." : ""}">
      <button class="btn sm pri" disabled={!go.length} onclick={put}>Put away</button>
      <button class="btn sm" onclick={done}>Keep {list.length === 1 ? "it" : "all"}</button>
    </Ask>
    <div class="names">
      {#each list as x (x.what)}
        {#if list.length === 1}<b>{x.label}</b>
        {:else}<button class="btn sm" aria-pressed={!keep.includes(x.what)} class:stays={keep.includes(x.what)} onclick={() => (keep = keep.includes(x.what) ? keep.filter((k) => k !== x.what) : [...keep, x.what])}>{x.label}{#if keep.includes(x.what)}<span>stays</span>{/if}</button>{/if}
      {/each}
    </div>
  </section>
{/if}

<style>
  .putaway { padding: 10px 16px 14px; margin-bottom: 16px; }
  .names { display: flex; flex-wrap: wrap; gap: 8px; padding: 4px 14px 0; }
  .stays { color: var(--ink-soft); background: none; box-shadow: inset 0 0 0 1px var(--card-line); }
  .stays span { margin-left: 6px; font-weight: 500; color: var(--ink-faint); }
</style>
