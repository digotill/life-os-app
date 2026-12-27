<!-- A palette in miniature, drawn with its own tokens in the current light or dark. -->
<script lang="ts">
  import { scale } from "svelte/transition";

  let { id, label, dark, on, onpick }: { id: string; label: string; dark: boolean; on: boolean; onpick: (e: MouseEvent) => void } = $props();
</script>

<button class="tc" class:on aria-pressed={on} onclick={onpick}>
  <span class="frame">
    <span class="pv" data-palette={id} data-scheme={dark ? "dark" : "light"} aria-hidden="true">
      <span class="side">
        <i class="logo"></i>
        <i class="nav on"></i>
        <i class="nav"></i>
        <i class="nav"></i>
      </span>
      <span class="body">
        <span class="title">Good <em>day</em></span>
        <span class="tiles">
          <span class="tile fill"><b>8</b><i></i></span>
          <span class="tile"><b>3</b><i class="gold"></i></span>
        </span>
        <span class="lines"><i></i><i class="short"></i></span>
      </span>
    </span>
    {#if on}
      <span class="check" transition:scale={{ start: 0.5, duration: 200 }}>
        <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 6.4l2.3 2.3 4.7-5" /></svg>
      </span>
    {/if}
  </span>
  <span class="name">{label}</span>
</button>

<style>
  .tc { display: grid; gap: 8px; text-align: left; border-radius: 14px; min-width: 0; }
  .tc:focus-visible { outline-offset: 4px; }
  .frame {
    position: relative;
    display: block;
    aspect-ratio: 16 / 11;
    border-radius: 12px;
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--card-line), 0 2px 10px color-mix(in srgb, var(--shade) 8%, transparent);
    transition: transform 220ms var(--ease-out), box-shadow 200ms var(--ease-out);
  }
  .tc.on .frame { box-shadow: 0 0 0 2px var(--card), 0 0 0 4px var(--accent), 0 6px 16px color-mix(in srgb, var(--accent) 22%, transparent); }
  @media (hover: hover) and (pointer: fine) {
    .tc:hover .frame { transform: translateY(-2px); }
  }
  .tc:active .frame { transform: scale(0.97); }
  .name { font-size: 13px; font-weight: 600; line-height: 1.2; color: var(--ink-soft); transition: color 150ms var(--ease-out); }
  .tc.on .name { color: var(--ink); }

  .pv { position: absolute; inset: 0; display: flex; flex-direction: column; background: var(--bg); color: var(--ink); }
  /* The floating top bar */
  .side {
    display: flex; align-items: center; gap: 5px;
    margin: 6px 6px 0; padding: 4px 6px;
    border-radius: 999px;
    background: var(--card);
    box-shadow: 0 0 0 1px var(--card-line);
  }
  .logo { width: 9px; height: 9px; margin-right: 3px; border-radius: 999px; background: linear-gradient(145deg, var(--accent), var(--accent-deep)); }
  .nav { width: 14px; height: 4px; border-radius: 2px; background: color-mix(in srgb, var(--ink) 16%, transparent); }
  .nav.on { width: 18px; height: 7px; border-radius: 4px; background: var(--accent); }
  .body { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 6px; padding: 9px 9px 8px; }
  .title { font-size: 12px; font-weight: 700; letter-spacing: -0.02em; line-height: 1; white-space: nowrap; }
  .title em { font-family: var(--serif); font-size-adjust: none; font-style: italic; font-weight: 400; font-size: 1.2em; color: var(--accent); }
  .tiles { flex: 1; display: grid; grid-template-columns: 1fr 1fr; gap: 5px; }
  .tile {
    display: flex; flex-direction: column; justify-content: space-between;
    padding: 4px 6px 5px;
    border-radius: 5px;
    background: var(--card);
    box-shadow: 0 0 0 1px var(--card-line);
  }
  .tile b { font-family: var(--serif); font-size-adjust: none; font-weight: 400; font-size: 15px; line-height: 1; }
  .tile i { height: 3px; width: 70%; border-radius: 2px; background: color-mix(in srgb, var(--ink) 20%, transparent); }
  .tile.fill { background: linear-gradient(150deg, var(--fill), var(--fill-2)); color: var(--fill-ink); box-shadow: none; }
  .tile.fill i { background: var(--fill-label); }
  .tile i.gold { width: 45%; background: var(--gold); }
  .lines { display: grid; gap: 4px; }
  .lines i { height: 3px; border-radius: 2px; background: color-mix(in srgb, var(--ink) 13%, transparent); }
  .lines i.short { width: 55%; }

  .check {
    position: absolute; top: 6px; right: 6px;
    width: 20px; height: 20px;
    display: grid; place-items: center;
    border-radius: 50%;
    background: var(--accent);
    color: var(--accent-ink);
    box-shadow: 0 0 0 2px var(--card);
  }
  .check svg { width: 12px; height: 12px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
</style>
