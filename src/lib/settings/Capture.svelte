<!-- Settings > Capture: the keys for a screenshot, a clip and a recording, and the last file they made. The background process
     does the work, so the keys work with this window closed. This part saves the `capture` setting and shows what the background says. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { goto } from "$app/navigation";
  import Fold from "./Fold.svelte";
  import Row from "./Row.svelte";
  import Segmented from "./Segmented.svelte";
  import Switch from "./Switch.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Select from "$lib/ui/Select.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { inDialog } from "$lib/idle/dialogs";
  import { remember } from "$lib/remember";
  import { clock } from "$lib/media/lib-logic";
  import { clips, mediaCopy, url } from "$lib/media/library";
  import { fileSays } from "$lib/media/names";
  import { duration, makeThumbs } from "$lib/media/thumbs";
  import { keyClash, keyLine, partLine, bufferLine, costLine, elapsed, KINDS, samePath, type CaptureSettings, type CaptureState, type Feature } from "$lib/pc/capture-logic";

  let { live: looks }: { /** this part is open: only then it asks the background */ live: boolean } = $props();
  type Seen = { path: string; thumb: string; sec: number };
  const kept: Partial<{ c: CaptureState | null; seen: Seen }> = remember("settings.capture", (): { c: CaptureState | null; seen: Seen } => ({ c, seen }));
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
    if (!looks) { untrack(() => c || load()); return; } // once: the search of Settings reads the rows of a shut part too
    load();
    const t = setInterval(() => { now = Date.now(); if (!document.hidden) load(); }, 1500);
    window.addEventListener("focus", load);
    return () => { clearInterval(t); window.removeEventListener("focus", load); };
  });

  const s = $derived(c?.settings);
  const live = $derived(c?.state);
  const lengths = [15, 30, 60, 120].map((n) => ({ v: String(n), label: `${n} s` }));
  const heights = [{ v: "720", label: "720p" }, { v: "1080", label: "1080p" }, { v: "1440", label: "1440p" }, { v: "0", label: "Screen" }];
  const whens = [{ v: "game", label: "While a game runs" }, { v: "always", label: "Always" }];
  const rates = [{ v: "30", label: "30" }, { v: "60", label: "60" }];
  const part = $derived(c ? partLine(c) : { text: "", bad: false });

  // ---- The last file ----
  const last = $derived(live?.last);
  const path = $derived(live?.last?.path ?? "");
  let seen = $state.raw<Seen>(kept.seen ?? { path: "", thumb: "", sec: 0 });
  let said = $state("");
  // Its picture and its length, read once for each file. Without them its name and the buttons stay.
  $effect(() => {
    const file = path;
    if (!file || !looks || untrack(() => seen.path === file && !!seen.thumb)) return;
    const video = untrack(() => last?.kind !== "shot");
    let on = true, stop = () => {};
    seen = { path: file, thumb: "", sec: 0 };
    said = "";
    clips(video ? "clips" : "shots").then((all) => {
      const clip = all.find((x) => samePath(x.path, file));
      if (!on || !clip) return;
      seen = { ...seen, thumb: clip.thumb };
      if (!clip.thumb) stop = makeThumbs([clip], video, new Set([clip.key]), {}, (_, thumb) => { if (on) seen = { ...seen, thumb }; }, () => {});
      if (video && !clip.cloud) duration(url(clip.path)).then((sec) => { if (on) seen = { ...seen, sec }; }, () => {});
    }, () => {});
    return () => { on = false; stop(); };
  });
  /** A folder opens in Explorer. The last file opens on the page of its kind, which takes it when it opens. */
  const open = (what: "shots" | "clips" | "last" | "show") => invoke("capture_open", { what }).then(() => { problem = ""; if (what === "last") goto(live?.last?.kind === "shot" ? "/photos/screenshots" : "/photos/clips"); }, (e) => (problem = String(e)));
  // ---- The folders. What is there already stays there and still shows. ----
  let picking = $state(false);
  async function change(kind: "shots" | "clips") {
    if (picking) return;
    picking = true; problem = "";
    try { if (await inDialog(invoke<boolean>("capture_folder", { kind }))) await load(); } catch (e) { problem = String(e); }
    picking = false;
  }
  const drop = (kind: "shots" | "clips", path: string) => invoke("capture_folder_drop", { kind, path }).then(() => { problem = ""; return load(); }, (e) => (problem = String(e)));
  function copy() {
    const file = path;
    mediaCopy(last?.kind === "shot" ? "shots" : "clips", file.replaceAll("\\", "/")).then((t) => { said = t; setTimeout(() => (said = ""), 2500); }, (e) => (problem = String(e)));
  }
</script>

<Problem text={problem || (live?.problem ?? "")} />

{#snippet key(f: Feature)}
  {#if s}<Select bind:value={() => s[`${f}_key`], (v) => setKey(f, v)} label="{f === 'shot' ? 'Screenshot' : f === 'clip' ? 'Clip' : 'Record'} key" options={c!.keys} />{/if}
{/snippet}
{#snippet bad(f: Feature)}
  {@const line = keyLine(c!, f)}
  {#if line.bad}<div class="bad" role="alert">{line.text}</div>{/if}
{/snippet}

{#snippet folder(kind: "shots" | "clips", label: string, one: string)}
  {@const [now, ...rest] = c!.folders[kind]}
  <Row {label} help="New ones go to {now?.path}">
    {#snippet detail()}
      <div class="help">These show too:</div>
      <ul class="also">{#each rest as f (f.path)}<li><span>{f.path}</span>{#if f.own}<button class="quiet" aria-label="Stop showing the folder {f.path}" onclick={() => drop(kind, f.path)}>Stop showing</button>{/if}</li>{/each}</ul>
    {/snippet}
    <button class="btn sm" aria-label="Open the folder of {one}" onclick={() => open(kind)}>Open</button>
    <button class="btn sm" disabled={picking} aria-label="Change the folder of {one}" onclick={() => change(kind)}>Change</button>
  </Row>
{/snippet}

{#if !c || !s}
  {#if !problem}<Skeleton id="settings-capture" lines={4} h={300} />{/if}
{:else}
  {#if !c.ffmpeg}<p class="note">Clips and recordings need one more free program, ffmpeg, and it is not on this PC. To get it, open Terminal, type <b>winget install Gyan.FFmpeg</b>, then come back here. Screenshots work without it.</p>{/if}
  {#if last}
    <div class="last">
      <span class="pic">{#if seen.path === path && seen.thumb}<img src={url(seen.thumb)} alt="" />{:else}<svg viewBox="0 0 24 24" aria-hidden="true"><path d={last.kind === "shot" ? "M4 6.5h16v11H4zM4 15l4.5-4 4 3.5 2.5-2 5 4" : "M9 7.5l7.5 4.5L9 16.5z"} /></svg>{/if}</span>
      <div class="what">
        <b>{fileSays(path)}</b>
        <span role="status">{said || [KINDS[last.kind], seen.path === path && seen.sec ? clock(seen.sec) : ""].filter(Boolean).join(" · ")}</span>
      </div>
      <div class="acts">
        <button class="btn sm" onclick={copy}>Copy</button>
        <button class="btn sm" onclick={() => open("show")}>Show in folder</button>
        <button class="btn sm pri" onclick={() => open("last")}>Open</button>
      </div>
    </div>
  {/if}
  <Row label="Screenshot" help="The whole screen under the mouse. It is copied too, so you can paste it. {part.bad ? '' : `For a part of the screen: ${part.text}`}">
    {#snippet detail()}{@render bad("shot")}{#if part.bad}<div class="bad" role="alert">{part.text}</div>{/if}{/snippet}
    {@render key("shot")}<Switch on={s.shot} label="Screenshot" onchange={(on) => save({ shot: on })} />
  </Row>
  <Row label="Clip" help="Press the key after a good moment, and the last {s.seconds} seconds of the main screen are kept.">
    {#snippet detail()}{@render bad("clip")}{#if bufferLine(c!)}<div class="help" class:bad={live?.buffer === "failed"}>{bufferLine(c!)}</div>{/if}{/snippet}
    {@render key("clip")}<Switch on={s.clip} label="Clip" onchange={(on) => save({ clip: on })} />
  </Row>
  <Row label="Record" help="Press the key to start on the main screen, press it again to stop.">
    {#snippet detail()}{@render bad("record")}{#if live?.recording}<div class="rec">Recording {elapsed(live.recording, now)}</div>{/if}{/snippet}
    {@render key("record")}<Switch on={s.record} label="Record" onchange={(on) => save({ record: on })} />
  </Row>
  <Row label="Microphone" help="Your voice in clips and recordings, from the next one on. Off: only the PC's sound. A Bluetooth microphone is never used, so headphones keep their quality.">
    <Switch on={s.mic} label="Record the microphone" onchange={(on) => save({ mic: on })} />
  </Row>
  <Fold label="Length and picture" hint="{s.seconds} s, {heights.find((h) => h.v === String(s.height))?.label ?? s.height}, {s.fps} frames">
    <Row label="Clip length">
      <Segmented label="Clip length" options={lengths} value={String(s.seconds)} onchange={(v) => save({ seconds: +v })} />
    </Row>
    <Row label="Clips are ready" help="A game is one that is on Media, Games.">
      <Segmented label="When clips are ready" options={whens} value={s.clip_when} onchange={(v) => save({ clip_when: v as "game" | "always" })} />
    </Row>
    <Row label="Picture size" help="Never larger than the screen. Smaller makes smaller files.">
      <Segmented label="Picture size" options={heights} value={String(s.height)} onchange={(v) => save({ height: +v })} />
    </Row>
    <Row label="Frames a second">
      <Segmented label="Frames a second" options={rates} value={String(s.fps)} onchange={(v) => save({ fps: +v })} />
    </Row>
    <Row label="What clips cost" help={costLine(c)} />
  </Fold>
  <Fold label="Folders" hint="Where the files go">
    {@render folder("shots", "Screenshots", "screenshots")}
    {@render folder("clips", "Clips and recordings", "clips")}
  </Fold>
{/if}

<style>
  .note { margin: 0; padding: 4px 0 14px; font-size: 14px; color: var(--ink-soft); }
  .last { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 16px; margin: 2px 0 12px; padding: 12px; border-radius: 20px; background: var(--hover); }
  .pic { flex: none; display: grid; place-items: center; width: 142px; aspect-ratio: 16 / 9; border-radius: 12px; overflow: hidden; background: var(--card-2); }
  .pic img { width: 100%; height: 100%; object-fit: cover; }
  .pic svg { width: 30px; height: 30px; fill: none; stroke: var(--ink-soft); stroke-width: 1.7; stroke-linejoin: round; stroke-linecap: round; }
  .what { flex: 1 1 200px; min-width: 0; display: grid; gap: 2px; }
  .what b { font-size: 15px; font-weight: 650; overflow-wrap: anywhere; }
  .what span { font-size: 13.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; }
  .help { margin-top: 1px; font-size: 13px; line-height: 1.4; color: var(--ink-soft); overflow-wrap: anywhere; }
  .also { list-style: none; margin: 2px 0 0; padding: 0; font-size: 13px; line-height: 1.4; color: var(--ink-soft); }
  .also li { display: flex; align-items: center; gap: 8px; min-height: 28px; }
  .also span { min-width: 0; overflow-wrap: anywhere; }
  .quiet { flex: none; min-height: 28px; padding: 0 10px; border-radius: 999px; font-size: 12.5px; font-weight: 600; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .quiet:hover { background: var(--hover); color: var(--ink); } }
  .bad { font-size: 13px; color: var(--bad); }
  .rec { margin-top: 2px; font-size: 13px; font-weight: 700; color: var(--accent); font-variant-numeric: tabular-nums; }
  @media (max-width: 720px) { .acts .btn, .quiet { min-height: 44px; } } /* app.css sets .btn.sm back to 28 px after its phone rule */
</style>
