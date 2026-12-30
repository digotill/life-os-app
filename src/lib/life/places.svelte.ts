// The user's places and which event is where (places.rs). They stay on this laptop.
import { invoke } from "@tauri-apps/api/core";
import { sameOr } from "$lib/remember";

export type Place = { name: string; lat: number; lon: number; home: boolean; events: string[]; ways: Record<string, number> };
/** `about`: a guess from the distance. `leave`: the moment to go, with ten minutes to spare. */
export type Way = { from: string; mins: number; about: boolean; leave: string };
export type Stop = { id: string; title: string; start: string; end: string; all_day: boolean; at: string; way: Way | null };
export type Found = { name: string; line: string; lat: number; lon: number };

class Places {
  list = $state.raw<Place[]>([]);
  read = $state(false);
  #keep = (all: Place[]) => { this.list = sameOr(this.list, all); this.read = true; return all; };
  load = () => invoke<Place[]>("places_list").then(this.#keep);
  /** `was`: its name so far, "" for a new one. */
  set = (was: string, p: Pick<Place, "name" | "lat" | "lon"> & Partial<Place>) => invoke<Place[]>("places_set", { was, place: { home: false, events: [], ways: {}, ...p } }).then(this.#keep);
  remove = (name: string) => invoke<Place[]>("places_remove", { name }).then(this.#keep);
  /** Events with this name happen at `at`; "" for nowhere. */
  event = (title: string, at: string) => invoke<Place[]>("places_event", { title, at }).then(this.#keep);
  way = (from: string, to: string, mins: number) => invoke<Place[]>("places_way", { from, to, mins }).then(this.#keep);
}
export const places = new Places();

export const stopsOf = (from: Date, to: Date) => invoke<Stop[]>("places_days", { from: from.toISOString(), to: to.toISOString() });
export const findPlaces = (words: string) => invoke<Found[]>("places_find", { words });
export const lookWay = (from: string, to: string) => invoke<number>("places_look", { from, to });
