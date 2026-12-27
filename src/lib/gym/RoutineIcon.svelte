<script lang="ts">
  // A black and white mark per routine, read from its name: push two chevrons up, pull two chevrons
  // down, legs two standing legs, anything else a dot; a trailing A or B goes in the corner.
  let { name }: { name: string } = $props();
  const n = $derived(name.toLowerCase());
  const kind = $derived(n.includes("push") ? "push" : n.includes("pull") ? "pull" : n.includes("leg") ? "legs" : "");
  const letter = $derived(/\s([a-z])$/i.exec(name.trim())?.[1].toUpperCase() ?? "");
</script>

<span class="ic" aria-hidden="true">
  <svg viewBox="0 0 24 24">
    {#if kind === "push"}<path d="M6 12.5l6-6 6 6M6 18.5l6-6 6 6" />
    {:else if kind === "pull"}<path d="M6 5.5l6 6 6-6M6 11.5l6 6 6-6" />
    {:else if kind === "legs"}<path d="M8 4h8M9 4v15.5H6M15 4v15.5h3" />
    {:else}<circle cx="12" cy="12" r="3" />{/if}
  </svg>
  {#if letter}<b>{letter}</b>{/if}
</span>

<style>
  .ic { position: relative; flex: none; width: 34px; height: 34px; border-radius: 50%; display: grid; place-items: center;
    border: 1.5px solid var(--ink); color: var(--ink); }
  svg { width: 20px; fill: none; stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  b { position: absolute; right: -5px; bottom: -4px; min-width: 15px; height: 15px; padding: 0 3px; border-radius: 999px;
    background: var(--ink); color: var(--card); font-size: 10px; line-height: 15px; text-align: center; font-weight: 700; }
</style>
