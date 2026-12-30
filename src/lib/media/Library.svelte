<!-- The Watch page: his own films, series, anime and YouTube videos from 02_Files\Media, played in the app, in the room that Read and
     Games have too (Room.svelte). The page of a title, his own (Show) or not (Title), stands in its place.
     A YouTube tab comes later. Until then a video that came from a channel stands among the videos, and nothing more is fetched. -->
<script lang="ts">
  import Airing from "./Airing.svelte";
  import { onBack } from "$lib/ui/back";
  import { tick, untrack } from "svelte";
  import { swap } from "$lib/motion";
  import { scan, url, youtubeDelete, showKind, held, type Library, type Entry, type Group } from "./library";
  import { Sure } from "$lib/sure.svelte";
  import { prog, lengths } from "./progress.svelte";
  import { begunFirst, begunNow, clock, tonight } from "./lib-logic";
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
  import TitlePage from "./Title.svelte";
  import Behind from "$lib/shell/Behind.svelte";
  import Room from "./Room.svelte";
  import Going from "./Going.svelte";
  import { chan } from "./chan.svelte";
  import { begun, hereOf } from "./channels-logic";
  import { onPhone } from "$lib/phone";
  import { yt } from "./yt.svelte";
  import YouTube from "./YouTube.svelte";
  import { remember, sameOr } from "$lib/remember";
  import { markSeen } from "./finish";
  import { backOn, offNow, takeOff } from "./takeoff";
  import { earlyList, firstRead, onLists } from "./lists";
  import { openTitle, owns, type Pressed } from "./open.svelte";
  import { pickCover, wideOf } from "./covers.svelte";
  import { breakUp, redraws } from "./signs";
  import { kindOf } from "./where-logic";
  import { closes } from "$lib/shell/first.svelte";
  import { opensAt } from "$lib/shell/new.svelte";

  const kept = remember<{ lib: Library | undefined; seen: Set<string> }>("library", () => ({ lib, seen }));
  const watch = () => scan("watch");
  let lib: Library | undefined = $state.raw(kept.lib ?? earlyList<Library>("library.watch"));
  let problem = $state("");
  let { show = $bindable("") }: { /** the title that is open, "" for the page */ show?: string } = $props();
  let playing = $state<{ title: string; items: { name: string; sub: string; rel: string; path: string }[]; start: number; art: string }>();
  const slugs = (l: { title: string }[] = []) => new Set(l.map((e) => slug(e.title)));
  let seen: Set<string> = $state.raw(kept.seen ?? slugs(earlyList("history.watched"))); // titles in the Watched list
  const before = localStorage.getItem("watch.top") ?? ""; // the banner's title last time, so the page holds its place in its colours
  const hadGoing = Number(localStorage.getItem("watch.going")) || 0;
  const had = held(); // how many titles there were last time, so the page holds their places

  const seenNow = (read = () => history("watched")) => read().then(slugs, () => seen);
  async function load(from?: unknown) {
    const first = from === "first";
    try {
      const [l, , s] = await Promise.all([first ? firstRead("library.watch", watch) : watch(), prog.load(), first ? seenNow(() => firstRead("history.watched", () => history("watched"))) : seenNow()]);
      lib = sameOr(lib, l); seen = sameOr(seen, s); problem = "";
    } catch (e) { problem = String(e); }
    localStorage.setItem("watch.top", top?.title.name ?? "");
    localStorage.setItem("watch.going", String(going?.length ?? 0));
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
  type Open = { name: string; kind: string; grow?: string };
  let open = $state<Open>(); // the title that is open
  const shown = $derived(open && (titles.find((t) => t.name === open!.name && t.kind === open!.kind) ?? titles.find((t) => t.name === open!.name && open!.kind !== "movie" && t.kind !== "movie"))); // one that went to Anime stays open
  const others = $derived(shown?.kind === "movie" ? (lib?.movies ?? []).filter((e) => e.name !== shown.name) : []);
  const watched = (g: Group) => doneOf(g.items, prog.map);
  /** Under a tile. That it was watched stands on its corner. */
  const label = (e: Entry) => {
    const p = prog.map[e.rel];
    return p && !p.done && p.pos >= 5 ? `Stopped at ${clock(p.pos)}` : "";
  };
  const bad = (e: Entry) => (e.bad ? cv.failure(e.path) || "It can't play here yet" : "");
  const play = (title: string, items: Entry[], start = 0) => { backOn(items, 5); playing = { title, items, start, art: items[start].art }; };
  let away = $state<Pressed>(); // the title that is open and that he has no file of
  /** What he saved from YouTube, and what came from a channel. */
  const videos = $derived(lib && [...lib.youtube, ...hereOf(chan.view)]);
  $effect(() => { if (chan.view?.here && chan.view.sources.length) untrack(() => chan.here(false)); }); // no page shows what a channel would bring

  const gone = $derived(offNow(5));
  const off = async (t: Group) => { const err = await takeOff(t.name, t.items, 5); if (err) problem = err; };
  /** All that can go on, without what he took off. */
  const every = $derived(!lib ? undefined : [...titles, ...lib.youtube.map((e) => ({ name: e.name, items: [e], kind: "" })), ...begun(chan.view, prog.map)].filter((t) => !gone(t.items)));
  const top = $derived(!every ? undefined : tonight(every, prog.map, 5, (e) => !e.bad, (name) => seen.has(slug(name))));
  const now = $derived(top?.title.items[top.at]);
  /** What he began and has not finished, the last one first, without the one that stands on top. */
  const going = $derived(every && begunNow(every, prog.map, 5, (name) => seen.has(slug(name))).filter((g) => g.title.items[g.at].rel !== now?.rel));
  const one = (of: string) => (e: Entry) => ({ of, name: e.name, items: [e] });
  const mine = $derived(lib && begunFirst([
    ...lib.movies.map(one("movies")), ...lib.series.map((g) => ({ ...g, of: "series" })), ...lib.anime.map((g) => ({ ...g, of: "anime" })), ...videos!.map(one("videos")),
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
  const lengthOf = (rel: string) => { lengths.ver; return lengths.get(rel) ?? 0; };
  const wrong = $derived(problem || prog.problem || cv.problem);
  const said = $derived(top ? saidOf(top.title, top.at, top.going, prog.map, lengthOf) : { note: "", ratio: -1 });
  const mark = (e: Entry) => prog.set(e.rel, prog.map[e.rel]?.pos ?? 0, !prog.map[e.rel]?.done);
  /** "Mark as watched": he stays where he is. */
  const seenAll = async (name: string, kind: string, items: Entry[]) => { const err = await markSeen("watched", name, kind, items.map((e) => e.rel)); if (err) problem = err; };
  /** The same on a tile. Its button goes with the press, so the focus goes to the tile. */
  const seenOne = (e: Entry, b: HTMLElement) => { b.closest(".face")?.querySelector<HTMLElement>(".open")?.focus({ preventScroll: true }); void seenAll(e.name, "movie", [e]); };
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
  const onkey = (e: KeyboardEvent) => { if (e.key === "Escape" && !e.defaultPrevented && !document.querySelector("[role=dialog]:not([inert] *)") && !playing && (open || away)) go(); };
  $effect(() => (open || away ? onBack(() => go()) : undefined));
  const put = (to?: Open, other?: Pressed) => { open = to; away = other; show = to?.name ?? other?.title ?? ""; };
  /** A title opens out of its cover, and folds back into it. */
  const go = (to?: Open, other?: Pressed) => swap(async () => { put(to, other); await tick(); });
  closes(() => open || away, () => go());
  const named = (title: string, kind: string) => { const all = titles.filter((t) => t.name === title || slug(t.name) === slug(title)); return all.find((t) => t.kind === kindOf(kind)) ?? all.find((t) => t.name === title) ?? all[0]; }; // a film and a series can have one name
  // A planned, picked or finished title: the page of his own when he has it as a file, else the page of the title. A video has none, so it plays.
  opensAt("title", async (t) => { if (!lib) await load(); openTitle(t, ""); });
  owns("watch", (p) => {
    const t = named(p.title, p.kind), video = videos?.find((e) => !e.bad && slug(e.name) === slug(p.title));
    if (t) go({ name: t.name, kind: t.kind, grow: p.grow }); else if (video) play(video.name, [video]); else go(undefined, p);
    return true;
  });
</script>

<svelte:window onkeydown={onkey} />

{#if (shown || away) && wrong}<p class="problem" role="alert">{wrong}</p>{/if}

{#if cv.st.busy}
  <div class="card job" role="status">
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

{#snippet seenBtn(e: Entry)}{#if !prog.map[e.rel]?.done}<button class="btn sm" aria-label="Mark {e.name} as watched" onclick={(ev) => seenOne(e, ev.currentTarget)}>Mark watched</button>{/if}{/snippet}

{#snippet film(e: Entry)}
  {#snippet acts()}{#if e.bad}{@render fix(e)}{:else}{@render seenBtn(e)}{/if}{/snippet}
  <Tile title={e.name} kind="movie" note={bad(e) || label(e)} bad={!!e.bad} done={prog.map[e.rel]?.done ? "Watched" : ""} still grow="cover:{e.name}" acts={e.bad || !prog.map[e.rel]?.done ? acts : undefined} onopen={() => go({ name: e.name, kind: "movie" })} />
{/snippet}

{#snippet group(g: Group, kind: string)}
  <Tile title={g.name} {kind} note={watched(g) ? `${watched(g)} of ${g.items.length} watched` : `${g.items.length} episode${g.items.length === 1 ? "" : "s"}`} label="{g.name}, {watched(g)} of {g.items.length} watched"
    progress={watched(g) && watched(g) < g.items.length ? watched(g) / g.items.length : -1} done={watched(g) === g.items.length ? "Watched" : ""} still grow="cover:{g.name}" onopen={() => go({ name: g.name, kind })} />
{/snippet}

{#snippet saved(e: Entry)}
  <Tile title={e.name} note={bad(e) || label(e)} bad={!!e.bad} done={prog.map[e.rel]?.done ? "Watched" : ""} onopen={() => play(e.name, [e])} onmenu={() => pickCover(e.name, "", true)}>
    <!-- the picture he picked, else the thumbnail yt-dlp saved, else a frame of the video itself (older downloads) -->
    {#snippet pic()}{#if wideOf(e.name)}<img data-saved={e.rel} src={wideOf(e.name)} alt="" loading="lazy" decoding="async" />{:else if e.art}<img data-saved={e.rel} src={url(e.art)} alt="" loading="lazy" decoding="async" />{:else}<video data-saved={e.rel} src="{url(e.path)}#t=8" preload="metadata" muted playsinline tabindex="-1"></video>{/if}{/snippet}
    {#snippet acts()}
      {@render fix(e)}
      {@render seenBtn(e)}
      {#if lib?.youtube.includes(e)}<button class="btn sm" aria-label="Delete {e.name}" onclick={() => sure.hit(e.rel, () => drop(e))}>{sure.key === e.rel ? "Sure?" : "Delete"}</button>{/if}
    {/snippet}
  </Tile>
{/snippet}

{#snippet tile(x: Mine)}{#if x.of === "movies"}{@render film(x.items[0])}{:else}{@render group(x, x.of)}{/if}{/snippet}
{#snippet cont(g: NonNullable<typeof going>[number])}<Going title={g.title.name} kind={g.title.kind} art={g.title.items[g.at].art && url(g.title.items[g.at].art)} {...saidOf(g.title, g.at, true, prog.map, lengthOf)} onplay={() => play(g.title.name, g.title.items, g.at)} onoff={() => off(g.title)} />{/snippet}
{#snippet first()}
  {#if going ? going.length : hadGoing}<Shelf title="Continue watching" items={going} id={(g) => g.title.items[g.at].rel} tile={cont} row wide wait={hadGoing} d={80} />{/if}
  <Airing />
{/snippet}
{#snippet after()}
  {#if lib ? videos!.length || yt.st.busy || yt.st.failed.length || yt.problem : had.youtube}
    <Shelf title="Videos" items={videos} id={(e) => e.rel} tile={saved} row wide wait={had.youtube} d={200}>{#snippet add()}<YouTube />{/snippet}</Shelf>
  {/if}
{/snippet}

{#snippet more()}<Shelf title="More films" items={others} id={(e) => e.rel} tile={film} row />{/snippet}
{#if shown || away}<h1 class="sr">Your watch list</h1>{/if}
{#if shown}
  <Show title={shown} grow={open?.grow} {fix} off={(e) => !!e.bad} why={bad} more={others.length ? more : undefined} onback={() => go()} onplay={(n) => play(shown!.name, shown!.items, n)} onmark={mark}
    onhistory={() => seenAll(shown!.name, shown!.kind, shown!.items)}>
    {#snippet tools()}
      {#if shown?.kind !== "movie"}
        <Segmented label="Kind" value={shown?.kind ?? ""} options={[{ v: "series", label: "Series" }, { v: "anime", label: "Anime" }]} onchange={(v) => setAnime(v === "anime")} />
        {@render all()}
      {/if}
    {/snippet}
  </Show>
{:else if away}
  <TitlePage open={away} onback={() => go()} />
{/if}
<Behind on={!shown && !away}>
  <Room page="watch" failed={!lib && !!problem} problem={wrong} {before} {mine} {tile} {load} {first} {after} extra={all} id={(x) => `${x.of}:${x.items[0]?.rel ?? x.name}`} onopen={openMine}
    stage={!lib ? undefined : top && now ? { title: top.title.name, kind: top.title.kind, art: now.art && url(now.art), top: kindWord(top.title.kind), note: said.note, ratio: said.ratio, cta: top.going ? "Continue" : "Start", onplay: () => play(top!.title.name, top!.title.items, top!.at), onpage: top.title.kind ? () => go(top!.title) : undefined, onoff: top.going ? () => off(top!.title) : undefined } : null}
    rows={[{ v: "series", title: "Series", wait: had.series }, { v: "movies", title: "Films", wait: had.movies }, { v: "anime", title: "Anime", wait: had.anime }]}
    none="Nothing here yet. Press Add for your first film or series." />
</Behind>

{#if playing}<Player items={playing.items} start={playing.start} onclose={() => (playing = undefined)} ondelete={lib?.youtube.some((x) => x.rel === playing!.items[0].rel) ? (it) => { const e = lib!.youtube.find((x) => x.rel === it.rel); playing = undefined; if (e) drop(e); } : undefined} />{/if}

<style>
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .job { display: flex; align-items: center; gap: 12px; padding: 10px 16px; margin: 0 0 18px; }
  .job .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .job progress { flex: 1; min-width: 80px; accent-color: var(--accent); }
  .meta { font-size: 13px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 13px; }
</style>
