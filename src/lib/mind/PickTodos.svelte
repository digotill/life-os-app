<!-- Brain dump without Claude: each thought is a row, a press puts it in To-do, a day in its words is its day. The words of the dump stay.
     A second press or Undo takes it out again. What went stays marked until the app shuts, so no thought goes twice. -->
<script module lang="ts">
  import { SvelteMap } from "svelte/reactivity";
  /** By dump and words: the line it became in todo.md, "" while that is written. */
  const sent = new SvelteMap<string, string>();
</script>

<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { inOrder } from "$lib/home/order";
  import { addItem, todos } from "$lib/plan";
  import { when, ymd } from "$lib/plan-logic";
  import { typedDay } from "$lib/typed-day";
  import { offerBack } from "$lib/undo.svelte";
  import { grown, thoughts } from "./evening-logic";
  import Thoughts from "./Thoughts.svelte";

  let { file, body, onproblem }: { file: string; body: string; onproblem: (m: string) => void } = $props();

  const today = ymd(new Date());
  const keyOf = (words: string) => `${file}|${words}`;
  const rows = $derived([...new Set(thoughts(body))].map((words) => { const { text, date } = typedDay(words, new Date()), on = sent.has(keyOf(words)); return { words, text, date, day: date && when(date, today), says: on ? "Added" : "Add", on }; }));
  const run = inOrder(() => {}, (m) => onproblem(m)); // one after the other: a quick second press takes out what the first one wrote

  async function put(key: string, text: string, date: string) {
    sent.set(key, "");
    try {
      const was = await todos();
      await addItem("todo.md", text, date);
      sent.set(key, grown(was, await todos()));
    } catch (e) { sent.delete(key); throw e; }
  }
  async function out(key: string) {
    const raw = sent.get(key);
    if (raw === undefined) return; // it is out already
    const it = raw && (await todos()).findLast((t) => t.raw === raw);
    if (!it) throw "It changed in To-do since. Take it out there.";
    await invoke("plan_item_remove", { file: "todo.md", line: it.line, raw });
    sent.delete(key);
  }
  async function press(i: number) {
    const { words, text, date, on } = rows[i], key = keyOf(words), add = () => put(key, text, date), back = () => out(key);
    onproblem("");
    if (await run(on ? back : add)) offerBack(on ? "Out of To-do:" : "In To-do:", text, on ? async () => { if (!sent.has(key)) await run(add); } : back);
  }
  const seen = (el: HTMLElement) => el.scrollIntoView({ block: "nearest", behavior: "smooth" });
</script>

<section class="card" use:seen data-tell="Pick what goes to To-do">
  <h2>Press what goes to To-do</h2>
  <Thoughts {rows} onpress={press} />
</section>

<style>
  section { margin-bottom: 16px; padding: 20px 8px 10px; }
  h2 { margin: 0 14px 6px; font-size: 16px; font-weight: 650; }
  @media (max-width: 720px) { section { padding: 16px 2px 8px; } }
</style>
