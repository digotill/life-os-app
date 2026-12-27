// How often each page is opened, kept in this window's storage only and never sent anywhere.
import { MOVED } from "$lib/moved";
import { PAGES } from "$lib/nav";
import { bump, type Visits } from "./brief";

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
}
