// What the graphics card draws for Music > Lyrics: a ground that is one light in the dark, and the letters. These are flat pieces with one letter each, out of a picture that is made once for each line.

/** The ground: nearly black, and one soft light that goes with the words. `spot`: its middle, `size` and how strong. All of it without a picture, so
 * it has no squares, and a little grain, or its steps would show. */
export const GROUND = `#version 300 es
precision highp float;
in vec2 at; out vec4 o;
uniform float shape, time; uniform vec4 spot, far; uniform vec3 base, light, tint;
void main() {
  vec2 p = vec2(at.x, 1. - at.y) - .5; p.x *= shape;
  vec2 d = p - spot.xy; d += .05 * vec2(sin(d.y * 4. + time * .5), cos(d.x * 4. - time * .4));
  float r = length(d) / spot.z, glow = exp(-r * r * 1.7) * .72 + exp(-r * 2.6) * .5;
  float two = length(p - far.xy) / far.z;
  vec3 c = base + (light - base) * min(1., glow * spot.w) + (tint - base) * exp(-two * two * 1.6) * far.w;
  c *= 1. - .28 * dot(p, p) / (shape * shape * .25 + .25);
  float n = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715))) + time * 7.);
  o = vec4(c + (n - .5) * .013, 1.);
}`;

export const FULL = `#version 300 es
out vec2 at; void main() { at = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(at * 2. - 1., 0., 1.); }`;

/** One piece for each letter, ember and flake. Lengths in px of the stage, from its middle, down is more. */
export const PIECE = `#version 300 es
layout(location = 0) in vec4 place; // middle, half of its size with its room
layout(location = 1) in vec4 turn;  // both sides of it, turned and stretched
layout(location = 2) in vec4 cell;  // its place in the picture: middle and half, in parts of it
layout(location = 3) in vec4 ink;
layout(location = 4) in vec4 fx;    // which, how much, its own number, how soft
layout(location = 5) in vec4 more;  // the way it came in this moment (its own axes, parts of its half), the side of the break, how sharp
uniform vec2 stage;
out vec2 q; flat out vec4 C, I, F, M; out vec2 S;
void main() {
  vec2 c = vec2((gl_VertexID & 1) * 2 - 1, (gl_VertexID >> 1) * 2 - 1);
  float k = floor(fx.x + .5);
  vec2 room = vec2(1.) + abs(more.xy); // a flame needs more over it, ice under it
  vec2 lo = -room, hi = room;
  if (k == 1.) { lo.y -= 1.1 * fx.y; lo.x -= .42; hi.x += .42; hi.y += .42; }
  if (k == 2.) hi.y += .5 * fx.y;
  if (k == 3. || k == 6.) { lo -= .42; hi += .42; }
  q = mix(lo, hi, c * .5 + .5);
  vec2 l = q * place.zw, p = place.xy + turn.xy * l.x + turn.zw * l.y;
  C = cell; I = ink; F = fx; M = more; S = p;
  gl_Position = vec4(p / stage * vec2(2., -2.), 0., 1.);
}`;

export const LETTER = `#version 300 es
precision highp float;
in vec2 q, S; flat in vec4 C, I, F, M; out vec4 o;
uniform sampler2D pic; uniform float time, dark, unit; uniform vec3 lit;
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float noise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f); return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y); }
float ink(vec2 p, float lod) { vec2 a = abs(p); if (a.x > 1. || a.y > 1.) return 0.; return textureLod(pic, C.xy + p * C.zw, lod).r; }
// The light round a letter: very soft, and gone before its piece ends.
float halo(vec2 p, float lod) { vec2 a = abs(p), e = smoothstep(vec2(1.42), vec2(.55), a); return textureLod(pic, C.xy + clamp(p, -.86, .86) * C.zw, lod).r * e.x * e.y; }
void main() {
  int k = int(F.x + .5);
  if (k == 9) { float d = 1. - min(1., length(q)); o = I * (d * d * (3. - 2. * d)); return; }                    // an ember, a flake
  if (k == 8) { vec2 a = abs(q); float d = max(0., 1. - pow(pow(a.x, .5) + pow(a.y, .5), 2.)); o = I * min(1., d * 3.); return; } // a spark with four ends
  float c;
  if (dot(M.xy, M.xy) > .0004) { c = 0.; float j = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715)))); for (int i = 0; i < 10; i++) c += ink(q + M.xy * ((float(i) + j) / 5. - 1.), max(F.w, 1.)); c /= 10.; } // it moves fast: all of its way in this picture
  else if (k == 4) { vec2 w = vec2(sin(q.y * 5. + time * 2.6 + F.z * 6.), cos(q.x * 4. + time * 2.1 + F.z * 5.)) * .055 * F.y; c = ink(q + w, F.w); }
  else if (M.w > 2.5) { vec2 e = .8 / (C.zw * vec2(textureSize(pic, 0))); c = (ink(q, 0.) * 2. + ink(q + vec2(e.x, 0.), 0.) + ink(q - vec2(e.x, 0.), 0.) + ink(q + vec2(0., e.y), 0.) + ink(q - vec2(0., e.y), 0.)) / 6.; }
  else c = ink(q, F.w);
  if (M.w > 1.) c = clamp((c - .5) * M.w + .5, 0., 1.); // larger than its picture: the edge is drawn again
  if (M.z != 0.) { // one half of a broken letter
    float j = q.y - q.x * (F.z - .5) * 1.6 + (abs(fract(q.x * 1.7 + F.z) - .5) - .25) * .34;
    c *= smoothstep(0., .03, j * M.z);
  }
  if (k == 5) { o = I * (4. * c * (1. - c)); return; } // only its outline
  vec4 col = I * c;
  float px = C.w * float(textureSize(pic, 0).y); // half of its height in the picture
  if (k == 1) {
    // The flame: what burns lies under it, and the higher the thinner and the redder. The tongues move up and break off.
    float f = 0., jit = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715)))), soft = log2(max(1., px * .035)), id = F.z * 17.;
    for (int i = 0; i < 12; i++) {
      float h = (float(i) + jit * .9) / 12. * 1.3 * F.y, k_ = h / 1.3;
      vec2 w = vec2((noise(vec2(q.x * 2.2 + id, q.y * 1.8 + time * 2.4)) - .5) * .9 * h, h);
      float tongue = noise(vec2(q.x * 4.2 + id, q.y * 1.3 + time * 3.1)) * .7 + noise(vec2(q.x * 7. + id, q.y * 2. + time * 5.)) * .42;
      f = max(f, ink(q + w, soft) * smoothstep(k_ * .95 - .1, k_ * .95 + .22, tongue) * (1. - k_ * .82));
    }
    vec3 hot = mix(vec3(.62, .04, .02), vec3(1., .34, .03), smoothstep(.16, .5, f)); hot = mix(hot, vec3(1., .74, .2), smoothstep(.5, .95, f));
    float up = clamp(.62 + q.y * .75 + (noise(vec2(q.x * 3. + id, q.y * 2. + time * 1.6)) - .5) * .9, 0., 1.);
    vec3 body = dark > .5 ? mix(vec3(1., .66, .2), vec3(1., .97, .84), up) : mix(vec3(.5, .03, .03), vec3(.86, .2, .02), up); // on a bright ground a white word would be lost
    float a = smoothstep(.1, .5, f) * F.y * I.a;
    vec4 flame = vec4(hot * a, a * .9);
    vec4 word = mix(col, vec4(body * c, c) * I.a, F.y);
    float glow = halo(q + vec2(0., .1), log2(px * .4)) * .6 * F.y * I.a;
    o = word + flame * (1. - word.a); o += vec4(vec3(1., .3, .05) * glow, 0.) * (1. - o.a);
    return;
  }
  if (k == 2) {
    // Frost grows from the lower end and the edges, and small ice hangs under the letter.
    float rim = 1. - ink(q, log2(max(1., px * .09))), grain = noise(q * 5. + F.z * 40.) * .5 + noise(q * mat2(8.6, 6.1, -6.1, 8.6) + F.z * 9.) * .3 + noise(q * mat2(19., -14., 14., 19.)) * .2;
    float grown = smoothstep(.0, .28, F.y * 1.5 - (1. - (q.y * .5 + .5)) * .75 - grain * .55 + rim * .5);
    float col_ = floor(q.x * 6.5 + F.z * 7.), fr = abs(fract(q.x * 6.5 + F.z * 7.) - .5) * 2., len = (.08 + .62 * pow(hash(vec2(col_, F.z * 31.)), 1.6)) * F.y * step(.3, hash(vec2(col_ + 5., F.z * 13.)));
    float ice = 0.;
    for (int i = 1; i < 9; i++) { float s = float(i) / 8. * len; ice = max(ice, ink(q - vec2(0., s), 1.) * smoothstep(.12, -.04, fr - pow(max(0., 1. - s / max(len, .001)), .7))); }
    vec3 cold = dark > .5 ? mix(vec3(.36, .72, 1.), vec3(.95, 1., 1.), smoothstep(.25, .85, grain * .75 + rim * .45)) : mix(vec3(.02, .22, .5), vec3(.16, .5, .78), grain * .7 + rim * .4);
    vec2 gi = floor(q * 13.), gf = fract(q * 13.) - .5; float gh = hash(gi + F.z), glint = step(.9, gh) * smoothstep(.34, .0, length(gf)) * pow(.5 + .5 * sin(time * 2.4 + gh * 400.), 3.);
    vec4 word = vec4(mix(col.rgb, cold * c * I.a, grown) + glint * c * I.a, col.a);
    float a = ice * (1. - c) * .85 * I.a;
    o = word + vec4(cold * a, a) * (1. - word.a);
    return;
  }
  if (k == 6) { float glow = (halo(q, log2(px * .5)) * .5 + halo(q, log2(px * .2)) * .4) * F.y * (1. - c); o = col + vec4(I.rgb * glow * .6, glow * .1 * I.a); return; } // the key word glows
  if (k == 3) {
    // A light runs over it, again and again, and it glows.
    float run = fract(time * .32) * 3.4 - 1.2, band = exp(-pow((S.x / unit - run * 1. + S.y / unit * .5) * 5.5, 2.));
    float glow = (halo(q, log2(px * .4)) * .6 + halo(q, log2(px * .16)) * .45) * F.y * I.a * (.75 + .25 * sin(time * 2.2)) * (1. - c);
    col.rgb = mix(col.rgb, (dark > .5 ? vec3(1.) : lit) * col.a, band * F.y);
    o = col + vec4(lit * glow * (dark > .5 ? .75 : .35), glow * (dark > .5 ? .25 : .35));
    return;
  }
  o = col;
}`;
