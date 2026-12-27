// The Start here steps, ticked from data that exists. No Tauri or $lib imports, so `npm test` runs it.

/** What is known. A fact is null while it was not looked up. */
export type Facts = {
  palette: boolean; calendar: boolean | null; habits: number | null; goals: number | null; money_set: boolean | null;
  births: number | null; calPeriod: boolean | null;
};
/** Nothing looked up yet: the steps still show, with no tick and no claim. */
export const UNKNOWN = { calendar: null, habits: null, goals: null, money_set: null, births: null, calPeriod: null } as const;
const some = (n: number | null) => (n === null ? null : n > 0);
/** A step done on the Start page itself, with the Settings controls. */
export type Inline = "look";
export type Step = { title: string; help: string; href: string; action: string; done: boolean | null; inline?: Inline };

/** Which of the setup settings were chosen. */
export const setFacts = (palette: boolean, scheme: boolean) => ({ palette: palette && scheme });

/** First launch: nothing was ever saved and Start here was never shown. */
export const firstLaunch = (seen: boolean, savedAnything: boolean) => !seen && !savedAnything;

export function steps(f: Facts): Step[] {
  return [
    { title: "Pick a look", help: "A palette and light or dark. You can change them any time.", href: "/settings/wallpapers", action: "Wallpapers", done: f.palette, inline: "look" },
    { title: "Your calendar", help: "Each part of your life can have its own: work, university, the gym.", href: "/calendar/details", action: "Calendar", done: f.calendar },
    { title: "Add 2 or 3 habits", help: "Small things you want to do most days.", href: "/overview/habits", action: "Habits", done: some(f.habits) },
    { title: "Add a goal", help: "One big thing for this year, with a date and a few steps.", href: "/plan/goals", action: "Goals", done: some(f.goals) },
    { title: "Set the money plan", help: "Your pay, your bills and what you plan to spend each month.", href: "/money", action: "Money", done: f.money_set },
    { title: "Add birthdays", help: "A name and a date, and the calendar shows it every year.", href: "/calendar/details#birthdays", action: "Birthdays", done: some(f.births) },
    { title: "Add a period", help: "A semester, exam weeks or a holiday colours its days in the calendar.", href: "/calendar/year", action: "Year", done: f.calPeriod },
  ];
}

/** Steps known to be left, by name. An unknown step does not count. */
export const left = (s: Step[]) => s.filter((x) => x.done === false).map((x) => x.title);
