// What the engine gives the page Updates (the Rust side has the same shapes). Every answer comes from a saved file.

/** `isNew`: what changed since the story was read. A story about deaths has no picture. */
export type Story = { id: string; line: string; topic: string; url: string; source: string; picture?: string; isNew?: string };
export type AiStory = Story & { kind: "model" | "tool" | "news" | "make"; sizeGb?: number; /** the memory of the graphics card of this PC */ cardGb?: number; fits?: boolean; cloud?: boolean };
export type Line = { id: string; kind: "driver" | "tool" | "status" | "leak" | "money" | "space" | "aurora" | "game" | "app"; line: string; url?: string; points?: number[] };
export type Out = { id: string; kind: "out" | "sale" | "cheaper" | "free"; title: string; line: string; cover?: string; url?: string; until?: string; /** how much cheaper, in per cent */ off?: number };
export type Edition = {
  date: string; madeAt: string; minutes: number;
  warning?: { line: string; url: string; from: string };
  one?: Story; world: Story[]; brazil: Story[]; uk: Story[]; ai: AiStory[]; good: Line[]; out: Out[];
  /** The news of the chosen countries but for Brazil and the UK, by the names in countries.ts. */
  home?: { id: string; stories: Story[] }[];
  picture?: { line: string; file: string; credit: string; url: string };
  night?: { question: string; answer: string };
  /** The topics he follows. One with no story had nothing big. */
  topics?: { id: string; stories: Story[] }[];
  waiting: string[]; failed: string[]; // names of parts still being made, and of parts that did not come
  /** Why Claude chose nothing today: the news are the sources' own headlines then. */
  claude?: string;
  /** The parts that were made. Not there: a page of before the topics, with all that was then. */
  made?: string[];
};
export type Hour = { at: string; t: number; rain: number }; // `rain` is the chance in percent
export type CityWeather = {
  name: string; zone: string; here: boolean; now: number; feels: number; icon: string; rain: string;
  hours: Hour[]; days: { date: string; min: number; max: number; icon: string }[]; note?: string; sunrise: string; sunset: string; at: string;
};
