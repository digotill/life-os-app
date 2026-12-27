<!-- Media > Home: the page itself is lib/media/Home.svelte. -->
<script module lang="ts">
  import { list as history } from "$lib/media/history-api";
  import { installed, playtime } from "$lib/media/Installed.svelte";
  import { scan } from "$lib/media/library";
  import { early } from "$lib/media/lists";
  import { mine } from "$lib/media/mine.svelte";
  import { prog } from "$lib/media/progress.svelte";
  early("library.watch", () => scan("watch"));
  early("library.read", () => scan("read"));
  early("progress", () => prog.load());
  early("installed", installed);
  early("playtime", playtime);
  early("history.watched", () => history("watched"));
  early("history.read", () => history("read"));
  if (typeof window !== "undefined") mine.loadSongs();
</script>

<script lang="ts">
  import AskWatched from "$lib/media/AskWatched.svelte";
  import Home from "$lib/media/Home.svelte";
  import TitlePage from "$lib/media/TitlePage.svelte";
  import Trailer from "$lib/media/Trailer.svelte";
</script>

<Home />
<Trailer />
<TitlePage />
<AskWatched />
