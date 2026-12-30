// What is open and typed in the tab Alarms. It stays when the page or the tab is left, until it is saved or cancelled.
import { FRESH, wantOf, type Want } from "./logic";
export const draft = $state({ /** a new one is being made */ fresh: false, raw: "", line: -1, want: null as Want | null });
/** The open tab, for the next visit. */
export const tab = $state({ side: "alarms" as "alarms" | "timer" });
/** A new alarm, open in the tab. One that was begun stays as it is. */
export const begin = () => { if (!draft.fresh) Object.assign(draft, { fresh: true, want: wantOf(FRESH) }); };
