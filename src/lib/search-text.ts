// Pure helpers for search: the readable text of a page file, its route, and match highlighting.
// No Tauri or $lib imports, so `npm test` runs it.

/** Dynamic route folders and the pages they serve. A folder not listed here is skipped. */
const DYNAMIC: Record<string, string[]> = {
  "/calendar/[view=view]": ["/calendar/day", "/calendar/week", "/calendar/month", "/calendar/year", "/calendar/details"],
  "/photos/[[view=albums]]": ["/photos", "/photos/screenshots", "/photos/albums", "/photos/review"],
};

/** Parts of a page in a file of their own, with words that Search has to find. */
export const PARTS: Record<string, string> = Object.fromEntries(Object.entries({
  "/pc/settings": ["Capture", "Dictation", "PcParts", "PillSays"], "/pc/settings#s-words": ["Dictionary"], "/settings#s-data": ["Backup", "HomeFolder"], "/jarvis/settings#s-key": ["ClaudeKey", "MakeFolders"],
}).flatMap(([href, all]) => all.map((f) => [`/src/lib/settings/${f}.svelte`, href])));

/** The routes a page file serves, e.g. `/src/routes/plan/goals/+page.svelte` gives `["/plan/goals"]`. */
export function routesOf(file: string): string[] {
  if (PARTS[file]) return [PARTS[file]];
  const dir = file.replace(/^.*?\/src\/routes/, "").replace(/\/\+page\.svelte$/, "") || "/";
  if (dir in DYNAMIC) return DYNAMIC[dir];
  return dir.includes("[") ? [] : [dir];
}

/** Drops every balanced `{...}` group, so `onclick={() => x}` and `{#if a > b}` go whole. */
function dropBraces(s: string): string {
  let out = "", depth = 0;
  for (const c of s) {
    if (c === "{") depth++;
    else if (c === "}" && depth) depth--;
    else if (!depth) out += c;
  }
  return out;
}

const ENT: Record<string, string> = { amp: "&", lt: "<", gt: ">", quot: '"', nbsp: " ", mdash: "\u2014", ndash: "\u2013", middot: "\u00b7", hellip: "\u2026", rarr: "\u2192", larr: "\u2190" };

/** The text a person reads on a page: script, style, tags and expressions removed, one entry per source line. */
export function pageText(src: string): string[] {
  const s = dropBraces(src.replace(/<script[\s\S]*?<\/script>|<style[\s\S]*?<\/style>|<!--[\s\S]*?-->/g, ""))
    .replace(/<(?:Part|Fold|Row)\b([^>]*)>/g, (_, a: string) => [...a.matchAll(/\b(?:title|label|line|help)="([^"]*)"/g)].map((m) => m[1]).join(": ")) // a setting's name and help
    .replace(/<[^>]*>/g, " "); // before the split, as a tag can run over several lines
  return s.split("\n")
    .map((l) => l.replace(/&(\w+);/g, (m, n) => ENT[n] ?? m).replace(/\s+/g, " ").replace(/ (?=[.,:;!?)](\s|$))/g, "").trim()) // a dot after a link or a number stays on its word
    .filter((l) => /\p{L}{2}/u.test(l));
}

/** Lower case and without accents, with every letter still in its place ("İ" becomes two), so a match can be marked in the text itself. */
export function fold(s: string) {
  const low = s.toLowerCase();
  if (!/[^\x00-\x7f]/.test(s)) return low;
  const bare = (c: string) => { const l = c.toLowerCase(), b = l.normalize("NFD").replace(/\p{M}/gu, ""); return b.length === c.length ? b : l.length === c.length ? l : c; };
  return [...s].map(bare).join("");
}

/** Splits text into plain and matched parts for the `<mark>` highlight. Capitals and accents do not count. */
export function split(text: string, q: string): { t: string; hit: boolean }[] {
  const n = fold(q.trim());
  if (!n) return [{ t: text, hit: false }];
  const low = fold(text), out: { t: string; hit: boolean }[] = [];
  let i = 0;
  for (let at = low.indexOf(n); at >= 0; at = low.indexOf(n, i)) {
    if (at > i) out.push({ t: text.slice(i, at), hit: false });
    out.push({ t: text.slice(at, at + n.length), hit: true });
    i = at + n.length;
  }
  if (i < text.length) out.push({ t: text.slice(i), hit: false });
  return out;
}

/** A line of a file as a page shows it: no list mark, box or heading mark. */
export const readable = (line: string) => line.trim().replace(/^(#{1,6}|>|[-*+]|\d+\.)\s+/, "").replace(/^\[[ xX]\]\s+/, "").replaceAll("**", "");

/** The text from a little before its first match, so the match is in view on one short line. */
export function around(text: string, q: string, before = 18) {
  const at = fold(text).indexOf(fold(q.trim()));
  if (at <= before + 6) return text;
  const cut = text.indexOf(" ", at - before) + 1;
  return `\u2026${text.slice(cut > 0 && cut <= at ? cut : at - before)}`;
}

/** The address that opens the very thing a line is from, so its words are on the page. `text` is the line as the file has it. */
export function addressOf(route: string, file: string, text: string) {
  if (route.includes("?")) return route; // search.rs named the thing already
  const to = (key: string, v: string) => `${route}?${key}=${encodeURIComponent(v)}`;
  const [, folder, stem] = /^([^/]+)\/([^/]+)\.md$/i.exec(file) ?? []; // what is put away stands a folder deeper
  if (/^(projects|work)\//.test(file)) return to("project", file);
  if (file === "todo.md") return to("tab", /^\s*[-*+] \[x\]/i.test(text) ? "done" : "open");
  if (folder === "trips") return to("trip", file);
  if (folder === "journal") return to("day", stem);
  if (folder === "lists") return to("list", file);
  if (/^(notes|lists)\/archive\//.test(file)) return to("away", file); // the line where it can come back
  return folder === "notes" ? to("note", stem) : route;
}
