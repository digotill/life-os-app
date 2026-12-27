<!-- The one switch for the tabs of a page. The layout shows it for every name of the menu with more than one page (nav.ts):
     at the top right, beside the window's buttons, under the top bar at its right end, above the bottom bar on a phone. So a page never draws its own.
     A click opens (the layout), a hold or a pull takes the tab to a half (shell/TwoPages.svelte), Left and Right go from tab to tab, and the layout keeps the open one. -->
<script lang="ts">
  import { page } from "$app/state";
  import { goto } from "$app/navigation";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import { centre, ink, measure, type Pill } from "$lib/shell/ink";

  let { tabs, label, stands = false }: { tabs: { href: string; label: string; /** how much waits in it */ n?: number }[]; label: string; /** It stood here already, as the row of a half: it does not arrive */ stands?: boolean } = $props();
  // svelte-ignore state_referenced_locally
  const still = stands;
  // The longest match wins, so /notes/lists is Lists, not Notes.
  const at = $derived([...tabs].sort((a, b) => b.href.length - a.href.length).find((t) => page.url.pathname === t.href || page.url.pathname.startsWith(t.href + "/"))?.href);

  let row = $state<HTMLElement>();
  let pill = $state.raw<Pill>();
  // A row that is too long for its place leaves its icons out.
  const fit = () => { row?.classList.remove("tight"); if (row && row.scrollWidth > row.clientWidth + 1) row.classList.add("tight"); };
  const place = () => { fit(); centre(row); pill = measure(row); };
  $effect(() => { if (still) place(); });
  $effect(() => { at; tabs; requestAnimationFrame(place); });
  $effect(() => {
    if (document.fonts.status === "loading") document.fonts.ready.then(place); // the web font moves the tabs a few pixels. Asked only while it loads: `ready` lays the whole page out, in the middle of its build
    const ro = new ResizeObserver(place);
    tabs;
    if (row) for (const el of [row, ...row.querySelectorAll("a")]) ro.observe(el); // a name gets another width when its letters or its icon come late
    // Another room for the row: what was left out may fit again, or a part of it no longer does.
    const room = new ResizeObserver(() => { if (row && (row.classList.contains("tight") || row.scrollWidth > row.clientWidth + 1)) place(); });
    if (row?.parentElement) room.observe(row.parentElement);
    return () => { ro.disconnect(); room.disconnect(); };
  });

  function keys(e: KeyboardEvent) {
    const all = [...(row?.querySelectorAll<HTMLElement>("a") ?? [])], i = all.indexOf(e.target as HTMLElement); // the focused one: the page may still be on its way
    const to = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: all.length - 1 }[e.key];
    if (to === undefined || i < 0 || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return;
    e.preventDefault();
    e.stopPropagation(); // the page has arrow keys too, such as the next week
    const n = (to + all.length) % all.length;
    all[n].focus();
    goto(tabs[n].href, { keepFocus: true });
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<nav class="subs" class:still class:two={tabs.length === 2} bind:this={row} aria-label={label} onkeydown={keys}>
  {#if pill}
    <span class="pill" class:gone={!pill.size} aria-hidden="true" use:ink={pill}></span>
  {/if}
  {#each tabs as t, n (t.href)}
    <a href={t.href} class="tab" class:on={at === t.href} data-sub={t.href} style:--i={n} tabindex={at === t.href || (!at && !n) ? 0 : -1} aria-current={at === t.href ? "page" : undefined}><TabIcon of={t.href} on={at === t.href} />{t.label}{#if t.n}{" "}<span class="n">{t.n.toLocaleString("en-GB")}</span>{/if}</a>
  {/each}
</nav>

<style>
  .subs {
    position: relative; isolation: isolate; display: flex; align-items: center; justify-self: end;
    gap: 2px; padding: 4px;
    border-radius: 999px;
    height: var(--row, 40px);
    background: var(--glass-bar);
    backdrop-filter: var(--glass-blur);
    border: 1px solid var(--glass-bar-edge);
    box-shadow: var(--shadow);
  }
  .tab {
    display: block; position: relative; flex: none;
    padding: 4px var(--tab-x, 16px); border-radius: 999px;
    color: var(--ink-soft); text-decoration: none; font-size: 15.5px; font-weight: 700; white-space: nowrap;
    transition: color 200ms var(--ease-out), transform 120ms var(--ease-out);
    /* A new page's tabs arrive one after another, from where the old row was. */
    animation: tab-in 220ms var(--ease-out) calc(30ms + var(--i, 0) * 25ms) backwards;
  }
  .still > .tab, .still > .pill { animation: none; }
  .n { margin-left: 2px; font-size: 12.5px; font-variant-numeric: tabular-nums; opacity: 0.8; }
  .tab.on { color: var(--accent-ink); --ic-lit: var(--fill-label); }
  .tab:active { transform: scale(0.95); }
  .tab:not(.on):active { color: var(--accent); background: color-mix(in oklab, var(--accent) 12%, transparent); }
  @media (hover: hover) and (pointer: fine) { .tab:not(.on):hover { color: var(--ink); } }
  .pill {
    position: absolute; z-index: -1; top: 50%; height: 30px; translate: 0 -50%;
    border-radius: 999px;
    background: linear-gradient(150deg, var(--accent), var(--accent-deep));
    box-shadow: 0 4px 14px -4px color-mix(in oklab, var(--accent) 60%, transparent);
    transition: opacity 200ms var(--ease-out), scale 200ms var(--ease-out);
    animation: tab-in 220ms var(--ease-out) 30ms backwards;
  }
  .pill.gone { opacity: 0; scale: 0.6; }
  @keyframes tab-in { from { opacity: 0; transform: translateY(-6px) scale(0.96); } }

  /* Beside the sidebar it stands on the line of the window's buttons, right beside them: 164 px are theirs. */
  :global(.side) .subs { position: absolute; top: 0; right: calc(var(--side) - 100vw + 12px); max-width: calc(100vw - var(--side) - 32px); overflow-x: auto; scrollbar-width: none; }
  :global(.side.desk) .subs { right: calc(var(--side) - 100vw + 176px); max-width: calc(100vw - var(--side) - 196px); --tab-x: 13px; }
  @media (min-width: 721px) {
    .subs:global(.tight) :global(.ti) { display: none; }
  }

  /* Where the row goes on, it fades out: no name ends in the middle of a letter. The fade follows the scroll by itself, and a row that fits has none. */
  .subs::-webkit-scrollbar { display: none; }
  .subs::before, .subs::after { position: sticky; z-index: 1; flex: none; pointer-events: none; opacity: 0; animation: more 1ms linear both; animation-range: 0 28px; }
  .subs::after { animation-range: calc(100% - 28px) 100%; animation-direction: reverse; }
  @keyframes more { to { opacity: 1; } }

  @media (max-width: 720px) {
    .subs { max-width: 100%; overflow-x: auto; scrollbar-width: none; height: 48px; padding: 1px; }
    .subs { grid-area: subs; justify-self: start; }
    .subs.two:global(.tight) :global(.ti) { display: none; } /* two names fit whole without them, a longer row slides */
    .tab { height: 44px; padding: 0 13px; display: flex; align-items: center; --ic-m: 0 6px 0 0; font-size: 15px; animation-name: none; }
    .subs.two:global(.tight) .tab { padding: 0 10px; }
    :global(.timing) .subs .tab { padding: 0 9px; } /* the timer is wider than Search: a third page still shows its first letters */
    :global(.timing) .subs :global(.ti) { display: none; }
    @media (max-width: 380px) { :global(.timing) .subs .tab { padding: 0 6px; font-size: 14px; } }
    .pill { height: 40px; animation-name: none; }
    .subs::before, .subs::after { content: ""; width: 30px; height: 44px; animation-timeline: scroll(inline); }
    .subs::before { left: -1px; margin-right: -32px; background: linear-gradient(90deg, var(--card) 20%, transparent); }
    .subs::after { right: -1px; margin-left: -32px; background: linear-gradient(-90deg, var(--card) 20%, transparent); }
  }
</style>
