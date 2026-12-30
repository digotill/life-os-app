// How often each page is opened, kept in this window's storage only and never sent anywhere.
import { MOVED } from "$lib/moved";
import { AREAS, areaOf, PAGES, subIndex } from "$lib/nav";
import { ymd } from "$lib/plan-logic";
import { bump, type Visits } from "./brief";
import { NONE, use, type Used } from "./unused-logic";

const KEY = "nav.visits";

export function readVisits(): Visits {
  try {
    const v: Visits = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    // Pages that moved keep their visits.
    for (const [old, now] of Object.entries(MOVED)) {
      const to = now.split("#")[0];
      if (v[old]) { v[to] = (v[to] ?? 0) + v[old]; delete v[old]; }
    }
    delete v["/"]; // Overview is never counted, also not with the visits of the old Today
    return v;
  } catch { return {}; }
}

export function countVisit(path: string) {
  try { localStorage.setItem(KEY, JSON.stringify(bump(readVisits(), path, PAGES.map((p) => p.href)))); } catch {}
  usedNow(path);
}

// ---- When each tab was opened last, for the one question whether the unused ones may leave the menu ----

const USED = "nav.used", TABS = AREAS.flatMap((a) => a.subs.map((s) => s.href));
export function readUsed(): Used { try { return { ...NONE, ...JSON.parse(localStorage.getItem(USED) ?? "{}") }; } catch { return NONE; } }
const save = (u: Used) => { try { localStorage.setItem(USED, JSON.stringify(u)); } catch {} };
/** The app is used today; `path` is the page that opens. */
export function usedNow(path = "/") {
  const a = areaOf(path);
  save(use(readUsed(), ymd(new Date()), TABS, a?.subs[subIndex(a, path)]?.href));
}
export const asked = (what: string[]) => { const u = readUsed(); save({ ...u, asked: [...new Set([...u.asked, ...what])] }); };
