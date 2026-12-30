<!-- One memory file, open to write in. It saves itself (keep.svelte.ts), a press on its name changes the name. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { Keeper } from "./keep.svelte";
  import { memoryText, type MemoryText } from "./kinds";

  let { name, fresh = false, onname, ongone, ontext }: { name: string; /** just made: the cursor stands in it */ fresh?: boolean; onname: (to: string) => void; /** its key in the bin */ ongone: (key: string) => void; /** the text is in its file */ ontext: () => void } = $props();

  let v = $state<MemoryText>({ text: "" }), open = $state(false), title = $state(""), problem = $state(""), area = $state<HTMLTextAreaElement>(), busy = false;
  const keeper = new Keeper(memoryText, () => v, (x) => (v = x), { after: () => ontext() });
  onMount(() => {
    title = name;
    const read = async () => { await keeper.ready; const now = await memoryText.read(name); if (now) { keeper.open(name, now); open = true; } else problem = `${name} is gone.`; };
    void read().then(() => { if (fresh) area?.focus(); }, (e) => (problem = String(e)));
    const focus = () => { if (open) void keeper.look().catch(() => {}); };
    window.addEventListener("focus", focus);
    return () => window.removeEventListener("focus", focus);
  });
  /** Everything typed is in the file. */
  export const flush = () => keeper.flush();
  async function rename() {
    const to = title.trim();
    if (busy || !to || to === name) { if (!to) title = name; return; }
    busy = true;
    try {
      if (!(await keeper.flush())) return;
      const got = await invoke<string>("memory_rename", { name, to }), now = await memoryText.read(got);
      if (now) keeper.renamed(got, now);
      title = got; problem = "";
      onname(got);
    } catch (e) { problem = String(e); } finally { busy = false; }
  }
  async function remove() {
    try { if (!(await keeper.flush())) return; const key = await invoke<string>("memory_remove", { name }); keeper.close(); ongone(key); } catch (e) { problem = String(e); }
  }
</script>

<form onsubmit={(e) => { e.preventDefault(); void rename(); }}><input class="name" bind:value={title} onblur={rename} onkeydown={(e) => { if (e.key === "Escape" && title !== name) { e.stopPropagation(); title = name; } }} aria-label="Name of this memory file" spellcheck="false" /></form>
{#if open}
  <textarea class="scrolls" bind:this={area} bind:value={v.text} oninput={() => keeper.edit()} aria-label="What Jarvis should know" placeholder="Write what Jarvis should know. [[The name of a note]] makes a line to it on the map."></textarea>
{:else}<div class="wait"></div>{/if}
<footer>
  <span role="status">{problem || keeper.problem || (open ? (keeper.saved ? "Saved" : "Saving") : "")}</span>
  <button class="btn sm" onclick={remove}>Delete</button>
</footer>

<style>
  form { display: contents; }
  .name { width: 100%; min-height: 40px; padding: 0 44px 0 0; border: 0; background: none; font-size: 21px; font-weight: 700; color: var(--ink); }
  .name:focus-visible { outline: none; }
  textarea, .wait { flex: 1; min-height: 160px; }
  textarea { width: calc(100% + 16px); margin: 0 -8px; padding: 8px; border: 0; border-radius: 12px; background: none; resize: none; font: inherit; font-size: 16px; line-height: 1.55; color: var(--ink); overflow-y: auto; overscroll-behavior: contain; }
  textarea:focus-visible { outline: none; background: var(--field); }
  footer { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 44px; }
  span { font-size: 13.5px; color: var(--ink-soft); overflow-wrap: anywhere; }
</style>
