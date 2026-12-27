// The one way a chart moves from old data to new: a short tween of its values, interruptible. Every chart draws `current`.
import { untrack } from "svelte";
import { Tween } from "svelte/motion";
import { cubicOut } from "svelte/easing";
import { fit, sameShape } from "./morph-logic";

const kept = new Map<string, number[]>(); // chart id -> last shape drawn, so a visit or a focus with the same data does not replay

/** Call while the component starts. `id` names the chart between visits; "" for none (it then grows from zero each time). */
export function morph(values: () => number[], id = "") {
  const tween = new Tween<number[]>(fit((id && kept.get(id)) || [], untrack(values).length), { duration: 300, easing: cubicOut });
  let real = false; // false until this chart has had data: the empty first frame must not pull the kept shape down and up again
  $effect(() => {
    const to = values().slice();
    untrack(() => {
      const some = to.some(Boolean);
      const jump = (!some && !real) || (!real && !!id && sameShape(kept.get(id), to));
      real ||= some;
      if (tween.current.length !== to.length) tween.set(fit(tween.current, to.length), { duration: 0 });
      tween.set(to, jump ? { duration: 0 } : {});
      if (id && some) kept.set(id, to);
    });
  });
  return { get current() { return tween.current; } };
}
