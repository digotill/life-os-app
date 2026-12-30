// The pictures of the idle screen: waves on a beach, a black hole, lava, northern lights, jellyfish, a storm and paper hills at night, all made of small signs. Two steps on the graphics card: the points, then the screen.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { LAST, rounds } from "./idle-logic.ts";
// @ts-expect-error the same
import { AURORA_IN, COMING, ENTER, FIRST_WAVE, HILLS_IN, HOLE_IN, JELLY_IN, LAVA_IN, STORM_IN, pull, pulled } from "./enter.ts";
// @ts-expect-error the same
import { LEAVE, LEAVES, LEAVING, unpull } from "./leave.ts";
// @ts-expect-error the same
import { windowSize } from "../shell/half-place.ts";

// 0 to 7 sand, 8 to 14 sea, 12 to 22 foam: the last sea signs are the first foam signs. The other scenes pick from the same row.
const SIGNS = " .,:'*+o" + "-=~:+xi" + "*oO0x8%#@";

/** Step 1, what every scene starts with. Its time goes from 0 to LAST at most and a second more: larger numbers have no room for a small step. */
const BASE = `
precision highp float;
uniform vec2 grid;
uniform float time, shape;

// Large numbers have no room for a fraction: without the first line the noise stands still after some minutes.
float hash(vec2 p) { p -= 2048. * floor(p / 2048. + .5); p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
// Noise for each sign: xyz stay, w changes a few times a second, each sign at its own moment.
vec4 chance(vec2 id) { float a = hash(id + 3.); return vec4(a, hash(id * 1.7 + 41.), hash(id * 2.3 + 87.), hash(id + 11. * floor(time * 1.6 + a * 9.))); }
float fbm(vec2 p) { float a = .5, s = 0.; for (int i = 0; i < 4; i++) { s += a * noise(p); p = mat2(1.6, 1.2, -1.2, 1.6) * p; a *= .5; } return s; }
${COMING(SIGNS.length)}`;

/** The waves: one point for each sign on the screen. rgb is its colour, a is which sign. */
const WAVES = `${FIRST_WAVE}
float vein(vec2 p) { return 1. - abs(2. * noise(p) - 1.); }

// One wave: it runs up the beach fast and goes back slowly. x is its edge, y how much foam is left, z how far it reaches.
vec3 wave(float along, float t) {
  float turn = floor(t), ph = fract(t), up = smoothstep(0., .42, ph), back = smoothstep(.42, 1., ph);
  float line = (fbm(vec2(along * 1.5 + turn * 7.3, turn * 3.1)) - .47) * .50 + (fbm(vec2(along * 7., time * .10 + turn)) - .47) * .16;
  float top = .06 + .10 * hash(vec2(turn, 4.));
  return vec3(mix(-.55, top, up) - back * .40 + line, smoothstep(.02, .22, ph) * (1. - smoothstep(.62, 1., ph)), top + line);
}

void main() {
  vec2 id = vec2(gl_FragCoord.x, grid.y - gl_FragCoord.y), step_ = vec2(shape / grid.x, 1. / grid.y);
  vec2 p = id * step_; id = floor(id);
  vec4 g = chance(id); float g1 = g.x, g2 = g.y, g3 = g.z, g4 = g.w;
  p += (vec2(g2, g3) - .5) * step_ * vec2(3.4, 2.6);
  vec2 n = normalize(vec2(.62, .78));
  float d = dot(p - vec2(.5 * shape, .46), n), along = dot(p, vec2(-n.y, n.x)), t = time / 15.;
  float ragged = (fbm(vec2(along * 26., time * .22)) - .47) * .075;
  vec3 a = wave(along, t), b = wave(along + 3.7, t + .5); a.x += ragged; b.x += ragged;
  float spread = 0.; if (come < 1.) { b.x += lift(.31 * shape + .39); spread = .55 * (1. - smoothstep(.6, 1., come)); } // the second one is at its highest when the scene begins
  if (come < ${ENTER.waves.full} && d > b.x) cover = 0.;
  bool open_ = come < ${ENTER.waves.full} && d > b.x + .012; // the page is still here
  float edge = come < ${ENTER.waves.full} ? b.x : max(a.x, b.x), wet = max(a.z * step(.42, fract(t)) * (1. - smoothstep(.6, 1., fract(t))), b.z * step(.42, fract(t + .5)) * (1. - smoothstep(.6, 1., fract(t + .5))));

  // Sand: each dot has its own light, and yellow grains lie in patches.
  float dry = 1. - smoothstep(.20, .86, d + (fbm(p * 3.) - .5) * .4), patch_ = fbm(p * 4.5 + 20.);
  float light = (.12 + 1.10 * g2 * g2 * g2 + .46 * patch_) * dry, nr = g3 < .62 ? 1. : g3 < .80 ? 3. : g3 < .92 ? 2. : 4.;
  vec3 color = mix(vec3(.72, .42, .14), vec3(.86, .66, .26), patch_ * 1.3 - .2 + (g1 - .5) * .5);
  if (g1 > 1.06 - patch_ * .30) {
    nr = g2 < .45 ? 6. : g2 < .8 ? 5. : 7.;
    light = (.62 + .38 * sin(time * (.3 + g3) + g2 * 40.)) * dry; color = vec3(1., .84, .38);
  }
  if (d < wet) light *= .55; else if (come < 1.) light *= mix(.55, 1., smoothstep(.72, 1., come)); // the first wave leaves all of it wet
  // Drops just in front of the wave.
  if (d - edge < .075 && g4 > .80 + (d - edge) * 2.4) { nr = 8. + floor(g3 * 5.); light = .30 + .45 * g2; color = vec3(.62, .80, .86); if (cover < 1.) { cover = .001; light = .9; color = vec3(.08, .46, .54); } }

  // Sea: nearly black, broken lines of blue that come towards the beach.
  if (d < edge) {
    float swell = fbm(vec2(along * 4.2 + 5., d * 15. - time * .24)), wide = fbm(vec2(along * 1.4, d * 4. - time * .08) + 30.), near = smoothstep(-1.2, -.05, d - edge);
    light = smoothstep(.42, .80, swell * .75 + wide * .32 + (g4 - .5) * .20) * (.45 + .55 * near) + (.08 + .16 * g2 * g2) * near;
    nr = 8. + floor(clamp(light * .9 + (g4 - .5) * .42, 0., .99) * 7.);
    color = mix(vec3(.10, .34, .58), vec3(.18, .74, .70), clamp(light * 1.2 + (g3 - .5) * .5, 0., 1.));
    light *= .55 + .75 * g2;
  }

  // Foam: a broken lip, a net behind it, and a cloud of teal signs with holes in it.
  float foam = 0., cloud = 0.;
  if (!open_) for (int i = 0; i < 2; i++) {
    vec3 w = i == 0 ? a : b; float q = w.x - d, seed = float(i) * 17.;
    float far = i == 0 ? .42 : .42 + spread; if (q > -.012 && q < far) {
      vec2 on = vec2(along * 8. + seed, q * 9.), bend = vec2(fbm(on * .8 + time * .03), fbm(on * .8 + 7. - time * .02)) * 2.8;
      float rest = 1. - q / far, net = max(pow(vein(on + bend), 6.), .85 * pow(vein(on * 2.1 + bend * 1.3 + 4.), 8.));
      float lip = exp(-pow(q / (.010 + .055 * fbm(vec2(along * 13. + seed, time * .12))), 2.)) * (.45 + .85 * fbm(vec2(along * 22. + seed, time * .2 + q * 30.)));
      foam = max(foam, max(lip, min(1., net * 1.4) * rest) * w.y);
      cloud = max(cloud, smoothstep(.30, .68, fbm(on * 1.5 + bend * .6 + 13.)) * rest * rest * rest * w.y);
    }
  }
  float seen = max(foam, cloud * .62) + (g4 - .5) * .34 + (g1 - .5) * .26;
  if (seen > .30) {
    float white = smoothstep(.50, .78, foam + (g3 - .5) * .50);
    nr = 12. + floor(clamp(seen * .62 + (g2 - .5) * .75 + white * .18, 0., .99) * 11.);
    color = mix(mix(vec3(.12, .58, .58), vec3(.28, .88, .78), g3), vec3(.96, .99, .98), white);
    light = mix(.34 + .50 * seen * (.5 + g2 * .8), .80 + .20 * g2, white); cover = 1.;
  }
  if (cover <= 0.) nr = light = 0.;
  give(color * clamp(light, 0., 1.), nr);
}
`;

/** The other six. `look` gives a brightness and its colours for each cell, and this makes a sign of it with the noise of the waves: broken like the foam, or fine like the sand. */
const ROUGH = `
vec2 id, p, c, step_; vec4 g; float tall; // p: 0..shape and 0..1 down. c: from the middle, y up, fits upright phones. tall: half height in c.
float light, dust, first, many; vec3 dark, plain, top, ground; // light: dense signs, many of them from the first, dark to plain and top where it is brightest. dust: dots of ground under them.
mat2 rot(float a) { float s = sin(a), c = cos(a); return mat2(c, s, -s, c); }
void stars(float share) {
  if (g.x < 1. - share) return;
  float big = fract(g.x * 331.); dust = (.30 + 1.1 * big * big * big) * (.8 + .2 * sin(time * (.4 + g.z) + g.y * 40.)); ground = mix(vec3(.66, .78, 1.), vec3(1., .88, .70), g.z);
}
void look(); void enter(); void arrive();
void main() {
  id = vec2(gl_FragCoord.x, grid.y - gl_FragCoord.y); step_ = vec2(shape / grid.x, 1. / grid.y); p = id * step_; id = floor(id); g = chance(id);
  p += (g.yz - .5) * step_ * vec2(2.4, 1.8);
  float fit = min(1., shape * .95); tall = .5 / fit; c = (p - vec2(.5 * shape, .5)) * vec2(1, -1) / fit;
  light = dust = 0.; first = 12.; many = 11.;
  if (come < 1.) { enter(); if (cover <= 0. || come <= 0.) { cover = 0.; give(vec3(0.), 0.); return; } } // a cell where the page still is costs nearly nothing
  look();
  if (come < 1.) arrive();
  vec3 color = ground; float nr = g.z < .62 ? 1. : g.z < .80 ? 3. : g.z < .92 ? 2. : 4., shine = dust * (.12 + 1.10 * g.y * g.y * g.y);
  if (g.x > .97) { nr = g.y < .45 ? 6. : g.y < .8 ? 5. : 7.; shine = dust * (.45 + .4 * g.y); }
  float seen = light + (g.w - .5) * .34 + (g.x - .5) * .26;
  if (light > .02 && seen > .30) {
    float white = smoothstep(.62, .95, light + (g.z - .5) * .50);
    nr = first + floor(clamp(seen * .62 + (g.y - .5) * .75 + white * .18, 0., .99) * many);
    color = mix(mix(dark, plain, clamp(g.z * .6 + seen * .5, 0., 1.)), top, white);
    shine = mix(.24 + .56 * seen * (.5 + g.y * .8), .80 + .20 * g.y, white);
  }
  give(color * clamp(shine, 0., 1.), nr);
}
`;

/** A black hole: the way of the light is really bent, step by step, so the back of the disc shows above it. */
const HOLE = `
float gas(float r, float a, float t) {
  float w = 3.4 * pow(r / 3., -1.5); vec2 on = vec2(cos(a - w * t), sin(a - w * t)) * r;
  return fbm(on * 1.1 + 20.) * .75 + .45 * noise(on * 2.6);
}
void look() {
  vec2 s = rot(-.30) * c; float tilt = .125 + .045 * sin(time * .045);
  vec3 at = 16. * vec3(0., sin(tilt), -cos(tilt)), f = normalize(-at), v = normalize(f * 1.32 + vec3(s.x, 0, 0) + s.y * vec3(0, f.z, -f.y)), h = cross(at, v);
  float h2 = dot(h, h), clear = 1., eaten = 0., turn = time / 24.;
  for (int i = 0; i < 170; i++) {
    float r = length(at);
    if (r < 1.02) { eaten = 1.; break; }
    if (r > 24.) break;
    float dt = clamp(r * .085, .05, .9);
    v += -1.5 * h2 * at / pow(r, 5.) * dt; vec3 to = at + v * dt;
    if (to.y * at.y < 0.) {
      vec3 q = mix(at, to, at.y / (at.y - to.y)); float d = length(q.xz);
      if (d > 2.5 && d < 9.4) {
        float a = atan(q.z, q.x), k = fract(turn), k2 = fract(turn + .5);
        float swirl = mix(gas(d, a, 1. + k * 2.1), gas(d, a + 2., 1. + k2 * 2.1), abs(2. * k - 1.));
        float thick = smoothstep(2.5, 3.1, d) * (1. - smoothstep(4.6, 9.4, d)) * (.10 + 1.75 * smoothstep(.34, .85, swirl));
        vec3 way = vec3(-q.z, 0, q.x) / d;
        light += clear * thick * min(pow(1. / (1. + .34 * sqrt(3. / d) * dot(way, normalize(v))), 3.), 2.2);
        clear *= 1. - clamp(thick * .55, 0., .9);
      }
    }
    at = to;
  }
  light = pow(min(light, 1.4) / 1.4, .8);
  light = max(light, .85 * exp(-pow((sqrt(h2) - 2.72) / .15, 2.)) * clear); // the ring of light around it
  dark = vec3(.62, .15, .03); plain = vec3(1., .52, .14); top = vec3(1., .95, .84);
  if (light < .10 && eaten < .5) stars(.022);
}
`;

/** Lava: a black skin that breaks open. */
const LAVA = `
vec2 plates(vec2 at) {
  vec2 n = floor(at), f = fract(at); float a = 9., b = 9.;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 o = vec2(float(x), float(y)), h = vec2(hash(n + o), hash(n + o + 71.)); h = .5 + .40 * sin(time * .055 * (1. + h) + 6.28 * h);
    float d = length(o + h - f); if (d < a) { b = a; a = d; } else if (d < b) b = d;
  }
  return vec2(a, b - a);
}
void look() {
  vec2 on = p * 2.6 + vec2(time * .022, time * .034), bend = vec2(fbm(on * 1.3 + 3.), fbm(on * 1.3 + 17.)) - .47, a = plates(on + bend * .95);
  float beat = .50 + .85 * fbm(on * .8 + vec2(time * .10, -time * .07)), pool = smoothstep(.60, .74, fbm(on * .75 + 31. + time * .010));
  light = exp(-a.y * 9.) * 1.15 * beat + pool * (1.9 * fbm(on * 5. + bend * 5. - time * .12) - .30);
  dark = vec3(.62, .07, .02); plain = vec3(1., .34, .05); top = vec3(1., .90, .55);
  float crust = fbm(on * 4. + bend * 3.); dust = smoothstep(.30, .70, crust) * .8 + .35 * exp(-a.y * 3.); ground = mix(vec3(.34, .22, .20), vec3(.80, .16, .05), exp(-a.y * 3.));
}
`;

/** Northern lights over a still lake. */
const AURORA = `
float fall = 0.; // how far above its place a curtain still hangs
// x: how bright. y: how high above the lower edge of the curtain.
vec2 sky(vec2 at) {
  float sum = 0., high = 0.; at.y += fall * (.75 + .6 * noise(vec2(at.x * 2.4, 3.)));
  for (int i = 0; i < 2; i++) {
    float k = float(i), x = at.x * (1. + .3 * k) + k * 5.3, bend = fbm(vec2(x * 1.3 + time * .030, k * 9. + time * .02)) - .47;
    float up = .54 - .20 * k + bend * .50 + .05 * sin(x * 3.1 + time * .10 + k) - at.y, ray = smoothstep(.22, .78, noise(vec2(x * 19. + bend * 12., time * .20 + k * 4.))), high_ = .07 + .20 * noise(vec2(x * 5. + 9., time * .07 + k));
    float where_ = .34 + .66 * smoothstep(.32, .54, fbm(vec2(x * 1.1 - time * .03, 40. + k * 7. + time * .012)));
    float on = smoothstep(-.012, .008, up) * (exp(-max(up, 0.) / .03) * .50 + exp(-max(up, 0.) / high_) * (.10 + .95 * ray)) * where_ * (1. - .30 * k);
    sum += on; high += on * up;
  }
  return vec2(sum, high / max(sum, .001));
}
void paint(vec2 s) {
  float up = smoothstep(.07, .24, s.y); light = min(s.x * 1.05, 1.);
  dark = mix(vec3(.04, .46, .30), vec3(.32, .16, .62), up); plain = mix(vec3(.22, 1., .56), vec3(.60, .36, .95), up); top = vec3(.88, 1., .92);
}
void look() {
  float far = .77, hill = far - .035 - .17 * pow(fbm(vec2(p.x * 1.9 + 3., 2.)), 1.4) - .03 * noise(vec2(p.x * 11., 1.));
  if (p.y < hill) { paint(sky(vec2(mix((id.x + .5) * step_.x, p.x, .4), p.y))); if (light < .15) stars(.02); }
  else if (p.y < far) {
    float snow = fbm(p * vec2(14., 26.)) + (hill + .05 - p.y) * 2.2; dust = .35 + smoothstep(.46, .70, snow); ground = vec3(.30, .52, .54);
    light = .52 * exp(-(p.y - hill) / .018) * smoothstep(.40, .62, snow); dark = vec3(.14, .30, .32); plain = top = vec3(.46, .74, .74); first = 8.; many = 7.;
  } else {
    float deep = (p.y - far) / (1. - far), wave = (fbm(vec2(p.x * 7., p.y * 70. / (1. + deep * 2.) - time * .30)) - .47);
    vec2 back = vec2(p.x + wave * .10 * (.3 + deep), far - (p.y - far) * 1.9 - .02 + wave * .03);
    paint(sky(back)); light *= .45 + .60 * step(-.02, wave); first = 8.; many = 7.; dust = .3; ground = vec3(.16, .40, .40);
  }
}
`;

/** Jellyfish that glow in the deep sea. */
const JELLY = `
float rise = 0.;
void look() {
  for (int i = 0; i < 4; i++) {
    float k = float(i), h1 = hash(vec2(k, 3.)), size = i == 0 ? .24 : .085 + .05 * hash(vec2(k, 8.)), beat = time * (.85 + .5 * h1) + k * 2.;
    float span = tall + size * 4., y = i == 0 ? .19 + .07 * sin(time * .05) : mod(k * .77 + time * (.010 + .014 * h1), 2. * span) - span; y -= rise * (1. + .35 * h1);
    vec2 q = (c - vec2((i == 0 ? .08 : (h1 - .5) * min(1.5, 2. * shape * tall)) + .05 * sin(time * .08 + k * 2.), y + .012 * sin(beat - .8))) / size; q = rot(.22 * sin(time * .11 + k * 1.7) + .10) * q;
    if (abs(q.x) > 2.2 || q.y > 1.4 || q.y < -4.) continue;
    float pulse = sin(beat), w = 1. + .13 * pulse, h = .82 - .10 * pulse, glow = 0., fringe = -.04 + .07 * sin(q.x * 9. + beat), e = length(vec2(q.x / w, q.y / h)), down = -q.y;
    float many_ = i == 0 ? 5. : 3., wide = i == 0 ? .10 : .20;
    if (q.y > fringe) glow = max(exp(-pow((e - .92) / .09, 2.)), .85 * exp(-pow((q.y - fringe) / .07, 2.)) * step(e, 1.)) + step(e, 1.) * (.16 + .30 * pow(abs(cos(atan(q.x / w, q.y + .75) * 5.)), 6.) + .45 * exp(-dot(q - vec2(0., .32), q - vec2(0., .32)) * 12.));
    else for (int j = 0; j < 5; j++) {
      float m = float(j); if (m >= many_) break;
      // Thin arms at the sides, in the middle one broad and frayed.
      float side = m / (many_ - 1.) * 2. - 1., core = step(abs(side), .1), len = (1.9 + 1.5 * hash(vec2(m, k))) * (1. - .2 * core), x = side * .80 * w * (1. - .06 * down) + sin(down * 1.9 - beat * .9 + m * .8) * .11 * down;
      float thick = wide * (1. + core * (1.1 + .5 * sin(down * 9. - beat * 2.)));
      glow = max(glow, smoothstep(thick * 1.25, thick * .5, abs(q.x - x)) * mix(.72, .30 + 1.1 * fbm(vec2(q.x * 5., down * 4. - beat * .4)), core) * (1. - smoothstep(len * .4, len, down)));
    }
    if (glow <= light) continue;
    light = glow; top = vec3(1., .94, .98);
    if (i == 0) { dark = vec3(.60, .14, .42); plain = vec3(1., .46, .74); } else { dark = vec3(.08, .28, .50); plain = vec3(.28, .68, .92); }
  }
  if (light < .1) { // small things that sink slowly
    float speck = hash(mod(vec2(id.x, id.y - floor(time * (.9 + .8 * hash(vec2(id.x, 4.))))), 941.) + 5.);
    dust = speck > .985 ? 1.6 : .22; ground = vec3(.16, .40, .60);
  }
}
`;

/** A storm far out at sea. One flash every 6 seconds and never faster: quick flashes can make people ill. */
const STORM = `
float way(float y, float seed) { return (fbm(vec2(y * 6., seed)) - .47) * .42; }
// A line at least one sign wide, with no gaps where it runs sideways. It starts at x.
float bolt(float x, float seed, float from, float to, float lean) {
  vec2 at = (id + .5) * step_, half_ = .5 * step_; if (at.y < from || at.y > to) return 0.;
  float a = x + way(at.y - half_.y, seed) - way(from, seed) + lean * (at.y - from), b = a + way(at.y + half_.y, seed) - way(at.y - half_.y, seed);
  return step(min(a, b) - 1.2 * half_.x, at.x) * step(at.x, max(a, b) + 1.2 * half_.x);
}
void look() {
  float far = .74, turn = floor(time / 6.), ph = fract(time / 6.) * 6., seed = mod(turn, 97.) * 7.7, bx = shape * (.18 + .64 * hash(vec2(seed, 2.)));
  float flash = smoothstep(0., .10, ph) * exp(-max(ph - .10, 0.) * 2.4); if (come < 1.) { flash = .55 * exp(-pow((come - .80) / .10, 2.)); ph = 3.; } // one soft light on the way in
  float glow = flash * exp(-abs(p.x - bx) * 3.2);
  dark = vec3(.13, .24, .40); plain = vec3(.46, .68, .92); top = vec3(.94, .92, 1.);
  if (p.y < far) {
    vec2 on = vec2(p.x * 2.1 + time * .012, p.y * 4.6); float big = fbm(on + fbm(on * 1.6 + 5. + time * .02) * 1.5), tear = fbm(on * 3. + big * 2.), low = .44 + (fbm(vec2(p.x * 3. + time * .03, 8.)) - .47) * .30, under = 1. - smoothstep(low - .06, low + .03, p.y);
    light = smoothstep(.24, .70, big) * under; light *= (.45 + .95 * tear) * (.92 + .1 * flash) + glow * (1.7 * tear - .35); dust = .6 * under; ground = plain;
    if (ph < 1.) {
      float from = .31, s1 = from + .13 + .06 * hash(vec2(seed, 5.)), s2 = from + .25, x = bx - way(from, seed), b = bolt(bx, seed, from, far, 0.);
      b = max(b, .85 * max(bolt(x + way(s1, seed), seed + 31., s1, s1 + .17, .6), bolt(x + way(s2, seed), seed + 57., s2, s2 + .12, -.8)));
      light = max(light, b * 1.3 * smoothstep(0., .06, ph) * smoothstep(1., .5, ph));
    }
  } else {
    float deep = (p.y - far) / (1. - far), row = 1. / (deep + .07), swell = fbm(vec2(p.x * 3.2 * row * .35 + time * .10, row * 2.4 + time * .55));
    light = smoothstep(.40, .66, swell) * (.60 + .2 * deep + .12 * flash) + .6 * flash * exp(-pow((p.x - bx + (swell - .5) * .30) / (.05 + .10 * deep), 2.)); first = 8.; many = 7.; dust = .3; ground = vec3(.20, .36, .50);
  }
  // Rain: a few drops, each four signs long.
  float at = id.y - floor(time * (13. + 8. * hash(vec2(id.x, 1.)))), n = floor(at / 4.);
  if (light < .3 && p.y > .34 && hash(vec2(id.x, mod(n, 911.))) > .94) { light = .58 + .2 * glow; first = at - n * 4. < 1. ? 1. : at - n * 4. < 3. ? 3. : 14.; many = 1.; }
}
`;

/** A night flight up a valley of paper hills. Each hill is a flat sheet that stands upright, with a torn edge; the sheets stand one behind the other as in a
    paper theatre and come nearer in true perspective. The moon hangs on a thread. */
const HILLS = `
const float GAP = 1.05, SEE = 11., EYES = .66; // between two sheets, how many of them, and how wide the eye sees
float bend(float z) { return 1.1 * sin(z * .23) + .7 * sin(z * .11 + 2.); } // the middle of the valley: the way of the flight
float hill(float n, float x, float d) { // how high the sheet n is at x
  float s = hash(vec2(n, 7.)) * 60., off = abs(x - bend(n * GAP)), top_ = .02 + .42 * noise(vec2(x * .7 + s, n));
  top_ += smoothstep(.4, 3.4, off) * (.20 + .62 * off * noise(vec2(x * .36 + s, n + 9.)));
  top_ += .18 * noise(vec2(x * 2.9 + s, n)) + .07 * noise(vec2(x * 7.3 - s, n)) + .03 * noise(vec2(x * 15., n));
  float at = x * 5. + s, i = floor(at), tree = hash(vec2(i, n + 30.)); // fir trees, where they are near enough to be seen
  if (d < 5. && tree > .74 - .55 * noise(vec2(x * .7, n + 50.))) top_ += (.07 + .20 * fract(tree * 37.)) * max(0., 1. - 2.4 * abs(fract(at) - .5)) * smoothstep(5., 3.4, d);
  return top_ - .7 * smoothstep(1., .2, d); // just before the eye it sinks away
}
bool hit = false; float lower = 0.; // hit: a hill is here and not the sky. lower: how far the moon still has to come down
float rise(float i, float y, float x);
void look() {
  float z = time * .11, up = .94 + .08 * sin(time * .043), mid = bend(z), turn = (bend(z + .5) - bend(z - .5)), low = .10;
  vec2 cell_ = .5 * step_ / min(1., shape * .95), calm = (vec2(.5 * shape, .5) - (id + .5) * step_) * vec2(-1, 1) / min(1., shape * .95), s = rot(.10 * turn) * mix(calm, c, .5); float over_ = 1.;
  if (s.y < .5) for (int i = 0; i < 11; i++) {
    float n = floor(z / GAP) + 1. + float(i), d = n * GAP - z, k = d / (GAP * SEE); if (d < .22) continue;
    float x = mid + (s.x + turn * .55) * d / EYES, y = low + EYES * (hill(n, x, d) * (1. - smoothstep(.86, 1., k)) - up) / d; if (come < 1.) y = rise(float(i), y, s.x); float v = y - s.y;
    if (v < 0.) { over_ = min(over_, -v); continue; }
    float deep = v * d / EYES, fibre = fbm(vec2(x * 5. + n * 3., deep * 13.)), wide = .0085 + .010 * noise(vec2(x * 7., n)) / (.4 + d * .5);
    float lip = exp(-pow(v / wide, 2.)) * (.92 + .45 * noise(vec2(x * 20., n))), body = exp(-v / (.085 + .09 * (1. - k))) * (.42 + .42 * smoothstep(.30, .66, fibre)), shade = smoothstep(.0, .085, over_), tone = .62 + .55 * hash(vec2(n, 3.));
    // The moon lights what is under it, and shadows of clouds go slowly over all of it.
    float moon = exp(-abs(s.x - .24 + turn * .30) * 2.6), air = smoothstep(.30, .62, fbm(vec2(x * .55 - time * .035, n * .6 + time * .05))) * (.55 + .75 * moon) + .22;
    light = max(lip * (.52 + .62 * air) * mix(.7, 1., shade), min(body * tone * (.30 + 1.25 * air), .72) * shade);
    plain = mix(mix(vec3(.30, .50, 1.), vec3(.72, .42, .96), smoothstep(.02, .42, k)), vec3(1., .56, .48), smoothstep(.36, .95, k)); dark = plain * vec3(.50, .46, .66); top = mix(plain, vec3(1., .93, .84), .72 - .35 * k);
    dust = .5 * smoothstep(.36, .62, fibre) * shade * exp(-v * 2.5); ground = plain;
    vec2 q = vec2(x * 1.1, n), home = vec2(floor(q.x), n); float h = hash(home + 3.); // a window with a light
    if (h > .66 && d < 5.) {
      vec2 there = vec2((home.x + .2 + .6 * fract(h * 71.)) / 1.1, .0); there.y = hill(n, there.x, 9.) - .7 * smoothstep(1., .2, d) - .12 - .10 * fract(h * 31.);
      vec2 far = vec2((there.x - mid) * EYES / d - turn * .55, low + EYES * (there.y - up) / d) - s;
      if (abs(far.x) < max(cell_.x, .013 / d) && abs(far.y) < max(cell_.y, .016 / d)) { light = .95 + .15 * sin(time * 2. + h * 90.) ; dark = plain = vec3(1., .66, .20); top = vec3(1., .86, .48); }
    }
    hit = true; break;
  }
  if (!hit) {
    stars(.022);
    vec2 to = c - vec2(.24 - turn * .30, .12 + .40 * tall + lower); to.x -= .035 * sin(time * .31) * (c.y - tall); float r = length(to), air = .55 * exp(-max(r - .10, 0.) * 7.);
    if (dust < .1) { dust = air; ground = vec3(.62, .40, .62); }
    if (r < .105 && length(to - vec2(-.045, .028)) > .088) { light = .74 + .5 * (fbm(to * 30.) - .3); dark = plain = vec3(1., .80, .52); top = vec3(1., .96, .84); }
    else if (abs(to.x) < cell_.x && to.y > .09) { light = .66; first = 3.; many = 1.; dark = plain = top = vec3(.60, .50, .74); } // its thread
  }
}
`;

const SCENES = {
  waves: BASE + WAVES, hole: BASE + ROUGH + HOLE + HOLE_IN, lava: BASE + ROUGH + LAVA + LAVA_IN,
  aurora: BASE + ROUGH + AURORA + AURORA_IN, jelly: BASE + ROUGH + JELLY + JELLY_IN, storm: BASE + ROUGH + STORM + STORM_IN, hills: BASE + ROUGH + HILLS + HILLS_IN,
};
type Scene = keyof typeof SCENES;
const names = Object.keys(SCENES) as Scene[];
const order = rounds(names); // the place in the order lives as long as the window

/** Step 2: draw the signs, and a soft light around the bright ones. */
/** Step 2, the soft light around the signs: one point for each sign, from the eight around it. It is so soft that nobody sees it is this small. */
const GLOW = `
precision highp float;
uniform vec2 grid;
uniform sampler2D points;
void main() {
  vec2 at = gl_FragCoord.xy / grid; vec3 glow = vec3(0.);
  for (int i = 0; i < 8; i++) { float turn = float(i) * .7854, far = mod(float(i), 2.) < .5 ? 1.4 : 3.2; glow += texture2D(points, at + vec2(cos(turn), sin(turn)) * far / grid).rgb; }
  gl_FragColor = vec4(glow / 8., 1.);
}`;
/** Step 3, the screen. It runs for each of its points, five million of them, so it asks as little as it can. */
const DRAWN = `
precision highp float;
uniform vec2 size, cell, grid;
uniform float count, mist;
uniform vec3 tint;
uniform sampler2D points, atlas, light;
float dark(vec2 id) { return floor(floor(texture2D(points, vec2((id.x + .5) / grid.x, 1. - (id.y + .5) / grid.y)).a * 255. + .5) / count + .001); }
void main() {
  vec2 px = vec2(gl_FragCoord.x, size.y - gl_FragCoord.y), id = floor(px / cell), in_cell = fract(px / cell);
  vec4 it = texture2D(points, vec2((id.x + .5) / grid.x, 1. - (id.y + .5) / grid.y));
  float n = floor(it.a * 255. + .5), black = floor(n / count + .001), ink = texture2D(atlas, vec2((n - black * count + in_cell.x) / count, in_cell.y)).r;
  if (mist > 0.) {
    vec2 on = px / cell - .5, f = fract(on); on = floor(on);
    float run = mix(mix(dark(on), dark(on + vec2(1, 0)), f.x), mix(dark(on + vec2(0, 1)), dark(on + 1.), f.x), f.y); black = black > 8.5 ? mix(black, run, mist) : run;
  }
  black /= 9.; // see give()
  vec2 at = vec2(px.x / cell.x / grid.x, 1. - px.y / cell.y / grid.y);
  vec3 glow = texture2D(light, at).rgb;
  glow *= glow * .40; // over the page a sign covers as much as it is bright, and so does its light
  float print = ink * min(1., 2. * max(it.r, max(it.g, it.b)));
  gl_FragColor = vec4(it.rgb * ink + glow + tint * 4. * black * (1. - black) * (1. - print), 1. - (1. - black) * (1. - print) * (1. - max(glow.r, max(glow.g, glow.b))));
}
`;

/** Everything the graphics card holds for the pictures. After a lost context it is made again. */
function picture(canvas: HTMLCanvasElement, gl: WebGLRenderingContext, box?: HTMLElement) {
  const program = (text: string) => {
    const p = gl.createProgram()!;
    for (const [type, code] of [[gl.VERTEX_SHADER, "attribute vec2 p; void main() { gl_Position = vec4(p, 0., 1.); }"], [gl.FRAGMENT_SHADER, text]] as const) {
      const s = gl.createShader(type)!;
      gl.shaderSource(s, code); gl.compileShader(s); gl.attachShader(p, s);
    }
    gl.bindAttribLocation(p, 0, "p"); gl.linkProgram(p);
    const places: Record<string, WebGLUniformLocation | null> = {};
    return { p, at: (name: string) => (places[name] ??= gl.getUniformLocation(p, name)) };
  };
  type Program = ReturnType<typeof program>;
  const signs = program(DRAWN), glow = program(GLOW), made: Partial<Record<Scene, Program>> = {}, ways: typeof made = {}, later = gl.getExtension("KHR_parallel_shader_compile");
  let on: Scene, scene: Program;
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  const texture = (unit: number, filter: number) => {
    const t = gl.createTexture(); gl.activeTexture(gl.TEXTURE0 + unit); gl.bindTexture(gl.TEXTURE_2D, t);
    for (const [k, v] of [[gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE], [gl.TEXTURE_MIN_FILTER, filter], [gl.TEXTURE_MAG_FILTER, filter]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
    return t;
  };
  const points = texture(0, gl.LINEAR), into = gl.createFramebuffer(); // linear for the soft light
  texture(1, gl.NEAREST); // the signs
  const light = texture(3, gl.LINEAR), glows = gl.createFramebuffer();
  let cols = 0, rows = 0, cell = 1, shape = 1, wide = 1, sharp = 1, way: Program | undefined; // way: the one that lets the page through again
  /** Step 1, into the texture that hangs on `into`. */
  const count = () => { gl.viewport(0, 0, cols, rows); gl.drawArrays(gl.TRIANGLES, 0, 3); };
  /** Step 2 and 3, onto the screen. */
  const print = (mist: number) => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, glows); gl.useProgram(glow.p); count();
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, canvas.width, canvas.height);
    gl.useProgram(signs.p); gl.uniform1f(signs.at("mist"), mist); gl.drawArrays(gl.TRIANGLES, 0, 3);
  };
  /** What it fills. */
  const room = () => (box ? { w: box.clientWidth, h: box.clientHeight } : windowSize());
  /** The points of the screen, all of them or fewer. The signs stay where they are. */
  const size = () => {
    const all = room();
    canvas.width = Math.ceil((all.w + 2) * devicePixelRatio * sharp); canvas.height = Math.ceil((all.h + 2) * devicePixelRatio * sharp);
    gl.useProgram(signs.p); gl.uniform2f(signs.at("size"), canvas.width, canvas.height); gl.uniform2f(signs.at("cell"), wide * sharp, cell * sharp);
  };
  const measure = () => {
    gl.useProgram(scene.p); gl.uniform2f(scene.at("grid"), cols, rows); gl.uniform1f(scene.at("shape"), shape);
    gl.useProgram(signs.p); gl.uniform3f(signs.at("tint"), ...(ENTER[on].tint as [number, number, number]));
  };

  return {
    /** Starts to build a scene and its way back. The page, and the scene before it, go on meanwhile. */
    build(name: Scene) { made[name] ??= program(SCENES[name]); ways[name] ??= program(BASE + LEAVING(SIGNS.length) + LEAVES[name]); },
    /** True when the scene can be drawn, false when the card cannot build it, undefined while it is busy: any other question would hold up the page. */
    built(name: Scene) {
      const both = [made[name]!.p, signs.p, glow.p];
      if (later && !both.every((p) => gl.getProgramParameter(p, later.COMPLETION_STATUS_KHR))) return undefined;
      return both.every((p) => gl.getProgramParameter(p, gl.LINK_STATUS));
    },
    /** From now on this scene is drawn. What the last one has drawn stays, until the new one goes over it. */
    use(name: Scene) { scene = made[(on = name)]!; if (cols) measure(); else this.fit(); },
    /** Makes it as large as the window and a little more, right and below: a part of a point is never left open. One pixel stays one pixel. */
    fit() {
      // Smaller signs on a phone, so the picture keeps its detail.
      // With two pages side by side `innerWidth` is the half; this lies over both.
      // In a box all of it gets smaller, the signs too: it shows the same picture as the whole window.
      const window = windowSize(), all = room();
      const r = devicePixelRatio * Math.min(1, Math.max(0.55, window.w / 720)) * (all.w / window.w || 1), w = Math.max(3, Math.round(8 * r)), h = Math.max(4, Math.round(11 * r));
      const W = Math.ceil((all.w + 2) * devicePixelRatio), H = Math.ceil((all.h + 2) * devicePixelRatio);
      Object.assign(canvas.style, { width: `${W / devicePixelRatio}px`, height: `${H / devicePixelRatio}px` });
      cols = Math.ceil(W / w); rows = Math.ceil(H / h); shape = (cols * w) / (rows * h); wide = w; cell = h;
      const a = Object.assign(document.createElement("canvas"), { width: w * SIGNS.length, height: h }), x = a.getContext("2d")!;
      x.fillStyle = "#000"; x.fillRect(0, 0, a.width, h);
      x.fillStyle = "#fff"; x.font = `600 ${Math.round(12 * r)}px Consolas, monospace`; x.textAlign = "center"; x.textBaseline = "middle";
      [...SIGNS].forEach((s, i) => x.fillText(s, (i + 0.5) * w, h * 0.54));
      gl.activeTexture(gl.TEXTURE1); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, a);
      gl.activeTexture(gl.TEXTURE0); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, cols, rows, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
      gl.bindFramebuffer(gl.FRAMEBUFFER, into);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, points, 0);
      gl.activeTexture(gl.TEXTURE3); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, cols, rows, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
      gl.bindFramebuffer(gl.FRAMEBUFFER, glows); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, light, 0);
      gl.useProgram(glow.p); gl.uniform2f(glow.at("grid"), cols, rows); gl.uniform1i(glow.at("points"), 0);
      size(); gl.uniform1i(signs.at("light"), 3);
      gl.uniform2f(signs.at("grid"), cols, rows); gl.uniform1f(signs.at("count"), SIGNS.length); gl.uniform1i(signs.at("points"), 0); gl.uniform1i(signs.at("atlas"), 1);
      measure();
    },
    /** 1 is every point of the screen, 0.75 a little more than half of them. */
    sharp(to: number) { sharp = to; if (cols) size(); },
    /** `come` runs from 0 to 1 while the scene comes in, over the page or, with `over`, over the scene before it. */
    draw(seconds: number, come: number, over: boolean) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, into);
      gl.useProgram(scene.p); gl.uniform1f(scene.at("time"), seconds); gl.uniform1f(scene.at("come"), come); gl.uniform1f(scene.at("over"), +over);
      if (on === "hole" && come < 1) { const { turn, size, lean, roll } = pull(come); gl.uniform4f(scene.at("page"), turn, size, lean, roll); }
      count(); print(come < 1 && !over ? ENTER[on].mist : 0);
    },
    /** Keeps the last picture as it is and gets ready to let the page through again, from this point of the window. False when the card has no program
        for it. `solid`: nothing of the page showed. */
    keep(x: number, y: number, solid: boolean) {
      const to = ways[on];
      if (!to || (later && !gl.getProgramParameter(to.p, later.COMPLETION_STATUS_KHR)) || !gl.getProgramParameter(to.p, gl.LINK_STATUS)) return false;
      const moved = texture(2, gl.LINEAR);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, cols, rows, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
      gl.bindFramebuffer(gl.FRAMEBUFFER, into); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, moved, 0);
      for (const p of [signs, glow]) { gl.useProgram(p.p); gl.uniform1i(p.at("points"), 2); }
      gl.useProgram(to.p); gl.uniform2f(to.at("grid"), cols, rows); gl.uniform1f(to.at("shape"), shape); gl.uniform1i(to.at("was"), 0); gl.uniform1f(to.at("solid"), +solid);
      const dot = devicePixelRatio / (cell * rows);
      gl.uniform2f(to.at("at"), Math.min(shape, Math.max(0, x * dot)), Math.min(1, Math.max(0, y * dot)));
      way = to;
      return true;
    },
    /** `gone` runs from 0, the picture that was kept, to 1, the page alone. */
    leave(seconds: number, gone: number) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, into);
      gl.useProgram(way!.p); gl.uniform1f(way!.at("time"), seconds); gl.uniform1f(way!.at("gone"), gone);
      count(); print(ENTER[on].mist);
    },
  };
}

/** What the screen does with the page under the canvas. */
export type Page = {
  /** The page follows the scene, as a CSS transform. Only the black hole asks for it. */
  pull(transform: string): void;
  /** Nothing of the page shows any more. */
  covered(): void;
  /** No scene can come over the page now: it fades to black, and a scene that is ready later comes out of the black. */
  plain(): void;
};

/** One entrance by itself, for tests: localStorage `idle.scene` names it, `idle.come` holds it at one number from 0 to 1, and `idle.gone` holds its way back.
    Only where the helpers of the checks (`T`) are in the window, so never in the app that is used. */
export const held = (key: "scene" | "come" | "gone") => { try { return "T" in globalThis ? localStorage.getItem(`idle.${key}`) : null; } catch { return null; } };

/** Draws one scene after the other until `stop`. A scene comes in and goes at every frame the screen has. Between them 60 pictures a second,
    15 with `slow`, and only those frames are asked for. None in a hidden window, which gets no frames, and none while it is `still`.
    `rest` ends the drawing for good and leaves the last picture.
    `leave` lets the page through again from a point of the window, `pace` times as long as it is written, and calls `done`
    after it. It says false, and does nothing, when there is no picture for that. */
export type Choice = { /** this one alone */ only?: string; /** this one before the others */ first?: string; /** a scene stays so many minutes */ every?: number; out?: string[]; /** it plays in this box and not over the window */ box?: HTMLElement; /** what lies under it is seen alone for so many ms before the first one comes */ after?: number };
export function scenes(canvas: HTMLCanvasElement, page: Page, choice: Choice = {}) {
  const show = { slow: false, still: (_on: boolean) => {}, leave: (_x: number, _y: number, _pace: number, _done: () => void) => false, rest() {}, stop() {} }, gl = canvas.getContext("webgl", { antialias: false, alpha: true, premultipliedAlpha: true });
  if (!gl) { page.plain(); return show; }
  const off = new AbortController(), { signal } = off;
  let now: ReturnType<typeof picture>, on: Scene | undefined, begin = 0, come = 0, over = false; // the scene that is drawn
  let ahead: Scene | undefined, asked: number | undefined, bad = 0; // the one that is built
  let last = 0, frame = 0, timer: ReturnType<typeof setTimeout> | undefined, due = 0;
  let still = false, woke = false;
  let alone = 0; // until then only what lies under it is seen
  let going: { from: number; ms: number; solid: boolean; done(): void } | undefined;
  const halt = () => { cancelAnimationFrame(frame); clearTimeout(timer); timer = undefined; frame = 0; };
  /** Asks for one frame, at once or shortly before the next picture is due. In between the window has nothing to do. */
  const next = (ms = 0) => {
    halt();
    if (signal.aborted || (still && !going)) return; // after the end nothing starts it again, such as a late word that the window is seen
    if (ms > 0) timer = setTimeout(() => { timer = undefined; frame = requestAnimationFrame(tick); }, ms);
    else frame = requestAnimationFrame(tick);
  };
  const stay = choice.only ? LAST : Math.min(LAST, (choice.every ?? 10) * 60);
  let first = choice.first;
  /** The next one in the order that was not taken out. */
  const turn = () => { for (let i = 0; i < names.length; i++) { const n = order(); if (!choice.out?.includes(n)) return n; } return order(); };
  const ask = () => { const name = held("scene") ?? choice.only ?? first; first = undefined; now.build((ahead = name && name in SCENES ? (name as Scene) : turn())); asked = undefined; };
  const plain = () => { if (!over) { over = true; page.plain(); } };
  /** The one that is built takes over when it is ready and the time of the last one is up. */
  const look = (t: number) => {
    const ok = now.built(ahead!), wait = t - (asked ??= t);
    if (ok) {
      if (on && t - begin < (stay + 3) * 1000) return;
      now.use((canvas.dataset.scene = on = ahead!));
      ahead = undefined; bad = come = 0; begin = Math.max(t, alone);
    } else {
      if (wait > 2500) plain(); // a button was pressed: something has to happen
      if (ok === undefined && wait < 8000) return; // a build that hangs counts as failed
      plain();
      if (++bad < names.length) ask(); else ahead = undefined;
    }
  };
  // Too much for the card: over the last second it lost eight pictures or more. Then it draws fewer points, and after some seconds without a
  // lost one all of them again. Each time that was too early the next try waits twice as long.
  let lost: [at: number, n: number][] = [], low = false, since = 0, hold = 2500;
  const rate = (t: number, gap: number, step: number) => {
    if (gap > step * 1.5) lost.push([t, Math.min(4, gap / step - 1)]);
    lost = lost.filter(([at]) => at > t - 1000);
    if (!low && lost.reduce((n, [, l]) => n + l, 0) >= 8) { low = true; hold = Math.min(60_000, hold * 2); }
    else if (low && !lost.length && t - since > hold) low = false;
    else return;
    since = t; lost = []; now.sharp(low ? 0.75 : 1);
  };
  const leave = (t: number) => {
    const { ms, solid, done } = going!, gap = t - last, stand = held("gone"), first = last === 0;
    last = t;
    if (first) going!.from = t - 16; // the first picture already shows the press
    else if (gap > 100) going!.from += gap - 100; // the page stood still: it goes on from where it was
    else rate(t, gap, 1000 / 60);
    let gone = Math.min(1, Math.max(0, (t - going!.from) / ms));
    if (stand !== null) going!.from = t - (gone = +stand) * ms;
    if (on === "hole" && !solid) page.pull(pulled(unpull(come, gone)));
    now.leave((t - begin) / 1000, gone);
    if (gone === 1 && stand === null) { show.rest(); done(); }
  };
  const tick = (t: number) => {
    if (choice.box && document.documentElement.dataset.vt !== undefined) return next(); // a page changes: the one in the card stands still
    if (going) { next(); return leave(t); }
    const gap = t - last, was = come;
    if (woke && was === 1) begin += gap; // it stood still where nobody saw it, and goes on from there
    woke = false; last = t;
    alone ||= t + (choice.after ?? 0);
    if (ahead) look(t);
    if (!on) { if (ahead) next(); return; }
    let wait = 0; // until the frame after this one is asked for
    if (come < 1) {
      if (gap > 100 && t > begin) begin += gap - 100; // the page stood still, or the window was hidden: it goes on from where it was
      if (t > begin) rate(t, gap, 1000 / 60);
      const { ms, full } = ENTER[on], stand = held("come");
      if (t < begin && stand === null) return next(); // nothing of it shows yet
      come = Math.min(1, (t - begin) / ms);
      if (stand !== null) begin = t - (come = +stand) * ms;
      const done = was < full && come >= full;
      now.draw((t - begin) / 1000, come, over);
      if (!over && on === "hole" && come < full) page.pull(pulled(come));
      if (done && !over) page.covered();
      if (come === 1) { over = true; due = t; }
    } else {
      const s = (t - begin) / 1000;
      const step = 1000 / (show.slow ? 15 : 60);
      if (was === 1) rate(t, gap, step);
      now.draw(s, 1, false);
      if (s > stay && !ahead) ask();
      // Each picture has its place on one clock, so a late one makes the next one no later. The frame is asked for a little before it.
      due = Math.max(due + step, t + step / 2);
      wait = due - t - 6;
    }
    next(wait);
  };
  const start = () => { now = picture(canvas, gl, choice.box); on = undefined; come = 0; ask(); next(); };
  start();
  const end = () => { if (going) { show.rest(); going.done(); } return !!going; }; // the picture that was kept is no longer there
  // A new size is empty: it is drawn in this same frame.
  const fit = () => { if (end()) return; if (on) { now.fit(); next(); } };
  window.addEventListener("resize", fit, { signal });
  if (choice.box) { const eye = new ResizeObserver(fit); eye.observe(choice.box); signal.addEventListener("abort", () => eye.disconnect()); }
  canvas.addEventListener("webglcontextlost", (e) => { if (end()) return; e.preventDefault(); halt(); on = undefined; plain(); }, { signal }); // or it never comes back
  canvas.addEventListener("webglcontextrestored", start, { signal });
  show.still = (to) => {
    if (still === to) return;
    still = to;
    if (to) { if (!going) halt(); } else { woke = true; asked = undefined; next(); }
  };
  show.leave = (x, y, pace, done) => {
    const solid = !!on && (over || come >= ENTER[on].full);
    if (signal.aborted || going || !on || !now.keep(x, y, solid)) return false;
    going = { from: 0, ms: LEAVE[on] * pace, solid, done };
    last = 0;
    next();
    return true;
  };
  show.rest = () => { off.abort(); halt(); };
  show.stop = () => { show.rest(); gl.getExtension("WEBGL_lose_context")?.loseContext(); };
  return show;
}
