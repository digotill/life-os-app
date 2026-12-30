<!-- One by one, under the large photo, like a game of cards: Bin throws it to the left, Keep to the right, and the next one lies there.
     The arrow keys and a swipe do the same. "One back" shows the one before. Undo stands in its bar over
     these, which never move: the next press falls in the same place. -->
<script lang="ts">
  let { at, of, onkeep, ondelete, onback }: { at: number; of: number; onkeep: () => void; ondelete: () => void; /** not on the first one */ onback?: () => void } = $props();
  const num = (n: number) => n.toLocaleString("en-GB");
</script>

<div class="trim">
  <button class="del" onclick={ondelete}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M13 8H3.5M7.5 4l-4 4 4 4" /></svg>Bin</button>
  <div><span role="status">{num(at)} of {num(of)}</span><button class="back" class:off={!onback} disabled={!onback} onclick={onback}>One back</button></div>
  <button onclick={onkeep}>Keep<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 8h9.5M8.5 4l4 4-4 4" /></svg></button>
</div>

<style>
  .trim { position: absolute; z-index: 2; left: 50%; bottom: 14px; display: flex; align-items: center; gap: 18px; translate: -50% 0; color: #fff; font-size: 14.5px; font-variant-numeric: tabular-nums; }
  div { display: grid; justify-items: center; min-width: 120px; }
  svg { width: 18px; fill: none; stroke: currentColor; stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  button { display: inline-flex; align-items: center; justify-content: center; gap: 10px; min-width: 132px; min-height: 48px; padding: 4px 24px; border-radius: 999px; color: #fff; background: rgb(255 255 255 / 0.14); font-size: 16px; font-weight: 700; transition: background-color 130ms var(--ease-out), transform 130ms var(--ease-out); }
  button:active { transform: scale(0.97); }
  .del { background: rgb(214 62 72 / 0.85); }
  .back { min-width: 0; min-height: 28px; padding: 0 12px; background: none; font-size: 13.5px; font-weight: 600; }
  .off { visibility: hidden; }
  @media (hover: hover) and (pointer: fine) { button:hover { background: rgb(255 255 255 / 0.24); } .del:hover { background: rgb(226 78 88); } }
  @media (max-width: 720px) {
    .trim { left: 12px; right: 12px; bottom: calc(78px + env(safe-area-inset-bottom)); gap: 10px; translate: none; }
    div { flex: 1; min-width: 0; }
    button { min-width: 108px; }
    .back { min-width: 0; min-height: 44px; }
  }
</style>
