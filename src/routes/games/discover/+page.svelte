<!-- Games > Discover: the page itself is lib/discover/Discover.svelte. -->
<script module lang="ts">
  import { list } from "$lib/discover/api";
  import { early } from "$lib/media/lists";
  early("discover", list);
</script>

<script lang="ts">
  import Discover from "$lib/discover/Discover.svelte";
  import Trailer from "$lib/media/Trailer.svelte";
</script>

<Discover />
<Trailer />
