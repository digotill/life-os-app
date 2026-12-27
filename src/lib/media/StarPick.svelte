<!-- Five clickable stars: click, arrow keys, or the keys 1 to 5 set the rating; 0 or a click on the current rating clears it. -->
<script lang="ts">
  import { arrow, keyRating } from "./history-logic";

  let { value, label, onchange, size = 22 }: { value: number; label: string; onchange: (n: number) => void; size?: number } = $props();
  let box = $state<HTMLElement>();

  function key(e: KeyboardEvent) {
    const n = keyRating(e.key) ?? arrow(value, e.key);
    if (n == null || e.altKey || e.ctrlKey || e.metaKey) return;
    e.preventDefault();
    e.stopPropagation(); // the page's own arrow keys must not also run
    onchange(n);
    queueMicrotask(() => (box?.querySelector<HTMLElement>("[tabindex='0']"))?.focus());
  }
</script>

<div class="stars" role="radiogroup" aria-label={label} bind:this={box}>
  {#each [1, 2, 3, 4, 5] as n}
    <button type="button" role="radio" class:on={n <= value} aria-checked={n === value} aria-label="{n} star{n > 1 ? 's' : ''}" tabindex={n === (value || 1) ? 0 : -1}
      style:width="{size + 6}px" style:height="{size + 6}px" onkeydown={key} onclick={() => onchange(n === value ? 0 : n)}>
      <svg viewBox="0 0 16 16" style:width="{size}px" aria-hidden="true"><path d="M8 1.8l1.9 4 4.3.5-3.2 3 .9 4.3L8 11.4 4.1 13.6 5 9.3 1.8 6.3l4.3-.5z" /></svg>
    </button>
  {/each}
</div>

<style>
  .stars { display: inline-flex; gap: 1px; }
  button { display: grid; place-items: center; border-radius: 8px; color: var(--ink-faint); transition: transform 120ms var(--ease-out), color 150ms var(--ease-out); }
  button:active { transform: scale(0.82); }
  button.on { color: var(--gold); }
  svg { fill: none; stroke: currentColor; stroke-width: 1; stroke-linejoin: round; transition: fill 150ms var(--ease-out); }
  button.on svg { fill: currentColor; }
  @media (hover: hover) and (pointer: fine) { .stars:hover button { color: var(--ink-faint); } .stars:hover button:hover, .stars:hover button:has(~ button:hover) { color: var(--gold); } }
  @media (max-width: 720px) { button { width: 40px !important; height: 44px !important; } } /* a finger is wider than a star */
</style>
