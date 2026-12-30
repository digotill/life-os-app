<!-- The top of Notes, Lists and Papers: how many there are, a search field and one button for a new one. -->
<script lang="ts">
  import { onDestroy, type Snippet } from "svelte";
  import { page } from "$app/state";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import Seek from "$lib/settings/Seek.svelte";
  import { here, pathOf } from "$lib/shell/here";
  import { strip } from "$lib/shell/strips";
  import { find } from "./find.svelte";

  let { name, one, all, shown, about, loaded, hint, children }: {
    /** "notes", and "note" for one of them. */ name: string; one: string;
    all: number; shown: number; about: string; loaded: boolean; hint: string; children: Snippet;
  } = $props();

  // The words go when the pages are left, and when the open tab is pressed again: that page starts anew.
  const mine = page.url.pathname, half = here();
  onDestroy(() => { const to = pathOf(half); if (to === mine || !to.startsWith("/notes")) find.q = ""; });

  const words = $derived(find.q.trim());
  const some = (n: number) => `${n.toLocaleString("en-GB")} ${n === 1 ? one : name}`;
</script>

<header class="page-head stays" use:strip={".find, .btn"}>
  <div>
    <h1 class="page-title rise">{all ? some(all) : `${name[0].toUpperCase()}${name.slice(1)}`}</h1>
    <p class="page-sub rise" style="--d: 30ms" role="status">{#if words && all}{shown ? some(shown) : `No ${one}`} with "{words.length > 40 ? `${words.slice(0, 39)}\u2026` : words}"{:else}{loaded && !all ? about : "\u00a0"}{/if}</p>
  </div>
  <div class="acts rise" style="--d: 60ms">
    {#if all || !loaded}<Seek bind:q={find.q} {hint} label="Find in your {name}" />{/if}
    {@render children()}
  </div>
  {#if all || !loaded}<HeadArt name="empty/{name}" />{/if}
</header>

<style>
  .acts :global(.btn svg) { margin-left: -2px; }
  @media (max-width: 720px) {
    .acts { flex: 1 1 100%; }
    .acts :global(.seek) { flex: 1; min-width: 0; }
    .acts :global(.btn) { flex: none; min-height: 46px; }
  }
</style>
