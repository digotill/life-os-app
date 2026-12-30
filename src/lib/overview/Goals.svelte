<!-- The daily goals, a row each with a number to reach. Plus adds one, minus takes one back. Edit changes goals.md.
     `only`: the rows of these goals and nothing else, for the evening. -->
<script lang="ts">
  import { addGoal, type Goal } from "$lib/today";
  import { saving } from "$lib/run";
  import { dayFile } from "./day.svelte";
  import { Sure } from "$lib/sure.svelte";

  let { goals = $bindable(), only, onsave }: { goals: Goal[]; only?: string[]; /** `g`: the one that was counted */ onsave: (g?: Goal) => void } = $props();

  // ---- Edit: the list in goals.md. Today's file follows at once through onsave. ----
  let editing = $state(false);
  let problem = $state("");
  let fresh = $state({ name: "", target: 1 });
  const sure = new Sure();
  const tidy = (s: string) => s.trim().replace(/\s+/g, " ");

  async function change(g: Goal, name: string, target: number) {
    name = tidy(name);
    if (name === g.name && target === g.target) return;
    try {
      await dayFile.changeGoal(g, name, target);
      problem = "";
    } catch (e) { problem = String(e); }
  }
  async function drop(g: Goal) {
    try {
      await dayFile.dropGoal(g);
      problem = "";
    } catch (e) { problem = String(e); }
  }
  async function add(e: SubmitEvent) {
    e.preventDefault();
    const name = tidy(fresh.name), target = Math.round(fresh.target);
    if (!name) return;
    fresh = { name: "", target: 1 }; // empty at once, so a second Enter cannot add it twice
    try {
      await saving(addGoal(name, target));
      goals = [...goals, { name, done: 0, target }];
      problem = "";
      onsave();
    } catch (err) { problem = String(err); if (!fresh.name) fresh = { name, target }; }
  }

  function step(g: Goal, by: number) {
    const next = Math.max(0, Math.min(g.target, g.done + by));
    if (next === g.done) return;
    g.done = next;
    onsave(g);
  }
</script>

<section class="goals" class:bare={!!only} aria-label="Daily goals">
  {#if !only}<header><h3>Daily goals</h3><button class="ed" aria-pressed={editing} onclick={() => { editing = !editing; problem = ""; }}>{editing ? "Done" : goals.length ? "Edit" : "Add one"}</button></header>{/if}
  {#if editing}
    <div class="edit">
      {#each goals as g (g.name)}
        <div class="er">
          <input class="field nm" value={g.name} aria-label="Name of {g.name}" maxlength="40" onchange={(e) => change(g, e.currentTarget.value, g.target)} />
          <input class="field tg" type="number" min="1" max="999" value={g.target} aria-label="Target for {g.name}" onchange={(e) => change(g, g.name, Math.max(1, Math.round(+e.currentTarget.value || 1)))} />
          <button class="x" class:ask={sure.key === g.name} aria-label={sure.key === g.name ? `Confirm: delete ${g.name}` : `Delete ${g.name}`} onclick={() => sure.hit(g.name, () => drop(g))} onblur={() => sure.key === g.name && (sure.key = "")}>
            {#if sure.key === g.name}Delete?{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg>{/if}
          </button>
        </div>
      {/each}
      <form class="er" onsubmit={add}>
        <input class="field nm" placeholder={goals.length ? "Add a goal, like Stretch" : "Your first goal, like Water"} aria-label="New goal" maxlength="40" bind:value={fresh.name} />
        <input class="field tg" type="number" min="1" max="999" aria-label="Target for the new goal" bind:value={fresh.target} />
        <button class="btn sm pri" disabled={!fresh.name.trim()}>Add</button>
      </form>
      <p class="hint">The target is how many a day: 8 glasses, 1 workout. Each day keeps its own count.</p>
      {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
    </div>
  {:else}
    {#each only ? goals.filter((g) => only.includes(g.name)) : goals as g (g.name)}
      <div class="goal" class:met={g.done >= g.target}>
        <span class="name">{g.name}</span>
        <button class="by" onclick={() => step(g, -1)} disabled={g.done === 0} aria-label={`Take one off ${g.name}`}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8h8" /></svg></button>
        <span class="nums"><b>{g.done}</b> of {g.target}</span>
        <button class="by" onclick={() => step(g, 1)} disabled={g.done >= g.target} aria-label={`${g.name}, ${g.done} of ${g.target}. Add one`}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 4v8M4 8h8" /></svg></button>
      </div>
    {/each}
  {/if}
</section>

<style>
  .goals { margin-top: 8px; padding-top: 8px; border-top: 1px solid var(--card-line); }
  header { display: flex; align-items: center; justify-content: space-between; }
  h3 { margin: 0; font-size: 13px; font-weight: 600; color: var(--ink-soft); }
  .ed { min-height: 28px; padding: 0; font-size: 13px; font-weight: 600; color: var(--accent); }
  .goal { display: flex; align-items: center; gap: 8px; min-height: 42px; }
  .name { flex: 1; min-width: 0; overflow-wrap: anywhere; font-weight: 600; }
  .nums { min-width: 58px; text-align: center; font-variant-numeric: tabular-nums; color: var(--ink-soft); }
  .nums b { color: var(--ink); }
  .met .nums, .met .nums b { color: var(--accent); }
  .by { flex: none; width: 32px; height: 32px; border-radius: 50%; display: grid; place-items: center; background: var(--hover); transition: transform 160ms var(--ease-out); }
  .by:active { transform: scale(0.9); }
  .by:disabled { opacity: 0.4; }
  .by svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .edit { display: grid; grid-template-columns: minmax(0, 1fr); gap: 6px; }
  .er { display: flex; align-items: center; gap: 8px; }
  .er .nm { flex: 1; min-width: 0; }
  .er .tg { width: 72px; font-variant-numeric: tabular-nums; }
  .x { flex: none; min-width: 28px; height: 28px; border-radius: 14px; display: grid; place-items: center; color: var(--ink-faint); }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .x.ask { padding: 0 8px; font-size: 12px; font-weight: 600; color: var(--accent); }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: var(--hover); color: var(--accent); } }
  .hint { margin: 4px 0 0; font-size: 12px; color: var(--ink-faint); }
  .problem { margin: 2px 0 0; font-size: 12px; color: var(--accent); }
  .bare { margin: 0; padding: 0; border: 0; }
  .bare .goal { min-height: 46px; padding-left: 38px; border-top: 1px solid var(--card-line); } /* its name under the names of the rows above */
  .bare .name { font-weight: 400; }
  @media (max-width: 720px) {
    .by { width: 44px; height: 44px; }
    .bare .goal { min-height: 54px; }
    .er input, .x, .ed { min-height: 44px; min-width: 44px; }
  }
</style>
