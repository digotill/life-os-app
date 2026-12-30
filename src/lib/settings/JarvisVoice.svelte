<!-- Jarvis > Settings: how he sounds in a talk. His own voices are one download of 145 MB, which starts with the first talk or here. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { VOICES, voiceOf } from "$lib/mind/more-logic";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import Row from "$lib/settings/Row.svelte";
  import Select from "$lib/ui/Select.svelte";

  let { onerror }: { onerror: (e: unknown) => void } = $props();
  let has = $state<{ ready: boolean; percent: number | null; problem: string } | null>(null);
  const look = () => invoke<typeof has>("voice_state").then((s) => (has = s), onerror);
  look();
  $effect(() => { const off = getCurrentWindow().listen("voice-got", look); return () => { off.then((f) => f()); }; });
  $effect(() => { if (has?.percent == null) return; const t = setTimeout(look, 700); return () => clearTimeout(t); });

  const own = $derived(prefs.voice === "man" || prefs.voice === "woman");
  const help = $derived(!own || !has ? "" : has.problem || has.ready ? has.problem : has.percent != null ? `Downloading, ${has.percent}%. Until then the voice of Windows speaks.` : "Downloaded once, 145 MB. It speaks on this laptop alone.");
  async function pick(v: string) {
    const voice = voiceOf(v);
    try { await setPref("voice", voice); if (voice === "man" || voice === "woman") await invoke("voice_get"); await look(); } catch (e) { onerror(e); }
  }
  /** So one hears what was chosen. */
  const hear = () => { void invoke("voice_hush"); invoke("voice_say", { text: "Hello. This is how I sound.", run: 0 }).then(() => setTimeout(look, 3000), onerror); };
</script>

<Row id="s-sound" label="Voice of Jarvis" {help}>
  {#if prefs.voice !== "none"}<button class="btn sm" onclick={hear}>Listen</button>{/if}
  <Select label="Voice of Jarvis" value={prefs.voice} options={VOICES.map((v) => ({ value: v.id, label: v.name }))} onchange={pick} />
</Row>
