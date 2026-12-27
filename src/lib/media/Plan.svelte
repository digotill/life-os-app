<!-- What the user plans to watch, read or play next (games are all PC, so no platform is asked): the To watch, To read or Backlog section of media.rs's file.
     `short` is the column on the page: the last three planned, a tick that moves one to the scores and asks for the stars, and the field.
     Without it, the whole plan as covers. -->
<script lang="ts">
  import { attempt } from "$lib/run";
  import { Sure } from "$lib/sure.svelte";
  import { ymd } from "$lib/plan-logic";
  import { list, add, remove, tidy, done, type File } from "./api";
  import { inSection, place, hoursLabel, type Entry } from "./logic";
  import Shelf from "./Shelf.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Tile from "./Tile.svelte";
  import Short from "./Short.svelte";
  import StarPick from "./StarPick.svelte";
  import Select from "$lib/ui/Select.svelte";
  import { list as history, rate } from "./history-api";
  import { kindOf } from "./where-logic";
  import { kindWord } from "./foryou-logic";
  import { openSteam, openTitle, planned, whereTo } from "./open.svelte";
  import { slug } from "./cover-logic";
  import { undo } from "$lib/undo.svelte";
  import { nextWords } from "./where.svelte";
  import { remember, sameOr } from "$lib/remember";
  import { earlyList, firstRead, listsChanged, onLists } from "./lists";

  let { file, short = false, onall = () => {} }: { file: File; short?: boolean; onall?: () => void } = $props();
  // svelte-ignore state_referenced_locally
  const T = {
    watch: { h: "Plan to watch", sec: "To watch", done: "Watched", types: [["movie", "Film"], ["show", "Series"], ["anime", "Anime"]], ph: "Add a title to watch", sub: "Film or series", on: "Watch on", empty: "Nothing planned. Type a film, series or anime above and press Enter." },
    reading: { h: "Plan to read", sec: "To read", done: "Read", types: [["manga", "Manga"], ["comic", "Comic"]], ph: "Add a title to read", sub: "Manga or comic", on: "Read on", empty: "Nothing planned. Type a manga or comic above and press Enter." },
    games: { h: "Plan to play", sec: "Backlog", done: "Played", types: [], ph: "Add a game to play", sub: "Game", on: "", empty: "Nothing planned. Type a game above and press Enter." },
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
      planned[file] = sameOr(planned[file], now.map((e) => slug(e.title)));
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
    if (!(await run(() => add(file, t, tag)))) title = t;
    busy = false;
    input?.focus();
  }
  let going = ""; // the line that moves now: a second press at it does nothing
  async function finish(e: Entry) {
    if (going === e.raw) return true;
    going = e.raw;
    const ok = await run(async () => { await done(file, e, ymd(new Date())); listsChanged(); });
    going = "";
    return ok;
  }
  const kindFor = (e: Entry) => (file === "games" ? "game" : e.tag || (file === "watch" ? "watch" : "read"));
  const open = (e: Entry) => run(async () => { await openTitle(e.title, kindFor(e)); });

  $effect(() => { if (short && problem) undo.problem = problem; }); // the column has no place for it
  // The column. A ticked title keeps its row until it has its stars, so nothing moves under the mouse.
  let asked = $state.raw<{ e: Entry; at: number; stars: number }>();
  const three = $derived.by(() => {
    const last = rows.filter((e) => e.raw !== asked?.e.raw).reverse();
    if (asked) last.splice(asked.at, 0, asked.e);
    return last.slice(0, 3);
  });
  async function tick(e: Entry) {
    if (asked?.e === e) return;
    asked = { e, at: three.indexOf(e), stars: 0 };
    if (!(await finish(e)) && asked?.e === e) asked = undefined;
  }
  async function score(stars: number) {
    const mine = asked!, kind = ({ watch: "watched", reading: "read", games: "played" } as const)[file];
    asked = { ...mine, stars };
    const ok = await run(async () => {
      const it = (await history(kind)).filter((x) => x.title === mine.e.title).at(-1);
      if (it) await rate(kind, it, stars);
      listsChanged();
    });
    setTimeout(() => { if (asked?.e === mine.e) asked = ok ? undefined : mine; }, ok ? 900 : 0);
  }
  const sure = new Sure();
  const id = (e: Entry) => `${e.title}:${e.line}`;
  const meta = (e: Entry) => [kindWord(e.tag), e.progress && place(e.progress), e.hours != null && hoursLabel(e.hours), ...e.extra, nextWords(e.title, e.tag)].filter((x) => x && !(file === "games" && x === "PC")).join(" · ");
</script>

{#if short}
  <Short title="Your" it="plan" n={rows.length} tell="What you plan next; tick one when you are done." rows={loaded ? three : undefined} {id} max={3} empty={T.empty.replace("above", "below")} {onall} onopen={open}
    say={(e) => (asked?.e === e ? { title: e.title, note: asked.stars ? "Thanks." : "How was it?", kind: kindFor(e), slim: true } : { title: e.title, note: meta(e).replace(/^./, (c) => c.toUpperCase()) || T.sub, kind: kindFor(e) })}>
    {#snippet before(e)}<button class="tick" class:on={asked?.e === e} aria-label="{T.done}: {e.title}" onclick={() => tick(e)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg></button>{/snippet}
    {#snippet acts(e)}
      {#if asked?.e === e}<StarPick value={asked.stars} label="Your stars for {e.title}" onchange={score} />
      {:else if file === "games"}<button class="btn sm" aria-label="Open Steam at {e.title}" onclick={() => run(() => openSteam(e.title))}>Steam</button>
      {:else if kindOf(kindFor(e))}<button class="btn sm" aria-label="{T.on}: {e.title}" onclick={() => whereTo(e.title, kindFor(e))}>{T.on}</button>{/if}
    {/snippet}
    {#snippet foot()}
      <form class="add row" onsubmit={submit}>
        <input class="ti" bind:this={input} bind:value={title} placeholder={T.ph} aria-label={T.ph} />
        {#if T.types.length}<Select class="sm" label="Type" value={tag} options={T.types.map(([value, label]) => ({ value, label }))} onchange={(v) => (tag = v)} />{/if}
        <button class="btn pri sm" disabled={!title.trim() || busy}>Add</button>
      </form>
    {/snippet}
  </Short>
{:else}
<Shelf title={T.h} tell={loaded && !rows.length ? "What you plan next will stand here." : "What you plan next; add a title and press Enter."} items={loaded ? rows : undefined} {id} {tile} wait={before} d={190} empty={T.empty}>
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
  <Tile title={e.title} kind={kindFor(e)} note={meta(e)} label="Open {e.title}" still={file !== "watch"} onopen={() => open(e)}>
    {#snippet acts()}
      <button class="btn sm" aria-label="{T.done}: {e.title}" onclick={() => finish(e)}>{T.done}</button>
      <button class="btn sm x" class:ask={sure.key === id(e)} aria-label={sure.key === id(e) ? `Confirm: delete ${e.title}` : `Delete ${e.title}`} onclick={() => sure.hit(id(e), () => run(() => remove(file, e)))} onblur={() => sure.key === id(e) && (sure.key = "")}>
        {#if sure.key === id(e)}Delete?{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg>{/if}
      </button>
    {/snippet}
  </Tile>
{/snippet}

<style>
  .add { flex: 0 1 560px; min-width: 0; display: flex; gap: 8px; align-items: center; padding: 3px 4px 3px 14px; border-radius: 999px; background: var(--hover); }
  .ti { flex: 1; min-width: 60px; min-height: 28px; padding: 2px 0; border: 0; background: none; box-shadow: none; outline: none; }
  .add:has(.ti:focus-visible) { outline: 2px solid var(--focus, var(--accent)); }
  .x:not(.ask) { width: 28px; padding: 0; }
  .x svg { width: 13px; }
  .x.ask { color: var(--accent); }
  .problem { flex: 1 1 100%; margin: 0; color: var(--accent); font-size: 13px; }
  .row { margin-top: 14px; padding: 4px 5px 4px 16px; flex-wrap: nowrap; }
  .row .ti { min-height: 34px; }
  .tick { flex: none; display: grid; place-items: center; width: 44px; height: 44px; margin: 0 -6px 0 -9px; border-radius: 50%; }
  .tick svg { width: 26px; height: 26px; padding: 5px; border-radius: 50%; border: 1.5px solid var(--ink-faint); fill: none; stroke: transparent; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; transition: transform 140ms var(--ease-out), background-color 150ms var(--ease), stroke 150ms var(--ease); }
  .tick:active svg { transform: scale(0.88); }
  .tick.on svg { background: var(--accent); border-color: var(--accent); stroke: var(--accent-ink); }
  @media (hover: hover) and (pointer: fine) { .tick:not(.on):hover svg { stroke: var(--ink-soft); } }

  /* Phone: the field first. The kinds and Add go under it, or Add beside it where there are no kinds. */
  @media (max-width: 720px) {
    .add { flex: 1 1 100%; flex-wrap: wrap; border-radius: 22px; }
    .ti { flex: 1 1 calc(100% - 90px); min-height: 40px; }
    .add > .btn { margin-left: auto; }
    .row { flex-wrap: nowrap; border-radius: 999px; margin-top: 12px; }
    .row .ti { flex: 1 1 0; }
    .x:not(.ask) { width: 44px; }
  }
</style>
