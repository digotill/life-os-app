<!-- Music, in the shape of the pages of Media: what plays on top, then a row for each kind there is.
     Start opens a link in its app or in the browser. Your own songs play here (own.svelte.ts), also when the page is left.
     An album or a playlist opens in place of the page; Back and Escape close it. -->
<script lang="ts">
  import { tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { leftAt, swap } from "$lib/motion";
  import { inDialog } from "$lib/idle/dialogs";
  import { onPhone } from "$lib/phone";
  import { closes } from "$lib/shell/first.svelte";
  import { onBack } from "$lib/ui/back";
  import { inner } from "./dialog";
  import { many } from "./channels-logic";
  import { url } from "./library";
  import Line from "./Line.svelte";
  import MusicFolders from "./MusicFolders.svelte";
  import MusicBox, { type Ask } from "./MusicBox.svelte";
  import ListCover from "./ListCover.svelte";
  import { listId, mine, type Link } from "./mine.svelte";
  import NowBanner from "./NowBanner.svelte";
  import { now } from "./now.svelte";
  import { player, type Album, type Song } from "./own.svelte";
  import PicMenu, { menuAt, type Menu } from "./PicMenu.svelte";
  import Playlist from "./Playlist.svelte";
  import { findOwn, hasWords, isLiked, placesFor, type Playlist as List } from "./playlist-logic";
  import { heard, lastHeard } from "./lately";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import Unfold from "$lib/ui/Unfold.svelte";
  import SearchField from "./SearchField.svelte";
  import Shelf from "./Shelf.svelte";
  import Sleeve from "./Sleeve.svelte";
  import Songs from "./Songs.svelte";
  import Tile from "./Tile.svelte";

  const laptop = !onPhone();
  let problem = $state("");
  // How many each row had last time, so the page holds their places.
  const had: Record<string, number> = (() => { try { return JSON.parse(localStorage.getItem("music.held") ?? "{}") ?? {}; } catch { return {}; } })();
  $effect(() => {
    if (!mine.lists || !mine.shelf || !mine.playlists) return;
    localStorage.setItem("music.held", JSON.stringify({ plays: now.known ? +!!now.one : had.plays, links: mine.lists.links.length, albums: mine.shelf.albums.length, playlists: mine.playlists.length }));
  });
  const load = () => { mine.loadPlaylists(); mine.loadLists(true); mine.loadSongs(); };
  $effect(() => {
    load();
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });
  const links = $derived(mine.lists?.links), playlists = $derived(mine.playlists && [...mine.playlists].sort((a, b) => +isLiked(b) - +isLiked(a))), albums = $derived(mine.shelf?.albums);
  const row = (list: unknown[] | undefined, was: number) => (list ? list.length > 0 : was > 0);

  // ---- What was played lately ----

  /** Read when the page comes, and again when an album is closed: no tile moves under the mouse that pressed it. */
  let last = $state.raw(lastHeard());
  type Any = { id: string; list?: List; link?: Link; album?: Album };
  const every = $derived<Any[]>([...(playlists ?? []).map((l) => ({ id: listId(l.id), list: l })), ...(links ?? []).map((l) => ({ id: l.url, link: l })), ...(albums ?? []).map((a) => ({ id: a.id, album: a }))]);
  /** With few things all of them are in sight anyway, and a row of the same ones would stand there twice. */
  const lately = (on: boolean) => setPref("musicLately", on).catch((e) => (problem = String(e)));
  const latest = $derived(every.length > 12 ? last.flatMap((id) => every.find((x) => x.id === id) ?? []) : []);

  // ---- The search ----

  let q = $state("");
  const words = $derived(q.trim());
  const songs = $derived(words ? findOwn(mine.own.all, words, 60) : []);
  const found = $derived<Album>({ id: `find:${words}`, name: `Songs with ${words}`, by: "", cover: "", songs });
  const things = $derived(words ? every.filter((x) => (x.list ? hasWords(words, x.list.name) : x.link ? hasWords(words, x.link.name) : hasWords(words, x.album!.name, x.album!.by))) : []);
  /** Enter goes to the first thing that was found. */
  const first = () => box?.querySelector<HTMLElement>(".found .open, .found .song, .found .btn")?.focus();

  // ---- An album or a playlist ----

  let open = $state<string>(); // its id, that of a playlist begins with "list:"; "" is all songs
  const album = $derived(open === undefined ? undefined : open === "" ? mine.every : albums?.find((a) => a.id === open));
  const list = $derived(playlists?.find((l) => listId(l.id) === open));
  let box = $state<HTMLElement>();
  const go = (to: string | undefined) => swap(async () => {
    const was = open;
    mine.note = "";
    open = to;
    last = lastHeard();
    await tick();
    if (to === undefined && was !== undefined) requestAnimationFrame(() => box?.querySelector<HTMLElement>(was ? `[data-album="${CSS.escape(was)}"] .open, [data-list="${CSS.escape(was)}"] .open` : "[data-all]")?.focus({ preventScroll: true }));
  });
  $effect(() => (open === undefined ? undefined : onBack(() => go(undefined))));
  closes(() => open !== undefined, () => go(undefined));
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented || open === undefined || document.querySelector("[role=dialog]:not([inert] *)")) return;
    e.preventDefault();
    go(undefined);
  }

  // Covers from the web come one after another, for albums whose songs hold none.
  $effect(() => { const off = listen("music-sleeves", () => void mine.loadSongs()); return () => void off.then((f) => f()); });
  /** A wrong one goes to the bin, and the album gets none by itself again. */
  const bare = (a: Album) => invoke("cover_remove", { slug: a.web, wide: false }).then(() => mine.loadSongs(), (e) => (problem = String(e)));

  // ---- The tiles ----

  let ask = $state<Ask>(), menu = $state<Menu>(), opener: HTMLElement | null = null;
  const start = (a: Ask) => { opener = document.activeElement as HTMLElement | null; ask = a; };
  let opened = $state("");
  async function launch(l: Link) {
    problem = "";
    try { await invoke("music_open", { url: l.url }); opened = l.url; heard(l.url); setTimeout(() => { if (opened === l.url) opened = ""; }, 4000); } catch (e) { problem = `${l.name} did not open. ${e}`; }
  }
  /** What a right click on a link offers, and its button "Change". */
  function change(e: MouseEvent, of: Link) {
    const all = links ?? [], i = all.findIndex((x) => x.url === of.url);
    menu = menuAt(e, `Change ${of.name}`, [
      { label: "Rename…", run: () => start({ what: "name", name: of.name, save: (n) => mine.rename(of.url, n) }) },
      ...(i > 0 ? [{ label: "Move left", run: () => mine.move(of.url, -1) }] : []),
      ...(i < all.length - 1 ? [{ label: "Move right", run: () => mine.move(of.url, 1) }] : []),
      { label: "Remove", run: () => mine.remove(of.url) },
    ], true);
  }
  const rename = (l: List) => start({ what: "name", name: l.name, save: (n) => mine.renameList(l.id, n) });
  const changeList = (e: MouseEvent, l: List) => (menu = menuAt(e, `Change ${l.name}`, [{ label: "Rename…", run: () => rename(l) }, { label: "Delete playlist", run: () => mine.deleteList(l) }], true));
  const nameSong = (s: Song) => start({ what: "name", name: s.title, save: (n) => mine.renameSong(s.path, n) });
  /** Into which playlist these songs go. */
  function addTo(e: MouseEvent, songs: Song[]) {
    const own = mine.own.all, tracks = songs.map((s) => ({ title: s.title, artist: s.artist, album: own.find((o) => o.path === s.path)?.album ?? "", link: "" }));
    menu = menuAt(e, "Add to a playlist", [
      { label: "Play next", run: () => player.playNext(songs) },
      ...(tracks.length === 1 ? [{ label: mine.likes(tracks[0]) ? "Take it out of Liked songs" : "Like", run: () => mine.like(tracks[0]) }] : []),
      ...(playlists ?? []).filter((l) => !isLiked(l)).map((l) => ({ label: `Add to ${l.name}`, run: () => mine.addTo(l.id, tracks) })), { label: "New playlist…", run: () => start({ what: "new", songs: tracks }) },
      ...(songs.length === 1 ? [{ label: "Rename…", run: () => nameSong(songs[0]) }] : []),
    ], true);
  }

  // ---- Songs from elsewhere ----

  let said = $state(""), busy = $state(false);
  async function bring() {
    if (busy) return;
    busy = true; problem = "";
    try {
      const n = await inDialog(invoke<{ copied: number; skipped: number; into: string } | null>("music_import"));
      if (n) { said = [n.copied && `${many(n.copied, "song")} copied into ${n.into}.`, n.skipped && `${many(n.skipped, "song")} ${n.skipped === 1 ? "was" : "were"} there already.`].filter(Boolean).join(" "); mine.loadSongs(); }
    } catch (e) { problem = String(e); }
    busy = false;
  }
</script>

<svelte:window onkeydown={key} />

<h1 class="sr">Your music</h1>
{#if album}
  <section class="whole" use:inner={{ was: leftAt(), grow: open && `album:${open}` }} aria-label={album.name}>
    <button class="btn sm back" onclick={() => go(undefined)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>
    {#if mine.problem}<p class="problem pane bare words" role="alert">{mine.problem}</p>{:else if mine.note}<p class="say pane bare words" role="status">{mine.note}</p>{/if}
    <Songs {album} onadd={addTo} />
  </section>
{:else if list}
  <section class="whole" use:inner={{ was: leftAt(), grow: open }} aria-label={list.name}>
    <button class="btn sm back" onclick={() => go(undefined)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>
    {#if mine.problem}<p class="problem pane bare words" role="alert">{mine.problem}</p>{:else if mine.note}<p class="say pane bare words" role="status">{mine.note}</p>{/if}
    {#key list.id}<Playlist {list} onmenu={(m) => (menu = m)} onrename={() => rename(list)} onname={nameSong} ongone={() => go(undefined)} />{/key}
  </section>
{:else}
  <div bind:this={box}>
    <Line>
      <div class="seek"><SearchField bind:q hint="Find a song" label="Find in your music" onenter={first} /></div>
      <button class="btn" onclick={() => start({ what: "new" })}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>New playlist</button>
      {#if laptop}
        <button class="btn" disabled={busy} onclick={bring}>{busy ? "Copying…" : "Import songs"}</button>
        <button class="btn" onclick={() => start({ what: "folders" })}>Folders</button>
      {/if}
    </Line>
    <NowBanner tall={!!had.plays} />
    {#if problem || mine.problem}<p class="problem pane bare words" role="alert">{problem || mine.problem}</p>{/if}
    <Unfold open={!!said}><p class="say pane bare words" role="status">{said}</p></Unfold>
    {#if mine.note}<p class="say pane bare words" role="status">{mine.note}</p>{/if}

    {#snippet linked(l: Link)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div oncontextmenu={(e) => change(e, l)}><Tile title={l.name} note={opened === l.url ? "Opening…" : l.service} label="Open {l.name} in {l.service}" onopen={() => launch(l)} square>
        {#snippet pic()}<Sleeve name={l.name} like="tape" src={l.art && url(l.art)} />{/snippet}
        {#snippet acts()}<button class="btn sm" aria-haspopup="menu" aria-label="Change {l.name}" onclick={(e) => change(e, l)}>Change</button>{/snippet}
      </Tile></div>
    {/snippet}
    {#snippet playlist(l: List)}
      {@const files = mine.filesOf(l)}{@const id = listId(l.id)}{@const on = player.has(id) && player.playing}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div data-list={id} oncontextmenu={(e) => changeList(e, l)}><Tile title={l.name} note={on ? "Playing" : many(l.songs.length, "song")} label="Open {l.name}" onopen={() => go(id)} square still>
        {#snippet pic()}<ListCover {files} name={l.name} grow={id} />{/snippet}
        {#snippet acts()}{#if files.some(Boolean)}<button class="btn sm" aria-label="{on ? "Pause" : "Play"} {l.name}" onclick={() => (player.has(id) ? player.toggle() : player.open(mine.albumOf(l, files)))}>{on ? "Pause" : "Play"}</button>{/if}<button class="btn sm" aria-haspopup="menu" aria-label="Change {l.name}" onclick={(e) => changeList(e, l)}>Change</button>{/snippet}
      </Tile></div>
    {/snippet}
    {#snippet sleeve(a: Album)}
      {@const mineNow = player.has(a.id)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div data-album={a.id} oncontextmenu={(e) => { if (laptop && a.web) menu = menuAt(e, a.name, [{ label: "Take the cover off", run: () => bare(a) }]); }}>
        <Tile title={a.name} note={mineNow && player.playing ? "Playing" : a.by || many(a.songs.length, "song")} label="Open {a.name}" onopen={() => go(a.id)} square still>
          {#snippet pic()}<Sleeve name={a.name} src={a.cover && url(a.cover)} grow="album:{a.id}" />{/snippet}
          {#snippet acts()}<button class="btn sm" aria-label="{mineNow && player.playing ? "Pause" : "Play"} {a.name}" onclick={() => (mineNow ? player.toggle() : player.open(a))}>{mineNow && player.playing ? "Pause" : "Play"}</button>{/snippet}
        </Tile>
      </div>
    {/snippet}

    {#snippet any(x: Any)}{#if x.list}{@render playlist(x.list)}{:else if x.link}{@render linked(x.link)}{:else if x.album}{@render sleeve(x.album)}{/if}{/snippet}

    {#if words}
      <div class="found">
        {#if things.length}<Shelf title="Found" keep="music.found" items={things} id={(x) => x.id} tile={any} row square />{/if}
        {#if songs.length}<Songs album={found} onadd={addTo} bare />{/if}
        <div class="else pane">
          <p role="status">{things.length || songs.length ? "Not the one?" : `Nothing of yours is called “${words}”.`}</p>
          <button class="btn" onclick={() => invoke("music_open", { url: placesFor({ title: words, artist: "", album: "", link: "" })[0].url }).catch((e) => (problem = String(e)))}>Look on YouTube Music</button>
        </div>
      </div>
    {:else}
    {#if latest.length > 1 && prefs.musicLately}
      <Shelf title="Played lately" keep="music.lately" items={latest} id={(x) => x.id} tile={any} row square d={30}>
        {#snippet add()}<button class="btn sm" aria-label="Hide Played lately" onclick={() => lately(false)}>Hide</button>{/snippet}
      </Shelf>
    {/if}
    {#if row(playlists, had.playlists)}<Shelf title="Your playlists" keep="music.playlists" items={playlists} id={(l) => l.id} tile={playlist} row square wait={had.playlists} d={40} />{/if}
    {#if row(links, had.links)}<Shelf title="Your links" keep="music.links" items={links} id={(l) => l.url} tile={linked} row square wait={had.links} d={60} />{/if}
    {#if row(albums, had.albums) || mine.reads}
      <Shelf title="Your albums" keep="music.albums" items={mine.reads && !albums ? undefined : albums} id={(a) => a.id} tile={sleeve} row square wait={had.albums || 6} d={110}>
        {#snippet add()}{#if mine.reads}<span class="reads" role="status">Reading your songs: {mine.reads.done} of {mine.reads.all}</span>{:else if albums}<button class="btn sm" data-all onclick={() => go("")}>All songs</button>{/if}{/snippet}
      </Shelf>
    {:else if mine.shelf?.folders && !mine.shelf.gone.length}<p class="say pane bare words">There are no songs in your folders. Life OS plays mp3, m4a, flac, ogg and wav.</p>
    {:else if laptop && mine.shelf && !mine.shelf.folders}
      <section class="card start" data-tell="Choose a folder with songs, and they play here">
        <h2 class="media-h">Your songs</h2>
        <MusicFolders />
        <div class="web">
          <p>A YouTube playlist brings the names of its songs. A Spotify link becomes a tile that opens Spotify.</p>
          <button class="btn" onclick={() => start({ what: "new", link: true })}>Paste a playlist link</button>
        </div>
      </section>
    {/if}
    {#each mine.shelf?.gone ?? [] as f (f)}<p class="say pane bare words">{f} is not there now. Is its drive plugged in?</p>{/each}
    {#if latest.length > 1 && !prefs.musicLately}<button class="btn sm" onclick={() => lately(true)}>Show Played lately</button>{/if}
    {/if}
  </div>
{/if}
{#if ask}<MusicBox bind:ask back={() => (opener?.isConnected ? opener : box?.querySelector<HTMLElement>(".line .btn"))} onmade={(id) => go(listId(id))} onclose={() => (ask = undefined)} />{/if}
{#if menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/if}

<style>
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .seek { flex: 0 1 300px; }
  @media (min-width: 1284px) and (max-width: 1500px) { :global(.shell.side:not(.whole) .stage:not(.duo) .line) .seek.seek { width: 178px; } } /* three buttons stand beside it */
  .found :global(.songs) { margin-bottom: 16px; }
  .else { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 16px; width: max-content; max-width: 100%; padding: 12px 18px; border-radius: 20px; }
  .else p { margin: 0; color: var(--ink-soft); overflow-wrap: anywhere; }
  .back { margin-bottom: 18px; }
  .problem { margin: 0 0 18px; color: var(--accent); overflow-wrap: anywhere; }
  .say { max-width: 70ch; margin: 0 0 26px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .start { max-width: 620px; padding: 18px 20px 20px; }
  .start h2 { margin-bottom: 10px; }
  .web { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 12px 20px; margin-top: 16px; padding-top: 16px; border-top: 1px solid var(--card-line); }
  .web p { flex: 1 1 260px; margin: 0; color: var(--ink-soft); }
  .web .btn { min-height: 42px; }
  .reads { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
</style>
