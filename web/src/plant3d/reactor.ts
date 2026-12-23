/**
 * R-101 to R-104, the catalytic reformer's four reactors, cut open. The gas comes in at the top, spreads down the channels
 * along the wall, crosses a ring of catalyst from the outside in, and leaves down the pipe in the middle. The catalyst
 * itself creeps down through every ring, and gas lifts it from the foot of one reactor to the top of the next.
 *
 * Each ring has the catalyst and the thickness that the plant's paper prints. Its height follows from them and from the
 * radius of the pipe in the middle, which no source prints. Shells, channels, hoppers and pipes are drawn as such reactors
 * are built (`TWIN.md` says where that is described).
 */
import train from "../../data/reformer.json";
import { add, along, anchor, CUT, mul, TAU, type Kit, type P2, type V3 } from "./bits";
import { at, paint } from "./kit";
import type { Machine } from "./machines";
import { flange, ladder, P, round } from "./parts";

const SCREEN = paint(0x9a958e, 0.36, 0.92, { finish: "turned" });
const STAINLESS = paint(0xa9a59f, 0.4, 0.9, { finish: "forged" });
const HOT = paint(0x6e625a, 0.6, 0.6, { finish: "cast" });
const WOOL = paint(0xb9a878, 0.97, 0, { finish: "fired" });

/** The piece that is sawn out, as angles round the axis: 0 is to the right, a quarter turn is toward the viewer. */
export const OPEN = [0.62, 2.45] as const;
const KEEP = { from: OPEN[1], to: TAU + OPEN[0], caps: true, cut: CUT };
/** Where every bed begins above the ground, the channel along the wall, the wall, and the wool on it [m]. */
const FOOT = 4.3;
export const CHANNEL = 0.17;
const WALL = 0.045;
const JACKET = 0.12;
const NOZZLE = 0.3;
const GAP = 1.75;
/** The pipes that carry catalyst in and out, and where they stand. The gas's own pipe runs down the back. */
const LEG = 0.055;
const LEGS = [Math.PI / 6, Math.PI / 2, (5 * Math.PI) / 6, (7 * Math.PI) / 6, (11 * Math.PI) / 6];

export interface Ring {
  x: number;
  inner: number;
  outer: number;
  bottom: number;
  top: number;
  /** What the channels leave open to the gas, all together [m2]. */
  channels: number;
}
/** The height of a ring that holds this much catalyst [m]. */
export const tall = (kilograms: number, density: number, pipe: number, depth: number) => kilograms / (density * Math.PI * depth * (2 * pipe + depth));
const PIPE = CHANNEL / 2 - 0.006;
const channels = (outer: number) => Math.floor((TAU * (outer + CHANNEL / 2)) / (CHANNEL + 0.03));
export const RINGS: Ring[] = (() => {
  const wide = train.beds.map((b) => 2 * (b.pipe + b.depth + CHANNEL + WALL + JACKET));
  let x = -(wide.reduce((a, b) => a + b, 0) + GAP * (wide.length - 1)) / 2;
  return train.beds.map((b, i) => {
    const outer = b.pipe + b.depth;
    const ring = { x: x + wide[i]! / 2, inner: b.pipe, outer, bottom: FOOT, top: FOOT + tall(b.catalyst, train.density, b.pipe, b.depth), channels: channels(outer) * Math.PI * (PIPE - 0.004) ** 2 };
    x += wide[i]! + GAP;
    return ring;
  });
})();
/** The radius at which the gas has passed this share of a ring's catalyst. */
export const radius = ({ inner, outer }: Pick<Ring, "inner" | "outer">, share: number) => Math.sqrt(outer ** 2 - share * (outer ** 2 - inner ** 2));

/** A 2:1 head over a shell of radius `s`: its height above the shell at radius `r`. */
const dome = (s: number, r: number) => (s / 2) * Math.sqrt(Math.max(0, 1 - (r / s) ** 2));
/** From the nozzle in the bottom head, up the wall, and in to the nozzle in the top head. */
function wall(s: number, low: number, high: number): P2[] {
  const n = 18;
  const from = Math.acos(NOZZLE / s);
  const bow = Array.from({ length: n + 1 }, (_, i) => s * Math.cos(from * (1 - i / n)));
  return [...bow.map((r): P2 => [r, low - dome(s, r)]), ...[...bow].reverse().map((r): P2 => [r, high + dome(s, r)])];
}
/** What a reactor's neighbors and the page need to know: heights along its axis, and its skin. */
export function levels({ outer, bottom, top }: Ring) {
  const shell = outer + CHANNEL;
  const [low, high] = [bottom - 0.32, top + 0.62];
  const crown = high + dome(shell, NOZZLE);
  const roof = crown + 1.35;
  const sole = low - dome(shell, NOZZLE);
  return { shell, skin: shell + WALL, low, high, crown, roof, sole, ground: sole - 0.6, hopper: roof + 0.95 };
}

function reactor(k: Kit, ring: Ring) {
  const { inner, outer, bottom, top } = ring;
  const { shell, skin, low, high, crown, roof, sole, ground, hopper } = levels(ring);
  // Pressure shell with its two heads, the wool on it, and the metal jacket over that.
  const out = wall(skin, low, high);
  k.use(HOT).lathe([...out, ...wall(shell, low, high).reverse(), out[0]!], KEEP);
  k.use(WOOL).lathe([[skin + 0.002, low], [skin + JACKET, low], [skin + JACKET, high], [skin + 0.002, high], [skin + 0.002, low]], { ...KEEP, cut: WOOL });
  k.use(P.jacket).lathe([[skin + JACKET + 0.002, low], [skin + JACKET + 0.002, high]], { from: KEEP.from, to: KEEP.to });
  for (let y = low + 0.9; y < high; y += 1.0) k.use(P.band).lathe([[skin + JACKET + 0.002, y - 0.02], [skin + JACKET + 0.009, y - 0.016], [skin + JACKET + 0.009, y + 0.016], [skin + JACKET + 0.002, y + 0.02]], { from: KEEP.from, to: KEEP.to });
  // The plate that carries the catalyst, on beams across the bottom head, and the deck that keeps the gas out of its top.
  k.use(STAINLESS).lathe([[inner, bottom - 0.045], [shell - 0.01, bottom - 0.045], [shell - 0.01, bottom - 0.005], [inner, bottom - 0.005], [inner, bottom - 0.045]], KEEP);
  k.lathe([[0, top + 0.01], [outer + 0.01, top + 0.01], [outer + 0.01, top + 0.045], [0, top + 0.045]], KEEP);
  k.use(P.steel);
  for (let a = OPEN[1] + 0.2; a < TAU + OPEN[0]; a += TAU / 12) {
    k.beam(add(mul(round(a), 0.12), [0, top + 0.12, 0]), add(mul(round(a), outer - 0.03), [0, top + 0.12, 0]), 0.14, 0.07);
    k.beam(add(mul(round(a), NOZZLE + 0.32), [0, bottom - 0.13, 0]), add(mul(round(a), shell - 0.03), [0, bottom - 0.13, 0]), 0.16, 0.09);
  }
  // The pipe in the middle: a screen of wire on a slotted tube, and the cone that leads it into the nozzle.
  k.use(SCREEN).lathe([[inner - 0.03, bottom], [inner - 0.004, bottom], [inner - 0.004, top], [inner - 0.03, top], [inner - 0.03, bottom]], KEEP);
  k.use(HOT).lathe([[NOZZLE - 0.012, sole + 0.1], [NOZZLE, sole + 0.1], [NOZZLE, bottom - 0.45], [inner - 0.004, bottom], [inner - 0.03, bottom], [NOZZLE - 0.012, bottom - 0.45], [NOZZLE - 0.012, sole + 0.1]], KEEP);
  for (let y = bottom + 0.6; y < top; y += 0.6) k.use(STAINLESS).lathe([[inner - 0.05, y], [inner - 0.03, y], [inner - 0.03, y + 0.03], [inner - 0.05, y + 0.03], [inner - 0.05, y]], KEEP);
  // The channels along the wall, side by side all the way round.
  const n = channels(outer);
  for (let i = 0; i < n; i++) {
    const a = OPEN[1] + 0.03 + (i / n) * TAU;
    if (a > TAU + OPEN[0] - 0.03) break;
    const p = mul(round(a), outer + CHANNEL / 2 + 0.002);
    k.use(SCREEN).rod(add(p, [0, bottom - 0.02, 0]), add(p, [0, top + 0.3, 0]), PIPE, { cuts: 14 });
  }
  // The gas strikes a plate before it spreads.
  k.use(STAINLESS).lathe([[0, crown - 0.42], [0.46, crown - 0.42], [0.46, crown - 0.4], [0, crown - 0.4]]);
  for (const a of [0.5, 2.6, 4.7]) k.rod(add(mul(round(a), 0.4), [0, crown - 0.4, 0]), add(mul(round(a), 0.4), [0, crown - 0.02, 0]), 0.014, { cuts: 10 });
  // Catalyst comes down from the hopper through the head and the deck, and leaves through the plate to the pot below.
  const mid = (inner + outer) / 2;
  const pot = 1.35;
  for (const a of LEGS) {
    const way = round(a);
    k.use(STAINLESS).pipe([add(mul(way, 0.3), [0, hopper + 0.1, 0]), add(mul(way, mid), [0, high + dome(skin, mid) + 0.42, 0]), add(mul(way, mid), [0, top - 0.05, 0])], LEG, { bend: 0.3 });
    k.pipe([add(mul(way, mid), [0, bottom - 0.02, 0]), add(mul(way, mid), [0, low - dome(skin, mid) - 0.25, 0]), add(mul(way, 0.2), [0, pot - 0.02, 0])], LEG, { bend: 0.3 });
    for (const y of [high + dome(skin, mid) + 0.2, low - dome(skin, mid) - 0.12]) flange(k, add(mul(way, mid), [0, y, 0]), [0, 1, 0], LEG, HOT);
  }
  k.use(P.jacket).lathe([[0.16, hopper - 0.16], [0.42, hopper + 0.22], [0.42, hopper + 1.05], [0.36, hopper + 1.17], [0.2, hopper + 1.25], [0, hopper + 1.27]]);
  k.lathe([[0, pot - 0.95], [0.16, pot - 0.93], [0.3, pot - 0.8], [0.3, pot - 0.1], [0.2, pot], [0, pot + 0.02]]);
  // Skirt, its ring of anchor bolts, and the footing.
  k.use(P.grey).lathe([[skin + 0.004, 0.03], [skin + 0.018, 0.03], [skin + 0.018, low], [skin + 0.004, low], [skin + 0.004, 0.03]], KEEP);
  k.use(P.steel).lathe([[skin - 0.1, 0], [skin + 0.2, 0], [skin + 0.2, 0.035], [skin - 0.1, 0.035], [skin - 0.1, 0]], KEEP);
  for (let a = OPEN[1] + 0.1; a < TAU + OPEN[0]; a += TAU / 24) anchor(k, Math.cos(a) * (skin + 0.12), 0.035, Math.sin(a) * (skin + 0.12), 0.028);
  k.use(P.concrete).lathe([[skin + 0.42, -0.3], [skin + 0.42, -0.03], [skin + 0.39, 0], [0, 0]]);
  // In from the furnace's coil before it, and out to the next one. Both pipes go down behind the reactor.
  const back = -(skin + JACKET + 0.75);
  for (const [line, end] of [
    [[[0, crown + 0.02, 0], [0, roof, 0], [0, roof, back], [0, 0.4, back]], [0, crown + 0.3, 0]],
    [[[0, sole, 0], [0, ground, 0], [0, ground, back - 0.95], [0, 0.4, back - 0.95]], [0, sole - 0.02, 0]],
  ] as [V3[], V3][]) {
    k.use(P.jacket).pipe(line, NOZZLE + 0.06, { bend: 0.5 });
    flange(k, end, [0, 1, 0], NOZZLE + 0.06, HOT);
  }
  // The thermometers: one in the pipe on the way in, one on the way out.
  for (const p of [[0, crown + 0.86, 0], [0, ground, -0.95]] as V3[]) {
    const d: V3 = p[2] ? [0.8, -0.6, 0] : [0.94, 0, 0.34];
    k.use(STAINLESS).rod(add(p, mul(d, 0.2)), add(p, mul(d, 0.66)), 0.022, { cuts: 16, ends: true });
    k.use(P.motor).in(along(add(p, mul(d, 0.66)), d), () => k.lathe([[0.03, 0], [0.075, 0.03], [0.075, 0.13], [0.055, 0.16], [0, 0.165]], { cuts: 30 }));
  }
}

export const reactors: Machine = {
  still(k) {
    for (const ring of RINGS) k.in(at(ring.x, 0, 0), () => reactor(k, ring));
    // Gas lifts the catalyst from each pot to the next hopper. The first hopper is fed from the regenerator, and the
    // last pot sends its catalyst back there.
    const side = (i: number) => RINGS[i]!.x + levels(RINGS[i]!).skin + JACKET + GAP / 2 - 0.2;
    for (let i = -1; i < RINGS.length; i++) {
      const [from, to] = [RINGS[i], RINGS[i + 1]];
      const x = from ? side(i) : to!.x - levels(to!).skin - JACKET - GAP / 2;
      const up = to ? levels(to).hopper + 1.75 : levels(from!).hopper + 1.2;
      const line: V3[] = from ? [[from.x, 0.72, 0], [x, 0.72, 0], [x, up, 0]] : [[x, 0, 0], [x, up, 0]];
      if (to) line.push([to.x, up, 0], [to.x, levels(to).hopper + 1.2, 0]);
      k.use(STAINLESS).pipe(line, LEG, { bend: 0.45 });
    }
    // A ladder up the last one, which also shows how big these are.
    const last = RINGS.at(-1)!;
    const skin = levels(last).skin + JACKET;
    k.in(at(last.x, 0, 0), () => ladder(k, mul(round(-0.35), skin), last.top + 0.6, round(-0.35)));
  },
  parts: {},
};
