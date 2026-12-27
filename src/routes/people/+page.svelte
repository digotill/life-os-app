<!-- People: everyone he knows, with their face, their photos, gift ideas, a note and the birthday. The faces come from his photos and stay on
     this laptop (src-tauri/src/faces). The words stand in people.md and people\<Name>.md (life.rs), the same lines the calendar reads. -->
<script lang="ts">
  import { flushSync, tick, untrack } from "svelte";
  import Art from "$lib/art/Art.svelte";
  import { editPerson, people as readPeople, type Person } from "$lib/life/life";
  import { upcomingBirthdays } from "$lib/life/life-logic";
  import type { Clip } from "$lib/media/library";
  import Rename from "$lib/media/Rename.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { faceState, facePage, facePhotos, facesBack, facesClear, facesStart, facesStop, hideFace, nameFace, newPerson, notFace, sameFace, unnameFace } from "$lib/people/api";
  import About from "$lib/people/About.svelte";
  import Face, { forgetFaces } from "$lib/people/Face.svelte";
  import { byTag, photosSay, soonSays, stateSays, together, type FacePage, type FaceState, type Who } from "$lib/people/people-logic";
  import Wall from "$lib/people/Wall.svelte";
  import { ymd } from "$lib/plan-logic";
  import { remember, sameOr } from "$lib/remember";
  import { attempt, takeFocus } from "$lib/run";
  import { closes } from "$lib/shell/first.svelte";
  import { here as keptPage, shows } from "$lib/shell/keep.svelte";
  import { opensAt, opensOnNew } from "$lib/shell/new.svelte";
  import { Sure } from "$lib/sure.svelte";
  import { onBack } from "$lib/ui/back";
  import Combo from "$lib/ui/Combo.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { offerBack, undo } from "$lib/undo.svelte";

  const NONE: FacePage = { people: [], strangers: [], ask: [], hidden: [] };
  const was = remember("people", () => ({ list, faces, work, name }));
  let list: Person[] = $state.raw(was.list ?? []);
  let faces: FacePage = $state.raw(was.faces ?? NONE);
  let work: FaceState | undefined = $state.raw(was.work);
  let loaded = $state(!!was.list);
  let problem = $state("");
  const web = "web" in document.documentElement.dataset; // a paired phone: faces stay on the laptop
  const mine = keptPage();

  let asked = 0, unread = ""; // unread: what the last look at the files could not read
  async function load() {
    const n = ++asked;
    try {
      // Faces that cannot be read never take the names, gifts and birthdays away.
      const [l, f] = await Promise.all([readPeople(), web ? null : Promise.all([facePage(), faceState()]).catch((e) => String(e))]);
      if (n !== asked) return;
      list = sameOr(list, l);
      if (unread && problem === unread) problem = "";
      unread = typeof f === "string" ? (problem = f) : "";
      if (f && typeof f !== "string") { faces = sameOr(faces, f[0]); work = sameOr(work, f[1]); }
    } catch (e) { if (n === asked) problem = unread = String(e); }
    loaded = true;
    await Promise.all([loadPhotos(), about?.look()]);
  }
  load();
  $effect(() => { window.addEventListener("focus", load); return () => window.removeEventListener("focus", load); });
  // While the photos are looked at, the count goes on and new faces come.
  const busy = $derived(!!work?.on && work.step !== "done");
  $effect(() => {
    if (!busy) return;
    let n = 0;
    const t = setInterval(async () => {
      if (document.hidden || !shows(mine)) return;
      const s = await faceState().catch(() => undefined);
      if (!s) return;
      const over = work?.step !== s.step;
      work = sameOr(work, s);
      if (over || ++n % 10 === 0) load();
    }, 3000);
    return () => clearInterval(t);
  });

  const today = $derived((void list, ymd(new Date())));
  const sorted = $derived(together(list, faces));
  const soon = $derived(new Map(upcomingBirthdays(list, today, 30).map((b) => [b.who.line, b.days])));
  const names = $derived(list.map((p) => p.name));
  const tags = $derived([...new Map(["Family", "Friend", "Partner", "Work", "University", ...list.map((p) => p.relation)].filter(Boolean).map((t) => [t.toLowerCase(), t])).values()]);
  const doing = $derived(work ? stateSays(work) : "");
  const begun = $derived(!!work && (work.on || !!work.done || !!work.problem || faces.people.length + faces.strangers.length > 0));

  /** Runs a change, then reads all of it again. */
  const run = (f: () => Promise<unknown>) => { problem = ""; return attempt(f, load, (m) => (problem = m)); };

  // ---- Who is open: somebody with a name, or a stranger ----
  let name: string = $state(was.name ?? ""), stranger = $state(0);
  const one = $derived(name ? sorted.all.find((o) => o.name.toLowerCase() === name.toLowerCase()) : undefined);
  const unknown = $derived(stranger ? sorted.strangers.find((w) => w.id === stranger) : undefined);
  const who = $derived<Who | undefined>(one?.who ?? unknown);
  let about = $state<ReturnType<typeof About>>();
  let photos = $state.raw<Clip[]>([]);
  let photosOf = $state(0); // the group these photos belong to
  let photoAsk = 0;
  async function loadPhotos() {
    const id = who?.id ?? 0, n = ++photoAsk;
    if (!id) { photos = []; photosOf = 0; return; }
    try { const l = await facePhotos(id); if (n === photoAsk) { photos = sameOr(photos, l); photosOf = id; } }
    catch (e) { if (n === photoAsk) problem = String(e); }
  }
  $effect(() => { void who?.id; untrack(loadPhotos); });

  let scroll = 0;
  const pane = () => document.querySelector<HTMLElement>("main.main, .main");
  async function show(to: { name?: string; stranger?: number }) {
    if (about && !(await about.flush())) return; // the note did not reach its file: it stays on the page with the reason
    const first = !name && !stranger;
    if (first) scroll = pane()?.scrollTop ?? 0;
    problem = "";
    name = to.name ?? ""; stranger = to.stranger ?? 0;
    flushSync();
    pane()?.scrollTo(0, name || stranger ? 0 : scroll);
  }
  const back = () => show({});
  opensAt("person", async (n) => { await load(); if (list.some((p) => p.name.toLowerCase() === n.toLowerCase())) show({ name: n }); });
  opensOnNew(() => { back(); adding = true; });
  const inside = $derived(!!one || !!unknown);
  closes(() => inside || adding, () => { adding = false; back(); });
  $effect(() => (inside ? onBack(back) : undefined));

  // ---- Changes ----
  let adding = $state(false), fresh = $state("");
  async function add(e: SubmitEvent) {
    e.preventDefault();
    const n = fresh.trim();
    if (!n) return;
    fresh = "";
    if (await run(() => newPerson(n))) { adding = false; show({ name: n }); } else fresh = n;
  }
  async function rename(p: Person, to: string) {
    if (!(await about?.flush())) throw "The note is not saved yet, so the name stays.";
    await editPerson(list.find((x) => x.line === p.line) ?? p, to, p.born);
    const l = await readPeople();
    name = l.find((x) => x.line === p.line)?.name ?? to; // both at once, so the page never shows nobody in between
    list = l;
    await load();
  }
  const sure = new Sure();
  const remove = (p: Person) => sure.hit("person", async () => {
    if (!(await about?.flush())) return;
    let rev = 0, keys: string[] = [];
    const ok = await run(async () => {
      const now = list.find((x) => x.name === p.name) ?? p;
      keys = await invoke<string[]>("life_person_remove", { line: now.line, raw: now.raw });
      if (one?.who) rev = await unnameFace(p.name);
      name = "";
    });
    if (ok) offerBack("Deleted", p.name, async () => { for (const k of keys) await invoke("bin_restore", { kept: k }); if (rev) await facesBack(rev); });
  });
  /** What he says of a face shows at once and can be taken back. */
  const say = (f: () => Promise<number>, verb: string, what: string) => run(async () => { const rev = await f(); offerBack(verb, what, () => facesBack(rev)); });
  let typed = $state<Record<number, string>>({}); // the names he types, by group
  async function nameIt(w: Who) {
    const n = (typed[w.id] ?? w.name).trim();
    if (!n) return;
    const shown = stranger === w.id;
    delete typed[w.id];
    const ok = await run(async () => {
      const had = new Set(list.map((p) => p.line + p.raw)), [, rev] = await nameFace(w.id, n);
      const l = await readPeople(), made = l.length > had.size ? l.find((p) => !had.has(p.line + p.raw) && p.name.toLowerCase() === n.toLowerCase()) : undefined;
      // Undo takes a line that this name brought along too, unless something was written on it since.
      offerBack("Named", n, async () => {
        await facesBack(rev);
        const now = made && (await readPeople()).find((p) => p.raw === made.raw);
        if (now && !now.note && !now.gifts.length) await invoke("life_person_remove", { line: now.line, raw: now.raw });
      });
      if (shown) { list = l; stranger = 0; name = n; }
    });
    if (!ok) typed[w.id] = n;
  }
  const hide = (w: Who) => { if (stranger === w.id) stranger = 0; return say(() => hideFace(w.id, true), "Hidden:", w.name || photosSay(w.photos)); };
  const not = (keys: string[]) => {
    const w = who!;
    photos = photos.filter((c) => !keys.includes(c.key)); // at once
    return say(() => notFace(w.id, keys), `Took ${photosSay(keys.length)} away from`, one?.name || "this person");
  };
  const same = (a: Who, b: Who, yes: boolean) => say(() => sameFace(a.id, b.id, yes), yes ? "Added a face to" : "Not the same person as", a.name);
  const clear = () => sure.hit("clear", async () => { if (await run(facesClear)) { forgetFaces(); undo.key = ""; } });
  let more = $state(false); // the hidden ones and the delete button
  let all = $state(false); // more than the first strangers
  const FEW = 12;
  const strangers = $derived(all ? sorted.strangers : sorted.strangers.slice(0, FEW));
  const question = $derived(faces.ask.find(([a]) => names.some((n) => n.toLowerCase() === a.name.toLowerCase()) && (!one || one.who?.id === a.id)));
</script>

{#snippet asks([a, b]: [Who, Who])}
  <section class="card ask" data-tell="Two faces that may be one person; you decide.">
    <span class="pair"><Face face={a.face} name={a.name} size={64} /><button onclick={() => show({ stranger: b.id })} aria-label="Show the photos of the other face"><Face face={b.face} size={64} /></button></span>
    <p>Is this {a.name} too? <span>{photosSay(b.photos)}</span></p>
    <span class="yn"><button class="btn pri" onclick={() => same(a, b, true)}>Same person</button>
      <button class="btn" onclick={() => same(a, b, false)}>Somebody else</button></span>
  </section>
{/snippet}
{#snippet namer(w: Who)}
  <form class="namer" onsubmit={(e) => { e.preventDefault(); nameIt(w); }}>
    <input class="field" data-combo="known-people" value={typed[w.id] ?? w.name} oninput={(e) => (typed[w.id] = e.currentTarget.value)} placeholder="Name" aria-label="Name of this person" autocomplete="off" spellcheck="false" maxlength="80" />
    {#if (typed[w.id] ?? w.name).trim()}<button class="btn pri sm">Save</button>{:else}<button type="button" class="btn sm" onclick={() => hide(w)}>Hide</button>{/if}
  </form>
{/snippet}

<Combo id="known-people" options={names} />
<Problem text={problem} />

{#if one || unknown}
  <button class="btn sm back" onclick={back}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M9.5 3.5L5 8l4.5 4.5" /></svg>People</button>
  <header class="top">
    <Face face={who?.face} name={one?.name ?? ""} size={112} />
    <div>
      {#if one}<h1 class="page-title">{#key one.name}<Rename name={one.name} onrename={(to) => rename(one!.person, to)} />{/key}</h1>
      {:else}<h1 class="page-title who-is">Who is this?</h1>{/if}
      <p class="page-sub">{who ? photosSay(who.photos) : begun ? "Not found in your photos yet" : "\u00a0"}</p>
    </div>
    {#if one}<button class="btn end" onclick={() => remove(one!.person)} onblur={() => sure.key === "person" && (sure.key = "")}>{sure.key === "person" ? "Sure?" : "Delete person"}</button>
    {:else if unknown}<div class="end">{@render namer(unknown)}</div>{/if}
  </header>
  <div class="split" class:lone={!one}>
    {#if one}{#key one.name}<div class="left"><About bind:this={about} p={one.person} {tags} reload={load} onproblem={(m) => (problem = m)} /></div>{/key}{/if}
    <div class="right">
      {#if question && one}{@render asks(question)}{/if}
      {#if who && photosOf === who.id}
        <Wall {photos} not={one ? `Not ${one.name}` : "Not this person"} onnot={not} />
      {:else if who}<Skeleton id="person-photos" cards={6} h={420} />
      {:else}
        <div class="none"><Art name="empty/people" width={170} />
          <p>{begun ? `No photos of ${one?.name} yet. Give the face its name under "Who is this?" on the page before.` : work ? "Find the faces in your photos first. The button is on the page before." : web ? "The photos of a person show on the laptop." : "The faces could not be read."}</p></div>
      {/if}
    </div>
  </div>
{:else}
  <header class="page-head">
    <div>
      <h1 class="page-title rise" style="--d: 40ms">People</h1>
      <p class="page-sub rise" role="status" style="--d: 70ms">{doing || "\u00a0"}</p>
    </div>
    <div class="does rise" style="--d: 70ms">
      {#if busy}<button class="btn" onclick={() => run(facesStop)}>Pause</button>
      {:else if begun && work && !work.on}<button class="btn" onclick={() => run(facesStart)}>Go on</button>{/if}
      <button class="btn" class:pri={begun} onclick={() => { adding = !adding; fresh = ""; }} aria-expanded={adding}>Add person</button>
    </div>
  </header>
  {#if busy && work?.all}<div class="bar" aria-hidden="true"><i style:transform="scaleX({work.done / work.all})"></i></div>{/if}
  {#if adding}
    <form class="card add" onsubmit={add} data-tell="Adds a person by name.">
      <input class="field" bind:value={fresh} placeholder="Name" aria-label="Name" use:takeFocus autocomplete="off" spellcheck="false" maxlength="80" onkeydown={(e) => e.key === "Escape" && (adding = false)} />
      <button class="btn pri">Add</button>
    </form>
  {/if}

  {#if !loaded}<Skeleton id="people" cards={6} h={360} min={150} />
  {:else}
    {#if work && !begun}
      <section class="card first" data-tell="Finds the faces in your photos, on this laptop.">
        <Art name="empty/people" width={170} />
        <div>
          <h2>Find the people in your photos</h2>
          <p>Life OS looks at each photo here on this laptop. No photo and no face leaves it. First it gets a face finder, 39 MB, once. It takes a few hours for all of them, and you can go on working.</p>
          <button class="btn pri" onclick={() => run(facesStart)}>Find faces</button>
        </div>
      </section>
    {/if}
    {#if question}{@render asks(question)}{/if}
    {#if sorted.all.length}
      <div class="tags">
      {#each byTag(sorted.all) as g (g.tag)}
      <section class:lone={!g.tag}>
      {#if g.tag}<h2 class="sec">{g.tag} <span>{g.all.length}</span></h2>{/if}
      <ul class="grid all" data-tell="Everyone you know; press one for photos, gifts and notes.">
        {#each g.all as o (o.person.line)}
          <li><button class="who" onclick={() => show({ name: o.name })}>
            <Face face={o.who?.face} name={o.name} size={136} />
            <span class="pane bare tag"><b>{o.name}</b>
            <span class:near={soon.has(o.person.line)}>{soon.has(o.person.line) ? soonSays(soon.get(o.person.line)!) : o.who ? photosSay(o.who.photos) : g.tag ? "" : o.person.relation}</span></span>
          </button></li>
        {/each}
      </ul>
      </section>
      {/each}
      </div>
    {:else if begun && !sorted.strangers.length}
      <div class="none"><Art name="empty/people" width={170} /><p>Nobody yet. Faces show here as they are found, or press Add person.</p></div>
    {/if}

    {#if sorted.strangers.length}
      <h2 class="sec">Who is this?</h2>
      <ul class="grid wide" data-tell="Faces without a name; type who it is.">
        {#each strangers as w (w.id)}
          <li class="card un">
            <button class="who" onclick={() => show({ stranger: w.id })} aria-label="Show the photos of this person"><Face face={w.face} size={96} /><span>{photosSay(w.photos)}</span></button>
            {@render namer(w)}
          </li>
        {/each}
      </ul>
      {#if sorted.strangers.length > FEW}<button class="btn sm" onclick={() => (all = !all)}>{all ? "Show fewer" : `Show all ${sorted.strangers.length}`}</button>{/if}
    {/if}

    {#if begun}
      <div class="foot">
        <button class="btn sm" aria-expanded={more} onclick={() => (more = !more)}>Hidden faces and face data</button>
        {#if more}
          <div class="card rest" data-tell="Hidden faces, and the button that deletes all face data.">
            {#if faces.hidden.length}
              <ul class="grid">
                {#each faces.hidden as w (w.id)}<li class="gone"><Face face={w.face} name={w.name} size={72} /><button class="btn sm" onclick={() => run(() => hideFace(w.id, false))}>Show again</button></li>{/each}
              </ul>
            {:else}<p>No hidden faces.</p>{/if}
            <p>What Life OS knows about faces is only on this laptop, not in OneDrive. Your photos, notes and birthdays stay when you delete it.</p>
            <button class="btn sm" onclick={clear} onblur={() => sure.key === "clear" && (sure.key = "")}>{sure.key === "clear" ? "Delete it for good?" : "Delete all face data"}</button>
          </div>
        {/if}
      </div>
    {/if}
  {/if}
{/if}

<style>
  .does { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px; }
  .does .btn, .end { min-height: 40px; font-size: 14px; }
  .page-sub { font-variant-numeric: tabular-nums; }
  .bar { height: 6px; margin: -6px 0 18px; border-radius: 999px; overflow: hidden; background: var(--hover); }
  .bar i { display: block; height: 100%; border-radius: inherit; background: var(--accent); transform-origin: 0 50%; transition: transform 400ms var(--ease-out); }
  .add { display: flex; gap: 8px; max-width: 420px; padding: 12px; margin-bottom: 18px; }
  .add .field { flex: 1; min-width: 0; }

  .first { display: flex; align-items: center; gap: 28px; padding: 24px 28px; margin-bottom: 28px; }
  .first > :global(.art) { flex: none; margin: 0; }
  .first h2 { margin: 0 0 6px; font-size: 22px; font-weight: 700; }
  .first p { max-width: 56ch; margin: 0 0 14px; color: var(--ink-soft); text-wrap: pretty; }

  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(176px, 1fr)); gap: 22px 8px; margin: 0 0 12px; padding: 0; list-style: none; }
  .who { display: grid; justify-items: center; align-content: start; gap: 3px; width: 100%; padding: 8px 4px; border-radius: 18px; text-align: center; transition: transform 140ms var(--ease-out), background-color 140ms var(--ease-out); }
  .who:active { transform: scale(0.97); }
  @media (hover: hover) and (pointer: fine) { .who:hover { background: var(--hover); } }
  .who b { margin-top: 6px; max-width: 100%; font-size: 17px; line-height: 1.25; overflow-wrap: anywhere; }
  .who span:not(:global(.face)) { font-size: 13.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .who .near:not(:global(.face)) { color: var(--accent); font-weight: 700; }
  /* Small groups stand beside each other. */
  .tags { display: flex; flex-wrap: wrap; gap: 0 44px; margin-bottom: 14px; }
  .tags .lone { flex: 1 1 100%; }
  .tags .sec { margin: 14px 0 8px; }
  .all { display: flex; flex-wrap: wrap; gap: 14px 6px; }
  .all li { width: 190px; }
  /* The name has its own glass: on a wallpaper the words alone are hard to read. */
  .who .tag { display: grid; justify-items: center; max-width: 100%; margin-top: 8px; border-radius: 16px; --pane-y: 5px; --pane-x: 14px; color: var(--ink); white-space: nowrap; }
  .who .tag b { margin: 0; white-space: normal; color: var(--ink); }
  .who .tag span:empty { display: none; }
  .sec span { font-size: 14px; font-weight: 400; color: var(--ink-soft); }
  .sec { margin: 34px 0 12px; font-size: 22px; font-weight: 700; }
  .wide { grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 12px; }
  .un { display: grid; gap: 6px; padding: 10px 12px 12px; }
  .namer { display: flex; gap: 6px; }
  .namer .field { flex: 1; min-width: 0; width: 100%; min-height: 36px; font-size: 14.5px; }
  .namer .btn { flex: none; min-width: 62px; min-height: 36px; font-size: 13.5px; }

  .ask { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 12px; padding: 12px 18px; margin-bottom: 24px; }
  .ask p { flex: 1 1 160px; margin: 0; font-size: 17px; font-weight: 700; }
  .ask p span { font-size: 13.5px; font-weight: 400; color: var(--ink-soft); }
  .yn { display: flex; flex-wrap: wrap; gap: 8px; }
  .pair { display: flex; }
  .pair button { margin-left: -12px; padding: 0; border-radius: 50%; border: 3px solid var(--card); transition: transform 140ms var(--ease-out); }
  .pair button:active { transform: scale(0.97); }

  .foot { display: grid; justify-items: start; gap: 10px; margin-top: 34px; }
  .rest { display: grid; justify-items: start; gap: 12px; width: 100%; padding: 16px 18px; }
  .rest .grid { width: 100%; margin: 0; }
  .rest p { max-width: 70ch; margin: 0; font-size: 14.5px; color: var(--ink-soft); }
  .gone { display: grid; justify-items: center; gap: 8px; }

  .back { margin-bottom: 12px; }
  .top { display: flex; align-items: center; gap: 20px; margin-bottom: 22px; }
  .top > div { min-width: 0; }
  .top h1 { margin-left: -6px; white-space: normal; overflow-wrap: anywhere; } /* the name can be typed in, its field has 6 px of room */
  .top .who-is { margin-left: 0; }
  .end { flex: none; margin-left: auto; }
  .split { display: grid; grid-template-columns: minmax(290px, 340px) minmax(0, 1fr); gap: 22px; align-items: start; }
  .split.lone { grid-template-columns: minmax(0, 1fr); }
  .left { min-width: 0; }
  .none { display: grid; justify-items: center; gap: 12px; padding: 40px 0; text-align: center; color: var(--ink-soft); }
  .none p { max-width: 44ch; margin: 0; text-wrap: pretty; }
  @media (max-width: 720px) {
    .split, .split.lone { grid-template-columns: minmax(0, 1fr); }
    .grid { grid-template-columns: repeat(auto-fill, minmax(104px, 1fr)); }
    .tags section { flex: 1 1 100%; }
    .all { display: grid; }
    .all li { width: auto; }
    .all :global(.face) { --size: 96px !important; }
    .who .tag { white-space: normal; --pane-x: 8px; }
    .wide { grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); }
    .first { flex-direction: column; text-align: center; padding: 20px 16px; }
    .top { flex-wrap: wrap; gap: 12px; }
    .namer .btn, .namer .field, .does .btn { min-height: 44px; }
  }
</style>
