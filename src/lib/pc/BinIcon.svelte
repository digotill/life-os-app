<!-- What kind of thing it is, as a small drawing on the colour that Storage gives the kind. -->
<script lang="ts">
  import { KINDS, type Kind } from "./bin-logic";

  let { kind, px = 44, bare = false }: { kind: Kind; px?: number; /** no ground of its own */ bare?: boolean } = $props();
  const DRAWN: Record<Kind, string> = {
    photos: "M5.6 4.6Q12 4.3 18.4 4.6C19.7 4.7 20.4 5.4 20.5 6.7Q20.7 12 20.5 17.3C20.4 18.6 19.7 19.3 18.4 19.4Q12 19.7 5.6 19.4C4.3 19.3 3.6 18.6 3.5 17.3Q3.3 12 3.5 6.7C3.6 5.4 4.3 4.7 5.6 4.6zM3.8 16.4Q6.2 13.6 8.4 11.7Q11 14 13.2 16.6Q14.8 14.9 16.3 13.9Q18.4 15.4 20.3 17.2M15.6 8.1A1 1 0 1 0 15.7 8.1",
    videos: "M5.6 4.6Q12 4.3 18.4 4.6C19.7 4.7 20.4 5.4 20.5 6.7Q20.7 12 20.5 17.3C20.4 18.6 19.7 19.3 18.4 19.4Q12 19.7 5.6 19.4C4.3 19.3 3.6 18.6 3.5 17.3Q3.3 12 3.5 6.7C3.6 5.4 4.3 4.7 5.6 4.6zM10 8.6Q13 10.1 15.6 12Q13 13.9 10 15.4Q9.8 12 10 8.6z",
    music: "M9 17.4Q9.1 11.4 9 5.9Q13.8 5.2 18.6 4.1Q18.7 9.8 18.6 15.4M9 17.4A2.5 2.3 0 1 1 8.9 16.9M18.6 15.4A2.5 2.3 0 1 1 18.5 14.9M9 9.5Q13.8 8.8 18.6 7.7",
    documents: "M7 3.4Q10.6 3.2 14 3.4Q16.6 5.7 18.9 8.2Q19.1 13 18.9 18.4C18.8 19.8 18 20.6 16.7 20.6Q12 20.8 7.3 20.6C6 20.6 5.2 19.8 5.1 18.4Q4.9 12 5.1 5.6C5.2 4.2 5.8 3.5 7 3.4zM13.9 3.6L13.9 8.3Q16.3 8.5 18.7 8.4M8.5 12.4L15.4 12.4M8.5 16.2L13.4 16.2",
    apps: "M12 3.4Q12.1 8.4 12 13.4M8.3 10Q10.2 11.8 12 13.7Q13.8 11.8 15.7 10M4.3 14.2Q4.2 16.4 4.4 18.2C4.5 19.6 5.3 20.4 6.7 20.4Q12 20.6 17.3 20.4C18.7 20.4 19.5 19.6 19.6 18.2Q19.8 16.4 19.7 14.2",
    folders: "M3.6 7.2C3.6 6 4.3 5.2 5.5 5.2Q7.3 5.1 9.1 5.2Q10.3 6.3 11.4 7.5Q14.9 7.4 18.4 7.5C19.7 7.6 20.4 8.3 20.4 9.6Q20.6 13.2 20.4 16.8C20.3 18.1 19.6 18.8 18.3 18.8Q12 19 5.7 18.8C4.4 18.8 3.7 18.1 3.6 16.8Q3.4 12 3.6 7.2z",
    life: "M8.6 6.2Q14 6 19.8 6.2M8.6 12Q14 11.8 19.8 12M8.6 17.8Q12.4 17.6 16.4 17.8M4.4 6.1L4.6 6.3M4.4 11.9L4.6 12.1M4.4 17.7L4.6 17.9",
    other: "M7 3.4Q10.6 3.2 14 3.4Q16.6 5.7 18.9 8.2Q19.1 13 18.9 18.4C18.8 19.8 18 20.6 16.7 20.6Q12 20.8 7.3 20.6C6 20.6 5.2 19.8 5.1 18.4Q4.9 12 5.1 5.6C5.2 4.2 5.8 3.5 7 3.4zM13.9 3.6L13.9 8.3Q16.3 8.5 18.7 8.4",
  };
</script>

<span class="ic" class:bare style:--px="{px}px" style:--c={KINDS[kind].color} aria-hidden="true"><svg viewBox="0 0 24 24"><path d={DRAWN[kind]} /></svg></span>

<style>
  .ic { flex: none; display: grid; place-items: center; width: var(--px); height: var(--px); border-radius: calc(var(--px) * 0.28); color: var(--ink); background: color-mix(in oklab, var(--c) 24%, var(--card)); }
  .bare { background: none; color: color-mix(in oklab, var(--c) 55%, var(--ink)); }
  svg { width: 56%; height: 56%; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
</style>
