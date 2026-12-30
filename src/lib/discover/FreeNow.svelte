<!-- Games > Discover: new games that stay free. What Epic gives away this week stands in "Free or half price" (discover.rs), so it is not here again.
     A press opens the page where one gets it. The background process asks for them (freegames.rs); the shelf only shows the saved answer. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onDestroy } from "svelte";
  import { openLink } from "$lib/home/home";
  import { url } from "$lib/media/library";
  import Shelf from "$lib/media/Shelf.svelte";
  import Tile from "$lib/media/Tile.svelte";
  import { remember, sameOr } from "$lib/remember";

  type Card = { title: string; until: string; kind: string; url: string; pic: string };
  let { onproblem }: { onproblem: (text: string) => void } = $props();
  const kept: { list?: Card[] } = remember("discover.free", () => ({ list }));
  let list = $state.raw<Card[] | undefined>(kept.list);
  // How many there were last time, so what is under it stands still while it is read.
  const was = Number(localStorage.getItem("free.held")) || 0;
  let gone = false, timer: ReturnType<typeof setTimeout>, tries = 0;
  onDestroy(() => { gone = true; clearTimeout(timer); });
  async function read() {
    const got = await invoke<Card[] | null>("free_games").catch(() => null); // without it the page is as it was before
    if (gone) return;
    if (!got) { if (tries++ < 5) timer = setTimeout(read, 4000); else list ??= []; return; }
    list = sameOr(list, got.filter((c) => !c.until)) as Card[];
    localStorage.setItem("free.held", String(list.length));
  }
  $effect(() => { void read(); window.addEventListener("focus", read); return () => window.removeEventListener("focus", read); });
  const note = (c: Card) => c.kind || "Stays free";
  const open = (link: string) => openLink(link).catch((e) => onproblem(String(e)));
</script>

{#if list?.length || (!list && was)}
  <Shelf title="Free" it="to play" keep="discover.free" items={list} id={(c) => c.title} row wide wait={was}>
    {#snippet add()}<button class="from" onclick={() => open("https://www.freetogame.com/")}>With FreeToGame.com</button>{/snippet}
    {#snippet tile(c)}
      <Tile title={c.title} label="Get {c.title}, {note(c)}" note={note(c)} still onopen={() => open(c.url)}>
        {#snippet pic()}{#if c.pic}<img src={url(c.pic)} alt="" draggable="false" decoding="async" loading="lazy" />{:else}<b>{c.title}</b>{/if}{/snippet}
      </Tile>
    {/snippet}
  </Shelf>
{/if}

<style>
  .from { min-height: 32px; font-size: 14px; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .from:hover { color: var(--accent); } }
  b { display: grid; place-items: center; height: 100%; padding: 10px; font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; font-size: 22px; line-height: 1.1; text-align: center; overflow-wrap: anywhere; color: var(--ink-soft); }
  @media (max-width: 720px) { .from { min-height: 44px; } }
</style>
