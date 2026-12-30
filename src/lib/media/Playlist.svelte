<!-- One playlist in place of the page of Music. Songs that are here play from a press; one without a file waits, with the places that have it. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { onPhone } from "$lib/phone";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { near } from "./near";
  import { many } from "./channels-logic";
  import Ideas from "./Ideas.svelte";
  import ListCover from "./ListCover.svelte";
  import { listId, mine, type Brought } from "./mine.svelte";
  import { player } from "./own.svelte";
  import { menuAt, type Act, type Menu } from "./PicMenu.svelte";
  import { findOwn, placesFor, trackOf, type Item, type Own, type Playlist } from "./playlist-logic";

  let { list, onmenu, onrename, onname, ongone }: { list: Playlist; onmenu: (m: Menu | undefined) => void; onrename: () => void; /** one of its songs gets another name */ onname: (s: Own) => void; /** it was deleted */ ongone: () => void } = $props();
  const files = $derived(mine.filesOf(list)), album = $derived(mine.albumOf(list, files));
  const here = $derived(album.songs.length), away = $derived(list.songs.length - here), known = $derived(!!mine.shelf);
  const on = $derived(player.has(listId(list.id))), now = $derived(on ? player.song?.path : undefined);
  let show = $state<"all" | "here" | "away">("all"), shown = $state(80);
  const part = $derived(away && here ? show : "all");
  /** `at` is its place among the songs that can play. `id` stays with the song when lines move, so the right row glides or goes. */
  const rows = $derived.by(() => { let at = 0; const seen = new Map<string, number>(); return list.songs.map((song, i) => { const twice = seen.get(song.raw) ?? 0; seen.set(song.raw, twice + 1); return { id: `${twice}${song.raw}`, song, n: i + 1, file: files[i], at: files[i] ? at++ : -1 }; }).filter((r) => part === "all" || (part === "here") === !!r.file); });

  const nameOf = (r: { song: Item; file?: Own }) => (r.file?.was ? r.file.title : r.song.title);
  function press(r: { file?: Own; at: number }) { if (r.file && r.file.path === now) player.toggle(); else player.open(album, r.at); }
  function keys(e: KeyboardEvent) {
    const all = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>(".song, .get")], i = all.indexOf(e.target as HTMLElement);
    const to = ({ ArrowUp: i - 1, ArrowDown: i + 1, Home: 0, End: all.length - 1 } as Record<string, number>)[e.key];
    if (to === undefined || i < 0 || e.ctrlKey || e.altKey || e.shiftKey) return;
    e.preventDefault();
    all[to]?.focus();
  }

  // ---- What a song and the playlist offer ----

  const open = (url: string) => invoke("music_open", { url }).catch((e) => (mine.problem = String(e)));
  const places = (s: Item): Act[] => placesFor(s).map((p) => ({ label: p.label, run: () => open(p.url) }));
  const change = (e: MouseEvent, s: Item, n: number) => onmenu(menuAt(e, `Change ${s.title}`, [
    ...(files[n - 1] ? [{ label: "Play next", run: () => player.playNext([files[n - 1]!]) }] : []),
    ...(n > 1 ? [{ label: "Move up", run: () => mine.moveSong(list.id, s, -1) }, { label: "Move to the top", run: () => mine.moveSong(list.id, s, -Infinity) }] : []),
    ...(n < list.songs.length ? [{ label: "Move down", run: () => mine.moveSong(list.id, s, 1) }] : []),
    ...(files[n - 1] ? [{ label: "Rename…", run: () => onname(files[n - 1]!) }] : []),
    { label: "Remove", run: () => mine.takeSong(list.id, s) },
  ], true));
  const all = (e: MouseEvent) => onmenu(menuAt(e, `Change ${list.name}`, [
    ...(list.from ? [{ label: "Open on YouTube Music", run: () => open(list.from) }] : []),
    { label: "Rename…", run: onrename },
    { label: "Delete playlist", run: async () => { if (await mine.deleteList(list)) ongone(); } },
  ], true));

  /** Songs that came into the list on YouTube since then go under the last one. Nothing is taken out here. */
  let looking = $state(false), said = $state("");
  async function look() {
    if (looking) return;
    looking = true; said = "";
    const got = await invoke<Brought>("music_link_look", { url: list.from }).catch((e) => { said = String(e); return undefined; });
    if (got) {
      const had = new Set(list.songs.map((s) => s.link)), fresh = got.songs.filter((s) => !had.has(s.link));
      if (!fresh.length) said = "No new songs there."; else await mine.addTo(list.id, fresh);
    }
    looking = false;
  }

  // ---- Adding your own songs ----

  let words = $state(""), field = $state<HTMLInputElement>();
  let adding = $state(untrack(() => !list.songs.length));
  const inIt = $derived(new Set(files.map((f) => f?.path)));
  const found = $derived(findOwn(mine.own.all, words, 30).filter((s) => !inIt.has(s.path)).slice(0, 8));
  async function add(s: Own) { await mine.addTo(list.id, [trackOf(s)]); field?.focus(); }
</script>

<div class="songs card">
  <header>
    <div class="pic"><ListCover {files} name={list.name} grow={listId(list.id)} /></div>
    <div class="what" data-line>
      <h2>{list.name}</h2>
      <p class="n">{many(list.songs.length, "song")}{#if known && away}, {here ? `${here} on this computer` : "none on this computer yet"}{/if}</p>
      <div class="acts">
        <button class="btn pri" disabled={!here} onclick={() => (on ? player.toggle() : player.open(album))}>{#if on && player.playing}Pause{:else if on}Go on{:else}Play{/if}</button>
        <button class="btn" disabled={!here} onclick={() => player.open(album, undefined, true)}>Shuffle</button>
        <button class="btn" aria-expanded={adding} onclick={() => { adding = !adding; words = ""; }}>Add songs</button>
        {#if list.from && !onPhone()}<button class="btn" disabled={looking} onclick={look}>{looking ? "Looking…" : "Look for new songs"}</button>{/if}
        <button class="btn dots" aria-haspopup="menu" aria-label="Change {list.name}" onclick={all}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8h.01M8 8h.01M12.5 8h.01" /></svg></button>
      </div>
    </div>
  </header>
  {#if said}<p class="said" role="status">{said}</p>{/if}
  {#if on && player.problem}<p class="problem" role="alert">{player.problem}</p>{/if}
  {#if adding}
    <div class="find">
      <!-- svelte-ignore a11y_autofocus -->
      <input class="field" autofocus bind:this={field} bind:value={words} placeholder="Find one of your songs" aria-label="Find one of your songs to add" autocomplete="off" spellcheck="false" onkeydown={(e) => { if (e.key === "Enter" && found[0]) { e.preventDefault(); add(found[0]); } else if (e.key === "Escape") { e.preventDefault(); if (words) words = ""; else adding = false; } }} />
      {#if words.trim()}
        <ul>
          {#each found as s (s.path)}<li><span class="t">{s.title}</span><span class="a">{s.artist}</span><button class="btn sm" aria-label="Add {s.title}" onclick={() => add(s)}>Add</button></li>{/each}
          {#if !found.length}<li class="none">None of your songs that is not here already.</li>{/if}
        </ul>
      {/if}
    </div>
  {/if}
  {#if known && here && away}<div class="part"><Segmented label="Which songs" options={[{ v: "all", label: "All" }, { v: "here", label: `Here ${here}` }, { v: "away", label: `Missing ${away}` }]} value={show} onchange={(v: typeof show) => { show = v; shown = 80; }} /></div>{/if}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <ol onkeydown={keys} style:--n={String(list.songs.length).length}>
    {#each rows.slice(0, shown) as r (r.id)}
      <li class:away={known && !r.file} oncontextmenu={(e) => change(e, r.song, r.n)}>
        {#snippet words2()}
          <span class="i">{#if r.file && r.file.path === now}<svg viewBox="0 0 16 16" aria-hidden="true"><path d={player.playing ? "M4 3.2h2.8v9.6H4zM9.2 3.2H12v9.6H9.2z" : "M5 3.2v9.6L12.6 8z"} /></svg>{:else}{r.n}{/if}</span>
          <span class="t">{nameOf(r)}</span><span class="a">{r.song.artist}</span>
        {/snippet}
        {#if r.file}<button class="song" class:on={r.file.path === now} aria-current={r.file.path === now ? "true" : undefined} aria-label="{r.file.path === now && player.playing ? "Pause" : "Play"} {r.song.title}" onclick={() => press(r)}>{@render words2()}</button>{#if away}<span class="hold"></span>{/if}
        {:else}<span class="song">{@render words2()}</span>{#if known}<button class="btn sm get" aria-haspopup="menu" aria-label="Get {r.song.title}" onclick={(e) => onmenu(menuAt(e, `Get ${r.song.title}`, places(r.song), true))}>Get it</button>{/if}{/if}
        <button class="more-of" aria-haspopup="menu" aria-label="Change {r.song.title}" onclick={(e) => change(e, r.song, r.n)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8h.01M8 8h.01M12.5 8h.01" /></svg></button>
      </li>
    {/each}
    {#if rows.length > shown}{#key shown}<li class="more" use:near={() => (shown += 80)}></li>{/key}{/if}
  </ol>
</div>
{#if list.songs.length >= 3 && !onPhone()}<Ideas {list} />{/if}

<style>
  .songs { padding: 20px 20px 14px; }
  header { display: flex; align-items: flex-end; gap: 28px; margin-bottom: 24px; }
  .pic { flex: none; width: 200px; border-radius: 16px; box-shadow: var(--shadow); }
  .what { min-width: 0; }
  h2 { margin: 0; font-size: 34px; font-weight: 700; letter-spacing: -0.02em; line-height: 1.15; text-wrap: balance; overflow-wrap: anywhere; }
  p { margin: 4px 0 0; font-size: 17px; }
  .n { font-size: 14.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .acts { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 16px; }
  .acts .btn { min-height: 42px; }
  .acts .btn:not(.dots) { min-width: 96px; }
  .dots { width: 42px; padding: 0; display: grid; place-items: center; }
  .dots svg, .more-of svg { width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; }
  .problem, .said { margin: 0 0 12px; font-size: 14.5px; }
  .problem { color: var(--accent); }
  .said { color: var(--ink-soft); }
  .find { max-width: 620px; margin-bottom: 18px; }
  .find input { width: 100%; min-height: 42px; padding: 6px 16px; border-radius: 999px; }
  .find ul { list-style: none; margin: 8px 0 0; padding: 0 6px; }
  .find li { display: flex; align-items: center; gap: 14px; min-height: 46px; }
  .none { color: var(--ink-soft); }
  .part { width: fit-content; max-width: 100%; margin-bottom: 14px; }
  ol { list-style: none; margin: 0 -10px; padding: 0; max-width: 960px; }
  ol li { display: flex; align-items: center; gap: 6px; }
  li + li { border-top: 1px solid var(--card-line); }
  .song { flex: 1; min-width: 0; display: flex; align-items: center; gap: 14px; min-height: 46px; padding: 6px 14px 6px 10px; border-radius: 12px; text-align: left; }
  button.song:active { background: var(--hover); }
  .away .song { color: var(--ink-soft); }
  .i { flex: none; width: calc(max(2, var(--n)) * 1ch); text-align: right; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .i svg { width: 14px; height: 14px; fill: var(--accent); vertical-align: -1px; }
  .t { flex: 1 1 60%; min-width: 0; font-weight: 600; overflow-wrap: anywhere; }
  .on .t { color: var(--accent); font-weight: 700; }
  .a { flex: 0 1 40%; min-width: 0; font-size: 14px; color: var(--ink-soft); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .get, .hold { flex: none; width: 76px; } /* the artists stand under each other */
  .more-of { flex: none; display: grid; place-items: center; width: 36px; height: 36px; border-radius: 50%; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { button.song:hover, .more-of:hover { background: var(--hover); } }
  .more { height: 1px; border: 0; }
  @media (max-width: 720px) {
    .songs { padding: 14px 14px 10px; }
    header { flex-wrap: wrap; gap: 14px 16px; margin-bottom: 18px; }
    .what { display: contents; }
    .pic { width: 88px; border-radius: 12px; }
    h2 { flex: 1; align-self: center; font-size: 23px; }
    .n { order: 1; flex: 1 1 100%; margin: 0; }
    .acts { order: 2; margin-top: 0; }
    .acts .btn, .btn.sm { min-height: 44px; }
    .acts .btn:not(.dots) { min-width: 84px; }
    .song { gap: 10px; min-height: 52px; flex-wrap: wrap; row-gap: 0; padding-right: 4px; }
    .song .t { flex: 1 1 calc(100% - 4ch); }
    .song .a { flex: 1 1 100%; padding-left: calc(max(2, var(--n)) * 1ch + 10px); }
    .find input { min-height: 46px; font-size: 16px; }
    .more-of { width: 44px; height: 44px; }
    .hold { display: none; }
    .get { width: auto; }
  }
</style>
