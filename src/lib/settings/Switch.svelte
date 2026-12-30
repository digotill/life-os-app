<!-- An on/off switch, the one switch of the app: a groove in the glass, and a wide bright knob that springs across. On, the groove fills with the
     accent and a tick comes up on the knob, so it is not told by the colour alone. `small`: one in a line of text, inside a <label> that is pressed with it. -->
<script lang="ts">
  let { on, label, disabled = false, small = false, onchange }: { on: boolean; label: string; disabled?: boolean; small?: boolean; onchange: (on: boolean) => void } = $props();
</script>

<button type="button" class="switch" class:small role="switch" aria-checked={on} aria-label={label} {disabled} onclick={() => onchange(!on)}>
  <span class="fill" aria-hidden="true"></span>
  <span class="knob"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.6 8.4l3 3 5.8-6.2" /></svg></span>
</button>

<style>
  .switch {
    --x: 0px; --go: 18px;
    position: relative;
    flex: none;
    width: 50px;
    height: 28px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--ink) 30%, var(--card)); /* off is seen on any wallpaper, also in the light */
    box-shadow: inset 0 1px 3px rgb(0 0 0 / 0.22), inset 0 0 0 1px color-mix(in srgb, var(--ink) 14%, transparent);
  }
  :global([data-scheme="dark"]) .switch { background: color-mix(in srgb, var(--ink) 13%, transparent); box-shadow: inset 0 1px 4px rgb(0 0 0 / 0.45), inset 0 0 0 1px color-mix(in srgb, var(--ink) 16%, transparent); }
  .fill {
    position: absolute; inset: 0; border-radius: inherit; opacity: 0;
    background: linear-gradient(105deg, color-mix(in oklab, var(--accent) 88%, #fff), var(--accent) 45%, color-mix(in oklab, var(--accent) 84%, #000));
    box-shadow: 0 2px 9px color-mix(in srgb, var(--accent) 34%, transparent), inset 0 1px 0 rgb(255 255 255 / 0.3);
    transition: opacity 200ms var(--ease-out);
  }
  .switch[aria-checked="true"] { --x: var(--go); }
  .switch[aria-checked="true"] .fill { opacity: 1; }
  .knob {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 26px;
    height: 22px;
    display: grid;
    place-items: center;
    border-radius: 999px;
    background: linear-gradient(#fff, #ece8e4);
    box-shadow: 0 2px 5px rgb(0 0 0 / 0.3), 0 0 0 0.5px rgb(0 0 0 / 0.08), inset 0 1px 0 #fff;
    transform: translateX(var(--x));
    transition: transform 320ms var(--spring);
  }
  .knob svg { width: 15px; height: 15px; fill: none; stroke: color-mix(in oklab, var(--accent) 62%, #000); stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; opacity: 0; transform: scale(0.5); transition: transform 260ms var(--spring), opacity 140ms var(--ease-out); }
  .switch[aria-checked="true"] .knob svg { opacity: 1; transform: none; }
  .switch:not([aria-checked="true"]) .knob { opacity: 0.86; }
  .switch:active:not(:disabled) .knob { transform: translateX(var(--x)) scale(1.1, 0.92); } /* it gives under the finger */
  .small { --go: 14px; width: 38px; height: 22px; }
  .small .knob { top: 2px; left: 2px; width: 20px; height: 18px; }
  .small .knob svg { width: 12px; height: 12px; }
  .switch:disabled { opacity: 0.45; cursor: default; }
  .switch::before { content: ""; position: absolute; inset: -8px -4px; } /* 44 px high to press, also with a mouse */
  .small::before { display: none; } /* its line is what is pressed */
</style>
