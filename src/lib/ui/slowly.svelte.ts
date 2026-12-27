// What a wall of tiles needs to follow the hand: what a scroll brings stands as plain boxes first, and a few in each
// frame become tiles once the page is slow enough. A tile costs 1 to 3 ms to build, a box nothing. `Waiting.svelte` draws the boxes.
import { Late, type Span } from "./travel-logic";
import { onRest, paceOf, wayOf } from "./travel";

type Tile = Span & { key: string };
/** Make it while a component is made. `far` and `close`: px of tiles kept above and below the screen, at rest and while the page flies.
    `again` asks for one more measure in the next frame. */
export class Slowly {
  #late = new Late();
  #came = false; // by a scroll, and not all of it is built yet
  #far: number; #close: number; #again: () => void;
  /** The keys that stand as plain boxes. */
  plain = $state.raw<ReadonlySet<string>>(new Set<string>());
  over = $state(0);
  constructor(far: number, close: number, again: () => void) {
    this.#far = this.over = far; this.#close = close; this.#again = again;
    $effect(() => onRest(() => { if (this.#came) again(); }));
  }
  /** On each scroll event. `tiles`: the ones near the screen, all of them built when a scroll begins. */
  scrolled(tiles: () => Tile[]) {
    if (this.#came) return;
    this.#came = true;
    this.#late.all(tiles().map((t) => t.key));
  }
  /** What comes next was not brought by a hand, such as a jump by a key: all of it is built at once. */
  whole() { this.#came = false; }
  /** After each measure, with the screen as `top` and `high` in the wall. `tiles` is asked after `over` has changed. */
  build(box: Element, tiles: () => Tile[], top: number, high: number) {
    if (!this.#came) { this.over = this.#far; if (this.plain.size) this.plain = new Set(); return; }
    const pace = paceOf(box);
    this.over = pace === "fast" ? this.#close : this.#far;
    if (this.#late.look(tiles(), top, top + high, wayOf(box), pace, pace === "still" ? 4 : 1)) this.#again();
    else if (!this.#late.plain.size && pace === "still") this.#came = false;
    this.plain = this.#late.plain;
  }
}
