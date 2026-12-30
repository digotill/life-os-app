<!-- One title of the rows without an end, and of the page of cards. Its picture is fetched when it is built, and it opens the page of the title. -->
<script lang="ts">
  import { attempt } from "$lib/run";
  import { undo } from "$lib/undo.svelte";
  import { untrack } from "svelte";
  import { add } from "./api";
  import { artOf, wantArt, type Card } from "./endless-rows.svelte";
  import { kindWord, laterOf, planAs } from "./foryou-logic";
  import { listsChanged } from "./lists";
  import { inPlan, openTitle } from "./open.svelte";
  import Tile from "./Tile.svelte";

  let { c, said = false }: { c: Card; /** the line says what it is, where kinds stand side by side */ said?: boolean } = $props();
  const art = $derived(artOf(c)), on = $derived(inPlan(c.title, c.kind));
  $effect(() => { const x = c; return untrack(() => wantArt(x)); });
  const note = $derived([said ? kindWord(c.kind) : c.why, c.year || ""].filter(Boolean).join(" · "));
  let busy = false;
  async function plan() {
    if (busy || on) return;
    busy = true;
    const { file, tag } = planAs(c.kind);
    await attempt(() => add(file, c.title, tag), async () => listsChanged(), (m) => (undo.problem = m));
    busy = false;
  }
</script>

<Tile title={c.title} {art} soon={art === undefined} {note} done={on ? "For later" : ""} still grow="endless:{c.id}" label="Open {c.title}" onopen={() => openTitle(c.title, c.kind, c.link, `endless:${c.id}`, art)}>
  {#snippet acts()}{#if !on}<button class="btn sm" aria-label="{laterOf(c.kind)}: {c.title}" onclick={plan}>Later</button>{/if}{/snippet}
</Tile>
