// The ideas that come with the Self-care menu, and picking one. They are never written to self-care.md;
// only the ones put away are listed there. No Tauri or $lib imports, so `npm test` runs it.

export const MENU: { time: string; ideas: string[] }[] = [
  {
    time: "5 minutes",
    ideas: ["Drink a big glass of water", "Open the window and take ten slow breaths", "Stretch your neck, shoulders and back", "Step outside and look at the sky",
      "Write down three good things from today", "Make your bed", "Send a friend a message just to say hi", "Put on one song you love and move to it"],
  },
  {
    time: "20 minutes",
    ideas: ["Go for a walk without your phone", "Take a hot shower and put on clean clothes", "Call someone at home", "Nap with an alarm set",
      "Tidy one shelf with music on", "Clear your desk and take the cups out", "Make a good snack and eat it sitting down", "Follow a short yoga video"],
  },
  {
    time: "An hour",
    ideas: ["Go for a run or to the gym", "Cook a proper meal from scratch", "Watch one episode with your phone in another room", "Sit in a park or a quiet cafe",
      "Do your washing with a podcast on", "Draw, play music or make something", "Meet a friend for a coffee", "Change your sheets and get into bed early"],
  },
];

/** A step in the ticks of a day: "Morning glow: SPF". Upper and lower case are one. */
export const stepKey = (routine: string, step: string) => `${routine}: ${step}`;
export const isTicked = (ticked: string[], routine: string, step: string) => ticked.some((t) => t.toLowerCase() === stepKey(routine, step).toLowerCase());
/** The ticks with this step turned round. */
export const flipped = (ticked: string[], routine: string, step: string) =>
  isTicked(ticked, routine, step) ? ticked.filter((t) => t.toLowerCase() !== stepKey(routine, step).toLowerCase()) : [...ticked, stepKey(routine, step)];

export type Idea = { text: string; time: string };

/** Every idea on the menu: the built-in ones not put away, then his own. */
export function onMenu(own: string[], away: string[]) {
  const gone = new Set(away.map((a) => a.toLowerCase()));
  return [
    ...MENU.map((g) => ({ time: g.time, ideas: g.ideas.filter((t) => !gone.has(t.toLowerCase())) })),
    { time: "Yours", ideas: own },
  ];
}

/** One idea at random, not the one shown now unless it is the only one. */
export function pickOne(groups: { time: string; ideas: string[] }[], last = "", r = Math.random()): Idea | null {
  const all = groups.flatMap((g) => g.ideas.map((text) => ({ text, time: g.time })));
  const rest = all.length > 1 ? all.filter((i) => i.text !== last) : all;
  return rest[Math.floor(r * rest.length)] ?? null;
}
