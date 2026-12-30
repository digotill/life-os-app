<!-- What Claude says about the workouts: a line, and changes that each go in with one press, and out again with Undo. -->
<script lang="ts">
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { clock, same } from "./live";
  import { changed, review, type Change, type Routine } from "./gym";
  import { gymLib, needLib } from "./lib.svelte";
  import { advice } from "./heard.svelte";

  let { routines, onapply }: { routines: Routine[]; /** false when it was not saved */ onapply: (next: Routine[], says: string) => Promise<boolean> } = $props();

  let now = $state(Date.now());
  $effect(() => { if (!advice.busy) return; const t = setInterval(() => (now = Date.now()), 1000); return () => clearInterval(t); });
  export async function ask() {
    if (advice.busy) return;
    const me = ++advice.turn;
    Object.assign(advice, { busy: true, since: (now = Date.now()), problem: "", note: "", changes: [], done: false });
    try {
      await needLib();
      const a = await review(gymLib.all.filter((m) => m.set !== "p" && m.set !== "q").map((m) => m.name));
      if (me === advice.turn) Object.assign(advice, { note: a.note, changes: a.changes, done: true });
    } catch (e) { if (me === advice.turn) Object.assign(advice, { problem: String(e), done: true }); }
    if (me === advice.turn) advice.busy = false;
  }
  const says = (c: Change) => (!c.old ? `Add ${c.name}` : !c.name ? `Take out ${c.old}` : same(c.old, c.name) ? `${c.name}: ${c.target}` : `${c.name} in place of ${c.old}`);
  const what = (c: Change) => (c.name && !same(c.old, c.name) && c.target ? c.target : "");
  async function take(c: Change) {
    const next = changed(routines, c);
    if (!next || (await onapply(next, `${says(c)}, ${c.workout}`))) advice.changes = advice.changes.filter((x) => x !== c);
  }
</script>

{#if advice.busy || advice.done}
  <section class="card said" aria-live="polite" data-tell="What Claude would change in your workouts">
    <header><h3>{advice.busy ? "Claude looks at your workouts" : "From Claude"}</h3>
      <button class="btn sm" onclick={() => { advice.turn++; Object.assign(advice, { busy: false, done: false }); }}>{advice.busy ? "Stop" : "Close"}</button></header>
    {#if advice.busy}<p class="soft">{clock(Math.max(0, Math.round((now - advice.since) / 1000)))}. It goes on while you look around.</p>
    {:else if advice.problem}<p class="soft" role="alert">{advice.problem} <KeyLink problem={advice.problem} /></p>
    {:else}
      {#if advice.note}<p>{advice.note}</p>{/if}
      {#if advice.changes.length}
        <ul>{#each advice.changes as c (c)}
          <li><span><b>{says(c)}</b><small>{c.workout}{what(c) ? `, ${what(c)}` : ""}. {c.why}</small></span>
            <span class="two"><button class="btn sm" onclick={() => (advice.changes = advice.changes.filter((x) => x !== c))}>No</button><button class="btn sm pri" onclick={() => take(c)}>Do it</button></span></li>
        {/each}</ul>
      {:else}<p class="soft">Nothing left to change.</p>{/if}
    {/if}
  </section>
{/if}

<style>
  .said { padding: 18px 20px; margin-bottom: 14px; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  h3 { margin: 0; font-size: 18px; font-weight: 700; }
  p { margin: 8px 0 0; max-width: 75ch; line-height: 1.5; }
  .soft { font-size: 14.5px; color: var(--ink-soft); }
  ul { margin: 12px 0 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 10px 0; border-top: 1px solid var(--card-line); }
  li > span:first-child { min-width: 0; overflow-wrap: anywhere; }
  b { display: block; font-weight: 600; }
  small { display: block; font-size: 14px; color: var(--ink-soft); }
  .two { flex: none; display: flex; gap: 6px; }
  @media (max-width: 720px) { li { flex-wrap: wrap; } .two { flex: 1 1 100%; } .two .btn { flex: 1; } }
</style>
