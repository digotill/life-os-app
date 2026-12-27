// The bars of what covers the whole window, a film or a comic. They lie over it, go after a moment without the mouse, and come back with it.
// They stay while the mouse or the keyboard is on one of their buttons.
import { untrack } from "svelte";

const REST = 2500, SHAKE = 3; // ms, and px that a hand moves without meaning it
export class Bars {
  /** They are away. */
  calm = $state(false);
  head = $state<HTMLElement>();
  foot = $state<HTMLElement>();
  #stays: () => boolean;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #at = { x: NaN, y: NaN };
  #woke = false;

  /** `stays`: they may not go now, such as while a video stands still. Make it while a component starts. */
  constructor(stays: () => boolean) {
    this.#stays = stays;
    $effect(() => { stays(); untrack(this.wake); return () => clearTimeout(this.#timer); });
  }
  wake = () => {
    this.calm = false;
    clearTimeout(this.#timer);
    if (this.#stays()) return;
    const used = () => [this.head, this.foot].some((b) => b?.querySelector(":is(button, input, a):is(:hover, :focus-visible), .rn"));
    this.#timer = setTimeout(() => (used() ? this.wake() : (this.calm = true)), REST);
  };
  /** The page can move under a mouse that rests: that is no move. */
  move = (e: PointerEvent) => {
    if (Math.hypot(e.screenX - this.#at.x, e.screenY - this.#at.y) < SHAKE) return;
    this.#at = { x: e.screenX, y: e.screenY };
    this.wake();
  };
  press = (e: PointerEvent) => { this.#woke = this.calm && e.pointerType === "touch"; this.wake(); };
  /** The first tap of a finger only brings them back. */
  tap = (e: MouseEvent) => { if (!this.#woke) return; this.#woke = false; e.preventDefault(); e.stopPropagation(); };
}
