<!-- Your board, opened from Plan: words and photos in vision.md and vision\, pinned where the owner put them (projects/pinboard.ts). -->
<script lang="ts">
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { wrap } from "$lib/art/letters";
  import { keepFresh } from "$lib/lists.svelte";
  import type { Clip } from "$lib/media/library";
  import PhotoPick from "$lib/media/PhotoPick.svelte";
  import { phone } from "$lib/phone";
  import { vision } from "$lib/plan-lists.svelte";
  import { addFromPhotos, addPhoto } from "$lib/projects";
  import { arrange, chance, depth, kept, NARROW, noteBox, printBox, seed, turnOf, WIDE, type Place } from "$lib/projects/pinboard";
  import Pinned, { type Piece } from "$lib/projects/Pinned.svelte";
  import { takeFocus } from "$lib/run";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Unsaved from "$lib/Unsaved.svelte";

  keepFresh(vision);
  const draft = vision.draft;
  const data = $derived(vision.shown);
  let typing = $state(!!draft.text);
  let sure = $state(""); // the piece waiting for a yes
  let pick: HTMLInputElement;
  let choosing = $state(false);
  const fromPhotos = (c: Clip) => { choosing = false; vision.photo(() => addFromPhotos(c.path, c.key)); };

  function addText(e: SubmitEvent) {
    e.preventDefault();
    sure = "";
    if (draft.text.trim()) vision.add(draft.take().text);
  }
  function upload() {
    const f = pick.files?.[0];
    pick.value = "";
    if (!f) return;
    if (f.size > 8 * 1024 * 1024) { vision.problem = "That photo is over 8 MB"; return; }
    const r = new FileReader();
    r.onload = () => vision.photo(() => addPhoto(f.name, f.name.replace(/\.[^.]*$/, ""), String(r.result).split(",")[1] ?? ""));
    r.onerror = () => (vision.problem = "Could not read that photo");
    r.readAsDataURL(f);
  }

  // A phone gets a board half as wide and hangs the pieces by itself: the saved places are those of the wide one.
  const wide = $derived(phone.current ? NARROW : WIDE);
  const LEAD = "word of the year";
  const pieces = $derived.by((): Piece[] => {
    const out: Piece[] = [];
    if (data.word) {
      const l = wrap(data.word), k = Math.min(1.25, (phone.current ? 520 : 720) / l.w);
      out.push({ key: LEAD, what: LEAD, text: data.word, photo: null, lead: l.rows, w: Math.round(l.w * k), h: Math.round(l.h * k) + 40 });
    }
    for (const { key, it: t } of vision.rows(data.tiles)) {
      const what = t.photo ? `vision/${t.photo}` : t.text;
      out.push({ key, what, text: t.text, photo: t.photo, ...(t.photo ? printBox(t.size ? t.size[0] / t.size[1] : 4 / 3, what, !!t.text, phone.current ? 0.62 : 1) : noteBox(t.text)) });
    }
    return out;
  });
  // With no photo two empty places say what could hang there.
  const GAPS = [{ what: "a photo of a place", w: 330, h: 244 }, { what: "a photo of a person", w: 244, h: 300 }]; // 14 of it is air, all round
  const gaps = $derived(vision.loaded && !data.tiles.some((t) => t.photo) ? GAPS : []);
  let moved = $state.raw<Place[] | null>(null); // a place that the keys gave, until it is saved
  const at = $derived.by(() => {
    const all = arrange([...pieces, ...gaps], phone.current ? [] : (moved ?? data.places), wide);
    if (!all.length || (pieces.length && !phone.current)) return all;
    // A phone, and a board with nothing on it: the whole hangs in the middle.
    const right = Math.max(...all.map((a, i) => a.x + [...pieces, ...gaps][i].w)), left = Math.min(...all.map((a) => a.x));
    return all.map((a) => ({ ...a, x: a.x + (wide - right - left) / 2, y: a.y + (phone.current ? 0 : 70) }));
  });
  const high = $derived(Math.max(depth([...pieces, ...gaps], at), phone.current ? 0 : 520));

  let board = $state<HTMLElement>();
  const unit = () => (board?.offsetWidth ?? wide) / wide;
  /** Piece `i` gets a new place and hangs in front of the others. */
  function put(i: number, x: number, y: number): Place[] {
    const p = pieces[i], to = { x: Math.max(-20, Math.min(wide - p.w + 20, x)), y: Math.max(0, y), z: 1e6 };
    return kept(pieces, pieces.map((_, k) => (k === i ? to : at[k])));
  }
  let wait = 0;
  const save = () => { clearTimeout(wait); if (moved) vision.hang(moved); moved = null; };
  function nudge(i: number, dx: number, dy: number) {
    moved = put(i, at[i].x + dx, at[i].y + dy);
    clearTimeout(wait);
    wait = window.setTimeout(save, 500);
  }
  $effect(() => save); // the page can go before the keys rest
  function remove(key: string) {
    sure = "";
    // The others stay where they hang, also one with the same words.
    const what = pieces.find((p) => p.key === key)?.what, twin = pieces.some((p) => p.key !== key && p.what === what);
    if (!phone.current && (twin || !data.places.length)) {
      const stay = pieces.flatMap((p, k) => (twin && p.key === key ? [] : [{ p, a: at[k] }]));
      vision.hang(kept(stay.map((s) => s.p), stay.map((s) => s.a)));
    }
    vision.remove(key);
  }

  // The cork: flecks in two sheets of different sizes, so the eye finds no pattern. Always the same.
  const r = chance(seed("cork"));
  const FLECKS = [[293, 241], [383, 337]].map(([w, h]) => ({ w, h, d: Array.from({ length: (w * h) / 4200 }, () => { const x = 6 + r() * (w - 12), y = 6 + r() * (h - 12), a = r() * 6.3, l = 2 + r() * 3.5; return `M${x.toFixed(1)} ${y.toFixed(1)}l${(Math.cos(a) * l).toFixed(1)} ${(Math.sin(a) * l).toFixed(1)}`; }).join("") }));
</script>

<svelte:window onkeydown={(e) => { if (e.key === "Escape" && !e.defaultPrevented) { typing = false; sure = ""; } }} />

<header class="page-head">
  <div class="say"><h1 class="page-title rise" style="--d: 40ms">Vision board</h1></div>
  <div class="acts rise" style="--d: 70ms">
    <a class="btn" href="/plan">Back to Plan</a>
    <button class="btn" onclick={() => (typing = !typing)} aria-expanded={typing}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>Words</button>
    <button class="btn pri" onclick={() => (choosing = true)} aria-haspopup="dialog"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>Photo</button>
    <input bind:this={pick} type="file" accept="image/*" hidden onchange={upload} aria-label="Choose a photo" />
  </div>
  <HeadArt name="empty/magpie" />
</header>

{#if choosing}
  <PhotoPick onpick={fromPhotos} onclose={() => (choosing = false)} onfile={() => { choosing = false; pick.click(); }} />
{/if}

{#if typing}
  <form class="card make" data-tell="Short words that you want to see often." onsubmit={addText}>
    <input data-prose bind:value={draft.text} placeholder="Slow mornings. Strong body." aria-label="Words for the board" use:takeFocus />
    <button class="btn pri" disabled={!draft.text.trim()}>Add</button>
  </form>
{/if}

<Unsaved list={vision} />

{#if vision.loaded}
  <div class="hang rise" style="--d: 100ms" style:--wide={wide}>
    <div class="board art" bind:this={board} style:height="calc({high} * var(--u))" data-tell="Your words and photos, each piece can be dragged to another place.">
      <svg class="cork" aria-hidden="true">{#each FLECKS as f, k (k)}<defs><pattern id="flecks{k}" width={f.w} height={f.h} patternUnits="userSpaceOnUse"><path d={f.d} /></pattern></defs><rect width="100%" height="100%" fill="url(#flecks{k})" />{/each}</svg>
      {#each pieces as p, i (p.key)}
        <Pinned {p} x={at[i].x} y={at[i].y} z={at[i].z} {unit} still={phone.current} sure={sure === p.key} onask={() => (sure = p.key)} onkeep={() => (sure = "")} onremove={() => remove(p.key)}
          onmove={(x, y) => { moved = put(i, x, y); save(); }} onnudge={(dx, dy) => nudge(i, dx, dy)} />
      {/each}
      {#each gaps as g, k (g.what)}{@const a = at[pieces.length + k]}
        <button class="gap" style:width="calc({g.w - 28} * var(--u))" style:height="calc({g.h - 28} * var(--u))" style:transform="translate(calc({a.x + 14} * var(--u)), calc({a.y + 14} * var(--u))) rotate({turnOf(g.what)}deg)" onclick={() => (choosing = true)} aria-haspopup="dialog">
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>{g.what}
        </button>
      {/each}
    </div>
  </div>
{:else}
  <Skeleton id="vision" cards={6} lines={3} h={420} />
{/if}

<style>
  .page-head { --under: 18px; margin-bottom: var(--under); }
  .make { display: flex; gap: 10px; padding: 10px 10px 10px 18px; margin-bottom: 14px; align-items: center; transform-origin: top right; }
  .make input { flex: 1; min-width: 0; border: 0; background: none; }
  .make:focus-within { outline: 2px solid color-mix(in oklab, var(--accent) 55%, transparent); outline-offset: 1px; }
  .make input:focus-visible { outline: none; box-shadow: none; }

  .hang { container-type: inline-size; }
  .board {
    --u: calc(100cqw / var(--wide));
    --on-board: oklch(from var(--art-g2) calc(0.3 + var(--art-dark) * 0.58) 0.045 h);
    --frame: oklch(from var(--art-g2) calc(0.55 - var(--art-dark) * 0.12) 0.075 calc(h - 10));
    position: relative; isolation: isolate; overflow: hidden; border-radius: 22px;
    background: oklch(from var(--art-g2) calc(0.8 - var(--art-dark) * 0.5) calc(0.062 - var(--art-dark) * 0.03) calc(h - var(--art-dark) * 22));
    box-shadow: var(--shadow);
  }
  .board::after { content: ""; position: absolute; inset: 0; border-radius: inherit; border: calc(9 * var(--u)) solid var(--frame); box-shadow: inset 0 3px 0 var(--art-s); pointer-events: none; }
  .cork { position: absolute; inset: 0; width: 100%; height: 100%; }
  .cork path { fill: none; stroke: var(--on-board); stroke-width: 2.2; stroke-linecap: round; opacity: 0.2; }
  .gap { position: absolute; left: 0; top: 0; display: grid; place-content: center; justify-items: center; gap: 6px; padding: 12px; border: 2px dashed color-mix(in oklab, var(--on-board) 60%, transparent); border-radius: calc(8 * var(--u)); color: var(--on-board); font-size: max(14px, calc(20 * var(--u))); line-height: 1.2; transition: transform 300ms var(--ease-out); }
  .gap svg { width: 24px; fill: none; stroke: currentColor; stroke-width: 1.4; stroke-linecap: round; }
  @media (hover: hover) and (pointer: fine) { .gap:hover { background: color-mix(in oklab, var(--on-board) 8%, transparent); } }
  @media (max-width: 720px) {
    .page-head { --under: 14px; }
    .acts .btn { padding-inline: 12px; }
  }
</style>
