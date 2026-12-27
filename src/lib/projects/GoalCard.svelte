<!-- One goal: its badge, what comes next, how far it is. A press opens its steps under it. The tick of the last step runs the steps
     into the ring, which closes, gets a gold seal and turns the card gold. -->
<script lang="ts">
  import Art from "$lib/art/Art.svelte";
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import Ring from "$lib/viz/Ring.svelte";
  import { fmtDate } from "$lib/fmt";
  import { parse } from "$lib/plan-logic";
  import Unfold from "$lib/ui/Unfold.svelte";
  import ProjectForm from "./ProjectForm.svelte";
  import Task from "./Task.svelte";
  import type { Desk } from "./desk.svelte";
  import { arrive, spring } from "./motion";
  import { badgeOf, days, keyed, left, rowOf, type Group } from "./logic";

  let { desk, g, onadd }: { desk: Desk; g: Group; onadd: (id: string) => void } = $props();

  const shut = $derived(!desk.goals.has(g.id));
  const changing = $derived(desk.editing === `project ${g.id}`);
  const next = $derived(g.items.find((i) => !i.done));
  const badge = $derived(badgeOf(g, desk.today));
  const now = $derived(desk.reached === g.id); // it was reached a moment ago
  const early = $derived(g.due ? days(desk.today, g.due) : 0);
  const says = $derived(
    now ? `Reached today${early > 0 ? `, ${early} ${early === 1 ? "day" : "days"} early` : ""}` : g.closed ? "Done" : next ? `Next: ${rowOf(next).name}` : "No steps yet",
  );

  let card = $state<HTMLElement>();
  const take = () => { const f = desk.from; desk.from = null; return f; };
  const stop = () => { desk.editing = ""; };
  $effect(() => (phone.current && changing ? onBack(stop) : undefined)); // Android's Back closes the form first

  // ---- Reached ----
  let ring = $state<HTMLElement>();
  let bits: HTMLElement[] = [];
  const clear = () => { for (const b of bits) b.remove(); bits = []; };
  $effect(() => {
    if (!now || !card || !ring) return;
    const c = card.getBoundingClientRect(), r = ring.getBoundingClientRect(), x = r.left + r.width / 2 - c.left, y = r.top + r.height / 2 - c.top;
    const ticks = [...card.querySelectorAll(".tick")].slice(0, 8);
    ticks.forEach((t, i) => {
      const b = t.getBoundingClientRect(), n = document.createElement("i"), fx = b.left + b.width / 2 - c.left, fy = b.top + b.height / 2 - c.top;
      n.className = "bit";
      n.style.cssText = "position:absolute;z-index:2;left:-7px;top:-7px;width:14px;height:14px;border-radius:50%;background:var(--gold);pointer-events:none;opacity:0";
      card!.append(n);
      bits.push(n);
      n.animate([{ transform: `translate(${fx}px, ${fy}px)`, opacity: 1 }, { opacity: 1, offset: 0.7 }, { transform: `translate(${x}px, ${y}px) scale(0.4)`, opacity: 0 }], { ...spring(210, 1), delay: 60 + i * 45 }).onfinish = () => n.remove();
    });
    ring.animate({ scale: [1, 1.22, 1] }, { duration: 420, delay: 520, easing: "ease-out" });
    return clear; // the tick was taken back: what still flies goes, and the gold runs back
  });
</script>

<li class="goal pane selfglass" class:open={!shut} class:done={g.closed} class:now data-group={g.id} data-glide bind:this={card} data-tell="One goal and its next step; press it for all steps.">
  <button class="head" data-stays aria-expanded={!shut} onclick={() => desk.goals.turn(g.id)}>
    <span class="pic" class:none={!badge}>{#key badge}<Art name="badges/{badge || 'first-step'}" width={72} />{/key}</span>
    <span class="words"><b>{g.title}</b><span class="says">{says}</span></span>
    <span class="far" bind:this={ring}><Ring value={g.items.length ? g.done / g.items.length : 0} size={38} width={5}><svg class="seal" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg></Ring></span>
    <svg class="chev" class:shut viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4l4-4" /></svg>
    <span class="sr">{g.done} of {g.items.length} steps done</span>
  </button>
  <Unfold open={!shut}>
    <div class="body">
      {#each keyed(g.id, g.items) as r (r.key)}
        <div class="task" data-task={r.key} data-glide in:arrive={{ from: take, still: false }}><Task {desk} {g} id={r.key} it={r.it} /></div>
      {:else}<p class="note">Cut it into small steps. The first one can be tiny.</p>{/each}
      <div class="foot" data-glide>
        <button class="more" onclick={() => onadd(g.id)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>Add a step</button>
        <button class="more" aria-expanded={changing} onclick={() => (desk.editing = changing ? "" : `project ${g.id}`)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 13l.6-2.8L10.8 3l2.2 2.2l-7.2 7.2z" /></svg>Change</button>
      </div>
      {#if changing}<div class="change"><ProjectForm {desk} {g} is="goal" onclose={stop} /></div>
      {:else if g.area || g.due}<p class="note">{[g.area, g.due && `Until ${fmtDate(parse(g.due), { day: "numeric", month: "short", year: "numeric" })}${g.closed ? "" : `, ${left(g.due, desk.today)}`}`].filter(Boolean).join(" · ")}</p>{/if}
    </div>
  </Unfold>
</li>

<style>
  .goal { position: relative; overflow: clip; list-style: none; border-radius: 18px; background: var(--glass-see) var(--glass); border: 1px solid var(--glass-edge); box-shadow: var(--shadow), var(--glass-shine); scroll-margin-top: calc(var(--top) + 76px); --viz: var(--gold); --viz-track: color-mix(in oklab, var(--gold) 24%, transparent); }
  /* Gold runs over the card from the ring. */
  .goal::after { content: ""; position: absolute; inset: 0; background: color-mix(in oklab, var(--gold) 17%, transparent); clip-path: circle(0 at calc(100% - 63px) 47px); pointer-events: none; transition: clip-path 420ms var(--ease-out); }
  .done::after { clip-path: circle(150% at calc(100% - 63px) 47px); }
  .now::after { transition: clip-path 900ms var(--ease-out) 590ms; }
  .goal::before { content: ""; position: absolute; inset: -1px; border-radius: inherit; border: 1px solid var(--glass-edge); opacity: 0; pointer-events: none; }
  .goal:global(.flash)::before { border: 2px solid var(--gold); animation: flash 1.4s var(--ease-out); }
  @keyframes flash { 0%, 40% { opacity: 1; } }
  .head { display: flex; align-items: center; gap: 14px; width: 100%; padding: 10px 16px 10px 10px; text-align: left; border-radius: 17px; }
  .pic { flex: none; width: 72px; height: 72px; display: grid; place-items: center; border-radius: 12px; background: var(--gold-soft); transition: opacity 200ms var(--ease-out); }
  .pic :global(.art) { aspect-ratio: 1; } /* a badge is as tall as it is wide */
  .pic.none { filter: grayscale(1); opacity: 0.45; }
  .words { flex: 1; min-width: 0; display: grid; gap: 2px; }
  .words b { font-size: 17px; line-height: 1.25; overflow-wrap: anywhere; }
  .says { font-size: 14px; color: var(--ink-soft); display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; overflow-wrap: anywhere; }
  .far { flex: none; display: grid; }
  .chev { flex: none; width: 18px; margin-left: -4px; fill: none; stroke: var(--ink-soft); stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; transition: transform 220ms var(--ease-out); }
  .chev:not(.shut) { transform: rotate(180deg); }
  .seal { width: 26px; padding: 5px; border-radius: 50%; background: var(--gold); fill: none; stroke: var(--gold-ink); stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; opacity: 0; transform: scale(0.3); transition: transform 260ms var(--spring), opacity 120ms var(--ease-out); }
  .done .seal { opacity: 1; transform: none; }
  .now .seal { transition-delay: 550ms; }
  .body { display: flow-root; padding: 0 16px 10px; }
  .task { position: relative; border-radius: 10px; }
  .task::before { content: ""; position: absolute; inset: 0 -8px; border-radius: 10px; background: var(--gold-soft); opacity: 0; pointer-events: none; }
  .task:global(.flash)::before { animation: flash 1.4s var(--ease-out); }
  .task > :global(*) { position: relative; }
  .note { margin: 4px 0 6px; font-size: 14px; color: var(--ink-soft); overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
  .foot { display: flex; gap: 18px; }
  .more { display: flex; align-items: center; gap: 7px; min-height: 32px; padding: 0; font-size: 14px; color: var(--ink-soft); border-radius: 8px; }
  .more svg { width: 13px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .change { padding: 6px 0 8px; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  @media (hover: hover) and (pointer: fine) { .more:hover { color: var(--ink); } }
  @media (max-width: 720px) { .more { min-height: 44px; } }
</style>
