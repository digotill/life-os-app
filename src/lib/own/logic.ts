// Pure rules of the sections of one's own. No Tauri or $lib imports, so node can test it.

/** The kinds of part, in the order they are offered. */
export const KINDS = [
  { v: "files", label: "Files", title: "Files" }, { v: "list", label: "List to tick", title: "List" }, { v: "cards", label: "Links and cards", title: "Links" },
  { v: "notes", label: "Notes", title: "Notes" }, { v: "table", label: "Table", title: "Table" }, { v: "numbers", label: "Numbers over time", title: "Numbers" },
] as const;

/** "make a section in PC for my installers": what the window that makes one starts with. Null for other words. */
export function wish(q: string, homes: string[]): { name: string; under: string } | null {
  const s = q.trim().replace(/\s+/g, " ").replace(/[.!?]$/, "");
  const m = /^(?:(?:hey |ok )?jarvis,? )?(?:please |can you |could you |i want to |i want you to )*(?:make|add|create|build|new)(?: me)?(?: an?| the)?(?: new)? (?:section|subsection|sub-section|tab|subtab|sub-tab)\b(.*)$/i.exec(s);
  if (!m) return null;
  let rest = m[1].replace(/^[\s:,-]+/, ""), under = "";
  const home = (t: string) => homes.find((h) => h.toLowerCase() === t.toLowerCase()) ?? "";
  // The place may stand before the name or after it.
  const names = homes.map((h) => h.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|"), place = names && new RegExp(`(?:^|\\s)(?:inside(?: of)?|in|under|to)(?: the)? (${names})(?: (?:section|tab|page))?(?=$|\\s|,)`, "i").exec(rest);
  if (place) { under = home(place[1]); rest = (rest.slice(0, place.index) + " " + rest.slice(place.index + place[0].length)).trim(); }
  const name = rest.replace(/^(?:and )?(?:for|call it|name it|called|named|to keep|to store|with|where i can (?:keep|store|add))\s+/i, "").replace(/^(?:all |my |the |a )+/i, "").replace(/^["“'](.*)["”']$/, "$1").trim();
  if (name.length > 40) return null; // a whole story: Jarvis reads that
  return { name: name && name[0].toUpperCase() + name.slice(1), under };
}

/** "hide music", "show games again": the name in the menu or the tab. The whole name must be said, as "show photos" may also be a search. */
export function hideWish(q: string, names: { what: string; label: string; off: boolean }[]): { what: string; label: string; off: boolean } | null {
  const m = /^(hide|turn off|show|unhide|turn on|bring back)(?: the)? (.+?)(?: (?:page|tab|section))?(?: again)?$/i.exec(q.trim().replace(/\s+/g, " "));
  if (!m) return null;
  const off = /^(?:hide|turn off)$/i.test(m[1]), n = names.find((n) => n.label.toLowerCase() === m[2].toLowerCase() && n.off !== off);
  return n ? { ...n, off } : null;
}

const UNITS = ["B", "KB", "MB", "GB", "TB"];
export function sizeSays(n: number): string {
  let i = 0;
  while (n >= 1000 && i < UNITS.length - 1) { n /= 1024; i++; }
  return `${n >= 10 || i < 2 ? Math.round(n) : Math.round(n * 10) / 10} ${UNITS[i]}`;
}
/** The end of a file name, for its small sheet: "exe". A folder and a file without one have none. */
export const endOf = (name: string) => /\.([a-z0-9]{1,5})$/i.exec(name)?.[1].toLowerCase() ?? "";
/** The name of a file without its end. */
export const bareOf = (name: string) => (endOf(name) ? name.replace(/\.[a-z0-9]{1,5}$/i, "") : name);
/** "example.com" of a link. */
export const siteOf = (link: string) => { try { return new URL(link).hostname.replace(/^www\./, ""); } catch { return link; } };
/** What a card is called: its name, else the site and the path of its link, "192.168.1.1/admin", else its words. */
export function cardName([name = "", link = "", words = ""]: string[]): string {
  if (name.trim() || !link.trim()) return name.trim() || words.trim();
  try { const u = new URL(link), path = (u.pathname + u.search).replace(/\/$/, ""); let said = path; try { said = decodeURI(path); } catch { /* as it is written */ } return u.host.replace(/^www\./, "") + said || link; } catch { return link; }
}

/** What an answer of the copy says. */
export const copied = (n: { copied: number; skipped: number }) =>
  [n.copied && `${n.copied} ${n.copied === 1 ? "file" : "files"} added`, n.skipped && `${n.skipped} ${n.skipped === 1 ? "was" : "were"} there already`].filter(Boolean).join(", ") || "Nothing was added";

/** Which parts take the whole width: files, cards and tables do, and a small one with nobody beside it. */
export function wides(kinds: string[]): boolean[] {
  const big = kinds.map((k) => k === "files" || k === "cards" || k === "table"), out = [...big];
  for (let i = 0; i < kinds.length; i++) if (!big[i]) { if (i + 1 < kinds.length && !big[i + 1]) i++; else out[i] = true; }
  return out;
}
