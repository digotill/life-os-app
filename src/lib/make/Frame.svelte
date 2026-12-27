<!-- A tool in its locked frame (frame.ts). It shows once it has the colours of the app, so nothing flashes. One that does not answer any
     more can be ended here, and ends by itself after a while. It starts anew when the page comes back: what it kept is still there. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import { hold } from "$lib/mind/autosave";
  import { saving } from "$lib/run";
  import { whileShown } from "$lib/shell/keep.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { lock, shell } from "./frame";
  import { inTurn } from "./make-logic";
  import { letters, onLook, theme } from "./theme";

  /** `turn`: another value opens it anew, such as after a repair. */
  let { name, turn = "", onkeepfail }: { name: string; turn?: string; onkeepfail?: (why: string) => void } = $props();
  let box = $state<HTMLDivElement>();
  let up = $state(false), quiet = $state(false), over = $state<"" | "much" | "quiet" | "ended" | "newer">(""), problem = $state("");
  let again = $state(0), late = $state(false);

  function run() {
    const mine = name, into = box;
    if (!into) return;
    let gone = false, newer = false, end = () => {};
    up = quiet = late = false;
    over = "";
    problem = "";
    const slow = setTimeout(() => (late = true), 8000);
    (async () => {
      try {
        // What it kept comes first. When that cannot be read the tool does not start: it would find nothing, and keep that.
        const has = await inTurn(mine, () => invoke<{ text: string; since: number; odd: boolean }>("make_kept", { name: mine }));
        const [src] = await Promise.all([invoke<string>("make_show", { name: mine, probe: false }), letters()]);
        if (gone) return;
        if (has.odd) onkeepfail?.("What this tool kept cannot be read. The file is kept.json in its folder.");
        const el = shell(src, mine);
        const tool = lock(el, theme, {
          ready: () => { up = true; el.classList.add("up"); clearTimeout(slow); },
          keep: (text) => saving(inTurn(mine, async () => {
            if (newer) return false;
            try { has.since = await invoke<number>("make_keep", { name: mine, text, since: has.since }); has.text = text; return true; } catch (e) {
              newer = String(e).startsWith("Changed on disk");
              if (!newer) onkeepfail?.(String(e)); else if (!gone) { stop(); over = "newer"; }
              return false;
            }
          })),
          kept: () => inTurn(mine, async () => has.text),
          quiet: (yes) => (quiet = yes),
          over: (why) => { over = why; quiet = false; },
        });
        const off = onLook(tool.theme), free = hold(tool.heardAll);
        end = () => { off(); free(); tool.end(); el.remove(); };
        into.append(el);
      } catch (e) { if (!gone) problem = String(e); }
    })();
    return () => { gone = true; clearTimeout(slow); end(); };
  }
  let close: (() => void) | void;
  /** By value: the list is read again with each focus of the window, and the same tool in a new list is no reason to start it anew. */
  const which = $derived(`${name}\n${turn}\n${again}`);
  whileShown(() => { void [which, box]; close = untrack(run); return close; });
  const stop = () => { close?.(); over = "ended"; quiet = false; };
</script>

<div class="tool" class:up>
  <div class="in" bind:this={box}></div>
  {#if problem || over}
    <div class="say nobar" role="alert">
      <p>{#if problem}{problem}{:else if over === "much"}The tool was ended: it never stopped sending messages.{:else if over === "quiet"}The tool was ended: it did not answer any more.{:else if over === "newer"}This tool was used on another computer meanwhile, so it was ended here.{:else}The tool is ended.{/if}</p>
      {#if over === "newer"}<p class="soft">Start it again to go on with what is new. What stood here is in its folder, as “kept, the other one”.</p>
      {:else if over && over !== "ended"}<p class="soft">A step back, or a word about it in the box, may help.</p>{/if}
      <button class="btn" onclick={() => again++}>{problem ? "Try again" : "Start it again"}</button>
    </div>
  {:else if quiet}
    <div class="band float" role="status"><span>The tool does not answer.</span><button class="btn sm" onclick={stop}>End it</button></div>
  {:else if !up}
    <div class="wait"><Skeleton lines={5} />{#if late}<p class="soft" role="status">It takes long to open.</p>{/if}</div>
  {/if}
</div>

<style>
  .tool { position: relative; min-width: 0; min-height: 0; height: 100%; }
  .in { position: absolute; inset: 0; }
  .in :global(iframe) { display: block; width: 100%; height: 100%; border: 0; border-radius: inherit; opacity: 0; transition: opacity 180ms var(--ease-out); }
  .in :global(iframe.up) { opacity: 1; }
  .wait, .say { position: absolute; inset: 0; padding: 26px; }
  .wait { pointer-events: none; }
  .say { display: grid; align-content: safe center; justify-items: center; gap: 12px; text-align: center; overflow: auto; }
  .say p { margin: 0; max-width: 46ch; font-size: 16px; overflow-wrap: anywhere; }
  .soft, .say .soft { font-size: 14px; color: var(--ink-soft); }
  .band { position: absolute; inset: 12px 12px auto; margin: 0 auto; width: fit-content; max-width: calc(100% - 24px); display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; padding: 8px 14px; border-radius: 18px; font-size: 14.5px; }
</style>
