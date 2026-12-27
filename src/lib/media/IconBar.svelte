<!-- The buttons of a big view: an icon each, its name is for a screen reader. -->
<script module lang="ts">
  const ICONS = {
    star: "M12 3.6l2.6 5.4 5.8.8-4.2 4.1 1 5.9-5.2-2.8-5.2 2.8 1-5.9-4.2-4.1 5.8-.8z",
    share: "M12 15.5V3.5M7.5 8L12 3.5 16.5 8M5 13v4.5A2.5 2.5 0 0 0 7.5 20h9a2.5 2.5 0 0 0 2.5-2.5V13",
    edit: "M4.2 19.8l1-4.6L16.4 4a2.2 2.2 0 0 1 3.1 0l.5.5a2.2 2.2 0 0 1 0 3.1L8.8 18.8zM14 6.4l3.6 3.6",
    bin: "M4.5 6.5h15M9.2 6.3V4.2h5.6v2.1M6.4 6.7l.8 11.2a2 2 0 0 0 2 1.9h5.6a2 2 0 0 0 2-1.9l.8-11.2M10.2 10.6v5.2M13.8 10.6v5.2",
    keep: "M4.8 12.6l4.8 4.8L19.2 7",
    show: "M2.6 12C5 7.8 8.1 5.8 12 5.8s7 2 9.4 6.2c-2.4 4.2-5.5 6.2-9.4 6.2S5 16.2 2.6 12zM12 9.2a2.8 2.8 0 1 1 0 5.6 2.8 2.8 0 0 1 0-5.6z",
    live: "M12 9.6a2.4 2.4 0 1 1 0 4.8 2.4 2.4 0 0 1 0-4.8zM12 6.2a5.8 5.8 0 1 1 0 11.6 5.8 5.8 0 0 1 0-11.6zM12 2.8v.01M16.6 4v.01M20 7.4v.01M21.2 12v.01M20 16.6v.01M16.6 20v.01M12 21.2v.01M7.4 20v.01M4 16.6v.01M2.8 12v.01M4 7.4v.01M7.4 4v.01",
    close: "M6 6l12 12M18 6L6 18",
  };
  export type Tool = { icon: keyof typeof ICONS; name: string; run: () => unknown; /** a star that is given */ on?: boolean; /** pressed once, and waits for the second press */ armed?: boolean };
</script>

<script lang="ts">
  let { tools }: { tools: Tool[] } = $props();
</script>

<div class="tools">
  {#each tools as t (t.icon)}
    <button class:on={t.on} class:armed={t.armed} aria-label={t.name} aria-pressed={t.on} onclick={t.run}><svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS[t.icon]} /></svg></button>
  {/each}
</div>

<style>
  .tools { display: flex; align-items: center; gap: 4px; }
  button { display: grid; place-items: center; width: 44px; height: 44px; padding: 0; border-radius: 50%; color: var(--ink); transition: background-color 130ms var(--ease-out), transform 130ms var(--ease-out); }
  button:hover { background: rgb(255 255 255 / 0.14); }
  button:active { transform: scale(0.92); }
  svg { width: 22px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .on { color: var(--gold, var(--accent)); }
  .on svg { fill: currentColor; }
  .armed, .armed:hover { color: var(--accent-ink); background: var(--accent); }
</style>
