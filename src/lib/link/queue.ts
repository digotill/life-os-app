// What a paired phone keeps while the laptop is away: which changes may wait, what each one is checked
// against, and how the kept answers change so the pages show them. No browser calls (tests/link.test.mjs).

export type Args = Record<string, any>;
export type Read = { cmd: string; args: Args };
export type Change = { id: string; cmd: string; args: Args; expect?: Read & { value: unknown }; sent?: boolean; why?: string };

const set = (s: string) => new Set(s.trim().split(/\s+/));

/** Commands that only read: their last answer is kept for when the laptop is away. */
export const READS = set(`
  calendar_list calendar_events calendar_saved calendar_cached_at calendar_repeat calendar_pauses calendar_home read_day read_goals overview_summary low_days
  gym_routines gym_sessions gym_summary settings_get settings_info dict_words
  money_plan money_all money_accounts money_more plan_goals plan_todos plan_habits plan_habit_ticks plan_focus plan_year day_look
  library_scan library_pages clips_scan progress_list library_subs focus_beats bin_list games_installed covers_list
  photos_cached photos_scan photo_preview media_list history_list
  wb_selfcare wb_food wb_recipes wb_groceries wb_usual wb_aisles proj_list vision_board vision_photo
  journal_list journal_read notes_list notes_mtime reset_read home_cleaning home_closet home_closet_photo shopping shopping_photo
  jarvis_chats jarvis_open jarvis_list apps_list updates_last playtime_list learning_index learning_lesson code_load code_skipped life_people life_trips life_lists near_dates albums_list
  weather ask_examples foryou_list foryou_status shelf_list updates_today updates_more updates_weather updates_cities
  services_saved services_find services_places storage_state storage_open music_lists music_songs`);

/** Changes that only add or tick. These may wait for the laptop. */
export const WAITS = set(`
  plan_item_add plan_item_done plan_habit_add plan_habit_set plan_focus_log wb_grocery_add wb_grocery_set
  wb_food_add wb_food_set wb_sc_add wb_selfcare_tick life_check_add life_check_set media_add append_inbox
  vision_add_words goals_add home_job_done money_plan_add history_add reset_tick
  learning_mark shopping_add write_day gym_save_session day_cooked`);

/** A change that writes a whole thing back is checked against what the phone read of it. */
export function checked(cmd: string, args: Args): Read | undefined {
  if (cmd === "write_day") return { cmd: "read_day", args: { date: args.date } };
  if (cmd === "gym_save_session") return { cmd: "gym_sessions", args: { date: args.session.date } };
}

/** The name a kept answer is under. The gym list is one answer, whatever date is asked about. */
export const keyOf = (cmd: string, args: Args = {}) => `${cmd} ${JSON.stringify(cmd === "gym_sessions" ? {} : args)}`;

/** The part of an answer the laptop compares: routes.rs narrows its own the same way. */
export function narrow(read: Read, value: any): unknown {
  if (read.cmd !== "gym_sessions") return value;
  return (value as any[]).filter((s) => s.date === read.args.date).map(({ n, ...s }) => ({
    ...s,
    exercises: s.exercises.map((e: any) => ({ ...e, sets: e.sets.map(({ pr, ...rest }: any) => rest) })),
  }));
}

/** What a whole write is checked against: the same for every workout of a day. */
const target = (c: Change) => (c.cmd === "write_day" ? `day ${c.args.date}` : c.cmd === "gym_save_session" ? `gym ${c.args.session.date}` : "");
/** The one thing it writes. A new workout has no number yet and is no other one. */
const thing = (c: Change) => (c.cmd !== "gym_save_session" ? target(c) : c.args.session.n == null ? "" : `${target(c)} ${c.args.session.n}`);

/** A newer whole write of the same thing takes the place of one that was never sent. */
export function enqueue(list: Change[], c: Change): Change[] {
  const t = thing(c);
  const last = t ? [...list].reverse().find((x) => thing(x) === t) : undefined;
  if (last && !last.sent) return list.map((x) => (x === last ? { ...x, args: c.args } : x));
  return [...list, c];
}

/** After a whole write went through, a later one of the same thing is checked against what the laptop holds now. */
export function rebase(list: Change[], done: Change, fresh: unknown): Change[] {
  return list.map((x) => (x.expect && target(x) === target(done) ? { ...x, expect: { ...x.expect, value: narrow(x.expect, fresh) } } : x));
}

/** The kept answer of `read` after change `c`, or undefined when `c` does not touch it. */
export function patch(c: { cmd: string; args: Args }, read: Read, value: any): unknown {
  const a = c.args;
  const item = (more: object) => ({ line: -1, raw: "", done: false, date: null, ...more });
  const tick = (list: any[], it: (x: any) => boolean) => list.map((x) => (it(x) ? { ...x, done: a.done } : x));
  const line = (x: any) => x.line === a.line && x.raw === a.raw;
  const names = (list: string[], name: string, on: boolean) => [...list.filter((n) => n.toLowerCase() !== name.toLowerCase()), ...(on ? [name] : [])];
  switch (`${c.cmd} ${read.cmd}`) {
    case "write_day read_day": return read.args.date === a.date ? a.day : undefined;
    case "gym_save_session gym_sessions": {
      const s = a.session, day = (value as any[]).filter((x) => x.date === s.date), same = (x: any) => s.n != null && x.date === s.date && x.n === s.n;
      return day.some(same) ? value.map((x: any) => (same(x) ? s : x)) : [...value, { ...s, n: Math.max(-1, ...day.map((x) => x.n ?? 0)) + 1 }];
    }
    case "plan_item_add plan_todos": return a.file === "todo.md" ? [...value, item({ text: a.text, date: a.date || null })] : undefined;
    case "plan_item_done plan_todos": return a.file === "todo.md" ? tick(value, line) : undefined;
    case "plan_item_add plan_goals": return value.map((g: any) => (g.file === a.file ? { ...g, steps: [...g.steps, item({ text: a.text, date: a.date || null })] } : g));
    case "plan_item_done plan_goals": return value.map((g: any) => (g.file === a.file ? { ...g, steps: tick(g.steps, line) } : g));
    case "plan_item_add proj_list": return value.map((e: any) => (e.file === a.file ? { ...e, items: [...e.items, item({ text: a.text, date: a.date || null })] } : e));
    case "plan_item_done proj_list": return value.map((e: any) => (e.file === a.file ? { ...e, items: tick(e.items, line) } : e));
    case "plan_habit_add plan_habits": return [...value, a.name.trim()];
    case "plan_habit_set plan_habit_ticks":
      return a.date >= read.args.from && a.date <= read.args.to ? { ...value, [a.date]: names(value[a.date] ?? [], a.name, a.done) } : undefined;
    case "wb_grocery_add wb_groceries": return [...value, ...a.items.map((x: any) => ({ aisle: x.aisle || "Other", text: x.text, done: false }))];
    case "shopping_add shopping": {
      const t = a.thing, link = t.link ? (/:\/\//.test(t.link) ? t.link : `https://${t.link}`) : "", host = link.replace(/^\w+:\/\/(www\.)?/, "").split("/")[0];
      const it = { line: -1, raw: "", name: t.name || host || "Picture", price: t.price ?? "", link, photo: t.photo ?? "", added: "", state: "", on: "", why: t.why ?? "", kind: "", more: [], unnamed: !t.name, days: null, left: null };
      return a.album ? { ...value, albums: value.albums.map((x: any) => (x.name === a.album ? { ...x, things: [it, ...x.things] } : x)) } : { ...value, loose: [it, ...value.loose] };
    }
    case "wb_grocery_set wb_groceries": return tick(value, (x) => x.aisle === a.aisle && x.text === a.text);
    case "wb_food_add wb_food": return [...value, { aisle: a.meal, text: a.text, done: false }];
    case "wb_food_set wb_food": return tick(value, (x) => x.aisle === a.meal && x.text === a.text);
    case "life_check_add life_lists": return value.map((l: any) => (l.file === a.file ? { ...l, items: [...l.items, item({ text: a.text })] } : l));
    case "life_check_set life_lists": return value.map((l: any) => (l.file === a.file ? { ...l, items: tick(l.items, line) } : l));
    case "wb_selfcare_tick wb_selfcare": return read.args.date === a.date ? { ...value, ticked: names(value.ticked, a.key, a.done) } : undefined;
  }
}

/** A change as words, so its text can be copied when the laptop did not take it. */
export function describe(c: { cmd: string; args: Args }): string {
  if (c.cmd === "write_day") {
    // What he wrote, not the numbers and marks around it.
    const top = ((c.args.day?.top ?? []) as { text?: string }[]).map((t) => t.text).filter(Boolean);
    return `Your day ${c.args.date}${top.length ? `. Top 3: ${top.join(", ")}` : ", its goals and ticks"}`;
  }
  const words: string[] = [];
  const walk = (v: unknown) => {
    if (typeof v === "string") { if (v) words.push(v); }
    else if (typeof v === "number") words.push(String(v));
    else if (v && typeof v === "object") Object.values(v).forEach(walk);
  };
  walk(c.cmd === "gym_save_session" ? { ...c.args.session, n: undefined } : c.args);
  return words.join(", ");
}
