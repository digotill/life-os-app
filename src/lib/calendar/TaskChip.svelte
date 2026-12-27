<!-- A dated to-do, goal step or project task in a calendar view: an outlined chip with a round tick, apart from events.
     The tick works right here, and a ticked one stays until the lists are read again, so a wrong press can be taken back.
     The words open its card; with `onpull` they can be dragged into the hours. -->
<script lang="ts">
  import type { Beside, Due } from "./beside.svelte";

  let { due, beside, style = "", wrap = false, pulling = false, onopen, onpull }: {
    due: Due; beside: Beside; style?: string; wrap?: boolean; pulling?: boolean; onopen: (el: Element) => void; onpull?: (e: PointerEvent) => void;
  } = $props();
  const done = $derived(due.it.done);
</script>

<span class="task" class:wrap class:done class:pulling class:pulls={!!onpull} {style}>
  <button class="tick" role="checkbox" aria-checked={done} aria-label={due.name} onclick={(e) => (e.stopPropagation(), beside.tick(due))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg></button>
  <button class="t" onpointerdown={onpull} onclick={(e) => (e.stopPropagation(), onopen(e.currentTarget))}><span>{due.name}</span></button>
</span>

<style>
  /* As big and clear as an event; the outline and the tick box set it apart. The view sets the height. */
  .task {
    min-width: 0; margin: 0 3px;
    display: flex; align-items: stretch;
    border-radius: var(--radius-sm); overflow: hidden;
    border: 1.5px solid color-mix(in oklab, var(--todo, var(--accent)) 55%, var(--glass-solid));
    background: var(--glass-solid); color: var(--ink);
    font-size: 12px; font-weight: 600; line-height: 14px;
    transition: border-color 150ms var(--ease-out), opacity 150ms var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .task:hover { border-color: var(--todo, var(--accent)); }
  }
  /* The press takes the whole left end of the chip, the box is what shows. */
  .tick { flex: none; display: grid; place-items: center; width: var(--box, 26px); }
  .tick svg {
    width: var(--ring, 14px); height: var(--ring, 14px); border-radius: 50%; box-shadow: inset 0 0 0 1.5px var(--todo, var(--accent));
    fill: none; stroke: transparent; stroke-width: 2.6; stroke-linecap: round; stroke-linejoin: round;
    transition: transform 160ms var(--ease-out), background-color 150ms var(--ease-out);
  }
  .tick:active svg { transform: scale(0.85); }
  @media (hover: hover) and (pointer: fine) {
    .tick:hover svg { background: color-mix(in oklab, var(--todo, var(--accent)) 22%, transparent); }
  }
  .done { opacity: 0.65; }
  .pulling { opacity: 0.4; }
  .pulls .t { cursor: grab; touch-action: manipulation; user-select: none; }
  .done .tick svg { background: var(--todo, var(--accent)); stroke: var(--todo-ink, var(--accent-ink)); }
  .done .t { text-decoration: line-through; }
  .t { flex: 1; min-width: 0; display: flex; align-items: center; padding: 0 8px 0 0; color: inherit; font: inherit; text-align: left; outline-offset: -2px; border-radius: var(--radius-sm); }
  .t span { min-width: 0; padding-bottom: 3px; margin-bottom: -3px; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  /* Day and Week have the room: the name takes a second line before it is cut. */
  .wrap .t { padding-block: 4px; }
  .wrap .t span { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; white-space: normal; line-height: 15px; padding-bottom: 1px; margin-bottom: -1px; } /* room for the feet of g and p, none for the tops of a third line */
</style>
