<!-- Jarvis > Set up: the key for Claude, and all that may be sent with it. A link such as /jarvis#s-key opens it at that row. -->
<script lang="ts">
  import { calm } from "$lib/claude";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import ClaudeKey from "$lib/settings/ClaudeKey.svelte";
  import MakeFolders from "$lib/settings/MakeFolders.svelte";
  import Row from "$lib/settings/Row.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { MORES } from "./more-logic";

  let problem = $state("");
  const fail = (e: unknown) => (problem = String(e));
  const save = (k: "picks" | "shopClaude" | (typeof MORES)[number]["pref"], v: boolean) => setPref(k, v).then(() => (problem = ""), fail);
</script>

{#if problem}<p class="problem" class:calm={calm(problem)} role="alert">{problem}</p>{/if}
<section class="card" data-tell="The key for Claude, and the folders for bigger work.">
  <ClaudeKey onerror={fail} />
  <MakeFolders onerror={fail} />
</section>
<h2>What Jarvis may do</h2>
<section class="card" data-tell="What Jarvis may do, and what is sent for it.">
  {#each MORES as m (m.pref)}
    <Row label={m.name} help={m.goes}><Switch label={m.name} on={prefs[m.pref]} onchange={(on) => save(m.pref, on)} /></Row>
  {/each}
</section>
<h2>What other pages may ask Claude</h2>
<section class="card" data-tell="Which other pages may ask Claude, and what they send.">
  <Row label="Let Claude pick things for you" help="Media lists, twice a week. Titles, kinds and stars are sent to Claude.">
    <Switch label="Let Claude pick things for you" on={prefs.picks} onchange={(on) => save("picks", on)} />
  </Row>
  <Row id="s-shopping" label="Shopping asks Claude" help={'"Will I regret it?" and "What next?" send names, albums, prices, shops, days, your why, similar things you have, what you bought or let go, and a picture you paste for it. Of your money only one word goes: easy, tight or over. No link and no photo of yours.'}>
    <Switch label="Shopping asks Claude" on={prefs.shopClaude} onchange={(on) => save("shopClaude", on)} />
  </Row>
</section>

<style>
  h2 { margin: 22px 4px 8px; font-size: 18px; }
  .card { padding: 2px 0; }
  .card :global(.used) { padding-inline: 18px; }
  .problem { margin: 0 4px 10px; color: var(--bad); font-size: 15px; }
  .calm { color: var(--ink-soft); }
</style>
