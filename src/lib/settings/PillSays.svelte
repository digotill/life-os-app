<!-- Settings > Pill: the blur behind the pill at the bottom of the screen, and what Life OS may say on it. All on until you turn one off. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import Fold from "./Fold.svelte";
  import Row from "./Row.svelte";
  import Segmented from "./Segmented.svelte";
  import Switch from "./Switch.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { PHONE } from "$lib/link/on";
  import { PILL_BLURS } from "$lib/prefs-logic";

  let { onerror }: { onerror: (e: unknown) => void } = $props();

  const KINDS = [
    ["event", "Events", "10 minutes before, and when it starts."],
    ["todo", "To-dos with a time, and papers", "End a to-do with a time, like \"Call the bank 15:00\"."],
    ["birthday", "Birthdays", "At 9 in the morning."],
    ["timer", "Timers", "When your focus time or your rest is over."],
    ["saved", "Screenshots and clips", "When one is saved. A click opens it in Photos."],
    ["jarvis", "Jarvis", "When an answer is ready and you are in another program."],
    ["phone", "Photos from your phone", "When they have arrived."],
    ["script", "Scripts", "When a new one waits for your yes."],
    ["device", "Headphones and batteries", "When they connect, or run low."],
    ["volume", "Volume", "In place of the bar that Windows shows."],
    ["brightness", "Brightness", "In place of the bar that Windows shows."],
    ["sound", "Soft sound", "With events, to-dos and timers."],
  ].filter(([k]) => PHONE || k !== "phone") as [string, string, string][];
  // ---- Above Start: a copy of the pill that Windows lets lie over it. Windows asks for administrator rights, and only at the press ----
  let over = $state<{ set: boolean; runs: boolean } | null>(null);
  let asking = $state(false);
  $effect(() => void invoke<typeof over>("pill_over").then((o) => (over = o), () => {}));
  async function above(on: boolean) {
    asking = true;
    try { over = await invoke<typeof over>("pill_over_set", { on }); } catch (e) { onerror(e); }
    asking = false;
  }

  const set = (k: string, on: boolean) => setPref("says", { ...prefs.says, [k]: on }).catch(onerror);
</script>

<p class="what">The pill is the small bar at the bottom of the screen. It shows the volume and the brightness, and says the things below.</p>
<Row label="Blur behind the pill" help="Auto picks the best one. Life OS blurs a copy of the small part of the screen behind the pill, and keeps nothing.">
  <Segmented label="Blur behind the pill" options={PILL_BLURS} value={prefs.pillBlur} onchange={(v) => setPref("pillBlur", v).catch(onerror)} />
</Row>
<Row label="Show it above Start" help={over?.set && !over.runs ? "It is allowed, but it does not run. Allow it again, or start Life OS again." : over?.set ? "The volume and the brightness show above the Start menu too." : "The pill lies under the Start menu now. Windows asks you for administrator permission, once."}>
  {#if over}
    {#if !over.set || !over.runs}<button class="btn sm" disabled={asking} onclick={() => above(true)}>{asking ? "Waiting for Windows…" : "Allow"}</button>{/if}
    {#if over.set && !asking}<button class="btn sm" onclick={() => above(false)}>Take back</button>{/if}
  {/if}
</Row>
<Fold label="What it may say" hint="{KINDS.filter(([k]) => prefs.says[k] !== false).length} of {KINDS.length} are on">
  {#each KINDS as [k, name, help] (k)}
    <Row label={name} {help}>
      <Switch label={name} on={prefs.says[k] !== false} onchange={(on) => set(k, on)} />
    </Row>
  {/each}
</Fold>

<style>
  .what { margin: 0; padding: 0 0 12px; font-size: 13.5px; line-height: 1.45; color: var(--ink-soft); }
</style>
