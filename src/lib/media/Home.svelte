<!-- Media > Home: what he is in the middle of, whatever it is, and a shelf for each kind. The picture on top is the title he left last, or the one
     under the mouse. A title opens on the page it lives on (Watch, Read, Games, Music), and Back leads here again. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { invoke } from "@tauri-apps/api/core";
  import { onPhone } from "$lib/phone";
  import { launcher } from "$lib/pc/app-rows";
  import { iconOf } from "$lib/pc/icons.svelte";
  import { remember, sameOr } from "$lib/remember";
  import { leaves } from "$lib/shell/keep.svelte";
  import Add from "./Add.svelte";
  import AddBox, { type What } from "./AddBox.svelte";
  import Banner, { type Stage } from "./Banner.svelte";
  import Find from "./Find.svelte";
  import GoOn, { type Going } from "./GoOn.svelte";
  import Line from "./Line.svelte";
  import Player from "./Player.svelte";
  import Reader from "./Reader.svelte";
  import Shelf from "./Shelf.svelte";
  import Sleeve from "./Sleeve.svelte";
  import Tile from "./Tile.svelte";
  import { installed, playtime, type Game } from "./Installed.svelte";
  import type { Played } from "./Time.svelte";
  import { slug } from "./cover-logic";
  import { gamesWithTime, sinceWords } from "./games-logic";
  import { list as history } from "./history-api";
  import { begunNow, inTurn, opens, type Title as Of } from "./home-logic";
  import { begunFirst, counted, tonight } from "./lib-logic";
  import { held, scan, url, type Entry, type Library } from "./library";
  import { earlyList, firstRead, onLists } from "./lists";
  import { mine } from "./mine.svelte";
  import { openPage } from "./open.svelte";
  import { lengths, prog } from "./progress.svelte";
  import { begunOf, ctaOf, doneOf, isRead, kindWord, saidOf } from "./said-logic";
  import { many } from "./channels-logic";

  type Kept = { watch: Library | undefined; read: Library | undefined; games: Game[] | undefined; times: Played[] | undefined; seen: Set<string> };
  const kept: Partial<Kept> = remember<Kept>("media.home", (): Kept => ({ watch, read, games, times, seen }));
  let watch: Library | undefined = $state.raw(kept.watch ?? earlyList<Library>("library.watch"));
  let read: Library | undefined = $state.raw(kept.read ?? earlyList<Library>("library.read"));
  let games: Game[] | undefined = $state.raw(kept.games ?? earlyList<Game[]>("installed"));
  let times: Played[] | undefined = $state.raw(kept.times ?? earlyList<Played[]>("playtime"));
  let seen: Set<string> = $state.raw(kept.seen ?? new Set()); // titles in the lists of finished ones
  let placed = $state(!!kept.watch); // where he stopped is known
  let problem = $state("");
  // What stood here last time, so the page holds its places.
  const HOME = "media.home";
  const had: { top?: string; going?: number; games?: number; albums?: number } = (() => { try { return JSON.parse(localStorage.getItem(HOME) ?? "{}") ?? {}; } catch { return {}; } })(), files = held();

  async function load(from?: unknown) {
    const first = from === "first", ask = <T,>(key: string, go: () => Promise<T>) => (first ? firstRead(key, go) : go());
    const bad: string[] = [], or = <T,>(p: Promise<T>, put: (v: T) => void, none?: () => void) => p.then(put, (e) => { bad.push(String(e)); none?.(); });
    const done = async (kind: "watched" | "read") => (await ask(`history.${kind}`, () => history(kind)).catch(() => [])).map((e) => slug(e.title));
    await Promise.all([
      or(ask("library.watch", () => scan("watch")), (l) => (watch = sameOr(watch, l))),
      or(ask("library.read", () => scan("read")), (l) => (read = sameOr(read, l))),
      or(ask("playtime", playtime), (t) => (times = sameOr(times, t)), () => (times ??= [])), // without it the games still show
      or(ask("installed", installed), (g) => (games = sameOr(games, g)), () => (games ??= [])),
      prog.load().then(() => (placed = true)),
      Promise.all([done("watched"), done("read")]).then((l) => (seen = new Set(l.flat()))),
      mine.loadSongs(),
    ]);
    problem = bad[0] ?? "";
    localStorage.setItem(HOME, JSON.stringify({ top: top?.name ?? "", going: going?.length ?? 0, games: play?.length ?? 0, albums: mine.shelf?.albums.length ?? 0 }));
  }
  load("first");
  $effect(() => onLists(load));
  leaves(() => () => { load(); }); // back from another page: a game was played, a film was added

  // ---- What there is ----
  type Title = Of<Entry>;
  const films = $derived(watch && [...watch.movies.map((e): Title => ({ name: e.name, kind: "movie", items: [e] })), ...watch.series.map((g): Title => ({ ...g, kind: "series" })), ...watch.anime.map((g): Title => ({ ...g, kind: "anime" }))]);
  const books = $derived(read && [...read.manga.map((g): Title => ({ ...g, kind: "manga" })), ...read.comics.map((g): Title => ({ ...g, kind: "comic" }))]);
  const videos = $derived((watch?.youtube ?? []).map((e): Title => ({ name: e.name, kind: "", items: [e] })));
  const play = $derived(games && times && gamesWithTime(games, times));
  type Mine = NonNullable<typeof play>[number];

  const lengthOf = (rel: string) => { lengths.ver; return lengths.get(rel) ?? 0; };
  const ofTitle = (t: Title, at: number): Going & { title: Title; at: number } => ({ id: `${t.kind}:${t.items[0]?.rel}`, name: t.name, kind: t.kind, word: kindWord(t.kind), scene: isRead(t.kind) ? "read" : "watch", art: !t.kind && t.items[0]?.art ? url(t.items[0].art) : "", ...saidOf(t, at, begunOf(t, prog.map), prog.map, lengthOf), title: t, at });
  const ofGame = (g: Mine): Going & { game: Mine; last: string } => ({ id: `game:${g.source}${g.id}`, name: g.name, kind: "game", word: "Game", scene: "games", art: g.wide ? url(g.wide) : "", tall: g.art ? url(g.art) : "", note: g.said || launcher(g.source), ratio: -1, game: g, last: g.time?.last ?? "" });
  type One = ReturnType<typeof ofTitle> | ReturnType<typeof ofGame>;

  const ready = $derived(!!films && !!books && !!play && placed);
  const going: One[] | undefined = $derived.by(() => {
    if (!ready) return;
    const begun = begunNow([...films!, ...books!, ...videos], prog.map, (n) => seen.has(slug(n))).slice(0, 5).map((x) => ofTitle(x.title, x.at));
    return inTurn<One, ReturnType<typeof ofGame>>(begun, play!.filter((g) => g.time).slice(0, 5).map(ofGame), new Date());
  });
  let looked = $state(""); // the one under the mouse
  const top: One | undefined = $derived.by(() => {
    if (!going) return;
    if (going.length) return going.find((g) => g.id === looked) ?? going[0];
    const t = tonight([...films!, ...books!], prog.map, 5, opens, (n) => seen.has(slug(n)));
    return t ? ofTitle(t.title, t.at) : play![0] && ofGame(play![0]);
  });

  // ---- What a press does ----
  let playing = $state<{ items: Entry[]; start: number }>(), reading = $state<{ title: string; chapters: Entry[]; start: number }>();
  let started = $state("");
  const away = onPhone();
  async function go(x: One) {
    problem = "";
    if ("title" in x) {
      if (x.scene === "watch") { playing = { items: x.title.items, start: x.at }; return; }
      const chapters = x.title.items.filter(opens);
      reading = { title: x.name, chapters, start: Math.max(0, chapters.indexOf(x.title.items[x.at])) };
      return;
    }
    if (away) { page(x); return; } // a phone cannot start a game
    if (started) return;
    started = x.id;
    try { await invoke("games_launch", { source: x.game.source, id: x.game.id }); setTimeout(() => (started = ""), 4000); }
    catch (e) { started = ""; problem = String(e); }
  }
  const page = (x: Going) => openPage(`/media/${x.scene}`, x.name, "/media");
  /** A video has no page: it plays. */
  const open = (x: Going) => { if (x.kind) page(x); else go(x as One); };
  const stage: Stage | null | undefined = $derived(!going ? undefined : !top ? null : {
    title: top.name, kind: top.kind, art: top.art, tall: top.tall, top: top.word, ratio: top.ratio,
    note: started && started === top.id ? "Starting…" : "game" in top && top.game.time ? sinceWords(top.game.time) : top.note,
    cta: "game" in top ? (away ? "Open" : "Play") : ctaOf(top.title, prog.map), onplay: () => go(top!), onpage: top.kind && !("game" in top && away) ? () => page(top!) : undefined,
  });

  // ---- Shelves ----
  const watchRow = $derived(films && placed ? begunFirst(films, prog.map, 5) : undefined), readRow = $derived(books && placed ? begunFirst(books, prog.map, 2) : undefined);
  const row = (list: unknown[] | undefined, was = 0) => (list ? list.length : was) > 0;
  const own = $derived([...(films ?? []).map((t) => ({ name: t.name, go: () => openPage("/media/watch", t.name, "/media") })), ...(books ?? []).map((t) => ({ name: t.name, go: () => openPage("/media/read", t.name, "/media") })),
    ...(play ?? []).map((g) => ({ name: g.name, go: () => openPage("/media/games", g.name, "/media") })), ...(mine.shelf?.albums ?? []).map((a) => ({ name: a.name, go: () => openPage("/media/music", a.id, "/media") }))]);

  let adding = $state<What>(), adds = $state<{ button: () => HTMLElement | null | undefined }>();
  const ADD: [What, string][] = [["game", "Game"], ["movie", "Film"], ["series", "Series"], ["anime", "Anime"], ["video", "Video"], ["manga", "Manga"], ["comic", "Comic"]];
</script>

{#snippet title(t: Title)}
  {@const n = doneOf(t.items, prog.map)}
  {@const all = counted(t.items).length}
  <Tile title={t.name} kind={t.kind} still note={t.kind === "movie" ? "Film" : n ? `${n} of ${all} ${isRead(t.kind) ? "read" : "watched"}` : many(all, isRead(t.kind) ? "chapter" : "episode")} label="Open {t.name}"
    progress={n && n < all ? n / all : -1} done={n === all ? (isRead(t.kind) ? "Read" : "Watched") : ""} onopen={() => openPage(isRead(t.kind) ? "/media/read" : "/media/watch", t.name, "/media")} />
{/snippet}
{#snippet game(g: Mine)}
  <Tile title={g.name} kind="game" still note={g.said || launcher(g.source)} art={g.art ? url(g.art) : ""} steam={g.source === "steam" ? g.id : ""} icon={iconOf(g.app, g.icon) || ""} label="Open {g.name}" onopen={() => openPage("/media/games", g.name, "/media")} />
{/snippet}
{#snippet album(a: NonNullable<typeof mine.shelf>["albums"][number])}
  <Tile title={a.name} note={a.by || many(a.songs.length, "song")} label="Open {a.name}" onopen={() => openPage("/media/music", a.id, "/media")} square still>
    {#snippet pic()}<Sleeve name={a.name} src={a.cover && url(a.cover)} />{/snippet}
  </Tile>
{/snippet}

<h1 class="sr">Your media</h1>
<Line>
  <Find page="home" {own} onopen={(x) => x.go()} />
  {#if !away}<Add bind:this={adds} choices={ADD} onpick={(w) => (adding = w)} />{/if}
</Line>
{#if problem || prog.problem}<p class="problem" role="alert">{problem || prog.problem}</p>{/if}
{#if stage && top}<Banner {...stage} scene={top.scene} />{:else if !going && had.top}<Banner title={had.top} scene="watch" />
{:else}<Banner title="Your media" scene="watch" plain note={going ? "Press Add for your first game, film or book." : ""} />{/if}
{#if going ? going.length : had.going}<GoOn items={going} at={top?.id ?? ""} wait={had.going} onlook={(id) => (looked = id)} onopen={open} />{/if}
{#if row(play, had.games)}<Shelf title="Games" keep="home.games" tell="Games on this PC, the last one played first." items={play} id={(g) => g.source + g.id} tile={game} row wait={had.games} onall={() => goto("/media/games")} d={60} />{/if}
{#if row(watchRow, files.movies + files.series + files.anime)}<Shelf title="Films and series" keep="home.watch" tell="Films, series and anime on this PC." items={watchRow} id={(t) => `${t.kind}:${t.name}`} tile={title} row wait={files.movies + files.series + files.anime} onall={() => goto("/media/watch")} d={90} />{/if}
{#if row(readRow, files.manga + files.comics)}<Shelf title="Read" keep="home.read" tell="Manga and comics, with the chapters you read." items={readRow} id={(t) => `${t.kind}:${t.name}`} tile={title} row wait={files.manga + files.comics} onall={() => goto("/media/read")} d={120} />{/if}
{#if row(mine.shelf?.albums, had.albums)}<Shelf title="Music" keep="home.music" tell="The albums in your own folders." items={mine.shelf?.albums} id={(a) => a.id} tile={album} row square wait={had.albums} onall={() => goto("/media/music")} d={150} />{/if}

{#if adding}<AddBox what={adding} back={() => adds?.button()} {load} onclose={() => (adding = undefined)} />{/if}
{#if playing}<Player items={playing.items} start={playing.start} onclose={() => (playing = undefined)} />{/if}
{#if reading}<Reader title={reading.title} chapters={reading.chapters} start={reading.start} onclose={() => (reading = undefined)} />{/if}

<style>
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 14px; }
</style>
