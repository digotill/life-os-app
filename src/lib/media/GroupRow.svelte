<!-- Under a large photo that is one of several of the same moment: all of them in a row, the one that shows with a ring. The pictures come once
     the large one stands (`ready`): the opening has the computer for itself. -->
<script lang="ts">
  let { shots, at, ready, onpick }: { shots: { path: string; src: string; name: string }[]; at: number; ready: boolean; onpick: (n: number) => void } = $props();
  let row = $state<HTMLElement>();
  /** The one that shows stands in the middle of a row that is longer than the window. */
  $effect(() => {
    const b = ready && row?.children[at] as HTMLElement | false | undefined;
    if (b && row!.scrollWidth > row!.clientWidth) row!.scrollTo({ left: b.offsetLeft - (row!.clientWidth - b.offsetWidth) / 2, behavior: "smooth" });
  });
</script>

<div class="group" role="group" aria-label="{shots.length} photos of this moment">
  <span class="n">{at + 1} of {shots.length}</span>
  <div class="row nobar" data-nohold bind:this={row}>
    {#each shots as s, n (s.path)}
      <button class:on={n === at} aria-pressed={n === at} aria-label="Photo {n + 1} of {shots.length}, {s.name}" onclick={() => onpick(n)}>{#if ready && s.src}<img src={s.src} alt="" draggable="false" decoding="async" />{/if}</button>
    {/each}
  </div>
</div>

<style>
  .group { position: absolute; z-index: 2; left: 0; right: 0; bottom: var(--group-at, 16px); display: grid; justify-items: center; gap: 5px; pointer-events: none; }
  .n { font-size: 13px; font-variant-numeric: tabular-nums; color: rgb(255 255 255 / 0.75); }
  .row { position: relative; display: flex; gap: 8px; max-width: min(720px, calc(100% - 24px)); padding: 3px; overflow-x: auto; pointer-events: auto; }
  button { position: relative; flex: none; width: 48px; height: 48px; padding: 0; border-radius: 12px; background: rgb(255 255 255 / 0.12); opacity: 0.6; transition: opacity 150ms var(--ease-out), transform 150ms var(--ease-out); }
  button.on { opacity: 1; box-shadow: 0 0 0 2px #fff; }
  button:active { transform: scale(0.94); }
  @media (hover: hover) and (pointer: fine) { button:hover { opacity: 1; } }
  img { width: 100%; height: 100%; object-fit: cover; border-radius: inherit; }
</style>
