<!-- "Airing today" on Watch: the anime of the day from AniList, his own first (updates/rows.rs). The saved list shows at once, and is asked for once a day. -->
<script module lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { Air, Airs } from "$lib/updates/types";
  import { early, earlyList, firstRead } from "./lists";
  const read = () => invoke<Airs>("airing_today", { fresh: true });
  early("airing", read);
</script>

<script lang="ts">
  import { url } from "./library";
  import { airs, airsShort, pageDay } from "$lib/updates/logic";
  import { openTitle } from "./open.svelte";
  import Shelf from "./Shelf.svelte";
  import Tile from "./Tile.svelte";

  const HAD = "had.airing"; // so many aired the last time: their places are held until the list is here
  const had = () => { try { return +(localStorage.getItem(HAD) ?? 0); } catch { return 0; } };
  let now = $state(new Date());
  let got = $state.raw(earlyList<Airs>("airing"));
  let failed = $state(false);
  let asking = false, tried = 0;
  const today = $derived(pageDay(now)); // a day begins at 05:00, as in the engine
  const list = $derived(got?.day === today ? got.list : failed ? [] : undefined);
  const wait = had();

  $effect(() => { const t = setInterval(() => (now = new Date()), 60_000); return () => clearInterval(t); });
  $effect(() => { void now; if (got?.day !== today) void ask(); }); // looked at each minute: the day may be over, or the internet back
  async function ask() {
    if (asking || Date.now() - tried < 300_000) return;
    asking = true; tried = Date.now();
    try { got = await firstRead("airing", read); failed = got.day !== today; localStorage.setItem(HAD, String(got.list.length)); }
    catch { failed = true; } // no internet: the row stays away
    asking = false;
  }
</script>

{#snippet tile(a: Air)}
  <Tile title={a.title} kind="anime" label="{a.title}, {airs(a, now)}" note={airsShort(a, now)} still grow="airing:{a.title}" onopen={() => openTitle(a.title, "anime", a.url, `airing:${a.title}`, a.picture)}>
    {#snippet pic()}{#if a.picture}<img src={url(a.picture)} alt="" draggable="false" decoding="async" loading="lazy" />{:else}<b>{a.title}</b>{/if}{/snippet}
  </Tile>
{/snippet}
{#if list ? list.length : wait}<Shelf title="Airing today" keep="watch.airing" items={list} id={(a) => a.url} {tile} row wide plain {wait} d={100} />{/if}

<style>
  b { display: grid; place-items: center; height: 100%; padding: 10px; font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; font-size: 21px; line-height: 1.1; text-align: center; overflow-wrap: anywhere; color: var(--ink-soft); }
</style>
