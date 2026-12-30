// What a paper picture reads from a name: the colour of a piece of clothes, and the pot a dish is made in, what a wish is. The colours stand in art.css.

const COLOURS: [string, string][] = [
  ["white", "white|snow"], ["cream", "off-?white|cream|ivory|ecru"], ["beige", "beige|camel|tan|sand|oatmeal|nude"], ["brown", "brown|chocolate|cognac"], ["black", "black"], ["grey", "gr[ea]y|charcoal|silver"],
  ["navy", "navy|midnight blue"], ["blue", "blue|denim|cobalt|indigo"], ["teal", "teal|turquoise|petrol"], ["green", "green|sage|mint|emerald"], ["olive", "olive|khaki"], ["burgundy", "burgundy|bordeaux|maroon|wine(?:[ -]red)?"],
  ["red", "red|scarlet"], ["pink", "pink|blush|fuchsia"], ["orange", "orange|rust|coral|terracotta"], ["yellow", "yellow|mustard|gold"], ["purple", "purple|lilac|lavender|violet|plum"],
];
const ANY = COLOURS.map((c) => c[1]).join("|");
const FIRST = new RegExp(`(?<![\\p{L}-])(?:(light|pale|dark)[ -])?(${ANY})(?:[ -]blue)?(?:\\s*(?:and|with|&|\\+|/|,)\\s*(${ANY}))?(?!\\p{L})`, "iu");
const which = (word: string) => COLOURS.find((c) => new RegExp(`^(?:${c[1]})$`, "i").test(word))![0];

/** The classes of its cover: the colour its name says, a second one for the trim, stripes. A name with no colour is plain paper: a wrong
    colour is worse than none. */
export function clothes(name: string): string {
  const m = FIRST.exec(name), stripes = /\bstrip(e|es|ed|y)\b/i.test(name) ? " striped" : "";
  if (!m) return `wear plain${stripes}`;
  const trim = m[3] && which(m[3]);
  return `wear c-${which(m[2])}${trim && trim !== which(m[2]) ? ` t-${trim}` : ""}${m[1] ? ` ${/dark/i.test(m[1]) ? "darker" : "lighter"}` : ""}${stripes}`;
}

// What a wish is, for the cover of a thing or an album without a photo. "Phone case" is no phone: the last word that fits says it.
const WISHES: [string, string][] = [
  ["headphones", "headphones?|earphones?|earbuds?|headsets?|airpods?"], ["phone", "phones?|iphones?|smartphones?|celular"], ["camera", "cameras?|gopro|webcams?"],
  ["laptop", "laptops?|macbooks?|computers?|pc|monitors?|keyboards?|tech|technology|electronics|gadgets"], ["pad", "gamepads?|controllers?|consoles?|playstation|xbox|nintendo|games?|gaming"],
  ["watch", "watch(?:es)?|smartwatch(?:es)?"], ["glasses", "sunglasses|glasses"], ["jewel", "rings?|necklaces?|bracelets?|earrings?|hoops|jewell?ery|accessor(?:y|ies)"],
  ["book", "books?|notebooks?|novels?|manga|comics?|kindle|reading|livros?"], ["lamp", "lamps?|lights?|rooms?|bedroom|home|house|flat|furniture|decor"],
  ["bottle", "perfumes?|shampoo|cream|serum|skincare|cosmetics|make-?up|beauty|self-?care"], ["dumbbell", "dumbbells?|kettlebells?|weights|gym|fitness|sports?"],
  ["mug", "mugs?|cups?|kitchen|coffee|tea"], ["gift", "gifts?|presents?|presentes?|birthdays?|christmas"],
];
const PARTS = "case|cover|stand|holder|charger|cable|strap|bag|sleeve|table|desk|chair|rack|shelf|mat|box"; // "Laptop sleeve" is no laptop
/** The drawing for a wish, "" when its name does not say what it is. */
export function wish(name: string): string {
  const own = name.replace(/\s(?:for|with|and|in|from|by)\s.*$/i, "");
  if (new RegExp(`(?<![\\p{L}-])(?:${PARTS})s?$`, "iu").test(own)) return "";
  const last = WISHES.map(([kind, words]) => ({ kind, at: [...own.matchAll(new RegExp(`(?<![\\p{L}])(?:${words})(?!\\p{L})`, "giu"))].at(-1)?.index ?? -1 })).filter((w) => w.at >= 0).sort((a, b) => b.at - a.at)[0];
  return last ? `shop-${last.kind}` : "";
}

const COURSES: [string, RegExp][] = [
  ["car", /\b(driv(e|er|ing)|cars?|highway code)\b/i], ["music", /\b(music|guitar|piano|violin|drums?|singing|songs?|bass|ukulele)\b/i],
  ["talk", /\b(languages?|spanish|french|german|italian|portuguese|japanese|korean|chinese|mandarin|arabic|english|ielts)\b/i],
  ["sum", /\b(maths?|mathematics|algebra|calculus|statistics|accounting|finance|economics|physics)\b/i],
  ["code", /\b(coding|code|programming|python|java|javascript|typescript|rust|lua|c\+\+|sql|html|css|web|software|algorithms?)(?!\w)/i], ["work", /\bwork\b/i], ["uni", /\b(uni|university)\b/i],
];
/** The cover of a course: its own name says it, else its section, else a book with its first letter. */
export const study = (name: string, section: string) => { const of = (t: string) => COURSES.find((c) => c[1].test(t))?.[0], kind = of(name) ?? of(section); return kind ? `course-${kind}` : "shop-book"; };

const DISHES: [string, RegExp][] = [
  ["bowl", /\b(salads?|slaw|bowls?|porridge|oats|oatmeal|granola|muesli|yogh?urt|smoothies?|cereal|hummus|guacamole|dips?|poke)\b/i],
  ["tray", /\b(traybakes?|bakes?|baked|roasts?|roasted|oven|lasagn[ea]|gratin|pizzas?|focaccia|bread|brownies?|cookies|biscuits|cakes?|cheesecake|muffins?|cupcakes?|pies?|tarts?|quiche|crumble|nachos|wedges)\b/i],
  ["pot", /\b(soups?|stews?|broth|curry|curries|chill?i|dal|dahl|rag[uù]|bolognese|risotto|tagine)\b/i],
  ["pan", /\b(pancakes?|crepes?|cr[eê]pes?|omelettes?|omelets?|frittata|shakshuka|eggs?|fried|fry|fries|steaks?|burgers?|fajitas?|quesadillas?|toast|toasties?|hash|halloumi|schnitzel|paella)\b/i],
  ["bowl", /\b(noodles?|ramen|pho|udon|bibimbap)\b/i],
];
/** The cover of a recipe: a pan, a bowl, a tray, or the pot when its name says none of them. */
export const dish = (name: string) => { const d = DISHES.find((x) => x[1].test(name))?.[0]; return d && d !== "pot" ? `recipe-${d}` : "recipe"; };
