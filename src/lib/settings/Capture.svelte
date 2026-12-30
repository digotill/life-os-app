<!-- PC > Settings: a card each for a screenshot, a clip and a recording: its key, its switch, what it costs, and folded under it how the file is
     made and where it goes. The background process does the work, so the keys work with this window closed. This part saves the `capture`
     setting and shows what the background says. Your voice is always in a clip and a recording. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import Fold from "./Fold.svelte";
  import Switch from "./Switch.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Select from "$lib/ui/Select.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { inDialog } from "$lib/idle/dialogs";
  import { remember } from "$lib/remember";
  import { keyClash, keyLine, partLine, bufferLine, costLine, elapsed, type CaptureSettings, type CaptureState, type Feature } from "$lib/pc/capture-logic";

  const kept: { c?: CaptureState | null } = remember("settings.capture", (): { c?: CaptureState | null } => ({ c }));
  let c = $state<CaptureState | null>(kept.c ?? null);
  let problem = $state("");
  let unread = false; // the problem is that the state cannot be read
  let now = $state(Date.now());
  let saving = 0; // changes on their way
  let turn = 0; // an answer from before the newest change is old, also when it comes late

  async function load() {
    const at = turn;
    try {
      const next = await invoke<CaptureState>("capture_state");
      if (!saving && at === turn) c = next;
      if (unread) { unread = false; problem = ""; }
    } catch (e) { unread = true; problem = String(e); }
  }
  async function save(change: Partial<CaptureSettings>) {
    if (!c) return;
    const was = c.settings, next = { ...was, ...change };
    saving++; turn++;
    c.settings = next;
    problem = "";
    try { await invoke("settings_set", { key: "capture", value: next, was }); }
    catch (e) { problem = String(e); } // the next look at the file puts back what holds
    saving--;
    // The background looks at the setting twice a second.
    setTimeout(load, 700);
  }
  function setKey(f: Feature, key: string) {
    const clash = c ? keyClash(c.settings, f, key) : "";
    if (clash) problem = clash;
    else save({ [`${f}_key`]: key });
  }
  $effect(() => {
    untrack(load);
    const t = setInterval(() => { now = Date.now(); if (!document.hidden) load(); }, 1500);
    window.addEventListener("focus", load);
    return () => { clearInterval(t); window.removeEventListener("focus", load); };
  });

  const NAMED: Record<Feature, string> = { shot: "Screenshot", clip: "Clip", record: "Record" }, FILES: Record<Feature, string> = { shot: "screenshots", clip: "clips", record: "recordings" };
  const s = $derived(c?.settings);
  const live = $derived(c?.state);
  const part = $derived(c ? partLine(c) : { text: "", bad: false });

  const open = (what: "shots" | "clips") => invoke("capture_open", { what }).then(() => (problem = ""), (e) => (problem = String(e)));
  // ---- The folders. What is there already stays there and still shows. ----
  let picking = $state(false);
  async function change(kind: "shots" | "clips") {
    if (picking) return;
    picking = true; problem = "";
    try { if (await inDialog(invoke<boolean>("capture_folder", { kind }))) await load(); } catch (e) { problem = String(e); }
    picking = false;
  }
  const drop = (kind: "shots" | "clips", path: string) => invoke("capture_folder_drop", { kind, path }).then(() => { problem = ""; return load(); }, (e) => (problem = String(e)));
</script>

<Problem text={problem || (live?.problem ?? "")} />

{#snippet key(f: Feature)}
  {#if s}<Select bind:value={() => s[`${f}_key`], (v) => setKey(f, v)} label="{NAMED[f]} key" options={c!.keys} />{/if}
{/snippet}
{#snippet bad(f: Feature)}
  {@const line = keyLine(c!, f)}
  {#if line.bad}<div class="bad" role="alert">{line.text}</div>{/if}
{/snippet}

{#snippet pick(f: Feature, label: string, key: keyof CaptureSettings, options: [string | number, string][])}
  <div class="opt"><span>{label}</span><Select class="sm" bind:value={() => String(s![key]), (v) => save({ [key]: options.find((o) => String(o[0]) === v)![0] })} label="{NAMED[f]}: {label.toLowerCase()}" options={options.map(([v, l]) => ({ value: String(v), label: l }))} /></div>
{/snippet}
{#snippet folder(f: Feature)}
  {@const kind = f === "shot" ? "shots" : "clips"}
  {@const [now, ...rest] = c!.folders[kind]}
  <div class="opt where"><span>Folder</span>
    <button class="btn sm" aria-label="Open the folder of {FILES[f]}" onclick={() => open(kind)}>Open</button>
    <button class="btn sm" disabled={picking} aria-label="Change the folder of {FILES[f]}" onclick={() => change(kind)}>Change</button>
    <i>{now?.path}</i>
  </div>
  {#if rest.some((x) => x.own) && f !== "record"}
    <ul class="also" aria-label="These show too">{#each rest.filter((x) => x.own) as x (x.path)}<li><span>{x.path}</span><button class="quiet" aria-label="Stop showing the folder {x.path}" onclick={() => drop(kind, x.path)}>Stop showing</button></li>{/each}</ul>
  {/if}
{/snippet}

{#snippet one(f: Feature)}
  <section class="card one" aria-label={NAMED[f]} class:off={!s![f]}>
    <div class="top"><h2>{NAMED[f]}</h2><Switch on={s![f]} label={NAMED[f]} onchange={(on) => save({ [f]: on })} /></div>
    <div class="key">{@render key(f)}<p>{f === "shot" ? (part.bad ? "" : part.text) : f === "clip" ? `Keeps the last ${s!.seconds} seconds.` : live?.recording ? "" : "Start, and again to stop."}{#if f === "record" && live?.recording}<b class="rec">Recording {elapsed(live.recording, now)}</b>{/if}</p></div>
    {@render bad(f)}
    {#if f === "shot" && part.bad}<div class="bad" role="alert">{part.text}</div>{/if}
    <p class="cost"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.5 11.5a5.8 5.8 0 1 1 11 0M8 10.4l2.6-3.6" /></svg>{costLine(c!, f)}{#if f === "clip" && bufferLine(c!)}<span class:bad={live?.buffer === "failed"}>{" "}{bufferLine(c!)}</span>{/if}</p>
    <Fold label="Options">
      {#if f === "shot"}
        {@render pick(f, "Size", "shot_height", [[0, "Whole screen"], [1440, "1440p"], [1080, "1080p"]])}
        {@render pick(f, "File", "shot_kind", [["png", "PNG, sharpest"], ["jpg", "JPG, small"]])}
      {:else}
        {#if f === "clip"}
          {@render pick(f, "Length", "seconds", [[15, "15 seconds"], [30, "30 seconds"], [60, "1 minute"], [120, "2 minutes"]])}
          {@render pick(f, "Ready", "clip_when", [["game", "In games"], ["always", "Always"]])}
        {/if}
        {@const p = f === "clip" ? "" : "record_"}
        {@render pick(f, "Size", `${p}height` as "height", [[720, "720p"], [1080, "1080p"], [1440, "1440p"], [0, "Whole screen"]])}
        {@render pick(f, "Frames a second", `${p}fps` as "fps", [[30, "30"], [60, "60"]])}
        {@render pick(f, "Quality", `${p}rate` as "rate", [[50, "Small file"], [100, "Good"], [200, "Best"]])}
      {/if}
      {@render folder(f)}
    </Fold>
  </section>
{/snippet}

{#if !c || !s}
  {#if !problem}<section class="card"><Skeleton id="settings-capture" lines={3} h={190} /></section>{/if}
{:else}
  {#if !c.ffmpeg}<p class="card note">Clips and recordings need one more free program, ffmpeg. Open Terminal, type <b>winget install Gyan.FFmpeg</b>, then come back here.</p>{/if}
  <div class="keys" id="s-capture">{@render one("shot")}{@render one("clip")}{@render one("record")}</div>
{/if}

<style>
  .note { margin: 0 0 14px; padding: 14px 20px; font-size: 14px; color: var(--ink-soft); }
  .keys { display: grid; grid-template-columns: repeat(auto-fit, minmax(270px, 1fr)); gap: 14px; align-items: start; scroll-margin-top: calc(var(--top) + 4px); }
  .one { padding: 16px 20px 4px; }
  .top { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .top h2 { margin: 0; font-size: 19px; font-weight: 700; }
  .key { display: flex; align-items: center; gap: 14px; min-height: 52px; margin: 12px 0 10px; }
  .key > :global(:first-child) { flex: none; }
  .key :global(button) { min-height: 52px; font-size: 22px; }
  .off .key > :global(:first-child) { opacity: 0.55; }
  .key p { min-width: 0; margin: 0; font-size: 14px; line-height: 1.4; color: var(--ink-soft); }
  .cost { position: relative; margin: 0 0 10px; padding-left: 22px; font-size: 13px; line-height: 1.4; min-height: 2.8em; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .cost svg { position: absolute; left: 0; top: 1px; width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; }
  .one :global(.fold > summary) { --in: 0px; }
  .one :global(.fold > summary::before), .one :global(.fold > .in::before) { left: 0; }
  .one :global(.fold > .in) { padding: 6px 0 10px; }
  .opt { display: flex; align-items: center; gap: 8px; min-height: 42px; font-size: 14px; }
  .opt > span { flex: 1; min-width: 0; }
  .opt i { flex-basis: 100%; margin-top: -4px; font-style: normal; font-size: 13px; line-height: 1.35; color: var(--ink-soft); overflow-wrap: anywhere; }
  .where { flex-wrap: wrap; padding: 4px 0; }
  .where > span { flex-basis: 130px; }
  .also { list-style: none; margin: 2px 0 0; padding: 0; font-size: 13px; line-height: 1.4; color: var(--ink-soft); }
  .also li { display: flex; align-items: center; gap: 8px; min-height: 28px; }
  .also span { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .quiet { flex: none; min-height: 28px; padding: 0 10px; border-radius: 999px; font-size: 13px; font-weight: 600; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .quiet:hover { background: var(--hover); color: var(--ink); } }
  .bad { font-size: 13px; color: var(--bad); }
  .rec { color: var(--accent); font-variant-numeric: tabular-nums; }
  @media (max-width: 720px) { .quiet, .opt { min-height: 44px; } .opt .btn.sm { min-height: 44px; } } /* app.css sets .btn.sm back to 28 px after its phone rule */
</style>
