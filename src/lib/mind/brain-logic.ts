// The second brain as the page shows it: its folders one level at a time, and a note as headings, lines and links. Pure, so tests/here.test.mjs runs it.

/** A text file. `file` starts with the name of its place, "Notes/Private/rules/git.md". `shut`: Jarvis does not see it. */
export type Page = { file: string; name: string; folder: string; at: number; shut: boolean };
export type Folder = { path: string; name: string; /** the files in it, deep down */ n: number };

export const nameOf = (path: string) => path.slice(path.lastIndexOf("/") + 1);
/** Is `path` one of these folders, or in one? */
export const under = (path: string, folders: string[]) => folders.find((f) => path.toLowerCase() === f.toLowerCase() || path.toLowerCase().startsWith(f.toLowerCase() + "/"));

/** The word the memory files start with (brain.rs), and me.md among them. */
export const OWN = "Jarvis", ABOUT = "Jarvis/About me.md";
/** The name of a note, without its folder and its end. */
export const namesOf = (file: string) => nameOf(file).replace(/\.(md|txt)$/i, "");
/** The part of the map a folder belongs to, which has one colour: "Notes/Private/rules" is in "Notes/Private". */
export const groupOf = (folder: string) => folder.split("/").slice(0, 2).join("/");
/** The links by the place of their notes in this list. Rust counts by its own list, which can be a moment older. */
export function linksIn(pages: Page[], map: { files: string[]; links: [number, number][] }): [number, number][] {
  const at = new Map(pages.map((p, i) => [p.file, i])), out = new Map<number, [number, number]>(); // each pair once
  for (const [a, b] of map.links) {
    const x = at.get(map.files[a]), y = at.get(map.files[b]);
    if (x !== undefined && y !== undefined && x !== y) out.set(Math.min(x, y) * pages.length + Math.max(x, y), [x, y]);
  }
  return [...out.values()];
}

/** What stands right in a folder. */
export function inside(all: Page[], folder: string): { folders: Folder[]; pages: Page[] } {
  const count = new Map<string, number>(), pages: Page[] = [], top = folder + "/";
  for (const p of all) {
    if (p.folder === folder) pages.push(p);
    else if (p.folder.startsWith(top)) { const next = top + p.folder.slice(top.length).split("/")[0]; count.set(next, (count.get(next) ?? 0) + 1); }
  }
  return { folders: [...count].map(([path, n]) => ({ path, name: nameOf(path), n })).sort((a, b) => a.name.localeCompare(b.name)), pages };
}

export type Part = { t: string; /** bold */ b?: true; /** the note it leads to */ to?: string };
/** `n`: the level of a heading, or how far a line stands in. */
export type Block = { kind: "h" | "p" | "li" | "code"; n: number; parts: Part[] };

const parts = (s: string): Part[] => s.split(/(\[\[[^\]]+\]\]|\*\*[^*]+\*\*)/).filter(Boolean).map((t) => {
  const link = /^\[\[([^\]|#]*)(?:#[^\]|]*)?(?:\|([^\]]+))?\]\]$/.exec(t);
  if (link?.[1]) return { t: link[2] ?? link[1], to: link[1].trim() };
  return /^\*\*.+\*\*$/.test(t) ? { t: t.slice(2, -2), b: true as const } : { t };
});

/** The words that stand between the two --- on top are for programs, and stay out. */
export function blocks(text: string): Block[] {
  const out: Block[] = [], lines = text.replace(/^\uFEFF?---\r?\n[\s\S]*?\r?\n---(?:\r?\n|$)/, "").split(/\r?\n/);
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i];
    if (/^\s*```/.test(l)) {
      const code: string[] = [];
      while (++i < lines.length && !/^\s*```/.test(lines[i])) code.push(lines[i]);
      out.push({ kind: "code", n: 0, parts: [{ t: code.join("\n") }] });
      continue;
    }
    if (!l.trim()) continue;
    const h = /^(#{1,6})\s+(.*)$/.exec(l), li = /^(\s*)(?:[-*+]|\d+[.)])\s+(?:\[[ xX]\]\s+)?(.*)$/.exec(l);
    if (h) out.push({ kind: "h", n: h[1].length, parts: parts(h[2]) });
    else if (li) out.push({ kind: "li", n: Math.min(4, Math.floor(li[1].replace(/\t/g, "  ").length / 2)), parts: parts(li[2]) });
    else out.push({ kind: "p", n: 0, parts: parts(l.trim()) });
  }
  return out;
}
