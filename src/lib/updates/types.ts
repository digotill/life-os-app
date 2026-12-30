// What the engine gives the page Updates (the Rust side has the same shapes). Every answer comes from a saved file.

/** A photo of the place or the topic, for a story whose source has none: what it shows, who made it, and its page. */
export type Photo = { what: string; by: string; licence: string; url: string };
/** `isNew`: what changed since the story was read. With `photo` the picture is not of the story itself. */
export type Story = { id: string; line: string; topic: string; url: string; source: string; picture?: string; photo?: Photo; isNew?: string };
export type AiStory = Story & { kind: "model" | "tool" | "news" | "make"; sizeGb?: number; /** the memory of the graphics card of this PC */ cardGb?: number; fits?: boolean; cloud?: boolean };
export type Edition = {
  date: string; madeAt: string; minutes: number;
  warning?: { line: string; url: string; from: string };
  one?: Story; world: Story[]; brazil: Story[]; uk: Story[]; ai: AiStory[];
  /** The news of the chosen countries but for Brazil and the UK, by the names in countries.ts. */
  home?: { id: string; stories: Story[] }[];
  /** The topics he follows. One with no story had nothing new. */
  topics?: { id: string; stories: Story[] }[];
  feeds?: FeedLine[];
  /** All that the channel AI Search told about in the last week. */
  finds?: Find[];
  waiting: string[]; failed: string[]; // names of parts still being made, and of parts that did not come
  /** Why Claude chose nothing today: the news are the sources' own headlines then. */
  claude?: string;
  /** The parts that were made. Not there: a page of before the topics, with all that was then. */
  made?: string[];
};
/** One thing of a video: its name, what its own page says of it, and the video at its minute (`at`, "12:43"). */
export type Find = { name: string; what: string; kind: "art" | "sound" | "space" | "model" | "more"; url: string; watch: string; at: string; day: string; picture?: string };
/** An anime that airs today, on the page Watch: `episode` "5" or "1 to 7", `at` in UTC, `mine` when he plans, watched or has it. */
export type Air = { title: string; episode: string; at: string; url: string; picture?: string; mine: boolean };
/** The answer of `airing_today`; `day` is "" when nothing is saved for today. */
export type Airs = { day: string; list: Air[] };
/** A line of one of his feeds. `at` is "" when the feed does not say. */
export type FeedLine = { title: string; url: string; source: string; at: string };
export type Hour = { at: string; t: number; rain: number }; // `rain` is the chance in percent
/** `rain`: the highest chance of the day in percent; not there in an older answer. */
export type Day = { date: string; min: number; max: number; icon: string; rain?: number };
export type CityWeather = {
  name: string; zone: string; here: boolean; now: number; feels: number; icon: string; rain: string;
  hours: Hour[]; days: Day[]; note?: string; sunrise: string; sunset: string; at: string;
};
