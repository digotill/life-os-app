// The user may fly between countries with the window open. The days on screen and every date formatter belong to the
// zone they were made in, so names and days would be one off. The window starts afresh once the computer's zone is another one.
// While something plays or is typed it waits with that, and the calendar takes its days over by itself (CalendarPage.svelte, `landed`).
import { saveAll } from "$lib/mind/autosave";
import { focus, music } from "$lib/focus.svelte";
import { player } from "$lib/media/own.svelte";
import { typedAnywhere } from "$lib/shell/closing";

export const zone = () => new Intl.DateTimeFormat().resolvedOptions().timeZone;
/** Nothing is typed, open, counting or playing, so a fresh start takes nothing away. Words in a form that was not sent count too, and those on a page that waits. */
const free = () =>
  !focus.running && !music.playing && !player.playing && !typedAnywhere() &&
  !document.activeElement?.matches("input, textarea, [contenteditable]") &&
  !document.querySelector('[role="dialog"]') &&
  ![...document.querySelectorAll<HTMLMediaElement>("audio, video")].some((m) => !m.paused);

/** Call in an `$effect`; it returns the cleanup. */
export function watchZone() {
  const made = zone();
  const look = async () => {
    if (zone() !== made && free() && (await saveAll())) location.reload();
  };
  const t = setInterval(look, 30_000);
  window.addEventListener("focus", look);
  return () => {
    clearInterval(t);
    window.removeEventListener("focus", look);
  };
}
