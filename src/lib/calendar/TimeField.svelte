<!-- A clock time you can type ("18:30", "1830", "6pm") or step by 15 minutes with the arrow keys. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { STEP, snap, parseClock, toHHMM, endAt } from "../calendar-time";

  let {
    value,
    after = null,
    label,
    disabled = false,
    invalid = $bindable(false),
    onchange,
  }: { value: number; after?: number | null; label: string; disabled?: boolean; invalid?: boolean; onchange: (v: number) => void } = $props();

  let text = $state("");
  let typing = false;
  // The last value seen while mounted: the form can close before blur fires, and `value` may be gone by then.
  let last = 0;
  // Show changes made from outside (quick add, the start field moving the end) unless the user is typing here.
  $effect(() => {
    const v = value;
    last = v;
    untrack(() => !typing && (text = toHHMM(v)));
  });

  let was = 0; // the value when the typing began: after "1" of "14:00" the end would already be another one
  const bad = $derived(parseClock(text) === null);
  // The form blocks Add and Save while this is true.
  $effect(() => { invalid = bad; });

  function input() {
    if (!typing) was = value;
    typing = true;
    const m = parseClock(text);
    if (m !== null) onchange(after === null ? m : endAt(m, after, was));
  }

  function keydown(e: KeyboardEvent) {
    const step = e.key === "ArrowUp" ? STEP : e.key === "ArrowDown" ? -STEP : 0;
    if (!step) return;
    e.preventDefault();
    const next = snap(value + step - (value % STEP ? step / 2 : 0));
    const lo = after === null ? 0 : after + STEP;
    const hi = after === null ? 1440 - STEP : Math.max(after + 1440, value + STEP);
    const v = Math.min(hi, Math.max(lo, next));
    typing = false;
    text = toHHMM(v);
    onchange(v);
  }
</script>

<input
  class:bad
  bind:value={text}
  oninput={input}
  onkeydown={keydown}
  onfocus={(e) => (e.currentTarget as HTMLInputElement).select()}
  onblur={() => bad || ((typing = false), (text = toHHMM(last)))}
  aria-label={label}
  aria-invalid={bad}
  inputmode="numeric"
  autocomplete="off"
  spellcheck="false"
  maxlength="8"
  {disabled}
/>

<style>
  input {
    width: calc(5ch + 20px); min-height: 32px; padding: 0 8px;
    border: 0; border-radius: 10px;
    background: var(--bg-deep);
    font-size: 14px; text-align: center;
    font-variant-numeric: tabular-nums;
    box-shadow: inset 0 0 0 1px transparent;
  }
  input:hover:not(:disabled) { box-shadow: inset 0 0 0 1px var(--card-line); }
  input.bad { box-shadow: inset 0 0 0 1.5px var(--accent); }
</style>
