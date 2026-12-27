<!-- An on/off switch: the knob springs across, the track colour fades. `small`: one in a line of text, inside a <label> that is pressed with it. -->
<script lang="ts">
  let { on, label, disabled = false, small = false, onchange }: { on: boolean; label: string; disabled?: boolean; small?: boolean; onchange: (on: boolean) => void } = $props();
</script>

<button type="button" class="switch" class:small role="switch" aria-checked={on} aria-label={label} {disabled} onclick={() => onchange(!on)}>
  <span class="knob"></span>
</button>

<style>
  .switch {
    --x: 0px;
    position: relative;
    flex: none;
    width: 42px;
    height: 26px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--ink) 42%, var(--card)); /* off is seen on any wallpaper, also in the light */
    transition: background-color 200ms var(--ease-out);
  }
  :global([data-scheme="dark"]) .switch { background: color-mix(in srgb, var(--ink) 15%, var(--card)); }
  .switch[aria-checked="true"], :global([data-scheme="dark"]) .switch[aria-checked="true"] { --x: 16px; background: var(--accent); }
  .knob {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: var(--card);
    box-shadow: 0 1px 3px color-mix(in srgb, var(--shade) 28%, transparent);
    transform: translateX(var(--x));
    transition: transform 320ms var(--spring), background-color 200ms var(--ease-out);
  }
  :global([data-scheme="dark"]) .knob { background: var(--ink-soft); }
  .switch[aria-checked="true"] .knob { background: var(--accent-ink); }
  .switch:active:not(:disabled) .knob { transform: translateX(var(--x)) scale(0.88); }
  .small { width: 30px; height: 18px; }
  .small[aria-checked="true"] { --x: 12px; }
  .small .knob { top: 2px; left: 2px; width: 14px; height: 14px; }
  .switch:disabled { opacity: 0.45; cursor: default; }
  .switch::before { content: ""; position: absolute; inset: -9px -4px; } /* 44 px high to press, also with a mouse */
  .small::before { display: none; } /* its line is what is pressed */
</style>
