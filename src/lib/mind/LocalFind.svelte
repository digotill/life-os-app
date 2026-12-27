<!-- What Jarvis shows with no internet: the lines of the user's own files that answer the question (ask.rs). -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { goto } from "$app/navigation";
  import { AREAS } from "$lib/nav";
  import { prefs } from "$lib/prefs.svelte";
  import { isOff } from "$lib/prefs-logic";
  import { fmtDate } from "$lib/fmt";
  import { parse } from "$lib/plan-logic";
  import { hrefOf, inBox, markOf, type Passage } from "$lib/mind/ask-logic";
  import { cursorAt, findOnPage } from "$lib/shell/find";

  let { question }: { question: string } = $props();
  let hits = $state<Passage[] | null>(null); // null until answered

  $effect(() => {
    const q = question;
    hits = null;
    invoke<Passage[]>("ask_notes", { question: q })
      .then((r) => { if (q === question) hits = r.filter((h) => !isOff(AREAS, prefs.hidden, h.route)); })
      .catch(() => { if (q === question) hits = []; });
  });

  // The mark waits until the page has taken `?note=` out of its address, which clears marks.
  const show = (h: Passage) => goto(hrefOf(h)).then(() => setTimeout(() => { findOnPage(markOf(h)); if (inBox(h)) cursorAt(h.parts.map((p) => p[0]).join("")); }, 300));
  const day = (d: string) => fmtDate(parse(d), { day: "numeric", month: "long", year: "numeric" });
  /** A date written in the line, as a person says it. */
  const plain = (t: string) => t.replace(/\b\d{4}-\d\d-\d\d\b/g, (d) => fmtDate(parse(d), { day: "numeric", month: "short", year: "numeric" }));
</script>

{#if hits}
  {#if hits.length}
    <ul class="card more" data-tell="Lines from your own pages that may help." aria-label="Lines from your files">
      {#each hits as h (h.file + h.line + h.parts[0]?.[0])}
        <li><button onclick={() => show(h)}>
          <span class="from">
            <b>{h.source}</b>{#if h.title}<span>{h.title}</span>{/if}
            {#if h.date}<span>{h.edited ? `changed ${day(h.date)}` : day(h.date)}</span>{/if}
            {#if h.done !== null}<span>{h.done ? "done" : "not done"}</span>{/if}
          </span>
          <span class="text">{#each h.parts as [t, hit]}{#if hit}<mark>{plain(t)}</mark>{:else}{plain(t)}{/if}{/each}</span>
        </button></li>
      {/each}
    </ul>
  {:else}
    <p class="none">Nothing in your files matches. Try a name, or one word that is in the note.</p>
  {/if}
{/if}

<style>
  .more { list-style: none; margin: 0; padding: 8px; }
  .more button { width: 100%; display: grid; gap: 1px; padding: 10px 14px; border-radius: 14px; text-align: left; transition: background-color 120ms var(--ease-out); }
  .from { display: flex; flex-wrap: wrap; gap: 2px 14px; font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .from b { color: var(--accent); }
  .text { font-size: 17px; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  mark { background: color-mix(in oklab, var(--accent) 18%, transparent); color: inherit; border-radius: 5px; padding: 0 3px; margin: 0 -3px; }
  .none { margin: 0; font-size: 17px; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .more button:hover { background: var(--hover); } }
</style>
