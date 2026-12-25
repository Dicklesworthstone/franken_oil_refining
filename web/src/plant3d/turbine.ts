/**
 * The refinery's steam turbine: 19 wheels on one shaft, each behind a ring of nozzles, with two taps where steam leaves for the
 * refinery's heaters and a condenser behind the last wheel. How long the blades are and how they are bent follows from FORL's
 * steam (`blading.ts`). Everything else is chosen here, in the usual way for a machine of this size: the forged rotor, the
 * diaphragms that hold the nozzles, the split casing, valves lifted by one bar, bearings, and the cone toward the condenser.
 *
 * The casing's upper half is off in front. Behind, it is sawn through the middle of the shaft.
 */
import { bend, bladeCut, FIRST, laid, LAST, outline, ROWS, TAPS, vaneCut, walls, type Row } from "./blading";
import { arc, at, BABBITT, CAST, CUT, FORGED, GROUND, nut, onX, plinth, ringOf, TAU, TURNED, type Kit, type P2, type V3 } from "./bits";
import { cross, dot, paint, sub, unit, type Frame, type Paint } from "./kit";
import type { Machine } from "./machines";
import { control, flange, gauge, P } from "./parts";

/* ---------- Chosen sizes ---------- */
export const FLOOR = -1.75;
/** The concrete under it is this thick. */
export const SLAB = 0.14;
/** The shaft's radius under the nozzles of each wheel: it grows with the wheels. */
export const shaft = (row: Row) => (row.part === 1 ? 0.29 : row.part === 2 ? 0.31 : 0.36 + (0.06 * (row.n - 13)) / 6);
/** The band round the blades' tips. The last blades are too long and too fast to carry one. */
export const banded = (row: Row) => row !== LAST;
export const band = (row: Row) => 0.004 + 0.012 * (row.tip - row.foot);
/** How far a ring of nozzles reaches over the wheel behind it, and how wide the casing is bored for it. */
export const reach = (row: Row) => row.wheel[1] + 0.007 + 0.07 * (row.tip - row.foot);
const largest = (part: number) => Math.max(...ROWS.filter((r) => r.part === part).map((r) => r.tip));
export const bore = (row: Row) => (row.part < 3 ? largest(row.part) + 0.073 : row.tip + 0.062 + 0.03 * (row.tip - row.foot));
/** Room round the first nozzles, and the rooms with the taps: how wide they are [m from the shaft's middle]. */
export const INLET: P2 = [FIRST - 0.34, FIRST - 0.02];
const ROOM = { inlet: 0.62, taps: [0.74, 0.84], walls: [0.1, 0.085] };
/** The valves over the first nozzles: where they stand, how far apart, and how far the bar has to rise before it takes the next one along. */
export const VALVES = { x: (INLET[0] + INLET[1]) / 2, y: 1.12, apart: 0.27, order: [0, 1, 3], slack: 0.012, lift: 0.06, bore: 0.08 };
const SEAT = VALVES.y - 0.15;
export const BAR = 1.54;
/** Where the exhaust's cone ends, and how wide it is there. */
export const MOUTH: P2 = [2.9, 1.42];
const END = reach(LAST) + 0.02;
/** Bearings: from where to where, and the shaft's radius in them. */
export const FRONT = { x: [-3.0, -2.76] as P2, r: 0.15 };
export const REAR = { x: [2.05, 2.33] as P2, r: 0.16 };
const COLLAR = { x: [-3.21, -3.15] as P2, r: 0.27 };
/** The steam's pipes to and from the machine: where they go down or under it, and their bores. */
export const PIPES = { back: -1.5, live: 0.15, taps: TAPS.map(([a, b], i) => ({ x: (a + b) / 2, r: [0.13, 0.22][i]!, y: [-1.32, -1.4][i]! })) };

/* ---------- Paints ---------- */
const BLADE = paint(0xc3c8cc, 0.24, 0.95, { finish: "turned" });
const VANE = paint(0xa49c8c, 0.32, 0.92, { finish: "turned" });
const RING = paint(0x7d8186, 0.42, 0.75, { finish: "forged" });
const JOINT = paint(0xb4b8bc, 0.28, 0.9, { finish: "turned" });
const SHEET = paint(0x34617e, 0.5, 0.08);

/** What is left of a ring about the shaft: sawn above, and opened along its joint in front. */
function kept(k: Kit, m: Paint, profile: P2[], from = 0) {
  const line = [...profile, profile[0]!];
  k.use(m).in(onX(), () => {
    k.lathe(line, { from, to: Math.PI, caps: true, cut: CUT });
    k.lathe(line, { from: Math.PI, to: 1.5 * Math.PI, caps: true, cut: JOINT });
  });
}
/** Is this angle, from the top toward the viewer, where metal is left? */
export const stays = (turn: number) => ((turn % TAU) + TAU) % TAU >= Math.PI / 2;
const ring = (r0: number, r1: number, [a, b]: P2): P2[] => [[r1, a], [r1, b], [r0, b], [r0, a]];
/** Sharp rings that all but touch the shaft or a band, from `b` back to `a`: steam loses its pressure from one to the next. */
const teeth = (base: number, tip: number, [a, b]: P2, n: number): P2[] =>
  Array.from({ length: n }, (_, i) => b - ((b - a) * (i + 0.5)) / n).flatMap((x): P2[] => [[base, x + 0.0032], [tip, x + 0.0006], [tip, x - 0.0006], [base, x - 0.0032]]);

/** A skin through closed rings of points, one behind the other. */
function loft(k: Kit, rings: V3[][], cap: boolean) {
  const n = rings[0]!.length;
  const last = rings.length - 1;
  const facing = (s: number, i: number) => unit(cross(sub(rings[s]![(i + 1) % n]!, rings[s]![(i + n - 1) % n]!), sub(rings[Math.min(last, s + 1)]![i]!, rings[Math.max(0, s - 1)]![i]!)));
  const middle = rings[0]!.reduce((m, p): V3 => [m[0] + p[0] / n, m[1] + p[1] / n, m[2] + p[2] / n], [0, 0, 0]);
  const out = rings[0]!.reduce((sum, p, i) => sum + dot(facing(0, i), sub(p, middle)), 0) > 0 ? 1 : -1;
  const ids = rings.map((r, s) => r.map((p, i) => k.vertex(p, facing(s, i).map((v) => v * out) as V3)));
  for (let s = 0; s < last; s++) for (let i = 0; i < n; i++) {
    const j = (i + 1) % n;
    const four = [ids[s]![i]!, ids[s]![j]!, ids[s + 1]![j]!, ids[s + 1]![i]!] as const;
    if (out > 0) k.quad(...four);
    else k.quad(four[3], four[2], four[1], four[0]);
  }
  if (!cap) return;
  const end = rings[last]!;
  const top = end.map((p) => k.vertex(p, [0, 1, 0]));
  for (let i = 1; i < n - 1; i++) out > 0 ? k.tri(top[0]!, top[i]!, top[i + 1]!) : k.tri(top[0]!, top[i + 1]!, top[i]!);
}
const stations = (row: Row, detail: number) => Math.max(2, Math.min(9, Math.round((row.tip - row.foot) * 18 * detail) + 1));

/** One blade of a wheel, at the top of the machine. */
export function blade(k: Kit, row: Row) {
  const n = stations(row, k.detail);
  const mid = (row.wheel[0] + row.wheel[1]) / 2;
  const around = row.part < 3 ? 14 : 18;
  k.use(BLADE);
  loft(k, Array.from({ length: n }, (_, i) => {
    const cut = bladeCut(row, i / (n - 1));
    return laid(cut, mid, cut.r + (i ? 0.0005 : -0.002), around);
  }), !banded(row));
}
/** One nozzle's wall, at the top of the machine. It reaches a little into both rings that hold it. */
export function vane(k: Kit, row: Row) {
  const n = stations(row, k.detail * 0.6);
  const mid = (row.nozzle[0] + row.nozzle[1]) / 2;
  k.use(VANE);
  loft(k, Array.from({ length: n }, (_, i) => {
    const t = i / (n - 1);
    return outline(vaneCut(row, t), 16).map(([x, y]): V3 => {
      const [foot, tip] = walls(mid + x);
      const r = foot - 0.002 + (tip - foot + 0.004) * t;
      return [mid + x, r * Math.cos(y / r), r * Math.sin(y / r)];
    });
  }), false);
}
/** How far round a nozzle's wall reaches from its middle, toward either side [rad]. */
export function spread(row: Row): P2 {
  const cut = vaneCut(row, 0);
  const ys = [0, 0.25, 0.5, 0.75, 1].map((t) => bend(cut, t) / cut.r);
  return [Math.min(...ys) - 0.01, Math.max(...ys) + 0.01];
}
/** Angles of the nozzles that are left. Those that the saw would meet are taken out. */
export function vanesOf(row: Row): number[] {
  const [low, high] = spread(row);
  return Array.from({ length: row.vanes }, (_, i) => ((i + 0.5) / row.vanes) * TAU).filter((a) => a + low > Math.PI / 2 && a + high < TAU);
}

/** The forged rotor: shaft and wheels in one piece, bands round the blades, the collar that takes the thrust, and half a coupling at its end. */
function rotor(k: Kit) {
  const wheels = ROWS.flatMap((row): P2[] => {
    const [a, b] = row.wheel;
    const [s, w] = [shaft(row), b - a];
    return [[s, a + 0.1 * w], [row.foot - 0.036, a + 0.17 * w], [row.foot - 0.028, a - 0.003], [row.foot, a - 0.003], [row.foot, b + 0.003], [row.foot - 0.028, b + 0.003], [row.foot - 0.036, b - 0.17 * w], [s, b - 0.1 * w]];
  });
  k.in(onX(), () => {
    k.use(TURNED).lathe([
      [0, -3.62], [0.3, -3.62], [0.3, -3.55], [0.17, -3.54], [FRONT.r, -3.5], [FRONT.r, COLLAR.x[0]], [COLLAR.r, COLLAR.x[0]], [COLLAR.r, COLLAR.x[1]], [FRONT.r, COLLAR.x[1]],
      [FRONT.r, -2.7], [0.2, -2.68], [0.2, -2.64], [0.24, -2.62], [0.24, -2.36], [shaft(ROWS[0]!), -2.3], ...wheels,
      [0.27, END + 0.01], [0.27, 1.9], [0.2, 1.93], [REAR.r, 1.98], [REAR.r, 2.4], [0, 2.4],
    ], { cuts: Math.round(80 * k.detail) });
    // The other half of the coupling belongs to the generator, which is left out: its shaft is sawn off.
    k.use(FORGED).lathe([[0.17, -4.0], [0.17, -3.72], [0.19, -3.7], [0.3, -3.695], [0.3, -3.625], [0, -3.625]], { cuts: Math.round(56 * k.detail) });
    k.use(CUT).lathe([[0, -4.0], [0.17, -4.0]], { cuts: Math.round(56 * k.detail) });
    k.use(BLADE);
    for (const row of ROWS) {
      const cuts = Math.round(84 * k.detail);
      if (banded(row)) k.lathe([...ring(row.tip, row.tip + band(row), row.wheel), [row.tip + band(row), row.wheel[0]]], { cuts });
      else {
        // A wire through the long blades keeps them from swinging.
        const [r, x] = [row.foot + 0.62 * (row.tip - row.foot), (row.wheel[0] + row.wheel[1]) / 2];
        k.lathe(Array.from({ length: 9 }, (_, i): P2 => [r + 0.006 * Math.cos((i / 8) * TAU), x + 0.006 * Math.sin((i / 8) * TAU)]), { cuts });
      }
    }
  });
  ringOf(k, [-3.55, 0, 0], [1, 0, 0], 0.245, 12, 0.022, 0.012);
  ringOf(k, [-3.695, 0, 0], [-1, 0, 0], 0.245, 12, 0.022, 0.012);
}

/** Two rings hold each set of nozzles: one sits in the casing and reaches over the wheel behind, one comes down to the shaft. */
function diaphragm(k: Kit, row: Row) {
  const [a, b] = row.nozzle;
  const [deep, s] = [b - a, shaft(row)];
  const [foot, tip] = [(x: number) => walls(x)[0], (x: number) => walls(x)[1]];
  const web: P2 = [a + 0.16 * deep, b - 0.16 * deep];
  kept(k, RING, [[foot(a), a], [foot(b), b], [foot(b) - 0.026, b], [foot(b) - 0.034, web[1]], [s + 0.013, web[1]], ...teeth(s + 0.013, s + 0.0015, web, row.part < 3 ? 4 : 6), [s + 0.013, web[0]], [foot(a) - 0.034, web[0]], [foot(a) - 0.026, a]]);
  const [out, end] = [bore(row) - 0.0015, reach(row)];
  const over = banded(row) ? row.tip + band(row) : row.tip;
  const seal = banded(row) ? teeth(over + 0.011, over + 0.0015, row.wheel, row.part < 3 ? 2 : 3) : [];
  const free = banded(row) ? over + 0.011 : over + 0.008;
  kept(k, RING, [[out, a + 0.004], [out, end], [free, end], ...seal, [free, b + 0.003], [tip(b), b + 0.002], [tip(a), a]]);
}

/** The casing's inside and outside from the first tap on, both with the steam. */
export const INSIDE: P2[] = ROWS.flatMap((row, i): P2[] => {
  const next = ROWS[i + 1];
  const own: P2[] = [[bore(row), i && ROWS[i - 1]!.part === row.part ? reach(ROWS[i - 1]!) + 0.001 : row.nozzle[0] + 0.002], [bore(row), reach(row)]];
  if (!next || next.part === row.part) return own;
  const wide = ROOM.taps[row.part - 1]!;
  return [...own, [wide, reach(row) + 0.012], [wide, next.nozzle[0] - 0.012]];
});
const OUTSIDE: P2[] = (() => {
  const [one, two] = [bore(ROWS[0]!) + 0.105, bore(ROWS[6]!) + 0.09];
  const taps = ROOM.taps.map((r, i) => r + ROOM.walls[i]!);
  const low = ROWS.filter((r) => r.part === 3);
  return [
    [ROOM.inlet + 0.12, INLET[1]], [one, INLET[1] + 0.07], [one, TAPS[0]![0] - 0.06], [taps[0]!, TAPS[0]![0] + 0.03], [taps[0]!, TAPS[0]![1] - 0.05], [two, TAPS[0]![1] + 0.04], [two, TAPS[1]![0] - 0.06], [taps[1]!, TAPS[1]![0] + 0.04],
    [taps[1]!, TAPS[1]![1] + 0.02], ...low.slice(3).map((r): P2 => [bore(r) + 0.058, r.nozzle[0] + 0.02]), [bore(LAST) + 0.05, END],
  ];
})();
/** How wide the casing is outside at this place. */
export function outside(x: number) {
  const i = OUTSIDE.findIndex(([, at1]) => at1 >= x);
  if (i <= 0) return OUTSIDE[i < 0 ? OUTSIDE.length - 1 : 0]![0];
  const [a, b] = [OUTSIDE[i - 1]!, OUTSIDE[i]!];
  return a[0] + ((b[0] - a[0]) * (x - a[1])) / (b[1] - a[1]);
}

function casing(k: Kit) {
  // From the first nozzles to the exhaust in one piece, and in front of it the head that the shaft comes through.
  kept(k, CAST, [...OUTSIDE, ...[...INSIDE, [bore(LAST), END] as P2].reverse(), [bore(ROWS[0]!), INLET[1]]]);
  const [a, b] = INLET;
  kept(k, CAST, [[0.36, -2.6], [0.36, -2.48], [0.68, a - 0.09], [ROOM.inlet + 0.12, a - 0.05], [ROOM.inlet + 0.12, a], [0.262, a], [0.262, -2.6]]);
  kept(k, TURNED, [...ring(0.2625, 0.2615, [-2.59, a + 0.004]).slice(0, 2), ...teeth(0.2585, 0.2415, [-2.59, a + 0.004], 11)]);
  // The wall round the first nozzles is open at the top, where the sawn valve lets its steam down.
  const slot = 0.12;
  kept(k, CAST, ring(ROOM.inlet, ROOM.inlet + 0.12, INLET), Math.asin(slot / (ROOM.inlet + 0.06)));
  for (const s of [-1, 1]) {
    const x: P2 = s < 0 ? [a, VALVES.x - slot] : [VALVES.x + slot, b];
    k.use(CAST).box([(x[0] + x[1]) / 2, ROOM.inlet + 0.055, -slot / 2 - 0.004], [x[1] - x[0], 0.13, slot]);
    k.use(CUT).box([(x[0] + x[1]) / 2, ROOM.inlet + 0.055, -0.0035], [x[1] - x[0], 0.13, 0.008]);
  }
  // The flange along the joint. Behind, both halves of it are bolted up. In front its studs stand free.
  const line = OUTSIDE.filter((_, i) => i !== 0);
  const edge = [[0.76, a - 0.08] as P2, ...line];
  const wide = 0.14;
  const plan: P2[] = [...edge.map(([r, x]): P2 => [x, r - 0.03]), ...[...edge].reverse().map(([r, x]): P2 => [x, r + wide])];
  const [front, back]: Frame[] = [[[1, 0, 0], [0, 0, 1], [0, -1, 0], [0, 0, 0]], [[1, 0, 0], [0, 0, -1], [0, 1, 0], [0, 0, 0]]];
  k.use(CAST).in(front!, () => k.plate(plan, 0.0012, 0.11));
  k.use(JOINT).in(front!, () => k.plate(plan, 0, 0.001));
  k.use(CAST).in(back!, () => {
    k.plate(plan, -0.11, -0.0015);
    k.plate(plan, 0.0015, 0.11);
  });
  for (let x = a - 0.02; x < END - 0.05; x += 0.128) {
    const r = Math.min(outside(x - 0.03), outside(x + 0.03)) + 0.085;
    k.use(P.bolt).rod([x, 0, r], [x, 0.21, r], 0.0165, { cuts: 14, ends: true });
    nut(k, [x, 0.11, -r], [0, 1, 0], 0.034, 0.02);
  }
  // Two feet carry the front end. They lie on ledges of the bearing's box, and slide there as the casing grows warm.
  for (const s of [-1, 1]) {
    k.use(CAST).box([-2.65, -0.075, s * 0.6], [0.54, 0.11, 0.16]);
    k.box([-2.4, -0.075, s * 0.69], [0.1, 0.11, 0.34]);
  }
  for (const { x, r } of PIPES.taps) {
    // The way out of each room, seen from inside as a dark hole.
    const wall = ROOM.taps[r < 0.2 ? 0 : 1]!;
    k.use(P.black).in(onX([x, 0, 0]), () => k.lathe([[wall - 0.002, -r], [wall - 0.002, r]].reverse() as P2[], { from: Math.PI - r / wall, to: Math.PI + r / wall }));
  }
}

/** A cone of sheet leads the steam into the condenser. In its middle, held by four ribs, sits the rear bearing. */
function exhaust(k: Kit) {
  const [from, r0] = [END, bore(LAST) - 0.01];
  const [to, r1] = MOUTH;
  const t = 0.022;
  const at1 = (x: number) => r0 + ((r1 - r0) * (x - from)) / (to - from);
  kept(k, SHEET, [[r0 + t, from + 0.05], [r1 + t, to], [r1, to], [r0, from + 0.05]]);
  kept(k, CAST, ring(r0, bore(LAST) + 0.13, [from + 0.002, from + 0.052]));
  kept(k, CAST, ring(bore(LAST) + 0.04, bore(LAST) + 0.13, [from - 0.05, from - 0.002]));
  kept(k, SHEET, ring(r1, r1 + 0.11, [to, to + 0.045]));
  const gone = (o: V3) => o[2] > 0.01 && o[1] > -0.04;
  ringOf(k, [from + 0.052, 0, 0], [1, 0, 0], bore(LAST) + 0.088, 44, 0.026, 0.012, gone);
  for (const x of [2.12, 2.52]) kept(k, SHEET, ring(at1(x) + t, at1(x) + t + 0.07, [x - 0.008, x + 0.008]));
  // The cone in the middle, its front wall with the seal round the shaft, and its round end.
  const inner: P2[] = [[LAST.foot - 0.012, from], [0.5, 2.3], [0.42, 2.62], [0.3, 2.74], [0.14, 2.79], [0, 2.8]];
  kept(k, SHEET, [...inner, [0, 2.782], [0.13, 2.772], [0.285, 2.724], [0.402, 2.61], [0.482, 2.29], [LAST.foot - 0.032, from]]);
  kept(k, SHEET, ring(0.3, LAST.foot - 0.032, [from + 0.002, from + 0.03]));
  kept(k, TURNED, [[0.312, from + 0.03], [0.312, from + 0.14], [0.29, from + 0.14], ...teeth(0.29, 0.2715, [from + 0.034, from + 0.14], 6), [0.29, from + 0.03]]);
  for (const a of [0.2, 0.9, 1.35].map((f) => f * Math.PI)) {
    const f: Frame = [[1, 0, 0], [0, Math.cos(a), -Math.sin(a)], [0, Math.sin(a), Math.cos(a)], [0, 0, 0]];
    k.use(SHEET).in(f, () => k.plate([[2.0, 0.53], [2.4, 0.45], [2.4, at1(2.4) + 0.01], [2.0, at1(2.0) + 0.01]], -0.022, 0.022));
  }
  bearing(k, REAR.x, REAR.r, true);
  kept(k, IRONED, ring(REAR.r + 0.075, 0.36, [REAR.x[0] + 0.05, REAR.x[1] - 0.05]));
  for (const s of [-1, 1]) {
    k.use(SHEET).box([2.45, -0.1, s * 1.44], [0.46, 0.2, 0.26]);
    plinth(k, 2.45, -0.21, s * 1.5, 0.7, -0.21 - FLOOR, 0.44);
  }
}
const IRONED = paint(0x767b80, 0.62, 0.08, { finish: "cast" });

/** A plain bearing: white metal in a steel shell. Where its cap is off, only its lower half is there. */
function bearing(k: Kit, x: P2, r: number, capped: boolean) {
  const [metal, shell] = [ring(r + 0.0006, r + 0.014, x), ring(r + 0.014, r + 0.075, [x[0] + 0.006, x[1] - 0.006])];
  if (capped) {
    kept(k, BABBITT, metal);
    kept(k, IRONED, shell);
    return;
  }
  k.in(onX(), () => {
    for (const [m, line] of [[BABBITT, metal], [IRONED, shell]] as const) k.use(m).lathe([...line, line[0]!], { from: Math.PI / 2, to: 1.5 * Math.PI, caps: true, cut: m === BABBITT ? BABBITT : JOINT });
  });
}
/** Plates that stand across the shaft: [away from the viewer, up], and x toward the front of the plate. */
const across: Frame = [[0, 0, -1], [0, 1, 0], [1, 0, 0], [0, 0, 0]];
/** The front bearing's box with its lid off: a plain bearing, and beside it the collar between its pads, which holds the shaft in place. */
function pedestal(k: Kit) {
  const [x0, x1, half, low] = [-3.4, -2.66, 0.44, -0.62];
  const wall = (r: number): P2[] => [[-half, low], [half, low], [half, 0], [r, 0], ...arc([0, 0], r, 0, -Math.PI, 28), [-half, 0]];
  k.use(CAST).in(across, () => {
    k.plate(wall(FRONT.r + 0.012), x0, x0 + 0.05);
    k.plate(wall(FRONT.r + 0.012), x1 - 0.05, x1);
    // What the bearing and the pads sit in.
    k.plate(wall(FRONT.r + 0.074), FRONT.x[0] + 0.03, FRONT.x[1] - 0.03);
    for (const x of [COLLAR.x[0] - 0.064, COLLAR.x[1] + 0.036]) k.plate(wall(FRONT.r + 0.03), x, x + 0.028);
  });
  for (const s of [-1, 1]) {
    k.use(CAST).box([(x0 + x1) / 2, low / 2, s * (half + 0.02)], [x1 - x0, -low, 0.045]);
    k.use(JOINT).box([(x0 + x1) / 2, 0.0004, s * (half + 0.02)], [x1 - x0, 0.0008, 0.045]);
    for (let i = 0; i < 5; i++) k.use(P.bolt).rod([x0 + 0.08 + (i * (x1 - x0 - 0.16)) / 4, 0, s * (half + 0.02)], [x0 + 0.08 + (i * (x1 - x0 - 0.16)) / 4, 0.07, s * (half + 0.02)], 0.011, { cuts: 12, ends: true });
  }
  for (const s of [-1, 1]) {
    k.use(CAST).box([-2.79, -0.25, s * 0.59], [0.25, 0.22, 0.23]);
    k.use(GROUND).box([-2.79, -0.135, s * 0.6], [0.23, 0.0098, 0.18]);
  }
  k.use(CAST).box([(x0 + x1) / 2, low + 0.02, 0], [x1 - x0, 0.04, 2 * half]);
  // Oil in the bottom of the box.
  k.use(paint(0x6b430e, 0.05, 0)).box([(x0 + x1) / 2, low + 0.16, 0], [x1 - x0 - 0.1, 0.003, 2 * half - 0.01]);
  bearing(k, FRONT.x, FRONT.r, false);
  k.in(onX(), () => {
    for (const x of [[COLLAR.x[0] - 0.036, COLLAR.x[0] - 0.0008], [COLLAR.x[1] + 0.0008, COLLAR.x[1] + 0.036]] as P2[])
      for (let i = 0; i < 5; i++) {
        const a = Math.PI / 2 + ((i + 0.5) / 5) * Math.PI;
        const line = ring(FRONT.r + 0.028, COLLAR.r - 0.012, x);
        k.use(BABBITT).lathe([...line, line[0]!], { from: a - 0.26, to: a + 0.26, caps: true, cut: BABBITT });
      }
  });
  plinth(k, (x0 + x1) / 2, low, 0, x1 - x0 + 0.24, low - FLOOR, 2 * half + 0.34);
  // Oil comes in at the side of the bearing and runs back out below.
  k.use(P.rail).pipe([[-3.04, -0.36, half + 0.04], [-3.04, -0.36, half + 0.16], [-3.04, FLOOR + 0.06, half + 0.16]], 0.02, { bend: 0.05, ends: true });
  gauge(k, [-3.24, -0.34, half + 0.05], [0, 0, 1]);
}

/** Steam comes into a chest over the first nozzles and passes down through valves in a row. A bar lifts them one after the other. */
function chest(k: Kit) {
  const { x, y, apart } = VALVES;
  const [w, h, wall] = [0.23, 0.22, 0.07];
  const back = -2.45 * apart - 0.2;
  const slot = 0.12;
  const half = (s: number, low: number, high: number): P2[] => {
    const right: P2[] = [[low, -h], [w, -h], [w, h], [high, h], [high, h - wall], [w - wall, h - wall], [w - wall, wall - h], [low, wall - h]];
    return s > 0 ? right : right.map(([a, b]): P2 => [-a, b]).reverse();
  };
  k.in(at(x, y, 0), () => {
    for (const s of [-1, 1]) {
      k.use(CAST).plate(half(s, 0, 0), back, -slot);
      k.plate(half(s, slot, 0.03), -slot, -0.001);
      k.use(CUT).plate(half(s, slot, 0.03), -0.001, 0);
    }
    k.use(CAST).box([0, 0, back - 0.03], [2 * w, 2 * h, 0.06]);
  });
  // Seats and the ways down. The first of them is sawn through.
  const seat: P2[] = [[slot, ROOM.inlet - 0.004], [slot, SEAT + 0.018], [VALVES.bore + 0.016, SEAT + 0.018], [VALVES.bore, SEAT], [VALVES.bore, ROOM.inlet - 0.004]];
  k.use(FORGED).in(at(x, 0, 0), () => k.lathe([...seat, seat[0]!], { from: Math.PI, to: TAU, caps: true, cut: CUT }));
  for (const i of [1, 2]) {
    const z = -i * apart;
    k.use(CAST).rod([x, Math.sqrt((ROOM.inlet + 0.1) ** 2 - z * z), z], [x, y - h + 0.01, z], 0.12);
    k.use(FORGED).in(at(x, 0, z), () => k.lathe([[slot, SEAT - 0.004], [slot, SEAT + 0.018], [VALVES.bore + 0.016, SEAT + 0.018], [VALVES.bore, SEAT - 0.004]]));
    k.use(P.black).in(at(x, SEAT + 0.001, z), () => k.lathe([[VALVES.bore, 0], [0, 0]]));
  }
  // Where the stems come out of the chest.
  const neck: P2[] = [[0.075, y + h], [0.075, y + h + 0.05], [0.05, y + h + 0.09], [0.0205, y + h + 0.09], [0.0205, y + h - wall], [0.03, y + h - wall], [0.03, y + h]];
  k.use(CAST).in(at(x, 0, 0), () => k.lathe([...neck, neck[0]!], { from: Math.PI, to: TAU, caps: true, cut: CUT }));
  for (const i of [1, 2]) k.use(CAST).in(at(x, 0, -i * apart), () => k.lathe([...neck, neck[0]!]));
  // The cylinder that lifts the bar.
  const z = back + 0.02;
  k.use(P.grey).rod([x, y + h - 0.01, z], [x, y + h + 0.17, z], 0.062, { ends: true });
  k.use(P.dark).rod([x, y + h + 0.165, z], [x, y + h + 0.185, z], 0.072, { ends: true });
  // The live steam's pipe.
  k.use(FORGED).rod([x, y, back - 0.05], [x, y, back - 0.14], PIPES.live + 0.02);
  flange(k, [x, y, back - 0.17], [0, 0, -1], PIPES.live + 0.012);
  k.use(P.jacket).pipe([[x, y, back - 0.26], [x, y, PIPES.back], [x, PIPES.taps[0]!.y, PIPES.back], [x, PIPES.taps[0]!.y, -2.5]], PIPES.live + 0.06, { bend: 0.36, ends: true });
}
/** The bar rides on its cylinder. `ends` leave room for the stems behind and for those that were cut away in front. */
export function bar(k: Kit) {
  const back = -2.45 * VALVES.apart - 0.18;
  k.use(TURNED).box([VALVES.x, 0, (back - 0.05 + 0.09) / 2], [0.1, 0.075, 0.14 - back]);
  k.use(GROUND).rod([VALVES.x, -0.2, back], [VALVES.x, 0, back], 0.02);
  nut(k, [VALVES.x, 0.0375, back], [0, 1, 0], 0.03, 0.01);
}
/** A valve with its stem, standing on its seat. Its collar waits over the bar. */
export function plug(k: Kit) {
  const top = BAR + 0.0375;
  k.use(GROUND).lathe([[0, SEAT - 0.03], [0.05, SEAT - 0.026], [VALVES.bore - 0.003, SEAT - 0.002], [VALVES.bore + 0.012, SEAT + 0.014], [VALVES.bore + 0.012, SEAT + 0.05], [0.045, SEAT + 0.075], [0.0185, SEAT + 0.1], [0.0185, top + 0.075], [0, top + 0.075]], { cuts: 48 });
  k.use(P.bolt).in(at(0, top, 0), () => k.lathe([[0.0185, 0.0004], [0.036, 0.0004], [0.036, 0.034], [0.032, 0.038], [0.0185, 0.038]], { cuts: 6 }));
}

/** Steel under a pipe along z whose middle lies at (x, y): a plate cut out to its round, on a foot. */
function cradle(k: Kit, x: number, y: number, r: number, zs: number[]) {
  const [w, floor] = [Math.sin(0.95) * r, FLOOR - y];
  for (const z of zs) k.use(P.grey).in(at(x, y, z), () => {
    k.plate([[-w, floor], [w, floor], ...arc([0, 0], r * 1.003, 0.95 - Math.PI / 2, -0.95 - Math.PI / 2, 14)], -0.012, 0.012);
    k.box([0, floor + 0.009, 0], [2 * w + 0.1, 0.018, 0.2]);
  });
}
/** Steam for the heaters leaves under the machine. What a part can't swallow goes past it through the valve beside it. */
function pipes(k: Kit) {
  const { back, live, taps } = PIPES;
  taps.forEach(({ x, r, y }, i) => {
    const under = -(ROOM.taps[i]! + ROOM.walls[i]!);
    k.use(CAST).rod([x, under + 0.03, 0], [x, under - 0.05, 0], r + 0.03);
    flange(k, [x, under - 0.09, 0], [0, -1, 0], r + 0.012);
    k.use(P.jacket).pipe([[x, under - 0.16 - r * 0.6, 0], [x, y, 0], [x, y, -2.5]], r + 0.05, { bend: r + 0.1, ends: true });
  });
  cradle(k, VALVES.x, taps[0]!.y, live + 0.06, [-2.2]);
  for (const { x, r, y } of taps) cradle(k, x, y, r + 0.05, [-0.85, -2.2]);
  const y = -0.86;
  const stops = [VALVES.x, taps[0]!.x, taps[1]!.x, 1.86];
  const radii = [0.07, 0.1, 0.13];
  radii.forEach((r, i) => {
    const [a, b] = [stops[i]!, stops[i + 1]!];
    const m = (a + b) / 2;
    const w = r * 1.9 + 0.08 + r * 0.75 + 0.03;
    k.use(P.jacket).pipe([[a, y, back], [m - w, y, back]], r + 0.04, { ends: true });
    k.pipe([[m + w, y, back], [b, y, back]], r + 0.04, { ends: true });
    control(k, [m, y, back], [1, 0, 0], r);
    if (i < 2) k.use(P.jacket).pipe([[b, y, back], [b, taps[i]!.y, back]], r + 0.04);
    else k.use(P.jacket).pipe([[b - 0.3, y, back], [b, y, back], [b, y, -0.7]], r + 0.04, { bend: 0.26 });
  });
}

export const steamTurbine: Machine = {
  still(k) {
    for (const row of ROWS) diaphragm(k, row);
    casing(k);
    exhaust(k);
    pedestal(k);
    chest(k);
    pipes(k);
    plinth(k, -0.4, FLOOR, -0.4, 7.6, SLAB, 4.3);
  },
  parts: {
    rotor,
    bar,
    plug,
    ...Object.fromEntries(ROWS.flatMap((row) => [[`blade${row.n}`, (k: Kit) => blade(k, row)], [`vane${row.n}`, (k: Kit) => vane(k, row)]])),
  },
};
