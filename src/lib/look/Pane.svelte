<!-- The glass of the side menu, drawn once, for while a page moves. In liquid glass the blur with the bend is worked out again for each picture of
     a move: that was half of all the graphics chip had to do, and it lost two to three times as many pictures as frosted glass. Only the
     wallpaper lies behind this menu, so what the glass shows stays the same: `drawn` is a finished layer, which costs nothing to show again.
     - `live`: the real glass, at rest. A part of its own with nothing drawn in it: on the menu's own ground (::before in the layout) that ground,
       its edge and its shadow were drawn anew each time the glass went off and on, up to 70 ms of the graphics chip right at the press.
     - `shade`: the shadow of the menu, the dear part of that ground. The ground changes its colour for 400 ms on the way out of Lyrics.
     - `under`: the accent that spills on the way to another name would lie behind the finished glass. So it is played in here too (spill() in motion.ts).
     The rules that change over stand in look.css, and there stands also when they must not. -->
<script lang="ts">
  import Paint from "./Paint.svelte";
</script>

<div class="drawn" aria-hidden="true"><div class="bent"><div class="soft"><div class="all"><Paint /></div></div></div></div>
<div class="live" aria-hidden="true"></div>
<div class="under" aria-hidden="true"><div class="blob"></div></div>
<div class="shade" aria-hidden="true"></div>

<style>
  div { position: absolute; inset: 0; pointer-events: none !important; }
  .drawn { --lens: inherit; z-index: -2; border-radius: 20px; overflow: hidden; contain: strict; will-change: transform, opacity; opacity: 0.004; } /* 0 would draw nothing ahead */
  .live { --lens: inherit; z-index: -2; border-radius: 20px; will-change: opacity; } /* its blur stands in look.css, with the rest of the glass */
  .shade { z-index: -2; border-radius: 20px; box-shadow: var(--shadow); will-change: transform; }
  .under { z-index: -2; border-radius: 20px; overflow: hidden; contain: strict; visibility: hidden; }
  .blob { inset: auto; width: 400px; height: 400px; border-radius: 50%; background: radial-gradient(closest-side, var(--accent) 60%, transparent); }
  .bent { --lens: inherit; overflow: hidden; filter: var(--lens,) saturate(1.35); }
  .soft { inset: -20px; overflow: hidden; filter: blur(var(--soften)); }
  .all { inset: auto; left: 8px; top: 10px; width: 100vw; height: 100vh; } /* the menu stands at 12 and 10 in the window: 20 less */
</style>
