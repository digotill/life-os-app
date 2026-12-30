<!-- One album, or all songs, in place of the page of Music: its cover and its songs in order. A press on a song plays from there. -->
<script lang="ts">
  import { near } from "./near";
  import { many } from "./channels-logic";
  import { player, type Album, type Song } from "./own.svelte";
  import { url } from "./library";
  import Sleeve from "./Sleeve.svelte";

  let { album, onadd, bare = false }: { album: Album; /** only its songs, without the cover and the name */ bare?: boolean; /** the menu of the playlists, for these songs */ onadd: (e: MouseEvent, songs: Song[]) => void } = $props();
  let shown = $state(80); // more are built as the end comes near
  const mine = $derived(player.has(album.id));
  const now = $derived(mine ? player.song?.path : undefined);

  function press(i: number) { if (album.songs[i].path === now) player.toggle(); else player.open(album, i); }
  /** Up and Down go from song to song. */
  function keys(e: KeyboardEvent) {
    const all = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>(".song")], i = all.indexOf(e.target as HTMLElement);
    const to = ({ ArrowUp: i - 1, ArrowDown: i + 1, Home: 0, End: all.length - 1 } as Record<string, number>)[e.key];
    if (to === undefined || i < 0 || e.ctrlKey || e.altKey || e.shiftKey) return;
    e.preventDefault();
    all[to]?.focus();
  }
</script>

<div class="songs card">
  {#if !bare}<header>
    <div class="pic"><Sleeve name={album.name} src={album.cover && url(album.cover)} grow={album.id ? `album:${album.id}` : undefined} /></div>
    <div class="what" data-line>
      <h2>{album.name}</h2>
      <p>{album.by}</p>
      <p class="n">{many(album.songs.length, "song")}</p>
      <div class="acts">
        <button class="btn pri" onclick={() => (mine ? player.toggle() : player.open(album))}>{#if mine && player.playing}Pause{:else if mine}Go on{:else}Play{/if}</button>
        <button class="btn" onclick={() => player.open(album, undefined, true)}>Shuffle</button>
        <button class="btn" aria-haspopup="menu" onclick={(e) => onadd(e, album.songs)}>Add to playlist</button>
      </div>
    </div>
  </header>{/if}
  {#if mine && player.problem}<p class="problem" role="alert">{player.problem}</p>{/if}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <ol onkeydown={keys} style:--n={String(album.songs.length).length}>
    {#each album.songs.slice(0, shown) as s, i (s.path)}
      <li oncontextmenu={(e) => onadd(e, [s])}><button class="song" class:on={s.path === now} aria-current={s.path === now ? "true" : undefined} aria-label="{s.path === now && player.playing ? "Pause" : "Play"} {s.title}" onclick={() => press(i)}>
        <span class="i">{#if s.path === now}<svg viewBox="0 0 16 16" aria-hidden="true"><path d={player.playing ? "M4 3.2h2.8v9.6H4zM9.2 3.2H12v9.6H9.2z" : "M5 3.2v9.6L12.6 8z"} /></svg>{:else}{i + 1}{/if}</span>
        <span class="t">{s.title}</span>
        {#if s.artist && s.artist !== album.by}<span class="a">{s.artist}</span>{/if}
      </button><button class="plus" aria-haspopup="menu" aria-label="Add {s.title} to a playlist" onclick={(e) => onadd(e, [s])}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3.4v9.2M3.4 8h9.2" /></svg></button></li>
    {/each}
    {#if album.songs.length > shown}{#key shown}<li class="more" use:near={() => (shown += 80)}></li>{/key}{/if}
  </ol>
</div>

<style>
  .songs { padding: 20px 20px 14px; } /* bare, its lines were lost on the cracks of a wallpaper */
  header { display: flex; align-items: flex-end; gap: 28px; margin-bottom: 24px; }
  .pic { flex: none; width: 200px; border-radius: 16px; box-shadow: var(--shadow); }
  .what { min-width: 0; }
  h2 { margin: 0; font-size: 34px; font-weight: 700; letter-spacing: -0.02em; line-height: 1.15; text-wrap: balance; overflow-wrap: anywhere; }
  p { margin: 4px 0 0; font-size: 17px; }
  .n { font-size: 14.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .acts { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 16px; }
  .acts .btn { min-height: 42px; min-width: 96px; }
  .problem { margin: 0 0 12px; font-size: 14.5px; color: var(--accent); }
  ol { list-style: none; margin: 0 -10px; padding: 0; max-width: 880px; }
  li + li { border-top: 1px solid var(--card-line); }
  li { display: flex; align-items: center; gap: 6px; }
  .song { flex: 1; min-width: 0; display: flex; align-items: center; gap: 14px; min-height: 46px; padding: 6px 14px 6px 10px; border-radius: 12px; text-align: left; }
  .song:active, .song:hover, .plus:hover { background: var(--hover); }
  .plus { flex: none; display: grid; place-items: center; width: 36px; height: 36px; border-radius: 50%; color: var(--ink-soft); }
  .plus svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .i { flex: none; width: calc(max(2, var(--n)) * 1ch); text-align: right; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .i svg { width: 14px; height: 14px; fill: var(--accent); vertical-align: -1px; }
  .t { flex: 1 1 60%; min-width: 0; font-weight: 600; overflow-wrap: anywhere; }
  .on .t { color: var(--accent); font-weight: 700; }
  .a { flex: 0 1 40%; min-width: 0; font-size: 14px; color: var(--ink-soft); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .more { height: 1px; border: 0; }
  @media (max-width: 720px) {
    .songs { padding: 14px 14px 10px; }
    header { gap: 16px; margin-bottom: 18px; }
    .pic { width: 116px; border-radius: 12px; }
    h2 { font-size: 23px; }
    p { font-size: 15px; }
    .acts { margin-top: 10px; }
    .acts .btn { min-width: 84px; min-height: 44px; }
    .song { gap: 10px; min-height: 48px; }
    .plus { width: 44px; height: 44px; }
  }
</style>
