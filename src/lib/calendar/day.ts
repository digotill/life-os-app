// The day the calendar shows, kept while the user moves between Day, Week, Month and Year. It holds for the date it was
// picked on: the next morning the calendar opens on that day, not on yesterday. A date, not a moment, so a flight keeps it.
import { dayKept, ymd } from "$lib/calendar-time";

const KEY = "calendar.day";
export const pickedDay = () => dayKept(sessionStorage.getItem(KEY), new Date());
export const keepDay = (d: Date) => sessionStorage.setItem(KEY, `${ymd(d)} ${ymd(new Date())}`);
