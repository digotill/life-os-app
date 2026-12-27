<!-- Settings > PC. A link such as #s-pill goes to its part. -->
<script lang="ts">
  import { afterNavigate } from "$app/navigation";
  import { page } from "$app/state";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import PcParts from "$lib/settings/PcParts.svelte";
  import { here as keptPage, shows } from "$lib/shell/keep.svelte";
  import { remember } from "$lib/remember";

  const kept: { open?: Record<string, boolean> } = remember("settings.pc", () => ({ open: { ...open } }));
  let open = $state<Record<string, boolean>>(kept.open ?? { capture: true, pill: true, talk: true, start: true });
  let body: HTMLElement;
  const mine = keptPage();
  // What stands above the part still loads and grows: it is kept at the top until the first wheel, press or key.
  $effect(() => {
    const ro = new ResizeObserver(go), free = () => (pin = "");
    ro.observe(body);
    const by = ["wheel", "pointerdown", "keydown"];
    for (const e of by) window.addEventListener(e, free, { passive: true, capture: true });
    return () => { ro.disconnect(); for (const e of by) window.removeEventListener(e, free, { capture: true }); };
  });
  let pin = "";
  const go = () => { const el = pin && body.querySelector<HTMLElement>(`#${CSS.escape(pin)}`); if (el) { open[pin.slice(2)] = true; el.scrollIntoView({ behavior: "instant", block: "start" }); } };
  const toHash = () => { if (!shows(mine)) return; pin = page.url.hash.slice(1); go(); };
  afterNavigate(toHash);
</script>

<svelte:window onhashchange={toHash} />

<div class="set">
  <header class="page-head">
    <div><h1 class="page-title rise" style="--d: 40ms">PC</h1></div>
    <HeadArt name="empty/settings" />
  </header>
  <div class="body rise" style="--d: 90ms" bind:this={body}><PcParts bind:open /></div>
</div>

<style>
  .set { max-width: 860px; margin: 0 auto; }
  .body { display: grid; gap: 12px; }
</style>
