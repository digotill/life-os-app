<!-- A giant paste asks first. A long text takes 5,000 words, and one press raises that by 500: nothing goes in before, and nothing is cut off
     without a word. A field of one line takes what fits and says so. It listens for the whole app, before the field does. -->
<script lang="ts">
  import { lift } from "$lib/ui/pop";
  import { undo } from "$lib/undo.svelte";
  import { first, fits, LINE, STEP, WORDS, words } from "./cap-logic";

  type Field = HTMLInputElement | HTMLTextAreaElement;
  let wait = $state.raw<{ el: Field; text: string; from: number; to: number; /** words it would have */ all: number; /** words it has now, without what is marked */ had: number } | null>(null);
  const caps = new WeakMap<Field, number>(); // raised for this field, as long as it is open
  let cap = $state(WORDS);
  const n = (x: number) => x.toLocaleString("en-GB");

  function put(el: Field, text: string, from: number, to: number) {
    el.focus();
    el.setSelectionRange(from, to);
    document.execCommand("insertText", false, text); // Ctrl+Z takes it back
  }
  function look(e: ClipboardEvent | DragEvent) {
    const el = e.target as Field, text = (e instanceof DragEvent ? e.dataTransfer : e.clipboardData)?.getData("text/plain") ?? "";
    if (!text || !el.matches?.("textarea, input:not([type]), input[type=text], input[type=search], input[type=url]") || el.readOnly || el.disabled || el.closest(".xterm")) return;
    const from = el.selectionStart ?? el.value.length, to = el.selectionEnd ?? from, rest = el.value.length - (to - from);
    const line = el instanceof HTMLInputElement, most = el.maxLength > 0 ? el.maxLength : line ? LINE : 0;
    if (most) {
      const { part, all } = fits(text, most - rest, line);
      if (all) return;
      e.preventDefault();
      if (part) put(el, part, from, to);
      undo.problem = part ? `Only the start of it fits here: ${n(most)} letters.` : `This field is full: ${n(most)} letters.`;
      return;
    }
    cap = caps.get(el) ?? WORDS;
    const more = words(text);
    if (more <= STEP) return;
    const had = words(el.value.slice(0, from)) + words(el.value.slice(to));
    if (had + more <= cap) return;
    e.preventDefault();
    e.stopPropagation();
    wait = { el, text, from, to, all: had + more, had };
  }
  function raise() { if (wait) caps.set(wait.el, (cap += STEP)); }
  function add(text: string) {
    const w = wait!;
    wait = null;
    if (w.el.isConnected) put(w.el, text, w.from, w.to);
  }
  const room = $derived(wait ? Math.max(0, cap - wait.had) : 0);
  // The field is gone, or he typed on: the place of the paste is no longer known.
  $effect(() => {
    if (!wait) return;
    const { el } = wait, drop = () => (wait = null), gone = setInterval(() => el.isConnected || drop(), 500);
    el.addEventListener("input", drop, { once: true });
    return () => { clearInterval(gone); el.removeEventListener("input", drop); };
  });
</script>

<svelte:window onpastecapture={look} ondropcapture={look} onkeydowncapture={(e) => { if (wait && e.key === "Escape") { e.stopPropagation(); wait = null; } }} />

{#if wait}
  <div class="cap float" transition:lift role="alertdialog" aria-label="A long paste">
    <p role="status"><b>That is a lot of text</b><small>{n(wait.all)} words. {n(cap)} fit here.</small></p>
    {#if wait.all <= cap}<button class="btn sm pri" onclick={() => add(wait!.text)}>Add all of it</button>
    {:else}
      <button class="btn sm pri" onclick={raise}>Raise it by {STEP}</button>
      {#if room}<button class="btn sm" onclick={() => add(first(wait!.text, room))}>Add the first {n(room)}</button>{/if}
    {/if}
    <button class="btn sm" onclick={() => (wait = null)}>Don't add</button>
  </div>
{/if}

<style>
  .cap {
    position: fixed; left: 50%; bottom: 24px; translate: -50% 0; z-index: 96;
    display: flex; align-items: center; gap: 8px; width: max-content; max-width: min(720px, calc(100% - 32px));
    padding: 10px 12px 10px 20px; border-radius: 26px; color: var(--ink);
  }
  p { flex: 1; min-width: 0; margin: 0 10px 0 0; font-size: 14px; }
  small { display: block; margin-top: 1px; font-size: 13px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .btn { flex: none; }
  @media (max-width: 720px) {
    .cap { bottom: calc(max(8px, env(safe-area-inset-bottom, 0px) - 10px) + 126px); flex-wrap: wrap; width: calc(100% - 32px); padding: 14px 16px; }
    p { flex-basis: 100%; margin: 0; }
    .btn { flex: 1; min-height: 44px; }
  }
</style>
