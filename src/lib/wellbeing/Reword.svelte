<!-- The words of one line, to change where it stands: Enter or a click elsewhere saves them, Esc keeps the old ones.
     What stands beside the field, such as its aisle, belongs to it: a press there does not shut the field. It gets the words as they are typed now. -->
<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import { takeFocus } from "$lib/run";
  let { text, onsave, onclose, beside }: { text: string; onsave: (to: string) => unknown; onclose: () => void; beside?: Snippet<[words: () => string, shut: () => void]> } = $props();
  let shut = false, typed = $state(untrack(() => text));
  const words = () => typed.trim().replace(/\s+/g, " ") || text;
  function close() { shut = true; onclose(); }
  function end(keep: boolean) {
    if (shut) return; // taken off the page, the field is left once more
    const to = words();
    close();
    if (keep && to !== text) onsave(to);
  }
  function key(e: KeyboardEvent) {
    if (e.isComposing || (e.key !== "Enter" && e.key !== "Escape")) return;
    e.preventDefault(); e.stopPropagation();
    end(e.key === "Enter");
  }
  function left(e: FocusEvent & { currentTarget: HTMLElement }) {
    const to = e.relatedTarget as HTMLElement | null;
    if (!e.currentTarget.contains(to) && !to?.closest(".selmenu")) end(true);
  }
</script>

<span class="rwbox" onfocusout={left}>
  <input class="field rw" bind:value={typed} aria-label="Other words for {text}" autocomplete="off" use:takeFocus onkeydown={key} />
  {@render beside?.(words, close)}
</span>

<style>
  .rwbox { flex: 1; min-width: 0; display: flex; align-items: center; gap: 8px; }
  .rw { flex: 1; min-width: 0; width: 100%; }
</style>
