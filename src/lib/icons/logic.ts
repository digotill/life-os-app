// Pure rules for the icons beside names. No Tauri or $lib imports, so node can test it.

/** The area an icon takes its colour from: "/photos/albums" is photos, "/" is overview, "/settings#look" is settings. */
export const areaOfIcon = (id: string) => id.split(/[/#]/).find(Boolean) ?? "overview";
/** The drawing of a name: an area without one of its own has that of its first page. */
export const drawnOf = <D>(all: Record<string, D>, id: string): D | undefined => all[id] ?? all[id === "overview" ? "/" : `/${id}`];
