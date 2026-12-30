<!-- The sessions in focus.md, the newest first: one that is wrong gets other minutes or words, or goes. -->
<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { near } from "$lib/media/near";
  import { editFocus, removeFocus } from "$lib/plan";
  import type { Session } from "$lib/plan-logic";
  import { takeFocus } from "$lib/run";
  import { offerBack } from "$lib/undo.svelte";
  import { invoke } from "@tauri-apps/api/core";

  let { list, today, onchange }: { list: Session[]; today: string; onchange: () => Promise<unknown> } = $props();
  const id = (s: Session) => `${s.date} ${s.time}`;
  // A row keeps its name when others come and go: the one that is being changed must not be built anew.
  const rows = $derived.by(() => {
    const n: Record<string, number> = {};
    return list.map((s) => ({ s, key: `${id(s)} ${(n[id(s)] = (n[id(s)] ?? 0) + 1)}` })).sort((a, b) => b.key.localeCompare(a.key));
  });
  let shown = $state(30), problem = $state("");
  let open = $state(""), minutes = $state(""), what = $state(""); // the session that is being changed
  const day = (d: string) => (d === today ? "Today" : fmtDate(new Date(`${d}T12:00`), { weekday: "short", day: "numeric", month: "short", ...(d.slice(0, 4) !== today.slice(0, 4) && { year: "numeric" }) }));

  function start(s: Session, key: string) { problem = ""; open = key; minutes = String(s.minutes); what = s.what; }
  async function run(go: () => Promise<unknown>) {
    problem = "";
    try { await go(); return true; } catch (e) { problem = String(e); return false; } finally { await onchange(); }
  }
  async function save(s: Session, key: string) {
    if (open !== key) return;
    const m = Number(minutes), w = what.trim().replace(/\s+/g, " ");
    if (!Number.isInteger(m) || m < 1 || m > 1440) return void (problem = "Type the minutes, from 1 to 1440."); // the form stays with what was typed
    if ((m === s.minutes && w === s.what) || (await run(() => editFocus({ ...s, minutes: m, what: w })))) { if (open === key) open = ""; } // another one may be open by now
  }
  const drop = (s: Session) => run(async () => { const kept = await removeFocus(s); offerBack("Deleted", `${s.minutes} minutes`, async () => { await invoke("bin_restore", { kept }); await onchange(); }); });
</script>

<section class="card past" aria-label="Your sessions">
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  <ul>
    {#each rows.slice(0, shown) as { s, key } (key)}
      <li>
        <span class="when">{day(s.date)}, {s.time}</span>
        {#if open === key}
          <form onsubmit={(e) => { e.preventDefault(); void save(s, key); }} onfocusout={(e) => { if (!e.currentTarget.contains(e.relatedTarget as Node | null)) void save(s, key); }}>
            <input class="field n" bind:value={minutes} inputmode="numeric" maxlength="4" aria-label="Minutes" autocomplete="off" use:takeFocus onkeydown={(e) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); open = problem = ""; } }} />
            <input class="field" bind:value={what} placeholder="What it was for" aria-label="What it was for" maxlength="200" autocomplete="off" onkeydown={(e) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); open = problem = ""; } }} />
            <button class="btn sm">Save</button>
          </form>
        {:else}
          <b>{s.minutes} min</b><span class="what">{s.what}</span>
          <button class="t" aria-label="Change the session of {day(s.date)}, {s.time}" onclick={() => start(s, key)}>Change</button>
          <button class="t" aria-label="Delete the session of {day(s.date)}, {s.time}" onclick={() => drop(s)}>Delete</button>
        {/if}
      </li>
    {/each}
    {#if rows.length > shown}{#key shown}<li class="more" use:near={() => (shown += 60)}></li>{/key}{/if}
  </ul>
</section>

<style>
  .past { margin-top: 18px; padding: 10px 22px; }
  .problem { margin: 6px 0; color: var(--accent); }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; gap: 14px; min-height: 48px; }
  li + li { border-top: 1px solid var(--card-line); }
  .more { min-height: 1px; border: 0; }
  .when { flex: none; width: 196px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  b { flex: none; width: 68px; font-variant-numeric: tabular-nums; }
  .what { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  form { flex: 1; min-width: 0; display: flex; align-items: center; gap: 8px; }
  form input { flex: 1; min-width: 0; }
  form .n { flex: 0 0 72px; }
  .t { min-height: 32px; padding: 0 10px; border-radius: 999px; font-size: 14px; font-weight: 600; color: var(--ink-faint); opacity: 0; transition: opacity 150ms var(--ease-out); }
  li:hover .t, li:focus-within .t { opacity: 1; }
  .t:hover { background: var(--hover); color: var(--ink); }
  @media (max-width: 720px) {
    .past { padding: 6px 14px; }
    li { flex-wrap: wrap; gap: 4px 10px; padding: 8px 0; }
    .when { width: 100%; }
    form { flex-basis: 100%; }
    .t { opacity: 1; min-height: 44px; }
  }
</style>
