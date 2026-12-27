<!-- "Continue where you stopped" on Media > Home: a wide picture for each title, whatever its kind. The one under the mouse stands on top. -->
<script module lang="ts">
  export type Going = { id: string; name: string; kind: string; /** Film, Series, Game */ word: string; scene: "watch" | "read" | "games"; note: string; ratio: number; /** a picture of its own */ art?: string; tall?: string };
</script>

<script lang="ts">
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import Cover from "./Cover.svelte";
  import { posterOf, wideOf } from "./covers.svelte";

  let { items, at, wait = 5, onlook, onopen }: { items: Going[] | undefined; /** the one on top */ at: string; wait?: number; onlook: (id: string) => void; onopen: (g: Going) => void } = $props();
  let timer: ReturnType<typeof setTimeout> | undefined;
  const look = (id: string, ms: number) => { clearTimeout(timer); timer = setTimeout(() => onlook(id), ms); };
  $effect(() => () => clearTimeout(timer));
  let broken = $state<Record<string, true>>({});
  const picOf = (g: Going) => [wideOf(g.name), g.art, posterOf(g.name) || g.tall].find((p) => p && !broken[p]);
</script>

<section class="card go rise" data-tell="What you began; press one for its page." aria-label="Continue where you stopped" aria-busy={!items}>
  <h2 class="media-h">Continue where you stopped</h2>
  <div class="all nobar">
    {#if items}
      {#each items as g (g.id)}
        {@const pic = picOf(g)}
        <button class:at={g.id === at} aria-label="{g.name}, {g.word}, {g.note}" onpointerenter={(e) => e.pointerType === "mouse" && look(g.id, 160)} onpointerleave={() => clearTimeout(timer)} onfocus={(e) => e.currentTarget.matches(":focus-visible") && look(g.id, 160)} onclick={() => onopen(g)}>
          <span class="shot">
            {#if pic}<img src={pic} alt="" decoding="async" draggable="false" onerror={() => (broken[pic] = true)} />{:else}<Cover title={g.name} kind={g.kind} w={78} />{/if}
            <span class="kind"><TabIcon of="/media/{g.scene}" />{g.word}</span>
            {#if g.ratio >= 0}<span class="bar"><i style:transform="scaleX({Math.min(1, g.ratio)})"></i></span>{/if}
          </span>
          <span class="name">{g.name}</span><span class="sub">{g.note}</span>
        </button>
      {/each}
    {:else}{#each { length: wait } as _}<span class="hold" aria-hidden="true"><span class="skel"></span><i></i></span>{/each}{/if}
  </div>
</section>

<style>
  .go { --in: 20px; margin-bottom: 16px; padding: 18px var(--in) 20px; }
  h2 { display: flex; align-items: center; min-height: 36px; margin-bottom: 10px; }
  .all { display: grid; grid-template-columns: repeat(5, minmax(170px, 1fr)); gap: 16px; margin: -8px calc(-1 * var(--in)); padding: 8px var(--in); overflow: auto hidden; scroll-snap-type: x proximity; scroll-padding: var(--in); }
  button { display: block; min-width: 0; padding: 0; text-align: left; border-radius: 14px; scroll-snap-align: start; }
  .shot { position: relative; display: grid; place-items: center; aspect-ratio: 16 / 8.4; border-radius: 14px; overflow: hidden; background: var(--hover); transition: transform 200ms var(--ease-out); }
  .at .shot { box-shadow: 0 0 0 3px var(--card), 0 0 0 5.5px var(--accent); }
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; object-position: 50% 30%; }
  .shot > :global(.cover) { width: auto; height: 84%; }
  .kind { position: absolute; left: 9px; top: 9px; display: flex; align-items: center; gap: 6px; padding: 3px 11px 3px 8px; border-radius: 99px; font-size: 13px; font-weight: 700; color: var(--ink); background: var(--glass-solid); --ic: 16px; }
  .bar { position: absolute; left: 10px; right: 10px; bottom: 10px; height: 5px; border-radius: 9px; overflow: hidden; background: rgb(255 255 255 / 0.4); box-shadow: 0 0 6px rgb(0 0 0 / 0.35); }
  .bar i { display: block; height: 100%; border-radius: inherit; background: #fff; transform-origin: left; }
  .name { display: block; margin-top: 7px; font-size: 16px; font-weight: 700; line-height: 1.4; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sub { display: block; min-height: calc(2 * 1.35em); font-size: 14px; line-height: 1.35; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .hold .skel { display: block; aspect-ratio: 16 / 8.4; border-radius: 14px; }
  .hold i { display: block; height: calc(7px + 16px * 1.4 + 14px * 2.7); }
  @media (hover: hover) and (pointer: fine) { button:hover .shot { transform: translateY(-4px); } }
  button:active .shot { transform: scale(0.98); }
  @media (max-width: 720px) { .go { --in: 14px; margin-bottom: 12px; padding-block: 14px 16px; } .all { grid-template-columns: none; grid-auto-flow: column; grid-auto-columns: 230px; gap: 12px; } .at .shot { box-shadow: none; } }
</style>
