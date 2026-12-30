<!-- One calm line over all lists: how many are late and how many are due in the next 7 days. The lists under it say which, a press on the number says it for all lists at once, by day in a small panel, with their ticks,
     and a press on a name there goes to it. -->
<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { parse } from "$lib/plan-logic";
  import { settle } from "$lib/settle";
  import { onBack } from "$lib/ui/back";
  import { noteTall, tallOf } from "$lib/ui/hold";
  import { pop } from "$lib/ui/pop";
  import { room } from "$lib/ui/room";
  import type { Desk } from "./desk.svelte";
  import { soon, type Soon } from "./logic";

  let { desk, onopen }: { desk: Desk; onopen: (id: string, key: string) => void } = $props();

  const list = $derived(soon(desk.groups, desk.today));
  const late = $derived(list.filter((x) => x.n < 0));
  const next = $derived(list.filter((x) => x.n >= 0));
  const twice = $derived(new Set(list.filter((x, i) => list.some((y, k) => k !== i && y.name === x.name)).map((x) => x.name))); // these say where they are from
  const day = (x: Soon) => (x.n === 0 ? "Today" : x.n === 1 ? "Tomorrow" : `${x.n === 7 ? "Next " : ""}${fmtDate(parse(x.date), { weekday: "short" })}`);

  let held = $state.raw<Soon[] | null>(null); // what the open panel shows: one that is ticked stays in its place until it shuts
  const byDay = $derived(Map.groupBy(held ?? [], (x) => x.n));
  const left = $derived(new Set(next.map((x) => x.id + x.key)));
  let root = $state<HTMLElement>(), sum = $state<HTMLElement>();
  function shut() { if (root?.contains(document.activeElement)) sum?.focus({ preventScroll: true }); held = null; }
  $effect(() => (held ? onBack(shut) : undefined));

  // svelte-ignore state_referenced_locally
  const fast = desk.loaded; // a second visit has its text at once
  const letters = (node: HTMLElement) => {
    requestAnimationFrame(() => { if (node.isConnected) noteTall("plan-line", node.parentElement!.offsetHeight); }); // measured here it would lay out the page twice
    if (!fast) settle(node);
  };
</script>

<svelte:window
  onpointerdown={(e) => { if (held && !root?.contains(e.target as Node)) held = null; }}
  onkeydowncapture={(e) => { if (held && e.key === "Escape") { e.preventDefault(); e.stopPropagation(); shut(); } }}
/>

<!-- While it loads it is as tall as last time, so the cards under it stand still. -->
<div class="page-sub rise" style="--d: 70ms" style:min-height={desk.loaded ? undefined : `${tallOf("plan-line")}px`}>
  {#if desk.loaded}
    <span use:letters>
      {#if late.length}<button class="late" onclick={() => onopen(late[0].id, late[0].key)}>{late.length} late</button>{/if}
      {#if next.length || held}
        {late.length ? "· " : ""}<span class="due" bind:this={root}><button class="sum" aria-haspopup="dialog" aria-expanded={!!held} bind:this={sum} onclick={() => (held = held ? null : next)}>{next.length} due in the next 7 days</button>{#if held}
          <div class="pop float scrolls whole" role="dialog" aria-label="Due in the next 7 days" use:room transition:pop>
            {#each byDay as [n, all] (n)}
              <h2>{day(all[0])}</h2>
              {#each all as x (x.id + x.key)}
                {@const done = !left.has(x.id + x.key)}
                <div class="line" class:done>
                  {#if x.key}<button class="tick" role="checkbox" aria-checked={done} aria-label={x.name} onclick={() => desk.tick(x.key, !done)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg></button>{:else}<i class="flag" aria-hidden="true"></i>{/if}
                  <button class="name" aria-label="Go to {x.name}" onclick={() => { held = null; onopen(x.id, x.key); }}>{x.name}{#if twice.has(x.name) && x.from !== x.name}<small>{x.from}</small>{/if}</button>
                </div>
              {/each}
            {/each}
          </div>
        {/if}</span>.
      {:else if desk.groups.some((g) => g.items.length)}{late.length ? "· Nothing else is" : "Nothing is"} due in the next 7 days.
      {:else}What do you want to do next?{/if}
    </span>
  {:else}<i class="wait" aria-hidden="true"></i>{/if}
</div>

<style>
  button { max-width: 100%; padding: 0; border-radius: 6px; color: var(--ink); font-weight: 600; text-align: left; overflow-wrap: anywhere; }
  .late, .sum { text-shadow: inherit; }
  .late { color: var(--bad); }
  .due { position: relative; display: inline-block; }
  .sum { color: inherit; font-weight: inherit; text-decoration: underline dotted var(--ink-faint); text-underline-offset: 3px; }
  .wait { display: inline-block; width: min(320px, 70%); height: 12px; border-radius: 999px; background: color-mix(in oklab, currentColor 13%, transparent); }
  .pop { position: absolute; left: 0; top: calc(100% + 8px); z-index: 20; width: min(340px, calc(100vw - 16px)); max-height: 440px; overflow-y: auto; padding: 12px 8px; --edge: 14px; border-radius: 18px; transform-origin: 40px 0; }
  h2 { margin: 12px 10px 2px; font-size: 13.5px; font-weight: 650; color: var(--ink-soft); }
  h2:first-child { margin-top: 0; }
  .line { display: flex; align-items: center; border-radius: 12px; font-size: 15px; }
  .tick, .flag { flex: none; display: grid; place-items: center; width: 40px; height: 36px; }
  .tick svg { width: 20px; height: 20px; border-radius: 50%; box-shadow: inset 0 0 0 1.5px var(--ink-faint); fill: none; stroke: transparent; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; transition: transform 160ms var(--ease-out), background-color 150ms var(--ease-out); }
  .tick:active svg { transform: scale(0.86); }
  .flag::before { content: ""; width: 8px; height: 8px; border-radius: 50%; background: var(--gold); }
  .done .tick svg { background: var(--accent); box-shadow: none; stroke: var(--accent-ink); }
  .name { flex: 1; min-width: 0; min-height: 36px; padding: 6px 10px 6px 0; line-height: 1.35; }
  .done .name { opacity: 0.58; text-decoration: line-through; }
  .name small { display: block; font-size: 13px; font-weight: 500; color: var(--ink-soft); }
  :global(.page-head:has(.due .pop)) { position: relative; z-index: 5; } /* over the field for a new task, which sticks */
  @media (hover: hover) and (pointer: fine) { .late:hover { text-decoration: underline dotted var(--ink-faint); text-underline-offset: 3px; } .line:hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .late, .sum { position: relative; }
    .late::after, .sum::after { content: ""; position: absolute; inset: -12px -4px; } /* 44 px for a finger */
    .tick, .flag { width: 44px; height: 44px; }
    .name { min-height: 44px; }
  }
</style>
