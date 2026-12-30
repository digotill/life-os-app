<!-- The one switch that lays the cat and the pill over all windows, the Start menu too. It stands only in PC > Settings.
     A small helper that Windows lets lie there shows both (pill/over.rs). Windows asks for administrator rights, and only at the press. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import Row from "./Row.svelte";
  import Switch from "./Switch.svelte";

  let { onerror }: { onerror: (e: unknown) => void } = $props();

  type Over = { set: boolean; runs: boolean };
  let over = $state<Over | null>(null);
  /** What was pressed, until Windows has an answer. */
  let asked = $state<boolean | null>(null);
  const look = () => { if (asked === null) invoke<Over>("pill_over").then((o) => (over = o), () => {}); };
  $effect(() => { look(); window.addEventListener("focus", look); return () => window.removeEventListener("focus", look); });
  async function above(on: boolean) {
    asked = on;
    try { over = await invoke<Over>("pill_over_set", { on }); onerror(""); } catch (e) { onerror(e); over = await invoke<Over>("pill_over").catch(() => over); }
    asked = null;
  }
  const says = $derived(
    asked !== null ? "Waiting for Windows…"
    : over?.set && !over.runs ? "Also over the Start menu. It does not run now: turn it off and on again."
    : over?.set ? "Also over the Start menu."
    : "Also over the Start menu. Adds a small helper to Windows, which asks you once.");
</script>

{#if over}
  <Row label="Cat and pill always on top" help={says}>
    <Switch label="Cat and pill always on top" on={asked ?? over.set} disabled={asked !== null} onchange={above} />
  </Row>
{/if}
