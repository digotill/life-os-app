<!-- One list of the page: the main list, a project or a class. Its head folds it (the arrow says which way), under it the tasks, ready to tick, open and move. -->
<script lang="ts">
  import Art from "$lib/art/Art.svelte";
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import Roll from "$lib/overview/Roll.svelte";
  import Ring from "$lib/viz/Ring.svelte";
  import { fmtDate } from "$lib/fmt";
  import { parse } from "$lib/plan-logic";
  import Lots from "$lib/ui/Lots.svelte";
  import Unfold from "$lib/ui/Unfold.svelte";
  import ProjectForm from "./ProjectForm.svelte";
  import Task from "./Task.svelte";
  import type { Desk } from "./desk.svelte";
  import { arrive } from "./motion";
  import { dueSays, left, MAIN, spent, status, type Group } from "./logic";

  let { desk, g, built, onadd }: { desk: Desk; g: Group; built: boolean; onadd: (id: string) => void } = $props(); // `built`: its rows are wanted now

  const rows = $derived(desk.rows(g));
  const tall = $derived(phone.current ? 62 : 44);
  const todo = $derived(g.items.length - g.done);
  const shut = $derived(desk.folded.has(g.id));
  const changing = $derived(desk.editing === `project ${g.id}`);
  const under = $derived(desk.spot?.id === g.id);
  const facts = $derived([
    g.area, g.due ? `By ${fmtDate(parse(g.due), { day: "numeric", month: "short", year: "numeric" })}${g.closed ? "" : `, ${left(g.due, desk.today)}`}` : "",
    ["Done", "On hold"].find((s) => s === status(g.e)) ?? "", g.e.fields.details ?? "", spent(g.e),
  ].filter(Boolean).join(" · "));

  // A row that is being changed stays, however far it is scrolled: its words are only there.
  const wanted = $derived([desk.want, desk.editing, desk.asked?.key, desk.landing, desk.held].filter(Boolean).map((k) => rows.open.findIndex((r) => r.key === k)));
  const take = () => { const f = desk.from; desk.from = null; return f; };
  const stop = () => { desk.editing = ""; };
  $effect(() => (phone.current && changing ? onBack(stop) : undefined)); // Android's Back closes the form first
</script>

<section class="group" data-group={g.id} data-glide class:over={under && (shut || g.is === "main")} aria-label={g.title} style:--pc={g.colour}>
  <header>
    <h2>
      <button class="fold" data-stays aria-expanded={!shut} onclick={() => desk.fold(g.id)}>
        {#if g.is !== "main"}<Ring value={g.items.length ? g.done / g.items.length : 0} size={26} width={4}><i class="dot"></i></Ring>{/if}
        <span class="title">{g.title}</span>
        <span class="count">{#if todo}<Roll value={todo} /> left{:else if g.items.length}done{/if}</span>
        {#if shut && g.next}<span class="next" class:late={g.next < desk.today}>{dueSays(g.next, desk.today)}</span>{/if}
        <svg class="chev" class:shut viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4l4-4" /></svg>
      </button>
    </h2>
    {#if g.is !== "main"}
      <button class="pen" aria-label="Change {g.title}" aria-expanded={changing} onclick={() => desk.turn(changing ? "" : `project ${g.id}`)}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 13l.6-2.8L10.8 3l2.2 2.2l-7.2 7.2z" /></svg>
      </button>
    {/if}
  </header>
  {#if changing}<div class="change"><ProjectForm {desk} {g} onclose={stop} /></div>{/if}
  <Unfold open={!shut}>
    <div class="body">
      {#if facts}<p class="note">{facts}</p>{/if}
      <Lots list={rows.open} key={(r) => r.key} {tall} first={built} want={wanted}>
        {#snippet row(r, i)}
          <div class="task" data-task={r.key} data-at={i} data-glide class:held={desk.held === r.key} class:landing={desk.landing === r.key} in:arrive={{ from: take, still: desk.landing === r.key }}>
            <Task {desk} {g} id={r.key} it={r.it} />
          </div>
        {/snippet}
      </Lots>
      {#if g.id === MAIN && !rows.open.length}<div class="empty"><Art name="empty/todo" width={150} /><p>Nothing to do. Type a line in the field above.</p></div>{/if}
      <div class="foot" data-glide>
        {#if rows.done.length}<button class="more" aria-expanded={desk.all.has(g.id)} onclick={() => { if (!desk.all.delete(g.id)) desk.all.add(g.id); }}>{desk.all.has(g.id) ? "Hide" : ""} {rows.done.length} done</button>{/if}
        {#if g.is !== "main"}<button class="more" onclick={() => onadd(g.id)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>Add here</button>{/if}
      </div>
      {#if desk.all.has(g.id)}
        <div class="old"><Lots list={rows.done} key={(r) => r.key} {tall} want={desk.editing ? [rows.done.findIndex((r) => r.key === desk.editing)] : []}>{#snippet row(r)}<div data-task={r.key}><Task {desk} {g} id={r.key} it={r.it} /></div>{/snippet}</Lots></div>
      {/if}
    </div>
  </Unfold>
  {#if under && !shut && g.is !== "main"}<span class="place" aria-hidden="true" style:transform="translateY({desk.spot!.y}px)"></span>{/if}
</section>

<style>
  .group { position: relative; padding: 6px 0 8px; border-bottom: 1px solid var(--card-line); scroll-margin-top: calc(var(--top) + 76px); --viz: oklch(from var(--pc) min(l, 0.6) c h); --viz-track: color-mix(in oklab, var(--viz) 28%, transparent); }
  :global([data-scheme="dark"]) .group { --viz: oklch(from var(--pc) max(l, 0.7) c h); }
  :global(html[data-bg="pic"] .pane.bare) > .group:last-child { border-bottom-color: transparent; } /* the pane ends there */
  .group::after { content: ""; position: absolute; inset: 2px -14px; border-radius: 16px; border: 2px solid var(--viz); opacity: 0; pointer-events: none; transition: opacity 150ms var(--ease-out); }
  .over::after { opacity: 1; }
  .group:global(.flash)::after { animation: flash 1.4s var(--ease-out); }
  .task { position: relative; border-radius: 10px; }
  .task::before { content: ""; position: absolute; inset: 0 -10px; border-radius: 10px; background: var(--gold-soft); opacity: 0; pointer-events: none; }
  .task:global(.flash)::before { animation: flash 1.4s var(--ease-out); }
  @keyframes flash { 0%, 40% { opacity: 1; } }
  .task > :global(*) { position: relative; }
  .held { opacity: 0.35; }
  .landing { opacity: 0; }
  header { display: flex; align-items: center; gap: 4px; }
  h2 { flex: 1; min-width: 0; margin: 0; font: inherit; }
  .fold { width: 100%; padding: 0; min-height: 48px; display: flex; align-items: center; gap: 11px; text-align: left; border-radius: 12px; }
  .fold > :global(.ring) { margin-left: -1px; } /* over the ticks */
  .chev { flex: none; width: 18px; margin-left: auto; fill: none; stroke: var(--ink-soft); stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; transition: transform 220ms var(--ease-out); }
  .chev:not(.shut) { transform: rotate(180deg); }
  .next + .chev { margin-left: 0; }
  .dot { display: block; width: 8px; height: 8px; border-radius: 50%; background: var(--viz); }
  .title { min-width: 0; font-size: 20px; font-weight: 700; letter-spacing: -0.01em; line-height: 1.25; overflow-wrap: anywhere; }
  .count { flex: none; font-size: 14px; color: var(--ink-soft); --roll: var(--ink-soft); white-space: nowrap; }
  .next { flex: none; margin-left: auto; font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .next.late { color: var(--bad); }
  .pen { flex: none; padding: 0; width: 28px; height: 28px; order: -1; margin-left: -32px; border-radius: 50%; display: grid; place-items: center; color: var(--ink-soft); opacity: 0; transition: opacity 150ms var(--ease-out), background-color 150ms var(--ease-out); }
  .pen svg { width: 15px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linejoin: round; }
  .group:hover .pen, .pen:focus-visible, .pen[aria-expanded="true"] { opacity: 1; }
  .change { padding: 4px 0 14px; }
  .body { display: flow-root; }
  .note { margin: -4px 0 4px 36px; font-size: 14px; color: var(--ink-soft); overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
  .foot { display: flex; gap: 18px; margin-left: 36px; }
  .more { display: flex; align-items: center; gap: 7px; min-height: 32px; padding: 0; font-size: 14px; color: var(--ink-soft); border-radius: 8px; white-space: pre; }
  .more svg { width: 13px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .empty { display: grid; justify-items: center; gap: 6px; padding: 10px 0 14px; }
  .empty p { margin: 0; color: var(--ink-soft); }
  .place { position: absolute; left: 0; right: 0; top: -2px; height: 3px; border-radius: 999px; background: var(--accent); pointer-events: none; transition: transform 120ms var(--ease-out); }
  @media (hover: hover) and (pointer: fine) {
    .task { cursor: grab; }
    .pen:hover { background: var(--hover); }
    .more:hover { color: var(--ink); }
  }
  @media (hover: none) { .pen { opacity: 1; order: 0; margin-left: 0; } }

  @media (max-width: 720px) {
    .fold { min-height: 52px; }
    .title { font-size: 18px; }
    .pen { width: 44px; height: 44px; margin: 0 -10px 0 0; order: 0; opacity: 1; }
    .more { min-height: 44px; }
  }
</style>
