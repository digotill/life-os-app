// The countries a choice can be made from: whose home news Updates shows (`news_countries`) and where the streaming services are looked for
// (`services_country`). The engine has the same ones with a newsroom for each (src-tauri/src/updates/countries.rs, a test holds the two together).
// No Tauri or $lib imports, so node can test it.

export type Country = { id: string; label: string };
export const COUNTRIES: Country[] = [
  { id: "gb", label: "UK" },
  { id: "br", label: "Brazil" },
  { id: "us", label: "US" },
  { id: "ca", label: "Canada" },
  { id: "ie", label: "Ireland" },
  { id: "au", label: "Australia" },
  { id: "pt", label: "Portugal" },
  { id: "es", label: "Spain" },
  { id: "fr", label: "France" },
  { id: "de", label: "Germany" },
  { id: "in", label: "India" },
];
/** The home news until a choice is made, in the order of the page, and the most there can be. */
export const FIRST_COUNTRIES = ["br", "gb"];
export const MOST_COUNTRIES = 6;
/** Their newsroom writes in another language, and its headlines stand as they are: they may not go to Claude. Brazil's agency allows it. */
const OWN_WORDS = ["pt", "es", "fr", "de"];

export const isCountry = (id: unknown): id is string => COUNTRIES.some((c) => c.id === id);
export const labelOf = (id: string) => COUNTRIES.find((c) => c.id === id)?.label ?? id;
/** Its name inside a sentence: "the UK". */
export const landOf = (id: string) => (id === "gb" || id === "us" ? `the ${labelOf(id)}` : labelOf(id));
/** The setting as a list of one to six. No setting, or a broken one: the first two. */
export function countriesOf(v: unknown): string[] {
  const l = Array.isArray(v) ? [...new Set(v)].filter(isCountry).slice(0, MOST_COUNTRIES) : [];
  return l.length ? l : FIRST_COUNTRIES;
}
/** Its part of the engine's page. The first two are older than the choice and have a list of their own. */
export const partOf = (id: string) => (id === "br" ? "brazil" : id === "gb" ? "uk" : id);
/** One more, at the end, or one less. Never none and never more than six: then nothing changes. */
export function flipCountry(on: string[], id: string): string[] {
  if (on.includes(id)) return on.length > 1 ? on.filter((c) => c !== id) : on;
  return on.length < MOST_COUNTRIES ? [...on, id] : on;
}
/** What to know about the choice, in one line; "" when there is nothing to know. */
export function countriesSay(on: string[]): string {
  const own = on.filter((c) => OWN_WORDS.includes(c)).map(labelOf);
  const room = on.length === 1 ? "One stays on." : on.length === MOST_COUNTRIES ? "Six are the most. Turn one off to choose another." : "";
  return own.length ? `${room && `${room} `}Headlines from ${own.length > 1 ? `${own.slice(0, -1).join(", ")} and ${own.at(-1)}` : own[0]} stay in their own language.` : room;
}

const ZONES: [string, RegExp][] = [
  ["br", /^(Brazil\/.+|America\/(Sao_Paulo|Araguaina|Bahia|Belem|Boa_Vista|Campo_Grande|Cuiaba|Eirunepe|Fortaleza|Maceio|Manaus|Noronha|Porto_Acre|Porto_Velho|Recife|Rio_Branco|Santarem))$/],
  ["us", /^(US\/.+|Pacific\/Honolulu|America\/(New_York|Detroit|Chicago|Denver|Boise|Phoenix|Los_Angeles|Anchorage|Juneau|Sitka|Nome|Menominee|(Indiana|Kentucky|North_Dakota)\/.+|Indianapolis|Louisville))$/],
  ["ca", /^(Canada\/.+|America\/(Toronto|Montreal|Vancouver|Edmonton|Calgary|Winnipeg|Regina|Halifax|Moncton|St_Johns|Whitehorse|Yellowknife|Iqaluit|Thunder_Bay|Glace_Bay|Goose_Bay))$/],
  ["au", /^Australia\//],
  ["ie", /^(Europe\/Dublin|Eire)$/],
  ["pt", /^(Europe\/Lisbon|Portugal|Atlantic\/(Madeira|Azores))$/],
  ["es", /^(Europe\/Madrid|Atlantic\/Canary|Africa\/Ceuta)$/],
  ["fr", /^Europe\/Paris$/],
  ["de", /^Europe\/(Berlin|Busingen)$/],
  ["in", /^Asia\/(Kolkata|Calcutta)$/],
];
/** The country of a clock, "Europe/Lisbon"; the UK for every other one. */
export const countryOfZone = (zone: string) => ZONES.find(([, z]) => z.test(zone))?.[0] ?? "gb";
