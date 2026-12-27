<!-- "Post to YouTube": the name, the description and who can see it, for one clip. The first time it asks for the Client ID and secret of
     his own Google project, then for the sign-in, which happens in the browser. Nothing is sent before the last button. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { fade, scale } from "svelte/transition";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { onBack } from "$lib/ui/back";
  import { Sure } from "$lib/sure.svelte";
  import { postWrong, titleFor } from "./clip-edit-logic";
  import { dialog } from "./dialog";
  import { portal } from "./portal";
  import { openLink, post, videoAt, type State, type Who } from "./post.svelte";

  let { path, name, game, back, onclose }: { path: string; name: string; /** a game ran: YouTube puts it under Gaming */ game: boolean; back: () => HTMLElement | null | undefined; onclose: () => void } = $props();

  let st = $state<State>(), problem = $state(""), busy = $state<"" | "app" | "connect" | "post">("");
  let id = $state(""), secret = $state("");
  const d = $state(untrack(() => post.drafts[path] ?? { title: titleFor(name), about: "", who: "private" as Who, kids: false }));
  $effect(() => { post.drafts[path] = $state.snapshot(d); });
  const sure = new Sure();
  const wrong = $derived(postWrong(d.title, d.about)), there = $derived(post.there[path]), going = $derived(post.job?.how === "going");
  const WHO = [{ v: "private", label: "Private" }, { v: "unlisted", label: "Unlisted" }, { v: "public", label: "Public" }] satisfies { v: Who; label: string }[];
  const SEES = { private: "Only you can see it.", unlisted: "Anyone with the link can see it.", public: "Everyone can see it." };

  let live = true;
  const load = () => invoke<State>("post_state").then((s) => { if (!live) return; st = s; }, (e) => { problem = String(e); });
  load();
  $effect(() => () => { live = false; if (untrack(() => busy) === "connect") invoke("post_connect_stop").catch(() => {}); });
  $effect(() => onBack(onclose));

  async function run(what: typeof busy, work: () => Promise<unknown>) {
    if (busy) return;
    busy = what; problem = "";
    try { await work(); } catch (e) { if (e !== "Stopped") problem = String(e); }
    busy = "";
    await load();
  }
  const save = () => run("app", async () => { await invoke("post_app", { id, secret }); id = secret = ""; });
  const connect = () => run("connect", () => invoke("post_connect"));
  const out = () => run("app", () => invoke("post_off"));
  const forget = () => run("app", () => invoke("post_app", { id: "", secret: "" }));
  async function send() {
    if (busy || wrong || going) return;
    busy = "post"; problem = "";
    try { await post.start(path, $state.snapshot(d), game); onclose(); } catch (e) { problem = String(e); }
    busy = "";
  }
  const web = (url: string) => openLink(url).catch((e) => (problem = String(e)));
  const key = (e: KeyboardEvent) => { if (e.key === "Escape" && !e.defaultPrevented) { e.preventDefault(); e.stopPropagation(); onclose(); } };
</script>

<svelte:window onkeydowncapture={key} />

<div class="scrim" use:portal transition:fade={{ duration: 140 }} role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="panel scrolls whole float" role="dialog" aria-modal="true" aria-label="Post to YouTube" use:dialog={back} in:scale={{ start: 0.97, duration: 180 }}>
    <header><h2>Post to YouTube</h2><button class="btn sm" onclick={onclose}>Close</button></header>
    {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
    {#if !st}
      {#if !problem}<Skeleton id="post-box" lines={4} h={260} />{/if}
    {:else if !st.app}
      <p class="lead">Once, you make a free key of your own at Google. Only your account can use it.</p>
      <ol>
        <li><button class="link" onclick={() => web("https://console.cloud.google.com/auth/overview/personal")}>Open Google's personal app page</button> with the account of your channel. Choose Desktop app, then Continue.</li>
        <li>Copy the Client ID and the Client secret into the two fields here. Google shows the secret only once.</li>
        <li><button class="link" onclick={() => web("https://console.cloud.google.com/apis/library/youtube.googleapis.com")}>Open YouTube Data API v3</button> and press Enable.</li>
      </ol>
      <form onsubmit={(e) => { e.preventDefault(); save(); }}>
        <label for="post-id">Client ID</label>
        <input id="post-id" class="field" bind:value={id} placeholder="1234-abc.apps.googleusercontent.com" autocomplete="off" spellcheck="false" maxlength="300" />
        <label for="post-secret">Client secret</label>
        <input id="post-secret" class="field" type="password" bind:value={secret} placeholder="GOCSPX-…" autocomplete="off" spellcheck="false" maxlength="300" />
        <footer><span class="note">Kept on this PC, sealed by Windows.</span><button class="btn pri" disabled={!!busy || !id.trim() || !secret.trim()}>Save key</button></footer>
      </form>
    {:else if !st.on}
      <p class="lead">{busy === "connect" ? "Google is open in your browser. Choose the account of your channel and allow it. Then come back here." : "Google opens in your browser and asks for one thing: to upload videos. Life OS cannot see or change the rest of your channel."}</p>
      <footer>
        <button class="link" disabled={!!busy} onclick={() => sure.hit("key", forget)}>{sure.key ? "Take it out?" : "Take out the key"}</button>
        {#if busy === "connect"}<button class="btn" onclick={() => invoke("post_connect_stop")}>Cancel</button>{:else}<button class="btn pri" disabled={!!busy} onclick={connect}>Connect YouTube</button>{/if}
      </footer>
    {:else}
      {#if there}<p class="lead">This clip is on YouTube already. <button class="link" onclick={() => web(videoAt(there))}>Open it there</button></p>{/if}
      <form onsubmit={(e) => { e.preventDefault(); send(); }}>
        <label for="post-title">Name</label>
        <!-- svelte-ignore a11y_autofocus -->
        <input id="post-title" class="field" data-prose autofocus bind:value={d.title} autocomplete="off" />
        <label for="post-about">Description</label>
        <textarea id="post-about" class="field" data-prose rows="4" bind:value={d.about}></textarea>
        <div class="row"><span>Who can see it</span><Segmented options={WHO} value={d.who} label="Who can see it" onchange={(v) => (d.who = v)} /></div>
        <p class="note sees">{SEES[d.who]}</p>
        <div class="row"><span>Made for children</span><Switch on={d.kids} label="Made for children" onchange={(on) => (d.kids = on)} /></div>
        <p class="note">By posting you say that the video follows <button type="button" class="link" onclick={() => web("https://www.youtube.com/t/terms")}>YouTube's terms</button>.</p>
        <footer>
          <span class="note">{wrong && d.title ? wrong : going ? "Another clip is on its way. Wait until it is there." : st.channel ? `Goes to ${st.channel}` : ""}</span>
          <button type="button" class="link" disabled={!!busy} onclick={() => sure.hit("off", out)}>{sure.key ? "Disconnect it?" : "Disconnect"}</button>
          <button class="btn pri" disabled={!!busy || !!wrong || going}>{busy === "post" ? "Posting…" : there ? "Post it again" : "Post to YouTube"}</button>
        </footer>
      </form>
    {/if}
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; }
  .panel { width: min(540px, calc(100vw - 64px)); max-height: calc(100dvh - 48px); padding: 22px 26px; --edge: 26px; overflow-y: auto; border-radius: 22px; }
  header { display: flex; align-items: center; gap: 12px; margin-bottom: 12px; }
  h2 { flex: 1; margin: 0; font-size: 24px; font-weight: 700; letter-spacing: -0.02em; }
  .lead { margin: 0 0 12px; line-height: 1.5; }
  ol { display: grid; gap: 8px; margin: 0 0 18px; padding-left: 22px; line-height: 1.5; }
  .link { padding: 0; color: var(--ink); font-size: inherit; text-align: left; text-decoration: underline; text-underline-offset: 3px; }
  form { display: grid; }
  label { margin: 0 2px 5px; font-size: 14px; font-weight: 600; }
  .field { width: 100%; min-height: 42px; margin-bottom: 14px; padding: 8px 14px; border-radius: 14px; }
  textarea { height: 104px; resize: none; line-height: 1.45; }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 16px; min-height: 44px; font-size: 14px; font-weight: 600; }
  .note { margin: 0; font-size: 13px; color: var(--ink-soft); }
  .sees { margin-bottom: 6px; }
  .bad { margin: 0 0 12px; font-size: 14px; color: var(--bad); overflow-wrap: anywhere; }
  footer { display: flex; align-items: center; gap: 14px; margin-top: 16px; }
  footer > :first-child { flex: 1; min-width: 0; }
  footer .link { font-size: 13px; color: var(--ink-soft); }
</style>
