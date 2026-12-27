<!-- For you: shelves of things he may like, under what he has and plans. foryou.rs fills them in the background: new releases every day,
     Claude's lists twice a week or with Fresh picks, each with its pictures. The page shows the saved lists and never waits for the network.
     New lists show when the page opens next, or when he presses Show new picks, so nothing moves under his mouse.
     `short` is the column on the page: one of each shelf in turn, four in all. -->
<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { invoke } from "@tauri-apps/api/core";
  import { remember, sameOr } from "$lib/remember";
  import { onPhone } from "$lib/phone";
  import { NO_KEY, needsKey } from "$lib/claude";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { undo } from "$lib/undo.svelte";
  import { add } from "./api";
  import { openTitle, planned, inPlan } from "./open.svelte";
  import { slug } from "./cover-logic";
  import { loose, keepCover, loadCovers } from "./covers.svelte";
  import { small, steamId, planAs, linkWord, same, ended, type Page, type Pick, type Status, type View } from "./foryou-logic";
  import { earlyList, firstRead, listsChanged } from "./lists";
  import Shelf from "./Shelf.svelte";
  import Short from "./Short.svelte";
  import Tile from "./Tile.svelte";

  let { page, short = false, onall = () => {} }: { page: Page; short?: boolean; onall?: () => void } = $props();
  // svelte-ignore state_referenced_locally
  const HELD = `foryou.${page}`;
  // svelte-ignore state_referenced_locally
  const last: View | undefined = remember<{ view?: View }>(HELD, () => ({ view })).view ?? earlyList<View>(HELD);
  let view = $state.raw<View | undefined>(last);
  let next = $state<View>(); // made while the page was open, shown when he asks
  let status = $state<Status>({ busy: false, step: "", problem: "" });
  let problem = $state("");
  let went = $state<Partial<Record<string, "refused">>>({}); // refused here: it stays in its place until the page opens again. "Planned" comes from the plan itself
  // The shelves of last time, so the page holds their places before the file is read.
  const held: [string, number, boolean][] = (() => { try { const v = JSON.parse(localStorage.getItem(HELD) ?? "[]"); return Array.isArray(v) ? v : []; } catch { return []; } })();

  const ask = () => invoke<View>("foryou_list", { page });
  // the run put the new pictures on disk: know them before the shelf shows
  const read = async (list = ask) => (await Promise.all([list(), loadCovers()]))[0];
  /** Their covers stay out of OneDrive until he plans one. Told before a cover can ask for its picture. */
  const note = (v?: View) => { for (const l of v?.lists ?? []) for (const p of l.picks) loose(p.title); };
  note(last);
  function show(v: View) {
    note(v);
    view = sameOr(view, v); next = undefined; went = {};
    localStorage.setItem(HELD, JSON.stringify(v.lists.map((l) => [l.title, l.picks.length, l.from === "claude"])));
  }
  let gone = false, timer: ReturnType<typeof setTimeout>;
  onDestroy(() => { gone = true; clearTimeout(timer); });
  /** Follows a run until it ends, in whichever process it runs. */
  async function follow(asked = false) {
    clearTimeout(timer);
    const was = status.busy || asked;
    try { status = await invoke<Status>("foryou_status"); } catch (e) { status = { busy: false, step: "", problem: String(e) }; }
    if (gone) return;
    if (status.busy) timer = setTimeout(follow, 2000);
    else if (was) { const v = await read().catch(() => undefined); if (v && !gone) { if (view?.lists.length) { if (!same(v.lists, view.lists)) next = v; } else show(v); } }
  }
  read(() => firstRead(HELD, ask)).then((v) => { if (!gone) show(v); }, (e) => (problem = String(e))).then(() => follow());

  async function fresh() {
    problem = "";
    status = { busy: true, step: "Starting", problem: "" };
    try { await invoke("foryou_fresh"); } catch (e) { problem = String(e); }
    follow(true);
  }
  const act = async (go: () => Promise<unknown>) => { problem = ""; try { await go(); return true; } catch (e) { problem = String(e); return false; } };
  const key = (p: Pick) => `${p.kind}:${p.title}`;
  const open = (p: Pick) => act(() => openTitle(p.title, p.kind, p.link));
  async function plan(p: Pick) {
    const { file, tag } = planAs(p.kind), s = slug(p.title);
    if (inPlan(p.title, p.kind)) return;
    planned[file] = [...(planned[file] ?? []), s]; // at once, so a second press cannot plan it twice
    if (!(await act(() => add(file, p.title, tag)))) { planned[file] = planned[file]!.filter((x) => x !== s); return; }
    await keepCover(p.title);
    listsChanged(); // the plan reads its file again
  }
  async function refuse(p: Pick, back = false) {
    const k = key(p);
    if (back) delete went[k]; else went[k] = "refused";
    if (!(await act(() => invoke("foryou_refuse", { title: p.title, kind: p.kind, back })))) { if (back) went[k] = "refused"; else delete went[k]; }
  }
  // Picked once for each list that comes, and once more when the plan is known: a title that he plans or refuses here keeps its row.
  const four = $derived.by(() => {
    const lists = view?.lists, plan = planned[planAs({ games: "game", watch: "movie", read: "manga" }[page]).file];
    if (!lists) return undefined;
    plan === undefined;
    return untrack(() => {
      const all = new Map<string, Pick>();
      for (let i = 0; i < 40; i++) for (const l of lists) if (l.picks[i] && !inPlan(l.picks[i].title, l.picks[i].kind)) all.set(key(l.picks[i]), l.picks[i]);
      return [...all.values()].slice(0, 4);
    });
  });
  $effect(() => { if (short && problem) undo.problem = problem; }); // the column has no place for it
  const did = (p: Pick) => went[key(p)] ?? (inPlan(p.title, p.kind) ? "planned" : undefined);
  const FROM = { games: [["Steam", "https://store.steampowered.com"]], watch: [["AniList", "https://anilist.co"], ["TVmaze", "https://www.tvmaze.com"]], read: [["AniList", "https://anilist.co"]] };
</script>

{#if short}
  <Short title="Picked" it="for you" n={view?.lists.reduce((n, l) => n + l.picks.length, 0)} tell="New things that may fit you; press one to see it." rows={four} id={key} max={4} {onall} onopen={open}
    empty={status.busy ? `${status.step}. You can leave this page.` : "Nothing here yet. New releases come every day."}
    say={(p) => ({ title: p.title, note: did(p) === "refused" ? "Not coming back" : small(p, view?.today ?? ""), kind: view?.test ? "" : p.kind, like: p.kind, steam: steamId(p.link), label: `${linkWord(p)}: ${p.title}` })}>
    {#snippet acts(p)}
      {#if did(p) === "refused"}<button class="btn sm" aria-label="Undo: {p.title}" onclick={() => refuse(p, true)}>Undo</button>
      {:else}
        {#if page === "games"}<button class="btn sm" aria-label="Open Steam: {p.title}" onclick={() => open(p)}>Steam</button>
        {:else if did(p)}<span class="on">On your plan</span>
        {:else}<button class="btn sm" aria-label="Plan it: {p.title}" onclick={() => plan(p)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>Plan</button>{/if}
        {#if !did(p)}<button class="no" aria-label="Not for me: {p.title}" onclick={() => refuse(p)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 4.5l7 7M11.5 4.5l-7 7" /></svg></button>{/if}
      {/if}
    {/snippet}
    {#snippet start()}{#if !onPhone()}<button class="btn sm" disabled={status.busy} onclick={fresh}>{status.busy ? "Picking…" : "Fresh picks"}</button>{/if}{/snippet}
  </Short>
{:else}
<section class="foryou" data-tell="New releases that may fit you." aria-label="For you">
  <header>
    <h2 class="top">Picked for you</h2>
    {#if next}<button class="btn sm pri" onclick={() => show(next!)}>Show new picks</button>
    {:else if !onPhone()}<button class="btn sm" disabled={status.busy} onclick={fresh}>{status.busy ? "Picking…" : "Fresh picks"}</button>{/if}
    <p class="say" role="status">{status.busy ? `${status.step}. You can leave this page.` : needsKey(status.problem) ? "" : ended(status, page)}</p>
    <p class="from">Releases from {#each FROM[page] as [name, url], i}{i ? " and " : ""}<button onclick={() => act(() => invoke("open_link", { url }))}>{name}</button>{/each}</p>
  </header>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  {#if view?.no_key || needsKey(status.problem)}<div class="nokey"><p>{needsKey(status.problem) ? status.problem : NO_KEY}</p><KeyLink problem={NO_KEY} /></div>{/if}

  {#if view}
    {#key view}
      <div in:fade={{ duration: last ? 0 : 320 }}>
        {#each view.lists as l, i (l.from + l.title)}
          <div class:two={l.from === "claude"}>
            <Shelf title={l.title} items={l.picks} id={key} {tile} row d={i * 30}>
              {#snippet add()}
                {#if l.made === view!.today}<span class="new"><i></i>New today</span>{/if}
                {#if l.from === "claude"}<span class="by">From Claude</span>{/if}
              {/snippet}
            </Shelf>
          </div>
        {:else}
          <p class="none">Nothing here yet. New releases come by themselves every day.{onPhone() ? "" : " Press Fresh picks for lists made for you."}</p>
        {/each}
      </div>
    {/key}
  {:else}
    {#each held as [title, n, two]}<div class:two><Shelf {title} items={undefined} id={key} {tile} row wait={n} /></div>{/each}
  {/if}
</section>
{/if}

{#snippet tile(p: Pick)}
  {@const now = did(p)}
  <div class="one" class:off={now === "refused"}>
    <Tile title={p.title} kind={view?.test ? "" : p.kind} steam={steamId(p.link)} note={now === "refused" ? "Not coming back" : now ? "In your plan" : small(p, view?.today ?? "")} done={now === "planned" ? "Planned" : ""}
      still={planAs(p.kind).file !== "watch"} label="{linkWord(p)}: {p.title}" onopen={() => open(p)}>
      {#snippet acts()}
        {#if now === "refused"}<button class="btn sm" aria-label="Undo: {p.title}" onclick={() => refuse(p, true)}>Undo</button>
        {:else}
          {#if !now}
            <button class="btn sm" aria-label="Plan it: {p.title}" onclick={() => plan(p)}>Plan it</button>
            <button class="btn sm" aria-label="Not for me: {p.title}" onclick={() => refuse(p)}>Not for me</button>
          {/if}
          <button class="btn sm" aria-label="Open {linkWord(p)}: {p.title}" onclick={() => open(p)}>{linkWord(p)}</button>
        {/if}
      {/snippet}
    </Tile>
  </div>
{/snippet}

<style>
  header { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; margin: 14px 0 20px; }
  .top { margin: 0; font-size: 32px; font-weight: 700; letter-spacing: -0.02em; line-height: 1.2; }
  .say { flex: 1; min-width: 120px; margin: 0; font-size: 14px; color: var(--ink-soft); }
  .from { margin: 0; font-size: 13px; color: var(--ink-faint); }
  .from button { padding: 4px 0; color: inherit; font-size: inherit; text-decoration: underline; text-underline-offset: 3px; text-decoration-color: color-mix(in srgb, currentColor 40%, transparent); }
  .from button:hover { color: var(--ink); }
  .new { display: inline-flex; align-items: center; gap: 6px; font-size: 13px; font-weight: 600; color: var(--accent); }
  .new i { width: 7px; height: 7px; border-radius: 50%; background: var(--accent); }
  .by { font-size: 13px; color: var(--ink-faint); }
  .on { flex: none; font-size: 13.5px; color: var(--ink-soft); }
  .no { flex: none; display: grid; place-items: center; width: 44px; height: 44px; margin-left: -8px; border-radius: 50%; color: var(--ink-soft); }
  .no svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.9; stroke-linecap: round; }
  .one { min-width: 0; transition: opacity 180ms var(--ease-out); }
  /* the reason may take two lines: cut short it says nothing */
  .one :global(.note) { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; white-space: normal; }
  .two :global(.cap) { min-height: calc(2 * 15px * 1.4 + 2 * 13px * 1.35); } /* Claude's reasons: the place is there before they are */
  .two :global(.hold) { padding-bottom: 17.5px; }
  .one.off { opacity: 0.5; }
  .one.off:hover, .one.off:focus-within { opacity: 0.85; }
  .none { margin: 0 0 34px; color: var(--ink-faint); }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 13px; }
  .nokey { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; margin: 0 0 14px; }
  .nokey p { margin: 0; font-size: 14px; color: var(--ink-soft); }
  @media (max-width: 720px) {
    header { margin: 8px 0 12px; }
    .top { font-size: 22px; }
    .from { flex-basis: 100%; }
    .from button { padding: 12px 0; }
  }
</style>
