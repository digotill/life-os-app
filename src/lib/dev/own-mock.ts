// Made-up answers of the sections of one's own, for the page server.
type A = any;
let n = 100;
const line = (fields: string[], done = false) => ({ line: ++n, raw: `r${n}`, fields, done });
const part = (title: string, kind: string, more: A = {}) => ({ line: ++n, raw: `## ${title} · ${kind}`, title, kind, folder: "", head: null, rows: [], text: "", files: [], ...more });
const file = (name: string, size: number, folder = false) => ({ name, size, at: 1766000000, folder });
const seen = (() => { try { return localStorage.getItem("mock.own"); } catch { return null; } })();
const sample = () => [
  { id: "installers", name: "Installers", under: "PC", icon: "", parts: [
    part("Files", "files", { files: [file("7z2409-x64.exe", 1_650_000), file("Fonts", 0, true), file("OBS-Studio-31.0-Windows-Installer.exe", 141_000_000), file("SteamSetup.exe", 2_400_000), file("drivers for the printer.zip", 88_000_000)] }),
    part("Links", "cards", { rows: [line(["7-Zip", "https://www.7-zip.org/", "Opens zip and rar"]), line(["Ninite", "https://ninite.com/", ""]), line(["Ask Sam for the key", "", ""])] }),
    part("After a new Windows", "list", { rows: [line(["Turn off the start-up apps"], true), line(["Copy the fonts"]), line(["Sign in to Steam"])] }),
    part("Notes", "notes", { text: "The printer needs the old driver.\nThe new one prints blank pages." }),
    part("Keys", "table", { head: line(["Program", "Bought", "Where"]), rows: [line(["Affinity Photo", "2024", "Mail"]), line(["Sublime", "2023", "Drawer"])] }),
    part("Size of the folder", "numbers", { rows: [line(["2026-10-01", "2.1"]), line(["2026-11-01", "2.8"]), line(["2026-12-01", "2.6"]), line(["2026-12-20", "3.4"])] }),
  ] },
  { id: "plants", name: "Plants", under: "", icon: "", parts: [] },
];
// "mock.own" = "none" shows the app as it is before the first one. The checks of other pages see none.
let all: A[] = seen === "sample" ? sample() : [];
const get = (id: string) => { const s = all.find((s) => s.id === id); if (!s) throw "That section is gone. Reload."; return s; };
const at = (a: A) => { const p = get(a.id).parts.find((p: A) => p.line === a.line && p.raw === a.raw); if (!p) throw "Changed on disk. Reload to see it."; return p; };
const rowAt = (a: A) => { for (const p of get(a.id).parts) { const r = [p.head, ...p.rows].find((r: A) => r?.line === a.line && r.raw === a.raw); if (r) return { p, r }; } throw "Changed on disk. Reload to see it."; };
const slug = (s: string) => s.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "section";
const away: Record<string, A> = {};

export const ownMock = (keep: (from: string, what: string, back: () => void) => string): Record<string, (a: A) => A> => ({
  section_list: () => structuredClone(all),
  section_make: (a) => {
    if (!a.name.trim()) throw "Give it a name";
    let id = slug(a.name), k = 2;
    while (all.some((s) => s.id === id)) id = `${slug(a.name)}-${k++}`;
    all.push({ id, name: a.name.trim(), under: a.under, icon: a.icon, parts: a.parts.map((p: A) => part(p.title, p.kind)) });
    return id;
  },
  section_set: (a) => { const s = get(a.id); for (const k of ["name", "under", "icon"]) if (a[k] != null) s[k] = a[k]; },
  section_away: (a) => { const f = `sections/archive/${a.id}.md`; away[f] = get(a.id); all = all.filter((s) => s.id !== a.id); return f; },
  section_part_add: (a) => { const s = get(a.id); let t = a.title, k = 2; while (s.parts.some((p: A) => p.title === t)) t = `${a.title} ${k++}`; s.parts.push(part(t, a.kind)); },
  section_part_set: (a) => { const p = at(a); p.title = a.title.trim(); p.raw = `## ${p.title} · ${p.kind}`; },
  section_part_move: (a) => { const l = get(a.id).parts, i = l.indexOf(at(a)), j = i + (a.down ? 1 : -1); if (l[j]) { [l[i], l[j]] = [l[j], l[i]]; [l[i].line, l[j].line] = [l[j].line, l[i].line]; } },
  section_part_cut: (a) => { const l = get(a.id).parts, p = at(a), i = l.indexOf(p); l.splice(i, 1); return keep(`sections/${a.id}.md`, p.title, () => l.splice(i, 0, p)); },
  section_row_add: (a) => { const p = at(a); if (p.kind === "numbers" && !Number.isFinite(+String(a.fields[1]).replace(",", "."))) throw "That is no number"; if (p.kind === "table" && !p.head) p.head = line(a.fields); else p.rows.push(line(a.fields)); },
  section_row_set: (a) => { const { r } = rowAt(a); r.fields = a.fields; r.done = a.done; r.raw = `r${++n}`; },
  section_row_cut: (a) => { const { p, r } = rowAt(a), i = p.rows.indexOf(r); p.rows.splice(i, 1); return keep(`sections/${a.id}.md`, r.fields[0], () => p.rows.splice(i, 0, r)); },
  section_notes: (a) => { const p = at(a); if (p.text.trim() !== a.was.trim()) throw "Changed on disk. Reload to see it."; p.text = a.text.trim(); },
  section_file_pick: (a) => { at(a).files.push(file("New setup.msi", 5_000_000)); return { copied: 1, skipped: 0, into: "" }; },
  section_file_drop: (a) => { for (const f of a.paths) at(a).files.push(file(f.split(/[\\/]/).pop(), 1000)); return { copied: a.paths.length, skipped: 0, into: "" }; },
  section_file_open: () => {},
  section_file_cut: (a) => { const p = at(a), i = p.files.findIndex((f: A) => f.name === a.name), [f] = p.files.splice(i, 1); return keep(`sections/${a.id}`, a.name, () => p.files.splice(i, 0, f)); },
});
/** Puts a section back from sections/archive. */
export function ownBack(f: string) { const s = away[f]; if (!s) return false; delete away[f]; all.push(s); return true; }
