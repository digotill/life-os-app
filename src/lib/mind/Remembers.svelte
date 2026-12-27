<!-- The small list that Jarvis remembers (`_jarvis.md`). He reads and changes it here; it goes to Claude only while its switch is on. -->
<script lang="ts">
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import ListEditor from "$lib/ListEditor.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { binned } from "$lib/undo.svelte";
  import { more } from "./more-logic";

  let list = $state<string[] | null>(null), problem = $state("");
  const load = () => invoke<string[]>("jarvis_list").then((l) => { list = l; problem = ""; }, (e) => (problem = String(e)));
  $effect(() => { load(); window.addEventListener("focus", load); return () => window.removeEventListener("focus", load); });
  const set = async (old: string, text: string) => { const key = await invoke<string>("jarvis_list_set", { old, new: text }); await load(); return key; };
</script>

<section class="card list" data-tell="What Jarvis remembers; you can change each line.">
  <div class="top">
    <h2>What Jarvis remembers</h2>
    {#if isTauri()}<Switch label="Jarvis remembers" on={prefs.jarvisMemory} onchange={(on) => setPref("jarvisMemory", on).catch((e) => (problem = String(e)))} />{/if}
  </div>
  <p>{more("jarvisMemory").goes}{prefs.jarvisMemory ? "" : " It is off now, so the list stays here."}</p>
  {#if list}
    {#if !list.length}<p>Nothing yet. Write a line, or tell Jarvis to remember something.</p>{/if}
    <ListEditor items={list} what="line" placeholder="Such as: I like short answers" onadd={(t) => set("", t)} onrename={set} onremove={(t) => set(t, "").then(binned(t))} />
  {/if}
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
</section>

<style>
  .list { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; padding: 18px 20px; }
  .top { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  h2 { margin: 0; font-size: 18px; }
  p { margin: 0; font-size: 14px; line-height: 1.45; color: var(--ink-soft); }
  .problem { color: var(--bad); }
</style>
