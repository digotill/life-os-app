// What bare words mean in the one field: "milk", "lunch Friday 13:00", "coffee £3.40", "call mum", "how much did I spend?".
// `sure`: Enter may do it. Else the field finds, and what could be added stands under it. A verb in front ("add milk") is read by do-logic.ts.
// No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { addDays, atMinutes, daysBetween, midnight, parseTime, quickParse, ymd } from "../calendar-time.ts";
// @ts-expect-error the same
import { typedDay } from "../typed-day.ts";
// @ts-expect-error the same
import { fmtDate } from "../fmt.ts";
// @ts-expect-error the same
import { place, wordsOf } from "../shopping/place.ts";
// @ts-expect-error the same
import { isLink } from "../home/home-logic.ts";
// @ts-expect-error the same
import { short } from "../alarms/logic.ts";
// @ts-expect-error the same
import { forCalendar, plain, quote, type Act, type Known } from "./do-logic.ts";

type Line = { text: string; done: boolean; date: string | null };
/** `sure`: the first of the list is what Enter does. `needs`: the files say whether it stands there already, so Enter waits for them. */
export type Guess<T extends Line> = { list: Act<T>[]; sure: boolean; needs: boolean };

/** What one buys to eat, drink or clean with. One word each, as `wordsOf` writes it. What stands on the groceries counts too. */
const FOOD = new Set(wordsOf(`tomatoes potatoes mangoes milk egg bread butter cheese rice pasta apple banana tomato onion coffee tea yoghurt yogurt oat chicken fish salt oil lemon lime orange pear
  grape strawberry blueberry raspberry mango pineapple melon watermelon kiwi peach plum cherry avocado potato carrot garlic ginger pepper cucumber lettuce spinach kale broccoli
  cauliflower courgette aubergine mushroom pea sweetcorn celery leek cabbage beetroot asparagus herb basil parsley coriander mint thyme rosemary beef mince steak pork bacon ham
  sausage lamb turkey salmon tuna cod prawn shrimp tofu hummus bean lentil chickpea noodle spaghetti penne lasagne couscous quinoa flour sugar yeast honey jam marmalade nutella
  ketchup mayonnaise mayo mustard vinegar stock pesto passata curry spice cinnamon paprika cumin vanilla chocolate biscuit cookie cake crisp crisps popcorn nut almond walnut cashew peanut
  cereal granola muesli porridge juice water wine beer cider cola coke lemonade squash cream mozzarella parmesan cheddar feta halloumi pizza bagel croissant bun wrap tortilla pitta
  baguette cracker raisin date olive pickle detergent bleach sponge foil clingfilm shampoo conditioner toothpaste deodorant soap toilet tissue
  leite ovo pao manteiga queijo arroz feijao macarrao banana maca cafe cha frango carne peixe sal azeite farinha batata cebola alho tomate alface`));
FOOD.delete("toilet"); FOOD.delete("date"); FOOD.add("roll");
/** Words in front of a food that change nothing: "2 pints of milk", "some brown bread". */
const AMOUNT = /^(?:(?:some|more|a|an|the|few|\d+(?:[.,]\d+)?|\d+ ?(?:g|kg|ml|cl|l|x)|litres?|liters?|pints?|bottles?|packs?|packets?|bags?|tins?|cans?|box(?:es)?|jars?|loaf|loaves|dozen|bunch|of) )+/i;
const KINDS = /^(?:oat|almond|soy|soya|coconut|whole|skimmed|semi|semi-skimmed|brown|white|red|green|black|yellow|sweet|fresh|frozen|dried|tinned|olive|sunflower|greek|plain|salted|unsalted|free|range|free-range|organic|large|small|baby|spring|cherry|ground|instant|decaf|sparkling|still|dark|peanut|orange|apple|cream|chicken|beef|lemon|garlic|washing|dish|toilet|kitchen|vegan|gluten-free|low-fat|wholemeal|basmati|self-raising|icing|smoked)$/i;
function isFood(name: string, had: Set<string>) {
  const bare = name.trim().replace(AMOUNT, ""), all = bare.split(/\s+/);
  if (had.has(plain(bare))) return true;
  const last = wordsOf(all.at(-1) ?? "")[0];
  return !!last && all.length <= 3 && FOOD.has(last) && all.slice(0, -1).every((w) => KINDS.test(w));
}

/** Words that begin a thing to do, and not a search: "find" and "change" are none. */
const TASK = /^(?:call|ring|text|email|e-mail|message|reply to|write to|send|pay|book|order|return|collect|renew|cancel|finish|submit|print|post|wash|hoover|iron|apply|register|sign up|pick up|drop off|hand in|take out|bring|remember to|don'?t forget(?: to)?|remind me to|ligar|pagar|comprar|marcar|enviar)\s+\S/i;
const LEAD = /^(?:remember to|don'?t forget(?: to)?|remind me to)\s+/i;
const QUESTION = /^(?:what|how|when|where|why|who|whose|which|can|could|should|would|did|do|does|is|are|am|was|were|will|explain|tell me|summari[sz]e|plan my|o que|que|quando|quem|onde|qual|quanto|quantos|como)\s+\S+\s+\S/i;
/** Jarvis can change what is there: "move the run to Tuesday". */
const CHANGE = /^(?:move|reschedule|shift)\s+.+\s+to\s+\S/i;
const SUM = /(?:^|\s)([+-])?\s?(?:£\s?(\d{1,3}(?:,\d{3})+|\d+)(\.\d{1,2})?|(\d+)(\.\d{2}))(?=$|\s|,)/;
/** With one of these a sum is a wish or a limit, not money that is gone. */
const LIMIT = /\b(?:under|below|over|above|max|maximum|budget|about|around|up to|less than|cheaper|save|saving|for sale|owe|owes)\b/i;
const EVERY = /\b(?:every|each|weekly|daily|monthly|todo dia|toda)\b/i;

/** "Fri, 1 Jan", "Today", "Tomorrow". */
export function dayName(day: Date, now: Date): string {
  const n = daysBetween(now, day);
  return n === 0 ? "today" : n === 1 ? "tomorrow" : n === -1 ? "yesterday" : fmtDate(day, { weekday: "short", day: "numeric", month: "short" });
}
export const pounds = (n: number) => `£${Math.abs(n).toLocaleString("en-GB", { minimumFractionDigits: Number.isInteger(n) ? 0 : 2, maximumFractionDigits: 2 })}`;
const clock = (d: Date) => `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;

/** A line for the calendar with its hour as a clock writes it: "coffee 340" is 15:40, "gym at 6" is 18:00. From one to seven is the afternoon. */
export function withClock(s: string, now: Date): string {
  if (quickParse(s, now).e !== null || /\d\s*[ap]\.?m\b/i.test(s)) return s;
  return s.replace(/(^|\s)(at\s+)?(\d{1,2})(?:[:.\s]?([0-5]\d))?(?:\s*o'?clock)?(?=[\s,]*$|\s+(?:today|tomorrow|tonight|on|with|for|next|this|mon|tue|wed|thu|fri|sat|sun))/i, (all, space, at, h, m) =>
    (at || m || /clock/i.test(all)) && +h < 24 && !(!at && +h === 0) ? `${space}${String(+h >= 1 && +h <= 7 && h.length === 1 ? +h + 12 : +h).padStart(2, "0")}:${m ?? "00"}` : all);
}

function moneyIn<T extends Line>(q: string, now: Date): Act<T> | null {
  const cash = /\b(?:in |with )?cash\b/i;
  const inCash = cash.test(q);
  if (inCash) q = q.replace(cash, " ").replace(/\s+/g, " ").trim();
  const m = SUM.exec(q) ?? (inCash ? /(?:^|\s)([+-])?(\d{1,5})()()()(?=$|\s|,)/.exec(q) : null); // "5 cash" is a sum also without its pound sign
  if (!m || LIMIT.test(q)) return null;
  const amount = Number((m[2] ?? m[4]).replace(/,/g, "") + (m[3] ?? m[5] ?? "")), rest = `${q.slice(0, m.index)} ${q.slice(m.index + m[0].length)}`;
  const was = /\byesterday\b/i.test(rest), left = rest.replace(/\b(?:yesterday|today)\b/i, " "), t = quickParse(left, now);
  if (!amount || t.date || t.s !== null || t.odd) return null; // a day to come: it is not spent yet
  const came = m[1] === "+" || /^\s*(?:got|received|earned)\b/i.test(left);
  const what = left.replace(/^\s*(?:i\s+)?(?:spent|paid|got|received|earned)\b/i, "").replace(/\s+/g, " ").trim().replace(/^(?:on|for|from|at|to)\s+|\s+(?:on|for|from|at)$/gi, "").trim() || (inCash ? "Cash" : "");
  if (!/\p{L}/u.test(what)) return null;
  const date = ymd(was ? addDays(now, -1) : now);
  return { kind: "money", date, amount: came ? amount : -amount, what, label: `Add ${pounds(amount)} for ${quote(what)} to ${came ? "what came in" : "spending"}`, where: "", href: "/money", ...(inCash ? { cash: true as const } : {}) };
}

export function guess<T extends Line>(q: string, known: Known<T> | null, now: Date, off: (href: string) => boolean = () => false): Guess<T> {
  const none: Guess<T> = { list: [], sure: false, needs: false }, s = q.trim().replace(/\s+/g, " ");
  if (s.length < 2 || !/\p{L}/u.test(s)) return none;
  const give = (list: Act<T>[], sure: boolean, needs = false): Guess<T> => {
    const l = list.filter((a) => !off(a.href.split("?")[0]));
    return { list: l, sure: sure && l[0] === list[0], needs };
  };
  const t = typedDay(s.replace(LEAD, ""), now), day = t.date && dayName(parseTime(t.date, true), now);
  const todo = (text = t.text, name = t.name, date = t.date): Act<T> => {
    const open = known?.todos.find((x) => !x.done && plain(x.text) === plain(text) && (!date || x.date === date));
    if (open) return { kind: "open", label: `${quote(open.text)} is on your list already`, where: "", href: "/plan" };
    return { kind: "todo", text, date, label: `Add ${quote(name)} as a to-do${date && day ? `, ${day}${t.time && ` ${t.time}`}` : ""}`, where: "", href: "/plan" };
  };
  const [head, ...more] = s.replace(/^note:?\s+/i, "").split(/(?<=[.!?])\s/);
  const note: Act<T> = { kind: "note", title: head.length > 80 ? `${head.slice(0, 77).trimEnd()}...` : head, body: head.length > 80 ? s : more.join(" "), label: `Write ${quote(head)} as a note`, where: "", href: "/notes" };
  const ask = (words = s): Act<T> => ({ kind: "ask", words, label: `Ask Jarvis: ${words}`, where: "", href: "/jarvis" });

  const said = /^(?:ask |hey |ok )?jarvis[,:]?\s+(.{2,})$/i.exec(s);
  if (said) return give([ask(said[1])], true);
  if (isLink(s)) return give([{ kind: "shop", items: [], things: [{ name: s, album: "" }], label: `Add ${quote(s)} to Shopping`, where: "", href: "/shopping" }, todo(s, s, "")], false);
  if (/\?$/.test(s) || QUESTION.test(s) || CHANGE.test(s)) return give([ask()], true);
  if (/^note:\s*\S/i.test(s)) return give([note, todo()], true);

  const paid = moneyIn<T>(s, now);
  if (paid) return give([paid, todo(s, s, ""), ask()], true);

  const cal = forCalendar(s);
  if (cal) {
    const read = quickParse(withClock(cal, now), now), from = midnight(read.date ?? now);
    if (read.title && !read.odd && !EVERY.test(cal) && (read.s !== null || read.date)) {
      const start = atMinutes(from, read.s ?? 0), end = atMinutes(from, read.e ?? (read.s ?? 0) + 60), whole = read.s === null;
      const event: Act<T> = { kind: "event", title: read.title, start: whole ? ymd(from) : start.toISOString(), end: whole ? ymd(addDays(from, 1)) : end.toISOString(), ...(whole ? { allDay: true } : {}), label: `Add ${quote(read.title)} to the calendar, ${dayName(from, now)}${whole ? "" : ` ${clock(start)} to ${clock(end)}`}`, where: "", href: "/calendar/week" };
      return give([event, ask()], true);
    }
    return give([ask(), todo(cal, cal, "")], true); // no day and no hour, or more than one thing: Jarvis asks or does it
  }
  const task = TASK.test(s), read = quickParse(s, now);
  if (t.time && t.name && read.s !== null && !read.odd && !EVERY.test(s)) {
    const from = midnight(parseTime(t.date, true)), start = atMinutes(from, read.s), end = atMinutes(from, read.e ?? read.s + 60);
    const event: Act<T> = { kind: "event", title: read.title, start: start.toISOString(), end: end.toISOString(), label: `Add ${quote(read.title)} to the calendar, ${dayName(from, now)} ${clock(start)} to ${clock(end)}`, where: "", href: "/calendar/week" };
    return give(task ? [todo(), event, ask()] : [event, todo(), ask()], true, task);
  }
  if (task && s.length <= 120) return give([todo(), note, ask()], true, true);

  const parts = s.split(/,\s*| & | and /i).map((x) => x.trim()).filter(Boolean), had = new Set((known?.food ?? []).map((f) => plain(f.text)));
  if (!t.date && parts.length && parts.every((p) => isFood(p, had))) {
    const open = parts.filter((p) => known?.food?.some((f) => !f.done && plain(f.text) === plain(p))), left = parts.filter((p) => !open.includes(p));
    if (!left.length) return give([{ kind: "open", label: `${open.map(quote).join(", ")} ${open.length > 1 ? "are" : "is"} on the groceries already`, where: "", href: "/wellbeing/meals?side=groceries" }, todo()], true, true);
    return give([{ kind: "grocery", items: left, label: `Add ${left.map(quote).join(", ")} to the groceries`, where: "", href: "/wellbeing/meals?side=groceries" }, todo(), ask()], true, true);
  }

  // Not sure: it could be added, and nothing is done by itself.
  const at = s.split(" ").length <= 3 && !t.date ? place(s, known?.albums ?? []) : { groceries: true as const };
  const thing: Act<T>[] = at.groceries ? [] : [{ kind: "shop", items: [], things: [{ name: s, album: at.album }], label: `Add ${quote(s)} to ${at.album || "Shopping"}`, where: "", href: "/shopping" }];
  return give([todo(), ...thing, note, ask()], false);
}

/** How a line stands in the field: the thing itself, and at the right what Enter does with it. */
export function row(a: Act, now: Date): { name: string; does: string } {
  const up = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
  const on = (date: string) => (date ? `, ${dayName(parseTime(date, true), now)}` : "");
  switch (a.kind) {
    case "grocery": return { name: up(a.items.join(", ")), does: "Add to groceries" };
    case "shop": { const into = [...new Set([...a.things.map((t) => t.album || "Shopping"), ...(a.items.length ? ["groceries"] : [])])]; return { name: up([...a.things.map((t) => t.name), ...a.items].join(", ")), does: `Add to ${into.join(" and ")}` }; }
    case "todo": { const time = / (\d\d:\d\d(?:-\d\d:\d\d)?)$/.exec(a.text); return { name: `${up(time ? a.text.slice(0, time.index) : a.text)}${on(a.date)}${time ? ` ${time[1]}` : ""}`, does: "Add to your to-dos" }; }
    case "list": return { name: up(a.text), does: `Add to ${a.name}` };
    case "event": { if (a.allDay) return { name: `${up(a.title)}, ${dayName(parseTime(a.start, true), now)}`, does: "Add to calendar" }; const s = new Date(a.start); return { name: `${up(a.title)}, ${dayName(midnight(s), now)} ${clock(s)} to ${clock(new Date(a.end))}`, does: "Add to calendar" }; }
    case "money": return { name: `${up(a.what)}, ${pounds(a.amount)}${a.date === ymd(now) ? "" : on(a.date)}`, does: a.amount > 0 ? "Add to money in" : "Add to spending" };
    case "note": return { name: up(a.title), does: "Write a note" };
    case "focus": return { name: a.label.replace(/^Start /, "").replace(/^./, (c) => c.toUpperCase()), does: "Start" };
    case "timer": return { name: `Timer, ${short(a.secs)}`, does: "Start" };
    case "alarm": return { name: `${a.time}${a.name ? ` ${up(a.name)}` : ""}`, does: "Set an alarm" };
    case "habit": return { name: up(a.name), does: "Tick for today" };
    case "done": return { name: up(a.item.text), does: "Tick it off" };
    case "find": return { name: up(a.words), does: "Find" };
    case "ask": return { name: up(a.words), does: "Ask Jarvis" };
    case "make": return { name: a.label, does: a.where };
    default: return { name: a.label, does: "Open" };
  }
}

/** What stands there once it is done, with the page that shows it. */
export function done(a: Act, now: Date): { title: string; say: string; href: string; go: string } | null {
  const { name } = row(a, now);
  switch (a.kind) {
    case "grocery": return { title: `${name} ${a.items.length > 1 ? "are" : "is"} on the list`, say: "", href: "/wellbeing/meals?side=groceries", go: "See the groceries" };
    case "shop": return { title: "It is in Shopping", say: name, href: "/shopping", go: "Open Shopping" };
    case "todo": return { title: "It is on your list", say: name, href: "/plan", go: "Open Plan" };
    case "list": return { title: `It is in ${a.name}`, say: name, href: `/notes/lists?list=${encodeURIComponent(a.file)}`, go: "Open the list" };
    case "event": return { title: "It is in your calendar", say: name, href: `/calendar/week?day=${a.allDay ? a.start : ymd(new Date(a.start))}`, go: "See the week" };
    case "money": return { title: `${pounds(a.amount)} is noted`, say: name, href: "/money", go: "Open Money" };
    case "note": return { title: "It is in your notes", say: name, href: "/notes", go: "Open Notes" };
    case "timer": return { title: "The timer runs", say: short(a.secs), href: "/plan/clock?side=timer", go: "Open Clock" };
    case "alarm": return { title: "The alarm is set", say: name, href: "/plan/clock?side=alarms", go: "Open Clock" };
    case "habit": case "done": return { title: "Ticked", say: name, href: a.href, go: a.kind === "habit" ? "Open Habits" : "Open Plan" };
    default: return null;
  }
}
