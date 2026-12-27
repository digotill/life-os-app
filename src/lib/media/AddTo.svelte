<!-- "Add to album" in the bar of what is picked: the same in Photos, Screenshots, Clips, Albums and Private. A name that is not
     there yet makes the album. `secret`: the private albums, whose names the Undo bar must not say. -->
<script lang="ts">
  import Combo from "$lib/ui/Combo.svelte";
  import { offerBack } from "$lib/undo.svelte";
  import { albumAdd, privateAlbumDelete, privateAlbumEdit } from "./library";
  import { undoAdd } from "./things";

  let { rels, albums, secret = false, go, ondone, onfail }: { /** another way to do it, with the name of the album (the review) */ go?: (name: string) => Promise<unknown>; rels: string[]; albums: { name: string; items: string[] }[]; secret?: boolean; ondone: () => unknown; onfail: (why: string) => void } = $props();
  let into = $state("");
  const focus = (el: HTMLElement) => el.focus();
  async function add(e: SubmitEvent) {
    e.preventDefault();
    const typed = into.trim(), all = rels;
    if (!typed || !all.length) return;
    const had = albums.find((a) => a.name.toLowerCase() === typed.toLowerCase()), name = had?.name ?? typed; // on Windows the same name in other letters is the same file
    if (go) return void (await go(name));
    const fresh = all.filter((r) => !had?.items.includes(r));
    try { await (secret ? privateAlbumEdit(name, { add: all }) : albumAdd(name, all)); } catch (err) { return onfail(String(err)); }
    if (secret) offerBack("Added", `${fresh.length} to an album`, () => (had ? privateAlbumEdit(name, { take: fresh }) : privateAlbumDelete(name)));
    else if (fresh.length) offerBack("Added to", name, () => undoAdd(name, !had, fresh));
    ondone();
  }
</script>

<form class="into" onsubmit={add}>
  <input class="field" bind:value={into} data-combo="album-names" placeholder="Album name" aria-label="Album" maxlength="150" autocomplete="off" use:focus />
  <button class="btn sm" disabled={!rels.length || !into.trim()}>Add</button>
</form>
<Combo id="album-names" options={albums.map((a) => a.name)} />

<style>
  .into { display: flex; gap: 8px; }
  .into input { width: 200px; }
  .into .btn { min-height: 36px; padding: 4px 14px; font-size: 14px; }
  @media (max-width: 720px) { .into input, .into .btn { min-height: 44px; } }
</style>
