// The real icons of apps and games. Rust reads each one once and keeps it as a small file; the page asks only for what is on screen.
import { invoke } from "@tauri-apps/api/core";
import { url } from "$lib/media/library";
import { onPhone } from "$lib/phone";

const got = $state<Record<string, string | null>>({}); // kept while the window lives
const asked = new Set<string>();
const line: string[] = [];
let busy = false;

/** The icon's address, null when it has none, undefined while nobody knows. A phone only shows what the computer read before. */
export const iconOf = (id: string, icon: string | null = null) => { const p = icon ?? (onPhone() ? null : got[id]); return p && url(p); };

/** Asks for one icon, together with the others of the same moment. */
export function wantIcon(id: string) {
  if (asked.has(id) || onPhone()) return;
  asked.add(id);
  line.push(id);
  if (!busy) { busy = true; requestAnimationFrame(go); }
}
/** An update took the old picture away: the new one is read, once for each address that did not load. */
const lost = new Set<string>();
export function lostIcon(id: string, address: string) {
  if (lost.has(address) || onPhone()) return;
  lost.add(address);
  asked.delete(id);
  delete got[id];
  wantIcon(id);
}
async function go() {
  while (line.length) {
    const ids = line.splice(0, 8); // small steps, so the first ones show soon
    const now = await invoke<Record<string, string | null>>("app_icons", { ids }).catch(() => null);
    // No answer is not "no icon": the sign shows, and the next visit asks again.
    for (const id of ids) { got[id] = now?.[id] ?? null; if (now?.[id] === undefined) asked.delete(id); }
  }
  busy = false;
}
