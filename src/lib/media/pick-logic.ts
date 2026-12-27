// Which photos the picker (PhotoPick.svelte) lists. No Svelte or Tauri imports, so `npm test` runs it.

const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
export const monthName = (m: string) => (/^\d{4}-(0[1-9]|1[0-2])$/.test(m) ? `${MONTHS[+m.slice(5) - 1]} ${m.slice(0, 4)}` : m);

/** Still pictures only, never a private one, in month groups (`game` is `YYYY-MM`, newest first as scanned). Every word typed must be in the month's name. */
export function pickGroups<T extends { game: string; path: string }>(list: T[], query: string) {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const groups: { key: string; items: T[] }[] = [];
  for (const c of list) {
    if (!/\.(jpe?g|png|webp|gif|hei[cf])$/i.test(c.path) || /[\\/]_private[\\/]/i.test(c.path)) continue;
    const text = `${monthName(c.game)} ${c.game}`.toLowerCase();
    if (!words.every((w) => text.includes(w))) continue;
    if (groups.at(-1)?.key !== c.game) groups.push({ key: c.game, items: [] });
    groups.at(-1)!.items.push(c);
  }
  return groups;
}
