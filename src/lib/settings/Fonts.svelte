<!-- Settings > General: the font of the whole app, each name in its own letters. -->
<script lang="ts">
  import { facesOf, FONTS } from "$lib/look/font-logic";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { reveal } from "$lib/theme.svelte";

  let { onerror }: { onerror: (e: unknown) => void } = $props();
  let newest = 0;
  /** Read first, then one crossfade: no line of the page breaks twice. */
  async function pick(f: typeof prefs.font) {
    const me = ++newest;
    await Promise.race([Promise.all(facesOf(f).map((x) => document.fonts.load(x, "a0"))), new Promise((r) => setTimeout(r, 900))]).catch(() => {});
    if (me === newest && f !== prefs.font) void reveal(() => void setPref("font", f).catch(onerror));
  }
</script>

<section class="card fill" id="s-font" role="group" aria-label="Font">
  {#each FONTS as f (f.id)}
    <button aria-pressed={f.id === prefs.font} data-font-of={f.id} style:font-family={`"${f.family}"`} onclick={() => pick(f.id)}><span aria-hidden="true">Aa</span>{f.label}</button>
  {/each}
</section>

<style>
  section { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 8px; padding: 14px; }
  button { display: grid; justify-items: center; gap: 2px; min-height: 84px; padding: 10px 6px; border-radius: 18px; font-size: 15px; font-weight: 600; color: inherit; white-space: nowrap; }
  span { font-size: 34px; line-height: 1.1; }
  button[aria-pressed="true"] { background: rgb(255 255 255 / 0.18); }
  @media (hover: hover) and (pointer: fine) { button:not([aria-pressed="true"]):hover { background: rgb(255 255 255 / 0.08); } }
  @media (max-width: 720px) { section { grid-template-columns: repeat(3, minmax(0, 1fr)); } }
  @container half (max-width: 700px) { section { grid-template-columns: repeat(3, minmax(0, 1fr)); } }
</style>
