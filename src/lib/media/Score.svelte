<!-- "Your score" on the page of one title: its stars. One that is not in the list of finished titles yet goes into it with the first star. -->
<script lang="ts">
  import { list, rate, type Kind } from "./history-api";
  import type { Item } from "./history-logic";
  import { slug } from "./cover-logic";
  import { finish } from "./finish";
  import { earlyList, listsChanged, onLists } from "./lists";
  import StarPick from "./StarPick.svelte";

  let { kind, title, tag = "" }: { kind: Kind; title: string; tag?: string } = $props();
  // svelte-ignore state_referenced_locally
  let all: Item[] | undefined = $state.raw(earlyList<Item[]>(`history.${kind}`));
  let problem = $state(""), now = $state<number>(), busy = false; // `now`: the stars just given, until the file has them
  async function load() { try { all = await list(kind); now = undefined; problem = ""; } catch (e) { problem = String(e); } }
  $effect(() => { load(); return onLists(load); });
  const mine = $derived(all?.find((e) => slug(e.title) === slug(title)));
  async function give(n: number) {
    if (busy || !all) return;
    busy = true; now = n;
    try { if (mine) { await rate(kind, mine, n); listsChanged(); } else if (n) await finish(kind, title, tag, n); await load(); }
    catch (e) { now = undefined; problem = `The score was not saved. ${e}`; }
    busy = false;
  }
</script>

<div class="score">
  <h2 class="media-h">Your score</h2>
  <StarPick value={now ?? mine?.rating ?? 0} label="Your score for {title}" size={24} onchange={give} />
  {#if problem}<p role="alert">{problem}</p>{/if}
</div>

<style>
  .score { display: grid; justify-items: start; gap: 8px; }
  .score :global(.stars) { margin-left: -3px; }
  p { margin: 0; font-size: 14px; color: var(--accent); }
</style>
