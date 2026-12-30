// How much protein is in a dish, worked out from its ingredients. A rough number: the grams per 100 g are those of USDA FoodData Central (SR Legacy,
// free for everyone), and the weight of a piece or a cup is the usual one. No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { num } from "./meals-logic.ts";

/** [the words, protein in 100 g, grams of one piece, grams of a cup (240 without one)]. The first row that fits counts. */
type Food = [RegExp, number, number?, number?];
const NONE = /\b(?:stock|broth|bouillon|sauce|seasoning|spice|extract|zest|juice|oil|vinegar|cubes?|gravy|marinade|ketchup|syrup|essence)\b|\begg ?plants?\b|\bcream of tartar\b|\bbeansprouts?\b|\bbean sprouts?\b/;
const FOODS: Food[] = [
  [/\b(?:whey|protein powder|protein isolate)\b/, 78, 30, 100],
  [/\bpeanut butter\b/, 22, undefined, 258], [/\btahini\b/, 17, undefined, 240], [/\balmond butter\b/, 21, undefined, 250],
  [/\bchicken (?:breasts?|fillets?|tenders?|strips?)\b|\bbreasts? of chicken\b/, 21, 170], [/\bchicken thighs?\b/, 19, 100], [/\bchicken drumsticks?\b/, 18, 80], [/\bchicken legs?\b/, 17, 160], [/\bchicken wings?\b/, 17.5, 45], [/\bchicken livers?\b/, 17, 40],
  [/\bboneless chicken\b/, 20, 150], [/\bwhole chicken\b/, 12, 1500], [/\bchicken\b/, 18.6, 1000, 140],
  [/\bturkey\b/, 21, undefined, 140], [/\bduck breasts?\b/, 18, 180], [/\bduck legs?\b/, 18, 140], [/\bduck\b/, 12, 1800],
  [/\b(?:beef|steak|sirloin|rump|fillet of beef|brisket|oxtail|minced? beef|stewing steak)\b/, 20, 225, 225], [/\bveal\b/, 19.5, 150, 225], [/\blamb\b/, 17, 100, 225], [/\bmutton\b/, 17, undefined, 225], [/\bgoat (?:meat|leg|shoulder)\b|\bgoat$/, 20], [/\b(?:venison|rabbit)\b/, 21, 1000],
  [/\b(?:pork belly|belly pork)\b/, 9.3], [/\bpork (?:tenderloin|fillet)s?\b/, 21, 450], [/\bpork chops?\b/, 21, 170], [/\bpork\b/, 17.5, undefined, 225], [/\b(?:bacon|pancetta|lardons?)\b/, 13, 25, 140], [/\b(?:ham|gammon)\b/, 17, 25, 140], [/\b(?:prosciutto|serrano|parma ham)\b/, 26, 15],
  [/\bchorizo\b/, 14, 60, 140], [/\b(?:salami|pepperoni)\b/, 21, 5, 140], [/\b(?:sausages?|merguez|kielbasa|black pudding|bratwurst)\b/, 13.9, 65, 140], [/\b(?:mince|minced meat|ground meat)\b/, 18, undefined, 225],
  [/\b(?:salt cod|dried cod|bacalhau)\b/, 45], [/\b(?:anchov(?:y|ies))\b/, 29, 4], [/\btuna\b/, 24, 150, 150], [/\bsardines?\b/, 24, 25], [/\bsalmon\b/, 20.4, 130, 150], [/\b(?:mackerel|trout)\b/, 19.5, 120], [/\b(?:cod|haddock|pollock|coley|monkfish|hake|halibut|sole|plaice)\b/, 17.5, 140], [/\b(?:white fish|fish fillets?|sea ?bass|snapper|tilapia|catfish|sea ?bream|swordfish|fish)\b/, 19.5, 140],
  [/\b(?:prawns?|shrimps?|langoustines?)\b/, 20, 12, 150], [/\bcrab(?:meat)?\b/, 18, undefined, 135], [/\blobster\b/, 16.5, 150], [/\b(?:squid|calamari)\b/, 15.6, 150], [/\bmussels?\b/, 3.5, 15], [/\bclams?\b/, 3, 15], [/\bscallops?\b/, 12, 20], [/\boctopus\b/, 15, 1000],
  [/\begg whites?\b|\bwhites? of eggs?\b/, 10.9, 33, 243], [/\begg yolks?\b|\byolks? of eggs?\b/, 15.9, 18, 243], [/\begg noodles?\b/, 14], [/\b(?:free.range |beaten |boiled |large |whole )*eggs?\b/, 12.6, 50, 243],
  [/\bcottage cheese\b/, 11.5, undefined, 225], [/\bcream cheese\b/, 6, undefined, 230], [/\bmascarpone\b/, 5, undefined, 225], [/\bricotta\b/, 9, undefined, 250], [/\bquark\b|\bskyr\b/, 11, undefined, 245], [/\b(?:parmesan|parmigiano|pecorino|grana padano)\b/, 34, undefined, 100], [/\bmozzarella\b/, 22, 125, 112], [/\bfeta\b/, 14.2, undefined, 150], [/\b(?:halloumi|paneer)\b/, 21, 225, 150], [/\bgoat'?s? cheese\b/, 18.5, undefined, 150],
  [/\b(?:cheddar|gruy[eè]re|gouda|emmental|edam|red leicester|colby jack|monterey jack|provolone|comt[eé]|manchego|cheese)\b/, 24, 25, 112],
  [/\bgreek yogh?urt\b/, 9.5, undefined, 245], [/\byogh?urt\b/, 3.6, undefined, 245], [/\bcondensed milk\b/, 7.9, undefined, 300], [/\bevaporated milk\b/, 6.8, undefined, 250], [/\bcoconut (?:milk|cream)\b/, 2, undefined, 240], [/\b(?:milk|buttermilk|kefir)\b/, 3.3, undefined, 244],
  [/\btofu\b/, 11, 300, 250], [/\btempeh\b/, 20], [/\bseitan\b/, 25], [/\bedamame\b/, 12, undefined, 155],
  [/\b(?:green|french|runner|string|vanilla) beans?\b|\bbean paste\b/, 1.8, 6, 110], [/\bpeas\b|\bpetits pois\b/, 5.2, undefined, 145], [/\bdried (?:[a-z]+ )*beans\b|\bdried chick ?peas\b/, 21.5, undefined, 185], [/\b(?:beans|chick ?peas|garbanzos?)\b/, 7.5, undefined, 170], [/\blentils?\b|\bsplit peas\b/, 24.6, undefined, 192],
  [/\b(?:peanuts?|pumpkin seeds?)\b/, 26, undefined, 146], [/\b(?:almonds?|cashews?|pistachios?)\b/, 20, 1.2, 140], [/\b(?:walnuts?|hazelnuts?|pine nuts?|mixed nuts|nuts)\b/, 14.5, 4, 120], [/\bpecans?\b/, 9.2, 1.5, 100], [/\b(?:sesame|sunflower|chia|flax|linseeds?|hemp)\b/, 18, undefined, 145],
  [/\brice noodles?\b|\brice vermicelli\b/, 6], [/\brice\b/, 7.1, undefined, 185], [/\bquinoa\b/, 14, undefined, 170], [/\b(?:bulgur|cous ?cous)\b/, 12.5, undefined, 170], [/\boats?\b|\boatmeal\b/, 13.5, undefined, 90],
  [/\b(?:pasta|spaghetti|macaroni|penne|linguine|fettuccine|tagliatelle|rigatoni|farfalle|lasagne?|fusilli|vermicelli|orzo|noodles?|ramen|udon|soba)\b/, 13, undefined, 105],
  [/\bcorn ?flour\b|\bcorn ?starch\b|\bpotato starch\b/, 0.3, undefined, 125], [/\b(?:flour|semolina|polenta|cornmeal)\b/, 10.3, undefined, 125], [/\bbread ?crumbs?\b|\bpanko\b/, 12, undefined, 108], [/\btortillas?\b|\bwraps?\b/, 8.2, 45], [/\b(?:pitt?as?|naans?|flatbreads?|bagels?|rolls?|buns?)\b/, 9, 65], [/\bbaguettes?\b/, 9, 250], [/\bbread\b/, 9, 35, 45], [/\bpastry\b/, 7, 320],
  [/\bsweet potato(?:e?s)?\b/, 1.6, 200], [/\bpotato(?:e?s)?\b/, 2, 170, 150], [/\bspinach\b/, 2.9, undefined, 30], [/\bbroccoli\b/, 2.8, 350, 90], [/\bmushrooms?\b/, 3.1, 18, 80],
];
/** A little on top, to glaze or beside it. */
const GARNISH = /\b(?:topping|to serve|to glaze|for brushing|brushing|garnish|sprink\w*|spinkling|splash|shaved|grated|crushed|sliced|flaked|to taste)\b/;
const GRAMS: [RegExp, number][] = [[/^(?:kg|kilos?|kilograms?)$/, 1000], [/^(?:g|gr|gm|gms|grams?|ml|millilit(?:er|re)s?)$/, 1], [/^(?:cl)$/, 10], [/^(?:l|lit(?:er|re)s?)$/, 1000], [/^(?:oz|ounces?)$/, 28.35], [/^(?:lbs?|pounds?)$/, 453.6]];
const FRACTION = "(?:\\d+\\s+)?\\d+/\\d+|\\d+(?:[.,]\\d+)?\\s*[¼½¾⅓⅔⅛]?|[¼½¾⅓⅔⅛]", FIRST = new RegExp(`^\\s*(${FRACTION})(?:\\s*(?:-|–|to|or)\\s*(?:${FRACTION}))?\\s*(?:x\\s*(${FRACTION})\\s*)?(\\p{L}+)?`, "iu");

/** The grams of protein in one ingredient. 0 for what has next to none. Null when it matters and the line does not say how much there is. */
export function proteinIn(text: string): number | null {
  // the weight between brackets is that of each tin in "2 (400 g) tins", and of all in "4 (650 g) chicken thighs"
  const t = text.toLowerCase().replace(/^(.*?)\((\d+(?:\.\d+)?\s*(?:g|kg|ml|oz|lbs?))\)(.*)$/, (_, n, w, rest) => `${/^\s*(?:tins?|cans?|packs?|packets?|jars?|bags?)\b/.test(rest) ? `${n}x ` : ""}${w} ${rest}`).replace(/\(.*?\)/g, " "), food = NONE.test(t.replace(/\bpeanut butter\b/, "")) ? undefined : FOODS.find((f) => f[0].test(t));
  if (!food) return 0;
  const [, per, piece, cup = 240] = food, gives = (grams: number) => (grams * per) / 100;
  const m = FIRST.exec(t.replace(/^\s*(?:about|approx\.?|an?)\s+(?=\S)/, (x) => (/^\s*an?\s/.test(x) ? "1 " : ""))), n = m ? num(m[1]) * (m[2] ? num(m[2]) : 1) : 0, unit = m?.[3] ?? "";
  const weight = GRAMS.find((g) => g[0].test(unit));
  if (n && weight) return gives(n * weight[1] * (/\bchicken\b/.test(t) && per === 18.6 && n * weight[1] >= 1200 ? 0.65 : 1)); // a whole bird has bones
  if (n && /^(?:cups?)$/.test(unit)) return gives(n * cup);
  if (n && /^(?:tbsp|tbs|tbls?|tblsp|tablespoons?)$/.test(unit)) return gives((n * cup) / 16);
  if (n && /^(?:tsp|teaspoons?)$/.test(unit)) return gives((n * cup) / 48);
  if (n && /^(?:tins?|cans?)$/.test(unit)) return gives(n * (/\btuna\b/.test(t) ? 105 : 240)); // what is left without its water
  if (n && /^slices?$/.test(unit)) return gives(n * (piece && piece < 70 ? piece : 25));
  if (n && /^florets?$/.test(unit)) return gives(n * 15);
  if (/\bhand ?full?s?\b/.test(t)) return gives((n || 1) * 30);
  if (n && piece) return gives(n * piece);
  if (GARNISH.test(t)) return 0;
  return per >= 11 ? null : 0; // a little milk or rice without an amount changes nothing, a chicken does
}
/** The grams in the whole dish. Null when an ingredient that matters has no amount, or when there is hardly any. */
export function proteinOf(ingredients: { text: string }[]): number | null {
  let all = 0;
  for (const i of ingredients) { const p = proteinIn(i.text); if (p === null) return null; all += p; }
  return all >= 5 ? all : null;
}
/** "about 45 g protein each", or of the whole dish when nobody says for how many it is. To the next 5: it is no measurement. */
export function proteinText(r: { ingredients: { text: string }[]; serves?: number | null }): string {
  const all = proteinOf(r.ingredients), near = (n: number) => Math.max(5, Math.round(n / 5) * 5);
  return all === null ? "" : r.serves ? `about ${near(all / r.serves)} g protein each` : `about ${near(all)} g protein in all${all >= 70 ? `, or ${Math.round(all / 40)} plates of 40 g` : ""}`;
}
