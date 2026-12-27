<!-- Watch: the page itself is lib/media/Library.svelte. An open series colours the whole page from its cover. -->
<script module lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { list as plan } from "$lib/media/api";
  import { chan } from "$lib/media/chan.svelte";
  import { list as history } from "$lib/media/history-api";
  import { scan } from "$lib/media/library";
  import { early } from "$lib/media/lists";
  import { prog } from "$lib/media/progress.svelte";
  early("library.watch", () => scan("watch"));
  early("progress", () => prog.load());
  early("history.watched", () => history("watched"));
  early("plan.watch", () => plan("watch"));
  early("foryou.watch", () => invoke("foryou_list", { page: "watch" }));
  early("channels", () => chan.load());
</script>

<script lang="ts">
  import Library from "$lib/media/Library.svelte";
  import Tinted from "$lib/media/Tinted.svelte";
  import Trailer from "$lib/media/Trailer.svelte";
  import TitlePage from "$lib/media/TitlePage.svelte";
  import AskWatched from "$lib/media/AskWatched.svelte";

  let show = $state("");
</script>

<Tinted title={show}><Library bind:show /></Tinted>
<Trailer />
<TitlePage />
<AskWatched />
