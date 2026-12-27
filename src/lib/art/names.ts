// What a paper picture reads from a name: the colour of a piece of clothes, and the pot a dish is made in. The colours stand in art.css.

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

const DISHES: [string, RegExp][] = [
  ["bowl", /\b(salads?|slaw|bowls?|porridge|oats|oatmeal|granola|muesli|yogh?urt|smoothies?|cereal|hummus|guacamole|dips?|poke)\b/i],
  ["tray", /\b(traybakes?|bakes?|baked|roasts?|roasted|oven|lasagn[ea]|gratin|pizzas?|focaccia|bread|brownies?|cookies|biscuits|cakes?|cheesecake|muffins?|cupcakes?|pies?|tarts?|quiche|crumble|nachos|wedges)\b/i],
  ["pot", /\b(soups?|stews?|broth|curry|curries|chill?i|dal|dahl|rag[uù]|bolognese|risotto|tagine)\b/i],
  ["pan", /\b(pancakes?|crepes?|cr[eê]pes?|omelettes?|omelets?|frittata|shakshuka|eggs?|fried|fry|fries|steaks?|burgers?|fajitas?|quesadillas?|toast|toasties?|hash|halloumi|schnitzel|paella)\b/i],
  ["bowl", /\b(noodles?|ramen|pho|udon|bibimbap)\b/i],
];
/** The cover of a recipe: a pan, a bowl, a tray, or the pot when its name says none of them. */
export const dish = (name: string) => { const d = DISHES.find((x) => x[1].test(name))?.[0]; return d && d !== "pot" ? `recipe-${d}` : "recipe"; };
