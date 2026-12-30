<!-- Ideas for a break, open over Self-care: the app's own by time and the user's from `## Ideas`. One can be put away, added, or picked by chance. -->
<script lang="ts">
  import Sheet from "$lib/mind/Sheet.svelte";
  import { oneClick } from "$lib/run";
  import { offerBack } from "$lib/undo.svelte";
  import { onMenu, pickOne } from "./selfcare-logic";
  import { addLine, putIdeaAway, removeLine, type SelfCare } from "./wellbeing";

  let { sc, problem, run, onclose }: { sc: SelfCare; problem: string; run: (f: () => Promise<unknown>) => Promise<boolean>; onclose: () => void } = $props();

  const menu = $derived(onMenu(sc.ideas, sc.away ?? []));
  let idea = $state(""), picked = $state("");
  function pick() {
    picked = pickOne(menu, picked)?.text ?? "";
    requestAnimationFrame(() => document.querySelector(".ideas .now")?.scrollIntoView({ block: "nearest" }));
  }
  /** Lines written twice by hand must not break the page, so a second one gets its place in its key. */
  const once = (all: string[], i: number) => (all.indexOf(all[i]) === i ? all[i] : `${all[i]}\n${i}`);
  async function putAway(t: string) {
    if (await run(() => putIdeaAway(t, true))) offerBack("Put away", t, () => putIdeaAway(t, false));
  }
  const bringAllBack = () => run(async () => { for (const t of sc.away) await putIdeaAway(t, false); });
  function newIdea(e: SubmitEvent) {
    e.preventDefault();
    const t = idea.trim();
    if (!t) return;
    idea = "";
    run(() => addLine("Ideas", t)).then((ok) => { if (!ok) idea = t; });
  }
</script>

{#snippet cross()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg>{/snippet}

<Sheet label="Ideas for a break" wide {onclose}>
  {#snippet head()}<h2>Ideas for a break</h2>{/snippet}
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  <div class="ideas">
    {#each menu as g (g.time)}
      {@const own = g.time === "Yours"}
      <div class="group">
        <h3>{g.time}</h3>
        <ul>
          {#each g.ideas as t, i (once(g.ideas, i))}
            <li class:now={picked === t}><span>{t}</span>
              {#if own}
                <button class="x" aria-label="Delete {t}" onclick={oneClick(() => run(() => removeLine("Ideas", t)))}>{@render cross()}</button>
              {:else}
                <button class="x" aria-label="Put away {t}" onclick={() => putAway(t)}>{@render cross()}</button>
              {/if}
            </li>
          {:else}
            <li class="none">{own ? "Nothing of yours yet." : "All put away."}</li>
          {/each}
        </ul>
        {#if own}
          <form class="add" onsubmit={newIdea}>
            <input class="field" bind:value={idea} placeholder="Add an idea" aria-label="Add an idea" />
            <button class="btn sm" disabled={!idea.trim()}>Add</button>
          </form>
        {/if}
      </div>
    {/each}
  </div>
  {#snippet foot()}
    {#if sc.away?.length}<button class="back left" onclick={bringAllBack}>Bring back the {sc.away.length} you put away</button>{/if}
    <button class="btn pri" onclick={pick}>{picked ? "Another one" : "Pick one for me"}</button>
  {/snippet}
</Sheet>

<style>
  h2 { flex: 1; min-width: 0; margin: 0; font-size: 24px; line-height: 40px; }
  .ideas { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 22px 32px; padding: 10px 0 4px; }
  .group { min-width: 0; }
  h3 { margin: 0 0 4px; font-size: 18px; font-weight: 700; color: var(--accent); }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 44px; padding: 4px 0 4px 10px; margin-left: -10px; border-radius: 12px; font-size: 18px; line-height: 1.3; }
  li span { min-width: 0; overflow-wrap: anywhere; }
  li.now { background: var(--gold); color: var(--gold-ink); font-weight: 700; }
  li.now .x { color: inherit; }
  .none { color: var(--ink-soft); }
  .add { display: flex; align-items: center; gap: 8px; margin: 4px 0; }
  .add input { flex: 1; min-width: 0; }
  .back { padding: 0; text-decoration: underline; text-underline-offset: 3px; text-align: left; }
  .x { flex: none; display: grid; place-items: center; min-width: 30px; height: 30px; border-radius: 999px; color: var(--ink-faint); }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .problem { margin: 0; color: var(--accent); }
  /* The crosses show when the line has the pointer or the keys: 28 at once are noise. */
  @media (hover: hover) and (pointer: fine) { li .x { opacity: 0; } li:hover .x, li .x:focus-visible { opacity: 1; } .x:hover { background: var(--hover); } }
  @media (max-width: 720px) { li { font-size: 16px; } .x { min-width: 44px; height: 44px; } .add .field { min-height: 44px; font-size: 16px; } .add .btn, .back { min-height: 44px; } }
</style>
