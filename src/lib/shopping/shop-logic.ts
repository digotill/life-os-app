// The pure rules of Shopping: sums, words and the names of the rows. No Tauri or $lib imports, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { money } from "../money/money-logic.ts";
// @ts-expect-error the same
import { wearKind } from "../home/home-logic.ts";

/** One thing. `state`: "" is wanted, "got" bought, "let" let go, and `on` is that day. `days`: how long it is on the list. */
export type Thing = {
  /** the name of its row, given by `Rows` */ id: string;
  line: number; raw: string; name: string; price: string; link: string; photo: string; added: string; state: "" | "got" | "let"; on: string;
  why: string; kind: string; more: string[]; unnamed: boolean; days: number | null;
};
/** `role`: "clothes" also fills the closet, "groceries" has a list of its own, and `open` counts what is on it. */
export type Album = { name: string; role: "" | "clothes" | "groceries"; things: Thing[]; open: number };
export type Shopping = { loose: Thing[]; albums: Album[]; note: string };

const CUR = /^(R\$|[£€$])?\s*(\d+(?:\.\d+)?)\s*([A-Z]{3})?$/;
/** A price as shopping.rs writes it: "£80", "R$120.50" or "80 CHF". */
export function amountOf(price: string): { cur: string; n: number } | null {
  const m = CUR.exec(price.replace(/(\d)[,\s](?=\d{3}\b)/g, "$1").trim());
  return m && (m[1] || m[3]) ? { cur: m[1] ?? m[3], n: Number(m[2]) } : null;
}
const CURS = ["", "£", "€", "$", "R$", "US$", "¥", "JP¥", "CN¥", "RMB", "₹", "RS", "RS.", "GBP", "EUR", "BRL", "USD", "CHF", "SEK", "NOK", "DKK", "PLN", "CZK", "JPY", "CAD", "AUD", "NZD", "CNY", "INR", "ARS", "CLP", "UYU"];
/** What to say beside a price that `price_of` in shopping.rs does not take, "" when it is good or empty. */
export function badPrice(typed: string): string {
  const t = typed.trim(), m = /^(\D*)(\d(?:[\d., ]*\d)?)(\D*)$/.exec(t);
  if (!t) return "";
  if (/(^|[^\p{L}])kr($|[^\p{L}])/iu.test(t)) return "Write 45 SEK";
  if (!m || (m[1].trim() && m[3].trim()) || !CURS.includes((m[1].trim() || m[3].trim()).toUpperCase())) return "Write £45";
  const n = Number(m[2].replace(/[.,](?=\d{1,2}$)/, "p").replace(/[., ]/g, "").replace("p", "."));
  return n > 0 && n < 1e7 ? "" : "Write £45";
}
/** "https://" or "www." with nothing after it. */
export const bareLink = (typed: string) => /^(?:https?:\/*|www\.)$/i.test(typed.trim());
const show = (cur: string, n: number) => (/^[A-Z]{3}$/.test(cur) ? `${money(n).replace("£", "")} ${cur}` : money(n, cur));
/** A price on the page: the file says "£1299.90", and beside a sum it reads "£1,299.90". */
export const priced = (price: string) => { const a = amountOf(price); return a ? show(a.cur, a.n) : price; };

export const wanted = (a: { things: Thing[] }) => a.things.filter((t) => !t.state);
/** Bought and let go, the last one first. */
export const past = (a: { things: Thing[] }) => a.things.filter((t) => t.state).map((t, i) => ({ t, i })).sort((x, y) => y.t.on.localeCompare(x.t.on) || x.i - y.i).map((x) => x.t);
export const things = (n: number) => `${n} ${n === 1 ? "thing" : "things"}`;

/** What the things cost together, each kind of money for itself, and how many have no price. */
export function sumOf(list: { price: string }[]): { all: string; without: number } {
  const sums = new Map<string, number>();
  let without = 0;
  for (const t of list) {
    const a = amountOf(t.price);
    if (a) sums.set(a.cur, (sums.get(a.cur) ?? 0) + a.n); else without++;
  }
  return { all: [...sums].map(([cur, n]) => show(cur, n)).join(" and "), without };
}
/** The line under a tile. */
export function tileSays(a: Album): string {
  if (a.role === "groceries") return a.open ? `${a.open} to buy` : "Nothing to buy";
  const list = wanted(a), { all } = sumOf(list);
  return !list.length ? "Nothing yet" : all ? `${things(list.length)}, ${all}` : things(list.length);
}
/** The line beside the name of an open album. */
export function albumSays(a: Album): string {
  const list = wanted(a), { all, without } = sumOf(list);
  if (!list.length) return "";
  return `${all ? `${things(list.length)}, ${all}` : things(list.length)}${all && without ? `, and ${without} without a price` : ""}`;
}

/** A line of shopping/advice.rs that the switch in Settings helps against. */
export const OFF = "Shopping does not ask Claude. The switch is on the page of Jarvis.";

const daysText = (n: number) => `${n} ${n === 1 ? "day" : "days"}`;
/** How long it is on the list. Nothing when the line does not say when it came. */
export const since = (t: Thing) => (t.days === null ? "" : t.days < 1 ? "Since today" : `${daysText(t.days)} on the list`);

/** The kind a piece of clothes gets in the closet, from its name when nobody chose one. */
export function kindFor(t: { name: string; kind: string }, kinds: string[]): string {
  if (t.kind) return kinds.find((k) => k.toLowerCase() === t.kind.toLowerCase()) ?? t.kind;
  const is = ({ shoe: "Shoes", boot: "Shoes", dress: "Dresses", coat: "Outerwear", bottom: "Bottoms", bag: "Accessories", top: "Tops", knit: "Tops", shirt: "Tops" } as Record<string, string>)[wearKind(t.name, "")];
  return is && (is !== "Dresses" || kinds.includes("Dresses")) ? is : is ? "Tops" : "Accessories";
}

/** Rows that keep their name while their line changes. `raw` finds the line again when two changes of one row wait for each other. */
export class Rows {
  #ids = new Map<string, string[]>(); // the line as it reads > the rows that read so, from the top
  #now = new Map<string, Thing>();
  #n = 0;
  fresh = () => `t${++this.#n}`;
  /** Names the things of a file that was just read. */
  read(s: Shopping): Shopping {
    const old = this.#ids;
    this.#ids = new Map();
    this.#now = new Map();
    for (const t of [...s.loose, ...s.albums.flatMap((a) => a.things)]) {
      t.id = old.get(t.raw)?.shift() ?? this.fresh();
      this.#ids.set(t.raw, [...(this.#ids.get(t.raw) ?? []), t.id]);
      this.#now.set(t.id, t);
    }
    return s;
  }
  /** The thing of a row as the file has it now. */
  at(id: string): Thing | undefined { return this.#now.get(id); }
  /** The line of a row that the page has not read again yet: a new one, or one that changed. */
  wrote(id: string, raw: string) {
    const t = this.#now.get(id);
    if (t) {
      const same = (this.#ids.get(t.raw) ?? []).filter((x) => x !== id);
      if (same.length) this.#ids.set(t.raw, same); else this.#ids.delete(t.raw);
      this.#now.set(id, { ...t, raw });
    }
    this.#ids.set(raw, [id, ...(this.#ids.get(raw) ?? [])]); // a new thing stands first
  }
}

/** The list with one row at another place. */
export function moved<T>(list: T[], from: number, to: number): T[] {
  const out = [...list], [x] = out.splice(from, 1);
  out.splice(Math.max(0, Math.min(to, out.length)), 0, x);
  return out;
}

/** What another app shared, as a thing: "Headphones | The Shop https://shop.example/x" is a name and a link. */
export function shared(text: string): { name?: string; link?: string } {
  const link = /https?:\/\/\S+/i.exec(text)?.[0], words = text.replace(link ?? "", " ").replace(/\s+/g, " ").trim().replace(/ [|\u2013\u2014] [^|\u2013\u2014]*$/, "").trim();
  // A long text beside a link is a message about it, not its name.
  return { ...(link ? { link } : {}), ...(words && (!link || words.length <= 90) ? { name: words } : {}) };
}
