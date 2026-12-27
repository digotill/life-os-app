// One clock for the greetings: a window left open never says "Good morning" at 15:00.
import { createSubscriber } from "svelte/reactivity";
import { shared } from "$lib/shell/keep.svelte";

const watch = createSubscriber((update) => shared(() => {
  const t = setInterval(update, 15_000);
  window.addEventListener("focus", update); // back from sleep: at once
  return () => { clearInterval(t); window.removeEventListener("focus", update); };
}));

/** The time now. Inside $derived or markup it keeps up by itself. */
export const clock = () => (watch(), new Date());
