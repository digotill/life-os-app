<!-- New photos on their way into Photos: from Google's files in Downloads, from the phone's Camera Roll, and what waited on the page Review.
     One line with one button. It says how far it is, and what stops it. Nothing to say: no line. -->
<script lang="ts">
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { bytes } from "./lib-logic";
  import { brokenSays, cloudSays, goingSays, movingSays, rollSays, waitSays, zipsSays } from "./review-logic";
  import { add, review, start, stop } from "./review.svelte";

  const s = $derived(review.now);
  const busy = $derived(!!s && (s.going || s.moving));
  /** Photos of the phone lie there, and nobody said yet that they come in by themselves. Asked once: AddMenu has the switch too. */
  let said = $state(localStorage.getItem("lifeos.photos.phone") === "no");
  const phone = $derived(!!s?.roll && !prefs.phonePhotos && !said);
  const no = () => { said = true; localStorage.setItem("lifeos.photos.phone", "no"); };
  async function yes() { try { await setPref("phonePhotos", true); await start(); } catch (e) { review.problem = String(e); } }
  const broken = $derived(brokenSays(s?.broken ?? []));
  const more = $derived(!!s?.zips);
  const far = $derived(!s ? 0 : s.moving ? (s.to_move ? s.moved / s.to_move : 0) : s.all ? s.done / s.all : 0);
</script>

{#if s && (busy || s.why || more || s.waiting || phone || broken || review.problem)}
  <div class="ready">
    <div class="txt">
      {#if review.problem}<p role="alert">{review.problem}</p>
      {:else if s.moving}<p role="status">{movingSays(s)} You can go on with other things.</p>
      {:else if s.going}<p role="status">{goingSays(s)}</p>
      {:else if s.why}<p role="alert">{s.why}</p>
      {:else}
        {#if s.waiting}<p><b>{waitSays(s.waiting)}</b> Each goes into the month it was taken in.</p>{/if}
        {#if s.stayed}<p class="soft" role="alert">Some stayed. {s.stayed}.</p>{/if}
        {#if s.zips}<p><b>{zipsSays(s)}</b> {bytes(s.bytes)}. What you have already is left out.</p>{/if}
        {#if phone}<p><b>{rollSays(s)}</b> Let them in, and new ones come by themselves. What you have or deleted stays out. {cloudSays(s)}</p>{/if}
      {/if}
      {#if broken}<p class="soft">{broken}</p>{/if}
      <!-- A bar of its own, so that nothing but its scale moves. -->
      {#if busy}<span class="far" role="progressbar" aria-label="How far it is" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.floor(far * 100)}><i style:transform="scaleX({far})"></i></span>{/if}
    </div>
    {#if busy}<button class="btn sm" onclick={stop}>Stop</button>
    {:else if s.why || more || (review.problem && !s.waiting)}<button class="btn pri sm" onclick={start}>{s.why || review.problem ? "Go on" : `Add ${s.zips === 1 ? "it" : "them"} to Photos`}</button>
    {:else if s.waiting}<button class="btn pri sm" onclick={add}>Add {s.waiting === 1 ? "it" : "them"} to Photos</button>
    {:else if phone}<button class="btn sm" onclick={no}>No</button><button class="btn pri sm" onclick={yes}>Let them in</button>
    {/if}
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
