// Typed words that live in memory alone, whether their field shows or not: a line half typed, a question that did not go out.
const all = new Set<() => string>();
/** `words` gives what is typed there now. It is asked as long as the app lives. */
export const loose = { add: (words: () => string) => void all.add(words) };
export const anyLoose = () => [...all].some((words) => words().trim());

/** What runs in this window and ends with it: the terminal of Jarvis. Each gives its name, "" when nothing runs. */
export const runs = new Set<() => string>();
export const running = () => [...runs].map((name) => name()).find(Boolean) ?? "";
