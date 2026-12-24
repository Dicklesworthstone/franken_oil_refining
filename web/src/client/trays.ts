/**
 * The crude tower at work, in the colors of the temperatures that FORL gives its trays. `data/crude.json` says what every
 * tray holds and passes on, and `plant3d/column.ts` what that makes of it: how deep the froth stands, how full the
 * downcomers are, how fast oil and vapor go. All of it moves here at that speed. The slider picks a tray.
 */
import { AdditiveBlending, BufferAttribute, BufferGeometry, Color, DoubleSide, Group, InstancedBufferAttribute, InstancedMesh, LineSegments, LOD, Matrix4, Mesh, MeshStandardMaterial, Object3D, ShaderMaterial, SRGBColorSpace } from "three";
import { chord, deck, falls, HORN, outline, panels, R, SIDE_R, SIDE_X, sidePanel, SIDES, sideways, STEP, SUMP, TRAYS, valves, WEIR, WET, type Panel, type Wet } from "../plant3d/column";
import tower from "../../data/crude.json";
import type { Tray } from "../crude";
import type { Build } from "./builds";
import { CLEAR, metal } from "./metal";
import { geometry } from "./works";

const kelvins = TRAYS.map((t) => t.kelvin);
const [COLD, HOT] = [Math.min(...kelvins), Math.max(...kelvins)];
/** The coldest tray to the hottest: the reformer's ramp, which gets lighter all the way. */
const RAMP = ["#33206f", "#7a2a8c", "#c23f7f", "#f2705a", "#ffd49a"].map((c) => new Color().setStyle(c, SRGBColorSpace));
export function hue(kelvin: number): Color {
  const at = Math.max(0, Math.min(1, (kelvin - COLD) / (HOT - COLD))) * (RAMP.length - 1);
  const i = Math.min(RAMP.length - 2, Math.floor(at));
  return RAMP[i]!.clone().lerp(RAMP[i + 1]!, at - i);
}
/** The tray that the slider points at, counted from the top. */
export const chosen = (at: number) => 1 + Math.round(at * (TRAYS.length - 1));

/** What a patch of oil is: froth over a deck seen from the cut or from above, oil in a downcomer, oil falling into it, or a still pool. */
const [FACE, TOP, BACKED, FALL, POOL] = [0, 1, 2, 3, 4];
/** The froth stands back from the saw cut by this much, so that one row of valves shows in front of it, and the oil in the downcomers by this. */
const BEHIND = -0.068;
const EDGE = -0.014;

class Oil {
  private spots: number[] = [];
  private ways: number[] = [];
  private color: number[] = [];
  private kind: number[] = [];
  private faces: number[] = [];
  private put(p: [number, number, number], n: [number, number, number], own: [number, number], speed: number, deep: number, c: Color, what: number, id: number) {
    this.spots.push(...p, ...n);
    this.ways.push(own[0], own[1], speed, deep);
    this.color.push(c.r, c.g, c.b);
    this.kind.push(what, id);
    return this.kind.length / 2 - 1;
  }
  /** An upright patch in the saw cut. `run` counts meters the way the oil goes. */
  face(x0: number, x1: number, y0: number, y1: number, speed: number, deep: number, c: Color, what: number, id: number, run = 1) {
    const ids = ([[x0, y0], [x1, y0], [x1, y1], [x0, y1]] as const).map(([x, y]) => this.put([x, y, what === FACE ? BEHIND : EDGE], [0, 0, 1], [x * run, y - y0], speed, deep, c, what, id));
    this.faces.push(ids[0]!, ids[1]!, ids[2]!, ids[0]!, ids[2]!, ids[3]!);
  }
  /** Oil that leaves a weir at `x` with this speed and falls to `low`. It counts meters from the weir, and down from its crest. */
  fall(x: number, crest: number, low: number, speed: number, thick: number, c: Color, id: number, run: number, z: number) {
    const reach = speed * Math.sqrt((2 * (crest - low)) / 9.80665) + thick;
    const ids = ([[0, 0], [reach, 0], [reach, crest - low], [0, crest - low]] as const).map(([u, d]) => this.put([x + run * u, crest + thick - d, z], [0, 0, 1], [u, d - thick], speed, thick, c, FALL, id));
    this.faces.push(ids[0]!, ids[1]!, ids[2]!, ids[0]!, ids[2]!, ids[3]!);
  }
  /** What lies level behind it, as far as the wall. */
  top(x0: number, x1: number, y: number, r: number, off: number, speed: number, deep: number, c: Color, what: number, id: number, run = 1) {
    const ids = outline(x0, x1, r - 0.01).map(([x, d]) => this.put([off + x, y, BEHIND - d], [0, 1, 0], [x * run, -d], speed, deep, c, what, id));
    for (let i = 1; i < ids.length - 1; i++) this.faces.push(ids[0]!, ids[i]!, ids[i + 1]!);
  }
  drawn() {
    const g = new BufferGeometry();
    const n = this.kind.length / 2;
    const [position, normal] = [new Float32Array(n * 3), new Float32Array(n * 3)];
    for (let i = 0; i < n; i++) for (let k = 0; k < 3; k++) [position[i * 3 + k], normal[i * 3 + k]] = [this.spots[i * 6 + k]!, this.spots[i * 6 + 3 + k]!];
    g.setAttribute("position", new BufferAttribute(position, 3));
    g.setAttribute("normal", new BufferAttribute(normal, 3));
    g.setAttribute("way", new BufferAttribute(new Float32Array(this.ways), 4));
    g.setAttribute("warm", new BufferAttribute(new Float32Array(this.color), 3));
    g.setAttribute("sort", new BufferAttribute(new Float32Array(this.kind), 2));
    return g.setIndex(this.faces);
  }
}
/** The froth on one deck, and the oil that it sends down to the next. `next` is the deck or the pool that it lands on. */
function tray(oil: Oil, t: Tray, w: Wet, y: number, next: number, over: Panel[], down: [number, number][], r: number, off: number, id: number) {
  const c = hue(t.kelvin);
  for (const p of over) {
    const run = Math.sign(p.to - p.from);
    const [a, b] = run > 0 ? [p.from, p.to] : [p.to, p.from];
    oil.face(off + a, off + b, y, y + w.froth * 1.22, w.across, w.froth, c, FACE, id, run);
    oil.top(a, b, y + w.froth * 0.92, r, off, w.across, w.froth, c, TOP, id, run);
  }
  for (const [a, b] of down) {
    const level = Math.min(y - 0.02, next + w.backed);
    oil.face(off + a, off + b, next + 0.002, level, w.down, level - next, c, BACKED, id);
    oil.top(a, b, level, r, off, 0.05, w.froth, c, TOP, id);
    // Over every weir that opens on this downcomer a sheet of oil drops to its level.
    for (const p of over) {
      if (p.to < a - 0.01 || p.to > b + 0.01) continue;
      const run = Math.sign(p.to - p.from);
      for (const z of [EDGE, -0.10, -0.24, -0.45]) oil.fall(off + p.to + run * 0.005, y + WEIR, level, w.across, Math.min(0.09, w.froth * 0.55), c, id, run, z);
    }
  }
}

function froth(chosenTray: { value: number }, time: { value: number }) {
  const m = new MeshStandardMaterial({ roughness: 0.42, metalness: 0, side: DoubleSide });
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { chosenTray, time });
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute vec4 way; attribute vec3 warm; attribute vec2 sort; varying vec4 vWay; varying vec3 vWarm; varying vec2 vSort;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvWay = way; vWarm = warm; vSort = sort;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>
varying vec4 vWay; varying vec3 vWarm; varying vec2 vSort; uniform float chosenTray; uniform float time;
vec2 roll2(vec2 p) { p = vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3))); return fract(sin(p) * 43758.5453); }
// Bubbles that crowd each other: how far this point is from the film between the nearest two, and which bubble it is in.
vec3 foam(vec2 p, float alive) {
  vec2 c = floor(p), f = p - c; float near = 9., next = 9., own = 0.;
  for (int j = -1; j < 2; j++) for (int i = -1; i < 2; i++) {
    vec2 o = vec2(i, j), h = roll2(c + o), at = o + .5 + .36 * sin(alive + 6.2831 * h) - f; float d = dot(at, at);
    if (d < near) { next = near; near = d; own = h.x; } else next = min(next, d);
  }
  return vec3(sqrt(next) - sqrt(near), sqrt(near), own);
}
/** A bubble with a round body: how light it is here, the lamp's spot on it, and which one it is. */
vec4 bubble(vec2 p, float alive) {
  vec3 f = foam(p, alive);
  float rim = smoothstep(.55, .08, f.x), core = smoothstep(.0, .5, f.y);
  return vec4(mix(.30, 1., max(rim, core * .55)), smoothstep(.16, .05, f.y) * step(.35, f.z), f.z, f.y);
}
float grain2(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f); return mix(mix(roll2(i).x, roll2(i + vec2(1., 0.)).x, f.x), mix(roll2(i + vec2(0., 1.)).x, roll2(i + 1.).x, f.x), f.y); }
float fbm2(vec2 p) { return grain2(p) * .6 + grain2(p * 2.1 + 5.) * .4; }`)
      .replace("#include <color_fragment>", `
float far_ = max(length(dFdx(vWay.xy)), length(dFdy(vWay.xy)));
int what = int(vSort.x + .5); float lift_ = clamp(vWay.y / max(vWay.w, .01), 0., 1.);
// Three tones of the tray's color: in the shade, in the light, and where a film catches the lamp.
float light = 1., shine = 0.;
float crest = vWay.w;
if (what == ${FACE}) {
  // Froth: mostly oil at the deck, where the jets break into it, and mostly gas at the top. Its surface heaves.
  crest *= 1. + .34 * (fbm2(vec2((vWay.x - vWay.z * time) * 7., time * 2.6)) - .5);
  if (vWay.y > crest) discard;
  float seen = clamp(2.2 - 7. * far_ / .034, 0., 1.);
  vec2 at = vec2(vWay.x - vWay.z * time, vWay.y - .30 * time);
  vec4 b = bubble(at / .034, time * 3.), s_ = bubble(at / .013 + 7.3, time * 5.);
  float small_ = smoothstep(.75, .1, lift_);
  light = mix(.70, .34 + .80 * mix(b.x, s_.x, small_), seen) * (.80 + .34 * lift_); shine = mix(b.y, s_.y * .6, small_) * seen;
} else if (what == ${TOP}) {
  // From above it is foam. Further off, or seen along the surface, only its larger clumps can be told apart.
  vec2 at = vec2(vWay.x - vWay.z * time, vWay.y);
  float step_ = clamp(log2(max(far_ * 7. / .036, 1.)), 0., 3.), low = floor(step_);
  vec4 b = bubble(at / (.036 * exp2(low)), time * 4. / (1. + low)), n_ = bubble(at / (.036 * exp2(low + 1.)) + 3.1, time * 4. / (2. + low));
  float seen = clamp(2.2 - 7. * far_ / .29, 0., 1.);
  light = mix(.66, .36 + .74 * mix(b.x, n_.x, step_ - low), seen) * (.82 + .30 * fbm2(at * 3.5 + time * .6)); shine = mix(b.y, n_.y, step_ - low) * seen * .7 / (1. + low);
} else if (what == ${BACKED}) {
  // On its way down the oil lets its gas go: fewer bubbles toward the slot.
  float seen = clamp(2.2 - 7. * far_ / .024, 0., 1.);
  vec4 b = bubble(vec2(vWay.x, vWay.y + vWay.z * time) / .024, time * 1.5);
  float wide_ = .62 * smoothstep(.0, .55, lift_ * 1.45 - b.z), gas = 1. - smoothstep(wide_ - .12, wide_, b.w);
  light = mix(.62, .46 + gas * (b.x * .62 - .10), seen); shine = b.y * gas * step(.3, wide_) * seen;
} else if (what == ${FALL}) {
  // The sheet bends down like anything that is thrown: by then it has gone this far.
  float t_ = sqrt(max(vWay.y, 0.) * 2. / 9.80665), middle = vWay.z * t_, slack = 1. / (1. + 5. * t_);
  float torn = fbm2(vec2(vWay.x * 15. + vSort.y, (vWay.y - 1.4 * time) * 5.)), half_ = vWay.w * .5 * slack;
  float d = abs(vWay.x - middle - half_) - half_ * (.70 + .50 * torn);
  if (d > 0. || (vWay.y < 0. && vWay.x > vWay.w * 1.2)) discard;
  float strand = fbm2(vec2(vWay.x * 90., (vWay.y - 1.4 * time) * 5.));
  light = .42 + .85 * strand; shine = smoothstep(.62, .85, strand) * .5;
} else {
  // Still oil: slow streaks, and a bright line where it meets the vapor.
  float seen = clamp(1.5 - 8. * far_, 0., 1.);
  light = .56 + .12 * seen * (fbm2(vec2(vWay.x * 1.1 + time * .03, vWay.y * 2.6 - time * .02)) - .5) + .3 * smoothstep(.05, .0, vWay.w - vWay.y);
}
// The chosen tray is lit, and a white line runs along its surface.
float mine = 1. - step(.5, abs(vSort.y - chosenTray));
light *= mix(1., 1.22, mine);
float line_ = mine * float(what == ${FACE}) * (1. - smoothstep(.0, max(.006, far_ * 1.6), abs(crest - vWay.y - max(.003, far_ * .8))));
vec3 tone = mix(vWarm * light, vec3(1.), shine * .55);
diffuseColor.rgb = tone * .16;`)
      .replace("#include <emissivemap_fragment>", "totalEmissiveRadiance += tone * .88 + vec3(1.) * line_ * 1.5;");
  };
  m.customProgramCacheKey = () => "froth";
  return m;
}

/** Every wisp of vapor is a curl of short lines: where it is now, and where it was at a few moments before. */
const TRAIL = 0.16;
const BITS = 7;
const VAPOR = {
  vertex: `
attribute vec3 to; attribute vec3 warm; attribute vec3 beat; uniform float time; varying vec4 vC;
void main() {
  // beat: the seconds that the way takes, when it starts, and how long ago this point of the curl is.
  float t = mod(time + beat.y, beat.x + .2) - beat.z, part = clamp(t / beat.x, 0., 1.), a = beat.y * 37.;
  vec3 p = position;
  // Out of the valve sideways, then up, rolling as it goes.
  float jet = 1. - exp(-t * 14.), roll = smoothstep(0., .35, part) * min(1., abs(to.y - position.y) / beat.x / .7);
  p.x = mix(position.x, to.x, smoothstep(.1, 1., part)) + .035 * jet * sin(a) + .030 * roll * (sin(t * 11. + a) + .5 * sin(t * 23. + a * 1.7));
  p.y = mix(position.y, to.y, part * (1.25 - .25 * part));
  p.z = mix(position.z, to.z, part) + .035 * jet * cos(a) + .030 * roll * cos(t * 13. + a * 2.3);
  float seen = step(0., t) * step(t, beat.x) * smoothstep(.02, .14, part) * (1. - smoothstep(.80, 1., part));
  vC = vec4(mix(warm, vec3(1.), .30), seen * pow(1. - beat.z / ${TRAIL.toFixed(2)}, 1.5));
  gl_Position = projectionMatrix * viewMatrix * vec4(p, 1.);
}`,
  fragment: `varying vec4 vC; void main() { gl_FragColor = vec4(vC.rgb * vC.a * .62, 1.);
#include <colorspace_fragment>
}`,
};

export const crude: Build = (drawn, _, small) => {
  const group = new Group();
  const paint = metal();
  const steel = new Mesh(geometry(drawn.still), paint);
  steel.castShadow = steel.receiveShadow = true;
  group.add(steel);
  const [time, probe] = [{ value: 0 }, { value: 0 }];

  // Oil: on every deck, in every downcomer, and in the feet of the towers.
  const oil = new Oil();
  TRAYS.forEach((t, i) => {
    const n = i + 1;
    tray(oil, t, WET[i]!, deck(n), n < TRAYS.length ? deck(n + 1) : SUMP, panels(n), falls(n), R, 0, n);
  });
  // The oil that comes back from outside lands beside the top tray's two passes.
  const [first, cold] = [WET[0]!, hue(TRAYS[0]!.kelvin)];
  for (const [a, b] of falls(2)) {
    const level = deck(1) + first.clear * 2;
    oil.face(a, b, deck(1), level, 0.02, first.clear * 2, cold, BACKED, 1);
    oil.top(a, b, level, R, 0, 0.05, first.froth, cold, TOP, 1);
    for (const z of [-0.26, -0.36, -0.47, -0.6]) for (const run of [-1, 1]) oil.fall((a + b) / 2, deck(1) + 0.36, level, 0.12, 0.05, cold, 1, run, z);
  }
  const heavy = hue(TRAYS.at(-1)!.kelvin);
  const pool = (x: number, r: number, level: number, foot: number, c: Color) => {
    // Down to the head, which is an ellipse half as deep as it is wide.
    const n = 24;
    for (let i = 0; i < n; i++) {
      const [a, b] = [-r + (2 * r * i) / n, -r + (2 * r * (i + 1)) / n];
      const low = foot - chord(Math.min(Math.abs(a), Math.abs(b)), r) / 2;
      oil.face(x + a, x + b, low + 0.01, level, 0, level - low, c, POOL, 0);
    }
    oil.top(-r + 0.01, r - 0.01, level, r, x, 0, 1, c, POOL, 0);
  };
  pool(0, R - 0.01, SUMP, 6.0, heavy);
  for (const s of SIDES) {
    s.trays.forEach((t, i) => {
      const way = sideways(i);
      const edge = sidePanel(i).to;
      tray(oil, t, s.wet[i]!, s.decks[i]!, i < s.decks.length - 1 ? s.decks[i + 1]! : s.level, [sidePanel(i)], [way > 0 ? [edge, SIDE_R] : [-SIDE_R, edge]], SIDE_R, SIDE_X, -1);
    });
    pool(SIDE_X, SIDE_R - 0.005, s.level, s.foot, hue(s.trays.at(-1)!.kelvin));
  }
  const wet = new Mesh(oil.drawn(), froth(probe, time));
  wet.receiveShadow = true;
  group.add(wet);

  // The wall behind takes the color of the trays in front of it.
  const lining = (r: number, x: number, levels: [y: number, kelvin: number][]) => {
    const n = 40;
    const [spots, colors, normals, faces]: [number[], number[], number[], number[]] = [[], [], [], []];
    levels.forEach(([y, kelvin], j) => {
      const c = hue(kelvin);
      for (let i = 0; i <= n; i++) {
        const a = Math.PI * (1 + i / n);
        spots.push(x + Math.cos(a) * r, y, Math.sin(a) * r);
        normals.push(-Math.cos(a), 0, -Math.sin(a));
        colors.push(c.r, c.g, c.b);
        if (i < n && j) faces.push((j - 1) * (n + 1) + i, (j - 1) * (n + 1) + i + 1, j * (n + 1) + i + 1, (j - 1) * (n + 1) + i, j * (n + 1) + i + 1, j * (n + 1) + i);
      }
    });
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(new Float32Array(spots), 3));
    g.setAttribute("normal", new BufferAttribute(new Float32Array(normals), 3));
    g.setAttribute("color", new BufferAttribute(new Float32Array(colors), 3));
    return g.setIndex(faces);
  };
  const warm = new MeshStandardMaterial({ roughness: 0.7, metalness: 0.1, side: DoubleSide, vertexColors: true });
  warm.onBeforeCompile = (s) => void (s.fragmentShader = s.fragmentShader.replace("#include <emissivemap_fragment>", `
// From afar the wall shows how warm it is. From close by it is steel that only reflects some of that.
float off_ = smoothstep(4., 34., length(vViewPosition));
diffuseColor.rgb = mix(mix(vec3(.17, .16, .15), vColor, .22), vColor * .5, off_); totalEmissiveRadiance += vColor * mix(.05, .30, off_);`));
  warm.customProgramCacheKey = () => "lining";
  const top = deck(1) + 1.6;
  for (const g of [
    lining(R - 0.012, 0, [[top, TRAYS[0]!.kelvin], ...TRAYS.map((t, i): [number, number] => [deck(i + 1), t.kelvin]), [SUMP - 2, TRAYS.at(-1)!.kelvin]]),
    ...SIDES.map((s) => lining(SIDE_R - 0.008, SIDE_X, [[s.top - 0.05, s.trays[0]!.kelvin], ...s.trays.map((t, i): [number, number] => [s.decks[i]!, t.kelvin]), [s.foot + 0.05, s.trays.at(-1)!.kelvin]])),
  ]) {
    // Without shadows: the light grazes this wall, and its shadow would come out in stripes.
    group.add(new Mesh(g, warm));
  }

  // Valves, near the cut, where they can be seen. From afar a tray shows none.
  const one = geometry(drawn.parts.valve!);
  const deep = small ? 0.4 : 1.1;
  const m4 = new Matrix4();
  const deckful = (spots: [number, number][], x: number, y: number) => {
    const mesh = new InstancedMesh(one.clone(), paint, spots.length);
    spots.forEach(([u, z], i) => mesh.setMatrixAt(i, m4.makeTranslation(x + u, y, z)));
    mesh.geometry.setAttribute("shadeOf", new InstancedBufferAttribute(new Float32Array(spots.length).fill(0.56), 1));
    mesh.computeBoundingSphere();
    mesh.receiveShadow = true;
    const far = new LOD();
    far.addLevel(mesh, 0);
    far.addLevel(new Object3D(), 26);
    // Distances are measured from where the tray is.
    far.position.set(0, 0, 0);
    return far;
  };
  TRAYS.forEach((_, i) => {
    const spots = panels(i + 1).flatMap((p) => valves(p.from, p.to, deep));
    const far = deckful(spots, 0, 0);
    far.position.y = deck(i + 1) + WET[i]!.lift;
    group.add(far);
  });
  for (const s of SIDES) s.decks.forEach((y, i) => {
    const far = deckful(valves(sidePanel(i).from, sidePanel(i).to, deep, SIDE_R), 0, 0);
    far.position.set(SIDE_X, y + s.wet[i]!.lift, 0);
    group.add(far);
  });

  // Vapor: as many wisps from tray to tray as there is vapor.
  const [spots, tos, colors, beats]: [number[], number[], number[], number[]] = [[], [], [], []];
  let seed = 11;
  const roll = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const between = (list: Panel[]) => {
    const p = list[Math.floor(roll() * list.length)]!;
    return p.from + (p.to - p.from) * (0.04 + 0.92 * roll());
  };
  const rising = (volume: number, speed: number, low: number, high: number, below: Panel[], above: Panel[], c: Color, r: number, off: number) => {
    const n = Math.ceil(volume * (high - low) * (small ? 2.6 : 5.4));
    for (let j = 0; j < n; j++) {
      const x0 = between(below);
      // It goes up nearly straight, to a valve that is close by.
      const near = above.map((p) => Math.max(Math.min(p.from, p.to) + 0.06, Math.min(Math.max(p.from, p.to) - 0.06, x0))).sort((a, b) => Math.abs(a - x0) - Math.abs(b - x0))[0]!;
      const x1 = near + (near === x0 ? 0.1 * (roll() - 0.5) : 0);
      const reach = Math.min(chord(x0, r), chord(x1, r)) - 0.12;
      const z = -0.038 - Math.max(0, Math.min(reach, 1.5)) * (roll() < 0.4 ? 0 : roll() ** 1.6);
      const [takes, start] = [(high - low) / speed, roll() * 60];
      for (let bit = 0; bit < BITS; bit++) for (const ago of [bit, bit + 1]) {
        spots.push(off + x0, low, z);
        tos.push(off + x1, high, z);
        colors.push(c.r, c.g, c.b);
        beats.push(takes, start, (ago / BITS) * TRAIL);
      }
    }
  };
  TRAYS.forEach((t, i) => {
    if (!i) return;
    const [n, w] = [i + 1, WET[i]!];
    const under = n === tower.feed.tray ? TRAYS[n]! : t;
    rising((under.vapor + under.steam) / under.thin, w.vapor, deck(n) + 0.012, deck(n - 1) - 0.01, panels(n), panels(n - 1), hue(t.kelvin), R, 0);
  });
  // The crude comes out from under the horn: what has boiled rises, and the rest rains on the tray below.
  const inlet = { ...tower.feed, tray: TRAYS[tower.feed.tray - 1]! };
  const [lip, over, under] = [deck(tower.feed.tray) + HORN.lip, deck(tower.feed.tray - 1) - 0.01, deck(tower.feed.tray) + WET[tower.feed.tray - 1]!.froth];
  const flash = (n: number, high: number, speed: number) => {
    const c = hue(inlet.kelvin);
    for (let j = 0; j < n; j++) {
      const a = HORN.from + 0.05 + (3 * Math.PI - 2 * HORN.from - 0.1) * roll();
      const [r, way] = [R - 0.08 - (HORN.deep - 0.16) * roll(), high > lip ? 0.35 + 0.65 * roll() : 0.88 + 0.1 * roll()];
      const [takes, start] = [Math.abs(high - lip) / speed, roll() * 60];
      for (let bit = 0; bit < BITS; bit++) for (const ago of [bit, bit + 1]) {
        spots.push(Math.cos(a) * r, lip, Math.sin(a) * r);
        tos.push(Math.cos(a) * r * way, high, Math.sin(a) * r * way);
        colors.push(c.r, c.g, c.b);
        beats.push(takes, start, (ago / BITS) * TRAIL * (high > lip ? 1 : 0.4));
      }
    }
  };
  const boiled = (inlet.flow * inlet.vapor) / inlet.tray.thin;
  flash(Math.ceil(boiled * (over - lip) * (small ? 2.6 : 5.4)), over, WET[tower.feed.tray - 2]!.vapor);
  flash(small ? 120 : 260, under, Math.sqrt((lip - under) * 9.80665 / 2));
  // Steam rises to the lowest tray from its pipe over the residue.
  const { pascal, kelvin } = TRAYS.at(-1)!;
  const steam = (tower.steam * 8.314462 * kelvin) / (pascal * 0.018015);
  rising(steam, steam / (Math.PI * R * R), SUMP + 0.05, deck(TRAYS.length) - 0.01, panels(TRAYS.length), panels(TRAYS.length), hue(kelvin), R, 0);
  // Over the top tray it gathers toward the pipe in the head, and under the lowest there is only steam.
  rising((TRAYS[0]!.vapor + TRAYS[0]!.steam) / TRAYS[0]!.thin, WET[0]!.vapor, deck(1) + 0.012, top + 0.9, panels(1), [{ from: -0.5, to: 0.5 }], hue(TRAYS[0]!.kelvin), R, 0);
  for (const s of SIDES) s.trays.forEach((t, i) => {
    const high = i ? s.decks[i - 1]! - 0.01 : s.top + 0.2;
    rising(((t.vapor + t.steam) / t.thin) * 4, s.wet[i]!.vapor, s.decks[i]! + 0.012, high, [sidePanel(i)], [sidePanel(Math.max(0, i - 1))], hue(t.kelvin), SIDE_R, SIDE_X);
  });
  const g = new BufferGeometry();
  for (const [name, list] of [["position", spots], ["to", tos], ["warm", colors], ["beat", beats]] as const) g.setAttribute(name, new BufferAttribute(new Float32Array(list), 3));
  const wisps = new LineSegments(g, new ShaderMaterial({ vertexShader: VAPOR.vertex, fragmentShader: VAPOR.fragment, transparent: true, depthWrite: false, blending: AdditiveBlending, uniforms: { time } }));
  wisps.layers.set(CLEAR);
  wisps.frustumCulled = false;
  wisps.renderOrder = 3;
  group.add(wisps);

  let n = 1;
  const hourly = (kgs: number) => Math.round(kgs * 3.6);
  const celsius = (kelvin: number) => Math.round(kelvin - 273.15);
  return {
    group,
    load(at) {
      n = chosen(at);
      probe.value = n;
    },
    level: () => deck(n) + STEP * 0.36,
    pose: (_m, dt) => void (time.value += dt),
    read() {
      const t = TRAYS[n - 1]!;
      return [n, celsius(t.kelvin), t.measured ? celsius(t.measured) : "–", hourly(t.vapor + t.steam), hourly(t.liquid)];
    },
  };
};
