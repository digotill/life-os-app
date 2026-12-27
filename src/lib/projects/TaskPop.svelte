<!-- What can be done with a task, in a small pop-up at its words: another day, the clock, change it, take it out. -->
<script lang="ts">
  import { portal } from "$lib/media/portal";
  import { onBack } from "$lib/ui/back";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import { pop } from "$lib/ui/pop";
  import { monday, plus } from "$lib/plan-logic";
  import type { Desk } from "./desk.svelte";
  import { rowOf } from "./logic";

  let { desk }: { desk: Desk } = $props();
  const open = $derived(desk.asked);
  const g = $derived(open && desk.group(open.id));
  const it = $derived(g && desk.rows(g).open.concat(desk.rows(g).done).find((r) => r.key === open!.key)?.it);
  const row = $derived(it && rowOf(it));
  const DAYS = $derived([["Today", desk.today], ["Tomorrow", plus(desk.today, 1)], ["Next week", plus(monday(desk.today), 7)], ["No date", ""]]);

  let box = $state<HTMLElement>();
  let stood = 0; // where the row was when this was placed
  function place(node: HTMLElement) {
    const r = open!.el.getBoundingClientRect(), h = node.offsetHeight, up = r.bottom + 6 + h > innerHeight - 8 && r.top - 6 - h > 8;
    stood = r.top;
    node.style.left = `${Math.max(8, Math.min(r.left - 8, innerWidth - node.offsetWidth - 8))}px`;
    node.style.top = `${up ? r.top - 6 - h : Math.max(8, Math.min(r.bottom + 6, innerHeight - 8 - h))}px`;
    node.style.transformOrigin = `24px ${up ? "100%" : "0"}`;
    node.querySelector<HTMLElement>("button")?.focus({ preventScroll: true });
  }
  /** Closed by itself (`back` false), a day that is typed in it still counts: the field says so when it is left, and that is before the menu goes. */
  const shut = (back = true) => { const at = document.activeElement; if (!back && at instanceof HTMLInputElement && box?.contains(at)) at.blur(); const el = open?.el; desk.asked = null; if (back) el?.focus({ preventScroll: true }); };
  $effect(() => (open ? onBack(() => shut()) : undefined));

  const day = (date: string) => { const { key } = open!, { text, date: was } = it!; shut(); if (date !== (was ?? "")) desk.edit(key, text, date); };
  const away = (e: Event) => { const t = e.target as Element; if (open && !box?.contains(t) && !open.el.contains(t) && !t.closest?.(".datepop")) shut(false); };
  const moved = () => { if (open && Math.abs(open.el.getBoundingClientRect().top - stood) > 2) shut(false); };
  const key = (e: KeyboardEvent) => { if (e.key === "Escape" && !e.defaultPrevented) { e.preventDefault(); e.stopPropagation(); shut(); } };
</script>

<svelte:window onpointerdown={away} onresize={() => shut(false)} onscrollcapture={moved} />

{#if open && it && row}
  {#key open}
    <div class="pop float" use:portal use:place bind:this={box} role="dialog" aria-label={row.name} tabindex="-1" onkeydown={key} transition:pop|global>
      <p class="head"><b>{row.name}</b><small>{g!.title}{row.time ? `, ${row.time}` : ""}</small></p>
      <div class="days">
        {#each DAYS as [label, date] (label)}<button aria-pressed={(it.date ?? "") === date} onclick={() => day(date)}>{label}</button>{/each}
        <input data-date placeholder="Other day" use:dateField={[it.date ?? "", day]} aria-label="Another day for it" />
      </div>
      {#if !it.done}<button class="li" onclick={() => { const { name } = row; shut(); desk.start(name); }}><svg viewBox="0 0 16 16" aria-hidden="true"><path class="full" d="M5.5 3.8v8.4l6.7-4.2z" /></svg>Start the clock for it</button>{/if}
      <button class="li" onclick={() => { const { key } = open; shut(false); desk.editing = key; }}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 13l.6-2.8L10.8 3l2.2 2.2l-7.2 7.2z" /></svg>Change it</button>
      <button class="li" onclick={() => { const { key } = open; shut(false); desk.remove(key); }}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 4.5l7 7M11.5 4.5l-7 7" /></svg>Take it out</button>
    </div>
  {/key}
{/if}

<style>
  .pop { position: fixed; z-index: 60; width: min(340px, calc(100vw - 16px)); max-height: calc(100vh - 16px); overflow-y: auto; padding: 8px; border-radius: 18px; outline: none; }
  .head { display: grid; gap: 1px; margin: 0; padding: 6px 12px 8px; overflow-wrap: anywhere; }
  .head b { font-size: 17px; line-height: 1.3; }
  .head small { font-size: 13px; color: var(--ink-soft); }
  .days { display: flex; flex-wrap: wrap; gap: 6px; padding: 0 10px 8px; }
  .days > * { min-height: 32px; padding: 4px 12px; border: 0; border-radius: 999px; background: var(--hover); color: var(--ink); font: inherit; font-size: 13px; font-weight: 600; transition: background-color 150ms var(--ease-out), transform 120ms var(--ease-out); }
  .days button:active { transform: scale(0.96); }
  .days [aria-pressed="true"] { background: var(--accent); color: var(--accent-ink); }
  .days input { width: 126px; }
  .li { display: flex; align-items: center; gap: 11px; width: 100%; min-height: 38px; padding: 4px 12px; border-radius: 12px; font-size: 15px; font-weight: 600; text-align: left; }
  .li svg { flex: none; width: 16px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; color: var(--ink-soft); }
  .li .full { fill: currentColor; stroke: none; }
  @media (hover: hover) and (pointer: fine) { .li:hover { background: var(--hover); } }
  @media (max-width: 720px) { .days > *, .li { min-height: 44px; } .days input { width: 140px; font-size: 16px; } }
</style>
