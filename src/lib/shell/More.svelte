<!-- The phone's More: every name of the menu in a sheet from the bottom. New ones come from nav.ts by themselves. -->
<script lang="ts">
  import { sheet } from "$lib/ui/sheet";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import type { Area } from "$lib/nav";
  import { flipScheme, schemeIsDark } from "$lib/theme.svelte";
  import { icon } from "./icons";

  let { open, areas, here, opens, path, onclose, onsearch }: { open: boolean; areas: Area[]; /** the open one */ here?: string; opens: (a: Area) => string; path: string; onclose: () => void; onsearch: () => void } = $props();

  const flipTo = $derived(schemeIsDark() ? "light" : "dark");
  let veil = $state<HTMLElement>();
  let box = $state<HTMLElement>();
  // Focus goes into the sheet as it opens, and back to where it was as it closes.
  let from: HTMLElement | null = null;
  $effect(() => {
    if (open) { from = document.activeElement as HTMLElement | null; box?.scrollTo(0, 0); box?.focus({ preventScroll: true }); }
    else if (box?.contains(document.activeElement)) from?.focus({ preventScroll: true });
  });
  /** Tab stays in the sheet: the page behind the veil cannot be used while it is open. */
  function keep(e: KeyboardEvent) {
    if (e.key !== "Tab" || !box) return;
    const all = box.querySelectorAll<HTMLElement>("a, button"), end = e.shiftKey ? all[0] : all[all.length - 1];
    if (document.activeElement !== end && !(e.shiftKey && document.activeElement === box)) return;
    e.preventDefault();
    all[e.shiftKey ? all.length - 1 : 0].focus();
  }
</script>

<div class="more" class:open inert={!open}>
  <button class="veil" bind:this={veil} tabindex="-1" aria-label="Close" onclick={onclose}></button>
  <div class="sheet float nobar" role="dialog" aria-modal="true" aria-label="All pages" tabindex="-1" onkeydown={keep} bind:this={box} use:sheet={{ close: onclose, veil: () => veil }}>
    <span class="grab" aria-hidden="true"></span>
    <div class="head">
      <button class="find" onclick={onsearch}><svg viewBox="0 0 24 24" aria-hidden="true"><path d={icon.search} /></svg>Anything</button>
      <button class="round" aria-label="Use {flipTo} mode" onclick={flipScheme}><svg viewBox="0 0 24 24" aria-hidden="true"><path d={flipTo === "dark" ? icon.moon : icon.sun} /></svg></button>
    </div>
    <div class="pages">
      {#each areas as a (a.id)}
        <a href={opens(a)} class:on={here === a.id} data-area={a.id} aria-current={here === a.id ? "page" : undefined} onclick={() => path === opens(a) && onclose()}><TabIcon of={a.id} on={here === a.id} />{a.label}</a>
      {/each}
    </div>
  </div>
</div>

<style>
  .more { position: fixed; inset: 0; z-index: 30; visibility: hidden; pointer-events: none; transition: visibility 0s 280ms; } /* gone faster than it came */
  .more.open { visibility: visible; pointer-events: auto; transition: visibility 0s; }
  .veil { position: absolute; inset: 0; width: 100%; background: rgb(0 0 0 / 0.34); opacity: 0; transition: opacity 200ms var(--ease-out); cursor: default; }
  .open .veil { opacity: 1; transition-duration: 300ms; }
  .sheet {
    position: absolute; left: 0; right: 0; bottom: 0;
    max-height: calc(100dvh - env(safe-area-inset-top, 0px) - 28px); overflow-y: auto; overscroll-behavior: contain;
    padding: 8px 14px max(20px, env(safe-area-inset-bottom, 0px));
    border-radius: 28px 28px 0 0; border-bottom: 0;
    transform: translateY(105%); transition: transform 280ms cubic-bezier(0.32, 0.72, 0, 1);
  }
  .open .sheet { transform: none; transition-duration: 380ms; }
  .sheet:focus-visible { outline: none; }
  .grab { display: block; width: 36px; height: 5px; margin: 0 auto 12px; border-radius: 99px; background: color-mix(in oklab, var(--ink) 22%, transparent); }
  .head { display: flex; gap: 8px; }
  .find, .round { display: flex; align-items: center; gap: 9px; height: 44px; border-radius: 999px; background: var(--hover); color: var(--ink-soft); text-decoration: none; transition: transform 120ms var(--ease-out); }
  .find { flex: 1; padding: 0 16px; font-size: 16px; }
  .round { width: 44px; flex: none; justify-content: center; }
  svg { width: 19px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .pages { margin-top: 14px; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 6px; }
  .pages a {
    display: grid; place-items: center; min-height: 44px; padding: 4px 6px; border-radius: 14px; text-align: center;
    background: var(--hover); color: var(--ink); text-decoration: none; font-size: 15px; font-weight: 700;
    transition: transform 120ms var(--ease-out);
  }
  .pages a:has(:global(.ti)) { align-content: center; gap: 1px; min-height: 58px; padding: 4px 0; white-space: nowrap; letter-spacing: -0.02em; --ic: 21px; --ic-m: 0; } /* a column is too narrow for both beside each other: the name stands under, as in the bar */
  .pages a.on { background: var(--accent); color: var(--accent-ink); --ic-lit: var(--fill-label); }
  .find:active, .round:active, .pages a:active { transform: scale(0.96); }
</style>
