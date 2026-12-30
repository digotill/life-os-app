<!-- All exercises: search by name, muscle or gear, a press shows one on the moving body. With `onpick` it adds them: the plus on a tile
     takes it at once, Enter takes the first one, and a name that is in no list stays as it was typed. -->
<script lang="ts">
  import { tick } from "svelte";
  import Select from "$lib/ui/Select.svelte";
  import { closes } from "$lib/shell/first.svelte";
  import { onBack } from "$lib/ui/back";
  import MoveView from "./MoveView.svelte";
  import Still from "./Still.svelte";
  import { find, GEAR, KINDS, trains, words, type Gear, type Kind, type Move } from "./library";
  import { gymLib, needLib } from "./lib.svelte";
  import { same } from "./live";

  let { known = [], picked = [], onpick, act, go = "Add it", inside = $bindable(false) }: {
    /** one exercise is open, with a Back of its own */ inside?: boolean;
    /** the names in the user's own workouts */ known?: string[]; /** the button of an open one */ go?: string; /** they carry a tick */ picked?: string[]; onpick?: (name: string, move?: Move) => void;
    /** what can be done with the open one, on the page */ act?: import("svelte").Snippet<[Move]>;
  } = $props();

  let q = $state(""), kind = $state<Kind | "">(""), gear = $state(""), n = $state(40), problem = $state("");
  let open = $state.raw<Move | null>(null), box = $state<HTMLElement>(), spot = 0;
  const read = () => { problem = ""; needLib().catch(() => (problem = "The exercises could not be read.")); };
  read();
  const hits = $derived(gymLib.ready ? find(gymLib.all, q, kind, gear as Gear | "") : []);
  const own = $derived.by(() => { const w = words(q); return onpick && !kind && !gear ? known.filter((k) => w.every((x) => words(k).some((y) => y.startsWith(x)))).slice(0, 8) : []; });
  /** What it is called in the user's own workouts, so its history goes on. */
  const called = (m: Move) => known.find((k) => gymLib.of(k)?.id === m.id) ?? m.name;
  const isIn = (name: string) => picked.some((p) => same(p, name));
  const main = (m: Move) => m.muscles.filter((x) => x.share >= 0.8).slice(0, 3).map((x) => x.name).join(", ") || (m.set === "r" ? "Cardio" : m.set === "q" ? "Stretch" : m.muscles[0]?.name ?? "");

  const typed = $derived(q.trim().replace(/[:\n]/g, " "));
  const exact = $derived(known.find((k) => same(k, typed)));
  /** Enter: the user's own name, else the first that fits, else the words as they are. */
  function enter(e: SubmitEvent) {
    e.preventDefault();
    if (!onpick || !typed) return;
    const m = hits[0];
    if (exact) onpick(exact, gymLib.of(exact)); else if (own.length) onpick(own[0], gymLib.of(own[0])); else if (m) onpick(called(m), m); else onpick(typed);
    q = "";
  }
  const scroller = () => box?.closest<HTMLElement>(".body, main");
  async function into(m: Move) { spot = scroller()?.scrollTop ?? 0; open = m; await tick(); scroller()?.scrollTo(0, 0); box?.querySelector<HTMLElement>(".back")?.focus({ preventScroll: true }); }
  async function shut() { const id = open?.id; open = null; await tick(); scroller()?.scrollTo(0, spot); box?.querySelector<HTMLElement>(`[data-id="${id}"]`)?.focus({ preventScroll: true }); }
  $effect(() => (open ? onBack(shut) : undefined));
  closes(() => open, shut);
  $effect(() => { inside = !!open; });
  // Before the window or the page behind it hears of it.
  function key(e: KeyboardEvent) { if (e.key === "Escape" && open && !e.defaultPrevented) { e.preventDefault(); e.stopPropagation(); shut(); } }
  const add = (m: Move) => { onpick!(called(m), m); if (open) shut(); };
  /** The next ones come before the end is seen. */
  function more(node: HTMLElement) {
    const io = new IntersectionObserver((es) => { if (es.some((e) => e.isIntersecting)) n += 40; }, { root: scroller(), rootMargin: "700px" });
    io.observe(node);
    return { destroy: () => io.disconnect() };
  }
  const first = (node: HTMLElement) => { if (onpick) queueMicrotask(() => node.focus()); };
</script>

<svelte:window onkeydowncapture={key} />

<div class="finder" bind:this={box}>
  {#if open}
    {@const m = open}
    <div class="top"><button class="btn sm back" onclick={shut}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>
      <h2>{m.name}</h2>
      {#if onpick}<button class="btn pri" onclick={() => add(m)}>{go}</button>{:else}{@render act?.(m)}{/if}</div>
    <MoveView move={m} />
  {:else}
    <form onsubmit={enter} role="search">
      <input class="field" type="search" autocomplete="off" spellcheck="false" placeholder={onpick ? "Search, or type your own" : "Search 680 exercises"} aria-label={onpick ? "Exercise name" : "Search exercises"} bind:value={q} oninput={() => (n = 40)} use:first />
      <Select label="Gear" bind:value={gear} options={[{ value: "", label: "Any gear" }, ...GEAR.map((g) => ({ value: g, label: g === "Body" ? "No gear" : g }))]} onchange={() => (n = 40)} />
    </form>
    <div class="kinds" role="group" aria-label="Muscles">{#each KINDS as k (k)}<button type="button" class="chip" aria-pressed={kind === k} onclick={() => { kind = kind === k ? "" : k; n = 40; }}>{k}</button>{/each}</div>
    {#if own.length}
      <div class="own"><h3>Yours</h3>{#each own as k (k)}<button type="button" class="chip" onclick={() => { onpick!(k, gymLib.of(k)); q = ""; }}>{k}{#if isIn(k)}<span class="vh">, is in it</span> ✓{/if}</button>{/each}</div>
    {/if}
    {#if problem}<p class="soft" role="alert">{problem} <button class="btn sm" onclick={read}>Try again</button></p>
    {:else if gymLib.ready && !hits.length}
      <p class="soft" role="status">{onpick && typed && !exact ? "Not in the library. It works as your own." : "Nothing with these words."}</p>
    {/if}
    {#if onpick && typed && !exact && gymLib.ready}<button type="button" class="btn mine" onclick={() => { onpick!(typed); q = ""; }}>{go === "Add it" ? `Add “${typed}” as your own` : `Call it “${typed}”`}</button>{/if}
    <ul class="tiles" aria-busy={!gymLib.ready && !problem}>
      {#if !gymLib.ready && !problem}{#each { length: 12 } as _, i (i)}<li data-skel aria-hidden="true"><i class="skel pic"></i><i class="skel line" style:width="{[70, 52, 84][i % 3]}%"></i></li>{/each}
      {:else}
        {#each hits.slice(0, n) as m (m.id)}
          <li>
            <button type="button" class="tile" data-id={m.id} onclick={() => into(m)}><span class="pic"><Still id={m.id} /></span><b>{m.name}</b><small>{main(m)}</small></button>
            {#if onpick}{@const inn = isIn(called(m))}<button type="button" class="plus" class:inn aria-label={inn ? `${m.name} is in it. Add it again` : `${go.split(" ")[0]} ${m.name}`} onclick={() => add(m)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={inn ? "M3.5 8.5l3 3 6-7" : "M8 3v10M3 8h10"} /></svg></button>{/if}
          </li>
        {/each}
      {/if}
    </ul>
    {#if hits.length > n}{#key n}<div class="more" use:more></div>{/key}{/if}
  {/if}
</div>

<style>
  .top { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; margin-bottom: 14px; }
  .top h2 { flex: 1 1 200px; min-width: 0; margin: 0; font-size: 24px; font-weight: 700; overflow-wrap: anywhere; }
  form { display: flex; gap: 8px; }
  .field { flex: 1; min-height: 42px; padding: 0 16px; border-radius: 999px; font-size: 16px; }
  .kinds, .own { display: flex; flex-wrap: wrap; align-items: center; gap: 7px; margin-top: 12px; }
  .own h3 { margin: 0 4px 0 0; font-size: 15px; font-weight: 700; }
  .chip { min-height: 34px; padding: 5px 14px; border: 1px solid var(--card-line); border-radius: 999px; background: var(--glass); font-size: 14.5px; font-weight: 500; transition: transform 160ms var(--ease-out); }
  .chip:active { transform: scale(0.96); }
  .chip[aria-pressed="true"] { background: var(--accent); border-color: transparent; color: var(--accent-ink); }
  .soft { margin: 14px 0 0; color: var(--ink-soft); font-size: 14.5px; }
  .mine { margin-top: 12px; max-width: 100%; white-space: normal; overflow-wrap: anywhere; }
  .vh { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 18px 14px; margin: 18px 0 0; padding: 0; list-style: none; }
  li { position: relative; min-width: 0; }
  .tile { display: grid; width: 100%; text-align: left; border-radius: 18px; transition: transform 160ms var(--ease-out); }
  .tile:active { transform: scale(0.98); }
  .pic { display: block; aspect-ratio: 1; margin-bottom: 7px; padding: 8px; border-radius: 18px; background: color-mix(in oklab, var(--accent) 6%, var(--card)); transition: background-color 150ms var(--ease-out); }
  .line { display: block; height: 14px; }
  b { font-size: 15px; font-weight: 600; line-height: 1.25; overflow-wrap: anywhere; }
  small { font-size: 13px; color: var(--ink-soft); }
  .plus { position: absolute; top: 6px; right: 6px; display: grid; place-items: center; width: 36px; height: 36px; border-radius: 50%; background: var(--accent); color: var(--accent-ink); transition: transform 120ms var(--ease-out); }
  .plus.inn { background: var(--card); color: var(--accent); box-shadow: inset 0 0 0 1.6px var(--accent); }
  .plus:active { transform: scale(0.9); }
  .plus svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .more { height: 1px; }
  @media (hover: hover) and (pointer: fine) { .tile:hover .pic { background: color-mix(in oklab, var(--accent) 12%, var(--card)); } .tile:hover b { color: var(--accent); } .chip:not([aria-pressed="true"]):hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .chip { min-height: 44px; }
    .plus { width: 44px; height: 44px; }
    .tiles { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px 10px; }
  }
</style>
