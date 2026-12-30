// Games > Discover: what discover.rs answers.
import { invoke } from "@tauri-apps/api/core";
import { url } from "$lib/media/library";

export type Game = {
  id: number; name: string; text: string; maker: string; /** "2027-01-14" */ date: string; /** "January 2027", when the maker names no day */ about: string; soon: boolean; early: boolean;
  tags: number[]; /** of 100 people, how many like it */ percent: number; reviews: number; price: string; was: string; off: number; until: string; free: boolean; mac: boolean; linux: boolean; deck: boolean; ways: number[];
  /** its pictures by name: "wide", "tall", "hero", "shot0" on */ pics?: Record<string, string>; film: string; clip: string;
  /** "like Hades", "played 92731", "free 2026-12-27" */ why: string; /** pictures that are on the disk */ here: Record<string, string>; /** where a free one is given away */ url: string; planned: boolean;
};
export type Row = { id: string; cards: Game[] };
export type Kind = { id: number; name: string; n: number };
export type View = { made: string; today: string; busy: boolean; top: Game[]; rows: Row[]; kinds: Kind[]; tags: Record<number, string> };
export type Full = { needs: { size: string; memory: string; graphics: string } | null; like: Game[]; tags: string[] };

export const list = () => invoke<View>("discover_list");
export const full = (id: number) => invoke<Full>("discover_game", { id });
export const kind = (tag: number) => invoke<Game[]>("discover_kind", { tag });

/** A picture that is on the disk by now, by "id-name"; "" when it could not come. */
const got = new Map<string, string>(), due = new Map<string, Promise<string>>();
export const pictureHere = (g: Game, what: string) => (g.here[what] ? url(g.here[what]) : got.get(`${g.id}-${what}`));
/** The address of a picture. The first time the app fetches it. */
export function picture(g: Game, what: string): Promise<string> {
  const key = `${g.id}-${what}`, has = pictureHere(g, what);
  if (has !== undefined) return Promise.resolve(has);
  let p = due.get(key);
  if (!p) {
    p = invoke<string | null>("discover_picture", { id: g.id, what }).catch(() => null).then((f) => { due.delete(key); const u = f ? url(f) : ""; if (u) got.set(key, u); return u; }); // one that did not come is asked again
    due.set(key, p);
  }
  return p;
}
