/**
 * The country round the plant: rough grass outside the fence, and the pine woods beyond it. Every clump and every tree
 * has its own place, in metres on the yard's plan.
 */
import { dice } from "./kit";
import type { Lamp } from "./parts";

/** Where the page looks from, near enough: things are set out by how far they are from here. */
const EYE = { x: 20, z: 104 };
/** The yard's fence: gravel inside it, grass outside. */
export const FENCE = { west: -64, north: -47, east: 64, south: 40 };
/** Pictures of grass: bahia grass in seed, short bahia, broomsedge in its winter copper, and dog fennel. */
export const CLUMPS = 4;
/** Pictures of trees: each pine from two sides, then the oak from two sides. */
export const PICTURES = 8;

/** Smooth noise over the plan, 0 to 1, for patches that differ. */
function patches(seed: number, size: number): (x: number, z: number) => number {
  const roll = dice(seed);
  const waves = Array.from({ length: 6 }, (_, i) => {
    const [turn, long] = [roll() * Math.PI, size * (0.5 + 0.9 * roll())];
    return [Math.cos(turn) / long, Math.sin(turn) / long, roll() * 7, 1 / (1 + i * 0.3)] as const;
  });
  const most = waves.reduce((sum, w) => sum + w[3], 0);
  return (x, z) => 0.5 + (0.5 * waves.reduce((sum, [a, b, c, w]) => sum + w * Math.sin((x * a + z * b) * Math.PI * 2 + c), 0)) / most;
}

const HUE: Record<Lamp["hue"], [number, number, number]> = { warm: [1, 0.62, 0.3], cool: [0.86, 0.94, 1], fire: [1, 0.36, 0.08], red: [1, 0.05, 0.03] };
/** Light from the plant's lamps on something upright at a place: distance and the lamps' aim, but no shadows. */
function lit(lamps: Lamp[], x: number, y: number, z: number): [number, number, number] {
  const sum: [number, number, number] = [0, 0, 0];
  for (const lamp of lamps) {
    const [dx, dy, dz] = [lamp.p[0] - x, lamp.p[1] - y, lamp.p[2] - z];
    const far2 = dx * dx + dy * dy + dz * dz;
    const aim = lamp.hue === "fire" || lamp.hue === "red" ? 1 : 0.1 + 0.9 * Math.max(0, Math.min(1, (dy / Math.sqrt(far2) + 0.15) / 0.75));
    // Half of a clump's blades have their backs to any one lamp.
    const e = (lamp.power * 15 * aim * 0.5) / (far2 + 1.4);
    for (let c = 0; c < 3; c++) sum[c]! += e * HUE[lamp.hue][c]!;
  }
  return sum;
}

export interface Grass {
  /** x, z, turn, and which picture: 0 to 3 a single clump, 4 to 7 a drift of the same. */
  spot: Float32Array;
  /** Width, height, shade. */
  size: Float32Array;
  glow: Float32Array;
  count: number;
}
/**
 * Clumps of grass, spread so that the same number falls on each degree and each metre of distance: seen at a slant, a
 * field needs fewer the farther it is. In scattered order, so that the first part of the list is a whole field too.
 */
export function grass(lamps: Lamp[], many = 42000): Grass {
  const roll = dice(7301);
  const span = (a: number, b: number) => a + (b - a) * roll();
  const sedge = patches(11, 46);
  const thick = patches(23, 17);
  const spot = new Float32Array(many * 4);
  const size = new Float32Array(many * 3);
  const glow = new Float32Array(many * 3);
  let n = 0;
  while (n < many) {
    const [a, far] = [span(-0.72, 0.62), 30 + 400 * roll() ** 1.15];
    const [x, z] = [EYE.x + Math.sin(a) * far, EYE.z - Math.cos(a) * far];
    const edge = Math.sin(x * 0.9 + z * 0.7) * 0.4 + Math.sin(x * 0.31 - z * 0.4) * 0.5;
    if (z < edgeOfWoods(x) - 6) continue;
    if (x > FENCE.west + edge && x < FENCE.east + edge && z > FENCE.north + edge && z < FENCE.south + edge) continue;
    const t = thick(x, z);
    if (roll() > 0.6 + 1.1 * t) continue;
    const kind = roll() < 0.012 ? 3 : roll() < 1.5 * (sedge(x, z) - 0.36) ? 2 : roll() < 0.42 ? 0 : 1;
    const [w, h] = [[0.95, 0.6], [1.05, 0.46], [0.66, 0.86], [0.7, 1.2]][kind]!;
    const s = span(0.72, 1.2) * (0.8 + 0.4 * t);
    const drift = far > 80 + 30 * roll();
    spot.set([x, z, span(-0.6, 0.6), kind + (drift ? 4 : 0)], n * 4);
    size.set([w! * s * (drift ? 4 : 1) * (roll() < 0.5 ? 1 : -1), h! * s, roll()], n * 3);
    glow.set(lit(lamps, x, 0.4, z), n * 3);
    n++;
  }
  return { spot, size, glow, count: n };
}

export interface Woods {
  /** x, z, height as a share of its model's, and which picture; a negative height is mirrored. */
  spot: Float32Array;
  /** How far into the wood it stands, 0 at the edge to 1, and its shade. */
  deep: Float32Array;
  count: number;
}
const wander = patches(5, 210);
/** How far north the woods begin at each x: the edge wanders, and closes in on both sides. */
const edgeOfWoods = (x: number) => -262 - 46 * wander(x, 0) + Math.max(0, Math.abs(x + 60) - 190) * 0.32;
/** Loblolly pines about five metres apart, as a planted stand has them, with live oaks and their saplings along the edge. The farthest come first. */
export function woods(): Woods {
  const roll = dice(4129);
  const span = (a: number, b: number) => a + (b - a) * roll();
  const all: { x: number; z: number; size: number; picture: number; deep: number; shade: number }[] = [];
  const pitch = 5.2;
  const depth = 44;
  for (let gx = -430; gx < 290; gx += pitch) {
    for (let d = 0; d < depth; d += pitch) {
      if (roll() < 0.09) continue;
      const x = gx + span(-1.9, 1.9);
      const into = d + span(-1.9, 1.9);
      all.push({ x, z: edgeOfWoods(x) - into, size: span(0.8, 1.13) * (roll() < 0.5 ? 1 : -1), picture: Math.floor(roll() * 6), deep: Math.max(0, into / depth), shade: roll() });
    }
    // Along the edge, where the light gets in: saplings close together, and an old oak now and then.
    for (let i = 0; i < 3; i++) {
      const x = gx + span(-2.6, 2.6);
      all.push({ x, z: edgeOfWoods(x) + span(0.5, 5), size: span(0.13, 0.34) * (roll() < 0.5 ? 1 : -1), picture: 6 + Math.floor(roll() * 2), deep: 0, shade: roll() });
    }
    if (roll() < 0.09) all.push({ x: gx, z: edgeOfWoods(gx) + span(3, 9), size: span(0.6, 0.95) * (roll() < 0.5 ? 1 : -1), picture: 6 + Math.floor(roll() * 2), deep: 0, shade: roll() });
  }
  const far = (t: { x: number; z: number }) => (t.x - EYE.x) ** 2 + (t.z - EYE.z) ** 2;
  all.sort((a, b) => far(b) - far(a));
  return {
    spot: new Float32Array(all.flatMap((t) => [t.x, t.z, t.size, t.picture])),
    deep: new Float32Array(all.flatMap((t) => [t.deep, t.shade])),
    count: all.length,
  };
}
