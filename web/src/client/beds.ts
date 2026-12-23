/**
 * The reformer's four beds, in the colors of the temperatures that FORL's model gives them. The numbers come from
 * `data/reformer.json`, which is cut from FORL's plant state; no chemistry is solved here. The slider picks a place on
 * the gas's way through all of the catalyst, and the readings are those of that place. The gas moves at its own speed:
 * in the beds from the file's flow, temperature and pressure, and in the channels and pipes by continuity.
 */
import { AdditiveBlending, BufferAttribute, BufferGeometry, Color, DataTexture, DoubleSide, Group, LinearFilter, LineSegments, Mesh, MeshStandardMaterial, RGBAFormat, ShaderMaterial, SRGBColorSpace, Vector2 } from "three";
import train from "../../data/reformer.json";
import { CHANNEL, OPEN, RINGS } from "../plant3d/reactor";
import type { Build } from "./builds";
import { CLEAR, metal } from "./metal";
import { geometry } from "./works";

const TAU = Math.PI * 2;
const { beds } = train;
const kelvins = beds.flatMap((b) => b.places.map((p) => p.kelvin));
const [COLD, HOT] = [Math.min(...kelvins), Math.max(...kelvins)];
/** From the coldest gas to the hottest: one ramp that gets lighter all the way. */
const RAMP = ["#33206f", "#7a2a8c", "#c23f7f", "#f2705a", "#ffd49a"].map((c) => new Color(c));
function hue(kelvin: number): Color {
  const at = ((kelvin - COLD) / (HOT - COLD)) * (RAMP.length - 1);
  const i = Math.min(RAMP.length - 2, Math.floor(at));
  return RAMP[i]!.clone().lerp(RAMP[i + 1]!, at - i);
}
type Column = keyof (typeof beds)[number]["places"][number];
/** Between the places that the file lists: one column of a bed, where another has this value. */
export function inside(bed: number, value: number, of: Column, by: "share" | "seconds" = "share"): number {
  const { places } = beds[bed]!;
  const found = places.findIndex((p) => p[by] >= value);
  const i = found < 0 ? places.length - 1 : Math.max(1, found);
  const [a, b] = [places[i - 1]!, places[i]!];
  return a[of] + ((b[of] - a[of]) * (value - a[by])) / (b[by] - a[by]);
}
/** The bed, and the share of it, where the gas has passed this share of all the catalyst. */
export function reach(part: number): [bed: number, share: number] {
  let left = part * beds.reduce((sum, b) => sum + b.catalyst, 0);
  for (const [i, b] of beds.entries()) {
    if (left <= b.catalyst || i === beds.length - 1) return [i, Math.min(1, left / b.catalyst)];
    left -= b.catalyst;
  }
  return [0, 0];
}

const STEPS = 128;
/** One row for each bed. Color: the temperature where the gas has passed this share. Alpha: the share it has passed by this part of its time. */
const table = (() => {
  const data = new Uint8Array(STEPS * beds.length * 4);
  beds.forEach(({ places }, bed) => {
    for (let i = 0; i < STEPS; i++) {
      const at = i / (STEPS - 1);
      const c = hue(inside(bed, at, "kelvin")).getHex(SRGBColorSpace);
      data.set([c >> 16, (c >> 8) & 255, c & 255, Math.round(inside(bed, at * places.at(-1)!.seconds, "share", "seconds") * 255)], (bed * STEPS + i) * 4);
    }
  });
  return data;
})();

/** The two sawn faces of a ring of catalyst and its top, about the ring's own axis. */
function sawn({ inner, outer, bottom, top }: (typeof RINGS)[number]) {
  const [spots, normals, faces]: [number[], number[], number[]] = [[], [], []];
  const quad = (corners: number[][], n: number[]) => {
    const first = spots.length / 3;
    for (const c of corners) {
      spots.push(...c);
      normals.push(...n);
    }
    faces.push(first, first + 1, first + 2, first, first + 2, first + 3);
  };
  for (const [a, way] of [[OPEN[0], 1], [OPEN[1], -1]] as const) {
    const [c, s] = [Math.cos(a), Math.sin(a)];
    quad([[inner * c, bottom, inner * s], [outer * c, bottom, outer * s], [outer * c, top, outer * s], [inner * c, top, inner * s]], [-s * way, 0, c * way]);
  }
  const n = 72;
  const [from, to] = [OPEN[1], TAU + OPEN[0]];
  for (let i = 0; i < n; i++) {
    const [a, b] = [i, i + 1].map((j) => from + ((to - from) * j) / n) as [number, number];
    quad([[inner * Math.cos(a), top, inner * Math.sin(a)], [outer * Math.cos(a), top, outer * Math.sin(a)], [outer * Math.cos(b), top, outer * Math.sin(b)], [inner * Math.cos(b), top, inner * Math.sin(b)]], [0, 1, 0]);
  }
  const g = new BufferGeometry();
  g.setAttribute("position", new BufferAttribute(new Float32Array(spots), 3));
  g.setAttribute("normal", new BufferAttribute(new Float32Array(normals), 3));
  return g.setIndex(faces);
}

/** Every wisp of gas is a short line: where it is now, and where it was a moment ago. */
const TRAIL = 0.11;
const GAS = {
  vertex: `
attribute vec4 ring; attribute vec3 way; attribute vec4 spent; attribute float phase;
uniform float time; uniform sampler2D table; uniform float rows;
varying vec4 vC;
void main() {
  // position.x is the bed, and position.y how long ago [s]. spent: seconds in the channel, the bed and the pipe, and a pause.
  float whole = spent.x + spent.y + spent.z, t = mod(time + phase, whole + spent.w) - position.y;
  float row = (position.x + .5) / rows, high = ring.w - ring.z, r, y;
  float part = clamp((t - spent.x) / spent.y, 0., 1.), share = texture2D(table, vec2((.5 + part * 127.) / 128., row)).a;
  if (t < spent.x) {
    // Down the channel, slower and slower, because the bed drinks from it all the way.
    y = ring.z + high * pow((way.y - ring.z) / high, max(t, 0.) / spent.x);
    r = ring.y + ${(CHANNEL / 2).toFixed(3)};
  } else if (t < spent.x + spent.y) {
    // Inward through the catalyst.
    y = way.y;
    r = sqrt(mix(ring.y * ring.y, ring.x * ring.x, share));
  } else {
    // Down the pipe in the middle, faster and faster, because the bed feeds it all the way.
    float at = min((t - spent.x - spent.y) / spent.z, 1.), over = ring.w - way.y;
    y = ring.w - over * pow(high / over, at);
    r = ring.x * mix(.97, .62, smoothstep(0., .25, at));
  }
  vec3 p = vec3(way.z + cos(way.x) * r, y, sin(way.x) * r + .015);
  float seen = step(0., t) * smoothstep(0., .08, t) * (1. - smoothstep(whole - .08, whole, t));
  vC = vec4(mix(texture2D(table, vec2((.5 + share * 127.) / 128., row)).rgb, vec3(1.), .62), seen * step(position.y, .0001));
  gl_Position = projectionMatrix * viewMatrix * vec4(p, 1.);
}`,
  fragment: `varying vec4 vC; void main() { gl_FragColor = vec4(vC.rgb * vC.a * .95, 1.);
#include <colorspace_fragment>
}`,
};

export const reformer: Build = (drawn, _, small) => {
  const group = new Group();
  const steel = new Mesh(geometry(drawn.still), metal());
  steel.castShadow = steel.receiveShadow = true;
  group.add(steel);
  const heat = new DataTexture(table, STEPS, beds.length, RGBAFormat);
  heat.colorSpace = SRGBColorSpace;
  heat.minFilter = heat.magFilter = LinearFilter;
  heat.needsUpdate = true;
  /** For each bed: the share of it that the slider has reached, or below zero while the gas is in another. */
  const probes = RINGS.map((ring, i) => {
    const probe = { value: -1 };
    const m = new MeshStandardMaterial({ roughness: 1, metalness: 0, side: DoubleSide });
    m.onBeforeCompile = (s) => {
      Object.assign(s.uniforms, { heat: { value: heat }, probe, ends: { value: new Vector2(ring.inner, ring.outer) }, row: { value: (i + 0.5) / beds.length } });
      s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec3 vOwn;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvOwn = position;");
      s.fragmentShader = s.fragmentShader
        .replace("#include <common>", `#include <common>
varying vec3 vOwn; uniform sampler2D heat; uniform float probe; uniform float row; uniform vec2 ends;
float bead(vec3 p) { return fract(sin(dot(floor(p), vec3(12.9898, 78.233, 37.719))) * 43758.5453); }`)
        .replace("#include <color_fragment>", `
float out_ = length(vOwn.xz), share = (ends.y * ends.y - out_ * out_) / (ends.y * ends.y - ends.x * ends.x);
vec3 warm = texture2D(heat, vec2(clamp(share, .004, .996), row)).rgb;
// Grains, as large as they can be told apart. The real ones are a millimeter or two.
float far_ = max(length(dFdx(vOwn)), length(dFdy(vOwn))), grain = mix(1., .72 + .56 * bead(vOwn / max(.012, far_ * 1.6)), .5);
float at = sqrt(mix(ends.y * ends.y, ends.x * ends.x, probe)), line = probe < 0. ? 0. : 1. - smoothstep(.012, .012 + far_ * 1.5, abs(out_ - at));
// The color is a reading, so the two sawn faces must not differ by how they catch the lamp.
diffuseColor.rgb = warm * grain * .12;`)
        .replace("#include <emissivemap_fragment>", "totalEmissiveRadiance += warm * grain * .92 + vec3(1.) * line * 1.6;");
    };
    m.customProgramCacheKey = () => "catalyst";
    const mesh = new Mesh(sawn(ring), m);
    mesh.position.x = ring.x;
    group.add(mesh);
    return probe;
  });

  const [ages, ring, way, spent, phase]: [number[], number[], number[], number[], number[]] = [[], [], [], [], []];
  let seed = 7;
  const roll = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  RINGS.forEach((r, i) => {
    const { places } = beds[i]!;
    const high = r.top - r.bottom;
    // The seconds it would take to empty the channels, or to fill the pipe, at the bed's whole flow.
    const [channel, pipe] = [(r.channels * high) / places[0]!.flow, (Math.PI * r.inner ** 2 * high) / places.at(-1)!.flow];
    const n = Math.round((small ? 26 : 52) * (r.outer - r.inner) * high);
    for (let j = 0; j < n; j++) {
      const side = j % 2;
      const h = 0.012 + 0.976 * roll();
      const times = [-channel * Math.log(h), places.at(-1)!.seconds, -pipe * Math.log(1 - h), 0.25];
      const start = roll() * times.reduce((a, b) => a + b);
      for (const age of [0, TRAIL]) {
        ages.push(i, age, 0);
        ring.push(r.inner, r.outer, r.bottom, r.top);
        way.push(OPEN[side]! + (side ? -0.012 : 0.012), r.bottom + high * h, r.x);
        spent.push(...times);
        phase.push(start);
      }
    }
  });
  const g = new BufferGeometry();
  for (const [name, list, size] of [["position", ages, 3], ["ring", ring, 4], ["way", way, 3], ["spent", spent, 4], ["phase", phase, 1]] as const) g.setAttribute(name, new BufferAttribute(new Float32Array(list), size));
  const gas = new ShaderMaterial({ vertexShader: GAS.vertex, fragmentShader: GAS.fragment, transparent: true, depthWrite: false, blending: AdditiveBlending, uniforms: { time: { value: 0 }, table: { value: heat }, rows: { value: beds.length } } });
  const wisps = new LineSegments(g, gas);
  wisps.layers.set(CLEAR);
  wisps.frustumCulled = false;
  wisps.renderOrder = 3;
  group.add(wisps);

  let [bed, share] = [0, 0];
  const chilled = (i: number) => beds[i]!.places[0]!.kelvin - beds[i]!.places.at(-1)!.kelvin;
  return {
    group,
    load(at) {
      [bed, share] = reach(at);
      probes.forEach((p, i) => (p.value = i === bed ? share : -1));
    },
    pose: (_m, dt) => void (gas.uniforms.time!.value += dt),
    read: () => [Math.round(inside(bed, share, "kelvin") - 273.15), Math.round(inside(bed, share, "aromatics") * 100), Math.round(chilled(bed)), Math.round(beds[bed]!.measured)],
  };
};
