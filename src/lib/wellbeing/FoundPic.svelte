<!-- The picture of a recipe from outside. The name stands first and the picture fades in when it is there; without one, the paper cover. -->
<script lang="ts">
  import { dish } from "$lib/art/names";
  import Paper from "$lib/art/Paper.svelte";
  import { near } from "$lib/media/near";
  import { picture } from "./find.svelte";
  let { id, pic, name }: { id: string; pic: string; name: string } = $props();
  let src = $state(""), none = $state(false), on = $state(false);
  const fetch = () => picture({ id, pic }).then((u) => { src = u; none = !u; });
</script>

<span class="pic" use:near={fetch}>{#if src && !none}<img {src} alt="" class:on draggable="false" decoding="async" onload={() => (on = true)} onerror={() => (none = true)} />{:else if none}<Paper kind={dish(name)} {name} />{/if}</span>

<style>
  .pic, img { display: block; width: 100%; height: 100%; }
  .pic { background: var(--accent-tint); }
  img { object-fit: cover; opacity: 0; transition: opacity 260ms var(--ease-out); }
  .on { opacity: 1; }
</style>
