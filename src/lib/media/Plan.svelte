<!-- What the user plans to watch, read or play next (games are all PC, so no platform is asked): the To watch, To read or Backlog section of media.rs's file.
     `row` is the row on Watch and Read, the last one planned first. A finished one moves to the scores and asks for its stars in its place.
     Without it, the whole plan with the field that adds. -->
<script lang="ts">
  import { attempt } from "$lib/run";
  import { Sure } from "$lib/sure.svelte";
  import { ymd } from "$lib/plan-logic";
  import { list, add, remove, tidy, done, undone, type File } from "./api";
  import { idsOf, inSection, place, hoursLabel, type Entry } from "./logic";
  import Shelf from "./Shelf.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Tile from "./Tile.svelte";
  import StarPick from "./StarPick.svelte";
  import { list as history, rate } from "./history-api";
  import { rowOf } from "./history-logic";
  import { kindWord, LATER, planKeys } from "./foryou-logic";
  import { openTitle, planned } from "./open.svelte";
  import { offerBack, undo } from "$lib/undo.svelte";
  import { nextWords } from "./where.svelte";
  import { remember, sameOr } from "$lib/remember";
  import type { Game } from "$lib/discover/api";
  import Price from "$lib/discover/Price.svelte";
  import { cost } from "$lib/discover/logic";
  import { named } from "$lib/discover/see.svelte";
  import { earlyList, firstRead, listsChanged, onLists } from "./lists";

  let { file, row = false, onall }: { file: File; row?: boolean; onall?: () => void } = $props();
  // svelte-ignore state_referenced_locally
  const T = {
    watch: { h: LATER.watch, sec: "To watch", done: "Watched", types: [["movie", "Film"], ["show", "Series"], ["anime", "Anime"]], ph: "Add a title to watch", sub: "Film or series", on: "Watch on", empty: "Nothing here yet. Type a film, series or anime above and press Enter." },
    reading: { h: LATER.reading, sec: "To read", done: "Read", types: [["manga", "Manga"], ["comic", "Comic"]], ph: "Add a title to read", sub: "Manga or comic", on: "Read on", empty: "Nothing here yet. Type a manga or comic above and press Enter." },
    games: { h: LATER.games, sec: "Backlog", done: "Played", types: [], ph: "Add a game to play", sub: "Game", on: "", empty: "Nothing here yet. Type a game above and press Enter." },
  }[file];

  // svelte-ignore state_referenced_locally
  const held = `plan.${file}`; // its name in memory, among the early lists and in localStorage
  // svelte-ignore state_referenced_locally
  const kept: Entry[] | undefined = remember<{ all?: Entry[] }>(held, () => ({ all: loaded ? all : undefined })).all ?? earlyList<Entry[]>(held);
  let all: Entry[] = $state.raw(kept ?? []);
  let problem = $state("");
  let loaded = $state(!!kept);
  // svelte-ignore state_referenced_locally
  const before = Number(localStorage.getItem(held)) || 0; // how many there were last time, so the page holds their places
  let title = $state("");
  // svelte-ignore state_referenced_locally
  let tag = $state(file === "watch" ? "movie" : "");
  let busy = $state(false);
  let input = $state<HTMLInputElement>();
  let tidied = false;

  async function load() {
    try {
      let read = () => list(file);
      if (!tidied) { tidied = true; if (await tidy(file)) listsChanged(); else read = () => firstRead(held, () => list(file)); } // the history below picks up a moved line
      all = sameOr(all, await read()); problem = "";
      const now = inSection(all, T.sec); // not `rows`: the page may wait behind another one by now, and then that stands still
      localStorage.setItem(held, String(now.length));
      planned[file] = sameOr(planned[file], now.flatMap((e) => planKeys(e, file)));
    } catch (e) { problem = String(e); }
    loaded = true;
  }
  load();
  $effect(() => onLists(load));

  const rows = $derived(inSection(all, T.sec));
  const run = (go: () => Promise<unknown>) => attempt(go, load, (m) => (problem = m));
  async function submit(e: SubmitEvent) {
    e.preventDefault();
    const t = title.trim();
    if (!t || busy) return;
    busy = true; title = ""; // empty at once, so a second Enter cannot add it twice
    if (!(await run(() => add(file, t, tag)))) { if (title.trim()) problem = `“${t}” was not added. ${problem}`; else title = t; }
    busy = false;
    input?.focus();
  }
  let going = ""; // the line that moves now: a second press at it does nothing
  async function finish(e: Entry) {
    if (going === e.raw) return true;
    going = e.raw;
    const ok = await run(async () => { const was = await done(file, e, ymd(new Date())); listsChanged(); offerBack(T.done, e.title, async () => { await undone(file, was); if (asked?.e === e) asked = undefined; listsChanged(); }); });
    going = "";
    return ok;
  }
  const kindFor = (e: Entry) => (file === "games" ? "game" : e.tag || (file === "watch" ? "watch" : "read"));
  // What the saved lists of Discover know of a planned game: its price, and its page. Each is asked once.
  let known = $state<Record<string, Game | undefined>>({});
  const asks = new Map<string, Promise<Game | undefined>>();
  const about = (title: string) => { let p = asks.get(title); if (!p) asks.set(title, (p = named(title).then((g) => { known[title] = g; return g; }))); return p; };
  $effect(() => { if (file === "games") for (const e of rows) void about(e.title); });
  const open = (e: Entry) => run(async () => { await openTitle(e.title, kindFor(e), "", `plan:${e.title}`, "", file === "games" ? await about(e.title) : undefined); });

  $effect(() => { if (row && problem) undo.problem = problem; }); // the row has no place for it
  // The row. A finished title keeps its place until it has its stars, so nothing moves under the mouse.
  let asked = $state.raw<{ e: Entry; at: number; stars: number }>(), turn: Promise<unknown> = Promise.resolve(); // the tick, then each press on its stars
  const line = $derived.by(() => {
    const last = rows.filter((e) => e.raw !== asked?.e.raw).reverse();
    if (asked) last.splice(asked.at, 0, asked.e);
    return last;
  });
  async function tick(e: Entry) {
    if (asked?.e === e) return;
    asked = { e, at: line.indexOf(e), stars: 0 };
    const ticked = finish(e);
    turn = ticked;
    if (!(await ticked) && asked?.e === e) asked = undefined;
  }
  async function score(stars: number) {
    const mine = asked!, kind = ({ watch: "watched", reading: "read", games: "played" } as const)[file];
    asked = { ...mine, stars };
    const mark = (turn = turn.then(() => run(async () => {
      const it = rowOf(await history(kind), mine.e.title, mine.e.tag);
      if (!it) throw "The rating was not saved. The title is not among your ratings.";
      await rate(kind, it, stars);
      listsChanged();
    })));
    const ok = await mark;
    setTimeout(() => { if (asked?.e === mine.e) asked = ok ? undefined : mine; }, ok ? 900 : 0);
  }
  const sure = new Sure();
  const id = $derived(idsOf(all));
  const meta = (e: Entry) => [kindWord(e.tag), e.progress && place(e.progress), e.hours != null && hoursLabel(e.hours), ...e.extra, nextWords(e.title, e.tag)].filter((x) => x && !(file === "games" && x === "PC")).join(" · ");
</script>

{#if row}
  <Shelf title={T.h.split(" ")[0]} it="later" keep="row.{held}" items={loaded ? line : undefined} {id} {tile} row wait={before} {onall} d={70} empty={problem ? "This list could not be read now." : "Nothing here yet. Find a title at the top and add it."} />
{:else}
<Shelf title={T.h} items={loaded ? rows : undefined} {id} {tile} wait={before} d={190} empty={T.empty}>
  {#snippet add()}
    <form class="add" onsubmit={submit}>
      <input class="ti" bind:this={input} bind:value={title} placeholder={T.ph} aria-label={T.ph} />
      {#if T.types.length}
        <Segmented label="Type" value={tag} options={T.types.map(([v, label]) => ({ v, label }))} onchange={(v) => (tag = file === "watch" || tag !== v ? v : "")} />
      {/if}
      <button class="btn pri sm" disabled={!title.trim() || busy}>Add</button>
    </form>
    {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  {/snippet}
</Shelf>
{/if}

{#snippet tile(e: Entry)}
  {@const g = known[e.title]}
  {#snippet priced()}<span class="cost">{#if meta(e)}<span>{meta(e)}</span>{/if}{#if g}<Price {g} short />{/if}</span>{/snippet}
  <Tile title={e.title} kind={kindFor(e)} note={meta(e)} label="Open {e.title}" still grow={file === "games" ? undefined : `plan:${e.title}`} onopen={() => open(e)} foot={asked?.e === e ? stars : g && cost(g) ? priced : undefined}>
    {#snippet acts()}
      <button class="btn sm" aria-label="{T.done}: {e.title}" disabled={asked?.e === e} onclick={() => (row ? tick(e) : finish(e))}>{T.done}</button>
      <button class="btn sm x" class:ask={sure.key === id(e)} aria-label={sure.key === id(e) ? `Confirm: delete ${e.title}` : `Delete ${e.title}`} onclick={() => sure.hit(id(e), () => run(() => remove(file, e)))} onblur={() => sure.key === id(e) && (sure.key = "")}>
        {#if sure.key === id(e)}Sure?{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg>{/if}
      </button>
    {/snippet}
  </Tile>
{/snippet}

{#snippet stars()}{#if asked}<span class="ask-stars">{#if asked.stars}Thanks.{:else}<StarPick value={0} label="Your stars for {asked.e.title}" size={17} onchange={score} />{/if}</span>{/if}{/snippet}

<style>
  .ask-stars { display: block; margin-left: -4px; }
  .cost { display: flex; flex-wrap: wrap; gap: 0 10px; font-size: 13px; line-height: 1.35; color: var(--ink-soft); }
  .add { flex: 0 1 560px; min-width: 0; display: flex; gap: 8px; align-items: center; padding: 3px 4px 3px 14px; border-radius: 999px; background: var(--hover); }
  .ti { flex: 1; min-width: 60px; min-height: 28px; padding: 2px 0; border: 0; background: none; box-shadow: none; outline: none; }
  .add:has(.ti:focus-visible) { outline: 2px solid var(--focus, var(--accent)); }
  .x:not(.ask) { width: 28px; padding: 0; }
  .x svg { width: 13px; }
  .x.ask { padding-inline: 8px; color: var(--accent); } /* a short word: it stays beside the first button. On a line of its own the second press went to the cover */
  .problem { flex: 1 1 100%; margin: 0; color: var(--accent); font-size: 13px; }

  /* Phone: the field first. The kinds and Add go under it, or Add beside it where there are no kinds. */
  @media (max-width: 720px) {
    .add { flex: 1 1 100%; flex-wrap: wrap; border-radius: 22px; }
    .ti { flex: 1 1 calc(100% - 90px); min-height: 40px; }
    .add > .btn { margin-left: auto; }
    .x:not(.ask) { width: 44px; }
  }
</style>
