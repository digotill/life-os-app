// The frame around the thing that has the focus. The browser draws its own after any key, also after a press with the mouse and then Alt
// or Space. Here one shows only while he moves with Tab: `data-tab` stands on <html> for that long, the one rule for it is in app.css.
// No Tauri or $lib imports, so `npm test` runs it.

type Press = { type: string; key?: string; altKey?: boolean; ctrlKey?: boolean; metaKey?: boolean };
/** Whether the frame shows after this: Tab brings it, a press with the mouse or a finger takes it away, any other key changes nothing.
    Alt+Tab and Ctrl+Tab go to another window or tab, so they are no move. */
export const shows = (was: boolean, e: Press) => (e.type === "pointerdown" ? false : was || (e.key === "Tab" && !e.altKey && !e.ctrlKey && !e.metaKey));

export function frames() {
  const el = document.documentElement;
  const on = (e: Event) => el.toggleAttribute("data-tab", shows(el.hasAttribute("data-tab"), e as KeyboardEvent));
  for (const n of ["keydown", "pointerdown"]) addEventListener(n, on, true);
  return () => { for (const n of ["keydown", "pointerdown"]) removeEventListener(n, on, true); };
}
