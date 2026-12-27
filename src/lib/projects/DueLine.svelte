<!-- One calm line over all lists: how many are late and how many are due in the next 7 days. The lists under it say which, a press on the number says it for all lists at once, and a press on a name goes to it. -->
<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { parse } from "$lib/plan-logic";
  import { settle } from "$lib/settle";
  import { noteTall, tallOf } from "$lib/ui/hold";
  import type { Desk } from "./desk.svelte";
  import { soon, type Soon } from "./logic";

  let { desk, onopen }: { desk: Desk; onopen: (id: string, key: string) => void } = $props();

  let names = $state(false); // every name shows
  const list = $derived(soon(desk.groups, desk.today));
  const late = $derived(list.filter((x) => x.n < 0));
  const next = $derived(list.filter((x) => x.n >= 0));
  const twice = $derived(new Set(list.filter((x, i) => list.some((y, k) => k !== i && y.name === x.name)).map((x) => x.name))); // these say where they are from
  const day = (x: Soon) => (x.n === 0 ? "today" : x.n === 1 ? "tomorrow" : `${x.n === 7 ? "next " : ""}${fmtDate(parse(x.date), { weekday: "short" })}`);

  const crop = (s: string) => (s.length > 34 ? `${s.slice(0, 32).trimEnd()}…` : s);

  // svelte-ignore state_referenced_locally
  const fast = desk.loaded; // a second visit has its text at once
  const letters = (node: HTMLElement) => {
    requestAnimationFrame(() => { if (node.isConnected) noteTall("plan-line", node.parentElement!.offsetHeight); }); // measured here it would lay out the page twice
    if (!fast) settle(node);
  };
</script>

<!-- While it loads it is as tall as last time, so the cards under it stand still. -->
<p class="page-sub rise" style="--d: 70ms" style:min-height={desk.loaded ? undefined : `${tallOf("plan-line")}px`}>
  {#if desk.loaded}
    <span use:letters>
      {#if late.length}<button class="late" onclick={() => onopen(late[0].id, late[0].key)}>{late.length} late</button>{/if}
      {#if next.length}
        {late.length ? "· " : ""}<button class="sum" aria-expanded={names} onclick={() => (names = !names)}>{next.length} due in the next 7 days</button>{names ? ":" : "."}
        {#if names}{#each next as x, i (x.id + x.key)}<span class="one"><button aria-label="Go to {x.name}" onclick={() => onopen(x.id, x.key)}>{crop(x.name)}</button> <small>{twice.has(x.name) && x.from !== x.name ? `${x.from}, ` : ""}{day(x)}</small>{i < next.length - 1 ? "," : ""}</span>{/each}{/if}
      {:else if desk.groups.some((g) => g.items.length)}{late.length ? "· Nothing else is" : "Nothing is"} due in the next 7 days.
      {:else}What do you want to do next, and what is it for?{/if}
    </span>
  {:else}<i class="wait" aria-hidden="true"></i>{/if}
</p>

<style>
  button { max-width: 100%; padding: 0; border-radius: 6px; color: var(--ink); font-weight: 600; text-align: left; overflow-wrap: anywhere; }
  small { font-size: inherit; color: var(--ink-soft); }
  .one { margin-right: 0.35em; }
  .late { color: var(--bad); }
  .sum { color: inherit; font-weight: inherit; text-decoration: underline dotted var(--ink-faint); text-underline-offset: 3px; }
  .wait { display: inline-block; width: min(320px, 70%); height: 12px; border-radius: 999px; background: color-mix(in oklab, currentColor 13%, transparent); }
  @media (hover: hover) and (pointer: fine) { button:hover { text-decoration: underline dotted var(--ink-faint); text-underline-offset: 3px; } }
  @media (max-width: 720px) {
    button { position: relative; }
    button::after { content: ""; position: absolute; inset: -12px -4px; } /* 44 px for a finger */
  }
</style>
