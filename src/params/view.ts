// Not "today" and other words: an old address must reach the page that sends it on.
export const match = (p: string) => p === "day" || p === "week" || p === "month" || p === "year" || p === "details";
