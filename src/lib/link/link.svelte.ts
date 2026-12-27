// What a paired phone's notices show (Notice.svelte). door.ts writes it.
export type Lost = { id: string; text: string; why: string };
export type Share = { id: string; text: string; files: File[] };

export const link = $state({
  away: false,
  /** When the laptop last answered, ms since 1970. */
  at: 0,
  waiting: 0,
  lost: [] as Lost[],
  progress: "",
  note: "",
  share: null as Share | null,
});
