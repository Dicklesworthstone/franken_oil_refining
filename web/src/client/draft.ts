/** What the plant's worker draws up for the page: plain arrays, ready for the graphics card. */
import type { Shape } from "../plant3d/kit";
import { grass, woods as belt, type Grass, type Woods } from "../plant3d/field";
import { GROUND, plant, unpack } from "../plant3d/light";
import type { Lamp } from "../plant3d/parts";
import { GROVE, grove, KIND, SPRAY, type Tree } from "../plant3d/trees";
import { TOWER } from "../plant3d/tower";
import { SOCK } from "../plant3d/yard";

export interface Timber {
  wood: Shape;
  /** How open the crown is from each point of the wood. */
  open: Int8Array;
  /** Foliage cards: position, the way each faces, how open the crown is from there, and picture corner, kind and shade. */
  leaf: { position: Float32Array; face: Int8Array; open: Int8Array; cell: Float32Array; index: Uint32Array };
  height: number;
  /** One row a tree: x, 0, z, turn, then size, then the direction and colour of the plant's glow there. */
  stand: { spot: Float32Array; size: Float32Array; from: Float32Array; glow: Float32Array; which: number[] };
}
export interface Yard {
  shape: Shape;
  light: Uint8Array;
  ground: Uint8Array;
  lamps: Lamp[];
  timber: Timber[];
  grass: Grass;
  woods: Woods;
}
/** Position, height, trunk and drag area of every tree, for the wind. */
export function rooted(): { x: number; z: number; height: number; trunk: number; area: number }[] {
  const { pines, oaks } = woods();
  return GROVE.map((g) => {
    const t = (g.kind === "pine" ? pines : oaks)[g.model]!;
    return { x: g.x, z: g.z, height: t.height * g.size, trunk: t.trunk * g.size, area: t.area * g.size ** 2 };
  });
}
let grown: ReturnType<typeof grove> | undefined;
const woods = () => (grown ??= grove());
/** Where the physics lets the tower's steam go, and where it hangs the windsock. */
export const places = () => [TOWER.x, TOWER.mouth, TOWER.z, SOCK.x, SOCK.top, SOCK.z];

const HUE: Record<Lamp["hue"], [number, number, number]> = { warm: [1, 0.62, 0.3], cool: [0.86, 0.94, 1], fire: [1, 0.36, 0.08], red: [1, 0.05, 0.03] };

const common = (a: number, b: number): number => (b ? common(b, a % b) : a);
/** Two crossed cards for a spray of needles or leaves, one for a beard of moss. */
function cards(tree: Tree) {
  const n = tree.sprays.length / SPRAY;
  const position: number[] = [];
  const face: number[] = [];
  const open: number[] = [];
  const cell: number[] = [];
  const index: number[] = [];
  // Scattered order, so that a small screen can draw the first part of the list and still have a whole crown.
  let step = Math.round(n * 0.618034) | 1;
  while (common(step, n) > 1) step += 2;
  for (let turn = 0; turn < n; turn++) {
    const i = (turn * step) % n;
    const [x, y, z, ux, uy, uz, roll, size, kind, ox, oy, oz] = tree.sprays.subarray(i * SPRAY, (i + 1) * SPRAY) as unknown as [number, number, number, number, number, number, number, number, number, number, number, number];
    // Two directions square to the axis.
    const flat = Math.abs(uy) > 0.9;
    let [ax, ay, az] = flat ? [0, uz, -uy] : [uz, 0, -ux];
    const l = Math.hypot(ax, ay, az) || 1;
    [ax, ay, az] = [ax / l, ay / l, az / l];
    const [bx, by, bz] = [uy * az - uz * ay, uz * ax - ux * az, ux * ay - uy * ax];
    const shade = (i * 0.618034) % 1;
    for (let c = 0; c < (kind === KIND.moss ? 1 : 2); c++) {
      const a = roll + (c * Math.PI) / 2;
      const w = kind === KIND.moss ? 0.17 : size * 0.5;
      const [sx, sy, sz] = [0, 1, 2].map((q) => ([ax, ay, az][q]! * Math.cos(a) + [bx, by, bz][q]! * Math.sin(a)) * w) as [number, number, number];
      const at = position.length / 3;
      for (const [u, v] of [[0, 0], [1, 0], [1, 1], [0, 1]] as const) {
        const s = u * 2 - 1;
        position.push(x + sx * s + ux * size * v, y + sy * s + uy * size * v, z + sz * s + uz * size * v);
        // Shaded as part of its tuft or pad, not as a lone card.
        face.push(Math.round(ox * 127), Math.round(oy * 127), Math.round(oz * 127), 0);
        for (let q = 0; q < 4; q++) open.push(tree.open.sprays[i * 4 + q]!);
        cell.push(u, v, kind, shade);
      }
      index.push(at, at + 1, at + 2, at, at + 2, at + 3);
    }
  }
  return { position: new Float32Array(position), face: new Int8Array(face), open: new Int8Array(open), cell: new Float32Array(cell), index: new Uint32Array(index) };
}

export async function draft(url: string): Promise<Yard> {
  const { shape, lamps } = plant();
  const total = shape.position.length / 3;
  const answer = await fetch(url);
  if (!answer.ok || !answer.body) throw Error(`${url} answered ${answer.status}`);
  const bytes = new Uint8Array(await new Response(answer.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer());
  const texels = GROUND.nx * GROUND.nz;
  if (bytes.length !== (total + texels) * 4) throw Error("the traced light belongs to another plant");
  const { pines, oaks } = woods();
  const timber = [...pines.map((t, i) => ["pine", i, t] as const), ...oaks.map((t, i) => ["oak", i, t] as const)].map(([kind, model, tree]): Timber => {
    const which = GROVE.flatMap((g, i) => (g.kind === kind && g.model === model ? [i] : []));
    const stand = { spot: new Float32Array(which.length * 4), size: new Float32Array(which.length), from: new Float32Array(which.length * 3), glow: new Float32Array(which.length * 3), which };
    which.forEach((g, i) => {
      const { x, z, turn, size } = GROVE[g]!;
      stand.spot.set([x, 0, z, turn], i * 4);
      stand.size[i] = size;
      // The plant's lamps as one glow: their summed light at mid-height, from their weighted direction.
      const sum = [0, 0, 0];
      const from = [0, 0, 0];
      for (const lamp of lamps) {
        const d = [lamp.p[0] - x, lamp.p[1] - tree.height * 0.5, lamp.p[2] - z];
        const far = Math.hypot(...d);
        const e = (lamp.power * 15) / (far * far);
        for (let c = 0; c < 3; c++) {
          sum[c]! += e * HUE[lamp.hue][c]!;
          from[c]! += (e * d[c]!) / far;
        }
      }
      const l = Math.hypot(...from);
      stand.from.set(from.map((v) => v / l), i * 3);
      stand.glow.set(sum, i * 3);
    });
    return { wood: tree.wood, open: tree.open.wood, leaf: cards(tree), height: tree.height, stand };
  });
  return { shape, light: unpack(bytes, 0, total), ground: unpack(bytes, total * 4, texels), lamps, timber, grass: grass(lamps), woods: belt() };
}
