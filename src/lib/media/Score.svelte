<!-- "Your rating" on the page of one title: its stars. One that is not in the list of finished titles yet goes into it with the first star. -->
<script lang="ts">
  import { list, rate, type Kind } from "./history-api";
  import { rowOf, type Item } from "./history-logic";
  import { saving } from "$lib/run";
  import { finish } from "./finish";
  import { earlyList, listsChanged, onLists } from "./lists";
  import StarPick from "./StarPick.svelte";

  let { kind, title, tag = "", line = false }: { kind: Kind; title: string; tag?: string; /** in one line, on the picture of the title */ line?: boolean } = $props();
  // svelte-ignore state_referenced_locally
  let all: Item[] | undefined = $state.raw(earlyList<Item[]>(`history.${kind}`));
  let problem = $state(""), now = $state<number>(), before: Promise<unknown> = Promise.resolve(); // `now`: the stars just given, until the file has them
  async function load() { try { all = await list(kind); problem = ""; } catch (e) { problem = String(e); } }
  $effect(() => { load(); return onLists(load); });
  const mine = $derived(all && rowOf(all, title, tag));
  /** One after another, each on the line as it is then: the stars he pressed last count. */
  function give(n: number) {
    now = n;
    before = saving(before.then(async () => {
      if (now !== n) return; // pressed again meanwhile
      let failed = "";
      try {
        const row = rowOf(await list(kind), title, tag);
        if (row) { await rate(kind, row, n); listsChanged(); } else if (n) await finish(kind, title, tag, n);
      } catch (e) { failed = `The score was not saved. ${e}`; }
      await load();
      if (now === n) now = undefined;
      if (failed) problem = failed;
      return !failed;
    }));
  }
</script>

<div class="score" class:line>
  {#if line}<span>Your rating</span>{:else}<h2 class="media-h">Your rating</h2>{/if}
  <StarPick value={now ?? mine?.rating ?? 0} label="Your rating for {title}" size={24} onchange={give} />
  {#if problem}<p role="alert">{problem}</p>{/if}
</div>

<style>
  .score { display: grid; justify-items: start; gap: 8px; }
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 12px; margin-top: 16px; font-size: 16px; }
  .score :global(.stars) { margin-left: -3px; }
  p { margin: 0; font-size: 14px; color: var(--accent); }
</style>
