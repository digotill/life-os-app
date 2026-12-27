<!-- What lies in Downloads from Google and in the old Camera Roll: one line with one button, in Photos and on top of the review. It says how far the reading is,
     and what stops it. Nothing to say: no line. -->
<script lang="ts">
  import { bytes } from "./lib-logic";
  import { brokenSays, cloudSays, goingSays, rollSays, zipsSays } from "./review-logic";
  import { review, start, stop } from "./review.svelte";

  const s = $derived(review.now);
  /** All of it is in the cloud: that is said here once, later only on the page Review. */
  const cloud = $derived(!!s && !!s.cloud && !s.roll && s.roll_new);
  const broken = $derived(brokenSays(s?.broken ?? []));
</script>

{#if s && (s.going || s.why || s.zips || s.roll || cloud || broken || review.problem)}
  <div class="ready" data-tell="Photos from Google or the old Camera Roll, ready to look at.">
    <div class="txt">
      {#if review.problem}<p role="alert">{review.problem}</p>
      {:else if s.going}<p role="status">{goingSays(s)}</p>
      {:else if s.why}<p role="alert">{s.why}</p>
      {:else}
        {#if s.zips}<p><b>{zipsSays(s)}</b> {bytes(s.bytes)}. The photos wait on this computer until you keep them.</p>{/if}
        {#if s.roll}<p><b>{rollSays(s)}</b> What is in Photos or in the bin already is left out. The originals stay where they are.</p>{/if}
        {#if cloud || (s.roll && s.cloud)}<p class="soft">{cloudSays(s)}</p>{/if}
      {/if}
      {#if broken}<p class="soft">{broken}</p>{/if}
      <!-- A bar of its own, so that nothing but its scale moves. -->
      {#if s.going}<span class="far" role="progressbar" aria-label="How far it is" aria-valuemin="0" aria-valuemax="100" aria-valuenow={s.all ? Math.floor((s.done * 100) / s.all) : 0}><i style:transform="scaleX({s.all ? s.done / s.all : 0})"></i></span>{/if}
    </div>
    {#if s.going}<button class="btn sm" onclick={stop}>Stop</button>
    {:else if s.why || s.zips || s.roll || review.problem}<button class="btn pri sm" onclick={start}>{s.why || review.problem ? "Go on" : `Get ${s.zips + s.roll === 1 ? "it" : "them"} ready`}</button>{/if}
  </div>
{/if}

<style>
  .ready { display: flex; align-items: center; gap: 16px; min-height: 66px; padding: 10px 16px 10px 20px; margin-bottom: 14px; border-radius: 18px; color: var(--ink-soft); background: var(--glass-gold); font-size: 15.5px; font-variant-numeric: tabular-nums; }
  .txt { flex: 1; min-width: 0; display: grid; gap: 6px; }
  p { margin: 0; text-wrap: pretty; overflow-wrap: anywhere; }
  b { color: var(--ink); }
  .soft { font-size: 14px; }
  .far { display: block; height: 6px; border-radius: 999px; overflow: hidden; background: color-mix(in srgb, var(--accent) 22%, transparent); }
  .far i { display: block; height: 100%; background: var(--accent); transform-origin: 0 50%; transition: transform 400ms var(--ease-out); }
  .btn { flex: none; min-height: 36px; padding: 4px 16px; font-size: 14px; }
  @media (max-width: 720px) { .ready { flex-wrap: wrap; padding: 12px 14px; font-size: 14.5px; } .txt { flex-basis: 100%; } .btn { min-height: 44px; } }
</style>
