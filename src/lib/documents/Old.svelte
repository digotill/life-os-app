<!-- The days from papers.md, from before there were documents here. Due soon, the bell, the calendar and the pill read them, so here
     is the way to end them. They show without the PIN, as they do in those places. `ontake` puts a photo in and gives true when it is in. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { nearDates } from "$lib/near";
  import type { Near } from "$lib/near-logic";
  import Problem from "$lib/ui/Problem.svelte";
  import { offer } from "$lib/undo.svelte";
  import { endsSays, near } from "./logic";

  let { today, ontake }: { today: string; ontake?: (n: Near) => Promise<boolean> } = $props();
  let all = $state.raw<Near[]>([]), problem = $state(""), busy = $state(false);
  const load = () => nearDates().then((d) => { all = d; }, (e) => { problem = String(e); });
  load();

  async function out(n: Near, say: boolean) {
    const key = await invoke<string>("near_remove", { name: n.name, date: n.date });
    all = all.filter((x) => x !== n);
    if (say) offer(key, n.name);
  }
  async function run(what: () => Promise<unknown>) {
    if (busy) return;
    busy = true; problem = "";
    try { await what(); } catch (e) { problem = String(e); }
    busy = false;
  }
</script>

<svelte:window onfocus={() => { if (!busy) load(); }} />

<Problem text={problem} />
{#if all.length}
  <section class="card rise" style="--d: 110ms" aria-label="Days without a photo">
    <h2>Days without a photo</h2>
    <p>{ontake ? "Life OS reminds you of these. Add a photo, and the day goes with it." : "Life OS reminds you of these."}</p>
    <ul>
      {#each all as n (`${n.name} ${n.date}`)}
        <li>
          <b>{n.name}</b><span class:near={near({ from: n.from, ends: n.date }, today)}>{endsSays(n.date, today)}</span>
          {#if ontake}<button class="btn sm" disabled={busy} aria-label={`Add a photo of ${n.name}`} onclick={() => run(async () => { if (await ontake(n)) await out(n, false); })}>Add a photo</button>{/if}
          <button class="btn sm" disabled={busy} aria-label={`Delete ${n.name}`} onclick={() => run(() => out(n, true))}>Delete</button>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  section { margin-top: 18px; padding: 18px 20px 10px; }
  h2 { margin: 0 0 2px; font-size: 17px; font-weight: 700; letter-spacing: normal; text-transform: none; color: var(--ink); }
  p { margin: 0; font-size: 14.5px; color: var(--ink-soft); }
  ul { margin: 8px 0 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 10px; min-height: 46px; border-top: 1px solid var(--card-line); font-size: 15px; }
  b { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
  span { flex: none; margin-right: 4px; font-size: 14px; color: var(--ink-soft); }
  span.near { font-weight: 600; color: var(--accent); }
  @media (max-width: 720px) { .btn { min-height: 44px; } li { flex-wrap: wrap; padding: 8px 0; } b { flex: 1 1 60%; } }
</style>
