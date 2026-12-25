/**
 * A catalytic cracker, sawn in half: the riser in which hot catalyst cracks the oil, the vessel at its top where the two part,
 * and the regenerator that burns the coke off the catalyst. The riser has the width and the height of the plant that Ali and
 * Rohani measured, and `data/riser.json` has what FORL makes of its oil on the way up.
 *
 * The plant's paper prints no other size. The rest is chosen: every vessel, cyclone and pipe is as wide as its flow needs at a
 * speed that is usual for its kind, and those speeds stand below. `cracker.test.ts` holds the drawing to them.
 */
import data from "../../data/riser.json";
import type { Riser } from "../riser";
import { add, along, CUT, mul, TAU, type Kit, type P2, type V3 } from "./bits";
import { at, paint, type Frame, type Paint } from "./kit";
import type { Machine } from "./machines";
import { flange, gallery, ladder, manway, P, round } from "./parts";
import { bay, bore, HALF, skirt } from "./trayed";

export const RISER = data as Riser;
export const RUN = RISER.runs.find((r) => r.number === RISER.shown)!;
const top = RISER.heights.at(-1)!;

/* ---------- Flows ---------- */
const GAS = 8.314462618;
/** What the coke needs to burn to carbon dioxide and water, with FORL's hydrogen in it (7% by weight) and 2% more air than that. */
export const FIRE = (() => {
  const coke = top.coke * RUN.oil;
  const [carbon, hydrogen] = [(0.93 * coke) / 0.012011, (0.07 * coke) / 0.001008];
  const oxygen = 1.02 * (carbon + hydrogen / 4);
  const air = (oxygen * 0.031998) / 0.232;
  const nitrogen = (air * 0.768) / 0.028014;
  const pascal = 2.1e5;
  const smoke = carbon + hydrogen / 2 + 0.02 * (carbon + hydrogen / 4) + nitrogen;
  /** Coke and air [kg/s], and what leaves [m3/s] at the catalyst's temperature. */
  return { coke, air, pascal, volume: (smoke * GAS * RUN.catalystKelvin) / pascal };
})();
/** What the riser sends into its cyclones [m3/s]. */
export const VAPOR = top.speed * Math.PI * (RISER.diameter / 2) ** 2;

/** Usual speeds: gas through the burning bed, into a cyclone and through a pipe [m/s]; catalyst down a stripper and a standpipe [kg/m2 s]. */
export const USUAL = { bed: 0.8, cyclone: 19, duct: 32, stripper: 50, standpipe: 1000 };

/** The air on its way in, warm from the blower [m3/s], and the pipe that brings it up through the bed's foot. */
const airVolume = ((FIRE.air / 0.02896) * GAS * 480) / (FIRE.pascal + 0.4e5);
export const AIR = bore(airVolume, 24);

/* ---------- Sizes ---------- */
const [LINING, STEEL] = [0.1, 0.018];
const COAT = LINING + STEEL;
const inside = RISER.diameter / 2;
/** Where the oil meets the catalyst, and 33 meters over it the top of the riser. */
export const FOOT = 4.2;
export const PIPE = { x: 4.4, r: inside, out: inside + COAT, foot: FOOT, top: FOOT + RISER.height };
/** A cyclone of Stairmand's proportions takes gas in through an opening of half its width by a fifth. */
const cyclone = (volume: number) => Math.sqrt(volume / USUAL.cyclone / 0.1);
export const ROUGH = { d: cyclone(VAPOR / 2), away: 0 };
ROUGH.away = PIPE.out + 0.3 + ROUGH.d / 2;
export const STRIPPER = { r: Math.sqrt(RUN.catalyst / USUAL.stripper / Math.PI + PIPE.out ** 2), low: 19.3, high: 27.8 };
export const REACTOR = { x: PIPE.x, r: ROUGH.away + ROUGH.d / 2 + 0.3, low: 30.4, high: PIPE.top + 2.3 };
export const BED = { x: -5.4, r: Math.sqrt(FIRE.volume / USUAL.bed / Math.PI), grid: 10.1, level: 15.3 };
/** Six pairs of cyclones hang in the regenerator, in two rings. */
export const PAIRS = 6;
export const FINE = { d: cyclone(FIRE.volume / PAIRS), ring: [3.2, 1.55] as const };
export const REGENERATOR = { ...BED, low: 9.6, neck: 17.2, wide: 4.3, shoulder: 18.9, high: 27.9 };
export const STANDPIPE = Math.sqrt(RUN.catalyst / USUAL.standpipe / Math.PI);
/** Down from the burning bed to the foot of the riser, and from the stripper into the bed: the pipes' axes. They are steep, so that the catalyst slides. */
export const HOT: [V3, V3] = [[BED.x + BED.r - 0.3, 11.0, 0], [PIPE.x, FOOT - 1.55, 0]];
export const SPENT: [V3, V3] = [[PIPE.x - STRIPPER.r + 0.35, 19.95, 0], [BED.x + BED.r - 0.35, 12.6, 0]];

const LINED = paint(0xc79f78, 0.95, 0, { finish: "fired" });
const SKIN = paint(0xa4a9b0, 0.46, 0.5);
const HARD = paint(0x877a70, 0.5, 0.7, { finish: "forged" });

const head = (r: number, x: number) => (r / 2) * Math.sqrt(Math.max(0, 1 - (x / r) ** 2));
const bow = (r: number, from = 0, n = 12) => Array.from({ length: n + 1 }, (_, i) => from + (r - from) * Math.sin((i / n) * (Math.PI / 2)));
/** The inside of the regenerator and of the reactor over its stripper, from the bottom to the top, as [radius, height]. */
export const INNER = {
  regenerator: [
    ...bow(REGENERATOR.r).map((r): P2 => [r, REGENERATOR.low - head(REGENERATOR.r, r)]), [REGENERATOR.r, REGENERATOR.neck], [REGENERATOR.wide, REGENERATOR.shoulder],
    ...bow(REGENERATOR.wide, bore(FIRE.volume, USUAL.duct)).reverse().map((r): P2 => [r, REGENERATOR.high + head(REGENERATOR.wide, r)]),
  ] as P2[],
  reactor: [
    [PIPE.out + 0.02, STRIPPER.low - 0.6], [STRIPPER.r, STRIPPER.low], [STRIPPER.r, STRIPPER.high], [REACTOR.r, REACTOR.low],
    ...bow(REACTOR.r, bore(VAPOR, USUAL.duct)).reverse().map((r): P2 => [r, REACTOR.high + head(REACTOR.r, r)]),
  ] as P2[],
};
/** The same outline, this much further out. */
export function outward(line: P2[], by: number): P2[] {
  return line.map((p, i): P2 => {
    const [a, b] = [line[Math.max(0, i - 1)]!, line[Math.min(line.length - 1, i + 1)]!];
    const [u, v] = [[p[0] - a[0], p[1] - a[1]], [b[0] - p[0], b[1] - p[1]]].map(([x, y]) => [x! / (Math.hypot(x!, y!) || 1), y! / (Math.hypot(x!, y!) || 1)]) as [P2, P2];
    const n: P2 = [u[1] + v[1], -u[0] - v[0]];
    // The corner of two walls lies further out than either wall.
    const l = Math.hypot(...n);
    const stretch = i && i < line.length - 1 ? 2 / l : 1;
    return [Math.max(0, p[0] + (n[0] / l) * by * Math.min(stretch, 1.4)), p[1] + (n[1] / l) * by * Math.min(stretch, 1.4)];
  });
}
/** Half a wall of steel with its lining, about the frame's own axis. */
function lined(k: Kit, line: P2[]) {
  const [brick, skin, out] = [line, outward(line, LINING), outward(line, COAT)];
  k.use(LINED).lathe([...skin, ...[...brick].reverse(), skin[0]!], { ...HALF, cut: LINED });
  k.use(SKIN).lathe([...out, ...[...skin].reverse(), out[0]!], { ...HALF, cut: CUT });
}
/** A wall that a pipe ends at: an upright shell about `x`, met from this side. */
interface Wall {
  x: number;
  r: number;
  side: 1 | -1;
}
export const ENDS: Record<"hot" | "spent", [Wall, Wall]> = {
  hot: [{ x: BED.x, r: BED.r, side: 1 }, { x: PIPE.x, r: PIPE.r, side: -1 }],
  spent: [{ x: PIPE.x, r: STRIPPER.r, side: -1 }, { x: BED.x, r: BED.r, side: 1 }],
};
/** How far along its axis a pipe's shell meets a wall: this far from the axis, at angle `a` round it. */
export function meets([x, y, , o]: Frame, wall: Wall, r: number, a: number) {
  const z = r * Math.sin(a);
  return (wall.x + wall.side * Math.sqrt(wall.r ** 2 - z * z) - o[0] - x[0] * r * Math.cos(a)) / y[0];
}
/** Half of a thick pipe between two upright shells, its ends cut to their round. */
function saddled(k: Kit, frame: Frame, [low, high]: [Wall, Wall], r0: number, r1: number, skin: Paint, cut: Paint) {
  const n = Math.max(6, Math.round(k.round(r1) / 2));
  const on = (r: number, i: number, end: Wall): V3 => {
    const a = Math.PI * (1 + i / n);
    return [r * Math.cos(a), meets(frame, end, r, a), r * Math.sin(a)];
  };
  // Seen from where the normal points, the corners run counter-clockwise.
  const patch = (p: [V3, V3, V3, V3], normal: (q: V3) => V3) => {
    const [u, v] = [add(p[1], mul(p[0], -1)), add(p[3], mul(p[0], -1))];
    const m = normal(p[0]);
    const faces = (u[1] * v[2] - u[2] * v[1]) * m[0] + (u[2] * v[0] - u[0] * v[2]) * m[1] + (u[0] * v[1] - u[1] * v[0]) * m[2];
    const [a, b, c, d] = (faces < 0 ? [p[0], p[3], p[2], p[1]] : p).map((q) => k.vertex(q, normal(q))) as [number, number, number, number];
    k.quad(a, b, c, d);
  };
  k.in(frame, () => {
    k.use(skin);
    for (const [r, s] of [[r1, 1], [r0, -1]] as const) for (let i = 0; i < n; i++) {
      patch([on(r, i, low), on(r, i + 1, low), on(r, i + 1, high), on(r, i, high)], (q) => [(q[0] / r) * s, 0, (q[2] / r) * s]);
    }
    k.use(cut);
    for (const i of [0, n]) patch([on(r0, i, low), on(r1, i, low), on(r1, i, high), on(r0, i, high)].map((q): V3 => [q[0], q[1], 0.002]) as [V3, V3, V3, V3], () => [0, 0, 1]);
  });
}
/** A frame whose y runs from `a` to `b`, both in the plane of the saw, and whose z is the scene's. */
export function slant(a: V3, b: V3): [Frame, number] {
  const [x, y] = [b[0] - a[0], b[1] - a[1]];
  const l = Math.hypot(x, y);
  return [[[y / l, -x / l, 0], [x / l, y / l, 0], [0, 0, 1], a], l];
}

/**
 * A cyclone about the frame's axis, its roof at y = 0: a barrel, a cone, a leg that hands the catalyst down, and the gas's way
 * out in the middle. `open` saws it in half.
 */
export const CYCLONE = { barrel: 1.5, whole: 4, dust: 0.1875, finder: 0.25, deep: 0.6, mouth: [0.5, 0.2] as const };
function spinner(k: Kit, d: number, leg: number, legWide: number, up: number, open: boolean) {
  const { barrel, whole, dust, finder, deep } = CYCLONE;
  const wall = 0.03;
  const cut = open ? HALF : {};
  const line: P2[] = [[legWide, -leg], [legWide, -whole * d - 0.12], [dust * d, -whole * d], [d / 2, -barrel * d], [d / 2, 0]];
  k.use(HARD).lathe([...outward(line, wall), ...[...line].reverse(), outward(line, wall)[0]!], cut);
  const r = finder * d;
  k.lathe([[r, 0], [d / 2 + wall, 0], [d / 2 + wall, wall], [r, wall], [r, 0]], cut);
  k.lathe([[r - 0.02, -deep * d], [r, -deep * d], [r, up], [r - 0.02, up], [r - 0.02, -deep * d]], cut);
}
/** The box through which gas enters a cyclone along its wall, from `from` toward the barrel at `to`. */
function throat(k: Kit, from: V3, to: V3, d: number) {
  const [tall, wide] = [CYCLONE.mouth[0] * d, CYCLONE.mouth[1] * d];
  k.use(HARD).beam(from, to, tall, wide);
}

function reactor(k: Kit) {
  const { x, r, low, high } = REACTOR;
  k.in(at(x, 0, 0), () => {
    lined(k, INNER.reactor);
    // The riser runs up through the stripper. Its shell ends under the arms that lead into the two cyclones.
    k.use(LINED).lathe([[PIPE.r, FOOT - 2.3], [PIPE.r + LINING, FOOT - 2.3], [PIPE.r + LINING, PIPE.top + 0.1], [PIPE.r, PIPE.top + 0.1], [PIPE.r, FOOT - 2.3]], { ...HALF, cut: LINED });
    k.use(SKIN).lathe([[PIPE.out - STEEL, FOOT - 2.4], [PIPE.out, FOOT - 2.4], [PIPE.out, PIPE.top + 0.13], [0, PIPE.top + 0.13], [0, PIPE.top + 0.1], [PIPE.out - STEEL, PIPE.top + 0.1], [PIPE.out - STEEL, FOOT - 2.4]], { ...HALF, cut: CUT });
    // Shelves in turn on the riser and on the wall: the catalyst runs down over them while steam strips it.
    const [near, far] = [PIPE.out, STRIPPER.r];
    const gap = (far - near) * 0.42;
    for (let i = 0; i < SHELVES.length; i++) {
      const y = SHELVES[i]!;
      const line: P2[] = i % 2 ? [[near, y + (far - near - gap) * 0.9], [far - gap, y]] : [[near + gap, y], [far, y + (far - near - gap) * 0.9]];
      k.use(HARD).lathe([line[0]!, line[1]!, [line[1]![0], line[1]![1] + 0.04], [line[0]![0], line[0]![1] + 0.04], line[0]!], HALF);
    }
    k.use(P.bright).lathe(circle((near + far) / 2, STRIPPER.low + 0.25, 0.045), HALF);
    // Rings that stiffen the shell where a cone meets a cylinder.
    for (const [q, y] of [[STRIPPER.r, STRIPPER.high], [r, low]] as P2[]) k.use(P.steel).lathe([[q + COAT, y - 0.05], [q + COAT + 0.14, y - 0.05], [q + COAT + 0.14, y + 0.05], [q + COAT, y + 0.05]], HALF);
  });
  // Two cyclones take the vapor straight from the riser, and two more behind them take what those let through.
  const y = PIPE.top;
  const leg = y - STRIPPER.high + 1.1;
  for (const s of [-1, 1]) {
    const cx = x + s * ROUGH.away;
    k.in(at(cx, y, 0), () => spinner(k, ROUGH.d, leg, 0.17, 0.95, true));
    const z = -(ROUGH.d / 2) * (1 - CYCLONE.mouth[1]);
    throat(k, [x + s * PIPE.r * 0.7, y - 0.27 * ROUGH.d, z * 0.62], [cx, y - 0.27 * ROUGH.d, z], ROUGH.d);
    const [bx, bz, d] = [x + s * 0.82, -(r - 0.85), ROUGH.d * 0.84];
    k.in(at(bx, y + 0.35, bz), () => spinner(k, d, leg + 0.35, 0.09, 0.8, false));
    k.use(HARD).pipe([[cx, y + 0.95, -0.03], [cx, y + 1.25, -0.03], [cx, y + 1.25, bz], [bx + s * 0.4, y + 0.35 - 0.27 * d, bz]].slice(0, 3) as V3[], CYCLONE.finder * ROUGH.d * 0.92, { bend: 0.4 });
    throat(k, [cx, y + 0.72, bz], [bx, y + 0.1, bz], d);
    const out = CYCLONE.finder * d;
    k.use(HARD).pipe([[bx, y + 1.1, bz], [bx, high + 0.1, bz], [x + s * out * 1.05, high + 0.55, -out], [x + s * out * 1.05, high + head(r, out), -out]], out, { bend: 0.5 });
  }
}
/** The stripper's shelves, from the lowest. */
export const SHELVES = Array.from({ length: 8 }, (_, i) => STRIPPER.low + 0.75 + i * 0.95);

function regenerator(k: Kit) {
  const { x, r, low, wide, high, grid } = REGENERATOR;
  k.in(at(x, 0, 0), () => {
    lined(k, INNER.regenerator);
    for (const [q, y] of [[r, REGENERATOR.neck], [wide, REGENERATOR.shoulder]] as P2[]) k.use(P.steel).lathe([[q + COAT, y - 0.06], [q + COAT + 0.16, y - 0.06], [q + COAT + 0.16, y + 0.06], [q + COAT, y + 0.06]], HALF);
    // Air comes up in the middle, and leaves through nozzles under a grid of pipes.
    const air = AIR;
    k.use(HARD).lathe([[air - 0.02, low - r / 2 - 1.4], [air, low - r / 2 - 1.4], [air, grid - 0.1], [air - 0.02, grid - 0.1], [air - 0.02, low - r / 2 - 1.4]], HALF);
    k.beam([-r * 0.86, grid, -0.16], [r * 0.86, grid, -0.16], 0.3, 0.3);
    const n = 13;
    for (let i = 0; i < n; i++) {
      const a = ((i + 0.5) / n) * 2 - 1;
      const [px, reach] = [a * r * 0.9, Math.sqrt(Math.max(0, (r * 0.93) ** 2 - (a * r * 0.9) ** 2))];
      // Each stands out of the catalyst's sawn face a little, so that its end shows.
      k.use(HARD).rod([px, grid, 0.012], [px, grid, -reach], 0.075, { ends: true });
      for (let z = -0.14; z > -reach; z -= 0.42) k.rod([px, grid - 0.06, z], [px + 0.03, grid - 0.2, z], 0.022, { cuts: 6 });
    }
    // Six pairs of cyclones. The three in front went with the half that is sawn off.
    for (let i = 0; i < PAIRS / 2; i++) {
      const a = Math.PI * (1 + (2 * i + 1) / PAIRS);
      const [one, two] = FINE.ring.map((q) => mul(round(a), q)) as [V3, V3];
      const roof = high - 0.35;
      k.in(at(one[0], roof, one[2]), () => spinner(k, FINE.d, roof - grid - 2.2, 0.14, 0.34, false));
      k.in(at(two[0], roof + 0.35, two[2]), () => spinner(k, FINE.d * 0.96, roof + 0.35 - grid - 3.0, 0.08, 0.5, false));
      const side: V3 = [-Math.sin(a), 0, Math.cos(a)];
      const door = add(one, mul(side, (FINE.d / 2) * 0.8));
      throat(k, add(add(door, mul(round(a), 0.62)), [0, roof - 0.27 * FINE.d, 0]), add(door, [0, roof - 0.27 * FINE.d, 0]), FINE.d);
      throat(k, add(one, [0, roof + 0.3, 0]), add(add(two, mul(side, 0.3)), [0, roof + 0.2, 0]), FINE.d * 0.8);
    }
    // The box in the crown that gathers the smoke of all six.
    const [box, deck] = [2.2, high + 0.55];
    k.use(HARD).lathe([[0, deck], [box, deck], [box, high + head(wide, box) - 0.05], [box - 0.03, high + head(wide, box) - 0.05], [box - 0.03, deck + 0.03], [0, deck + 0.03]], HALF);
  });
  skirt(k, x, r + COAT - 0.02, low - 0.2);
}

/** Half a lined pipe in the plane of the saw, with a valve whose plate slides across it. */
function standpipe(k: Kit, [a, b]: [V3, V3], ends: [Wall, Wall], valve: number) {
  const [frame, l] = slant(a, b);
  const [r, out] = [STANDPIPE, STANDPIPE + COAT];
  saddled(k, frame, ends, r, r + LINING, LINED, LINED);
  saddled(k, frame, ends.map((e) => ({ ...e, r: e.r + LINING })) as [Wall, Wall], r + LINING, out, SKIN, CUT);
  k.in(frame, () => {
    const y = valve * l;
    for (const s of [-0.42, 0.42]) k.use(P.steel).lathe([[out, y + s - 0.05], [out + 0.17, y + s - 0.05], [out + 0.17, y + s + 0.05], [out, y + s + 0.05]], HALF);
    // The body, the plate in it, its stem and the oil cylinder that moves it.
    k.use(HARD).box([0.32 * r, y, -r / 2 + 0.01], [1.36 * r, 0.09, r]);
    const way = 1;
    const box = out + 0.55;
    k.use(P.grey).box([way * (out + 0.28), y, -0.34], [0.62, 0.6, 0.66]);
    k.use(P.bright).rod([way * box, y, -0.34], [way * (box + 0.65), y, -0.34], 0.045);
    k.use(P.motor).rod([way * (box + 0.55), y, -0.34], [way * (box + 1.5), y, -0.34], 0.16, { ends: true });
    for (const s of [-0.2, 0.2]) k.use(P.steel).rod([way * box, y + s, -0.34], [way * (box + 0.6), y + s, -0.34], 0.03);
    // Joints that give when the pipe grows hot.
    for (const c of [0.24, 0.8]) for (let i = 0; i < 4; i++) k.use(P.bright).lathe([[out, c * l + i * 0.1], [out + 0.06, c * l + i * 0.1 + 0.025], [out + 0.06, c * l + i * 0.1 + 0.065], [out, c * l + i * 0.1 + 0.09]], HALF);
  });
}

/** The section of a ring of round pipe. */
const circle = (r: number, y: number, thick: number) => Array.from({ length: 13 }, (_, i): P2 => [r + Math.cos((i / 12) * TAU) * thick, y + Math.sin((i / 12) * TAU) * thick]);

/** Where the oil goes in: six nozzles round the riser that point upward, of which the three behind are left. */
export const NOZZLES = [1, 3, 5].map((i) => Math.PI * (1 + i / 6));
function feed(k: Kit) {
  const ring = 1.55;
  k.in(at(PIPE.x, FOOT, 0), () => {
    for (const a of NOZZLES) {
      const out = round(a);
      const tip: V3 = add(mul(out, PIPE.r - 0.06), [0, 0, 0]);
      const back: V3 = add(mul(out, ring - 0.32), [0, -0.52, 0]);
      const d = mul(add(back, mul(tip, -1)), 1 / Math.hypot(...add(back, mul(tip, -1))));
      k.use(P.bright).rod(tip, back, 0.055, { ends: true });
      k.use(P.steel).rod(add(tip, mul(d, 0.16)), add(tip, mul(d, 0.52)), 0.12);
      flange(k, add(tip, mul(d, 0.52)), d, 0.12);
      k.use(P.jacket).pipe([back, add(mul(out, ring), [0, -0.62, 0]), add(mul(out, ring), [0, -0.95, 0])], 0.06, { bend: 0.12 });
    }
    k.use(P.jacket).lathe(circle(ring, -0.98, 0.11), { from: Math.PI + 0.28, to: TAU - 0.28, caps: true });
    // The oil comes along the ground from the furnace, and steam lifts the catalyst from below.
    k.pipe([[0, -0.98, -ring], [0, -FOOT + 0.45, -ring], [0, -FOOT + 0.45, -9]], 0.13, { bend: 0.4 });
    k.use(P.jacket).pipe([[0, -2.42, 0], [0, -3.3, 0], [0.0, -3.3, -1.0], [2.6, -3.3, -1.0], [2.6, -3.3, -9]], 0.08, { bend: 0.2 });
    k.use(SKIN).lathe([[0.08, -2.75], [PIPE.out, -2.4], [PIPE.out - STEEL, -2.4], [0.08, -2.72]], HALF);
    k.use(P.bright).lathe([[0, -2.12], [PIPE.r - 0.06, -2.12], [PIPE.r - 0.06, -2.05], [0, -2.05]], HALF);
  });
}

/** The vapor's way to the column that sorts it, and the smoke's way to the boiler and the stack. */
export const STACK = { x: -15.2, z: -4.5, r: 1.05, high: 41 };
function ways(k: Kit) {
  const vapor = bore(VAPOR, USUAL.duct) + COAT;
  const crown = REACTOR.high + head(REACTOR.r, vapor);
  k.use(SKIN).pipe([[REACTOR.x, crown - 0.1, 0], [REACTOR.x, crown + 1.5, 0], [REACTOR.x + 6, crown + 1.5, -0.4], [REACTOR.x + 6, 2.2, -0.4], [REACTOR.x + 6, 2.2, -9]], vapor, { bend: 1.1 });
  for (const y of [9, 17, 25, 33]) flange(k, [REACTOR.x + 6, y, -0.4], [0, 1, 0], vapor);
  const smoke = bore(FIRE.volume, USUAL.duct) + COAT;
  const hood = REGENERATOR.high + head(REGENERATOR.wide, smoke);
  k.use(SKIN).pipe([[BED.x, hood - 0.1, 0], [BED.x, hood + 1.9, 0], [-12.6, hood + 1.9, -0.6], [-12.6, 5.6, -0.6], [STACK.x, 5.6, STACK.z]], smoke, { bend: 1.5 });
  for (const y of [24, 12]) flange(k, [-12.6, y, -0.6], [0, 1, 0], smoke);
  // A vessel with plates full of holes takes the last pressure out of the smoke.
  k.in(at(-12.6, 14.2, -0.6), () => k.use(SKIN).lathe([[smoke, 0], [1.15, 0.8], [1.15, 5.2], [smoke, 6]]));
  for (const y of [15.4, 17, 18.6]) k.in(at(-12.6, y, -0.6), () => k.use(P.steel).lathe([[1.15, 0], [1.24, 0.01], [1.24, 0.08], [1.15, 0.09]]));
  k.in(at(STACK.x, 0, STACK.z), () => {
    k.use(P.concrete).lathe([[STACK.r + 0.7, -0.3], [STACK.r + 0.7, 0.3], [0, 0.3]]);
    k.use(P.grey).lathe([[STACK.r + 0.35, 0.3], [STACK.r, 6], [STACK.r * 0.86, STACK.high], [STACK.r * 0.86 - 0.05, STACK.high], [STACK.r * 0.86 - 0.05, STACK.high - 1.5]]);
    for (const y of [12, 20, 28, 36]) k.use(P.steel).lathe([[STACK.r - 0.02, y], [STACK.r + 0.05, y + 0.01], [STACK.r + 0.05, y + 0.1], [STACK.r - 0.04, y + 0.11]]);
  });
  // Air from the blower passes the heater that is lit only to start the unit.
  const air = AIR + 0.02;
  const floor = REGENERATOR.low - REGENERATOR.r / 2 - 1.4;
  k.use(P.jacket).pipe([[BED.x, floor + 0.05, -0.02], [BED.x, 1.5, -0.02], [BED.x, 1.5, -9]], air, { bend: 0.9 });
  k.in(along([BED.x, 1.5, -5.2], [0, 0, -1]), () => k.use(P.grey).lathe([[air, 0], [0.85, 0.5], [0.85, 2.9], [air, 3.3]]));
}
/** Two bins: fresh catalyst goes into the regenerator from one, and the other takes what is drawn off. */
export const BINS = [{ x: 14.4, z: -3.6 }, { x: 18.4, z: -3.6 }].map((b) => ({ ...b, r: 1.55, low: 7.2, high: 15.4 }));
function bins(k: Kit) {
  for (const { x, z, r, low, high } of BINS) {
    k.in(at(x, 0, z), () => {
      k.use(P.white).lathe([[0.14, low - 2.3], [r, low], [r, high], ...bow(r).reverse().map((q): P2 => [q, high + head(r, q)])]);
      for (const y of [low + 0.05, high - 0.05]) k.use(P.steel).lathe([[r, y - 0.05], [r + 0.09, y - 0.05], [r + 0.09, y + 0.05], [r, y + 0.05]]);
      for (const a of [0.8, 2.35, 3.95, 5.5]) {
        const p = mul(round(a), r + 0.08);
        k.use(P.grey).beam(add(p, [0, 0, 0]), add(p, [0, low + 1.6, 0]), 0.24, 0.24);
        k.use(P.concrete).box(add(p, [0, 0.05, 0]), [0.6, 0.4, 0.6]);
      }
      // The small cyclone on its roof keeps dust out of the air.
      k.in(at(0.55, high + 2.9, 0), () => spinner(k, 0.5, 2.2, 0.05, 0.5, false));
      flange(k, [0, low - 2.3, 0], [0, 1, 0], 0.14);
    });
    k.in(at(x, 0, z), () => ladder(k, mul(round(1.57), r), high, round(1.57)));
  }
  const [fresh] = BINS;
  const z = -8.4;
  k.use(P.jacket).pipe([[fresh!.x, fresh!.low - 2.3, fresh!.z], [fresh!.x, 1.1, fresh!.z], [fresh!.x, 1.1, z], [-0.9, 1.1, z], [-0.9, 12.2, z], [-0.9, 12.2, -2.2], [BED.x + BED.r * 0.8, 12.2, -2.2]], 0.07, { bend: 0.5 });
}
/** The frame that carries the reactor, and the walkways. */
export const FRAME = { x: PIPE.x, z: -6.1, wide: 7.4, deep: 3.6, floors: [6.2, 12.4, 18.6, 24.8, 31, 37.2] };
function access(k: Kit) {
  bay(k, FRAME);
  // Brackets hold the reactor on two beams of the frame.
  for (const s of [-1, 1]) {
    const p: V3 = [REACTOR.x + s * (STRIPPER.r + 0.5), STRIPPER.high - 0.5, -0.4];
    k.use(P.grey).beam(add(p, [s * 1.4, -0.3, -0.3]), [p[0] + s * 1.4, p[1] - 0.3, FRAME.z + FRAME.deep / 2], 0.5, 0.26);
    k.beam(add(p, [-s * 0.4, -0.3, -0.3]), add(p, [s * 1.6, -0.3, -0.3]), 0.42, 0.26);
  }
  const yard = { k, lamps: [] };
  const walls: [number, number, number, number, number][] = [
    [BED.x, 12.3, BED.r, 1.05, 1.62], [BED.x, 20.2, REGENERATOR.wide, 1.05, 1.95], [BED.x, REGENERATOR.high - 0.1, REGENERATOR.wide, 1.05, 1.95], [REACTOR.x, REACTOR.high - 0.1, REACTOR.r, 1.62, 1.95],
  ];
  for (const [x, h, r, from, to] of walls) gallery(yard, x, 0, h, r + COAT + 0.05, r + COAT + 1.05, Math.PI * from, Math.PI * to);
  const rung = Math.PI * 1.2;
  for (const [foot, up, r] of [[0, 12.3, BED.r], [20.2, REGENERATOR.high - 0.1, REGENERATOR.wide]] as V3[]) k.in(at(BED.x, 0, 0), () => ladder(k, add([0, foot, 0], mul(round(rung), r + COAT)), up, round(rung)));
  manway(k, add([BED.x, 13.4, 0], mul(round(Math.PI * 1.12), BED.r + COAT)), round(Math.PI * 1.12), 0.36);
  manway(k, add([REACTOR.x, REACTOR.low + 1.2, 0], mul(round(Math.PI * 1.88), REACTOR.r + COAT)), round(Math.PI * 1.88), 0.36);
}

export const cracker: Machine = {
  still(k) {
    reactor(k);
    regenerator(k);
    standpipe(k, HOT, ENDS.hot, 0.52);
    standpipe(k, SPENT, ENDS.spent, 0.55);
    feed(k);
    ways(k);
    bins(k);
    access(k);
  },
  parts: {},
};
