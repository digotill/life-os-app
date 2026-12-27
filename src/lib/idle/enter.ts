// How each scene of the idle screen comes in: over the page, made of its own signs, and on into the scene without a cut.
// One number runs from 0, the page alone, to 1, the scene alone. `enter` says how much of the page is gone in a cell (`cover`),
// `arrive` changes the signs of the scene on the way. At 1 neither is asked, so the scene is the same as without them.

/** How long it runs, and from which part on nothing of the page shows. `tint` is added to a cell that is half dark,
    and with `mist` the dark runs softly from cell to cell: a little of it keeps the cells that are all dark sharp. */
export const ENTER = {
  waves: { ms: 2500, full: .62, mist: 0, tint: [0, .10, .12] },
  hole: { ms: 2500, full: .88, mist: 1, tint: [.16, .06, .015] },
  lava: { ms: 2300, full: .90, mist: .01, tint: [.42, .10, .015] },
  aurora: { ms: 2500, full: .66, mist: 1, tint: [.04, .08, .30] },
  jelly: { ms: 2500, full: .80, mist: 1, tint: [0, .22, .42] },
  storm: { ms: 2400, full: .80, mist: 1, tint: [.03, .08, .18] },
  hills: { ms: 2500, full: .80, mist: .01, tint: [.10, .05, .16] },
} as const;

export const soft = (a: number, b: number, x: number) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
/** The page on its way into the black hole: it turns, gets small and leans back into the plane of the ring. Angles in radians.
    The shader gets the same four numbers, so its edge lies on the page. */
export const pull = (at: number) => ({ turn: -4.6 * at ** 2.2, size: 1 - .90 * soft(.04, 1, at) ** 1.1, lean: 1.22 * soft(.08, .86, at), roll: -.30 * soft(.05, .8, at) });
/** How far the eye is from the page, in heights of the window. */
export const EYE = 1.25;
/** The same as a CSS transform round the middle of the window. */
export const pulled = (at: number) => { const { turn, size, lean, roll } = pull(at); return `perspective(${EYE * 100}vh) rotateZ(${roll}rad) rotateX(${lean}rad) rotateZ(${turn}rad) scale(${size})`; };

/** For every scene. A cell gives its colour, its sign and how much is gone under it, in ten steps with a grain. */
export const COMING = (signs: number) => `
uniform float come, over; // come: 0 the page alone, 1 the scene alone. over: 1 when the scene before it lies under it, in the same picture
float cover = 1.;
void give(vec3 color, float nr) {
  float grain = hash(floor(gl_FragCoord.xy) + 71.);
  if (over > .5) { if (cover <= grain * .97 + .02) discard; cover = 1.; } // the cell of the scene before stays
  gl_FragColor = vec4(color, (nr + ${signs}. * min(9., floor(clamp(cover, 0., 1.) * 9. + grain * .99))) / 255.);
}
`;

/** Waves: the first one starts beyond the sea, runs over the whole page, and goes back to where the scene has it. */
export const FIRST_WAVE = `
float lift(float reach) { return mix(mix(-reach - .40, reach + .13, 1. - pow(1. - min(come / ${ENTER.waves.full}, 1.), 1.15)), 0., smoothstep(.56, 1., come)); }
`;

export const HOLE_IN = `
uniform vec4 page; // turn, size, lean, roll of the page
float zoom, rim;
void enter() {
  // From the screen back to the place on the page, as in pulled().
  vec2 w = rot(-page.w) * ((p - .5 * vec2(shape, 1.))); float y = w.y * ${EYE} / max(${EYE} * cos(page.z) + w.y * sin(page.z), .02);
  vec2 on = vec2(w.x * (${EYE} - y * sin(page.z)) / ${EYE}, y), q = rot(-page.x) * on / page.y;
  float r = length(on), a = atan(on.y, on.x), k = come, far = log(r + .04);
  float arm = .5 + .5 * sin(2. * a - 5.5 * far + k * 15.), torn = fbm(vec2(a * 1.6 - far * 3. + k * 7., far * 4. + k * 5.));
  float open_ = mix(1.55, .28, smoothstep(.0, .90, k)); // how far out the page still lives
  rim = max(r + (arm * .42 + torn * .30) * smoothstep(0., .3, k) * (1. - .5 * k) - open_, (max(abs(q.x) - .5 * shape, abs(q.y) - .5) + mix(-.10, .02 + .16 * torn, smoothstep(0., .22, k))) * page.y);
  zoom = max(.02, pow(smoothstep(0., 1., k), 1.15));
  c /= zoom; float middle = length(c);
  cover = max(smoothstep(-.05, .03, rim), 1. - smoothstep(.27, .33, middle));
  if (come >= ${ENTER.hole.full}) cover = 1.;
  if (cover <= 0. && middle < .95) cover = .001;
}
void arrive() {
  float k = come, near = 1. - smoothstep(.9, 1., k);
  cover = max(cover, smoothstep(.16, .55, light)); dust *= cover; if (cover < .3) light = 0.;
  if (rim > -.06) { // what the hole tears out of the page runs round it as warm signs
    float r = length(c * zoom), a = atan(c.y, c.x), far = log(r + .03);
    float run = fbm(vec2(a * 2.2 + far * 5. + k * 12., far * 2.5 + k * 9.));
    light = max(light, smoothstep(.24, .36, length(c)) * exp(-abs(rim) * 9.) * smoothstep(.34, .72, run) * 1.5 * near * smoothstep(0., .15, k));
  }
}
`;

export const LAVA_IN = `
float deep;
void enter() {
  float up = min(come / ${ENTER.lava.full}, 1.), rise = mix(1.32, -.42, mix(up, smoothstep(0., 1., up), .6));
  deep = p.y - rise - (fbm(vec2(p.x * 2.3, 4. + come)) - .47) * .55 - (noise(vec2(p.x * 11., come * 5.)) - .5) * .07 - .05 * abs(sin(p.x * 17. + 5. * noise(vec2(p.x * 3., 2.))));
  cover = deep > 0. ? 1. : max(.001, exp(deep * 15.) * (.64 + .32 * g.x));
  if (come >= ${ENTER.lava.full}) cover = 1.;
}
void arrive() {
  float left = 1. - smoothstep(.72, 1., come);
  if (deep > 0.) { // still white hot at the edge, then a skin comes over it
    float hot = .80 * exp(-deep * 6.) * (.25 + 1.3 * fbm(p * vec2(13., 9.) + vec2(0., come * 7.))) + exp(-deep * 50.);
    light = max(light, hot * left) + .35 * light * exp(-deep * 2.5) * left;
  } else { // sparks fly up before it
    float at = id.y + floor(come * (60. + 50. * hash(vec2(id.x, 6.)))), spark = hash(vec2(id.x, mod(at, 911.)));
    dust = light = 0.; if (spark > .955 - deep * .16 && deep > -.42) { light = .62; first = 3. + 3. * g.x; many = 2.; dark = plain = vec3(1., .30, .03); top = vec3(1., .52, .10); }
  }
}
`;

export const AURORA_IN = `
void enter() {
  float night = mix(-.80, 1.12, smoothstep(0., 1., come / ${ENTER.aurora.full}));
  cover = smoothstep(0., .55, night + .5 - p.y + (fbm(vec2(p.x * 2.2, p.y * 1.5 + 6.)) - .47) * .5);
  if (come >= ${ENTER.aurora.full}) cover = 1.;
  fall = .95 * pow(1. - clamp((come - .24) / .76, 0., 1.), 2.4);
}
void arrive() { float night = smoothstep(.55, .98, cover); light *= night; dust *= night; }
`;

export const JELLY_IN = `
float under;
void enter() {
  float top_ = mix(1.14, -.30, smoothstep(0., 1., come / ${ENTER.jelly.full} * .96 + .02)), still = 1. - smoothstep(.6, .9, come);
  under = p.y - top_ - (.028 * sin(p.x * 6.5 + come * 17.) + .013 * sin(p.x * 17. - come * 27.) + (fbm(vec2(p.x * 3. + come * 2., 3.)) - .47) * .08) * still;
  cover = under < 0. ? 0. : clamp(.56 + under * .75 + smoothstep(.35, .78, come) * .7, 0., 1.);
  if (come >= ${ENTER.jelly.full}) cover = 1.;
  rise = 1.35 * pow(1. - smoothstep(.12, 1., come), 1.25); // the jellyfish are still so far below their place
}
void arrive() {
  float left = 1. - smoothstep(.66, .98, come), n = 0., mine = 0.; if (left <= 0. || under < 0.) return;
  dust *= smoothstep(.6, 1., cover);
  // Large bubbles are rings of signs, small ones a sign each. They run up faster than the water.
  vec2 at = vec2(p.x + .012 * sin(p.y * 16. + come * 24.), p.y + come * 2.3) / .21, f = fract(at) - .5; float h = hash(floor(at) + 5.), big = .012 + .034 * fract(h * 57.);
  if (h > .52) mine = 1.05 * exp(-pow((length((f - (vec2(fract(h * 91.), fract(h * 23.)) - .5) * .5) * .21) - big) / .0062, 2.));
  float small = hash(vec2(id.x, mod(id.y + floor(come * (110. + 90. * hash(vec2(id.x, 8.)))), 911.)));
  if (small > .978) { mine = .8; n = 1.; }
  mine *= smoothstep(.012, .05, under);
  float face = exp(-pow((under - .008) / .008, 2.)); if (face > mine) { mine = face; n = 2.; }
  mine *= left; if (mine <= light || mine < .2) return;
  light = mine; dark = vec3(.04, .30, .52); plain = vec3(.30, .78, .95); top = vec3(.92, 1., 1.);
  if (n == 1.) { first = 16.; many = 2.5; } 
}
`;

export const STORM_IN = `
float drop_;
void enter() {
  float k = come / ${ENTER.storm.full}, dusk = fbm(vec2(p.x * 2.4 + 7., p.y * 3.)) - .47;
  cover = max(clamp(1.15 * smoothstep(.12, 1., k + dusk * .5), 0., 1.), smoothstep(0., .30, mix(-.42, 1.1, smoothstep(.10, 1., k)) - p.y + dusk * .9)); // dusk everywhere, and clouds from above
  // A shower of quick drops, seven signs long, the lowest one bright. The rain of the scene goes on when it is over.
  float at = id.y - floor(come * (150. + 90. * hash(vec2(id.x, 2.)))), n = floor(at / 7.), h = hash(vec2(id.x, mod(n, 911.) + 3.)); drop_ = 0.;
  if (h > 1. - .26 * smoothstep(0., .30, come) * (1. - smoothstep(.66, 1., come)) && p.y < come * 4.5 - .9 * fract(h * 77.)) { drop_ = (at - n * 7. + 1.) / 7.; cover = max(cover, .10 + .52 * drop_); }
  if (come >= ${ENTER.storm.full}) cover = 1.;
}
void arrive() {
  light *= smoothstep(.45, 1., cover) * smoothstep(.2, .85, come); dust *= smoothstep(.6, 1., cover);
  if (drop_ > 0. && light < .7) { light = .30 + .55 * drop_; first = drop_ < .3 ? 1. : drop_ < .8 ? 3. : 14.; many = 1.; dark = vec3(.20, .42, .68); plain = vec3(.44, .72, .96); top = vec3(.90, .96, 1.); }
}
`;

export const HILLS_IN = `
float night; // how far below the edge of the night this cell is
float rise(float i, float y, float x) { // the hills stand up one behind the other, the nearest first, a little too high and back
  float t = clamp((come - .02 - .030 * i) / .44, 0., 1.), u = t - 1., up = 1. + 2.3 * u * u * u + 1.3 * u * u;
  return mix(-tall - .42, y, up) + (1. - up) * x * (mod(i, 2.) < .5 ? .55 : -.55);
}
void enter() {
  night = mix(-tall - .30, tall + .24, smoothstep(.16, .96, come / ${ENTER.hills.full})) + (fbm(vec2(p.x * 2.2 + 3., come * 1.5)) - .47) * .34 + (noise(vec2(p.x * 26., 5.)) - .5) * .035 - c.y;
  lower = 1.1 * tall * pow(1. - smoothstep(.50, .97, come), 1.6);
  cover = c.y < come * 9. - tall - .4 ? .001 : 0.;
  if (come >= ${ENTER.hills.full}) { cover = 1.; night = 9.; }
}
void arrive() {
  if (hit || night > 0.) { cover = 1.; if (hit) return; light = max(light, exp(-pow(night / .016, 2.)) * (.7 + .5 * g.y)); if (night < .05) dark = plain = vec3(.80, .70, .84), top = vec3(1., .95, .88), first = 12., many = 11.; }
  else { light = dust = 0.; cover = .42 * exp(night / .028); } // the last sheet is the night itself, and it throws a shadow on the page
}
`;
