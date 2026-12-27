<!-- The picture of a piece of clothes: its photo, or a paper cover of its kind. It fills its box. -->
<script lang="ts">
  import Paper from "$lib/art/Paper.svelte";
  import ClosetPhoto from "./ClosetPhoto.svelte";
  import { wearKind } from "./home-logic";

  let { name, category = "", photo = "" }: { name: string; category?: string; photo?: string } = $props();
</script>

{#if photo}{#key photo}<ClosetPhoto file={photo} alt={name} />{/key}{:else}<Paper kind="wear-{wearKind(name, category)}" {name} />{/if}
