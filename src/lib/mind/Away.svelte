<!-- The notes or lists that were put away, behind one line under the others; with no `kind` everything put away, as in PC > Bin.
     Restore brings one back (shelf.rs). -->
<script module lang="ts">
  type Shelved = { file: string; kind: string; title: string; at: number };
  let last: Shelved[] = []; // as it was read last, so the line stands at once when the page comes back
</script>

<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { tick } from "svelte";
  import { fade } from "svelte/transition";
  import { fmtDate } from "$lib/fmt";
  import { FIRST, STEP, grow } from "$lib/pc/grow";
  import { finder } from "./notes-logic";
  import Marked from "./Marked.svelte";

  /** `show` is the file of one that was found elsewhere: the line opens at it. `onback` runs when one is back. */
  let { kind, words, show = "", onback, onerror }: { kind?: "Note" | "List"; words: string[]; show?: string; onback: (s: Shelved) => unknown; onerror: (e: unknown) => void } = $props();

  const mine = () => (kind ? last.filter((s) => s.kind === kind) : last);
  let all = $state.raw<Shelved[]>(mine());
  let open = $state(false);
  let built = $state(FIRST);
  let box = $state<HTMLElement>();
  const find = finder((s: Shelved) => [s.title, ""]);
  const of = $derived(find(all, words));

  export async function load() {
    try { last = await invoke<Shelved[]>("shelf_list"); all = mine(); } catch (e) { onerror(e); }
  }
  // The page itself comes first.
  $effect(() => {
    const wait = requestIdleCallback(load, { timeout: 600 });
    window.addEventListener("focus", load);
    return () => { cancelIdleCallback(wait); window.removeEventListener("focus", load); };
  });
  $effect(() => {
    const i = show ? of.findIndex((s) => s.file === show) : -1;
    if (i < 0) return;
    open = true;
    built = Math.max(built, i + 1);
    tick().then(() => box?.querySelector(`[data-file="${CSS.escape(show)}"]`)?.scrollIntoView({ block: "center", behavior: "smooth" }));
  });

  async function restore(s: Shelved) {
    const i = of.indexOf(s);
    all = all.filter((x) => x !== s); // gone at once; a failure brings the row back
    tick().then(() => (box?.querySelectorAll<HTMLElement>(".gone button")[Math.min(i, of.length - 1)] ?? box?.querySelector<HTMLElement>(".more"))?.focus());
    try { await invoke("shelf_restore", { file: s.file }); last = last.filter((x) => x.file !== s.file); await onback(s); } catch (e) { onerror(e); load(); }
  }
  const day = (ms: number) => fmtDate(new Date(ms), { day: "numeric", month: "short", year: "numeric" });
  const about = (s: Shelved) => [!kind && s.kind, s.at && `${kind ? "P" : "p"}ut away ${day(s.at)}`].filter(Boolean).join(", ");
</script>

{#if of.length}
  <section class="away" bind:this={box} in:fade={{ duration: 160 }}>
    <button class="more pane bare words" aria-expanded={open} onclick={() => (open = !open)}>
      <svg class:shut={!open} viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4l4-4" /></svg>{of.length} put away
    </button>
    {#if open}
      <div class="card old" data-tell="What you put away; Restore brings one back.">
        {#each of.slice(0, built) as s (s.file)}
          <div class="gone" class:here={s.file === show} data-file={s.file}>
            <span class="what"><Marked text={s.title} {words} />{#if about(s)}<small>{about(s)}</small>{/if}</span>
            <button class="btn sm" aria-label="Restore {s.title}" onclick={() => restore(s)}>Restore</button>
          </div>
        {/each}
        {#if of.length > built}<span class="next" use:grow={() => (built += STEP)}></span>{/if}
      </div>
    {/if}
  </section>
{/if}

<style>
  .away { margin-top: 12px; }
  .more { display: flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 14px 0 0; border-radius: 999px; font-size: 13.5px; font-weight: 600; color: var(--ink-soft); }
  .more svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  .more svg:not(.shut) { transform: rotate(180deg); }
  .old { padding: 6px 20px; margin-top: 4px; }
  .gone { display: flex; align-items: center; gap: 12px; min-height: 52px; }
  .here { margin: 0 -10px; padding: 0 10px; border-radius: 12px; background: var(--accent-tint); }
  .what { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .what small { display: block; font-size: 12.5px; color: var(--ink-soft); }
  .next { display: block; height: 1px; }
  @media (max-width: 720px) { .more { min-height: 44px; } .old { padding: 4px 14px; } }
</style>
