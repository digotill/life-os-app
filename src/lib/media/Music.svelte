<!-- Media > Music, in the shape of the other pages of Media: what plays on top, then a row for each kind there is.
     Start opens a link in its app or in the browser. Your own songs and the stations play here (own.svelte.ts), also when the page is left.
     An album opens in place of the page; Back and Escape close it. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { leftAt, swap } from "$lib/motion";
  import { onPhone } from "$lib/phone";
  import { closes } from "$lib/shell/first.svelte";
  import { onBack } from "$lib/ui/back";
  import { inner } from "./dialog";
  import { many } from "./channels-logic";
  import { url } from "./library";
  import Line from "./Line.svelte";
  import MusicBox, { type Ask } from "./MusicBox.svelte";
  import { mine, type Link, type Lists } from "./mine.svelte";
  import NowBanner from "./NowBanner.svelte";
  import { takes } from "./open.svelte";
  import { now } from "./now.svelte";
  import { player, type Album, type Station } from "./own.svelte";
  import PicMenu, { menuAt, type Menu } from "./PicMenu.svelte";
  import Shelf from "./Shelf.svelte";
  import Sleeve from "./Sleeve.svelte";
  import Songs from "./Songs.svelte";
  import Tile from "./Tile.svelte";

  const laptop = !onPhone();
  let problem = $state("");
  // How many each row had last time, so the page holds their places.
  const had: Record<string, number> = (() => { try { return JSON.parse(localStorage.getItem("music.held") ?? "{}") ?? {}; } catch { return {}; } })();
  $effect(() => {
    if (!mine.lists || !mine.shelf) return;
    localStorage.setItem("music.held", JSON.stringify({ plays: now.known ? +!!now.one : had.plays, links: mine.lists.links.length, albums: mine.shelf.albums.length, stations: mine.lists.stations.length }));
  });
  const load = () => { mine.loadLists(true); mine.loadSongs(); };
  $effect(() => {
    load();
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });
  const links = $derived(mine.lists?.links), stations = $derived(mine.lists?.stations), albums = $derived(mine.shelf?.albums);
  const row = (list: unknown[] | undefined, was: number) => (list ? list.length > 0 : was > 0);

  // ---- An album ----

  let open = $state<string>(); // its id; "" is all songs
  const album = $derived(open === undefined ? undefined : open === "" ? mine.every : albums?.find((a) => a.id === open));
  let box = $state<HTMLElement>();
  let from = ""; // the page that asked for this album: Back leads there
  const go = (to: string | undefined) => swap(async () => {
    from = "";
    const was = open;
    open = to;
    await tick();
    if (to === undefined && was !== undefined) requestAnimationFrame(() => box?.querySelector<HTMLElement>(was ? `[data-album="${CSS.escape(was)}"] .open` : "[data-all]")?.focus({ preventScroll: true }));
  });
  $effect(() => (open === undefined ? undefined : onBack(back)));
  closes(() => open !== undefined, () => go(undefined));
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented || open === undefined || document.querySelector("[role=dialog]:not([inert] *)")) return;
    e.preventDefault();
    back();
  }

  takes("/media/music", (id, of) => { if (!mine.shelf) return false; if (albums?.some((a) => a.id === id)) { open = id; from = of; } return true; });
  async function back() {
    if (!from) return void go(undefined);
    const to = from;
    from = "";
    await goto(to);
    open = undefined;
  }

  // ---- The tiles ----

  let ask = $state<Ask>(), menu = $state<Menu>(), opener: HTMLElement | null = null;
  const start = (a: Ask) => { opener = document.activeElement as HTMLElement | null; ask = a; };
  let opened = $state("");
  async function launch(l: Link) {
    problem = "";
    try { await invoke("music_open", { url: l.url }); opened = l.url; setTimeout(() => { if (opened === l.url) opened = ""; }, 4000); } catch (e) { problem = `${l.name} did not open. ${e}`; }
  }
  /** What a right click on a tile offers, and its button "Change". */
  function change(e: MouseEvent, of: Link | Station, kind: keyof Lists) {
    const all: { url: string }[] = mine.lists?.[kind] ?? [], i = all.findIndex((x) => x.url === of.url);
    menu = menuAt(e, `Change ${of.name}`, [
      { label: "Rename…", run: () => start({ what: "name", of, kind }) },
      ...(i > 0 ? [{ label: "Move left", run: () => mine.move(of.url, kind, -1) }] : []),
      ...(i < all.length - 1 ? [{ label: "Move right", run: () => mine.move(of.url, kind, 1) }] : []),
      { label: "Remove", run: () => mine.remove(of.url, kind) },
    ], true);
  }
  const tune = (s: Station) => (player.has("radio", s.url) ? player.toggle() : player.tune(s));
</script>

<svelte:window onkeydown={key} />

<h1 class="sr">Your music</h1>
{#if album}
  <section class="whole" use:inner={{ was: leftAt(), grow: open && `album:${open}` }} aria-label={album.name} data-tell="The songs of one album, in order.">
    <button class="btn sm back" onclick={back}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>
    <Songs {album} />
  </section>
{:else}
  <div bind:this={box}>
    <Line tell="Add a link, a radio station or a folder with songs.">
      <button class="btn" onclick={() => start({ what: "link" })}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>Add a link</button>
      {#if laptop}
        <button class="btn" onclick={() => start({ what: "station" })}>Find a station</button>
        <a class="btn" href="/settings#music">{mine.shelf && !mine.shelf.folders ? "Choose a folder with songs" : "Folders with songs"}</a>
      {/if}
    </Line>
    <NowBanner tall={!!had.plays} />
    {#if problem || mine.problem}<p class="problem" role="alert">{problem || mine.problem}</p>{/if}

    {#snippet linked(l: Link)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div oncontextmenu={(e) => change(e, l, "links")}><Tile title={l.name} note={opened === l.url ? "Opening…" : l.service} label="Open {l.name} in {l.service}" onopen={() => launch(l)} square>
        {#snippet pic()}<Sleeve name={l.name} like="tape" src={l.art && url(l.art)} />{/snippet}
        {#snippet acts()}<button class="btn sm" aria-haspopup="menu" aria-label="Change {l.name}" onclick={(e) => change(e, l, "links")}>Change</button>{/snippet}
      </Tile></div>
    {/snippet}
    {#snippet station(s: Station)}
      {@const on = player.has("radio", s.url) && player.playing}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div oncontextmenu={(e) => change(e, s, "stations")}><Tile title={s.name} note={on ? (player.waiting ? "Waiting…" : "Playing") : [s.country, s.kind].filter(Boolean).join(", ")} label="{on ? "Pause" : "Play"} {s.name}" onopen={() => tune(s)} square>
        {#snippet pic()}<Sleeve name={s.name} like="radio" />{/snippet}
        {#snippet acts()}<button class="btn sm" aria-haspopup="menu" aria-label="Change {s.name}" onclick={(e) => change(e, s, "stations")}>Change</button>{/snippet}
      </Tile></div>
    {/snippet}
    {#snippet sleeve(a: Album)}
      {@const mineNow = player.has("songs", a.id)}
      <div data-album={a.id}>
        <Tile title={a.name} note={mineNow && player.playing ? "Playing" : a.by || many(a.songs.length, "song")} label="Open {a.name}" onopen={() => go(a.id)} square still>
          {#snippet pic()}<Sleeve name={a.name} src={a.cover && url(a.cover)} grow="album:{a.id}" />{/snippet}
          {#snippet acts()}<button class="btn sm" aria-label="{mineNow && player.playing ? "Pause" : "Play"} {a.name}" onclick={() => (mineNow ? player.toggle() : player.open(a))}>{mineNow && player.playing ? "Pause" : "Play"}</button>{/snippet}
        </Tile>
      </div>
    {/snippet}

    {#if row(links, had.links)}<Shelf title="Start something" keep="music.links" tell="Your playlists, each one opens in its own app." items={links} id={(l) => l.url} tile={linked} row square wait={had.links} d={60} />{/if}
    {#if row(albums, had.albums) || mine.reads}
      <Shelf title="Your albums" keep="music.albums" tell="The albums in your own folders, to play here." items={mine.reads && !albums ? undefined : albums} id={(a) => a.id} tile={sleeve} row square wait={had.albums || 6} d={110}>
        {#snippet add()}{#if mine.reads}<span class="reads" role="status">Reading your songs: {mine.reads.done} of {mine.reads.all}</span>{:else if albums}<button class="btn sm" data-all onclick={() => go("")}>All songs</button>{/if}{/snippet}
      </Shelf>
    {:else if mine.shelf?.folders && !mine.shelf.gone.length}<p class="say">There are no songs in your folders. Life OS plays mp3, m4a, flac, ogg and wav.</p>{/if}
    {#each mine.shelf?.gone ?? [] as f (f)}<p class="say">{f} is not there now. Is its drive plugged in?</p>{/each}
    {#if laptop && row(stations, had.stations)}<Shelf title="Radio" keep="music.radio" tell="The radio stations you kept, to play here." items={stations} id={(s) => s.url} tile={station} row square wait={had.stations} d={160} />{/if}
  </div>
{/if}
{#if ask}<MusicBox {ask} back={() => (opener?.isConnected ? opener : box?.querySelector<HTMLElement>(".line .btn"))} onclose={() => (ask = undefined)} />{/if}
{#if menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/if}

<style>
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .back { margin-bottom: 18px; }
  .problem { margin: 0 0 18px; color: var(--accent); overflow-wrap: anywhere; }
  .say { max-width: 70ch; margin: 0 0 26px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .reads { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
</style>
