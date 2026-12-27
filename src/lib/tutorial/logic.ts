// Where the tutorial goes next, and the place it keeps. No imports, so node tests can run it.

/** The page it was on, the card's sentence there ("" for the page's own), and the pages that are done or skipped. */
export type Place = { page: string; say: string; seen: string[]; skipped: string[] };

/** The kept place. Pages that are gone or hidden drop out, and a file that is broken gives an empty place. `now`: where a page that moved is today. */
export function placeFrom(raw: string | null, pages: string[], now = (page: string) => page): Place {
  let v: any;
  try { v = JSON.parse(raw ?? ""); } catch {}
  const list = (x: unknown) => (Array.isArray(x) ? pages.filter((p) => x.map((o) => now(String(o))).includes(p)) : []);
  const at = now(String(v?.page ?? "")), page = pages.includes(at) ? at : "";
  return { page, say: page && typeof v.say === "string" ? v.say : "", seen: list(v?.seen), skipped: list(v?.skipped) };
}

/** The menu's order, with a page that is a tab of another page right after that page. */
export function inOrder<P extends { href: string }>(pages: P[]): P[] {
  const over = (p: P) => pages.find((q) => q.href !== "/" && p.href.startsWith(q.href + "/"));
  return pages.filter((p) => !over(p)).flatMap((p) => [p, ...pages.filter((q) => over(q) === p)]);
}

/** The next page after `now` that is not done, from the top again at the end. "" when none is left. */
export function nextPage(pages: string[], now: string, done: string[]): string {
  const i = pages.indexOf(now) + 1;
  return [...pages.slice(i), ...pages.slice(0, i)].find((p) => p !== now && !done.includes(p)) ?? "";
}
