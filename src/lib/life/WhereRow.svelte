<!-- Settings > General: may Life OS know where this laptop is? Travel and Jarvis use it (here.rs). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { prefs } from "$lib/prefs.svelte";
  import Row from "$lib/settings/Row.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { here, lookHere, mayLook, shutOut, toWindows } from "./here.svelte";

  let { onerror }: { onerror: (e: unknown) => void } = $props();
  const look = () => { if (prefs.position) void lookHere(); };
  $effect(() => { untrack(look); window.addEventListener("focus", look); return () => window.removeEventListener("focus", look); }); // back from Windows' own page
</script>

<Row id="s-place" label="Life OS may know where you are" help="Travel says the country, and Jarvis can use the town when a question needs it. The exact position stays on this laptop.">
  {#snippet detail()}
    {#if shutOut()}<p class="off" role="status">Windows does not give the location to apps. Turn on "Location services" there, and "Let desktop apps access your location".</p><button class="btn sm" onclick={() => toWindows().catch(onerror)}>Open Windows settings</button>
    {:else if prefs.position && here.now?.by === "position" && here.now.country}<p>Now: {here.now.town ? `${here.now.town}, ` : ""}{here.now.country.replace(/^the /, "")}</p>{/if}
  {/snippet}
  <Switch label="Life OS may know where you are" on={prefs.position} onchange={(on) => mayLook(on).then(() => onerror(""), onerror)} />
</Row>

<style>
  p { margin: 6px 0 0; font-size: 13.5px; line-height: 1.4; }
  .off { margin-bottom: 8px; color: var(--bad); }
</style>
