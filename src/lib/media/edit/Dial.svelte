<!-- One slider of the photo editor. With a plus and a minus its line fills from the middle. A right click or a double press on it puts
     this one back to where it began. -->
<script lang="ts">
  let { label, value, min = -100, max = 100, rest = 0, step = 1, unit = "", apart, oninput }: { label: string; value: number; min?: number; max?: number; rest?: number; step?: number; unit?: string; /** what comes next is a step of its own for Undo */ apart: () => void; oninput: (v: number) => void } = $props();
  const base = $derived(min < 0 ? rest : min);
  const at = (v: number) => ((v - min) / (max - min)) * 100;
  function again() { if (value === rest) return; apart(); oninput(rest); apart(); }
  const text = $derived(`${min < 0 && value > 0 ? "+" : ""}${step < 1 ? value.toFixed(1) : Math.round(value)}${unit}`);
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<label ondblclick={again} oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); if (!("pointerType" in e && e.pointerType === "touch")) again(); /* a finger that rests on it is no right click */ }}>
  <span>{label}</span><output class:on={value !== rest}>{text}</output>
  <input type="range" {min} {max} {step} {value} aria-valuetext={text} style:--from="{Math.min(at(value), at(base))}%" style:--to="{Math.max(at(value), at(base))}%" oninput={(e) => oninput(e.currentTarget.valueAsNumber)} />
</label>

<style>
  label { display: grid; grid-template-columns: 1fr auto; align-items: center; font-size: 15.5px; }
  output { color: var(--ink-soft); font-size: 14px; font-variant-numeric: tabular-nums; }
  output.on { color: var(--ink); }
  input { grid-column: 1 / 3; width: 100%; margin: 0; }
  label input::-webkit-slider-runnable-track { background: linear-gradient(90deg, transparent var(--from), var(--accent) 0 var(--to), transparent 0), color-mix(in srgb, var(--ink) 16%, transparent); }
  @media (max-width: 720px) { input { height: 44px; margin: -4px 0; } }
</style>
