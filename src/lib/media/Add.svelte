<!-- The Add button of a media page with its menu. -->
<script lang="ts" generics="T extends string">
  import type { Snippet } from "svelte";
  import { onBack } from "$lib/ui/back";
  import { pop } from "$lib/ui/pop";
  import { room } from "$lib/ui/room";
  import { closes } from "$lib/shell/first.svelte";

  let { choices, onpick, extra }: { choices: [T, string][]; onpick: (what: T) => void; /** more in the menu */ extra?: Snippet } = $props();
  let more = $state(false), panel = $state<HTMLElement>();
  /** The button, for the focus to go back to. */
  export const button = () => panel?.querySelector<HTMLElement>("button");
  function choose(what: T) { more = false; button()?.focus(); onpick(what); }
  $effect(() => (more ? onBack(() => (more = false)) : undefined));
  closes(() => more, () => { more = false; });
  const away = (e: PointerEvent) => { if (more && !panel?.contains(e.target as Node)) more = false; };
  /** Up and Down go through the menu, and not down the page. */
  function step(e: KeyboardEvent) {
    if (more && e.key === "Escape") { e.preventDefault(); e.stopPropagation(); more = false; button()?.focus(); return; }
    const all = [...panel!.querySelectorAll<HTMLElement>("button")].slice(1), at = all.indexOf(document.activeElement as HTMLElement);
    const to = { ArrowDown: at + 1, ArrowUp: at < 0 ? -1 : at - 1, Home: 0, End: -1 }[e.key];
    if (!more || to === undefined || (e.target as Element).matches("input, select, [role=combobox]")) return;
    e.preventDefault();
    all[(to + all.length) % all.length]?.focus();
  }
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented || !more || document.querySelector("[role=dialog]:not([inert] *)")) return;
    e.preventDefault(); more = false; button()?.focus();
  }
</script>

<svelte:window onkeydown={key} onpointerdown={away} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="more" bind:this={panel} onkeydown={step}>
  <button class="btn" aria-expanded={more} aria-haspopup="true" onclick={() => (more = !more)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>Add</button>
  {#if more}
    <div class="float adds" role="group" aria-label="Add" use:room transition:pop>
      {#each choices as [v, label] (v)}<button class="one" onclick={() => choose(v)}>{label}</button>{/each}
      {@render extra?.()}
    </div>
  {/if}
</div>

<style>
  .more { position: relative; }
  .adds { position: absolute; top: calc(100% + 8px); left: 0; z-index: 3; display: grid; gap: 2px; width: max-content; min-width: 210px; max-width: min(340px, 80vw); padding: 8px; border-radius: 20px; transform-origin: 40px 0; }
  .one { min-height: 40px; padding: 6px 14px; text-align: left; border-radius: 13px; }
  .one:hover { background: var(--hover); }
  @media (max-width: 720px) { .one { min-height: 44px; } .adds { left: auto; right: 0; } }
</style>
