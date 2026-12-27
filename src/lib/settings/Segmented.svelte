<!-- Pick one of a few: the thumb slides to the choice. Arrow keys move it, like any radio group. A `value` that is none of them shows no thumb. -->
<script lang="ts" generics="T extends string">
  import TabIcon from "$lib/icons/TabIcon.svelte";

  let { options, value, label, onchange }: { options: { v: T; label: string; /** the tab's name in lib/icons, where these are tabs */ icon?: string }[]; value: T; label: string; onchange: (v: T, e?: MouseEvent) => void } = $props();

  const at = $derived(options.findIndex((o) => o.v === value));
  const i = $derived(Math.max(0, at));
  let box = $state<HTMLElement>();

  function key(e: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (!step) return;
    e.preventDefault();
    const n = (i + step + options.length) % options.length;
    onchange(options[n].v);
    box?.querySelectorAll("button")[n]?.focus();
  }
</script>

<!-- The radios take focus (roving tabindex), not the group. -->
<!-- svelte-ignore a11y_interactive_supports_focus -->
<div class="seg" role="radiogroup" aria-label={label} bind:this={box} style:--n={options.length} style:--i={i} onkeydown={key}>
  <span class="thumb" class:none={at < 0} aria-hidden="true"></span>
  {#each options as o (o.v)}
    <button type="button" role="radio" aria-checked={o.v === value} tabindex={o.v === options[i].v ? 0 : -1} onclick={(e) => onchange(o.v, e)}>{#if o.icon}<TabIcon of={o.icon} on={o.v === value} />{/if}{o.label}</button>
  {/each}
</div>

<style>
  .seg {
    position: relative;
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(0, 1fr); /* equal, and they give way in a narrow card instead of running out of it */
    max-width: 100%;
    padding: 3px;
    border-radius: 999px;
    background: color-mix(in oklab, var(--ink) 9%, transparent);
  }
  .thumb {
    position: absolute;
    top: 3px;
    bottom: 3px;
    left: 3px;
    width: calc((100% - 6px) / var(--n));
    border-radius: 999px;
    background: var(--accent);
    transform: translateX(calc(100% * var(--i)));
    transition: transform 320ms var(--spring), opacity 150ms var(--ease-out);
  }
  .thumb.none { opacity: 0; }
  button {
    position: relative;
    min-width: 0;
    min-height: 30px;
    padding: 4px 16px;
    border-radius: 999px;
    font-size: 14px;
    font-weight: 600;
    color: var(--ink-soft);
    transition: color 150ms var(--ease-out);
  }
  button[aria-checked="true"] { color: var(--accent-ink); font-weight: 700; --ic-lit: var(--fill-label); }
  @media (hover: hover) and (pointer: fine) {
    button:not([aria-checked="true"]):hover { color: var(--ink); }
  }
  @media (max-width: 720px) { button { min-height: 44px; padding: 4px 8px; } }
</style>
