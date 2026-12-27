// An event keeps the clock it was made with. When the laptop is in another zone, the card also says the time there.
// No Tauri imports, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtDate } from "../fmt.ts";

const clock = (t: Date, timeZone?: string) => new Intl.DateTimeFormat("en-GB", { hour: "2-digit", minute: "2-digit", hour12: false, timeZone }).format(t);
const day = (t: Date, timeZone?: string) => new Intl.DateTimeFormat("en-CA", { timeZone }).format(t);

/** "In Sao Paulo: 09:00 to 10:00", with the day when it is another one there; "" when both clocks say the same. */
export function thereWords(zone: string | undefined, start: Date, end: Date): string {
  if (!zone) return "";
  try {
    if (clock(start) === clock(start, zone) && day(start) === day(start, zone)) return "";
    const name = /^[+-]/.test(zone) ? `At ${zone} from UTC` : `In ${zone.split("/").pop()!.replaceAll("_", " ")}`;
    const [y, m, d] = day(start, zone).split("-").map(Number);
    const on = day(start) === day(start, zone) ? "" : `${fmtDate(new Date(y, m - 1, d), { weekday: "short" })} `;
    return `${name}: ${on}${clock(start, zone)} to ${clock(end, zone)}`;
  } catch {
    return ""; // a zone this window does not know
  }
}
