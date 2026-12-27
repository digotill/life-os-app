// Full screen, for any page: the window covers the screen, and the menu, the tabs and the window's buttons are away, so only the page is
// left. The button stands beside the window's own ones (routes/+layout.svelte), F11 does the same, and Escape or the X (WayBack.svelte) goes back.
import { tick } from "svelte";
import { getCurrentWindow } from "@tauri-apps/api/window";

export const whole = $state({ on: false });

/** The window covers the screen for as long as somebody asks for it: a film that ends its own full screen leaves this one. */
export const coverScreen = (on: boolean) => { getCurrentWindow().setFullscreen(on || whole.on).catch(() => {}); };

export function fill(on = !whole.on) {
  if (whole.on === on) return;
  const page = document.querySelector<HTMLElement>(".stage:not(.duo) .page"), was = page?.getBoundingClientRect();
  whole.on = on;
  coverScreen(on);
  // The page gets another width at once, and glides there from the middle it had while the menu slides away.
  if (page && was) void tick().then(() => {
    const now = page.getBoundingClientRect(), by = was.left + was.width / 2 - now.left - now.width / 2;
    if (Math.abs(by) > 1) page.closest(".stage")!.animate({ translate: [`${by}px 0`, "0 0"] }, { duration: 260, easing: "cubic-bezier(0.22, 1, 0.36, 1)" });
  });
}
