<!-- The way to the board of words and pictures: its first photos, small, as they lie on a table. -->
<script module lang="ts">
  const seen = new Map<string, string>(); // a second visit shows them at once
</script>

<script lang="ts">
  import Art from "$lib/art/Art.svelte";
  import { near } from "$lib/media/near";
  import { keepFresh } from "$lib/lists.svelte";
  import { vision } from "$lib/plan-lists.svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { photoUrl } from "./index";

  keepFresh(vision);
  const urls = new SvelteMap(seen);
  const files = $derived(vision.shown.tiles.flatMap((t) => t.photo ?? []).slice(0, 4));
  let here = $state(false);
  // shortcut: it reads the whole photos, 8 MB each at most. Ask Rust for small copies when that is felt.
  $effect(() => {
    if (here) for (const f of files) if (!urls.has(f)) photoUrl(f).then((u) => { seen.set(f, u); urls.set(f, u); }, () => {});
  });
</script>

<a class="strip pane bare" href="/plan/vision" data-tell="Your board of words and pictures, one press away." use:near={() => (here = true)}>
  {#if files.length}
    <span class="photos" aria-hidden="true">{#each files as f (f)}<span>{#if urls.has(f)}<img src={urls.get(f)} alt="" decoding="async" />{/if}</span>{/each}</span>
  {:else}<Art name="empty/vision" width={84} />{/if}
  <span class="words"><b>Vision board</b><span>{vision.shown.word || "Pictures and words of the life you want"}</span></span>
</a>

<style>
  .strip { display: flex; align-items: center; gap: 16px; margin-top: 18px; padding: 4px 0; border-radius: 14px; color: inherit; text-decoration: none; transition: transform 130ms var(--ease-out); }
  .strip:active { transform: scale(0.98); }
  .strip > :global(.art) { flex: none; margin: 0; }
  .photos { flex: none; display: flex; padding: 4px 0; }
  .photos span { width: 64px; height: 46px; overflow: hidden; border-radius: 5px; border: 3px solid #fffdf8; background: var(--hover); box-shadow: 0 3px 9px rgb(40 20 10 / 0.24); rotate: 3deg; }
  .photos span + span { margin-left: -30px; }
  .photos span:nth-child(odd) { rotate: -4deg; }
  img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .words { min-width: 0; display: grid; }
  .words span { font-size: 14px; color: var(--ink-soft); overflow-wrap: anywhere; }
</style>
