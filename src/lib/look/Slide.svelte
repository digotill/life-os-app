<!-- One slider of the wallpaper: its name, its number, and the line under both. `oninput` while it moves, `ondone` when it is let go. -->
<script lang="ts">
  let { label, value, min = 0, max = 100, sign = false, oninput, ondone }: { label: string; value: number; min?: number; max?: number; /** plus and minus, not per cent */ sign?: boolean; oninput: (v: number) => void; ondone: () => void } = $props();
  const text = $derived(sign ? `${value > 0 ? "+" : ""}${value}` : `${value}%`);
</script>

<label>
  <span>{label}</span><output>{text}</output>
  <input type="range" {min} {max} {value} aria-valuetext={text} oninput={(e) => oninput(e.currentTarget.valueAsNumber)} onchange={ondone} />
</label>

<style>
  label { display: grid; grid-template-columns: 1fr auto; align-items: center; margin-top: 6px; font-size: 16px; }
  output { color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  input { grid-column: 1 / 3; width: 100%; margin: 0; }
</style>
