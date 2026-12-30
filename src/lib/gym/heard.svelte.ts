import type { Change } from "./gym";
/** The last answer of Claude about the workouts. It stays while the app is open, so a look at another page asks nothing again. */
export const advice = $state({ busy: false, since: 0, turn: 0, done: false, note: "", problem: "", changes: [] as Change[] });
