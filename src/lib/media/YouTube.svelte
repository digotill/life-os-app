<!-- The videos that download by a link: the one that runs, those that wait, and those that failed. The link itself is given in AddLink.svelte. -->
<script lang="ts">
  import { yt } from "./yt.svelte";

  const st = $derived(yt.st);
  const short = (l: string) => l.replace(/^https?:\/\/(www\.)?/, "");
</script>

{#if yt.problem}<p class="problem" role="alert">{yt.problem}</p>{/if}
{#each st.failed as [l, m] (l)}
  <div class="failed">
    <p class="problem" role="alert">{short(l)}: {m}</p>
    <button class="btn sm" onclick={() => yt.start(l)}>Try again</button>
    <button class="x" aria-label="Close: {short(l)}" onclick={() => yt.forget(l)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 4.5l7 7M11.5 4.5l-7 7" /></svg></button>
  </div>
{/each}

{#if st.busy}
  <div class="card job" role="status">
    <span class="name">{st.title || short(st.current) || "Starting"}</span>
    <progress max="100" value={st.pct} aria-label="Download progress"></progress>
    <span class="meta">{Math.floor(st.pct)}%{st.speed ? ` · ${st.speed}` : ""}{st.eta ? ` · ${st.eta} left` : ""}</span>
    <button class="btn sm" onclick={() => yt.cancel()}>Cancel</button>
  </div>
  {#if st.queued.length}
    <ul class="card queue" aria-label="Waiting">
      {#each st.queued as l (l)}<li>Waiting: {short(l)}</li>{/each}
    </ul>
  {/if}
{/if}

<style>
  /* It sits in the shelf's heading line and takes lines of its own under it. */
  .job, .queue, .problem, .failed { flex: 1 1 100%; order: 3; }
  .job { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; padding: 10px 16px; }
  .job .name { flex: 0 1 auto; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .job:has(progress) .name { max-width: 40%; }
  .job progress { flex: 1; min-width: 80px; accent-color: var(--accent); }
  .meta { font-size: 13px; color: var(--ink-soft); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .queue { list-style: none; margin: 0; padding: 8px 16px; display: grid; gap: 2px; font-size: 12px; color: var(--ink-faint); }
  .queue li { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .failed { display: flex; align-items: center; gap: 8px; }
  .failed .problem { flex: 0 1 auto; min-width: 0; overflow-wrap: anywhere; }
  .x { flex: none; display: grid; place-items: center; width: 32px; height: 32px; border-radius: 50%; color: var(--ink-soft); }
  .x:hover { background: var(--hover); }
  .x svg { width: 13px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  @media (max-width: 720px) { .x { width: 44px; height: 44px; } }
  .problem { margin: 0; font-size: 13px; color: var(--accent); }
</style>
