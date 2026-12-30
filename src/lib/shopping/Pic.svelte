<!-- The picture of a thing: its photo, or a cut-paper drawing of what its name says, else a bag with its first letter. It fills its box. -->
<script lang="ts">
  import Paper from "$lib/art/Paper.svelte";
  import Photo from "./Photo.svelte";
  import { clothes, wish } from "$lib/art/names";
  import { wearKind } from "$lib/home/home-logic";

  let { name, photo = "", role = "", whole = false, bright = false }: { name: string; photo?: string; role?: "" | "clothes" | "groceries"; whole?: boolean; /** a cover of an album: a piece with no colour in its name gets one */ bright?: boolean } = $props();
  let lost = $state(""); // a photo whose file is gone leaves the drawing
  const wear = $derived(wearKind(name));
  const kind = $derived(role === "groceries" ? "grocery" : role === "clothes" && wear !== "any" ? `wear-${wear}` : wish(name) || (role === "clothes" || wear !== "any" ? `wear-${wear}` : "thing"));
</script>

{#if photo && lost !== photo}{#key photo}<Photo file={photo} alt={name} onlost={() => (lost = photo)} />{/key}
{:else}<Paper {kind} {name} {whole} many={bright && clothes(name).startsWith("wear plain")} />{/if}
