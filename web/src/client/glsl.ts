/** Shader pieces that the yard, the ground, the trees and the sky share. Light is linear; one unit is a white wall under the plant's lamps. */

export const NOISE = `
float hash(vec3 p) { p = fract(p * .3183099 + vec3(.1, .2, .3)); p *= 17.; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
float noise(vec3 x) {
  vec3 i = floor(x), f = fract(x); f = f * f * (3. - 2. * f);
  return mix(mix(mix(hash(i), hash(i + vec3(1, 0, 0)), f.x), mix(hash(i + vec3(0, 1, 0)), hash(i + vec3(1, 1, 0)), f.x), f.y),
    mix(mix(hash(i + vec3(0, 0, 1)), hash(i + vec3(1, 0, 1)), f.x), mix(hash(i + vec3(0, 1, 1)), hash(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}
float fbm(vec3 p) { return noise(p) * .53 + noise(p * 2.03 + 7.) * .27 + noise(p * 4.1 + 3.) * .14 + noise(p * 8.3) * .06; }
`;

/** The sky and the light of one real hour: see `daylight.ts`, which fills these in. */
export const SKY = `
uniform sampler2D skyMap; uniform vec3 sh[9]; uniform vec3 sunAt; uniform vec3 sunHue; uniform vec3 cloudHue;
// Share of the sky under cloud, the clouds' base [m], and what a metre of air takes out of the light.
uniform vec3 air;
// The lamps' light: none by day, and shifted as the camera's white balance shifts it.
uniform vec3 lampOn;
uniform highp sampler2DShadow shade; uniform mat4 shadeAt;
vec3 clearSky(vec3 d) {
  float h = sqrt(asin(clamp(d.y, 0., 1.)) * .63661977);
  float a = acos(clamp(dot(normalize(d.xz + 1e-6), normalize(sunAt.xz + 1e-6)), -1., 1.)) * .31830989;
  return texture2D(skyMap, vec2((a * 48. + .5) / 49., (h * 24. + .5) / 25.)).rgb;
}
vec3 cloudAt(vec3 d) { return cloudHue * 3. * (1. + 2. * max(d.y, 0.)) / 7.; }
vec3 skyAt(vec3 d) { return mix(clearSky(d), cloudAt(d), air.x); }
// Light from the whole sky and off the ground, on a surface that faces n in the open.
vec3 day(vec3 n) {
  return max(vec3(0.), sh[0] + sh[1] * n.y + sh[2] * n.z + sh[3] * n.x + sh[4] * n.x * n.y + sh[5] * n.y * n.z + sh[6] * (3. * n.y * n.y - 1.) + sh[7] * n.x * n.z + sh[8] * (n.x * n.x - n.z * n.z));
}
// 1 where the sun gets to, 0 in the shadow of something.
float sunlit(vec3 p, vec3 n) {
  if (sunHue.r + sunHue.g <= 0.) return 0.;
  vec4 q = shadeAt * vec4(p + n * .09 + sunAt * .05, 1.);
  if (min(min(q.x, q.y), q.z) <= 0. || max(max(q.x, q.y), q.z) >= 1.) return 1.;
  vec2 step1 = 1. / vec2(textureSize(shade, 0));
  float sum = 0.;
  for (int i = 0; i < 4; i++) sum += texture(shade, vec3(q.xy + step1 * (vec2(i & 1, i >> 1) * 1.4 - .7), q.z));
  return sum * .25;
}
// What the air on the way takes out, and the sky's own light that it puts in instead.
vec3 haze(vec3 c, vec3 from, vec3 to) {
  vec3 d = to - from; float l = length(d); d /= l;
  float kept = exp(-l * air.z);
  return kept > .9995 ? c : c * kept + skyAt(normalize(vec3(d.x, max(d.y, 0.) * .5 + .012, d.z))) * (1. - kept);
}
`;

export const OUT = `
#include <tonemapping_fragment>
#include <colorspace_fragment>
`;

/** Painted, galvanised and jacketed steel, concrete and glass, lit by the traced light it carries. */
export const STEEL = {
  vertex: `
attribute vec4 tint; attribute vec4 make; attribute vec4 light;
varying vec3 vP; varying vec3 vN; varying vec4 vTint; varying vec4 vMake; varying vec4 vLit;
void main() {
  vP = position; vN = normal; vMake = make;
  vTint = vec4(tint.rgb * tint.rgb, tint.a);
  vLit = vec4(light.rgb * light.rgb * 6., light.a);
  gl_Position = projectionMatrix * viewMatrix * vec4(position, 1.);
}`,
  fragment: `
uniform samplerCube env; uniform float shine; uniform float blink; uniform float fire; uniform float casting;
varying vec3 vP; varying vec3 vN; varying vec4 vTint; varying vec4 vMake; varying vec4 vLit;
${NOISE}${SKY}
void main() {
  // The sun goes through a grating's holes.
  if (casting > 0. && vMake.g > hash(floor(vP * 61.))) discard;
  vec3 n = vN / max(length(vN), 1e-4); if (!gl_FrontFacing) n = -n;
  vec3 v = normalize(cameraPosition - vP);
  vec3 base = vTint.rgb; float rough = vTint.a; float metal = vMake.r; float glow = vMake.b;
  // Weather: rain draws dust down the walls, metal sheets differ a little, concrete is mottled.
  float upright = 1. - smoothstep(.35, .7, abs(n.y));
  float streak = noise(vec3(vP.x * 2.6, vP.y * .16, vP.z * 2.6)) * .6 + noise(vec3(vP.x * 7., vP.y * .4, vP.z * 7.)) * .4;
  float grime = fbm(vP * .9);
  float worn = smoothstep(.52, .86, streak) * upright * .34 + smoothstep(.5, .8, grime) * .2;
  base = mix(base, vec3(.085, .066, .05), worn * (glow > .02 ? 0. : 1.) * mix(1., .55, metal));
  rough = clamp(rough + (grime - .45) * .22 + worn * .2, .08, 1.);
  float sheet = hash(vec3(floor(vP.y / .9), floor(atan(n.z, abs(n.x) + 1e-4) * 1.6), 3.));
  base *= mix(1., .86 + .24 * sheet, metal);
  // A wall a hand's breadth from its lamp is bright, not blank: film's shoulder, applied to the light.
  vec3 lamp = vLit.rgb * lampOn / (1. + .30 * max(vLit.r, max(vLit.g, vLit.b)));
  vec3 ambient = day(n) * vLit.a;
  float facing = max(0., dot(n, sunAt));
  vec3 sun = facing > 0. ? sunHue * facing * sunlit(vP, n) : vec3(0.);
  vec3 f0 = mix(vec3(.04), base, metal);
  float nv = clamp(dot(n, v), .001, 1.);
  vec3 f = f0 + (max(vec3(1. - rough), f0) - f0) * pow(1. - nv, 5.);
  vec3 r = reflect(-v, n);
  vec3 seen = shine > 0. ? textureLod(env, r, rough * 5.4).rgb : skyAt(r);
  float open = mix(vLit.a, 1., .25);
  vec3 c = base * (1. - metal) * (lamp * .8 + ambient + sun);
  // The sun's own image in the paint, spread by its roughness (GGX).
  float a2 = pow(max(rough, .12), 4.), nh = max(0., dot(n, normalize(v + sunAt)));
  c += f * (seen * open + lamp * mix(.22, .40, metal) + sun * min(40., .25 * a2 / pow(nh * nh * (a2 - 1.) + 1., 2.)));
  if (glow > .02) {
    bool red = vTint.r > vTint.g * 4.;
    c = vTint.b < .1 && !red ? vTint.rgb * 5. * fire * glow : c + vTint.rgb * glow * lampOn * (red ? 9. * blink : 30.);
  }
  float cover = 1. - vMake.g;
  gl_FragColor = vec4(haze(c, cameraPosition, vP), cover);
${OUT}
}`,
};

/** Paving, road, gravel and grass, with the plant mirrored in what the rain left behind. */
export const GROUND = {
  vertex: `
uniform mat4 mirror; varying vec3 vP; varying vec4 vM;
void main() { vP = (modelMatrix * vec4(position, 1.)).xyz; vM = mirror * vec4(vP, 1.); gl_Position = projectionMatrix * viewMatrix * vec4(vP, 1.); }`,
  fragment: `
uniform sampler2D lit; uniform sampler2D view; uniform float glass; uniform vec4 area; uniform float time; uniform float wet;
varying vec3 vP; varying vec4 vM;
${NOISE}${SKY}
float line(float x, float every, float w) {
  float d = abs(fract(x / every - .5) - .5) * every; float a = fwidth(x) * .8 + .001;
  return (1. - smoothstep(w - a, w + a, d)) * min(1., w * 2. / a);
}
float box(vec2 p, vec2 lo, vec2 hi, float soft) { vec2 a = smoothstep(lo - soft, lo + soft, p) * (1. - smoothstep(hi - soft, hi + soft, p)); return a.x * a.y; }
void main() {
  vec3 v = cameraPosition - vP; float far = length(v); v /= far;
  vec2 p = vP.xz;
  float fine = noise(vec3(p * 9., 1.)) * exp(-far * .012);
  float broad = fbm(vec3(p * .21, 4.));
  float mid = fbm(vec3(p * 1.1, 9.));
  float wobble = (mid - .5) * 1.4;
  float slab = box(p, vec2(-47., -30.), vec2(53., 19.6), .06);
  float road = box(p, vec2(-200., 20.), vec2(200., 28.), .06);
  float fence = box(p + wobble, vec2(-64., -47.), vec2(64., 40.), .5);
  vec3 grass = mix(vec3(.050, .050, .022), vec3(.120, .098, .052), mid) * (.7 + .6 * fine);
  vec3 gravel = mix(vec3(.115, .104, .092), vec3(.20, .185, .165), noise(vec3(p * 6.5, 2.))) * (.75 + .5 * fine);
  vec3 concrete = mix(vec3(.205, .196, .182), vec3(.31, .298, .276), mid) * (.9 + .2 * fine);
  // Each slab was poured on its own day; the joints are sawn and hold dirt; oil and tyres leave their marks.
  concrete *= .88 + .2 * hash(vec3(floor(p / vec2(5., 4.6)), 5.));
  float joint = max(line(p.x, 5., .014), line(p.y, 4.6, .014));
  concrete *= 1. - .62 * joint;
  concrete *= 1. - .55 * smoothstep(.61, .78, fbm(vec3(p * .55, 21.)));
  vec3 asphalt = mix(vec3(.030, .030, .033), vec3(.062, .060, .060), mid * .8 + fine * .5);
  float paintMark = box(vec2(fract(p.x / 6.) * 6., p.y), vec2(1., 23.93), vec2(4., 24.07), .02) + box(p, vec2(-200., 20.42), vec2(200., 20.55), .02) + box(p, vec2(-200., 27.45), vec2(200., 27.58), .02);
  asphalt = mix(asphalt, vec3(.44, .40, .30), clamp(paintMark, 0., 1.) * smoothstep(.25, .6, mid + .2));
  vec3 base = mix(grass, gravel, fence);
  base = mix(base, concrete, slab);
  base = mix(base, asphalt, road);
  // Low places hold water, and gravel drinks it.
  float low = smoothstep(.475, .60, broad + (mid - .5) * .16 - joint * .02);
  float hard = max(slab, road);
  // wet is how much still stands after the last two days' rain, sun and wind. The lowest places dry last.
  float dry = 1. - wet;
  float pool = smoothstep(.50 + .52 * dry, .74 + .52 * dry, low) * hard * step(.02, wet);
  float damp = clamp(low * .9 + .25 - 1.1 * dry, 0., 1.) * hard;
  base *= mix(1., .52, damp);
  vec2 at = (p - area.xy) / area.zw;
  vec4 traced = texture2D(lit, at);
  vec2 edge = smoothstep(vec2(0.), vec2(.06), at) * smoothstep(vec2(0.), vec2(.06), 1. - at);
  float inside = edge.x * edge.y;
  // Past the traced ground, the lamps' light falls off as their own sum does: worked out lamp by lamp, then fitted.
  float away = max(length((p + vec2(0., 3.)) * vec2(.9, 1.)), 34.);
  vec3 lamp = (traced.rgb * traced.rgb * 6. * inside + vec3(1., .62, .32) * .108 * pow(42. / away, 3.3) * (1. - inside)) * lampOn;
  float open = mix(1., traced.a, inside);
  vec3 c = base * (lamp * .85 + day(vec3(0., 1., 0.)) * open + sunHue * max(0., sunAt.y) * sunlit(vP, vec3(0., 1., 0.)));
  // The mirror image: sharp in standing water, drawn out where the surface is only wet.
  float ripple = (noise(vec3(p * 3.1, time * .35)) - .5) * .010 * pool;
  vec2 uv = vM.xy / vM.w;
  float blur = mix(3.6, .2, pool);
  vec3 image = glass > 0. && vM.w > 0.
    ? textureLod(view, uv + vec2(ripple, ripple * 2.), blur).rgb * .5 + textureLod(view, uv + vec2(ripple, ripple * 2. + .006 * (1. - pool)), blur + .6).rgb * .5
    : skyAt(vec3(-v.x, max(v.y, .02), -v.z));
  float nv = clamp(v.y, .001, 1.);
  float fresnel = .02 + .98 * pow(1. - nv, 5.);
  c = mix(c, image, fresnel * (pool * .96 + damp * (1. - pool) * .30));
  gl_FragColor = vec4(haze(c, cameraPosition, vP), 1.);
${OUT}
}`,
};

export const DOME = {
  vertex: `varying vec3 vD; void main() { vD = position; vec4 p = projectionMatrix * mat4(mat3(viewMatrix)) * vec4(position, 1.); gl_Position = p.xyww; }`,
  fragment: `
varying vec3 vD; uniform vec2 drift; uniform float bell;
${NOISE}${SKY}
// The skyline of a wood, a degrees round: rounded crowns that stand close, each with its own height, width and place.
float crowns(float a, float wide, float low, float high, float seed) {
  float at = a / wide, top = -1.;
  for (int k = -1; k <= 1; k++) {
    float c = floor(at) + float(k);
    float x = (at - c - .5 - .8 * (hash(vec3(c, seed, 1.)) - .5)) / (.55 + .5 * hash(vec3(c, seed, 2.)));
    top = max(top, mix(low, high, hash(vec3(c, seed, 3.))) - .0105 * wide * pow(abs(x), 2.2));
  }
  return top;
}
void main() {
  vec3 d = normalize(vD); vec3 c = clearSky(d);
  float up = max(d.y, 0.);
  // The sun is half a degree wide, and is as bright as the light that it sends makes it.
  float disc = smoothstep(.0050, .0043, length(d - sunAt)) * step(-.006, sunAt.y);
  c += sunHue * 40000. * disc;
  // One layer of cloud at the height that the airport's ceilometer gives. The share of the sky that it hides is the
  // reported one. The ray goes up through it: heaps stand on a flat base and narrow toward their tops.
  if (air.x > 0. && d.y > .004) {
    float wide = clamp(air.y * .55, 160., 1500.);
    float tall = wide * mix(.34, .14, air.x);
    float edge = .5 - .118 * bell;
    float first = air.y / d.y;
    float fine = clamp(1.6 - 2.4 * length(fwidth(d.xz * first / wide)), 0., 1.);
    vec3 sum = vec3(0.); float clear = 1.;
    // Each ray starts at its own height within the first step, so that the steps do not show.
    float early = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715))));
    for (int k = 0; k < LAYERS; k++) {
      float t = (float(k) + early) / float(LAYERS);
      float far = (air.y + tall * t) / d.y;
      vec3 q = vec3((d.xz * far + drift) / wide, 1. + t * tall / wide * 1.4);
      float n = fbm(q);
      float at = edge + .085 * t * t;
      float body = smoothstep(at - .012, at + .05, n) * fine;
      if (body > .004) {
        // Toward the sun it thins out or thickens: that decides which side of a heap is lit.
        float toward = noise(q * 2.03 + 7. + vec3(sunAt.xz, sunAt.y) * .34) - noise(q * 2.03 + 7.);
        float lit = clamp(.30 + .62 * t - 1.1 * toward - 1.6 * (n - at), 0., 1.) * (1. - .75 * air.x);
        float ahead = dot(d, sunAt);
        vec3 c1 = cloudAt(d) * mix(.95, .8, air.x) + day(vec3(0., -1., 0.)) * .25;
        c1 = mix(c1, day(vec3(0., 1., 0.)) * .8 + sunHue * (.52 + .5 * pow(max(0., ahead), 12.)), lit);
        float a = 1. - exp(-body * 9. / float(LAYERS));
        sum += clear * a * c1; clear *= 1. - a;
      }
    }
    // Far off, where one heap hides the next, only their share of the sky is left.
    float share = mix(air.x, 1. - clear, fine);
    vec3 heaps = mix(cloudAt(d) * 1.05 + sunHue * .10 * (1. - air.x), sum / max(1. - clear, 1e-3), fine * step(1e-3, 1. - clear));
    float kept = exp(-min(first, 60000.) * air.z * .45);
    c = mix(c, heaps * kept + skyAt(vec3(d.x, up * .5, d.z)) * (1. - kept), share);
  }
  // Beyond the belt of pines that stands in the scene, a farther one, three kilometres off, shows only its skyline.
  if (d.y < .06) {
    float a = atan(d.x, -d.z) * 57.3; float w = fwidth(d.y) * .7;
    float back = max(crowns(a, .27, .0040, .0115, 5.), .0045) + .0012 * noise(vec3(a * 23., 2., 5.));
    vec3 trees = vec3(.028, .034, .020) * (day(vec3(-d.x, 0., -d.z)) + sunHue * max(0., -dot(d, sunAt)));
    c = mix(c, haze(trees, vec3(0.), d * 3000.), 1. - smoothstep(back - w, back + w, d.y));
  }
  // Thick fog hides the sky itself, except straight up where there is less of it.
  float through = exp(-air.z * 420. / max(up, .02));
  if (air.z > 6e-4) c = mix(skyAt(vec3(d.x, up * .6 + .05, d.z)), c, through);
  gl_FragColor = vec4(c, 1.);
${OUT}
}`,
};

/** Trees: `sway` is how far the wind has the top of each one, in metres, from the physics. */
const TREE = `
attribute vec4 spot; attribute vec2 sway; attribute vec3 glowFrom; attribute vec3 glow;
uniform float tall; uniform float time;
varying vec3 vP; varying vec3 vG;
vec3 stand(vec3 p, out mat3 turn) {
  float c = cos(spot.w), s = sin(spot.w);
  turn = mat3(c, 0., -s, 0., 1., 0., s, 0., c);
  return turn * p;
}
// The share of the light from one side that the crown lets through to here.
attribute vec4 open;
float through(vec3 from, mat3 turn) { return clamp(open.x + 2. * dot(turn * open.yzw, from), 0., 1.); }
`;
export const WOOD = {
  vertex: `
attribute vec4 tint; uniform vec3 sunAt; varying vec3 vN; varying vec3 vC; varying float vOpen; varying float vSun;
${TREE}
attribute float size;
void main() {
  mat3 turn; vec3 p = stand(position * size, turn);
  float h = position.y / tall;
  p.xz += sway * h * sqrt(h);
  vP = p + vec3(spot.x, 0., spot.z); vN = turn * normal; vC = tint.rgb * tint.rgb;
  vG = glow * (.18 + .82 * max(0., dot(vN, glowFrom))) * through(glowFrom, turn);
  vSun = max(0., dot(vN, sunAt)) * through(sunAt, turn);
  vOpen = through(vec3(0., 1., 0.), turn);
  gl_Position = projectionMatrix * viewMatrix * vec4(vP, 1.);
}`,
  fragment: `
varying vec3 vP; varying vec3 vN; varying vec3 vC; varying vec3 vG; varying float vOpen; varying float vSun;
${NOISE}${SKY}
void main() {
  float bark = noise(vec3(vP.x * 14., vP.y * 3.2, vP.z * 14.));
  vec3 c = vC * mix(.45, 1.2, smoothstep(.25, .7, bark));
  c *= vG * lampOn + day(normalize(vN)) * (.08 + .95 * vOpen) + sunHue * vSun;
  gl_FragColor = vec4(haze(c, cameraPosition, vP), 1.);
${OUT}
}`,
};
export const LEAF = {
  vertex: `
attribute vec3 face; attribute vec4 cell; varying vec2 vUv; varying float vKind; varying float vShade; varying vec3 vN; varying float vOpen; varying float vSun; uniform vec3 sunAt;
${TREE}
attribute float size;
void main() {
  mat3 turn; vec3 p = stand(position * size, turn);
  float h = position.y / tall;
  p.xz += sway * h * sqrt(h);
  float s = length(sway);
  p += vec3(sin(time * 5.1 + cell.w * 40.), sin(time * 6.3 + cell.w * 71.), sin(time * 4.4 + cell.w * 23.)) * (.012 + .05 * s) * cell.y;
  vP = p + vec3(spot.x, 0., spot.z);
  vUv = cell.xy; vKind = cell.z; vShade = cell.w; vN = turn * face;
  // A tuft is brightest on the side that faces the light, and leaves let a little of it through from behind.
  vG = glow * (.16 + .84 * smoothstep(-.55, 1., dot(vN, glowFrom))) * through(glowFrom, turn);
  vSun = (.14 + .86 * smoothstep(-.55, 1., dot(vN, sunAt))) * through(sunAt, turn);
  vOpen = through(vec3(0., 1., 0.), turn);
  gl_Position = projectionMatrix * viewMatrix * vec4(vP, 1.);
}`,
  fragment: `
uniform sampler2D leaves; uniform float photo;
varying vec3 vP; varying vec3 vG; varying vec2 vUv; varying float vKind; varying float vShade; varying vec3 vN; varying float vOpen; varying float vSun;
${SKY}
void main() {
  vec4 t = texture2D(leaves, vec2((vUv.x + vKind) / 3., vUv.y));
  // Close to, needles have edges. Far off, a card is a few points wide and lets through what its needles leave open.
  float level = log2(max(length(fwidth(vUv)) * 180., 1.));
  float a = mix(clamp((t.a - .36) / max(fwidth(t.a), .02) + .5, 0., 1.), clamp(t.a * (vKind < .5 ? 1.15 : 1.6), 0., 1.), smoothstep(.6, 2.2, level));
  vec3 c = t.rgb * t.rgb / max(t.a * t.a, .08);
  c *= vKind > 1.5 ? .45 : vKind > .5 ? .8 + .45 * vShade * vShade : .55 + .9 * vShade * vShade;
  // In a photograph for the woods, half a leaf is a leaf at every second point: the picture's own shrinking mixes them.
  float dust = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233)) + vShade * 97.) * 43758.5453);
  if (a < mix(.06, dust, photo)) discard;
  a = mix(a, 1., photo);
  c *= vG * 1.5 * lampOn + (day(normalize(vN)) * (.06 + 1.1 * vOpen) + sunHue * vSun) * .82;
  gl_FragColor = vec4(haze(c, cameraPosition, vP), a);
${OUT}
}`,
};

/** Clumps of grass that turn to the eye and lean with the wind: gusts run over the field as fast as the air does. */
export const GRASS = {
  vertex: `
attribute vec4 spot; attribute vec3 size; attribute vec3 glow;
uniform vec2 wind; uniform vec2 gone; uniform float time;
varying vec3 vP; varying vec2 vUv; varying float vKind; varying float vShade; varying vec3 vG;
${NOISE}
void main() {
  vec2 f = normalize(cameraPosition.xz - spot.xy);
  float c = cos(spot.z), s = sin(spot.z);
  f = mat2(c, -s, s, c) * f;
  vec3 p = vec3(spot.x, position.y * size.y, spot.y) + vec3(f.y, 0., -f.x) * position.x * size.x;
  // Drag on the blades goes with the square of the wind. Stiffness holds the foot, so the lean grows as height squared.
  float gust = noise(vec3((spot.xy - gone) / 9., 3.)) * .7 + noise(vec3((spot.xy - gone) / 3.1, 8.)) * .3;
  vec2 push = wind * length(wind) * .0085 * (.25 + 1.5 * gust);
  push *= min(1., .8 / max(length(push), 1e-3));
  push += vec2(sin(time * 6.1 + size.z * 60.), sin(time * 7.3 + size.z * 91.)) * .012 * length(wind);
  float bent = position.y * position.y * size.y;
  p.xz += push * bent; p.y -= dot(push, push) * bent * .4;
  vP = p; vUv = position.xy + vec2(.5, 0.); vKind = spot.w; vShade = size.z; vG = glow;
  gl_Position = projectionMatrix * viewMatrix * vec4(p, 1.);
}`,
  fragment: `
uniform sampler2D clumps;
varying vec3 vP; varying vec2 vUv; varying float vKind; varying float vShade; varying vec3 vG;
${SKY}
void main() {
  // The lower row of pictures holds single clumps, the upper one drifts of them for the distance.
  float drift = step(3.5, vKind);
  vec4 t = texture2D(clumps, vec2((clamp(vUv.x, .01, .99) + vKind - 4. * drift) / 4., (clamp(vUv.y, .004, .99) + drift) * .5));
  float level = log2(max(length(fwidth(vUv)) * 180., 1.));
  float a = mix(clamp((t.a - .36) / max(fwidth(t.a), .02) + .5, 0., 1.), clamp(t.a * 1.5, 0., 1.), smoothstep(.6, 2.2, level));
  if (a < .06) discard;
  vec3 c = t.rgb * t.rgb / max(t.a * t.a, .08) * (.65 + .7 * vShade);
  // The foot of a clump is in its own shade, and in its neighbours'.
  float free = smoothstep(-.1, .9, vUv.y);
  c *= mix(1., .72, drift);
  // Blades stand upright: a low sun lights them from the side, and shines through them from behind.
  c *= vG * 1.15 * (.25 + .75 * free) * lampOn + day(vec3(0., 1., 0.)) * (.12 + .88 * free) + sunHue * (.25 + .35 * max(0., sunAt.y)) * free * step(0., sunAt.y);
  gl_FragColor = vec4(haze(c, cameraPosition, vP), a);
${OUT}
}`,
};

/** The belt of woods: each tree is a picture of a grown one, turned to the eye. The colours carry their cover with them. */
export const WOODS = {
  vertex: `
attribute vec4 spot; attribute vec2 deep; uniform vec2 sizes[8];
varying vec3 vP; varying vec2 vUv; varying vec2 vDeep; varying float vHigh;
void main() {
  vec2 f = normalize(cameraPosition.xz - spot.xy);
  int k = int(spot.w + .5);
  vec2 wide = sizes[k] * vec2(spot.z, abs(spot.z));
  vP = vec3(spot.x, position.y * wide.y, spot.y) + vec3(f.y, 0., -f.x) * position.x * wide.x;
  vUv = vec2((position.x * .98 + .5 + spot.w) / 8., position.y); vDeep = deep; vHigh = vP.y;
  gl_Position = projectionMatrix * viewMatrix * vec4(vP, 1.);
}`,
  fragment: `
uniform sampler2D album;
varying vec3 vP; varying vec2 vUv; varying vec2 vDeep; varying float vHigh;
${SKY}
void main() {
  vec4 t = texture2D(album, vUv);
  if (t.a < .01) discard;
  // The picture was taken in the open. In a stand, the neighbours' crowns take the sky from what is below them.
  float sky = mix(1., .10 + .90 * smoothstep(6., 18., vHigh), smoothstep(-.1, .25, vDeep.x));
  vec3 c = t.rgb / t.a * (.62 + .48 * vDeep.y) * sky;
  gl_FragColor = vec4(haze(c, cameraPosition, vP), t.a);
${OUT}
  gl_FragColor.rgb *= t.a;
}`,
};
