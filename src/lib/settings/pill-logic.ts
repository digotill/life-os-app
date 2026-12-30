// What the pill can show, in groups a person thinks in. Each kind is a word of `pill_says`; without one it shows.
export type Group = { label: string; kinds: string[] };
export const GROUPS: Group[] = [
  { label: "Volume", kinds: ["volume"] },
  { label: "Brightness", kinds: ["brightness"] },
  { label: "Events", kinds: ["event", "birthday"] },
  { label: "To-do", kinds: ["todo"] },
  { label: "Timer", kinds: ["timer"] },
  { label: "Screenshots and clips", kinds: ["saved"] },
  { label: "Photos are done", kinds: ["photos"] },
  { label: "Devices", kinds: ["device"] },
  { label: "Jarvis", kinds: ["jarvis"] },
  { label: "Its sounds", kinds: ["sound"] },
];
type Says = Record<string, boolean>;
export const shows = (says: Says, g: Group) => g.kinds.some((k) => says[k] !== false);
/** The choices after a press on one group. The others stay as they are. */
export const flip = (says: Says, g: Group): Says => ({ ...says, ...Object.fromEntries(g.kinds.map((k) => [k, !shows(says, g)])) });
