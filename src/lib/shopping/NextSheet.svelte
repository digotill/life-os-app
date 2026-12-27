<!-- "What next?": at most three things of the whole list, the best one first, each with its reason. A press opens the thing. -->
<script lang="ts">
  import { untrack } from "svelte";
  import Sheet from "$lib/mind/Sheet.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Pic from "./Pic.svelte";
  import Said from "./Said.svelte";
  import { priced, type Album, type Thing } from "./shop-logic";
  import { nexts, whatNext, type Next, type Pick } from "./shopping";

  let { key, find, onopen, onclose }: { /** the list and the day: the same ones get the same answer */ key: string; find: (p: Pick) => { t: Thing; role: Album["role"] } | undefined; onopen: (p: Pick) => void; onclose: () => void } = $props();

  let next = $state<Next | null>(null), problem = $state("");
  let turn = 0;
  async function ask(again = false) {
    const mine = ++turn;
    next = null;
    problem = "";
    try { const r = await nexts.ask(key, whatNext, again); if (mine === turn) next = r; } catch (e) { if (mine === turn) problem = String(e); }
  }
  untrack(() => void ask());
  const rows = $derived(next?.picks.map((p) => ({ p, of: find(p) })) ?? []);
</script>

<Sheet label="What next?" {onclose}>
  {#snippet head()}<h2>What next?</h2>{/snippet}
  <div class="all" aria-live="polite" aria-busy={!next && !problem}>
    {#if problem}<Said note={problem} onagain={() => ask(true)} />
    {:else if !next}
      <p class="calm" role="status">Looks at your lists</p>
      <Skeleton id="shopping-next" h={300} />
    {:else}
      {#if rows.length}
        <ol>
          {#each rows as { p, of }, i (p.line)}
            <li>
              <button onclick={() => onopen(p)}>
                <span class="n serif" aria-hidden="true">{i + 1}</span>
                <span class="pic art-host"><Pic name={p.name} photo={of?.t.photo} role={of?.role} /></span>
                <span class="what">
                  <b>{p.name}</b>
                  <span class="in">{[p.album, of && priced(of.t.price)].filter(Boolean).join(", ")}</span>
                  <span class="why">{p.why}</span>
                </span>
              </button>
            </li>
          {/each}
        </ol>
      {:else}<p class="none">Nothing for now. Your lists can wait.</p>{/if}
      {#if next.note}<div class="note"><Said note={next.note} onagain={() => ask(true)} /></div>{/if}
    {/if}
  </div>
  {#snippet foot()}
    {#if next && !next.claude && rows.length}<span class="left">What has a reason stands first, then what is on the list longest.</span>{/if}
    <button class="btn" data-first onclick={onclose}>Close</button>
  {/snippet}
</Sheet>

<style>
  h2 { flex: 1; min-width: 0; margin: 0; font-size: 28px; font-weight: 700; letter-spacing: -0.015em; line-height: 1.2; }
  .all { flex: none; margin-top: 10px; }
  .calm, .none { margin: 0 0 10px; font-size: 15px; color: var(--ink-soft); }
  .none { padding: 14px 0; font-size: 18px; color: var(--ink); }
  ol { list-style: none; margin: 0; padding: 0; }
  li + li { border-top: 1px solid var(--card-line); }
  li button { display: grid; grid-template-columns: 34px 84px minmax(0, 1fr); align-items: center; gap: 14px; width: 100%; padding: 14px 0; text-align: left; transition: transform 160ms var(--ease-out); }
  li button:active { transform: scale(0.99); }
  .n { font-size: 44px; line-height: 1; text-align: center; color: var(--accent); }
  .pic { position: relative; width: 84px; height: 84px; border-radius: 18px; overflow: hidden; background: var(--hover); }
  .what { min-width: 0; display: grid; gap: 2px; overflow-wrap: anywhere; }
  .what b { font-size: 17px; font-weight: 600; line-height: 1.3; }
  .in { font-size: 14.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .why { margin-top: 3px; font-size: 15.5px; line-height: 1.4; }
  .note { padding-top: 14px; border-top: 1px solid var(--card-line); }
  @media (hover: hover) and (pointer: fine) { li button:hover b { color: var(--accent); } }
  @media (max-width: 720px) {
    h2 { font-size: 23px; line-height: 44px; }
    li button { grid-template-columns: 24px 64px minmax(0, 1fr); gap: 12px; }
    .n { font-size: 34px; }
    .pic { width: 64px; height: 64px; border-radius: 14px; }
  }
</style>
