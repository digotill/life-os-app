<!-- The user's own exercises beside those with a picture. One press gives them the names of the library, in the plan and in every workout. -->
<script lang="ts">
  import { untrack } from "svelte";
  import Sheet from "$lib/mind/Sheet.svelte";
  import Finder from "./Finder.svelte";
  import Still from "./Still.svelte";
  import { pairs, type Move, type Pair } from "./library";
  import { gymLib } from "./lib.svelte";
  import { same } from "./live";

  let { own, only = "", kept, onreplace, onback, onclose }: {
    own: { name: string; n: number }[]; /** just this one */ only?: string; /** there are old names to go back to */ kept: boolean;
    /** the problem, or "" when it is done */ onreplace: (all: { from: string; to: string }[]) => Promise<string>; onback: () => Promise<string>; onclose: () => void;
  } = $props();

  let rows = $state.raw<Pair[]>(untrack(() => pairs(own, gymLib.all))), choosing = $state.raw<Pair | null>(null), busy = $state(false), problem = $state("");
  const shown = $derived(only ? rows.filter((r) => same(r.name, only)) : rows);
  const picked = $derived(shown.filter((r) => r.on && r.to));
  const set = (r: Pair, to: Partial<Pair>) => (rows = rows.map((x) => (x === r ? { ...x, ...to } : x)));
  /** Who has that name already, or gets it. Two exercises never become one. */
  const holds = (r: Pair, to: string) => own.find((o) => same(o.name, to) && !same(o.name, r.name) && !picked.some((p) => same(p.name, o.name)))?.name ?? picked.find((p) => p !== r && same(p.to, to))?.name;
  function turn(r: Pair) {
    problem = "";
    const who = !r.on && holds(r, r.to);
    if (who) problem = `${r.to} is taken by ${who}. Two exercises can't become one.`; else set(r, { on: !r.on });
  }
  function choose(name: string, move?: Move) {
    const r = choosing!, who = holds(r, name);
    choosing = null;
    problem = who ? `${name} is taken by ${who}. Two exercises can't become one.` : "";
    if (!who) set(r, { to: name, move: move ?? gymLib.of(name), on: true });
  }
  async function go(what: () => Promise<string>) {
    if (busy) return;
    busy = true;
    problem = await what();
    busy = false;
    if (!problem) onclose();
  }
  const parts = $derived([
    { head: "", rows: shown.filter((r) => r.to && (r.on || r.move === gymLib.of(r.name))) },
    { head: only ? "" : "Is it this one?", rows: shown.filter((r) => r.to && !r.on && r.move !== gymLib.of(r.name)) },
    { head: only ? "" : "No picture found", rows: shown.filter((r) => !r.to) },
  ].filter((p) => p.rows.length));
</script>

<Sheet label={only ? "Another name" : "Your exercises"} wide onclose={() => { if (choosing) choosing = null; else onclose(); }}>
  {#snippet head()}<h2>{choosing ? `Instead of ${choosing.name}` : only ? "Another name" : "Your exercises"}</h2>{/snippet}
  {#snippet foot()}
    {#if choosing}<button class="btn" onclick={() => (choosing = null)}>Back to yours</button>
    {:else}
      {#if kept && !only}<button class="btn old" disabled={busy} onclick={() => go(onback)}>Put the old names back</button>{/if}
      <button class="btn" onclick={onclose}>Close</button>
      <button class="btn pri" disabled={busy || !picked.length} onclick={() => go(() => onreplace(picked.map((r) => ({ from: r.name, to: r.to }))))}>{busy ? "Replacing…" : picked.length > 1 ? `Replace ${picked.length}` : "Replace"}</button>
    {/if}
  {/snippet}
  {#if choosing}
    <div class="tall"><Finder go="Take it" onpick={choose} /></div>
  {:else}
    <p class="soft">They get the name and the picture of the library. Your sets, records and plans move along.</p>
    {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
    {#each parts as p (p.head)}
      {#if p.head}<h3>{p.head}</h3>{/if}
      <ul>
        {#each p.rows as r (r.name)}
          <li class:off={r.to && !r.on}>
            {#if r.to}
              <button class="row" role="checkbox" aria-checked={r.on} aria-label="{r.name} becomes {r.to}" onclick={() => turn(r)}>
                <span class="tick" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M3.5 8.5l3 3 6-7" /></svg></span>
                <span class="pic"><Still id={r.move?.id} name={r.to} /></span>
                <span class="what"><b>{r.to}</b><small>{r.name}{r.n ? `, ${r.n} ${r.n === 1 ? "workout" : "workouts"}` : ""}</small></span>
              </button>
            {:else}
              <span class="row"><span class="tick gone"></span><span class="pic"><Still name={r.name} /></span><span class="what"><b>{r.name}</b><small>{r.n ? `${r.n} ${r.n === 1 ? "workout" : "workouts"}` : "Only in your plan"}</small></span></span>
            {/if}
            <button class="btn sm" aria-label="Choose another one for {r.name}" onclick={() => (choosing = r)}>{r.to ? "Another" : "Choose"}</button>
          </li>
        {/each}
      </ul>
    {:else}<p class="soft">All of yours have their picture.</p>{/each}
  {/if}
</Sheet>

<style>
  h2 { flex: 1; min-width: 0; margin: 4px 0 6px; font-size: 26px; font-weight: 700; overflow-wrap: anywhere; }
  h3 { margin: 20px 0 6px; font-size: 17px; font-weight: 700; }
  .tall { min-height: 62vh; padding: 3px 6px 3px 3px; }
  .soft { margin: 0 0 12px; color: var(--ink-soft); font-size: 15px; }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 15px; }
  .old { margin-right: auto; }
  ul { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 4px 22px; margin: 0; padding: 0 4px 0 0; list-style: none; }
  li { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .row { flex: 1; display: flex; align-items: center; gap: 12px; min-width: 0; min-height: 68px; padding: 4px 6px; border-radius: 14px; text-align: left; transition: background-color 150ms var(--ease-out); }
  .tick { flex: none; display: grid; place-items: center; width: 24px; height: 24px; border-radius: 50%; background: var(--accent); color: var(--accent-ink); }
  .tick svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .off .tick { background: none; box-shadow: inset 0 0 0 1.6px var(--ink-faint); color: transparent; }
  .tick.gone { background: none; }
  .pic { flex: none; width: 58px; padding: 3px; border-radius: 14px; background: color-mix(in oklab, var(--accent) 6%, var(--card)); }
  .what { min-width: 0; overflow-wrap: anywhere; }
  b { display: block; font-size: 16px; font-weight: 600; line-height: 1.25; }
  small { display: block; font-size: 14px; color: var(--ink-soft); }
  li > .btn { flex: none; }
  @media (hover: hover) and (pointer: fine) { button.row:hover { background: var(--hover); } }
  @media (max-width: 860px) { ul { grid-template-columns: minmax(0, 1fr); } }
</style>
