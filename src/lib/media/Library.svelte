<!-- The Watch page: his own films, series, anime and YouTube videos from 02_Files\Media, played in the app, in the room that Read and
     Games have too (Room.svelte). The page of a film, a series or a channel stands in its place. -->
<script lang="ts">
  import { onBack } from "$lib/ui/back";
  import { tick, untrack } from "svelte";
  import { goto } from "$app/navigation";
  import { swap } from "$lib/motion";
  import { scan, url, youtubeDelete, showKind, held, type Library, type Entry, type Group } from "./library";
  import { Sure } from "$lib/sure.svelte";
  import { prog, lengths } from "./progress.svelte";
  import { begunFirst, bytes, clock, tonight } from "./lib-logic";
  import { doneOf, kindWord, saidOf } from "./said-logic";
  import { duration } from "./thumbs";
  import { list as history } from "./history-api";
  import { slug } from "./cover-logic";
  import { convert as cv } from "./convert.svelte";
  import Player from "./Player.svelte";
  import Shelf from "./Shelf.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Tile from "./Tile.svelte";
  import Show from "./Show.svelte";
  import Room from "./Room.svelte";
  import Channels from "./Channels.svelte";
  import { DOWNLOADS } from "./from-web";
  import Channel from "./Channel.svelte";
  import { chan } from "./chan.svelte";
  import { begun, tilesOf } from "./channels-logic";
  import { onPhone } from "$lib/phone";
  import { yt } from "./yt.svelte";
  import YouTube from "./YouTube.svelte";
  import { remember, sameOr } from "$lib/remember";
  import { askHistory } from "./history-ask.svelte";
  import { earlyList, firstRead, onLists } from "./lists";
  import { owns, takes } from "./open.svelte";
  import { pickCover, wideOf } from "./covers.svelte";
  import { breakUp, redraws } from "./signs";
  import { closes } from "$lib/shell/first.svelte";

  const kept = remember<{ lib: Library | undefined; seen: Set<string> }>("library", () => ({ lib, seen }));
  const watch = () => scan("watch");
  let lib: Library | undefined = $state.raw(kept.lib ?? earlyList<Library>("library.watch"));
  let problem = $state("");
  let { show = $bindable("") }: { /** the title that is open, "" for the page */ show?: string } = $props();
  let playing = $state<{ title: string; items: { name: string; sub: string; rel: string; path: string }[]; start: number; art: string }>();
  const slugs = (l: { title: string }[] = []) => new Set(l.map((e) => slug(e.title)));
  let seen: Set<string> = $state.raw(kept.seen ?? slugs(earlyList("history.watched"))); // titles in the Watched list
  const before = localStorage.getItem("watch.top") ?? ""; // the banner's title last time, so the page holds its place in its colours
  const had = held(); // how many titles there were last time, so the page holds their places

  const seenNow = (read = () => history("watched")) => read().then(slugs, () => seen);
  async function load(from?: unknown) {
    const first = from === "first";
    try {
      const [l, , s] = await Promise.all([first ? firstRead("library.watch", watch) : watch(), prog.load(), first ? seenNow(() => firstRead("history.watched", () => history("watched"))) : seenNow()]);
      lib = sameOr(lib, l); seen = sameOr(seen, s); problem = "";
    } catch (e) { problem = String(e); }
    localStorage.setItem("watch.top", top?.title.name ?? "");
  }
  load("first");
  $effect(() => {
    cv.onend = load;
    yt.onend = load;
    untrack(() => { cv.poll(); yt.poll(); }); // a poll reads its store, which would re-run this effect after every answer
    const free = onLists(async () => { seen = sameOr(seen, await seenNow()); }, load);
    return () => { free(); cv.onend = undefined; yt.onend = undefined; };
  });

  type Title = Group & { kind: string };
  /** What has a page of its own. */
  const titles = $derived<Title[]>(!lib ? [] : [...lib.movies.map((e) => ({ name: e.name, items: [e], kind: "movie" })), ...lib.series.map((g) => ({ ...g, kind: "series" })), ...lib.anime.map((g) => ({ ...g, kind: "anime" }))]);
  type Open = { name: string; kind: string };
  let open = $state<Open>(), from = ""; // the title that is open, and the page that asked for it, where Back leads then
  const shown = $derived(open && (titles.find((t) => t.name === open!.name && t.kind === open!.kind) ?? titles.find((t) => t.name === open!.name && open!.kind !== "movie" && t.kind !== "movie"))); // one that went to Anime stays open
  const others = $derived(shown?.kind === "movie" ? (lib?.movies ?? []).filter((e) => e.name !== shown.name) : []);
  const watched = (g: Group) => doneOf(g.items, prog.map);
  const label = (e: Entry) => {
    const p = prog.map[e.rel];
    return p?.done ? "Watched" : p && p.pos >= 5 ? `Stopped at ${clock(p.pos)}` : "";
  };
  const bad = (e: Entry) => (e.bad ? cv.failure(e.path) || `Will not play: ${e.bad}` : "");
  const play = (title: string, items: Entry[], start = 0) => (playing = { title, items, start, art: items[start].art });
  let tube = $state(""); // the channel or playlist that is open, by its id
  const source = $derived(chan.view && tilesOf(chan.view).find((s) => s.id === tube));

  const top = $derived(!lib ? undefined : tonight([
    ...titles, ...lib.youtube.map((e) => ({ name: e.name, items: [e], kind: "" })), ...begun(chan.view, prog.map),
  ], prog.map, 5, (e) => !e.bad, (name) => seen.has(slug(name))));
  const now = $derived(top?.title.items[top.at]);
  const one = (of: string) => (e: Entry) => ({ of, name: e.name, items: [e] });
  const mine = $derived(lib && begunFirst([
    ...lib.movies.map(one("movies")), ...lib.series.map((g) => ({ ...g, of: "series" })), ...lib.anime.map((g) => ({ ...g, of: "anime" })), ...lib.youtube.map(one("videos")),
  ], prog.map, 5));
  type Mine = NonNullable<typeof mine>[number];
  const openMine = (x: Mine) => (x.of === "videos" ? play(x.name, x.items) : go({ name: x.name, kind: x.of === "movies" ? "movie" : x.of }));
  // How much is left needs the length of the file. The player notes it; for a file he opened before that it is read once.
  // Never for one he has not opened: it may be online only, and reading it would download it.
  $effect(() => {
    const e = now;
    lengths.ver;
    if (e && (prog.map[e.rel]?.pos ?? 0) >= 5 && !lengths.get(e.rel)) duration(url(e.path)).then((d) => lengths.set(e.rel, d), () => {});
  });
  const said = $derived.by(() => {
    lengths.ver;
    return top ? saidOf(top.title, top.at, top.going, prog.map, (rel) => lengths.get(rel) ?? 0) : { note: "", ratio: -1 };
  });
  const mark = (e: Entry) => prog.set(e.rel, prog.map[e.rel]?.pos ?? 0, !prog.map[e.rel]?.done);
  // Files that will not play here: of the open title, or of every shelf.
  const fixable = $derived((!lib ? [] : shown ? shown.items : [...lib.movies, ...lib.youtube, ...[...lib.series, ...lib.anime].flatMap((g) => g.items)]).filter((e) => e.bad && !cv.working(e.path)));
  const sure = new Sure();
  /** A YouTube download leaves the shelf at once and goes to the trash folder; a failure brings it back. */
  async function drop(e: Entry) {
    const job = youtubeDelete(e.path).then(() => "", (x) => String(x));
    await breakUp([{ key: e.rel, el: savedOf(e.rel) }]);
    if (!lib) return;
    lib = { ...lib, youtube: lib.youtube.filter((x) => x.rel !== e.rel) };
    const err = await job;
    await load();
    if (err) problem = err;
  }
  const savedOf = (rel: string) => document.querySelector<HTMLElement>(`[data-saved="${CSS.escape(rel)}"]`)?.parentElement;
  $effect.pre(() => { const l = (lib?.youtube ?? []).map((e) => ({ path: e.rel })); untrack(() => redraws(undefined, l, savedOf)); });
  async function setAnime(anime: boolean) {
    if (!shown || anime === (shown.kind === "anime")) return;
    const err = await showKind(shown.name, anime).then(() => "", (x) => String(x));
    await load();
    if (err) problem = err;
  }
  /** Escape in the cover picker closes only the picker. */
  const onkey = (e: KeyboardEvent) => { if (e.key === "Escape" && !e.defaultPrevented && !document.querySelector("[role=dialog]:not([inert] *)") && !playing && (open || source)) back(); };
  $effect(() => (open || source ? onBack(back) : undefined));
  const put = (to: Open | undefined, id = "") => { open = to; show = to?.name ?? ""; tube = id; };
  /** A title opens out of its cover, and folds back into it. */
  const go = (to?: Open, id = "") => { if (!to) from = ""; return swap(async () => { put(to, id); await tick(); }); };
  /** To the shelves, or to the page that asked for this title. This one stands on its shelves again when he comes back to it. */
  async function back() {
    if (!from) return void go();
    const to = from;
    from = "";
    await goto(to);
    put(undefined);
  }
  closes(() => open || source, () => go());
  const named = (title: string) => titles.find((t) => t.name === title) ?? titles.find((t) => slug(t.name) === slug(title));
  // A planned or finished title that he has as a file opens its page. A video has none, so it plays.
  owns("watch", (title) => {
    const t = named(title), video = lib?.youtube.find((e) => !e.bad && slug(e.name) === slug(title));
    if (t) go(t); else if (video) play(video.name, [video]);
    return !!(t ?? video);
  });
  takes("/media/watch", (name, of) => {
    if (!lib) return false;
    const t = named(name);
    if (t) { put({ name: t.name, kind: t.kind }); from = of; }
    return true;
  });
</script>

<svelte:window onkeydown={onkey} />

{#if problem || prog.problem || cv.problem}<p class="problem" role="alert">{problem || prog.problem || cv.problem}{#if !lib} <button class="btn sm" onclick={() => load()}>Try again</button>{/if}</p>{/if}

{#if cv.st.busy}
  <div class="card job" data-tell="A video that is made ready to play here." role="status">
    <span class="name">Making playable: {cv.st.current.split("/").pop()}{cv.st.queued.length ? ` · ${cv.st.queued.length} waiting` : ""}</span>
    <progress max="100" value={cv.st.pct} aria-label="Progress"></progress>
    <span class="meta">{cv.st.pct}%</span>
    <button class="btn sm" onclick={() => cv.cancel(cv.st.current)}>Cancel</button>
    {#if cv.st.queued.length}<button class="btn sm" onclick={() => cv.cancel()}>Cancel all</button>{/if}
  </div>
{/if}

{#snippet fix(e: Entry)}
  {#if e.bad && !onPhone()}
    <button class="btn sm" aria-label="Make {e.name} playable" disabled={cv.working(e.path)} onclick={() => cv.start([e.path])}>
      {cv.st.current === e.path ? `Making ${cv.st.pct}%` : cv.working(e.path) ? "Waiting" : cv.failure(e.path) ? "Try again" : "Make playable"}
    </button>
  {/if}
{/snippet}
{#snippet all()}
  {#if fixable.length && !onPhone()}<button class="btn sm" onclick={() => cv.start(fixable.map((e) => e.path))}>Make all playable ({fixable.length})</button>{/if}
{/snippet}

{#snippet film(e: Entry)}
  <Tile title={e.name} kind="movie" note={bad(e) || (!prog.map[e.rel]?.done && label(e)) || `${bytes(e.size)} · ${e.kind.toUpperCase()}`} bad={!!e.bad} done={prog.map[e.rel]?.done ? "Watched" : ""} still grow="cover:{e.name}" onopen={() => go({ name: e.name, kind: "movie" })}>
    {#snippet acts()}{@render fix(e)}{#if !e.bad}<button class="btn sm" aria-label="Mark {e.name} as watched" onclick={() => askHistory("watched", e.name, "movie", [e.rel])}>Mark watched</button>{/if}{/snippet}
  </Tile>
{/snippet}

{#snippet group(g: Group, kind: string)}
  <Tile title={g.name} {kind} note={watched(g) ? `${watched(g)} of ${g.items.length} watched` : `${g.items.length} episode${g.items.length === 1 ? "" : "s"}`} label="{g.name}, {watched(g)} of {g.items.length} watched"
    progress={watched(g) && watched(g) < g.items.length ? watched(g) / g.items.length : -1} done={watched(g) === g.items.length ? "Watched" : ""} still grow="cover:{g.name}" onopen={() => go({ name: g.name, kind })} />
{/snippet}

{#snippet saved(e: Entry)}
  <Tile title={e.name} note={bad(e) || (!prog.map[e.rel]?.done && label(e)) || bytes(e.size)} bad={!!e.bad} done={prog.map[e.rel]?.done ? "Watched" : ""} onopen={() => play(e.name, [e])} onmenu={() => pickCover(e.name, "", true)}>
    <!-- the picture he picked, else the thumbnail yt-dlp saved, else a frame of the video itself (older downloads) -->
    {#snippet pic()}{#if wideOf(e.name)}<img data-saved={e.rel} src={wideOf(e.name)} alt="" loading="lazy" decoding="async" />{:else if e.art}<img data-saved={e.rel} src={url(e.art)} alt="" loading="lazy" decoding="async" />{:else}<video data-saved={e.rel} src="{url(e.path)}#t=8" preload="metadata" muted playsinline tabindex="-1"></video>{/if}{/snippet}
    {#snippet acts()}
      {@render fix(e)}
      <button class="btn sm" aria-label="Mark {e.name} as watched" onclick={() => askHistory("watched", e.name, "movie", [e.rel])}>Mark watched</button>
      <button class="btn sm" aria-label="Delete {e.name}" onclick={() => sure.hit(e.rel, () => drop(e))}>{sure.key === e.rel ? "Sure?" : "Delete"}</button>
    {/snippet}
  </Tile>
{/snippet}

{#snippet tile(x: Mine)}{#if x.of === "movies"}{@render film(x.items[0])}{:else}{@render group(x, x.of)}{/if}{/snippet}
{#snippet after()}
  {#if lib ? lib.youtube.length || yt.st.busy || yt.st.failed.length || yt.problem : had.youtube}
    <Shelf title="Videos" tell="Videos you saved from YouTube." items={lib?.youtube} id={(e) => e.rel} tile={saved} row wide wait={had.youtube} d={200}>{#snippet add()}<YouTube />{/snippet}</Shelf>
  {/if}
  {#if DOWNLOADS}<Channels onopen={(id) => go(undefined, id)} onplay={(title, items, art) => (playing = { title, items, start: 0, art })} />{/if}
{/snippet}

{#snippet more()}<Shelf title="More films" tell="Your other films; press one to see it." items={others} id={(e) => e.rel} tile={film} row />{/snippet}
{#if shown || source}<h1 class="sr">Your watch list</h1>{/if}
{#if shown}
  <Show title={shown} {fix} off={(e) => !!e.bad} why={bad} more={others.length ? more : undefined} onback={back} onplay={(n) => play(shown!.name, shown!.items, n)} onmark={mark}
    onhistory={() => { askHistory("watched", shown!.name, shown!.kind, shown!.items.map((e) => e.rel)); go(); }}>
    {#snippet tools()}
      {#if shown?.kind !== "movie"}
        <Segmented label="Kind" value={shown?.kind ?? ""} options={[{ v: "series", label: "Series" }, { v: "anime", label: "Anime" }]} onchange={(v) => setAnime(v === "anime")} />
        {@render all()}
      {/if}
    {/snippet}
  </Show>
{:else if source}
  <Channel {source} onback={() => go()} onplay={(title, items, start, art) => (playing = { title, items, start, art })} />
{:else}
  <Room page="watch" failed={!lib && !!problem} {before} {mine} {tile} {load} {after} extra={all} id={(x) => `${x.of}:${x.items[0]?.rel ?? x.name}`} onopen={openMine}
    stage={!lib ? undefined : top && now ? { title: top.title.name, kind: top.title.kind, art: now.art && url(now.art), top: kindWord(top.title.kind), note: said.note, ratio: said.ratio, cta: top.going ? "Continue" : "Start", onplay: () => play(top!.title.name, top!.title.items, top!.at), onpage: top.title.kind ? () => go(top!.title) : undefined } : null}
    rows={[{ v: "movies", title: "Films", wait: had.movies }, { v: "series", title: "Series", wait: had.series }, { v: "anime", title: "Anime", wait: had.anime }]}
    none="Nothing here yet. Press Add for your first film or series." />
{/if}

{#if playing}<Player items={playing.items} start={playing.start} onclose={() => (playing = undefined)} ondelete={lib?.youtube.some((x) => x.rel === playing!.items[0].rel) ? (it) => { const e = lib!.youtube.find((x) => x.rel === it.rel); playing = undefined; if (e) drop(e); } : undefined} />{/if}

<style>
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .job { display: flex; align-items: center; gap: 12px; padding: 10px 16px; margin: 0 0 18px; }
  .job .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .job progress { flex: 1; min-width: 80px; accent-color: var(--accent); }
  .meta { font-size: 13px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 13px; }
</style>
