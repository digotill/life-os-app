<!-- PC > Settings: the three keys of dictation in a short table, and what it may do. Each switch stands only here. It shows only while the switch in the code is on (`ON` in
     dictation/mod.rs). In a file of its own, so Search does not find its words while it is off. -->
<script lang="ts">
  import Row from "./Row.svelte";
  import Switch from "./Switch.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";

  /** `model`: the folder of the speech model, when it is not on this PC. */
  let { model = "", onerror }: { model?: string; onerror: (e: unknown) => void } = $props();
</script>

{#if model}
  <Row label="Speech does not work" help="Its model is not on this PC. It has to be in this folder:">
    {#snippet detail()}<p class="path">{model}</p>{/snippet}
  </Row>
{/if}
<dl>
  <div><dt><kbd>Alt</kbd> <kbd>Space</kbd></dt><dd>Type by voice</dd></div>
  <div><dt><kbd>Alt</kbd> <kbd>Shift</kbd> <kbd>Space</kbd></dt><dd>Tell Life OS</dd></div>
  <div><dt><kbd>Esc</kbd></dt><dd>Cancel</dd></div>
</dl>
<Row label="Type while I talk"><Switch label="Type while I talk" on={prefs.live} onchange={(v) => void setPref("live", v).catch(onerror)} /></Row>
<Row label="Clean up with Claude" help="Fixes misheard words with your Dictionary, and types a second later. The text and the Dictionary are sent to Claude."><Switch label="Clean up with Claude" on={prefs.claude} onchange={(v) => void setPref("claude", v).catch(onerror)} /></Row>
<Row label="Let Claude understand you" help="Alt + Shift + Space takes any wording. It asks first and never deletes. Your words and the names of your habits and lists are sent to Claude."><Switch label="Let Claude understand you" on={prefs.jarvis} onchange={(v) => void setPref("jarvis", v).catch(onerror)} /></Row>
<Row label="Say slash for a command"><Switch label="Say slash for a command" on={prefs.slash} onchange={(v) => void setPref("slash", v).catch(onerror)} /></Row>

<style>
  .path { margin: 6px 0 0; font-size: 12.5px; color: var(--ink-soft); overflow-wrap: anywhere; user-select: text; }
  dl { margin: 0 0 4px; }
  dl div { display: flex; align-items: center; gap: 12px; min-height: 40px; }
  dt { flex: 1; white-space: nowrap; }
  dd { margin: 0; font-size: 14px; color: var(--ink-soft); }
  kbd {
    display: inline-block;
    min-width: 22px;
    padding: 3px 8px;
    border-radius: 6px;
    background: var(--card);
    border: 1px solid var(--card-line);
    box-shadow: 0 1px 0 var(--card-line);
    font: 600 13px var(--sans);
    font-size-adjust: inherit; /* `font` resets it, and the letters came out at 9 px */
    color: var(--ink);
    text-align: center;
  }
</style>
