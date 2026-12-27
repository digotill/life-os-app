// The palettes to pick from, and the ones that left the list. No imports, so `npm test` runs it.
export const PALETTES = [
  { id: "cream", label: "Burgundy", p: "#5a1b2a" },
  { id: "honey", label: "Honey", p: "#8a5a10" },
  { id: "forest", label: "Forest", p: "#2f5d3a" },
  { id: "tide", label: "Tide", p: "#16505b" },
  { id: "cobalt", label: "Cobalt", p: "#2451a6" },
  { id: "plum", label: "Plum", p: "#5b2b55" },
  { id: "graphite", label: "Graphite", p: "#3a4048" },
  { id: "crimson", label: "Crimson", p: "#a3121d" },
  { id: "ice", label: "Ice", p: "#0b6f96" },
  { id: "violet", label: "Violet", p: "#6138b4" },
] as const;
/** Still drawn for whoever has one: app.css keeps their colours. Nobody can pick one anew. */
const LEFT = [
  { id: "clay", label: "Clay", p: "#97391f" },
  { id: "indigo", label: "Indigo", p: "#4b4fb0" },
  { id: "rose", label: "Rose", p: "#a23b64" },
  { id: "coral", label: "Coral", p: "#b4493a" },
  { id: "olive", label: "Olive", p: "#5d6130" },
] as const;
const ALL = [...PALETTES, ...LEFT];
export type PaletteId = (typeof ALL)[number]["id"];

export const ids: readonly string[] = ALL.map((t) => t.id);
export const label = (id: string) => ALL.find((t) => t.id === id)?.label ?? id;
/** The ten, and the ones of `mine` that left the list: the palette in use never goes from under you. */
export const choices = (...mine: string[]) => ALL.filter((t) => PALETTES.includes(t as never) || mine.includes(t.id));
/** The ticked palettes, for the timer and for a new one at each start. One that left the list does not come by itself; none left means all of them. */
export const poolOf = (stored: string): PaletteId[] => {
  const now = PALETTES.map((p) => p.id), kept = now.filter((i) => stored.split(",").includes(i));
  return kept.length ? kept : now;
};
