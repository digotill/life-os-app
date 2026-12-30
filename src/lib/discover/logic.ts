// The words of Discover. No Tauri or $lib imports, so node can test it.
type Told = { name: string; why: string; date: string; about: string; soon: boolean; price: string; off: number; until: string; free: boolean; percent: number; reviews: number };

const noon = (day: string) => new Date(`${day}T12:00:00`);
const days = (from: string, to: string) => Math.round((noon(to).getTime() - noon(from).getTime()) / 864e5);
/** "2 January", and with its year when that is another one. */
export const dayName = (day: string, today: string) => noon(day).toLocaleDateString("en-GB", { day: "numeric", month: "long", ...(day.slice(0, 4) !== today.slice(0, 4) && Math.abs(days(today, day)) > 60 && { year: "numeric" }) });
/** When it comes or came: "Tomorrow", "14 January", "January 2027". */
export function when(g: Pick<Told, "date" | "about" | "soon">, today: string) {
  if (g.about) return g.about;
  if (!g.date) return "";
  const n = days(today, g.date);
  return n === 0 ? "Today" : n === 1 ? "Tomorrow" : n === -1 ? "Yesterday" : dayName(g.date, today);
}
export const people = (n: number) => n.toLocaleString("en-GB");
/** 92731 is "93,000": nobody needs the last ones. */
export const about = (n: number) => people(n < 1000 ? n : n < 10000 ? Math.round(n / 100) * 100 : Math.round(n / 1000) * 1000);

/** The few words under a picture: why it stands in this row. */
export function under(g: Told, row: string, today: string) {
  const [how, ...rest] = g.why.split(" "), what = rest.join(" ");
  if (how === "plan") return "In Play later";
  if (how === "like") return `Like ${what}`;
  if (how === "played") return `${about(+what)} people play it`;
  if (how === "free") return `Free until ${dayName(what, today)}`;
  if (row === "soon" || g.soon) return when(g, today);
  if (row === "new") return when(g, today);
  if (row === "cheap") return g.until ? `Until ${dayName(g.until, today)}` : "";
  return g.reviews ? `${g.percent}% like it` : "";
}
/** The small line over the name on top of the page. */
export function lead(g: Told, today: string) {
  if (/^(like|free) /.test(g.why)) return under(g, "", today);
  if (g.soon) return g.about ? (/^\d|^[A-Z][a-z]+ \d/.test(g.about) ? `Coming ${g.about}` : "Coming, no date yet") : `Coming ${when(g, today).replace(/^T/, "t")}`;
  if (g.off >= 25) return g.until ? `Cheaper until ${dayName(g.until, today)}` : "Cheaper now";
  return days(g.date || today, today) < 60 ? "New" : "Much loved";
}
export const cost = (g: Pick<Told, "price" | "free" | "why">) => (g.why.startsWith("free ") || g.free ? "Free" : g.price);
/** "Loved by 96% of 12,345 people". Under ten people say nothing. */
export const verdict = (g: Pick<Told, "percent" | "reviews">) => (g.reviews < 10 ? "" : `${g.percent}% of ${people(g.reviews)}`);
/** On what it runs. */
export const runs = (g: { mac: boolean; linux: boolean; deck: boolean }) => ["PC", g.mac && "Mac", g.linux && "Linux", g.deck && "Steam Deck"].filter(Boolean).join(", ");
/** Steam's numbers for how it is played. */
export const ways = (l: number[]) => [l.includes(2) && "Alone", l.includes(9) ? "together" : l.includes(1) && "with others"].filter(Boolean).join(", ").replace(/^./, (c) => c.toUpperCase());

/** The names and the words of the rows. */
export const ROWS: Record<string, [string, string?]> = { wish: ["Play", "later"], like: ["Like what", "you play"], new: ["New", "and good"], soon: ["Coming", "soon"], played: ["Most", "played"], cheap: ["Half price", "or less"] };
/** The free ones stand first among the cheap ones, so the row says so. */
export const rowName = (id: string, first?: { why: string }): [string, string?] => (id === "cheap" && first?.why.startsWith("free ") ? ["Free", "or half price"] : (ROWS[id] ?? [id]));
