// What the parts of the Money page share: one write at a time, the reload after it, and what is wrong in the form in front.
import { attempt } from "$lib/run";
import { readAmount } from "./money-logic";

export const notAmount = (v: string) => (v.trim() ? `"${v.trim()}" is not an amount. Write it like 12.50.` : "Add an amount.");

export class Desk {
  busy = $state(false); // a write is running: a second Enter must not add the line twice
  problem = $state("");
  oops = $state({ at: "", text: "" }); // said under the fields of the form with this key
  constructor(private load: () => unknown) {}
  /** `after` runs only when the write worked, so a form keeps what was typed when it did not. */
  async run(fn: () => Promise<unknown>, after = () => {}) {
    if (this.busy) return;
    this.busy = true;
    await attempt(async () => { await fn(); after(); }, this.load, (m) => (this.problem = m));
    this.busy = false;
  }
  /** Says what is missing in a form and gives true; `zero`: an amount of 0 is fine there. */
  wrong(at: string, name: string, amount: string, zero = false) {
    const n = readAmount(amount);
    this.oops = { at, text: !name.trim() ? "Add a name." : Number.isNaN(n) ? notAmount(amount) : n < 0 || (!zero && n === 0) ? "The amount must be over 0." : "" };
    return !!this.oops.text;
  }
}
