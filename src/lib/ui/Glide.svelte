<!-- The sliding marker of an option bar: Segmented's pattern for a bar whose buttons differ in size, wrap onto two lines or
     rest on a fill of their own. Put it first in the bar. It finds the chosen button beside it (aria-checked, -selected,
     -pressed or -current) and slides there; only its transform moves. With nothing chosen it is not shown.
     `at` marks a part of the button instead of all of it. The bar sets --glide and --glide-shadow for its own colours,
     and --glide-round for buttons that are no pills.
     A button with a resting fill takes class="glide-chip" (and --rest), so the fill lies under the marker. -->
<script lang="ts">
  let { at = "" }: { at?: string } = $props();

  const CHOSEN = ["checked", "selected", "pressed", "current"].map((a) => `:scope > [aria-${a}="true"]`).join();

  function follow(m: HTMLElement) {
    const bar = m.parentElement!;
    let was: HTMLElement | null = null, box = "", stood = false;
    const watched = new WeakSet<Element>([m]);
    function place() {
      // A count or a late font changes a button, not always the bar. Watching one twice would report it again, every frame.
      for (const b of bar.children) if (!watched.has(b)) { watched.add(b); sized.observe(b); }
      const on = bar.querySelector<HTMLElement>(CHOSEN);
      const el = at ? on?.querySelector<HTMLElement>(at) : on;
      if (!el?.offsetWidth) { m.style.opacity = "0"; was = null; return; }
      const { offsetWidth: w, offsetHeight: h } = el;
      // A part of a button counts from the button while that is pressed: its small shrink makes it the parent of all in it.
      let x = 0, y = 0;
      for (let e: HTMLElement | null = el; e && e !== bar; e = e.offsetParent as HTMLElement | null) { x += e.offsetLeft; y += e.offsetTop; }
      const next = `${x} ${y} ${w} ${h}`;
      if (el === was && next === box) return; // a slide on its way is left alone
      // It slides only when the choice changed, from where it is now, also in the middle of a slide.
      const from = was && el !== was ? m.getBoundingClientRect() : null;
      const home = `translate(${x}px, ${y}px)`;
      m.style.transition = "none";
      m.style.width = `${w}px`;
      m.style.height = `${h}px`;
      m.style.transform = home;
      if (from) {
        const to = m.getBoundingClientRect();
        m.style.transform = `translate(${x + from.left - to.left}px, ${y + from.top - to.top}px) scale(${from.width / to.width}, ${from.height / to.height})`;
      }
      if (stood) {
        void m.offsetWidth; // the start is taken before the transition is back
        m.style.transition = "";
        m.style.transform = home;
      }
      m.style.opacity = "1"; // with the page it stands at once, so nothing has to be laid out for a start
      stood = true;
      was = el;
      box = next;
    }
    const sized = new ResizeObserver(place);
    const changed = new MutationObserver(place);
    changed.observe(bar, { subtree: true, childList: true, characterData: true, attributeFilter: ["aria-checked", "aria-selected", "aria-pressed", "aria-current"] });
    sized.observe(bar); // it answers before the first paint, when the whole page is laid out once
    return { destroy() { sized.disconnect(); changed.disconnect(); } };
  }
</script>

<span class="glide" aria-hidden="true" use:follow></span>

<style>
  .glide {
    position: absolute;
    left: 0;
    top: 0;
    z-index: var(--glide-z, -1);
    border-radius: var(--glide-round, 999px);
    background: var(--glide, var(--card));
    box-shadow: var(--glide-shadow, var(--shadow));
    transform-origin: 0 0;
    opacity: 0;
    pointer-events: none;
    transition: transform 320ms var(--spring), opacity 150ms var(--ease-out);
  }
  :global(:has(> .glide)) { position: relative; isolation: isolate; }
  :global(.glide-chip) { position: relative; }
  :global(.glide-chip::before) { content: ""; position: absolute; inset: 0; z-index: -2; border-radius: inherit; background: var(--rest, var(--hover)); transition: opacity 200ms var(--ease-out); }
  :global(.glide-chip:is([aria-checked="true"], [aria-pressed="true"])::before) { opacity: 0; }
</style>
