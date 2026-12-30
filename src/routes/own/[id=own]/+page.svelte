<!-- A section of one's own: a page put together from parts, made by hand or by Jarvis (lib/own, src-tauri/src/sections.rs). -->
<script lang="ts">
  import { page } from "$app/state";
  import Room from "$lib/own/Room.svelte";
  // While another page shows, this one waits behind it and the address has no section: it keeps its own.
  let last = "";
  const id = $derived((last = page.params.id ?? last));
</script>

{#key id}<Room {id} />{/key}
