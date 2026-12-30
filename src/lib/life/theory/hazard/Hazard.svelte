<!-- Practice for the hazard perception part of the theory test: twelve drawn clips (clips.ts, scene.ts), one press for each hazard (score.ts).
     A clip cannot be stopped or wound back, as in the real test. When the page is left or the window is hidden, it starts again later. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { openLink } from "$lib/home/home";
  import { phone } from "$lib/phone";
  import { leaves } from "$lib/shell/keep.svelte";
  import { CLIPS, type Clip } from "./clips";
  import { clipScore, onLine, parts, PASS } from "./score";
  import { scene, spot } from "./scene";

  let { onend, onclose }: { onend: (r: { points: number; of: number; clips: number }) => void; onclose: () => void } = $props();

  const OFFICIAL = "https://www.safedrivingforlife.info/free-practice-tests/hazard-perception-test/";
  const COUNT = 3, REST = 0.6; // seconds before a clip, and of its last picture: a late press must not hit a button
  const OF = CLIPS.reduce((n, c) => n + c.hazards.length * 5, 0);
  type Done = { clip: Clip; clicks: number[]; points: number[]; pattern: boolean };

  let phase = $state<"start" | "play" | "result" | "again" | "end">("start");
  let list = $state.raw<Clip[]>([]); // the clips of this round
  let at = $state(0);
  let done = $state.raw<Done[]>([]);
  let clicks = $state.raw<number[]>([]);
  let count = $state(0); // 3, 2, 1, then 0 while the clip runs
  let broken = $state(false); // it was left halfway and starts again
  let told = false;
  let tried = 0;

  const clip = $derived(list[at] ?? CLIPS[0]);
  const last = $derived(done[at]);
  const all = $derived(list.length > 1);
  const points = $derived(done.reduce((n, d) => n + sum(d.points), 0));
  const share = $derived(points / OF);
  const sum = (p: number[]) => p.reduce((a, b) => a + b, 0);
  const pc = (n: number) => `${Math.round(n * 100)}%`;
  const pc4 = (n: number) => `${(n * 100).toFixed(2)}%`;
  const moving = $derived(phase === "play" || phase === "again");

  // ---- The picture ----
  let canvas = $state<HTMLCanvasElement>();
  let wide = $state(0);
  let now = 0, began = 0, request = 0, parted = 0;
  let pieces: [number, number][] = []; // what the second look shows: the seconds around each hazard

  function draw() {
    const c = canvas, ctx = c?.getContext("2d");
    if (!c || !ctx || !wide) return;
    const w = Math.round(wide * Math.min(devicePixelRatio || 1, 2)), h = Math.round(w / 1.6);
    if (c.width !== w || c.height !== h) { c.width = w; c.height = h; }
    scene(ctx, clip, now, w, h);
    if (phase !== "again") return;
    for (const z of clip.hazards) {
      const r = now >= z.from && now < z.to + 1.5 && spot(clip, z, now, w, h);
      if (!r) continue;
      for (const [line, col] of [[w * 0.0085, "rgba(20,20,26,.75)"], [w * 0.0045, "#ffe14a"]] as const) { ctx.beginPath(); ctx.ellipse(r.x, r.y, r.rx, r.ry, 0, 0, Math.PI * 2); ctx.lineWidth = line; ctx.strokeStyle = col; ctx.stroke(); }
    }
  }
  // It ends with the clip, when the page is left, and while the window is hidden.
  function frame(time: number) {
    request = 0;
    const s = (time - began) / 1000;
    if (phase === "play") {
      count = Math.max(0, Math.ceil(COUNT - s));
      now = Math.min(Math.max(0, s - COUNT), clip.length);
      if (!count) broken = false;
      draw();
      if (s >= COUNT + clip.length + REST) return finish();
    } else if (phase === "again") {
      const [from, to] = pieces[parted];
      now = Math.min(from + s, to);
      draw();
      if (now >= to) { if (++parted >= pieces.length) return void (phase = "result"); began = time; }
    } else return;
    request = requestAnimationFrame(frame);
  }
  const stop = () => { cancelAnimationFrame(request); request = 0; };
  function run() { stop(); began = performance.now(); request = requestAnimationFrame(frame); }

  /** Out of sight: the clip that ran is broken off, and starts from its first second when it is seen again. */
  function rest() { if (!moving) return; stop(); if (phase === "again") phase = "result"; else { clicks = []; count = COUNT; now = 0; broken = true; } }
  function wake() { if (phase === "play" && !request) run(); else draw(); }
  leaves(() => { rest(); return wake; });
  $effect(() => stop);
  // A picture that stands: it is drawn again when its size, its clip or the step changes.
  $effect(() => { void wide; void clip; void phase; if (canvas) untrack(() => { if (!request) draw(); }); });

  // ---- The steps ----
  function play() { clicks = []; now = 0; count = COUNT; broken = false; phase = "play"; run(); }
  function one() { list = [CLIPS[tried++ % CLIPS.length]]; at = 0; done = []; play(); }
  function every() {
    const c = [...CLIPS];
    for (let i = c.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [c[i], c[j]] = [c[j], c[i]]; }
    list = c; at = 0; done = []; told = false; play();
  }
  function finish() {
    done = [...done.slice(0, at), { clip, clicks, ...clipScore(clicks, clip.hazards) }];
    phase = "result";
  }
  function next() {
    if (at + 1 < list.length) { at++; return play(); }
    phase = "end";
    if (!told) { told = true; onend({ points, of: OF, clips: list.length }); }
  }
  function again() { pieces = clip.hazards.map((h) => [Math.max(0, h.from - 3), Math.min(clip.length, h.to + 2)]); parted = 0; phase = "again"; run(); }
  function halt() { stop(); if (phase === "again") phase = "result"; else { phase = "start"; now = 0; } }

  function press() {
    const t = (performance.now() - began) / 1000 - COUNT;
    if (phase === "play" && request && t >= 0 && t < clip.length && !clicks.includes(t)) clicks = [...clicks, t];
  }
  function key(e: KeyboardEvent) {
    if (e.code !== "Space" || e.ctrlKey || e.altKey || e.metaKey) return;
    const t = e.target as HTMLElement;
    if (phase === "play") { e.preventDefault(); e.stopPropagation(); if (!e.repeat) press(); } // also on Stop: Space belongs to the clip
    else if (panel?.contains(t) && !t.closest("button, a")) e.preventDefault(); // one press too many does not scroll the page
  }

  let panel = $state<HTMLElement>();
  $effect(() => { if (panel && phase !== "start") panel.focus({ preventScroll: true }); }); // the first stop for Tab, and no button under Space

  /** What the clicks did, in one line for each hazard. */
  function says(d: Done, i: number): string {
    const h = d.clip.hazards[i], hit = d.clicks.filter((t) => t >= h.from && t < h.to).sort((a, b) => a - b)[0];
    const s = (n: number) => `${n.toFixed(1)} s`;
    if (hit !== undefined) return `You clicked ${s(hit - h.from)} after it started.`;
    const before = d.clicks.filter((t) => t < h.from && h.from - t < 3).at(-1), after = d.clicks.find((t) => t >= h.to && t - h.to < 4);
    return before !== undefined ? `Your click came ${s(h.from - before)} too early.` : after !== undefined ? `Your click came ${s(after - h.to)} too late.` : "No click while it developed.";
  }
</script>

<svelte:window onkeydown={key} />
<svelte:document onvisibilitychange={() => (document.hidden ? rest() : wake())} />

{#snippet flag()}<svg viewBox="0 0 16 20" aria-hidden="true"><path d="M3 1.5v17" /><path class="cloth" d="M3 2.2l11 3.6L3 10z" /></svg>{/snippet}

<section class="hazard" aria-label="Hazard perception">
  <div class="stage" class:moving bind:clientWidth={wide}>
    <canvas bind:this={canvas} aria-hidden="true"></canvas>
    {#if phase === "play"}
      <button class="press" onpointerdown={(e) => { if (e.button === 0) press(); }} aria-label="Hazard: press here or press Space"></button>
      {#if count}<div class="count" out:fade={{ duration: 120 }}><b>{count}</b>{#if broken}<span>The clip starts again.</span>{/if}</div>{/if}
      <div class="flags" aria-hidden="true">{#each clicks as t (t)}<i>{@render flag()}</i>{/each}</div>
    {/if}
  </div>

  {#if moving}
    <div class="under">
      <span class="meta">{phase === "again" ? "Second look, the hazard has a ring" : all ? `Clip ${at + 1} of ${list.length}` : "One clip to try"}</span>
      <button class="btn" onclick={halt}>{phase === "again" ? "Back to the points" : "Stop"}</button>
    </div>
  {:else}
    <div class="panel card float" bind:this={panel} tabindex="-1" in:fade={{ duration: 150 }}>
      {#if phase === "start"}
        <h2>Hazard perception</h2>
        <ol>
          <li>You look out of a moving car, without sound.</li>
          <li>Press the picture{phone.current ? "" : " or Space"} as soon as something starts to make you slow down or steer.</li>
          <li>An early press gives 5 points, a late one 1, and pressing all the time gives 0.</li>
        </ol>
        <div class="acts">
          {#if done.length && done.length < list.length}<button class="btn pri" onclick={() => { at = done.length; play(); }}>Go on with clip {done.length + 1}</button>{/if}
          <button class="btn" class:pri={!(done.length && done.length < list.length)} onclick={every}>{done.length && done.length < list.length ? "Start all again" : `All ${CLIPS.length} clips`}</button>
          <button class="btn" onclick={one}>One clip</button>
          <button class="btn quiet" onclick={onclose}>Close</button>
        </div>
      {:else if phase === "result" && last}
        <div class="top">
          <p class="points"><b>{sum(last.points)}</b> of {last.points.length * 5} points</p>
          <h2>{last.clip.title}</h2>
        </div>
        <div class="line" role="img" aria-label="The line of the clip. {last.clip.hazards.map((h, i) => `Hazard from ${h.from.toFixed(1)} to ${h.to.toFixed(1)} seconds, ${last.points[i]} points`).join('. ')}. Clicks: {last.clicks.map((t) => t.toFixed(1)).join(', ') || 'none'}.">
          {#each last.clip.hazards as h, i (h.from)}
            {#each parts(h) as p (p.points)}
              {@const a = onLine(p.from, last.clip.length, last.clip.hazards)}
              <span class="part" class:hit={last.points[i] === p.points} style:left={pc4(a)} style:width={pc4(onLine(p.to, last.clip.length, last.clip.hazards) - a)}>{p.points}</span>
            {/each}
          {/each}
          {#each last.clicks as t (t)}<i style:left={pc4(onLine(t, last.clip.length, last.clip.hazards))}>{@render flag()}</i>{/each}
        </div>
        <div class="ends meta"><span>0 s</span><span>{last.clip.length} s</span></div>
        {#if last.pattern}<p class="say">Too many clicks, or clicks in an even beat. The real test gives 0 for that.</p>
        {:else}{#each last.clip.hazards as h, i (h.from)}<p class="say">{last.clip.hazards.length > 1 ? `Hazard ${i + 1}: ` : ""}{says(last, i)}</p>{/each}{/if}
        <p class="what">{last.clip.what}</p>
        <div class="acts">
          <button class="btn pri" onclick={all ? next : one}>{!all || at + 1 < list.length ? "Next clip" : "See the total"}</button>
          <button class="btn" onclick={again}>Watch again</button>
          {#if !all}<button class="btn quiet" onclick={() => { phase = "start"; done = []; now = 0; }}>Back</button>{/if}
        </div>
      {:else if phase === "end"}
        <p class="points"><b>{points}</b> of {OF} points</p>
        <div class="mark" role="img" aria-label="You have {pc(share)}, the pass mark is {pc(PASS)}">
          <span style:transform="scaleX({share})"></span><i style:left={pc(PASS)}></i><em class="meta" style:left={pc(PASS)}>Pass mark {pc(PASS)}</em>
        </div>
        <p class="what">You have {pc(share)}. The real test asks for 44 of 75 points, which is {pc(PASS)}.</p>
        <ul>{#each done as d (d.clip.id)}<li><span>{d.clip.title}</span><b>{sum(d.points)}{d.points.length > 1 ? ` of ${d.points.length * 5}` : ""}</b></li>{/each}</ul>
        <p class="say">These clips are drawings. They train your eye and your timing, but the real test shows other clips, so watch the official free ones too.</p>
        <div class="acts">
          <button class="btn pri" onclick={() => openLink(OFFICIAL)}>Open the official clips</button>
          <button class="btn" onclick={every}>Start all again</button>
          <button class="btn quiet" onclick={onclose}>Close</button>
        </div>
      {/if}
    </div>
  {/if}
</section>

<style>
  /* The picture is as wide as the page allows and still fits the window. On a wide page a panel lies over the still picture; on a phone it stands under it. */
  .hazard { display: grid; grid-template-columns: minmax(0, 1fr); justify-items: center; width: 100%; max-width: max(320px, calc((100dvh - 184px) * 1.6)); margin-inline: auto; }
  .stage { grid-area: 1 / 1; align-self: start; position: relative; width: 100%; aspect-ratio: 16 / 10; border-radius: var(--radius); overflow: hidden; background: var(--card-2); isolation: isolate; }
  .stage::after { content: ""; position: absolute; inset: 0; background: var(--scrim); opacity: 0.8; transition: opacity 200ms var(--ease-out); pointer-events: none; }
  .stage.moving::after { opacity: 0; }
  canvas { display: block; width: 100%; height: 100%; }
  .press { position: absolute; inset: 0; z-index: 1; width: 100%; height: 100%; padding: 0; border: 0; background: none; cursor: crosshair; touch-action: none; user-select: none; }
  .press:focus-visible { outline-offset: -4px; }
  .count { position: absolute; inset: 0; z-index: 2; display: grid; place-content: center; justify-items: center; gap: 6px; pointer-events: none; }
  .count b { display: grid; place-content: center; width: 112px; height: 112px; border-radius: 50%; background: var(--card); color: var(--ink); font-family: var(--serif-clock); font-size: 72px; font-weight: 400; line-height: 1; box-shadow: var(--shadow-float); }
  .count span { padding: 4px 14px; border-radius: 999px; background: var(--card); font-size: 15px; font-weight: 600; }
  .flags { position: absolute; z-index: 2; left: 2%; right: 2%; bottom: 1.5%; display: flex; gap: 6px; pointer-events: none; }
  .flags i { width: clamp(14px, 2.4%, 24px); flex: none; animation: plant 160ms var(--ease-out); }
  @keyframes plant { from { opacity: 0; transform: translateY(-8px); } }
  svg { display: block; width: 100%; overflow: visible; fill: none; stroke: #f7f4ea; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  svg .cloth { fill: #e0241f; stroke: #e0241f; stroke-width: 1; }
  .under { display: flex; align-items: center; justify-content: space-between; gap: 12px; width: 100%; margin-top: 12px; min-height: 44px; }
  .under .meta { min-width: 0; font-size: 15px; }

  .panel { grid-area: 1 / 1; align-self: center; z-index: 3; display: grid; gap: 12px; width: min(600px, calc(100% - 48px)); margin-block: 24px; padding: 26px 30px; outline: none; }
  h2 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; }
  p { margin: 0; text-wrap: pretty; }
  ol { display: grid; gap: 6px; margin: 0; padding-left: 1.3em; font-size: 16px; line-height: 1.4; }
  ol li::marker { color: var(--accent); font-weight: 700; }
  .acts { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 8px; }
  .quiet { margin-left: auto; }
  .top { display: flex; align-items: baseline; flex-wrap: wrap; justify-content: space-between; gap: 2px 16px; }
  .points { font-size: 16px; color: var(--ink-soft); }
  .points b { margin-right: 2px; font-family: var(--serif); font-size: 54px; font-weight: 400; line-height: 1; color: var(--ink); }
  .top h2 { font-size: 16px; font-weight: 600; color: var(--ink-soft); }
  .line { position: relative; height: 34px; margin-top: 26px; }
  .line::before { content: ""; position: absolute; inset: 15px 0 auto; height: 4px; border-radius: 2px; background: var(--card-line); }
  .part { position: absolute; top: 0; bottom: 0; display: grid; place-content: center; border-radius: var(--radius-sm); border: 1px solid var(--glass-edge); background-clip: padding-box; background: color-mix(in oklab, var(--accent) 16%, var(--card)); font-size: 15px; font-weight: 700; color: var(--ink); }
  .part.hit { background: var(--accent); color: var(--accent-ink); }
  .line i { position: absolute; top: -21px; width: 15px; margin-left: -3px; }
  .line svg { stroke: var(--ink); }
  .ends { display: flex; justify-content: space-between; margin-top: -8px; }
  .say { font-size: 15.5px; color: var(--ink-soft); }
  .what { font-size: 16.5px; line-height: 1.4; }
  .mark { position: relative; height: 14px; margin: 4px 0 24px; border-radius: 7px; background: var(--card-line); }
  .mark span { position: absolute; inset: 0; border-radius: 7px; background: var(--accent); transform-origin: 0 50%; }
  .mark i { position: absolute; top: -5px; width: 2px; height: 24px; margin-left: -1px; background: var(--ink); }
  .mark em { position: absolute; top: 21px; font-style: normal; white-space: nowrap; transform: translateX(-50%); }
  ul { columns: 2; column-gap: 28px; margin: 0; padding: 0; list-style: none; font-size: 15px; }
  li { break-inside: avoid; }
  ul li { display: flex; justify-content: space-between; gap: 12px; padding: 3px 0; }
  ul span { min-width: 0; overflow-wrap: anywhere; }
  ul b { white-space: nowrap; font-variant-numeric: tabular-nums; }

  @media (max-width: 720px) {
    .stage { border-radius: 16px; }
    .stage::after { display: none; }
    .panel { grid-area: 2 / 1; width: 100%; margin-block: 12px 0; padding: 18px; }
    .count b { width: 84px; height: 84px; font-size: 54px; }
    .acts .btn { flex: 1 1 auto; }
    .quiet { margin-left: 0; }
    ul { columns: 1; }
  }
</style>
