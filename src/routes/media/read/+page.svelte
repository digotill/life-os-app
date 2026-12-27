<!-- Read: manga and comics from 02_Files\Media, read in the app (chapters, a page reader that remembers the page), in the room that Watch
     and Games have too (lib/media/Room.svelte). The page of a series stands in its place and is coloured from its cover. -->
<script module lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { list as plan } from "$lib/media/api";
  import { early } from "$lib/media/lists";
  early("library.read", () => scan("read"));
  early("progress", () => prog.load());
  early("history.read", () => history("read"));
  early("plan.reading", () => plan("reading"));
  early("foryou.read", () => invoke("foryou_list", { page: "read" }));
</script>

<script lang="ts">
  import { onBack } from "$lib/ui/back";
  import { tick } from "svelte";
  import { goto } from "$app/navigation";
  import { swap } from "$lib/motion";
  import { scan, held, type Library, type Entry, type Group } from "$lib/media/library";
  import { prog } from "$lib/media/progress.svelte";
  import { begunFirst, counted, tonight } from "$lib/media/lib-logic";
  import { begunOf, doneOf, kindWord, saidOf } from "$lib/media/said-logic";
  import { list as history } from "$lib/media/history-api";
  import { slug } from "$lib/media/cover-logic";
  import Reader from "$lib/media/Reader.svelte";
  import Room from "$lib/media/Room.svelte";
  import Tile from "$lib/media/Tile.svelte";
  import Show from "$lib/media/Show.svelte";
  import Tinted from "$lib/media/Tinted.svelte";
  import TitlePage from "$lib/media/TitlePage.svelte";
  import AskWatched from "$lib/media/AskWatched.svelte";
  import { askHistory } from "$lib/media/history-ask.svelte";
  import { earlyList, firstRead, onLists } from "$lib/media/lists";
  import { owns, takes } from "$lib/media/open.svelte";
  import { remember, sameOr } from "$lib/remember";
  import { closes } from "$lib/shell/first.svelte";

  const kept = remember<{ lib: Library | undefined; seen: Set<string> }>("read", () => ({ lib, seen }));
  let lib: Library | undefined = $state.raw(kept.lib ?? earlyList<Library>("library.read"));
  let problem = $state("");
  let open = $state<{ name: string; kind: "manga" | "comics" }>(); // the series shown, none for the shelves
  let from = ""; // the page that asked for it, where Back leads then
  let reading = $state<{ title: string; chapters: Entry[]; start: number }>();
  const slugs = (l: { title: string }[] = []) => new Set(l.map((e) => slug(e.title)));
  let seen: Set<string> = $state.raw(kept.seen ?? slugs(earlyList("history.read"))); // titles in the Read list
  const before = localStorage.getItem("read.top") ?? ""; // the banner's title last time, so the page holds its place in its colours
  const had = held(); // how many titles there were last time, so the page holds their places
  const own = () => scan("read");

  const seenNow = (read = () => history("read")) => read().then(slugs, () => seen);
  async function load(from?: unknown) {
    const first = from === "first";
    try {
      const [l, , s] = await Promise.all([first ? firstRead("library.read", own) : own(), prog.load(), first ? seenNow(() => firstRead("history.read", () => history("read"))) : seenNow()]);
      lib = sameOr(lib, l); seen = sameOr(seen, s); problem = "";
    } catch (e) { problem = String(e); }
    localStorage.setItem("read.top", top?.title.name ?? "");
  }
  load("first");
  $effect(() => onLists(async () => { seen = sameOr(seen, await seenNow()); }, load));

  const found = $derived(open && lib?.[open.kind].find((g) => g.name === open!.name));
  const shown = $derived(found && { ...found, kind: open?.kind === "comics" ? "comic" : "manga" });
  const all = (g: Group) => counted(g.items).length;
  const read = (g: Group) => doneOf(g.items, prog.map);
  const mine = $derived(lib && begunFirst([...lib.manga.map((g) => ({ ...g, of: "manga" as const })), ...lib.comics.map((g) => ({ ...g, of: "comics" as const }))], prog.map, 2));
  type Mine = NonNullable<typeof mine>[number];
  const begun = (g: Group) => read(g) < all(g) && begunOf({ kind: "manga", items: g.items }, prog.map);
  const top = $derived(!lib ? undefined : tonight([...lib.manga.map((g) => ({ ...g, kind: "manga" })), ...lib.comics.map((g) => ({ ...g, kind: "comic" }))], prog.map, 2, (e) => e.kind !== "cbr", (name) => seen.has(slug(name))));
  const said = $derived(top ? saidOf(top.title, top.at, top.going, prog.map, () => 0) : { note: "", ratio: -1 });
  const cbr = (e: Entry) => e.kind === "cbr";
  /** The reader goes from chapter to chapter, so it gets only those it can show. */
  const start = (g: Group, n: number) => { const chapters = g.items.filter((e) => !cbr(e)); reading = { title: g.name, chapters, start: Math.max(0, chapters.indexOf(g.items[n])) }; };
  const onkey = (e: KeyboardEvent) => { if (e.key === "Escape" && !e.defaultPrevented && !document.querySelector("[role=dialog]:not([inert] *)") && !reading && open) back(); };
  $effect(() => (open ? onBack(back) : undefined));
  /** A series opens out of its cover, and folds back into it. */
  const go = (to: typeof open) => { if (!to) from = ""; return swap(async () => { open = to; await tick(); }); };
  /** To the shelves, or to the page that asked for this title. This one stands on its shelves again when he comes back to it. */
  async function back() {
    if (!from) return void go(undefined);
    const to = from;
    from = "";
    await goto(to);
    open = undefined;
  }
  closes(() => open, () => go(undefined));
  const openMine = (g: Mine) => go({ name: g.name, kind: g.of });
  // A planned or finished title that is a series of his own opens that series.
  const named = (title: string) => {
    const all = (["manga", "comics"] as const).flatMap((kind) => (lib?.[kind] ?? []).map((g) => ({ name: g.name, kind })));
    return all.find((t) => t.name === title) ?? all.find((t) => slug(t.name) === slug(title));
  };
  owns("reading", (title) => { const t = named(title); if (t) go(t); return !!t; });
  takes("/media/read", (name, of) => {
    if (!lib) return false;
    const t = named(name);
    if (t) { open = t; from = of; }
    return true;
  });
</script>

<svelte:window onkeydown={onkey} />

{#snippet tile(g: Mine)}
  <Tile title={g.name} kind={g.of === "manga" ? "manga" : "comic"} note={read(g) ? `${read(g)} of ${all(g)} read` : `${all(g)} chapter${all(g) === 1 ? "" : "s"}`} label="{g.name}, {read(g)} of {all(g)} read"
    progress={begun(g) ? read(g) / all(g) : -1} done={read(g) === all(g) ? "Read" : ""} still grow="cover:{g.name}" onopen={() => openMine(g)} />
{/snippet}

<Tinted title={open?.name ?? ""}>
{#if problem || prog.problem}<p class="problem" role="alert">{problem || prog.problem}{#if !lib} <button class="btn sm" onclick={() => load()}>Try again</button>{/if}</p>{/if}

{#if shown}
  <h1 class="sr">Your comics</h1>
  <Show title={shown} off={cbr} why={(e) => (cbr(e) ? "CBR, not supported" : "")} onback={back} onplay={(n) => start(shown!, n)} onhistory={() => { askHistory("read", shown!.name, shown!.kind, shown!.items.map((e) => e.rel)); go(undefined); }}
    hint={shown.items.some(cbr) ? "CBR files are not supported. Convert them to CBZ." : ""} />
{:else}
  <Room page="read" failed={!lib && !!problem} {before} {mine} {tile} {load} id={(g) => `${g.of}:${g.name}`} onopen={openMine}
    stage={!lib ? undefined : top ? { title: top.title.name, kind: top.title.kind, top: kindWord(top.title.kind), note: said.note, ratio: said.ratio, cta: top.going ? "Continue" : "Start", onplay: () => start(top!.title, top!.at), onpage: () => go({ name: top!.title.name, kind: top!.title.kind === "comic" ? "comics" : "manga" }) } : null}
    rows={[{ v: "comics", title: "Comics", wait: had.comics }, { v: "manga", title: "Manga", wait: had.manga }]} none="Nothing here yet. Press Add for your first comic or manga." />
{/if}
</Tinted>

<TitlePage />
<AskWatched />

{#if reading}<Reader title={reading.title} chapters={reading.chapters} start={reading.start} onclose={() => (reading = undefined)} />{/if}

<style>
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 13px; }
</style>
