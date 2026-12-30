// Made-up answers for Meals > Discover in a hidden browser. localStorage "mock.recipes": "none" finds nothing, "offline" is without internet.
/* eslint-disable @typescript-eslint/no-explicit-any */
type Own = { add: (r: Record<string, unknown>) => void; star: (file: string, on: boolean) => void; online: (items: any[], note?: string) => Promise<unknown>; noClaude: () => string | undefined };

const NAMES = "Chicken & rice pot,Golden lentil soup,Baked beans on toast,Lemon pasta,Potato pie,Chilli prawn noodles,Mushroom risotto,Tomato tart,Coconut curry,Bean stew,Fish cakes with peas,Carrot cake,Fried rice,Roast vegetables with a very long name from a far away town,Apple crumble,Egg wraps,Onion soup,Stuffed peppers".split(",");
const hit = (i: number, uses: string[] = []) => ({ id: String(90000 + i), name: NAMES[i % NAMES.length], pic: "x", uses });
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms)), how = () => localStorage.getItem("mock.recipes") ?? "";
const check = async () => { await wait(220); if (how() === "offline") throw "You are offline."; };

/** A drawn plate, another one for each recipe. */
const drawn = new Map<string, string>();
function draw(id: string) {
  const had = drawn.get(id);
  if (had) return had;
  const n = +id, c = Object.assign(document.createElement("canvas"), { width: 500, height: 500 }), g = c.getContext("2d")!, hue = (n * 47) % 360;
  g.fillStyle = `hsl(${hue} 30% 32%)`; g.fillRect(0, 0, 500, 500);
  g.fillStyle = "#f6efe2"; g.beginPath(); g.arc(250, 260, 190, 0, 7); g.fill();
  for (let k = 0; k < 26; k++) { g.fillStyle = `hsl(${(hue + 30 + k * 9) % 360} 62% ${42 + (k % 4) * 8}%)`; g.beginPath(); g.ellipse(250 + Math.cos(k * 2.4 + n) * k * 4.6, 260 + Math.sin(k * 2.4 + n) * k * 4.6, 30, 19, k, 0, 7); g.fill(); }
  const src = c.toDataURL("image/jpeg", 0.8);
  drawn.set(id, src);
  return src;
}
const things = (l: string[]) => l.map((text) => ({ text, aisle: "Other" }));

export const recipesMock = (own: Own): Record<string, (a: any) => unknown> => ({
  recipes_find: async ({ q }) => {
    await check();
    if (how() === "none" || /zebra/.test(q)) return [];
    const all = String(q).toLowerCase().split(/,| and /).map((s) => s.trim()).filter(Boolean);
    return NAMES.map((_, i) => hit(i, all.slice(0, 1 + (i * 7) % all.length || 1))).sort((a, b) => b.uses.length - a.uses.length);
  },
  recipes_kind: async ({ kind }) => { await check(); return how() === "none" ? [] : NAMES.map((_, i) => hit((i + kind.length * 3) % NAMES.length)); },
  recipes_show: async ({ id }) => {
    await check();
    return { ...hit(+id - 90000), tags: ["chicken"], time: null, serves: null, area: "Sample", source: `https://www.themealdb.com/meal/${id}`, ingredients: things(["200g Rice", "2 Chicken thighs", "1 Onion", "1 tbsp Olive oil", "500ml Stock"]),
      method: ["Heat the oil in a large pan.", "Fry the onion for 5 minutes until it is soft.", "Add the chicken and the rice, and stir for 30 seconds.", "Pour in the stock and simmer for 18 minutes.", "Rest it for 5 minutes and eat."] };
  },
  recipes_picture: async ({ id }) => { await wait(80 + (+id % 7) * 60); const n = +id || 7; return n % 11 === 5 ? null : draw(String(n)); },
  recipes_ask: async () => {
    const why = own.noClaude();
    if (why) throw why;
    return own.online([
      { name: "Egg fried rice", why: "You have eggs and rice, and it is done in one pan.", minutes: 15, serves: 1, tags: ["quick"], ingredients: ["150 g rice", "2 eggs", "1 spring onion", "1 tbsp soy sauce"], steps: ["Cook the rice for 10 minutes.", "Fry the eggs for 1 minute.", "Add the rice and the soy sauce, and stir for 3 minutes."], link: "https://example.com/egg-fried-rice" },
      { name: "Tomato oat soup", why: "The tomato soup and the oats make a thick bowl.", minutes: 20, serves: 2, tags: ["warm"], ingredients: ["1 tin tomato soup", "3 tbsp oats"], steps: ["Warm the soup.", "Stir in the oats and simmer for 8 minutes."], link: "" },
    ]);
  },
  recipes_link: async ({ url }) => {
    await wait(500);
    if (how() === "offline") throw "You are offline.";
    if (/tiktok|youtu/.test(url)) return { whole: null, url, words: "Title: One pan pasta", pic: "" };
    return { whole: { ...hit(3), id: "link-0123456789ab", name: "Leek and potato soup", tags: ["soup"], time: 45, serves: 4, area: "", source: url, ingredients: things(["2 leeks", "500 g potatoes", "1 l stock"]), method: ["Fry the leeks for 10 minutes.", "Add the potatoes and the stock.", "Simmer for 20 minutes, then blend."] }, url, words: "", pic: "" };
  },
  recipes_ask_link: async ({ url }) => {
    const why = own.noClaude();
    if (why) throw why;
    return own.online([{ name: "One pan pasta", why: "Everything cooks in one pan.", minutes: 20, serves: 2, tags: ["quick"], ingredients: ["200 g pasta", "1 tin tomatoes", "about 2 cloves garlic"], steps: ["Put all into a wide pan.", "Simmer for 9 minutes and stir."], link: url }]);
  },
  recipes_add: ({ recipe: r }) => { own.add({ ...r, file: `${r.name}.md` }); return `${r.name}.md`; },
  wb_recipe_star: (a) => own.star(a.file, a.on),
});
