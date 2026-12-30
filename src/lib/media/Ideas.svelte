<!-- Songs like the ones of a playlist, under it. They come by themselves the first time, and again after a week when the playlist has other songs
     (src-tauri/src/music/ideas.rs keeps them); More brings others. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { calm } from "$lib/claude";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { mine } from "./mine.svelte";
  import { fileOf, sameArtist, titleKey, type Playlist } from "./playlist-logic";

  type Idea = { title: string; artist: string; why: string };
  let { list }: { list: Playlist } = $props();
  let ideas = $state.raw<Idea[]>(), busy = $state(true), problem = $state("");
  let gone = false;
  $effect(() => () => { gone = true; });

  async function get(look: boolean) {
    busy = true; problem = "";
    try {
      let got = await invoke<{ items: Idea[]; due: boolean }>("music_ideas", { id: list.id, look });
      if (gone) return;
      ideas = got.items;
      if (got.due && !look) { got = await invoke("music_ideas", { id: list.id, look: true }); if (!gone) ideas = got.items; }
    } catch (e) { if (!gone) problem = String(e); }
    if (!gone) busy = false;
  }
  untrack(() => get(false));

  const inIt = (i: Idea) => list.songs.some((s) => titleKey(s.title) === titleKey(i.title) && sameArtist(s.artist, i.artist));
  const shown = $derived(ideas?.filter((i) => !inIt(i)));
  let adding = $state("");
  async function add(i: Idea) {
    if (adding) return;
    adding = i.title;
    await mine.addTo(list.id, [{ title: i.title, artist: i.artist, album: "", link: "" }]);
    adding = "";
  }
  const listen = (i: Idea) => invoke("music_open", { url: `https://music.youtube.com/search?q=${encodeURIComponent(`${i.artist} ${i.title}`)}` }).catch((e) => (problem = String(e)));
</script>

<section class="card ideas" aria-label="You may like" aria-busy={busy} data-tell="Songs that fit this playlist, found by Claude">
  <header><h3>You may like</h3>{#if shown?.length}<button class="btn sm" disabled={busy} onclick={() => get(true)}>{busy ? "Looking…" : "More"}</button>{/if}</header>
  <ul>
    {#each shown ?? [] as i (`${i.title}|${i.artist}`)}
      <li>
        <span class="text"><b>{i.title}</b><small>{i.artist}</small></span>
        <span class="why">{i.why}</span>
        <span class="acts">
          {#if fileOf({ ...i, album: "", link: "" }, mine.own)}<small>You have it</small>{:else}<button class="btn sm" aria-label="Listen to {i.title}" onclick={() => listen(i)}>Listen</button>{/if}
          <button class="btn sm" disabled={!!adding} aria-label="Add {i.title}" onclick={() => add(i)}>Add</button>
        </span>
      </li>
    {/each}
    {#if busy}{#each { length: shown?.length ? 1 : 6 } as _}<li aria-hidden="true"><span class="skel line"></span></li>{/each}{/if}
  </ul>
  {#if problem}<div class="bad" class:calm={calm(problem)} role="status"><p>{problem}</p><KeyLink {problem} />{#if !calm(problem)}<button class="btn sm" onclick={() => get(true)}>Try again</button>{/if}</div>
  {:else if !busy && !shown?.length}<p class="none">Nothing new for now.</p>{/if}
</section>

<style>
  .ideas { margin-top: 16px; padding: 18px 20px 14px; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 36px; margin-bottom: 6px; }
  h3 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; gap: 16px; min-height: 58px; padding: 6px 0; }
  li + li { border-top: 1px solid var(--card-line); }
  .text { flex: 1 1 34%; min-width: 0; display: grid; }
  .text b { font-weight: 650; overflow-wrap: anywhere; }
  small { font-size: 14px; color: var(--ink-soft); }
  .why { flex: 1 1 46%; min-width: 0; font-size: 14.5px; line-height: 1.4; color: var(--ink-soft); overflow-wrap: anywhere; }
  .acts { flex: none; display: flex; align-items: center; justify-content: flex-end; gap: 8px; min-width: 146px; }
  .line { width: 46%; height: 16px; border-radius: 8px; }
  p { margin: 0; }
  .none { color: var(--ink-soft); }
  .bad { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; min-height: 44px; color: var(--accent); }
  .bad.calm { color: var(--ink-soft); }
  @media (max-width: 720px) {
    .ideas { margin-top: 12px; padding: 14px; }
    li { flex-wrap: wrap; gap: 4px 12px; padding: 10px 0; }
    .text { flex: 1 1 100%; }
    .why { flex: 1 1 100%; }
    .btn { min-height: 44px; }
    .acts { margin-left: auto; }
  }
</style>
