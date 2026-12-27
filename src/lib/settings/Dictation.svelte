<!-- The rows of dictation with Alt+Space. They show only while the switch in the code is on (`ON` in dictation/mod.rs).
     In a file of their own, so Search does not find their words while it is off. -->
<script lang="ts">
  import Row from "$lib/settings/Row.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";

  let { save }: { save: (k: Parameters<typeof setPref>[0], v: never) => unknown } = $props();
</script>

<div class="how">
  <p><span class="keys"><kbd>Alt</kbd> + <kbd>Space</kbd></span> <span>Hold and talk, then let go. Or tap to start and tap again to stop, for as long as you like. The text is also copied.</span></p>
  <p><span class="keys"><kbd>Alt</kbd> + <kbd>Shift</kbd> + <kbd>Space</kbd></span> <span>Tell Life OS, like "spent 12 on lunch". Say "undo" to take it back.</span></p>
  <p><span class="keys"><kbd>Esc</kbd></span> <span>Cancels. After one minute it does nothing, so a long one is safe.</span></p>
</div>
<Row label="Type while I talk" help="Each word types as you say it. Slower and less exact.">
  <Switch label="Type while I talk" on={prefs.live} onchange={(on) => save("live", on as never)} />
</Row>
<Row label="Say slash for a command" help='Say "slash review" and it writes /review, for Claude and other apps with commands.'>
  <Switch label="Say slash for a command" on={prefs.slash} onchange={(on) => save("slash", on as never)} />
</Row>
<Row label="Let Claude understand you" help="Alt + Shift + Space takes any wording. It asks first and never deletes. Your words and the names of your habits and lists are sent to Claude.">
  <Switch label="Let Claude understand you" on={prefs.jarvis} onchange={(on) => save("jarvis", on as never)} />
</Row>
<Row label="Clean up with Claude" help="Fixes misheard words, and types a second later. The text is sent to Claude.">
  <Switch label="Clean up with Claude" on={prefs.claude} onchange={(on) => save("claude", on as never)} />
</Row>

<style>
  .how { display: grid; gap: 8px; margin-bottom: 6px; padding: 14px 18px; border-radius: 16px; background: var(--hover); }
  .how p { display: grid; grid-template-columns: 208px 1fr; column-gap: 12px; align-items: baseline; margin: 0; font-size: 13.5px; }
  .how span { color: var(--ink-soft); }
  @media (max-width: 720px) { .how { gap: 12px; padding-inline: 14px; } .how p { grid-template-columns: 1fr; row-gap: 3px; } }
  .how .keys { color: var(--ink-soft); white-space: nowrap; }
  kbd {
    display: inline-block;
    min-width: 22px;
    padding: 1px 7px;
    border-radius: 6px;
    background: var(--card);
    border: 1px solid var(--card-line);
    box-shadow: 0 1px 0 var(--card-line);
    font: 600 12px var(--sans);
    font-size-adjust: inherit; /* `font` resets it, and the letters came out at 9 px */
    color: var(--ink);
    text-align: center;
  }
  .how span kbd { margin: 0 1px; }
</style>
