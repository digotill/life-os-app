<!-- A small line chart of `values`, it moves from the old shape to the new one ($lib/viz/morph). -->
<script lang="ts">
  import { morph } from "./morph.svelte";
  // `min` and `max` fix the scale; without them the line fills the height, however small the difference.
  let { values, width = 140, height = 40, label = "", min, max }: { values: number[]; width?: number; height?: number; label?: string; min?: number; max?: number } = $props();
  // svelte-ignore state_referenced_locally
  const shape = morph(() => {
    const v = values.length > 1 ? values : [0, ...values, 0];
    const lo = min ?? Math.min(...v), hi = max ?? Math.max(...v), span = hi - lo || 1;
    return v.map((y) => (y - lo) / span);
  }, label && "spark:" + label);
  const pts = $derived(shape.current.map((y, i) => [(i / (shape.current.length - 1)) * (width - 6) + 3, height - 4 - y * (height - 8)]));
  const line = $derived(pts.map(([x, y], i) => `${i ? "L" : "M"}${x.toFixed(1)} ${y.toFixed(1)}`).join(" "));
  const area = $derived(`${line} L${pts[pts.length - 1][0].toFixed(1)} ${height} L${pts[0][0].toFixed(1)} ${height} Z`);
</script>

<svg class="spark" viewBox="0 0 {width} {height}" style:width="{width}px" style:height="{height}px" role="img" aria-label={label || "Trend"}>
  <path class="area" d={area} />
  <path class="line" d={line} />
  <circle class="dot" cx={pts[pts.length - 1][0]} cy={pts[pts.length - 1][1]} r="3" />
</svg>

<style>
  .spark { display: block; max-width: 100%; overflow: visible; }
  .line { fill: none; stroke: var(--accent); stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .area { fill: var(--accent); opacity: 0.12; }
  .dot { fill: var(--accent); }
</style>
