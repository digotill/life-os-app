// How each scene of the idle screen lets the page through again, from the point that was pressed.
// The scene itself is not counted any more: its last picture is taken as it is, whatever it was in the middle of, and its signs are only moved
// and let go. So nothing jumps at the press, and a picture costs little. One number runs from 0, that picture, to 1, the page alone.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { soft } from "./enter.ts";

/** How long it runs at Quick and at Normal. At Calm a third longer. */
export const LEAVE = { waves: 620, hole: 660, lava: 680, aurora: 640, jelly: 680, storm: 620, hills: 660 } as const;

/** How far the page is still in the black hole when it was pressed on the way in at `come`: it is back in its place at half of the way. */
export const unpull = (come: number, gone: number) => come * (1 - soft(0, .5, gone));

/** For every scene. `leave` says which sign comes to a cell, how much of the dark is left there, and may put a sign of its own on it. */
export const LEAVING = (signs: number) => `
uniform sampler2D was;
uniform vec2 at; // the point that was pressed, as p
uniform float gone, solid; // solid: 1 when nothing of the page showed, also where no sign was drawn yet
vec2 id, p, o, step_, shift = vec2(0.); vec4 g; // o: from the pressed point, in heights of the window. shift: in heights, where the sign of a cell comes from
float k, far, left = 1.; // k: gone, fast at the start. far: from the pressed point to the farthest corner
vec3 ink = vec3(1.), color = vec3(0.); float light = 0., first = 12., many = 11.; // ink: on the sign that comes. With light a sign of its own stands there, as in a scene
vec4 pick(vec2 cell) { vec2 on = step(0., cell) * step(cell, grid - 1.); return on.x * on.y * texture2D(was, vec2((cell.x + .5) / grid.x, 1. - (cell.y + .5) / grid.y)); } // nothing beyond the edge
float black(vec4 it) { return floor(floor(it.a * 255. + .5) / ${signs}. + .001); }
void own(float bright, vec3 dark, vec3 top) { if (bright > light) { light = bright; color = mix(dark, top, smoothstep(.45, 1., bright + (g.z - .5) * .4)); } }
void leave();
void main() {
  id = vec2(gl_FragCoord.x, grid.y - gl_FragCoord.y); step_ = vec2(shape / grid.x, 1. / grid.y); p = id * step_; id = floor(id); g = chance(id);
  o = p - at; far = length(max(at, vec2(shape, 1.) - at)); k = 1. - pow(1. - gone, 1.3);
  leave();
  vec4 here = pick(id); float was_ = max(solid, black(here) / 9.); if (was_ <= 0.) light = 0.; // where the page was open already there is no edge
  vec4 it = pick(id + floor(shift / step_ + .5));
  float nr = floor(it.a * 255. + .5) - ${signs}. * black(it); vec3 seen = it.rgb * ink;
  if (light > .3) { nr = first + floor(clamp(light * .7 + (g.y - .5) * .6, 0., .99) * many); seen = color * clamp(.35 + .65 * light, 0., 1.); }
  cover = was_ * clamp(left, 0., 1.);
  if (gone >= 1.) { cover = nr = 0.; seen = vec3(0.); }
  if (nr < .5) seen = vec3(0.);
  give(seen, nr);
}
`;

/** Waves: the water parts along the line of the beach. The sea draws back with foam at its edge and takes the signs with it, the last thin wave runs out over the sand. */
const WAVES = `
void leave() {
  vec2 n = normalize(vec2(.62, .78)); float d = dot(o, n), s = dot(o, vec2(-n.y, n.x)), sea = step(d, 0.), seed = sea * 9., ends = max(dot(at, n), dot(vec2(shape, 1.) - at, n));
  float rag = ((fbm(vec2(s * 2.6 + seed, seed + 2.)) - .47) * .42 + (fbm(vec2(s * 11. + seed, 5. + k * 2.)) - .47) * .13) * smoothstep(0., .25, k) * (1. - .8 * smoothstep(.6, 1., k));
  float open_ = k * (ends + .10) - (.62 - .22 * sea) * abs(s) * (1. - k) + rag, e = abs(d) - open_, end = 1. - smoothstep(.82, 1., gone);
  left = step(0., e);
  shift = n * (sea * 2. - 1.) * max(open_, 0.) * .55 * exp(-max(e, 0.) * 2.6);
  float net = 1. - abs(2. * noise(vec2(s * 13. + seed, e * 11. + k * 3.)) - 1.), moves = smoothstep(0., .06, k) * end;
  if (e > 0.) own((exp(-e / (.018 + .03 * sea)) * (.55 + .7 * g.y) + exp(-e / (.05 + .11 * sea)) * pow(net, 4.) * .9) * moves, vec3(.16, .66, .64), vec3(.96, .99, .98));
  else { shift = vec2(0.); ink = vec3(0.); if (g.x < .30 * exp(e * 9.) * end) { own(.42 + .4 * g.y, vec3(.06, .42, .50), vec3(.10, .56, .62)); first = 8.; many = 7.; } } // drops that stay behind for a moment
}
`;

/** Black hole: all of it winds into the pressed point and closes there. */
const HOLE = `
void leave() {
  float r = length(o), a = atan(o.y, o.x), size = 1. - k, log_ = log(r + .03), moves = smoothstep(0., .30, k);
  float arm = .5 + .5 * sin(2. * a + 5. * log_ + k * 9.), torn = fbm(vec2(cos(a), sin(a)) * 2.2 + vec2(log_ * 2.4 + k * 5., k * 3.));
  float edge = (far * 1.12 * size + .02) * (1. - (arm * .46 + torn * .34) * moves) - r;
  left = smoothstep(-.012, .05, edge) * (1. - smoothstep(.93, 1., gone));
  float turn = 2.6 * k * (1. - smoothstep(0., far, r) * .6), s = sin(turn), c = cos(turn); vec2 from = mat2(c, -s, s, c) * o / max(size, .04);
  shift = from - o; if (edge < 0.) ink = vec3(0.);
  float run = fbm(vec2(a * 2.2 - log_ * 5. - k * 9., log_ * 2.5 + k * 8.)), near = exp(-abs(edge) / (.03 + .10 * size));
  own(near * smoothstep(.30, .66, run + .18 * (1. - size)) * 1.35 * moves * (1. - smoothstep(.95, 1., gone)), vec3(.80, .24, .05), vec3(1., .93, .78));
}
`;

/** Lava: it goes dark from the pressed point on, cracks into flakes, and they fall and crumble. */
const LAVA = `
float later(vec2 seed, vec2 nr) { return clamp((gone * 1.45 + .10 * smoothstep(0., .04, gone) - .78 * length(seed / 8.5 - at) / far - .22 * hash(nr + 19.)) / .55, 0., 1.); } // how far a flake is on its way
vec4 flake(vec2 q) { // which one, how far it is, and how far in from its edge
  vec2 n = floor(q * 8.5), f = q * 8.5 - n, nr = n, seed = n; float a = 9., b = 9.;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 c = vec2(float(x), float(y)), h = c + .5 + .42 * sin(6.28 * vec2(hash(n + c), hash(n + c + 71.))); float d = length(h - f);
    if (d < a) { b = a; a = d; nr = n + c; seed = n + h; } else if (d < b) b = d;
  }
  return vec4(nr, later(seed, nr), b - a);
}
vec2 fell(vec4 it) { return vec2((hash(it.xy + 5.) - .5) * .10 * it.z, .62 * it.z * it.z); }
void leave() {
  vec4 it = flake(p); float cool = smoothstep(0., .16, k * far * 2.6 - length(o) + .10 * (g.x - .5)) * smoothstep(0., .10, k), crack = it.w, begun = it.z;
  for (int i = 0; i < 3; i++) it = flake(p - fell(it));
  vec2 from = fell(it); vec4 there = flake(p - from); bool same = distance(there.xy, it.xy) < .1; // a piece really lies here
  float in_ = there.w - .06 * smoothstep(0., .1, there.z) - .28 * there.z - .97 * there.z * there.z - (g.x - .5) * .55 * there.z;
  left = same && in_ > 0. ? 1. : 0.; shift = -from;
  if (left < .5) ink = vec3(0.); else ink = mix(vec3(1.), vec3(.46, .24, .19) * (1. - .45 * there.z), cool);
  if (left > .5) { own(exp(-in_ * 9.) * smoothstep(.0, .08, k) * (1. - smoothstep(.25, .85, there.z)) * cool * 1.1, vec3(.74, .13, .03), vec3(1., .52, .12)); }
  else if (begun > .05) { // ash falls out of what is open
    float row = id.y - floor(gone * (50. + 60. * hash(vec2(id.x, 6.)))), h = hash(vec2(id.x, mod(row, 911.)));
    if (h > .90 + .1 * begun) { own(.34 + .3 * g.y, vec3(.42, .20, .15), vec3(.80, .26, .06)); first = 1.; many = 6.; }
  }
}
`;

/** Northern lights: a gust takes the night up from the pressed point, the curtain at its lower edge last. */
const AURORA = `
void leave() {
  float side = abs(o.x) / max(at.x, shape - at.x), ray = noise(vec2(p.x * 23., k * 2.)), bend = fbm(vec2(p.x * 2.6 + 4., k * .8));
  float t = clamp(k * 1.46 - .29 * side - .17 * ray * smoothstep(0., .1, k), 0., 1.);
  float up = pow(t, 1.15) * (at.y + .24) + (bend - .47) * .34 * smoothstep(0., .3, t), over_ = at.y - up - p.y, under = p.y - at.y - t * (1.22 - at.y) - (bend - .47) * .2 * smoothstep(0., .3, t);
  left = mix(1., max(smoothstep(-.02, .05, over_), smoothstep(-.02, .16, under)), smoothstep(0., .09, t));
  shift = vec2(0., (.10 + .75 * ray) * t * t * 1.2 * (at.y + .3)); ink = vec3(1. + .5 * t) * smoothstep(.1, .7, left);
  float high = .05 + .17 * ray, moves = smoothstep(0., .08, t) * (1. - smoothstep(.86, 1., gone)), lit = step(-.012, over_) * (exp(-max(over_, 0.) / .025) * .8 + exp(-max(over_, 0.) / high) * (.25 + .85 * smoothstep(.25, .75, ray)));
  float violet = smoothstep(.05, .26, over_);
  if (over_ > -.012) own(lit * moves, mix(vec3(.06, .56, .36), vec3(.36, .18, .66), violet), mix(vec3(.50, 1., .74), vec3(.70, .52, 1.), violet));
}
`;

/** Jellyfish: a bubble of air opens at the pressed point and everything that swims shoots away from it, then the water sinks. */
const JELLY = `
void leave() {
  float r = length(o), a = atan(o.y, o.x), moves = smoothstep(0., .10, k), calm = 1. - smoothstep(.7, 1., k);
  float level = mix(-.16, 1.22, pow(k, 1.35)), dip = max(at.y + .06 - level, 0.) * smoothstep(.06, .46, k) * exp(-pow(o.x / (.13 + .34 * k), 2.));
  float top_ = level + dip + (.020 * sin(p.x * 9. + k * 11.) + .010 * sin(p.x * 23. - k * 19.) + (fbm(vec2(p.x * 3. + k * 2., 3.)) - .47) * .10) * calm * moves;
  vec2 b = o + vec2(0., .10 * k); float round_ = length(b * vec2(1., 1.12)) - .34 * pow(k, .6) * (1. + .10 * sin(3. * a + k * 9.) + .06 * sin(5. * a - k * 12.)) * smoothstep(0., .03, k);
  float wet = min(p.y - top_, round_);
  left = wet < 0. ? 0. : mix(1., clamp(.50 + wet * 1.0 - .28 * k, 0., 1.), moves);
  vec2 dir = o / max(r, .001); shift = -dir * .62 * k * exp(-r * .9) - vec2(0., .30 * k * k);
  if (wet < 0.) ink = vec3(0.); else ink = vec3(1. - .5 * smoothstep(.6, 1., k));
  float skin = exp(-pow((wet - .010) / .011, 2.)) * moves * calm; if (skin > .3) { own(skin * (.6 + .5 * g.y), vec3(.16, .62, .86), vec3(.92, 1., 1.)); }
  float bub = hash(vec2(id.x, mod(id.y + floor(gone * (70. + 60. * hash(vec2(id.x, 8.)))), 911.)));
  if (wet > .03 && bub > .982 && light < .3) { own(.75 * calm * moves, vec3(.20, .66, .90), vec3(.80, .96, 1.)); first = 7.; many = 1.; }
}
`;

/** Storm: the clouds tear open and drift to both sides, and the last of the rain falls through. */
const STORM = `
void leave() {
  float way = o.x / (abs(o.x) + .12), drift = way * .42 * k * k; vec2 q = vec2(p.x - drift, p.y);
  float big = fbm(vec2(q.x * 1.9 + 3., q.y * 5.2 + 7.)), tear = fbm(vec2(q.x * 6., q.y * 15. + 2.)), wide = length(o * vec2(.62, 1.15)) / (far * .95), near = length(o * vec2(.62, 1.75));
  float v = wide * 1.12 + (big - .47) * 1.35 + (tear - .47) * .42 - .45 * exp(-near * near * 34.), edge = v - mix(-.52, 1.62, pow(gone, .88));
  left = mix(1., smoothstep(-.02, .20, edge), smoothstep(0., .05, k)); shift = vec2(-drift, 0.); ink = vec3(1. - .35 * k) * smoothstep(.05, .5, left);
  float moves = smoothstep(0., .10, k) * (1. - smoothstep(.66, .92, gone));
  own(exp(-pow((edge - .07) / .055, 2.)) * smoothstep(.36, .62, tear) * 1.15 * moves, vec3(.30, .50, .74), vec3(.95, .95, 1.)); // light behind the torn edge
  float row = id.y - floor(gone * (90. + 60. * hash(vec2(id.x, 2.)))), n = floor(row / 6.), at_ = (row - n * 6. + 1.) / 6.;
  if (left < .5 && light < .3 && hash(vec2(id.x, mod(n, 911.) + 3.)) > .965) { light = (.32 + .4 * at_) * moves; color = vec3(.24, .46, .72); first = at_ < .4 ? 1. : at_ < .9 ? 3. : 14.; many = 1.; }
}
`;

/** Paper hills: the picture tears into sheets, and they slide apart into the wings to both sides, as in a paper theatre. The one that was pressed goes first. */
const HILLS = `
const float SHEETS = 8.;
float cut(float n, float x) { return n < .5 ? -9. : n > SHEETS - .5 ? 9. : (n + (noise(vec2(x * 3.1 + n * 5., n)) - .5) * .85 + (noise(vec2(x * 34., n)) - .5) * .10) / SHEETS; }
void leave() {
  float mine = floor(at.y * SHEETS), run = mix(k, gone, .6), in_ = -9.;
  left = 0.; ink = vec3(0.);
  for (int i = 0; i < 16; i++) { // the lower sheets lie in front, each has a left and a right half
    float n = SHEETS - 1. - floor(float(i) * .5), way = mod(float(i), 2.) < .5 ? -1. : 1., t = clamp(run * 1.36 - .36 * abs(n - mine) / (SHEETS - 1.) + .02 * hash(vec2(n, way)) * run, 0., 1.);
    float go = t * (.30 + .70 * t) * ((way < 0. ? at.x : shape - at.x) + .16); vec2 q = p - vec2(way * go, (hash(vec2(n, way + 4.)) - .35) * .10 * go);
    q.y -= way * (hash(vec2(n, 9.)) - .5) * .16 * t * (q.x - at.x);
    float row = q.y * SHEETS - n; if (row < -.7 || row > 1.7 || (q.x - at.x) * way < -.09 || q.x < -.02 && way < 0. || q.x > shape + .02 && way > 0.) continue; // too far away to be here, or to throw a shadow here
    float tear = (q.x - at.x - (noise(vec2(q.y * 16., n)) - .5) * .09 * min(1., t * 9.) - (noise(vec2(q.y * 60., n)) - .5) * .02) * way, high = q.y - cut(n, q.x), low = cut(n + 1., q.x) - q.y;
    float edge = min(tear, min(high, low)); if (n > SHEETS - 1.5) edge = min(tear, high);
    if (edge < 0.) { in_ = max(in_, edge); continue; }
    left = 1.; ink = vec3(1.); shift = q - p; float moves = smoothstep(0., .10, t);
    own(max(exp(-pow(tear / .011, 2.)) * 1.1, exp(-pow(high / .007, 2.)) * .95) * moves * (.75 + .5 * g.y), vec3(.66, .54, .74), vec3(1., .96, .90));
    ink = vec3(1. - .55 * exp(-low / .03) * moves); break;
  }
  if (left < .5) left = .5 * exp(in_ / .018) * (1. - smoothstep(.75, .95, gone)); // the shadow of a sheet on the page
}
`;

export const LEAVES = { waves: WAVES, hole: HOLE, lava: LAVA, aurora: AURORA, jelly: JELLY, storm: STORM, hills: HILLS };
