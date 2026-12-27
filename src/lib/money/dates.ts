// How the Money page writes a day and a month.
import { fmtDate } from "$lib/fmt";

const at = (d: string) => new Date(`${d}T12:00:00`);
export const dayShort = (d: string, today = "") => (d === today ? "Today" : fmtDate(at(d), { day: "numeric", month: "short" }));
export const dayYear = (d: string) => fmtDate(at(d), { day: "numeric", month: "short", year: "2-digit" });
/** "16 September", with its year when that is not the year of today. */
export const dayLong = (d: string, today: string) => fmtDate(at(d), { day: "numeric", month: "long", ...(d.slice(0, 4) === today.slice(0, 4) ? {} : { year: "numeric" }) });
export const monthLong = (m: string, today: string) => fmtDate(at(`${m}-15`), { month: "long", ...(m.slice(0, 4) === today.slice(0, 4) ? {} : { year: "numeric" }) });
export { nth } from "./money-logic";
