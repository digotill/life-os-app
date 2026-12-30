<!-- About me: the lines of me.md that Jarvis reads when a question needs them, such as a name or a birthday (brain.rs). -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import ListEditor from "$lib/ListEditor.svelte";
  import { ask } from "$lib/ahead";
  import { remember } from "$lib/remember";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { binned } from "$lib/undo.svelte";

  const kept = remember("me", () => ({ list }));
  let list: string[] | null = $state(kept.list ?? null), problem = $state("");
  const load = () => ask<string[]>("me_list").then((l) => { list = l; problem = ""; }, (e) => (problem = String(e)));
  $effect(() => { load(); window.addEventListener("focus", load); return () => window.removeEventListener("focus", load); });
  const set = async (old: string, text: string) => { const key = await invoke<string>("me_set", { old, new: text }); await load(); return key; };
</script>

<section class="pane bare">
  <h2>About me</h2>
  <p>Your name, your birthday, what you study, what you like. Jarvis looks here when a question needs it.</p>
  {#if list}<ListEditor items={list} what="line" placeholder="Such as: My birthday is on 5 March" onadd={(t) => set("", t)} onrename={set} onremove={(t) => set(t, "").then(binned(t))} />
  {:else if !problem}<Skeleton id="me" lines={3} h={120} />{/if}
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
</section>

<style>
  section { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; }
  h2 { margin: 0; font-size: 21px; }
  p { margin: 0; font-size: 14px; line-height: 1.45; color: var(--ink-soft); }
  .problem { color: var(--bad); }
</style>
