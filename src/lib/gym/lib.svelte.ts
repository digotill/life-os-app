// The exercises for the pages: read when a page first needs them, then they stay. Which body shows is kept on this PC.
import { matcher, open, sharesOf, type Move, type Raw } from "./library";

type Body = "male" | "female";
const st = $state({ ready: false, body: (globalThis.localStorage?.getItem("gym-body") === "female" ? "female" : "male") as Body });
let one: { all: Move[]; of: (name: string) => Move | undefined; shares: (id: string) => number[] } = { all: [], of: () => undefined, shares: () => [] };
let asked: Promise<void> | undefined;

export const gymLib = {
  get ready() { return st.ready; },
  get all() { return st.ready ? one.all : []; },
  /** The exercise that a name means, none while the list is still read. */
  of: (name: string) => (st.ready ? one.of(name) : undefined),
  shares: (id: string) => one.shares(id),
  get body() { return st.body; },
  set body(b: Body) { st.body = b; localStorage.setItem("gym-body", b); },
};
export const needLib = () => (asked ??= import("./exercises.json").then((m) => {
  const raw = m.default as unknown as Raw, all = open(raw);
  one = { all, of: matcher(all), shares: (id) => sharesOf(raw, id) };
  st.ready = true;
}).catch((e) => { asked = undefined; throw e; }));
