<!-- The words of a part of notes. They save by themselves, over the words they were read as: what another computer wrote meanwhile stays. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { autosave } from "$lib/mind/autosave";
  let { text, label, save }: { text: string; label: string; /** false when it is not in the file */ save: (was: string, text: string) => Promise<boolean> } = $props();
  const plain = (s: string) => s.replace(/\r/g, "").replace(/^\n+|\s+$/g, "");
  let now = $state(untrack(() => text)), was = untrack(() => text);
  const saver = autosave(async () => {
    const mine = now;
    if (plain(mine) === plain(was)) return true;
    const ok = await save(was, mine);
    if (ok) was = plain(mine);
    return ok;
  });
  // Read again: words that nobody is changing here become the new ones.
  $effect(() => { const t = text; untrack(() => { if (plain(now) === plain(was)) { if (plain(t) !== plain(now)) now = t; was = t; } }); });
</script>

<textarea data-prose class="field" bind:value={now} aria-label={label} placeholder="Write here" rows="4" oninput={() => saver.queue()} onblur={() => saver.flush()}></textarea>

<style>
  textarea { display: block; width: 100%; min-height: 120px; max-height: 60vh; padding: 12px 14px; border-radius: 14px; line-height: 1.5; resize: none; field-sizing: content; }
</style>
