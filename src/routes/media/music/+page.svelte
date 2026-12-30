<!-- Music: the page itself is lib/media/Music.svelte. -->
<script module lang="ts">
  import { mine } from "$lib/media/mine.svelte";
  if (typeof window !== "undefined") { mine.loadPlaylists(); mine.loadLists(true); mine.loadSongs(); } // read as soon as the code is here, as the lists of the other pages
</script>

<script lang="ts">
  import Music from "$lib/media/Music.svelte";
</script>

<Music />
