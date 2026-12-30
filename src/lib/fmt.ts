// One Intl formatter per options: toLocaleDateString builds a new one on every call, which costs ~0.15 ms each.
const cache = new Map<string, Intl.DateTimeFormat>();
const get = (o: Intl.DateTimeFormatOptions) => {
  const k = JSON.stringify(o);
  let f = cache.get(k);
  if (!f) cache.set(k, (f = new Intl.DateTimeFormat("en-GB", o)));
  return f;
};
// The first of each kind costs 2 to 5 ms, and a page asked for three or four while it was built. So the usual ones are made in idle moments after the start.
if (typeof requestIdleCallback === "function") {
  const usual: Intl.DateTimeFormatOptions[] = [
    { day: "numeric", month: "short" }, { weekday: "short", day: "numeric", month: "short" }, { weekday: "long", day: "numeric", month: "long" }, { hour: "2-digit", minute: "2-digit" },
    { month: "long" }, { month: "long", year: "numeric" }, { day: "numeric", month: "short", year: "numeric" }, { day: "numeric", month: "long" }, { weekday: "short" }, { weekday: "long" },
  ];
  const next = () => { const o = usual.shift(); if (o) { get(o); requestIdleCallback(next); } };
  requestIdleCallback(next);
}
/** The laptop is in another time zone: a formatter keeps the one it was made in. */
export const newZone = () => cache.clear();
/** Same text as `d.toLocaleDateString("en-GB", o)`. */
export const fmtDate = (d: Date, o: Intl.DateTimeFormatOptions) => get(o).format(d);
/** Same text as `d.toLocaleTimeString("en-GB", o)` when `o` names the time fields, as every caller does. */
export const fmtTime = fmtDate;

const nums = new Map<string, Intl.NumberFormat>();
/** Same text as `n.toLocaleString("en-GB", …)` with at least `least` and at most `most` decimals. */
export function fmtNum(n: number, least = 0, most = least) {
  const k = `${least} ${most}`;
  let f = nums.get(k);
  if (!f) nums.set(k, (f = new Intl.NumberFormat("en-GB", { minimumFractionDigits: least, maximumFractionDigits: most })));
  return f.format(n);
}
