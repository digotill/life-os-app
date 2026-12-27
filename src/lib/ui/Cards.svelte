<!-- A group of cards that can go, come back and change places. The page gives their names and one snippet that draws the card of a name;
     a card that has nothing to show draws nothing. While EditCards.svelte is on, each card gets a minus, the ones that are off show a plus,
     and any of them is taken by the mouse or moved with the arrow keys.
     `cols`: so many columns, drawn here. Without it the cards are the children of the page's own grid. -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { prefs } from "$lib/prefs.svelte";
  import { edits, keepCards } from "./edits.svelte";
  import { columnsOf, put, step, turn, type Card, type Slot } from "./cards-logic";

  let { group, cards, card, cols = 0, wide = [], beside }: {
    /** its name in the settings: the page, or the page and a part of it, "overview.more" */ group: string;
    cards: Card[]; card: Snippet<[string]>; cols?: number;
    /** these take a whole row of the grid */ wide?: string[];
    /** something else has the last column now: all cards stand in the first one */ beside?: Snippet;
  } = $props();

  const editing = $derived(edits.page === group.split(".")[0]);
  const all = $derived(columnsOf(prefs.cards[group], cards, cols || 1));
  const aside = $derived(!!beside && !editing);
  const shown = $derived.by(() => { const c = editing ? all : all.map((c) => c.filter((s) => !s.off)); return aside ? [c.flat(), ...c.slice(1).map(() => [])] : c; });
  const name = (id: string) => cards.find((c) => c.id === id)?.label ?? id;

  const slots: Record<string, HTMLElement | undefined> = {};
  let columns: HTMLElement[] = $state([]);
  /** Saves a change, and what it moves glides there from where it is seen now. A card that was let go beside every place glides back. */
  async function change(next: Slot[][]) {
    const was = new Map(Object.entries(slots).flatMap(([id, e]) => (e ? [[id, e.getBoundingClientRect()] as const] : [])));
    lift = undefined;
    if (next !== all) keepCards(group, next);
    await tick();
    for (const [id, a] of was) {
      const e = slots[id], b = e?.getBoundingClientRect(), x = b ? a.left - b.left : 0, y = b ? a.top - b.top : 0;
      if (e && Math.hypot(x, y) >= 1) e.animate({ transform: [`translate(${x}px, ${y}px)`, "none"] }, { duration: 240, easing: "cubic-bezier(0.23, 1, 0.32, 1)" });
    }
  }

  // ---- A card is taken by the mouse and follows it. A line says where it will stand, and it goes there when it is let go.
  type To = { col: number; /** before this one; without it at the end */ next?: string };
  let lift = $state.raw<{ id: string; x: number; y: number; to?: To }>();
  let from = { x: 0, y: 0, scroll: 0 }, roll = 0, last: PointerEvent | undefined;
  const page = () => document.querySelector<HTMLElement>(".main");
  function hold(e: PointerEvent, id: string) {
    if (e.button) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    from = { x: e.clientX, y: e.clientY, scroll: page()?.scrollTop ?? 0 };
    lift = { id, x: 0, y: 0 };
  }
  function to(x: number, y: number, id: string): To {
    const box = (s: Slot) => slots[s.id]!.getBoundingClientRect(), rest = (c: Slot[]) => c.filter((s) => s.id !== id && slots[s.id]?.offsetHeight);
    if (!cols) return { col: 0, next: rest(all[0]).find((s) => { const b = box(s); return y < b.top || (y < b.bottom && x < b.left + b.width / 2); })?.id };
    const at = columns.findIndex((c) => x < c.getBoundingClientRect().right + 8), col = at < 0 ? all.length - 1 : at;
    return { col, next: rest(all[col]).find((s) => { const b = box(s); return y < b.top + b.height / 2; })?.id };
  }
  function move(e: PointerEvent) {
    if (!lift) return;
    last = e;
    const { clientX: x, clientY: y } = e, m = page(), dx = x - from.x, dy = y - from.y + (m?.scrollTop ?? 0) - from.scroll;
    const far = lift.to || Math.hypot(dx, dy) > 6;
    lift = { id: lift.id, x: dx, y: dy, to: far ? to(x, y, lift.id) : undefined };
    cancelAnimationFrame(roll);
    const by = y < 90 ? -9 : y > innerHeight - 60 ? 9 : 0; // near an edge the page scrolls along
    if (by && far && m) roll = requestAnimationFrame(() => { const was = m.scrollTop; m.scrollTop += by; if (last && m.scrollTop !== was) move(last); });
  }
  function drop(ok: boolean) {
    cancelAnimationFrame(roll);
    const l = lift;
    if (!l) return;
    void change(ok && l.to ? put(all, l.id, l.to.col, l.to.next) : all);
  }
  async function key(e: KeyboardEvent, id: string) {
    if (e.key === "Escape" && lift) { e.preventDefault(); drop(false); return; }
    if (!/^Arrow/.test(e.key) || e.ctrlKey || e.metaKey) return;
    e.preventDefault();
    e.stopPropagation();
    await change(step(all, id, e.key));
    slots[id]?.querySelector<HTMLElement>(".take")?.focus(); // a card in another column is made anew
  }
  const mark = (id: string, i: number, c: Slot[], col: number) => {
    const t = lift?.to;
    if (!t || t.col !== col) return "";
    return t.next === id ? "before" : !t.next && id === c.filter((s) => s.id !== lift!.id).at(-1)?.id ? "after" : "";
  };
</script>

{#snippet list(c: Slot[], col: number)}
  {#each c as s, i (s.id)}
    {@const lifted = lift?.id === s.id}
    <div class="slot {mark(s.id, i, c, col)}" class:editing class:lifted class:side={!cols} class:wide={wide.includes(s.id)} class:rise={cols && !editing} data-slot={s.id} data-still={editing || undefined}
      style:--d="{60 + (col * 2 + i) * 30}ms" style:transform={lifted ? `translate(${lift!.x}px, ${lift!.y}px)` : null} bind:this={slots[s.id]}>
      <div class="in" inert={editing}>{#if !s.off}{@render card(s.id)}{/if}</div>
      {#if editing}
        <div class="ghost" class:off={s.off}><b>{name(s.id)}</b>{#if !s.off}<span>Nothing to show now</span>{/if}</div>
        <button class="take" aria-label="Move {name(s.id)} with the arrow keys" onpointerdown={(e) => hold(e, s.id)} onpointermove={move} onpointerup={() => drop(true)} onpointercancel={() => drop(false)} onkeydown={(e) => key(e, s.id)}></button>
        <button class="sign" class:plus={s.off} aria-label="{s.off ? 'Show' : 'Take out'} {name(s.id)}" onclick={() => change(turn(all, s.id))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={s.off ? "M8 3.8v8.4M3.8 8h8.4" : "M3.8 8h8.4"} /></svg></button>
      {/if}
    </div>
  {/each}
{/snippet}

{#if cols}
  <div class="cols" class:editing>
    {#each shown as c, col (col)}
      <div class="col" class:beside={aside && col === cols - 1} class:into={lift?.to?.col === col && c.every((s) => s.id === lift?.id)} bind:this={columns[col]}>{@render list(c, col)}{#if aside && col === cols - 1}{@render beside!()}{/if}</div>
    {/each}
  </div>
{:else}{@render list(shown[0], 0)}{/if}

<style>
  .cols { display: grid; grid-template-columns: var(--cols, repeat(auto-fit, minmax(0, 1fr))); gap: var(--gap, 16px); align-items: start; }
  .cols.editing { align-items: stretch; } /* a short column takes a card at any height */
  .col { --above: 0px; display: grid; grid-template-columns: minmax(0, 1fr); align-content: start; gap: var(--gap, 16px); min-width: 0; border-radius: 20px; }
  /* A column with nothing in it gives its room to the other one. */
  .cols:not(.editing) > .col:not(.beside, :has(> .slot > .in > :not([hidden]))) { display: none; }
  .cols:not(.editing) > .col:not(.beside, :has(> .slot > .in > :not([hidden]))) + .col, .cols:not(.editing) > .col:has(+ .col:not(.beside, :has(> .slot > .in > :not([hidden])))) { grid-column: 1 / -1; }
  .slot { position: relative; min-width: 0; }
  .wide { grid-column: 1 / -1; }
  .in { display: grid; grid-template-columns: minmax(0, 1fr); height: 100%; }
  .slot:not(.editing):not(:has(> .in > :not([hidden]))) { display: none; } /* a card with nothing to say leaves no gap */

  .take { position: absolute; z-index: 1; inset: 0; width: 100%; border-radius: 20px; cursor: grab; touch-action: none; box-shadow: 0 0 0 1.5px color-mix(in oklab, var(--accent) 28%, transparent); }
  .lifted { z-index: 5; }
  .lifted > .in { border-radius: 20px; background: var(--bg); } /* a card of glass would show the ones under it */
  .lifted .take { cursor: grabbing; box-shadow: var(--shadow-float); }
  .sign { position: absolute; z-index: 2; top: -9px; left: -9px; width: 28px; height: 28px; display: grid; place-items: center; border-radius: 999px; background: var(--glass-solid); color: var(--bad); border: 1px solid var(--card-line); box-shadow: var(--shadow); transition: transform 120ms var(--ease-out); animation: sign 180ms var(--ease-out) backwards; }
  .sign::after { content: ""; position: absolute; inset: -6px; }
  .sign.plus { background: var(--accent); color: var(--accent-ink); }
  .sign:active { transform: scale(0.9); }
  .sign svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; }
  @keyframes sign { from { opacity: 0; transform: scale(0.6); } }
  .editing > .in { isolation: isolate; } /* the sign stands over whatever a card lifts */
  .slot.editing:not(:has(> .in > :not([hidden]))) > .in { display: none; } /* or its name would stand under an empty box */
  .ghost { display: none; box-sizing: border-box; height: 100%; align-items: center; gap: 12px; min-height: 62px; padding: 10px 24px; border-radius: 20px; border: 1.5px dashed color-mix(in oklab, var(--ink-soft) 40%, transparent); color: var(--ink-soft); }
  .ghost span { font-size: 13px; }
  .ghost.off, .slot:not(:has(> .in > :not([hidden]))) > .ghost { display: flex; }
  .ghost.off + .take, .slot:not(:has(> .in > :not([hidden]))) > .take { box-shadow: none; }

  /* Where it will stand */
  .before::before, .after::before, .into::before { content: ""; position: absolute; z-index: 4; left: 6px; right: 6px; height: 4px; border-radius: 999px; background: var(--accent); }
  .before::before { top: calc(var(--gap, 16px) / -2 - 2px); }
  .after::before { bottom: calc(var(--gap, 16px) / -2 - 2px); }
  .into { position: relative; min-height: 62px; }
  .into::before { top: 0; }
  .side.before::before, .side.after::before { top: 6px; bottom: 6px; right: auto; width: 4px; height: auto; }
  .side.before::before { left: calc(var(--gap, 16px) / -2 - 2px); }
  .side.after::before { left: auto; right: calc(var(--gap, 16px) / -2 - 2px); }

  @media (max-width: 720px) { .cols { display: flex; flex-direction: column; align-items: stretch; --gap: 10px; } }
</style>
