/**
 * The steam reformer's furnace at work. The slider goes down one tube of its 520, and the readings are those of FORL's model at
 * that depth (`data/tubes.json`). That tube is sawn in half, and the rings of catalyst in it lie where they came to rest when
 * `engine/src/bin/rings_poured.rs` poured them in one by one. Rings glow as a black body does at the gas's temperature there.
 */
import {
  AdditiveBlending, BufferAttribute, BufferGeometry, Color, CustomBlending, CylinderGeometry, DataTexture, FloatType, Group, InstancedBufferAttribute, InstancedBufferGeometry, InstancedMesh,
  LinearFilter, LineSegments, Matrix4, Mesh, MeshStandardMaterial, OneFactor, OneMinusSrcAlphaFactor, PlaneGeometry, RGBAFormat, ShaderMaterial, Vector3,
} from "three";
import { FIRES, FLAME, FLOOR, INNER, lane, OUTER, RING, ROOF, ROWS, row, SHOWN, TUBES } from "../plant3d/fired";
import { bed, REACH, type Lying } from "../rings";
import type { Build } from "./builds";
import { CLEAR, metal } from "./metal";
import type { Facts } from "./motion";
import { geometry } from "./works";

declare const RINGS_URL: string;

const { depths } = TUBES;
type Column = keyof (typeof depths)[number];
/** Between the depths that the file lists. */
export function deep(down: number, of: Column): number {
  const i = Math.max(1, depths.findIndex((d) => d.down >= down));
  const [a, b] = [depths[i - 1]!, depths[i]!];
  return a[of] + ((b[of] - a[of]) * Math.max(0, down - a.down)) / (b.down - a.down);
}
/** Rings this far from the slider's depth are drawn whole, the others roughly [m]. */
const NEAR = 0.5;
/** The gas between the rings is this much slower than it is. */
export const SLOWED = 10;

/**
 * What a camera sees of a black body, against one at the temperature of the tubes' walls. Between the coldest gas and the hottest
 * the light grows eight thousandfold, and to the wall eleven thousandfold, more than a screen has. So the root of it is taken, as an eye would.
 */
function shine(known: Facts): (kelvin: number) => Color {
  const [cold, hot] = [known.furnace[5]!, known.furnace[6]!];
  const at = (kelvin: number) => {
    const x = Math.max(0, Math.min(254.999, ((kelvin - cold) / (hot - cold)) * 255));
    const [i, part] = [Math.floor(x), x % 1];
    return [0, 1, 2].map((k) => known.glow[i * 3 + k]! ** (1 - part) * known.glow[i * 3 + 3 + k]! ** part) as [number, number, number];
  };
  const light = ([r, g, b]: [number, number, number]) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
  const full = light(at(TUBES.wall));
  return (kelvin) => {
    const c = at(kelvin);
    const most = Math.max(...c, 1e-30);
    return new Color(c[0] / most, c[1] / most, c[2] / most).multiplyScalar(Math.sqrt(light(c) / full));
  };
}

/** Everything in the tube is lit by the lamp and by its own heat, and nothing in front of the saw's cut is there any more. */
function baked(heat: DataTexture, probe: { value: number }, kind: "whole" | "rough" | "cut") {
  const m = new MeshStandardMaterial({ color: kind === "cut" ? 0x7d776c : 0x4b4843, roughness: 0.92, metalness: 0 });
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { heat: { value: heat }, probe });
    const cut = kind === "cut";
    s.vertexShader = s.vertexShader
      .replace("#include <common>", `#include <common>
varying vec3 vAt; uniform float probe;${cut ? "\nattribute vec3 mid; attribute vec3 axis; varying vec3 vMid; varying vec3 vAxis;" : ""}`)
      .replace("#include <begin_vertex>", cut
        ? "vec3 transformed = vec3(mid.xy + position.xy, 0.); vAt = transformed; vMid = mid; vAxis = axis;"
        : `#include <begin_vertex>
${kind === "rough" ? `if (abs(instanceMatrix[3].y - probe) < ${NEAR.toFixed(3)}) transformed = vec3(0.);` : ""}
vAt = (instanceMatrix * vec4(transformed, 1.)).xyz;`);
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>
varying vec3 vAt; uniform sampler2D heat;${cut ? " varying vec3 vMid; varying vec3 vAxis;" : ""}
float speck(vec3 p) { return fract(sin(dot(floor(p), vec3(12.9898, 78.233, 37.719))) * 43758.5453); }`)
      .replace("#include <clipping_planes_fragment>", `#include <clipping_planes_fragment>
${cut
  ? `vec3 off = vAt - vMid; float up = dot(off, vAxis), out_ = length(off - up * vAxis);
if (abs(up) > ${(RING.high / 2).toFixed(5)} || out_ > ${(TUBES.ring / 2).toFixed(5)} || out_ < ${(RING.hole / 2).toFixed(5)}) discard;`
  : "if (vAt.z > 0.) discard;"}`)
      .replace("#include <color_fragment>", `
float foot = max(length(dFdx(vAt)), length(dFdy(vAt)));
diffuseColor.rgb *= mix(1., .8 + .4 * speck(vAt * 1400.), clamp(1.6 - foot * 2600., 0., 1.));
// The camera is set for what glows, so the lamp counts for less where that is much.
vec3 own = texture2D(heat, vec2((${ROOF.toFixed(3)} - vAt.y) / ${TUBES.length.toFixed(3)}, .5)).rgb;
diffuseColor.rgb *= 1. - .85 * own.r;
// From afar a ring is smaller than a pixel. Then all of them look alike, or they would flicker.
float afar = clamp(foot * 300. - .6, 0., 1.);${cut ? "\ndiffuseColor.rgb *= mix(1., .34, afar);" : ""}`)
      .replace("#include <emissivemap_fragment>", `
// A hollow between hot rings is brighter than their skin, for it sees nothing else that is hot.
totalEmissiveRadiance += own * ${cut ? "mix(.62, .86, afar)" : ".86"};`)
      .replace("#include <normal_fragment_maps>", `#include <normal_fragment_maps>
normal = normalize(mix(normal, vec3(0., 0., 1.), afar));`);
  };
  m.customProgramCacheKey = () => `ring-${kind}`;
  return m;
}

/** The rings of the tube that is sawn open, from its foot up: those that nothing of remains are left out. */
function pour(lying: Lying[], ring: BufferGeometry, heat: DataTexture, probe: { value: number }) {
  const left = lying.filter((r) => r.z < REACH);
  const n = left.length;
  const x = row(SHOWN);
  const [spots, up, m] = [new Float32Array(n * 16), new Vector3(0, 1, 0), new Matrix4()];
  const [mids, axes] = [new Float32Array(n * 3), new Float32Array(n * 3)];
  left.forEach((r, i) => {
    const axis = new Vector3(...r.axis);
    // Any turn that brings the ring's axis to where it lies will do: a ring looks the same from all sides.
    const side = new Vector3().crossVectors(Math.abs(axis.y) < 0.9 ? up : new Vector3(1, 0, 0), axis).normalize();
    m.makeBasis(side, axis, new Vector3().crossVectors(side, axis)).setPosition(x + r.x, FLOOR + r.y, r.z).toArray(spots, i * 16);
    mids.set([x + r.x, FLOOR + r.y, r.z], i * 3);
    axes.set(r.axis, i * 3);
  });
  const most = Math.ceil((n / TUBES.length) * NEAR * 2 * 1.15);
  const whole = new InstancedMesh(ring, baked(heat, probe, "whole"), most);
  const rough = new InstancedMesh(new CylinderGeometry(TUBES.ring / 2, TUBES.ring / 2, RING.high, 9), baked(heat, probe, "rough"), n);
  (rough.instanceMatrix.array as Float32Array).set(spots);
  const face = new InstancedBufferGeometry();
  const plane = new PlaneGeometry(2 * REACH, 2 * REACH);
  face.setIndex(plane.index);
  for (const name of ["position", "normal", "uv"]) face.setAttribute(name, plane.getAttribute(name));
  const [mid, axis] = [mids, axes].map(() => new InstancedBufferAttribute(new Float32Array(most * 3), 3)) as [InstancedBufferAttribute, InstancedBufferAttribute];
  face.setAttribute("mid", mid);
  face.setAttribute("axis", axis);
  const cut = new Mesh(face, baked(heat, probe, "cut"));
  for (const o of [whole, rough, cut]) o.frustumCulled = false;
  const heights = left.map((r) => FLOOR + r.y);
  const first = (y: number) => {
    let [low, high] = [0, n];
    while (low < high) {
      const i = (low + high) >> 1;
      if (heights[i]! < y) low = i + 1;
      else high = i;
    }
    return low;
  };
  return {
    drawn: [whole, rough, cut],
    /** Draws the rings round this height whole. */
    at(y: number) {
      const from = first(y - NEAR);
      const to = Math.min(first(y + NEAR), from + most);
      (whole.instanceMatrix.array as Float32Array).set(spots.subarray(from * 16, to * 16));
      whole.count = to - from;
      (mid.array as Float32Array).set(mids.subarray(from * 3, to * 3));
      (axis.array as Float32Array).set(axes.subarray(from * 3, to * 3));
      face.instanceCount = to - from;
      for (const a of [whole.instanceMatrix, mid, axis]) a.needsUpdate = true;
    },
  };
}

/** Gas on its way down between the rings. It is seen in the gaps, for the rings are in front of it everywhere else. */
const GAS = {
  vertex: `
attribute vec4 way; uniform float gone; uniform float probe; varying float vSeen;
void main() {
  // position.x is how far behind the wisp's head this point is [m].
  float span = ${(NEAR * 2).toFixed(3)}, y = probe + span * .5 - mod(way.x + gone, span) + position.x;
  float turn = way.y + sin(y * 61. + way.w) * .9 + sin(y * 143. + way.w * 3.) * .5, r = way.z + .004 * sin(y * 97. + way.w * 5.);
  vec3 p = vec3(${row(SHOWN).toFixed(4)} + cos(turn) * r, y, -abs(sin(turn)) * r - .0006);
  vSeen = (1. - position.x / .036) * smoothstep(0., .08, position.x / .036) * (1. - smoothstep(span * .36, span * .5, abs(y - probe))) * step(y, ${ROOF.toFixed(3)}) * step(${FLOOR.toFixed(3)}, y);
  vec4 a = viewMatrix * vec4(p, 1.);
  // From further off the lines would run together.
  vSeen *= 1. - smoothstep(1.1, 2.6, -a.z);
  gl_Position = projectionMatrix * a;
}`,
  fragment: `varying float vSeen; void main() { gl_FragColor = vec4(vec3(.55, .80, 1.) * vSeen * .7, 1.);
#include <colorspace_fragment>
}`,
};
const dice = (seed: number) => () => (seed = (seed * 16807) % 2147483647) / 2147483647;
function flow(small: boolean, probe: { value: number }) {
  const [spots, ways]: [number[], number[]] = [[], []];
  const roll = dice(23);
  const bits = 14;
  for (let i = 0; i < (small ? 260 : 520); i++) {
    const way = [roll() * NEAR * 2, roll() * Math.PI, INNER * 0.96 * Math.sqrt(roll()), roll() * 6.28];
    for (let b = 0; b < bits; b++) for (const at of [b, b + 1]) {
      spots.push((at / bits) * 0.036, 0, 0);
      ways.push(...way);
    }
  }
  const g = new BufferGeometry();
  g.setAttribute("position", new BufferAttribute(new Float32Array(spots), 3));
  g.setAttribute("way", new BufferAttribute(new Float32Array(ways), 4));
  const gone = { value: 0 };
  const lines = new LineSegments(g, new ShaderMaterial({ vertexShader: GAS.vertex, fragmentShader: GAS.fragment, transparent: true, depthWrite: false, blending: AdditiveBlending, uniforms: { gone, probe } }));
  lines.layers.set(CLEAR);
  lines.frustumCulled = false;
  lines.renderOrder = 4;
  return { lines, gone };
}

/**
 * The flames: as long as the burners' jets make them, wide as a jet that draws in air grows, and blown about faster near the tile
 * than at the tip. Methane with enough air burns blue at its root, and further down with a little soot at about 1700 K.
 */
const FIRE = {
  vertex: `
attribute vec4 at; varying vec2 vQ; varying float vOwn;
void main() {
  vQ = vec2(position.x * 2., .5 - position.y); vOwn = at.w;
  vec3 mid = at.xyz; vec3 to = normalize(vec3(cameraPosition.x - mid.x, 0., cameraPosition.z - mid.z)), side = vec3(to.z, 0., -to.x);
  gl_Position = projectionMatrix * viewMatrix * vec4(mid + side * position.x * 1.1 + vec3(0., -${(FLAME * 1.15).toFixed(3)} * vQ.y, 0.), 1.);
}`,
  fragment: `
uniform float time; uniform vec3 soot; varying vec2 vQ; varying float vOwn;
vec2 toss(vec2 p) { p = vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3))); return fract(sin(p) * 43758.5453) * 2. - 1.; }
float wave(vec2 p) {
  vec2 i = floor(p), f = fract(p), u = f * f * f * (f * (f * 6. - 15.) + 10.);
  return mix(mix(dot(toss(i), f), dot(toss(i + vec2(1., 0.)), f - vec2(1., 0.)), u.x), mix(dot(toss(i + vec2(0., 1.)), f - vec2(0., 1.)), dot(toss(i + 1.), f - 1.), u.x), u.y);
}
void main() {
  // Along the flame, a puff of gas slows down as its jet widens.
  float s = vQ.y, down = pow(s, .65) * 4.2 - time * 2.6 + vOwn * 37.;
  vec2 p = vec2(vQ.x * 1.5 + vOwn * 19., down);
  float big = wave(p), fine = wave(p * 2.3 + big * 1.3) * .55 + wave(p * 4.9 - big) * .28;
  float wide = .10 + .52 * s * (1.25 - .75 * s), x = abs(vQ.x + (big * .55 + fine * .30) * s) / wide;
  float ends = s + big * .30 + fine * .25;
  float body = exp(-x * x * 1.7) * (1. - smoothstep(.45, 1.02, ends)) * smoothstep(0., .03, s) * (1. - smoothstep(.78, .98, s)) * (1. - smoothstep(.8, 1., abs(vQ.x)));
  float yellow = smoothstep(.05, .55, s + fine * .3);
  vec3 c = mix(vec3(.20, .30, .86), mix(vec3(1., .60, .24), soot * vec3(1., 1.15, 1.), smoothstep(.2, .85, s + big * .4)), yellow);
  // Many flames behind one another come to the color of one thick flame, and no brighter.
  float thick = clamp(body * mix(.58, .98, yellow) * (1. + fine * .8), 0., .92);
  gl_FragColor = vec4(c, 1.);
#include <colorspace_fragment>
  // The screen's own colors are what the graphics card mixes, so they are thinned out only here.
  gl_FragColor = vec4(gl_FragColor.rgb * thick, thick);
}`,
};
function flames(known: Facts, time: { value: number }) {
  // From the back to the front, so that each lies over those behind it.
  const at = [...FIRES].reverse().flatMap((z) => Array.from({ length: ROWS + 1 }, (_, i) => [lane(i), ROOF - 0.02, z, (Math.abs(Math.sin(i * 91.7 + z * 47.3)) * 1000) % 1]));
  const g = new InstancedBufferGeometry();
  const plane = new PlaneGeometry(1, 1);
  g.setIndex(plane.index);
  g.setAttribute("position", plane.getAttribute("position"));
  g.setAttribute("at", new InstancedBufferAttribute(new Float32Array(at.flat()), 4));
  g.instanceCount = at.length;
  const i = Math.round(((1700 - known.furnace[5]!) / (known.furnace[6]! - known.furnace[5]!)) * 255) * 3;
  const c = [0, 1, 2].map((k) => known.glow[i + k]!);
  const soot = new Vector3(...(c.map((v) => v / Math.max(...c)) as [number, number, number]));
  const mesh = new Mesh(g, new ShaderMaterial({ vertexShader: FIRE.vertex, fragmentShader: FIRE.fragment, transparent: true, depthWrite: false, blending: CustomBlending, blendSrc: OneFactor, blendDst: OneMinusSrcAlphaFactor, uniforms: { time, soot: { value: soot } } }));
  mesh.layers.set(CLEAR);
  mesh.frustumCulled = false;
  mesh.renderOrder = 2;
  return mesh;
}

/** A ring of light round the tube at the slider's depth, no smaller on the screen than can be seen. */
const MARK = {
  vertex: `
uniform float probe; varying vec2 vQ;
void main() {
  vec4 a = viewMatrix * vec4(${row(SHOWN).toFixed(4)}, probe, .02, 1.);
  float wide = max(${(OUTER * 1.7).toFixed(4)}, -a.z * .014);
  vQ = position.xy * 2.;
  a.xy += position.xy * 2. * wide;
  // Close by, the tube fills the picture, and there the readings are for its middle.
  vQ.x += step(-a.z, 4.) * 9.;
  gl_Position = projectionMatrix * a;
}`,
  fragment: `varying vec2 vQ; void main() { float r = length(vQ), w = fwidth(r); float line = (1. - smoothstep(1. - w * 1.5, 1., r)) * smoothstep(.76 - w, .76, r); if (line < .02) discard; gl_FragColor = vec4(1., .97, .9, line);
#include <colorspace_fragment>
}`,
};

export const firebox: Build = async (drawn, known, small) => {
  const group = new Group();
  const steel = new Mesh(geometry(drawn.still), metal());
  steel.castShadow = steel.receiveShadow = true;
  group.add(steel);
  const [time, probe] = [{ value: 0 }, { value: ROOF }];
  /** The camera stays far enough from roof and floor that they don't fill the picture. */
  const seen = () => Math.max(FLOOR + 0.1, Math.min(ROOF - 0.1, probe.value));
  const shines = shine(known);
  const steps = 256;
  const heat = new DataTexture(new Float32Array(Array.from({ length: steps }, (_, i) => [...shines(deep((i / (steps - 1)) * TUBES.length, "kelvin")).toArray(), 1]).flat()), steps, 1, RGBAFormat, FloatType);
  heat.minFilter = heat.magFilter = LinearFilter;
  heat.needsUpdate = true;

  group.add(flames(known, time));
  const gas = flow(small, probe);
  group.add(gas.lines);
  const mark = new Mesh(new PlaneGeometry(1, 1), new ShaderMaterial({ vertexShader: MARK.vertex, fragmentShader: MARK.fragment, transparent: true, depthWrite: false, depthTest: false, uniforms: { probe } }));
  mark.layers.set(CLEAR);
  mark.frustumCulled = false;
  mark.renderOrder = 6;
  group.add(mark);

  let down = 0;
  // Without its rings the furnace still stands: the tube is empty then.
  const lying = await fetch(RINGS_URL).then(async (r) => (r.ok ? bed(await r.arrayBuffer()) : [])).catch(() => []);
  const rings = pour(lying, geometry(drawn.parts.ring!), heat, probe);
  group.add(...rings.drawn);
  return {
    group,
    load(at) {
      down = at * TUBES.length;
      probe.value = ROOF - down;
      rings.at(probe.value);
    },
    level: seen,
    pose(_m, dt) {
      time.value += dt;
      gas.gone.value = (gas.gone.value + (dt * deep(down, "speed")) / SLOWED) % (NEAR * 2);
    },
    read: () => [Math.round(deep(down, "kelvin") - 273.15), Math.round(deep(down, "turned") * 100), Math.round(deep(down, "hydrogen") * 100), Math.round(deep(down, "flux") / 1000)],
  };
};
