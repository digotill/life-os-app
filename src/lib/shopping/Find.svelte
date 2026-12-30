<script module lang="ts">
  import { Online } from "$lib/mind/online.svelte";
  import { loose } from "$lib/shell/loose";
  import type { Option } from "./shopping";
  /** One question for each album. It goes on, and its words stay, while another page shows. */
  class Asked { open = $state(false); wish = $state(""); sent = ""; online: Online<Option>; constructor(a: string) { this.online = new Online(`shopping ${a}`); } }
  const all = new Map<string, Asked>();
  const of = (a: string) => { let x = all.get(a); if (!x) all.set(a, (x = new Asked(a))); return x; };
  loose.add(() => [...all.values()].find((x) => x.wish.trim() && x.wish.trim() !== x.sent)?.wish ?? "", "find",
    () => [...all].filter(([, x]) => x.wish.trim() && x.wish.trim() !== x.sent).map(([a, x]) => [a, x.wish]), (v: [string, string][]) => { for (const [a, w] of v) Object.assign(of(a), { wish: w, open: true }); });
</script>

<!-- "Find it for me": he says what he looks for, and Claude gives options from the shops, the best first (shopping/find.rs). Each goes on
     the list with one press, or opens in its shop. Nothing is bought here. -->
<script lang="ts">
  import { calm } from "$lib/claude";
  import { openLink } from "$lib/home/home";
  import { takeFocus } from "$lib/run";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import Unfold from "$lib/ui/Unfold.svelte";
  import { priced } from "./shop-logic";
  import { findFor, type Typed } from "./shopping";

  let { album, onadd }: { album: string; /** false: it is not on the list */ onadd: (t: Typed) => Promise<boolean> } = $props();
  // svelte-ignore state_referenced_locally
  const me = of(album), ask = me.online;
  let problem = $state(""), adding = $state("");
  function find(e?: Event) {
    e?.preventDefault();
    if (!me.wish.trim() || ask.busy) return;
    me.sent = me.wish.trim();
    ask.run((id) => findFor(id, album, me.wish));
  }
  async function add(o: Option) {
    if (adding) return;
    adding = o.link;
    if (await onadd({ name: o.name, price: o.price, link: o.link, why: o.why })) ask.items = ask.items.filter((x) => x !== o);
    adding = "";
  }
  const keys = (e: KeyboardEvent) => { if (e.key === "Enter" && !e.shiftKey && !e.isComposing) find(e); };
</script>

<div class="find">
  <button class="btn sm" aria-expanded={me.open} onclick={() => (me.open = !me.open)}>Find it for me</button>
  <Unfold open={me.open}>
    <form class="box" onsubmit={find}>
      <textarea bind:value={me.wish} oninput={() => ask.problem && ask.clear()} rows="1" onkeydown={keys} aria-label="What Claude looks for" placeholder="A desk lamp with a warm light, under £40" use:takeFocus={me.open && !me.wish}></textarea>
      <button class="btn pri" disabled={ask.busy || !me.wish.trim()}>Find options</button>
    </form>
    <p class="soft">Claude gets these words{album ? " and the name of the album" : ""}. It looks in the shops and buys nothing.</p>
    {#if ask.busy}
      <div class="line" role="status"><b>{ask.doing}</b><span class="soft">{ask.secs < 20 ? "This takes about a minute." : `${ask.secs} seconds so far. You can leave the page.`}</span><button class="btn sm" onclick={() => ask.stop()}>Stop</button></div>
    {:else if ask.problem}
      <div class="line" role="alert"><p class:bad={!calm(ask.problem)}>{ask.problem}</p><KeyLink problem={ask.problem} /></div>
    {:else if ask.done}
      <div class="line"><p>{ask.note}</p><button class="btn sm" onclick={() => ask.clear()}>Clear</button></div>
      <ol>
        {#each ask.items as o, i (o.link + o.name)}
          <li>
            <span class="n">{i + 1}</span>
            <div class="txt"><b>{o.name}</b><span class="from">{[o.shop, o.state].filter(Boolean).join(", ")}</span><span>{o.why}</span>{#if o.but}<span class="soft">{o.but}</span>{/if}</div>
            <span class="price" class:none={!o.price}>{o.price ? priced(o.price) : "Price in the shop"}</span>
            <span class="acts"><button class="btn sm pri" disabled={!!adding} onclick={() => add(o)}>{adding === o.link ? "Adding" : "Add to the list"}</button><button class="btn sm" onclick={() => openLink(o.link).catch((e) => (problem = String(e)))}>Open the shop</button></span>
          </li>
        {/each}
      </ol>
    {/if}
    {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
  </Unfold>
</div>

<style>
  .find { margin-top: 12px; }
  .box { display: flex; align-items: flex-end; gap: 10px; margin-top: 10px; padding: 8px 8px 8px 18px; border-radius: 24px; background: var(--hover); }
  .box:focus-within { outline: 2px solid color-mix(in oklab, var(--accent) 55%, transparent); outline-offset: 1px; }
  textarea { flex: 1; min-width: 0; min-height: 38px; max-height: 180px; padding: 6px 0; border: 0; background: none; box-shadow: none; outline: none; font-size: 17px; line-height: 1.45; }
  textarea:focus-visible { outline: none; } /* the ring goes around the whole field */
  p { margin: 0; overflow-wrap: anywhere; }
  .soft { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .box + .soft { margin: 6px 18px 0; }
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 14px; min-height: 48px; margin-top: 8px; padding: 0 18px; }
  .line p { flex: 1 1 260px; font-weight: 600; }
  .line :global(.btn) { flex: none; }
  .bad { color: var(--bad); }
  ol { display: grid; margin: 0; padding: 0 0 8px; list-style: none; }
  li { display: grid; grid-template-columns: 34px minmax(0, 1fr) auto; gap: 4px 14px; padding: 14px 18px; border-top: 1px solid var(--card-line); }
  .n { font-family: var(--serif); font-size-adjust: none; font-size: 30px; line-height: 1; color: var(--accent); }
  .txt { display: grid; gap: 2px; font-size: 15px; line-height: 1.45; overflow-wrap: anywhere; }
  .txt b { font-size: 17px; }
  .from { font-size: 14px; font-weight: 600; color: var(--accent); }
  .price { font-size: 18px; font-weight: 700; text-align: right; font-variant-numeric: tabular-nums; }
  .price.none { font-size: 14px; font-weight: 400; color: var(--ink-soft); }
  .acts { grid-column: 2 / -1; display: flex; flex-wrap: wrap; gap: 8px; margin-top: 6px; }
  @media (max-width: 720px) {
    .find :global(.btn) { min-height: 44px; }
    .box { flex-wrap: wrap; padding: 10px 12px; }
    textarea { flex: 1 1 100%; min-height: 44px; font-size: 16px; }
    .box .btn { flex: 1; }
    li { grid-template-columns: 26px minmax(0, 1fr); padding: 14px 4px; }
    .price { grid-column: 2; text-align: left; }
    .line, .box + .soft { padding-inline: 4px; margin-inline: 0; }
  }
</style>
