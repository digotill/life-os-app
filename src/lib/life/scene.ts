// Which paper scene the card of a trip gets, from the words of the trip. No Tauri or $lib imports, so `npm test` runs it.
import type { Trip } from "./life";

export type Scene = "sea" | "city" | "mountains" | "country" | "hills";
// Each word counts by itself.
const WORDS: Record<Exclude<Scene, "hills">, string> = {
  sea: `sea seaside ocean beach beaches coast coastal island islands isle bay cove harbour harbor sailing boat ferry cruise surf surfing snorkel snorkels snorkelling diving dive swim swimming swimsuit swimwear bikini trunks sunscreen flippers lighthouse praia mar
    cornwall devon brighton algarve lagos madeira azores amalfi sicily sardinia capri elba crete corfu santorini mykonos rhodes naxos mallorca majorca menorca ibiza tenerife lanzarote fuerteventura canaries cyprus malta bali phuket maldives hawaii bahamas barbados jamaica cuba zanzibar mauritius seychelles fiji okinawa cinque nazare ericeira comporta sesimbra split hvar`,
  city: `city town museum museums gallery cathedral metro tram opera theatre skyline rooftop
    lisbon lisboa porto coimbra london paris rome roma milan florence venice naples turin bologna madrid barcelona seville valencia granada berlin munich hamburg cologne vienna prague budapest warsaw krakow amsterdam rotterdam brussels antwerp bruges ghent copenhagen stockholm oslo helsinki dublin edinburgh glasgow manchester liverpool bristol bath york oxford cambridge athens istanbul zurich basel geneva lyon bordeaux strasbourg riga tallinn vilnius zagreb ljubljana belgrade bucharest sofia marrakech cairo dubai singapore bangkok hanoi seoul tokyo kyoto osaka taipei shanghai beijing delhi mumbai sydney melbourne toronto montreal boston chicago philadelphia washington seattle miami new york los angeles san francisco new orleans mexico city havana lima bogota santiago buenos aires rio sao paulo`,
  mountains: `mountain mountains peak peaks summit hike hikes hiking trek trekking climb climbing ski skis skiing snowboard snowboarding slopes piste crampons glacier alpine hut serra
    alps alpen dolomites pyrenees andes himalaya nepal rockies chamonix zermatt innsbruck interlaken grindelwald verbier tyrol tirol slovenia tatras zakopane carpathians snowdon snowdonia highlands skye patagonia yosemite banff andorra gerês geres estrela atlas norway fjord fjords`,
  country: `countryside country farm farmhouse village villages vineyard vineyards winery wine camping campsite tent field fields meadow cottage barn orchard aldeia quinta
    tuscany toscana umbria provence cotswolds alentejo douro dordogne burgundy champagne loire normandy brittany yorkshire suffolk norfolk kent somerset shire bavaria piedmont chianti rioja galicia`,
};
const plain = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
const KIND = new Map<string, Scene>();
for (const [kind, words] of Object.entries(WORDS)) for (const w of plain(words).split(/\s+/)) if (!KIND.has(w)) KIND.set(w, kind as Scene);
for (const w of ["new", "san", "los", "buenos", "sao", "cinque"]) KIND.delete(w); // half a name says nothing: Orleans and Francisco are in the list by themselves
const NAMES = new Set(["bath", "split", "mar"]); // daily words too, so only in the name of the trip

/** The scene of a trip: the place in its name decides, then what its plan and its bag talk about, else plain hills. */
export function sceneOf(t: Pick<Trip, "name"> & Partial<Pick<Trip, "plan" | "packing">>): Scene {
  const n: Record<string, number> = {};
  const count = (text: string, much: number) => { for (const w of new Set(plain(text).match(/[\p{L}\p{N}]+/gu) ?? [])) { const k = much > 1 || !NAMES.has(w) ? KIND.get(w) : undefined; if (k) n[k] = (n[k] ?? 0) + much; } };
  count(t.name, 100);
  count(`${t.plan ?? ""} ${(t.packing ?? []).map((i) => i.text).join(" ")}`, 1);
  return (Object.entries(n).sort((a, b) => b[1] - a[1])[0]?.[0] as Scene) ?? "hills";
}
