<!-- The picture of a thing: its photo, or a cut-paper cover with its first letter. It fills its box. -->
<script lang="ts">
  import Paper from "$lib/art/Paper.svelte";
  import ClosetPhoto from "$lib/home/ClosetPhoto.svelte";
  import { wearKind } from "$lib/home/home-logic";
  import { shoppingPhotoUrl } from "./shopping";

  let { name, photo = "", role = "" }: { name: string; photo?: string; role?: "" | "clothes" | "groceries" } = $props();
</script>

{#if photo}{#key photo}<ClosetPhoto file={photo} alt={name} read={shoppingPhotoUrl} of="shopping/" />{/key}
{:else}<Paper kind={role === "groceries" ? "grocery" : role === "clothes" ? `wear-${wearKind(name, "")}` : "thing"} {name} />{/if}
