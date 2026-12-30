<!-- Photos > Review, "Who is this?": one question about two faces, and the faces without a name with the most photos first. A press on a face
     shows its photos. The names go to People, where birthdays, gifts and friends are. Nothing shows when there is nothing to ask. -->
<script lang="ts">
  import { people as readPeople } from "$lib/life/life";
  import { remember, sameOr } from "$lib/remember";
  import { attempt } from "$lib/run";
  import { whileShown } from "$lib/shell/keep.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import { offerBack } from "$lib/undo.svelte";
  import { facePage, facesBack, hideFace, sameFace } from "./api";
  import Face from "./Face.svelte";
  import Namer from "./Namer.svelte";
  import { photosSay, together, type FacePage, type Who } from "./people-logic";

  let { onopen, onchange }: { /** the photos of a face */ onopen: (id: number) => void; /** the names or the groups are other ones now */ onchange: () => void } = $props();
  const was = remember("face-ask", () => ({ faces, names }));
  let faces: FacePage | undefined = $state.raw(was.faces), names: string[] = $state.raw(was.names ?? []);
  let problem = $state(""), all = $state(false);
  const FEW = 12;

  async function load() {
    try { const [f, l] = await Promise.all([facePage(), readPeople()]); faces = sameOr(faces, f); names = sameOr(names, l.map((p) => p.name)); } catch (e) { problem = String(e); }
  }
  const again = async () => { await load(); onchange(); };
  whileShown(() => { load(); });
  const strangers = $derived(faces ? together(names.map((name) => ({ name })), faces).strangers : []);
  const question = $derived(faces?.ask.find(([a]) => names.some((n) => n.toLowerCase() === a.name.toLowerCase())));
  /** What he says of a face shows at once and can be taken back. */
  const say = (f: () => Promise<number>, verb: string, what: string) => { problem = ""; return attempt(async () => { const rev = await f(); offerBack(verb, what, () => facesBack(rev).finally(again)); }, again, (m) => (problem = m)); };
  const same = (a: Who, b: Who, yes: boolean) => say(() => sameFace(a.id, b.id, yes), yes ? "Added a face to" : "Not the same person as", a.name);
  const hide = (w: Who) => say(() => hideFace(w.id, true), "Hidden:", w.name || photosSay(w.photos));
</script>

<Problem text={problem} />
{#if question || strangers.length}
  <section>
    <h2>Who is this?</h2>
    {#if question}
      {@const [a, b] = question}
      <div class="card ask">
        <span class="pair"><Face face={a.face} name={a.name} size={64} /><button onclick={() => onopen(b.id)} aria-label="Show the photos of the other face"><Face face={b.face} size={64} /></button></span>
        <p>Is this {a.name} too? <span>{photosSay(b.photos)}</span></p>
        <span class="yn"><button class="btn pri" onclick={() => same(a, b, true)}>Same person</button>
          <button class="btn" onclick={() => same(a, b, false)}>Somebody else</button></span>
      </div>
    {/if}
    {#if strangers.length}
      <ul>
        {#each all ? strangers : strangers.slice(0, FEW) as w (w.id)}
          <li class="card">
            <button class="who" onclick={() => onopen(w.id)} aria-label="Show the photos of this person"><Face face={w.face} size={96} /><span>{photosSay(w.photos)}</span></button>
            <Namer id={w.id} name={w.name} onnamed={again} onagain={again} onhide={() => hide(w)} onproblem={(m) => (problem = m)} />
          </li>
        {/each}
      </ul>
      {#if strangers.length > FEW}<button class="btn sm" onclick={() => (all = !all)}>{all ? "Show fewer" : `Show all ${strangers.length.toLocaleString("en-GB")}`}</button>{/if}
    {/if}
  </section>
{/if}

<style>
  section { margin-bottom: 30px; }
  h2 { margin: 0 2px 12px; font-size: 20px; letter-spacing: -0.01em; }
  ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 12px; margin: 0 0 12px; padding: 0; list-style: none; }
  li { display: grid; gap: 6px; padding: 10px 12px 12px; }
  .who { display: grid; justify-items: center; gap: 3px; width: 100%; padding: 8px 4px; border-radius: 18px; text-align: center; transition: transform 140ms var(--ease-out), background-color 140ms var(--ease-out); }
  .who:active { transform: scale(0.97); }
  @media (hover: hover) and (pointer: fine) { .who:hover { background: var(--hover); } }
  .who > span:last-child { font-size: 13.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .ask { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 12px; padding: 12px 18px; margin-bottom: 12px; }
  .ask p { flex: 1 1 160px; margin: 0; font-size: 17px; font-weight: 700; }
  .ask p span { font-size: 13.5px; font-weight: 400; color: var(--ink-soft); }
  .yn { display: flex; flex-wrap: wrap; gap: 8px; }
  .pair { display: flex; }
  .pair button { margin-left: -12px; padding: 0; border-radius: 50%; border: 3px solid var(--card); transition: transform 140ms var(--ease-out); }
  .pair button:active { transform: scale(0.97); }
  @media (max-width: 720px) { ul { grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); } }
</style>
