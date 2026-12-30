<!-- Shopping: a wall of albums as in Photos > Albums, and in each one a list of what the owner wants. All in shopping.md.
     Nothing is bought here: "Open the shop" opens the link, "Bought" and "Don't want it any more" keep the day. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { tick } from "svelte";
  import Art from "$lib/art/Art.svelte";
  import { wish } from "$lib/art/names";
  import Paper from "$lib/art/Paper.svelte";
  import { keepFresh } from "$lib/lists.svelte";
  import AlbumWall from "$lib/media/AlbumWall.svelte";
  import Rename from "$lib/media/Rename.svelte";
  import { CoverWay } from "$lib/media/cover-way";
  import { saveAll } from "$lib/mind/autosave";
  import { ymd } from "$lib/plan-logic";
  import { phone } from "$lib/phone";
  import { remember } from "$lib/remember";
  import { closes } from "$lib/shell/first.svelte";
  import { onTheWay, opensAt } from "$lib/shell/new.svelte";
  import Details from "$lib/shopping/Details.svelte";
  import Find from "$lib/shopping/Find.svelte";
  import NextSheet from "$lib/shopping/NextSheet.svelte";
  import OneField from "$lib/shopping/OneField.svelte";
  import Pic from "$lib/shopping/Pic.svelte";
  import Regret from "$lib/shopping/Regret.svelte";
  import Things from "$lib/shopping/Things.svelte";
  import { place } from "$lib/shopping/place";
  import { shop } from "$lib/shopping/shop.svelte";
  import { albumSays, past, priced, sumOf, things, tileSays, onCover, wanted, type Album, type Thing } from "$lib/shopping/shop-logic";
  import type { Pick, Typed } from "$lib/shopping/shopping";
  import { onBack } from "$lib/ui/back";
  import Select from "$lib/ui/Select.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Unsaved from "$lib/Unsaved.svelte";
  import Fold from "$lib/wellbeing/Fold.svelte";

  type Cover = { key: string; name: string; photo: string };
  const kept = remember("shopping", () => ({ album, typed }));
  let album: string = $state(kept.album ?? "");
  let typed: string = $state(kept.typed ?? "");
  let openId = $state("");
  let nameFirst = $state(false); // a picture was pasted: the cursor goes to its name
  let leaving = $state(false); // the question before an album with things goes
  let goesTo = $state("");
  let width = $state(0);

  keepFresh(shop);

  const albums = $derived(shop.shown.albums.filter((a) => a.role !== "groceries")); // that list stands on Meals
  const names = $derived(albums.map((a) => a.name));
  /** By its name, or by what it does: a link finds the clothes under any name. */
  const now = $derived(albums.find((a) => a.name === album) ?? (album ? albums.find((a) => a.role === album.toLowerCase()) : undefined));
  const title = $derived(now?.name ?? "");
  const groceries = $derived(shop.shown.albums.find((a) => a.role === "groceries"));
  const list = $derived(now ? wanted(now) : []);
  const gone = $derived(now ? past(now) : []);

  // ---- The wall ----
  const coverOf = (t: Thing): Cover => ({ key: t.id, name: t.name, photo: t.photo });
  const tiles = $derived(albums.map((a) => { const pics = onCover(a).map(coverOf); return { name: a.name, says: tileSays(a), pics, cover: pics[0] }; }));
  const roleOf = (name: string) => shop.shown.albums.find((a) => a.name === name)?.role ?? "";
  /** The albums for a thing that has none yet: the one its name fits first. Groceries take no more than a name. */
  function choices(t: Thing) {
    const plain = !t.link && !t.photo && !t.price && groceries, fits = place(t.name, shop.shown.albums);
    const all = [...names, ...(plain ? [groceries!.name] : [])], best = fits.groceries ? (plain ? groceries!.name : "") : fits.album;
    return { best, all: best ? [best, ...all.filter((n) => n !== best)] : all };
  }
  const file = (t: Thing, name: string) => (roleOf(name) === "groceries" ? shop.toGroceries(t.id, name) : shop.move(t.id, name));

  // ---- One album ----
  let inside = $state<HTMLElement>();
  const wide = $derived(width >= 1080);
  const chosen = $derived([...(now ? list : shop.shown.loose)].find((t) => t.id === openId) ?? (wide && now ? list[0] : undefined));
  async function open(id: string) { if (id !== openId && (await saveAll())) { nameFirst = false; openId = id; } }
  const way = new CoverWay(true);
  /** Opens an album, out of its cover. "" goes back to the wall, and it goes into its cover. */
  async function openAlbum(name: string) {
    if (!(await saveAll())) return;
    const land = (name ? !now : now) ? way.leave(name || title, !!name, inside) : undefined;
    album = name;
    openId = typed = shop.said = "";
    leaving = false;
    await tick();
    if (album === name) land?.(inside);
  }
  const back = () => openAlbum("");
  $effect(() => (now ? onBack(back) : undefined));
  $effect(() => (openId && (phone.current || !wide) ? onBack(() => saveAll().then((ok) => ok && void (openId = ""))) : undefined));
  $effect(() => (leaving ? onBack(() => (leaving = false)) : undefined));
  closes(() => now || openId || leaving, () => { leaving = false; return openAlbum(""); });
  opensAt("album", (name) => {
    // The groceries went to Meals, and an old link leads there. After the line that cleans the address.
    if (name === "Groceries" || roleOf(name) === "groceries") return void Promise.resolve().then(() => { if (!onTheWay()) goto("/wellbeing/meals?side=groceries", { replaceState: true }); });
    album = name; openId = "";
  });
  /** A place on the wall as one in the file, where the album of the groceries stands too. */
  const inFile = (name: string, to: number) => { const near = albums.filter((a) => a.name !== name)[Math.max(0, to - 1)]; return near ? shop.shown.albums.filter((a) => a.name !== name).indexOf(near) + (to ? 1 : 0) : 0; };
  const newAlbum = async (name: string) => { const made = await shop.addAlbum(name); await openAlbum(made); };
  async function rename(to: string) { const name = await shop.renameAlbum(title, to); album = name; }

  async function put(t: Typed) {
    const id = await shop.add(now?.name ?? "", t);
    const there = id && shop.albumOf(id);
    if (!id || there !== title) return;
    if (wide || shop.said) openId = id;
    // What came as a picture, or from a shop that says nothing, still needs its name.
    if (t.link) await shop.reads.get(id);
    if (!t.name && !openId && shop.find(id)?.unnamed && shop.albumOf(id) === title) { nameFirst = !!t.photo; openId = id; }
  }
  /** An option of Claude goes on the list. False when it is there already or could not be saved. */
  const found = async (t: Typed) => { const id = await shop.add(now?.name ?? "", t); return !!id && shop.albumOf(id) === title && !shop.said; };
  async function picture(photo: string) {
    if (!chosen) return false; // the thing whose card stands there, also when nobody pressed it
    await shop.set(chosen.id, { photo });
    return true;
  }
  /** Bought and let go have the day of today, also after midnight. */
  const day = () => ymd(new Date());
  async function end(t: Thing, how: "got" | "let") {
    if (!(await saveAll())) return;
    if (openId === t.id) openId = "";
    if (how === "let") shop.letGo(t.id, day()); else shop.got(t.id, day());
  }
  async function away(t: Thing) { if (openId === t.id) openId = ""; shop.remove(t.id); }
  async function carry(t: Thing, to: string) { if (await saveAll()) { openId = ""; if (now) shop.move(t.id, to); else file(t, to); } }

  const slots = $derived(albums.filter((a) => a.name !== title).map((a, i) => ({ value: String(i + 1), label: `After ${a.name}` })));
  const slot = $derived(String(albums.findIndex((a) => a.name === title)));
  /** An empty album goes at once. For things the owner says where they go. Both have Undo. */
  function askDelete() {
    if (!now) return;
    const full = now.things.length;
    if (!full) return drop("");
    goesTo = names.find((n) => n !== title) ?? "";
    leaving = true;
  }
  function drop(to: string) { const name = title; leaving = false; album = openId = ""; shop.removeAlbum(name, to); }

  // ---- Before buying ----
  let asked = $state<Thing | null>(null); // as it stood when it was asked: a reload under the answer changes nothing in it
  let next = $state("");
  async function regret(t: Thing) { if (await saveAll()) asked = shop.find(t.id) ?? null; }
  const everything = () => [shop.shown.loose, ...albums.map((a) => a.things)].flat();
  async function whatNext() { if (await saveAll()) next = [day(), ...everything().map((t) => t.raw)].join("\n"); }
  const picked = (p: Pick) => { const t = everything().find((t) => t.raw === p.raw); return t && { t, role: roleOf(p.album) }; };
  async function openPick(p: Pick) {
    next = "";
    if (p.album) await openAlbum(p.album);
    openId = picked(p)?.t.id ?? "";
    await tick();
    document.querySelector(`[data-row="${openId}"]`)?.scrollIntoView({ block: "center" });
  }

  const inIt = $derived(now ? now.things.length : 0);
  const all = $derived([...wanted({ things: shop.shown.loose }), ...albums.flatMap(wanted)]);
  const wall = $derived(sumOf(all));
  const count = $derived(all.length);
</script>

{#snippet face(a: { name: string; pics?: Cover[] })}
  {@const role = roleOf(a.name)}
  {#if a.pics?.length}
    <span class="face" data-n={a.pics.length}>{#each a.pics as p (p.key)}<span><Pic name={p.name} photo={p.photo} {role} whole={a.pics.length === 1} bright /></span>{/each}</span>
  {:else}<Paper kind={role === "clothes" ? "wear-dress" : wish(a.name) || "thing"} name={a.name} many whole />{/if}
{/snippet}

{#snippet details(t: Thing, beside: boolean)}
  <Details {t} wide={beside} first={nameFirst && openId === t.id} role={now?.role} album={now?.name ?? ""} albums={now ? names : choices(t).all} onmove={(to) => carry(t, to)} ongot={() => end(t, "got")} onlet={() => end(t, "let")} onremove={() => away(t)} onask={t.unnamed ? undefined : () => regret(t)} />
{/snippet}

{#snippet bought()}
  {#if gone.length}
    <div class="past">
      {#key title}
        <Fold name="Done with" hint={[gone.filter((t) => t.state === "got").length, gone.filter((t) => t.state === "let").length].map((n, i) => (n ? `${n} ${i ? "not wanted" : "bought"}` : "")).filter(Boolean).join(", ")}>
          <ul>
            {#each gone as t (t.id)}
              <li>
                <span class="mini art-host"><Pic name={t.name} photo={t.photo} role={now?.role} /></span>
                <span class="what"><b>{t.name}</b><span>{t.state === "got" ? "Bought" : "Not wanted"}{t.on ? ` ${new Date(`${t.on}T12:00`).toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric" })}` : ""}</span></span>
                {#if t.price}<span class="paid">{priced(t.price)}</span>{/if}
                <button class="btn sm more" aria-label="Want it again: {t.name}" onclick={() => shop.wantAgain(t.id)}>Want it again</button>
                <button class="x" aria-label="Delete {t.name}" onclick={() => away(t)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg></button>
              </li>
            {/each}
          </ul>
        </Fold>
      {/key}
    </div>
  {/if}
{/snippet}

{#snippet tools()}
  <span class="right">
    {#if slots.length}<Select class="sm" value={slot} label="Place of {title} on the wall" options={[{ value: "0", label: "First on the wall" }, ...slots]} onchange={(v) => shop.moveAlbum(title, inFile(title, Number(v)))} />{/if}
    <button class="btn sm" aria-expanded={leaving} onclick={() => (leaving ? (leaving = false) : askDelete())}>Delete album</button>
  </span>
{/snippet}
{#snippet asks()}
  <div class="card leave" role="group" aria-label="What happens to the things in {title}?">
    <p><b>{things(inIt)} in {title}.</b> Where {inIt === 1 ? "does it" : "do they"} go?</p>
    <div>
      {#if goesTo}<Select bind:value={goesTo} label="Album for the things" options={names.filter((n) => n !== title)} /><button class="btn pri" onclick={() => drop(goesTo)}>Move {inIt === 1 ? "it" : "them"}, delete {title}</button>{/if}
      <button class="btn" onclick={() => drop("")}>Delete {inIt === 1 ? "it" : "them"} too</button>
      <button class="btn" onclick={() => (leaving = false)}>Keep {title}</button>
    </div>
  </div>
{/snippet}

<Unsaved list={shop} />

{#if !now}
  <header class="page-head">
    <div>
      <h1 class="page-title rise">What you want</h1>
      {#if shop.loaded && count}<p class="page-sub num rise" style="--d: 40ms">{things(count)}{wall.all ? `, ${wall.all}` : ""}</p>{/if}
    </div>
    {#if shop.loaded && count}<button class="btn rise" style="--d: 40ms" onclick={whatNext}>What next?</button>{/if}
  </header>
  <OneField bind:text={typed} label="Add something you want" onput={put} onpicture={picture} onfail={(m) => (shop.problem = m)} />
  {#if shop.said}<p class="said" role="status">{shop.said}</p>{/if}
  <Find album="" onadd={found} />
  {#if shop.shown.loose.length}
    <section class="loose" aria-label="Things without an album">
      <Things list={shop.shown.loose} order={false} open={openId} onopen={open}>
        {#snippet under(t)}
          {@const c = choices(t)}
          <div class="into" role="group" aria-label="Which album is {t.name} for?">
            <span class="q">Which album?</span>
            {#each c.all as n (n)}<button class="chip" class:best={n === c.best} onclick={() => file(t, n)}>{n}</button>{/each}
          </div>
          {#if openId === t.id}{@render details(t, false)}{/if}
        {/snippet}
      </Things>
    </section>
  {/if}
  {#if !shop.loaded}<div class="hold"><Skeleton id="shopping-wall" cards={5} min={180} /></div>
  {:else}
    <div class="albums"><AlbumWall cards albums={tiles} {face} empty="No albums yet. Name one here, such as Books." onopen={openAlbum} onnew={newAlbum} onmove={(n, to) => shop.moveAlbum(n, inFile(n, to))} /></div>
  {/if}
{:else}
  <div bind:this={inside}>
  <div class="inside">
    <button class="btn sm" onclick={back}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M9.5 3.5L5 8l4.5 4.5" /></svg>Shopping</button>
    <h2>{#key title}<Rename name={title} onrename={rename} />{/key}</h2>
    {#if list.length}<span class="n">{albumSays(now)}</span>{/if}
    {#if !phone.current}{@render tools()}{/if}
  </div>
  {#if leaving && !phone.current}{@render asks()}{/if}
  <div bind:clientWidth={width}>
      <OneField bind:text={typed} label="Add to {title}" onput={put} onpicture={picture} onfail={(m) => (shop.problem = m)} />
      {#if shop.said}<p class="said" role="status">{shop.said}</p>{/if}
      {#key title}<Find album={title} onadd={found} />{/key}
      {#if list.length}
        <div class="two" class:wide>
          <div class="list">
            <Things {list} {wide} role={now.role} open={chosen?.id ?? ""} onopen={open} onmove={(id, to) => shop.move(id, title, to)} ongot={(t) => end(t, "got")}>
              {#snippet under(t)}{#if !wide && openId === t.id}{@render details(t, false)}{/if}{/snippet}
            </Things>
            {@render bought()}
          </div>
          {#if wide && chosen}<aside class="pane bare" aria-label="The chosen thing">{#key chosen.id}{@render details(chosen, true)}{/key}</aside>{/if}
        </div>
      {:else}
        <div class="none rise"><Art name="empty/wishes" width={180} /><p>Nothing on this list yet.</p></div>
        {@render bought()}
      {/if}
  </div>
  {#if phone.current}<div class="low">{#if leaving}{@render asks()}{/if}{@render tools()}</div>{/if}
  </div>
{/if}

{#if asked}<Regret t={asked} role={now?.role} day={day()} onclose={() => (asked = null)} />{/if}
{#if next}<NextSheet key={next} find={picked} onopen={openPick} onclose={() => (next = "")} />{/if}

<style>
  .said { margin: 12px 2px 0; font-size: 15px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .albums, .hold { margin-top: 32px; }
  /* What is in it, three at most: one large, two beside it. */
  .face { display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr); gap: 3px; width: 100%; height: 100%; }
  .face[data-n="3"] { grid-template: repeat(2, minmax(0, 1fr)) / 1.6fr 1fr; }
  .face[data-n="3"] > :first-child { grid-row: 1 / 3; }
  .face > span { position: relative; min-height: 0; overflow: hidden; }
  .loose { max-width: 980px; margin-top: 20px; }
  .into { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 0 0 18px 80px; }
  .q { margin-right: 4px; font-size: 14.5px; color: var(--ink-soft); }
  .chip { min-height: 36px; padding: 5px 16px; border: 1px solid var(--card-line); border-radius: 999px; background: var(--glass); font-size: 15px; font-weight: 500; overflow-wrap: anywhere; transition: transform 160ms var(--ease-out), background-color 150ms var(--ease-out); }
  .chip.best { border-color: var(--accent); font-weight: 700; color: var(--accent); }
  .chip:active { transform: scale(0.97); }
  .inside { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; margin-bottom: 18px; }
  .inside h2 { margin: 0; min-width: 0; font-size: 25px; font-weight: 700; letter-spacing: -0.015em; }
  .inside .n { font-size: 15.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .right { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-left: auto; }
  .leave { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 20px; margin-bottom: 18px; padding: 14px 18px; }
  .leave p { margin: 0; flex: 1 1 220px; font-size: 15.5px; overflow-wrap: anywhere; }
  .leave div { display: flex; flex-wrap: wrap; gap: 8px; }
  .two { margin-top: 14px; }
  .two.wide { display: grid; grid-template-columns: minmax(0, 1fr) minmax(340px, 400px); gap: var(--between, 48px); align-items: start; }
  aside { position: sticky; top: calc(var(--top) + 12px); padding-top: 12px; }
  .none { display: grid; justify-items: start; gap: 10px; padding: 34px 0 40px; }
  .none p { margin: 0; font-size: 17px; font-weight: 600; }
  .past { margin-top: 26px; }
  :global(html[data-bg="pic"]) .past :global(.pane.bare) { margin-inline: 0; } /* the list over it stands at the edge */
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: grid; grid-template-columns: 44px minmax(0, 1fr) auto auto 28px; align-items: center; gap: 14px; min-height: 60px; }
  .mini { position: relative; width: 44px; height: 44px; border-radius: 12px; overflow: hidden; background: var(--hover); }
  .what { min-width: 0; display: grid; }
  .what b { font-size: 15.5px; font-weight: 600; overflow-wrap: anywhere; }
  .what span { font-size: 14px; color: var(--ink-soft); }
  .more { grid-column: 4; }
  .paid { grid-column: 3; font-family: var(--serif); font-size-adjust: none; font-size: 19px; color: var(--ink-soft); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .x { grid-column: 5; position: relative; display: grid; place-items: center; width: 28px; height: 28px; border-radius: 50%; color: var(--ink-faint); opacity: 0; transition: opacity 150ms var(--ease-out), background-color 150ms var(--ease-out); }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  li:hover .x, .x:focus-visible { opacity: 1; }
  @media (hover: hover) and (pointer: fine) { .chip:hover, .x:hover { background: var(--hover); } }
  @media (hover: none), (max-width: 720px) { .x { opacity: 1; } .x::after { content: ""; position: absolute; inset: -8px; } }
  @media (max-width: 720px) {
    .page-head > div:first-child { flex: 1 1 0; } /* the button stands beside the title and its line */
    .albums, .hold { margin-top: 22px; }
    .into { padding-left: 0; }
    .chip { min-height: 44px; }
    li { grid-template-columns: 44px minmax(0, 1fr) auto 28px; gap: 2px 14px; padding: 8px 0; }
    .mini, .x { grid-row: 1; }
    .more { grid-area: 2 / 2; justify-self: start; }
    .x { grid-column: 4; }
    .inside h2 { font-size: 20px; }
    .low { margin-top: 30px; }
    .right { margin-left: 0; }
    .leave div, .leave .btn { flex: 1 1 auto; }
  }
</style>
