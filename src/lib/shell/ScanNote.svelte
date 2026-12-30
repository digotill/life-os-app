<!-- The scan of his photos: "5 photos not scanned yet" with its one button, then the bar for both parts, the time left and Pause, and how
     fast it goes. One line that changes in its place, in the bell (when: `inBell` in media/scan-logic.ts) and behind Scan on Photos (`whole`),
     which also has the switch for new photos and says when all are scanned. -->
<script lang="ts">
  import Segmented from "$lib/settings/Segmented.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { scan, lookScan, scanAuto, scanSpeed, scanStart, scanStop } from "$lib/media/scan.svelte";
  import { scanLine, SPEEDS, waitsForYou } from "$lib/media/scan-logic";

  let { onhide, onopen, whole = false }: { onhide?: () => void; /** in the bell: its words lead to Photos */ onopen?: () => void; whole?: boolean } = $props();
  const line = $derived(scanLine(scan.now)), waits = $derived(waitsForYou(scan.now));
  // It is open: it moves while he looks.
  $effect(() => {
    lookScan();
    const t = setInterval(() => { if (!document.hidden) lookScan(); }, 3000);
    return () => clearInterval(t);
  });
</script>

{#snippet head()}<b>{line ? line.head.replace(/\.$/, "") : scan.now?.all ? "All your photos are scanned" : "Looking…"}</b>{/snippet}

{#if line || whole}
  <div class="scan" class:line={waits && !whole}>
    <div class="tx">
      {#if onopen}<a href="/photos" onclick={onopen}>{@render head()}</a>{:else}{@render head()}{/if}
      {#if line || scan.problem}<p role="status">{scan.problem || line?.text}</p>{/if}
      {#if line?.far !== undefined}<span class="far" role="progressbar" aria-label="How far the scan is" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.floor(line.far * 100)}><i style:transform="scaleX({line.far})"></i></span>{/if}
    </div>
    {#if line && (line.press || line.pause || (waits && onhide))}
      <div class="do">
        {#if line.press}<button class="btn sm" class:pri={line.press !== "Scan now"} onclick={scanStart}>{line.press}</button>{/if}
        {#if line.pause}<button class="btn sm" onclick={scanStop}>Pause</button>{/if}
        {#if waits && onhide}<button class="btn sm" aria-label="Hide the photo scan for a week" onclick={onhide}>Not now</button>{/if}
      </div>
    {/if}
    {#if scan.now?.speed}
      <div class="how">
        <Segmented label="How fast it scans" options={SPEEDS} value={scan.now.speed} onchange={scanSpeed} />
        <p>{SPEEDS.find((s) => s.v === scan.now?.speed)?.says}</p>
      </div>
    {/if}
    {#if whole && scan.now}
      <div class="auto"><div class="tx"><b>Scan new photos by themselves</b><p>On the charger, a minute after they come. Pause stops this too.</p></div><Switch label="Scan new photos by themselves" on={scan.now.auto} onchange={scanAuto} /></div>
    {/if}
  </div>
{/if}

<style>
  .scan { display: grid; gap: 12px; padding: 8px 10px 12px; }
  .tx { display: grid; gap: 2px; min-width: 0; }
  a { color: inherit; text-decoration: none; }
  @media (hover: hover) and (pointer: fine) { a:hover { color: var(--accent); } }
  b { font-size: 14.5px; font-weight: 700; font-variant-numeric: tabular-nums; }
  p { margin: 0; font-size: 13px; line-height: 1.4; color: var(--ink-soft); font-variant-numeric: tabular-nums; text-wrap: pretty; }
  .far { display: block; height: 6px; margin-top: 8px; border-radius: 999px; overflow: hidden; background: color-mix(in srgb, var(--accent) 22%, transparent); }
  .far i { display: block; height: 100%; background: var(--accent); transform-origin: 0 50%; transition: transform 400ms var(--ease-out); }
  .do { display: flex; flex-wrap: wrap; gap: 8px; }
  .how { display: grid; gap: 6px; }
  .how p { min-height: 2.8em; }
  .auto { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  @media (max-width: 720px) { .btn { min-height: 44px; } }
</style>
