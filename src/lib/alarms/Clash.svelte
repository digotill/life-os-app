<!-- "You have a timer on": the question before Focus and a timer swap places. One in the layout, for every place that starts one of them. -->
<script lang="ts">
  import { focus } from "$lib/focus.svelte";
  import { alarms, clash } from "./store.svelte";
  import { clockOf } from "./logic";

  let box = $state<HTMLDialogElement>();
  $effect(() => { if (clash.asks && !box?.open) box?.showModal(); });
  $effect(() => { if (!clash.asks) box?.close(); });
  const shut = () => clash.answer(false);
</script>

<dialog class="float" bind:this={box} aria-labelledby="clash-t" onclose={shut} onpointerdown={(e) => { if (e.target === box) shut(); }}>
  {#if clash.asks}
    <div class="in">
      {#if clash.asks === "focus"}
        <h2 id="clash-t">Start Focus?</h2>
        <p>You have a timer on, <b>{clockOf(alarms.left)}</b> left. Focus turns it off.</p>
      {:else}
        <h2 id="clash-t">Start the timer?</h2>
        <p>You are in Focus, <b>{clockOf(Math.ceil(focus.left / 1000))}</b> left. The timer ends it, and your minutes are kept.</p>
      {/if}
      <div class="two">
        <!-- svelte-ignore a11y_autofocus -->
        <button class="btn pri" autofocus onclick={() => clash.answer(true)}>{clash.asks === "focus" ? "Start Focus" : "Start the timer"}</button>
        <button class="btn" onclick={shut}>{clash.asks === "focus" ? "Keep the timer" : "Stay in Focus"}</button>
      </div>
    </div>
  {/if}
</dialog>

<style>
  dialog { width: min(400px, calc(100vw - 32px)); margin: auto; padding: 0; border-radius: 24px; color: var(--ink); }
  dialog[open] { animation: in 220ms var(--ease-out); }
  dialog::backdrop { background: rgb(0 0 0 / 0.35); }
  .in { padding: 22px 24px 20px; }
  h2 { margin: 0 0 6px; font-size: 22px; }
  p { margin: 0 0 18px; line-height: 1.45; color: var(--ink-soft); }
  b { color: var(--ink); font-variant-numeric: tabular-nums; }
  .two { display: flex; flex-wrap: wrap; gap: 8px; }
  .two .btn { flex: 1; min-height: 44px; white-space: nowrap; }
  @keyframes in { from { opacity: 0; transform: translateY(10px) scale(0.97); } }
</style>
