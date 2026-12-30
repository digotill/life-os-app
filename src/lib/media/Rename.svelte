<!-- The file's name in a big view: click it, type, Enter or a click elsewhere. Esc keeps the old name.
     `from` is the text to start with when it is not the name shown: "" for a photo that shows its date. `of` is the file it is for: when
     another one stands there before the name is saved, that one keeps its own. -->
<script lang="ts">
  import { saving } from "$lib/run";

  let { name, onrename, from = name, of = "" }: { name: string; onrename: (to: string) => Promise<unknown>; from?: string; of?: string } = $props();
  let was = "", began = "";
  let editing = $state(false);
  let typed = $state("");
  let problem = $state("");
  let busy = false;

  function start() { typed = was = from; began = of; problem = ""; editing = true; }
  async function save() {
    const to = typed.trim();
    if (busy) return;
    if (!to || to === was || of !== began) { editing = false; return; }
    busy = true;
    try { await saving(onrename(to)); editing = false; } catch (e) { problem = String(e); }
    busy = false;
  }
  /** The box is left. Esc takes it off the page, and that is a "blur" too: then nothing is saved. */
  const left = () => { if (!editing) return; if (problem) editing = false; else save(); };
  // the keys stay in the box: arrows, Delete and Esc must not reach the big view
  function key(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key === "Enter") { e.preventDefault(); save(); }
    else if (e.key === "Escape") { e.preventDefault(); editing = false; }
  }
  const focus = (el: HTMLInputElement) => { el.focus(); el.select(); };
</script>

{#if editing}
  <input class="rn" bind:value={typed} use:focus onkeydown={key} onblur={left} aria-label="New name" placeholder="Type a name" spellcheck="false" />
  {#if problem}<span class="bad" role="alert">{problem}</span>{/if}
{:else}
  <button class="nm" onclick={start}>{name}</button>
{/if}

<style>
  .nm { padding: 2px 6px; border-radius: 8px; font: inherit; text-align: left; overflow-wrap: anywhere; min-height: 24px; }
  .nm:hover { background: var(--hover); }
  .rn { width: min(360px, 40vw); padding: 3px 10px; border: 0; border-radius: 12px; background: var(--hover); font: inherit; }
  .bad { margin-left: 8px; font-size: 12px; color: var(--accent); }
</style>
