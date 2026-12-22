/**
 * The plot plan. The eleven units and their connections are those of FORL's `hydroprocessing_sulfur` flowsheet;
 * the equipment around them is what a hydrotreater and a Claus unit of this size are built from. Metres, y up,
 * +z toward the road that the page looks from.
 */
import { add, along, at, cross, len, mul, sub, unit, type Kit, type V3 } from "./kit";
import {
  drum, exchanger, flange, floodlight, gable, gallery, gate, control, ladder, manway, motor, nozzle, P, pole, pump, rail, round, saddles, sheet,
  shoe, stairs, studs, tank, vessel, type Yard,
} from "./parts";
import { INLET, OUTLET, running as blowing, SHAFT } from "./blower";
import { running } from "./compressor";
import { standing } from "./furnace";
import { COLD, coolingTower, RETURN } from "./tower";

const TAU = Math.PI * 2;

/* ---------- Where things stand ---------- */
export const STACK = { x: 32.5, z: -1.5, top: 30, r: 0.6 };
export const SOCK = { x: 40.5, z: -9, top: 11 };
/** Head pulley of the sulfur belt: its foot, and the way the belt throws. */
export const BELT = { x: 28.6, z: 15.2, turn: Math.PI };
/** The three fans over the rack: their centres, and the height of the blades. */
export const FANS = { x: [1.4, 6.2, 11], y: 10.3, z: -4.5 };
export const RACK = { from: -40, to: 25, back: -7.5, front: -1.5, levels: [5.2, 7.2], top: 9.1 };

/* ---------- The lines of the flowsheet ---------- */
interface Line {
  pts: V3[];
  r: number;
  paint?: keyof typeof P;
}
const B = -14;
const F = 6;
/** The face of the furnace's burner, the low-speed shaft of the air blower, and the flange that the blower's air leaves by. */
const BURNER = 0.9;
const K201: V3 = [-6.2, SHAFT, 7.4];
const blown = add(K201, OUTLET);
/** The nozzles of the pump that empties the sulfur pit. */
const PIT: { suction: V3; discharge: V3 } = { suction: [26.4, 0.533, 11.4], discharge: [26.7, 0.98, 11.21] };
/** Where the cold water main runs from the tower to the rack. The warm one runs back beside it. */
const MAIN = RETURN[0] - 1;
export const LINES = {
  feed: { r: 0.13, pts: [[-26.6, 0.86, B - 6], [-23.6, 0.86, B - 6], [-23.6, 0.86, B], [-20.9, 0.86, B]] },
  charge: { r: 0.11, pts: [[-20.4, 1.56, B - 0.31], [-20.4, 4.4, B - 0.31], [-14, 4.4, B - 0.31], [-14, 18, B - 0.31], [-14, 18, B], [-10.5, 18, B], [-10.5, 16.3, B]] },
  hds: { r: 0.15, pts: [[-10.5, 3.1, B], [-10.5, 2.2, B], [-7.6, 2.2, B], [-7.6, 16.6, B], [-4.5, 16.6, B], [-4.5, 14.9, B]] },
  hdn: { r: 0.15, pts: [[-4.5, 3.1, B], [-4.5, 2.2, B], [-2, 2.2, B], [-2, 12.3, B], [-2, 12.3, -4.5], [-0.9, 12.3, -4.5]] },
  cooled: { r: 0.14, pts: [[13.3, 11.7, -4.5], [14.3, 11.7, -4.5], [14.3, 7.9, -4.5], [14.3, 7.9, -8.9], [1, 7.9, -8.9], [1, 7.9, B], [1, 4.85, B]] },
  oil: { r: 0.12, pts: [[5, 2.2, B], [5, 0.75, B], [5, 0.75, -19.5], [-15.5, 0.75, -19.5], [-15.5, 0.75, -29.6]] },
  sour: { r: 0.12, pts: [[4.6, 4.85, B], [4.6, 6.6, B], [7.6, 6.6, B], [7.6, 5.6, B], [9.2, 5.6, B]] },
  treated: { r: 0.14, pts: [[10, 22.4, B], [10, 23.2, B], [11.9, 23.2, B], [11.9, 7.45, B], [11.9, 7.45, -6.4], [-39.6, 7.45, -6.4]] },
  rich: { r: 0.12, pts: [[10, 3.2, B], [10, 2.1, B], [12.6, 2.1, B], [12.6, 5.3, B], [14.6, 5.3, B], [14.6, 4.45, B]] },
  flash: { r: 0.1, pts: [[17.2, 4.45, B], [17.2, 7.45, B], [17.2, 7.45, -5.7], [-39.6, 7.45, -5.7]] },
  strip: { r: 0.12, pts: [[16.6, 1.75, B], [16.6, 0.8, B], [20.2, 0.8, B], [20.2, 13.6, B], [21.5, 13.6, B]] },
  water: { r: 0.12, pts: [[22.6, 3.1, B], [22.6, 2, B], [22.6, 0.7, B], [22.6, 0.7, -20], [22.6, 0.7, -29]] },
  acid: { r: 0.16, pts: [[22.6, 18.6, B], [22.6, 19.5, B], [24.4, 19.5, B], [24.4, 7.5, B], [24.4, 7.5, -3.2], [-2.6, 7.5, -3.2], [-2.6, 7.5, F], [-2.6, 2.5, F], [-1.1, 2.5, F]] },
  furnace: { r: 0.5, pts: [[-1.1, 2.5, F], [7, 2.5, F], [12.6, 2.5, F]] },
  claus: { r: 0.3, pts: [[12.6, 2.5, F], [13.7, 2.5, F], [13.7, 7.5, F], [16.2, 7.5, F], [16.2, 5, F], [16.2, 1.9, F], [18.4, 1.9, F], [18.4, 7.5, F], [20.6, 7.5, F], [20.6, 5, F], [20.6, 1.9, F], [22.8, 1.9, F], [22.8, 7.5, F], [25, 7.5, F], [25, 5, F], [25, 1.9, F]] },
  pit: { r: 0.09, pts: [[25, 1.9, F], [25, 1.2, F + 2.6], [25, PIT.suction[1], F + 2.6], [25, PIT.suction[1], 11.4], PIT.suction, PIT.discharge, [26.7, 1.5, PIT.discharge[2]], [29, 1.5, PIT.discharge[2]], [29, 0.55, PIT.discharge[2]], [33.5, 0.55, PIT.discharge[2]], [33.5, 0.55, 11.4], [43.1, 0.55, 11.4], [43.1, 3.9, 11.4], [50.5, 3.9, 11.4], [50.5, 3.9, 15.2], [50.5, 2.62, 15.2]] },
  tail: { r: 0.3, pts: [[25, 1.9, F], [27.2, 1.9, F], [27.2, 3.4, F], [27.2, 3.4, 2.4], [28.1, 3.4, 2.4]] },
  stack: { r: 0.4, pts: [[28.1, 3.4, 2.4], [31.2, 3.4, 2.4], [32.5, 3.4, 2.4], [32.5, 3.4, -1.5], [32.5, 29.5, -1.5]] },
  hydrogen: { r: 0.07, pts: [[-27.3, 0.86, 7.12], [-27.3, 0.86, 7.6], [-26.2, 0.86, 7.6], [-26.2, 5.9, 7.6], [-26.2, 5.9, -2.4], [-12.6, 5.9, -2.4], [-12.6, 5.9, -10.4], [-12.6, 17, -10.4], [-12.6, 17, B + 0.6], [-10.5, 17, B + 0.6], [-10.5, 17, B]] },
  steam: { r: 0.1, pts: [[8.8, 6.9, F], [8.8, 8.3, F], [8.8, 8.3, -2.2], [26, 8.3, -2.2], [26, 8.3, -10.6], [26, 2.4, -10.6], [24.7, 2.4, -10.6]] },
  air: { r: 0.2, pts: [[blown[0], 2.15, blown[2]], [blown[0], 5.9, blown[2]], [BURNER - 0.86, 5.9, blown[2]], [BURNER - 0.86, 5.9, F], [BURNER - 0.86, 4.6, F]] },
  /** Cooling water: cold from the tower's pumps to a header on the rack, and warm back from another. */
  cold: { r: 0.2, pts: [[COLD[0]![0], COLD[0]![1] + 0.1, COLD[0]![2]], [COLD[0]![0], 5.42, COLD[0]![2]], [MAIN, 5.42, COLD[0]![2]], [MAIN, 5.42, -6.6], [24.4, 5.42, -6.6]] },
  spare: { r: 0.2, pts: [[COLD[1]![0], COLD[1]![1] + 0.1, COLD[1]![2]], [COLD[1]![0], 5.3, COLD[1]![2]]] },
  coldWest: { r: 0.2, pts: [[MAIN, 5.42, -6.6], [-39.4, 5.42, -6.6]] },
  warm: { r: 0.2, pts: [[24.4, 5.42, -5.6], [RETURN[0], 5.42, -5.6], [RETURN[0], 5.42, RETURN[2] + 1.2], [RETURN[0], RETURN[1], RETURN[2] + 1.2], [RETURN[0], RETURN[1], RETURN[2] + 0.2]] },
  warmWest: { r: 0.2, pts: [[RETURN[0], 5.42, -5.6], [-39.4, 5.42, -5.6]] },
  /** Steam to the air's preheater, and the water that it turns into. */
  heating: { r: 0.06, pts: [[8.8, 8.3, 4], [-1.6, 8.3, 4], [-1.6, 8.3, blown[2]], [-1.6, 6.5, blown[2]]] },
  drain: { r: 0.045, paint: "steel", pts: [[-2.7, 5.35, blown[2]], [-2.7, 3.2, blown[2]], [-3, 3.2, blown[2]], [-3, 0.45, blown[2]], [-3, 0.45, -0.9], [-3, 5.3, -0.9], [-3, 5.3, -2.9], [24.4, 5.3, -2.9]] },
} satisfies Record<string, Line>;

export type Fate = "oil" | "gas" | "water" | "sulfur" | "stack";
const toWash = ["feed", "charge", "hds", "hdn", "bundle", "cooled", "separator"] as const;
/** Which lines a sulfur atom takes, by how it leaves. `bundle` and the like are the ways through the equipment. */
const THROUGH: Record<string, V3[]> = {
  bundle: [[-0.9, 12.3, -4.5], [13.3, 11.7, -4.5]],
  separator: [[1, 4.85, B], [2.5, 3.4, B]],
  toOil: [[2.5, 3.4, B], [5, 3.2, B], [5, 2.2, B]],
  toSour: [[2.5, 3.4, B], [4.6, 3.8, B], [4.6, 4.85, B]],
  washTop: [[9.2, 5.6, B], [10, 5.8, B], [10, 22.4, B]],
  washFoot: [[9.2, 5.6, B], [10, 5.4, B], [10, 3.2, B]],
  flashTop: [[14.6, 4.45, B], [16, 3.4, B], [17.2, 4.45, B]],
  flashFoot: [[14.6, 4.45, B], [15.6, 3, B], [16.6, 1.75, B]],
  stripFoot: [[21.5, 13.6, B], [22.6, 13.2, B], [22.6, 3.1, B]],
  stripTop: [[21.5, 13.6, B], [22.6, 14, B], [22.6, 18.6, B]],
};
export const ROUTES: Record<Fate, V3[]> = Object.fromEntries(
  Object.entries({
    oil: [...toWash.slice(0, 6), "separator", "toOil", "oil"],
    gas: [...toWash, "toSour", "sour", "washTop", "treated"],
    water: [...toWash, "toSour", "sour", "washFoot", "rich", "flashFoot", "strip", "stripFoot", "water"],
    sulfur: [...toWash, "toSour", "sour", "washFoot", "rich", "flashFoot", "strip", "stripTop", "acid", "furnace", "claus", "pit"],
    stack: [...toWash, "toSour", "sour", "washFoot", "rich", "flashFoot", "strip", "stripTop", "acid", "furnace", "claus", "tail", "stack"],
  }).map(([fate, names]) => [
    fate,
    names.flatMap((n) => (LINES as Record<string, Line>)[n]?.pts ?? THROUGH[n]!).filter((p, i, all) => !i || len(sub(p, all[i - 1]!)) > 1e-6),
  ]),
) as Record<Fate, V3[]>;
export const SUPPLIES: Record<"hydrogen" | "steam" | "air", V3[]> = { hydrogen: LINES.hydrogen.pts, steam: LINES.steam.pts, air: [blown, ...LINES.air.pts, [BURNER - 0.86, 2.5, F], [BURNER + 0.8, 2.5, F]] };

/* ---------- Pieces of this plant only ---------- */
/** The multi-level steel rack that carries every long line, with its cable trays. */
function rack(y: Yard) {
  const { k } = y;
  const bays: number[] = [];
  for (let x = RACK.from; x <= RACK.to + 0.1; x += 6.5) bays.push(x);
  const { back, front, levels, top } = RACK;
  for (const [i, x] of bays.entries()) {
    const high = x > -2.5 && x < 13.2 ? top : 8;
    for (const z of [back, front]) {
      k.use(P.concrete).box([x, 0.22, z], [0.75, 0.46, 0.75]);
      k.use(P.grey).box([x, 0.46, z], [0.48, 0.03, 0.48]);
      // Fireproofed to 3 m, bare section above.
      k.use(P.concrete).box([x, 1.75, z], [0.42, 2.6, 0.42]);
      k.use(P.grey).beam([x, 3, z], [x, high, z], 0.3, 0.3, [1, 0, 0]);
    }
    for (const h of high === top ? [...levels, top] : levels) k.use(P.grey).beam([x, h - 0.16, back], [x, h - 0.16, front], 0.32, 0.2);
    for (const s of [-1, 1]) {
      const z = s < 0 ? back : front;
      k.angle([x, levels[1]! - 1.1, z], [x, levels[1]! - 0.3, z - s * 0.8], 0.09);
    }
    if (i && i < bays.length) {
      const before = bays[i - 1]!;
      for (const z of [back, front]) for (const h of levels) k.use(P.grey).beam([before, h - 0.45, z], [x, h - 0.45, z], 0.26, 0.15);
      if (i % 3 === 1) for (const z of [back, front]) {
        k.use(P.galvanised).angle([before, 0.5, z], [x, levels[0]! - 0.5, z], 0.1);
        k.angle([x, 0.5, z], [before, levels[0]! - 0.5, z], 0.1);
      }
    }
  }
  // Cable trays on outriggers.
  for (const [z, h] of [[back - 0.55, 6.2], [back - 0.55, 6.65]] as const) {
    k.use(P.galvanised);
    for (const s of [-0.28, 0.28]) k.box([(RACK.from + RACK.to) / 2, h, z + s], [RACK.to - RACK.from, 0.1, 0.006]);
    for (let x = RACK.from; x < RACK.to; x += 0.9) k.box([x, h - 0.04, z], [0.04, 0.02, 0.56]);
    k.use(P.cable);
    for (let c = 0; c < 7; c++) k.pipe([[RACK.from, h - 0.005 + (c % 2) * 0.02, z - 0.21 + c * 0.07], [RACK.to, h - 0.005 + (c % 2) * 0.02, z - 0.21 + c * 0.07]], 0.022, { cuts: 5 });
  }
  for (const x of bays) k.use(P.grey).beam([x, 6.05, back], [x, 6.05, back - 0.95], 0.12, 0.08);
  // The lines that only pass through: utilities on the lower level, others above.
  const through: [number, number, number, keyof typeof P][] = [
    [levels[0]!, -7, 0.11, "jacket"], [levels[0]!, -6.6, 0.06, "steel"], [levels[0]!, -6.25, 0.16, "jacket"], [levels[0]!, -5.75, 0.085, "green"], [levels[0]!, -5.35, 0.055, "steel"],
    [levels[0]!, -4.9, 0.2, "jacket"], [levels[0]!, -4.3, 0.085, "red"], [levels[0]!, -3.9, 0.11, "steel"], [levels[0]!, -3.4, 0.14, "jacket"], [levels[1]!, -7.05, 0.17, "jacket"], [levels[1]!, -5.1, 0.08, "steel"],
    [levels[1]!, -4.7, 0.11, "jacket"], [levels[1]!, -4.15, 0.22, "jacket"],
  ];
  for (const [h, z, r, colour] of through) {
    k.use(P[colour]).pipe([[RACK.from + 0.4, h + 0.1 + r, z], [RACK.to - 0.4, h + 0.1 + r, z]], r);
    for (const x of bays.slice(1, -1)) shoe(k, [x, h + 0.1 + r, z], [1, 0, 0], r);
  }
  // Walkway along the front of the upper level, and light under the steel.
  k.use(P.grating).box([(RACK.from + RACK.to) / 2, 7.21, front + 0.6], [RACK.to - RACK.from, 0.035, 0.9]);
  rail(k, k.long([[RACK.from, 7.22, front + 1.03], [RACK.to, 7.22, front + 1.03]]));
  for (const x of bays) k.use(P.grey).beam([x, 7.1, front], [x, 7.1, front + 1.05], 0.14, 0.1);
  for (let i = 0; i < bays.length - 1; i++) {
    const x = (bays[i]! + bays[i + 1]!) / 2;
    k.use(P.lens).box([x, levels[0]! - 0.62, -4.5], [1.2, 0.05, 0.12]);
    k.use(P.dark).box([x, levels[0]! - 0.56, -4.5], [1.26, 0.07, 0.18]);
    y.lamps.push({ p: [x, levels[0]! - 0.72, -4.5], hue: "warm", power: 1.5 });
  }
}

/** The forced-draught air cooler on top of the rack: fan rings, plenums, finned bundles and their header boxes. */
function cooler(y: Yard) {
  const { k } = y;
  for (const x of FANS.x) {
    const c: V3 = [x, FANS.y, FANS.z];
    // The fan ring with its bell mouth.
    k.use(P.galvanised).in(at(...c), () => {
      k.lathe([[1.95, -0.32], [1.84, -0.24], [1.79, -0.1], [1.785, 0.22]], { cuts: 40 });
      k.lathe([[1.8, 0.22], [1.81, -0.1], [1.86, -0.25], [1.97, -0.33]].map(([r, h]) => [r!, h!] as [number, number]), { cuts: 40 });
      // Motor beam and the motor below the blades.
      k.use(P.grey).beam([-2.3, -0.72, 0.32], [2.3, -0.72, 0.32], 0.16, 0.1);
      k.beam([-2.3, -0.72, -0.32], [2.3, -0.72, -0.32], 0.16, 0.1);
      k.use(P.motor).in(at(0.95, -0.66, 0), () => k.lathe([[0, -0.3], [0.17, -0.3], [0.19, -0.24], [0.19, 0.16], [0, 0.16]], { cuts: 14 }));
    });
    // Plenum, from the ring up to the bundle.
    const w = 2.32;
    const d = 2.72;
    k.use(P.galvanised);
    const [low, high] = [FANS.y + 0.22, FANS.y + 1.02];
    for (const s of [-1, 1]) {
      k.face(s > 0 ? [[x - w, low, FANS.z + d], [x + w, low, FANS.z + d], [x + w, high, FANS.z + d], [x - w, high, FANS.z + d]] : [[x + w, low, FANS.z - d], [x - w, low, FANS.z - d], [x - w, high, FANS.z - d], [x + w, high, FANS.z - d]]);
      k.face(s > 0 ? [[x + w, low, FANS.z + d], [x + w, low, FANS.z - d], [x + w, high, FANS.z - d], [x + w, high, FANS.z + d]] : [[x - w, low, FANS.z - d], [x - w, low, FANS.z + d], [x - w, high, FANS.z + d], [x - w, high, FANS.z - d]]);
      for (let i = 0; i <= 4; i++) k.angle([x - w + (i / 4) * 2 * w, low, FANS.z + s * (d + 0.01)], [x - w + (i / 4) * 2 * w, high, FANS.z + s * (d + 0.01)], 0.05);
    }
    // Underside of the plenum, round the ring.
    const cuts = 32;
    for (let i = 0; i < cuts; i++) {
      const edge = (a: number): V3 => {
        const [c2, s2] = [Math.cos(a), Math.sin(a)];
        const q = Math.min(w / Math.max(1e-6, Math.abs(c2)), d / Math.max(1e-6, Math.abs(s2)));
        return [x + c2 * q, low, FANS.z + s2 * q];
      };
      const [a, b] = [(i / cuts) * TAU, ((i + 1) / cuts) * TAU];
      k.face([[x + Math.cos(a) * 1.79, low, FANS.z + Math.sin(a) * 1.79], edge(a), edge(b), [x + Math.cos(b) * 1.79, low, FANS.z + Math.sin(b) * 1.79]]);
    }
  }
  // Two rows of finned tubes, side frames and the header boxes with their plugs.
  const [x0, x1] = [FANS.x[0]! - 2.35, FANS.x[2]! + 2.35];
  k.use(P.aluminium);
  for (const [row, h] of [0, 1, 2].map((i) => [i, FANS.y + 1.2 + i * 0.1] as const)) {
    for (let z = FANS.z - 2.62 + (row % 2) * 0.05; z < FANS.z + 2.64; z += 0.105) k.rod([x0, h, z], [x1, h, z], 0.045, { cuts: 5 });
  }
  k.use(P.grey);
  for (const s of [-1, 1]) k.box([(x0 + x1) / 2, FANS.y + 1.3, FANS.z + s * 2.72], [x1 - x0, 0.56, 0.05]);
  for (const x of [x0 - 0.1, x1 + 0.1]) {
    k.use(P.steel).box([x, FANS.y + 1.3, FANS.z], [0.22, 0.46, 5.35]);
    if (k.detail > 0.4) {
      k.use(P.brass);
      const out = x < 5 ? -1 : 1;
      for (let z = FANS.z - 2.55; z < FANS.z + 2.6; z += 0.21) for (const h of [0, 1, 2]) k.box([x + out * 0.125, FANS.y + 1.2 + h * 0.1, z], [0.035, 0.035, 0.035]);
    }
  }
  nozzle(k, [-0.9, FANS.y + 1.5, -4.5], [0, 1, 0], 0.15, 0.3);
  // The deck round the bundles, on the rack's own columns.
  k.use(P.grating).box([6.2, FANS.y - 0.62, FANS.z + 3.35], [16, 0.035, 1.1]);
  k.use(P.grey).beam([-1.8, FANS.y - 0.78, FANS.z + 2.8], [14.2, FANS.y - 0.78, FANS.z + 2.8], 0.28, 0.16);
  k.beam([-1.8, FANS.y - 0.78, FANS.z - 2.8], [14.2, FANS.y - 0.78, FANS.z - 2.8], 0.28, 0.16);
  k.beam([-1.8, FANS.y - 0.78, FANS.z + 3.86], [14.2, FANS.y - 0.78, FANS.z + 3.86], 0.2, 0.1);
  for (const x of [-1.6, 3.8, 8.6, 14]) for (const s of [-1, 1]) k.beam([x, RACK.top - 0.05, FANS.z + s * 2.8], [x, FANS.y + 1.0, FANS.z + s * 2.8], 0.2, 0.2, [1, 0, 0]);
  rail(k, k.long([[-1.8, FANS.y - 0.6, FANS.z + 3.86], [14.2, FANS.y - 0.6, FANS.z + 3.86]]));
  for (const x of [0.2, 6.4, 12.4]) floodlight(y, [x, FANS.y + 0.45, FANS.z + 3.86], [0, 0, 1], "warm", 0.9);
}

/** Refractory-lined Claus furnace, its burner, the waste-heat boiler and the steam drum over it. */
function furnace(y: Yard) {
  const { k } = y;
  const h = 2.5;
  // The furnace that the page cuts open, whole. Its gun takes acid gas from the rack, and its windbox air from K-201.
  k.in(at(BURNER, h, F), () => standing(k));
  k.use(P.jacket).rod([-1.1, h, F], [BURNER - 1.6, h, F], 0.16, { to: 0.3 });
  k.use(P.steel).rod([BURNER - 0.86, 4.62, F], [BURNER - 0.86, 4.2, F], 0.2, { to: 0.26 });
  k.in([[0, 1, 0], [1, 0, 0], [0, 0, -1], [0, h, F]], () => {
    // Boiler.
    k.use(P.jacket).lathe([[1.46, 6.94], [1.46, 12]]);
    k.use(P.band);
    for (let s = 7.5; s < 12; s += 0.8) k.lathe([[1.46, s - 0.012], [1.472, s - 0.012], [1.472, s + 0.012], [1.46, s + 0.012]]);
    k.use(P.steel).lathe([[1.46, 11.96], [1.72, 11.96], [1.72, 12.1], [1.46, 12.1]]);
    k.use(P.heat).lathe([[1.46, 12.1], [1.44, 12.3], [1.18, 12.66], [0.64, 12.86], [0.32, 12.92]]);
  });
  k.in(at(BURNER + 2.925, h, F), () => saddles(k, 1.478, 6.417, h));
  k.in(at(9.5, h, F), () => saddles(k, 1.46, 4.8, h));
  // Sight ports, with the fire behind them.
  for (const [x, a] of [[1.6, 0.35], [3.4, 0.2], [5.1, 0.3]] as const) {
    const d: V3 = [0, Math.sin(a), Math.cos(a)];
    const p: V3 = [x, h + d[1] * 1.565, F + d[2] * 1.565];
    k.use(P.steel).rod(p, add(p, mul(d, 0.26)), 0.075);
    k.in(along(add(p, mul(d, 0.26)), d), () => k.lathe([[0.075, -0.05], [0.13, -0.05], [0.13, 0.03], [0.07, 0.03]], { cuts: 14 }));
    k.use(P.port).in(along(add(p, mul(d, 0.27)), d), () => k.lathe([[0.075, 0], [0, 0]], { cuts: 14 }));
    y.lamps.push({ p: add(p, mul(d, 0.5)), hue: "fire", power: 0.35 });
  }
  manway(k, [6.25, h, F + 1.57], [0, 0, 1], 0.3);
  // Steam drum on its risers and downcomers.
  const top = 5.75;
  drum(k, { x: 9.3, y: top, z: F, r: 0.62, long: 4.2, floor: top - 1.2, tops: [[-0.5, 0.1], [0.9, 0.06], [1.3, 0.06]], manway: true });
  k.use(P.jacket);
  for (const x of [7.7, 8.6, 10, 10.9]) k.pipe([[x, h + 1.4, F], [x, top - 0.55, F]], 0.11);
  for (const x of [7.5, 11.1]) k.pipe([[x, top - 0.3, F + 0.5], [x, top - 0.4, F + 1.68], [x, h - 1.75, F + 1.68], [x, h - 1.75, F + 0.3], [x, h - 1.4, F + 0.3]], 0.085);
  for (const x of [10.2, 10.6]) {
    // Safety valves: angle body, bonnet and spring, with a stub that vents up.
    k.use(P.steel).rod([x, top + 0.95, F], [x, top + 1.3, F], 0.07);
    k.use(P.green).in(at(x, top + 1.3, F), () => k.lathe([[0.1, 0], [0.12, 0.1], [0.08, 0.2], [0.08, 0.5], [0.05, 0.55], [0, 0.55]]));
    k.use(P.steel).pipe([[x, top + 1.38, F], [x, top + 1.38, F - 0.45], [x, top + 3.1, F - 0.45]], 0.075);
  }
  // Steel round the drum: a deck with its ladder.
  const deck = 4.35;
  k.use(P.grating).box([9.3, deck, F + 2.4], [6, 0.035, 1.05]);
  for (const x of [6.4, 9.3, 12.2]) {
    k.use(P.grey).beam([x, 0.2, F + 2.9], [x, deck + 0.1, F + 2.9], 0.2, 0.2, [1, 0, 0]);
    k.beam([x, deck - 0.12, F + 1.85], [x, deck - 0.12, F + 2.95], 0.18, 0.1);
    k.use(P.concrete).box([x, 0.12, F + 2.9], [0.5, 0.26, 0.5]);
  }
  for (const z of [F + 1.9, F + 2.9]) k.use(P.grey).beam([6.4, deck - 0.12, z], [12.2, deck - 0.12, z], 0.2, 0.1);
  rail(k, k.long([[6.35, deck, F + 1.9], [6.35, deck, F + 2.9], [12.25, deck, F + 2.9], [12.25, deck, F + 1.9]]));
  ladder(k, [6.3, 0.05, F + 2.4], deck, [-1, 0, 0], false);
  for (const x of [7.2, 11.4]) floodlight(y, [x, deck + 1.07, F + 2.9], [0, 0, 1]);
}

/** The three catalytic stages: converter above, sulfur condenser below, on one steel frame. */
function claus(y: Yard) {
  const { k } = y;
  const xs = [16.2, 20.6, 25];
  for (const [i, x] of xs.entries()) {
    drum(k, { x, y: 5.05, z: F, r: 1.22, long: 3.2, yaw: Math.PI / 2, floor: 3.55, manway: true });
    // Seal legs run molten sulfur from each condenser to the pit under a steam jacket.
    exchanger(k, x, 1.85, F, 0.62, 4.2, Math.PI / 2, 0.02);
    k.use(P.jacket).pipe([[x, 1.25, F + 1.6], [x, 0.62, F + 1.6], [x, 0.62, F + 2.7], [x, 0.4, F + 2.7]], 0.085);
    k.use(P.sulfur).in(at(x, 0.36, F + 2.7), () => k.lathe([[0.2, 0], [0.2, 0.05], [0.09, 0.07]], { cuts: 14 }));
    // Bed thermowells up the side of the converter.
    for (const h of [-0.5, 0, 0.5]) {
      const w = Math.sqrt(1.22 ** 2 - h * h);
      k.use(P.steel).rod([x + w, 5.05 + h, F + 0.7], [x + w + 0.34, 5.05 + h, F + 0.7], 0.025, { cuts: 6 });
      k.use(P.dark).box([x + w + 0.4, 5.05 + h, F + 0.7], [0.13, 0.13, 0.13]);
    }
    if (i < 2) gate(k, [x + 1.1, 7.5, F], [1, 0, 0], 0.2);
  }
  // Frame.
  const deck = 3.5;
  const posts = [14.4, 18.4, 22.8, 26.8];
  for (const x of posts) {
    for (const z of [F - 2.1, F + 2.1]) {
      k.use(P.concrete).box([x, 0.15, z], [0.6, 0.32, 0.6]);
      k.use(P.grey).beam([x, 0.3, z], [x, deck, z], 0.26, 0.26, [1, 0, 0]);
    }
    k.beam([x, deck - 0.2, F - 2.1], [x, deck - 0.2, F + 2.95], 0.32, 0.18);
  }
  for (const z of [F - 2.1, F + 2.1, F + 2.95]) k.use(P.grey).beam([posts[0]!, deck - 0.2, z], [posts[3]!, deck - 0.2, z], 0.3, 0.16);
  k.use(P.galvanised);
  for (const [a, b] of [[posts[0]!, posts[1]!], [posts[2]!, posts[3]!]] as const) {
    k.angle([a, 0.4, F - 2.1], [b, deck - 0.4, F - 2.1], 0.09);
    k.angle([b, 0.4, F - 2.1], [a, deck - 0.4, F - 2.1], 0.09);
  }
  k.use(P.grating).box([(posts[0]! + posts[3]!) / 2, deck, F + 2.5], [posts[3]! - posts[0]!, 0.035, 1.0]);
  k.box([(posts[0]! + posts[3]!) / 2, deck, F], [posts[3]! - posts[0]!, 0.035, 4]);
  rail(k, k.long([[posts[0]!, deck, F + 2.95], [posts[3]!, deck, F + 2.95], [posts[3]!, deck, F - 2.1]]));
  stairs(k, [posts[0]! - 3.6, 0.04, F + 3.45], [posts[0]! + 0.1, deck, F + 3.45], 0.8);
  k.use(P.grating).box([posts[0]! + 0.6, deck, F + 3.4], [1.1, 0.035, 0.95]);
  for (const x of [15.4, 18.4, 21.2, 25.6]) floodlight(y, [x, deck + 1.07, F + 2.95], [0, 0, 1]);
  y.lamps.push({ p: [18.4, deck - 0.5, F + 1], hue: "warm", power: 1.4 }, { p: [22.8, deck - 0.5, F + 1], hue: "warm", power: 1.4 });
}

/** Thermal oxidiser and the self-supporting steel stack with its helical strakes. */
function stack(y: Yard) {
  const { k } = y;
  const { x, z, top, r } = STACK;
  k.in([[0, 1, 0], [1, 0, 0], [0, 0, -1], [0, 3.4, 2.4]], () => {
    k.use(P.grey).lathe([[0, 27.6], [0.22, 27.6], [0.22, 28], [0.6, 28.05], [0.6, 28.4], [0.98, 28.45], ...[29, 29.8, 30.6].map((s): [number, number] => [0.98, s]), [0.95, 31.1], [0.5, 31.4]]);
    for (const s of [28.5, 29.5, 30.5]) k.use(P.band).lathe([[0.98, s - 0.05], [1.05, s - 0.05], [1.05, s + 0.05], [0.98, s + 0.05]]);
  });
  k.in(at(29.6, 3.4, 2.4), () => saddles(k, 0.98, 2.6, 3.4));
  const wall = (h: number) => r + 0.75 * Math.max(0, 1 - h / 9) ** 1.6;
  const rings: [number, number][] = [];
  for (let h = 0.5; h <= top + 0.001; h += 0.9) rings.push([wall(h), Math.min(h, top)]);
  k.in(at(x, 0, z), () => {
    k.use(P.concrete).lathe([[2.4, -0.02], [2.4, 0.34], [0, 0.34]], { cuts: 8 });
    k.use(P.steel).lathe([[wall(0) + 0.28, 0.34], [wall(0) + 0.28, 0.42], [wall(0), 0.42], [wall(0.5), 0.5]]);
    studs(k, [0, 0.42, 0], [0, 1, 0], wall(0) + 0.16, 28, 0.035, 0.12);
    k.use(P.cream).lathe([...rings, [r, top], [r - 0.05, top], [r - 0.05, top - 1.5]]);
    // Two red bands under the tip, and the ring flanges between the shop-built cans.
    k.use(P.red);
    for (const h of [top - 1.9, top - 5.5]) k.lathe([[r + 0.02, h - 0.9], [r + 0.022, h], [r + 0.02, h + 0.9]]);
    k.use(P.steel);
    for (const h of [11.6, 20]) k.lathe([[r, h - 0.05], [r + 0.13, h - 0.05], [r + 0.13, h + 0.05], [r, h + 0.05]]);
    // Three strakes, a tenth of the diameter proud, pitched five diameters: they break up vortex shedding.
    for (let s = 0; s < 3; s++) {
      const line: V3[] = [];
      for (let h = top * 0.66; h <= top - 0.3; h += 0.35) line.push(add(mul(round((s / 3) * TAU + (h / (r * 10)) * TAU), r + 0.06), [0, h, 0]));
      const n = line.length;
      k.use(P.cream);
      for (let i = 0; i < n - 1; i++) {
        const [a, b] = [line[i]!, line[i + 1]!];
        const out = (p: V3, q: number): V3 => [p[0] * (1 + q / (r + 0.06)), p[1], p[2] * (1 + q / (r + 0.06))];
        k.face([out(a, -0.08), out(b, -0.08), out(b, 0.07), out(a, 0.07)]);
        k.face([out(a, 0.07), out(b, 0.07), out(b, -0.08), out(a, -0.08)]);
      }
    }
  });
  gallery(y, x, z, 20.4, r + 0.05, r + 1.05, 0, TAU, 1.1, [1.9, 4.2]);
  gallery(y, x, z, 12, r + 0.05, r + 1.05, 0, TAU, 1.5, [2.4]);
  ladder(k, [x + Math.cos(1.5) * (r + 0.14), 0.4, z + Math.sin(1.5) * (r + 0.14)], 12, round(1.5));
  ladder(k, [x + Math.cos(1.1) * (r + 0.1), 12, z + Math.sin(1.1) * (r + 0.1)], 20.4, round(1.1));
  // Aviation lights: red, on arms at the tip and half-way.
  for (const h of [top - 0.2, 21.6]) {
    for (const a of [0.6, 0.6 + Math.PI]) {
      const d = round(a);
      const p: V3 = [x + d[0] * (r + 0.42), h, z + d[2] * (r + 0.42)];
      k.use(P.galvanised).rod([x + d[0] * r, h - 0.05, z + d[2] * r], add(p, [0, -0.05, 0]), 0.025, { cuts: 5 });
      k.use(P.warn).in(at(...p), () => k.lathe([[0.075, 0], [0.09, 0.06], [0.08, 0.17], [0, 0.22]], { cuts: 12 }));
      y.lamps.push({ p: add(p, mul(d, 0.2)), hue: "red", power: 0.25 });
    }
  }
}

/** Compressor K-101 under its open shelter, as the yard sees it; the page also opens it up. */
function compressorHouse(y: Yard) {
  const { k } = y;
  const [cx, cz] = [-28.5, 6];
  k.use(P.concrete).box([cx, 0.14, cz], [11, 0.3, 8]);
  for (const x of [cx - 5, cx, cx + 5]) for (const z of [cz - 3.5, cz + 3.5]) k.use(P.grey).beam([x, 0.3, z], [x, 6.2, z], 0.28, 0.28, [1, 0, 0]);
  for (const x of [cx - 5, cx, cx + 5]) {
    k.beam([x, 6.2, cz - 3.9], [x, 7.2, cz], 0.3, 0.16);
    k.beam([x, 7.2, cz], [x, 6.2, cz + 3.9], 0.3, 0.16);
  }
  gable(k, cx - 5.6, cx + 5.6, cz, 4.1, 6.46, 7.51);
  // Bridge crane.
  k.use(P.rail).beam([cx - 4.6, 5.5, cz - 3.3], [cx - 4.6, 5.5, cz + 3.3], 0.42, 0.2);
  k.use(P.grey).beam([cx - 5, 5.2, cz - 3.4], [cx + 5, 5.2, cz - 3.4], 0.3, 0.16);
  k.beam([cx - 5, 5.2, cz + 3.4], [cx + 5, 5.2, cz + 3.4], 0.3, 0.16);
  k.in(at(cx, 1.58, cz + 0.6), () => running(k));
  // The two discharge bottles meet in one header, and the plant's hydrogen line leaves from it.
  k.use(P.jacket).pipe([[cx - 1.2, 0.86, cz + 0.8], [cx - 1.2, 0.86, cz + 1.6], [cx + 1.2, 0.86, cz + 1.6]], 0.06);
  for (const x of [cx - 2.6, cx + 2.6]) {
    k.use(P.cool).box([x, 6.1, cz + 0.6], [1.3, 0.05, 0.16]);
    y.lamps.push({ p: [x, 5.95, cz + 0.6], hue: "cool", power: 3.2 });
  }
}

/**
 * Hydrogen storage: twelve seamless steel tubes, 22 inches across, spun hot to a neck at each end and hung by their
 * collars between two bulkheads in a forty-foot frame. Each has its own valve and pigtail to the manifold.
 */
function hydrogen(y: Yard) {
  const { k } = y;
  const [r, pitch, first, low] = [0.279, 0.6, -0.9, 0.62];
  const head = Array.from({ length: 6 }, (_, i): [number, number] => {
    const a = 0.33 + ((Math.PI / 2 - 0.33) * i) / 5;
    return [Math.sin(a) * r, 5 + Math.cos(a) * r];
  });
  const end: [number, number][] = [[0, 5.52], [0.05, 5.52], [0.05, 5.42], [0.09, 5.42], ...head];
  const profile = [...end.map(([a, b]): [number, number] => [a, -b]), ...[...end].reverse()];
  k.in(at(-41, 0, 3), () => {
    k.use(P.concrete).box([0, 0.1, 0], [13, 0.22, 3.4]);
    for (let i = 0; i < 4; i++) for (let j = 0; j < 3; j++) {
      const [h, z] = [low + j * pitch, first + i * pitch];
      k.use(P.white).in([[0, 1, 0], [1, 0, 0], [0, 0, -1], [0, h, z]], () => k.lathe(profile, { cuts: 24 }));
      // Threaded collars either side of each bulkhead.
      for (const s of [-1, 1]) k.use(P.steel).in(along([s * 5.36, h, z], [s, 0, 0]), () => k.lathe([[0.09, -0.05], [0.15, -0.05], [0.15, 0.05], [0.05, 0.05]], { cuts: 12 }));
      // Angle valve with its handwheel, and a pigtail with a loop in it, so that no tube pulls on the header.
      k.use(P.brass).box([5.57, h, z], [0.1, 0.075, 0.075]);
      k.rod([5.57, h + 0.03, z], [5.57, h + 0.12, z], 0.014, { cuts: 6 });
      k.use(P.red).hoop([5.57, h + 0.125, z], 0.052, 0.009, { cuts: 12, round: 4 });
      k.use(P.bright).pipe([[5.61, h, z], [5.76, h, z], [5.76, h - 0.17, z], [5.76, h - 0.17, z + 0.17], [5.76, h, z + 0.17], [5.9, h, z + 0.17]], 0.011, { bend: 0.06, cuts: 5 });
      // The burst disc at the far end lets go upward.
      k.use(P.brass).box([-5.56, h, z], [0.08, 0.06, 0.06]);
      k.use(P.steel).pipe([[-5.58, h, z], [-5.72, h, z], [-5.72, 2.2, z]], 0.016, { bend: 0.05, cuts: 5 });
    }
    // Vertical headers, the manifold they stand on, and its gauge.
    for (let i = 0; i < 4; i++) {
      const z = first + i * pitch + 0.17;
      k.use(P.steel).rod([5.9, 0.42, z], [5.9, low + 2 * pitch + 0.12, z], 0.024, { cuts: 8, ends: true });
    }
    k.rod([5.9, 0.42, first], [5.9, 0.42, 1.3], 0.038, { cuts: 10, ends: true });
    k.rod([-5.72, 2.2, first - 0.1], [-5.72, 2.2, 1], 0.04, { cuts: 10, ends: true });
    k.rod([-5.72, 2.2, 0], [-5.72, 4.6, 0], 0.04, { cuts: 10 });
    k.rod([5.9, 0.42, 1.24], [5.9, 0.86, 1.24], 0.012, { cuts: 6 });
    k.use(P.white).in(along([5.9, 0.92, 1.24], [1, 0, 0]), () => k.lathe([[0.066, -0.025], [0.07, 0.015], [0, 0.017]], { cuts: 18 }));
    // Bulkheads, and the frame that carries them: corner posts and castings, rails, and braces in the end bays.
    k.use(P.motor);
    for (const x of [-5.36, 5.36]) {
      k.box([x, 1.22, 0], [0.028, 1.86, 2.4]);
      for (const z of [-0.6, 0, 0.6]) k.box([x - Math.sign(x) * 0.07, 1.22, z], [0.11, 1.86, 0.02]);
    }
    for (const z of [-1.16, 1.16]) {
      for (const x of [-6, -5.36, 5.36, 6]) k.beam([x, 0.21, z], [x, 2.32, z], 0.12, 0.12, [1, 0, 0]);
      for (const h of [0.29, 2.26]) k.beam([-6, h, z], [6, h, z], 0.16, 0.08);
      for (const x of [-3.2, -1.05, 1.05, 3.2]) k.beam([x, 0.3, z], [x, 2.2, z], 0.08, 0.06, [1, 0, 0]);
      for (const s of [-1, 1]) k.angle([s * 5.3, 0.36, z], [s * 3.25, 2.2, z], 0.06);
      k.use(P.steel);
      for (const x of [-6, 6]) for (const h of [0.27, 2.3]) k.box([x, h, z], [0.18, 0.12, 0.165]);
      k.use(P.motor);
    }
    for (const x of [-6, 6]) for (const h of [0.29, 2.26]) k.beam([x, h, -1.16], [x, h, 1.16], 0.14, 0.08);
    for (const x of [-3.2, 0, 3.2]) k.beam([x, 0.29, -1.16], [x, 0.29, 1.16], 0.12, 0.08);
    // To the compressor through a block valve: up, across, and down into both suction bottles.
    k.use(P.steel).pipe([[5.9, 0.42, 1.2], [5.9, 0.42, 1.75], [8.6, 0.42, 1.75], [8.6, 3.5, 1.75], [8.6, 3.5, 3.44], [13.7, 3.5, 3.44], [13.7, 3.5, 3.76], [13.7, 2.66, 3.76]], 0.05);
    k.rod([11.3, 3.5, 3.44], [11.3, 2.66, 3.44], 0.05);
    gate(k, [7.2, 0.42, 1.75], [1, 0, 0], 0.05);
  });
}

/** Air blower K-201, the machine that the page opens up, with its inlet filter and silencer. */
function blower(y: Yard) {
  const { k } = y;
  k.in(at(...K201), () => blowing(k));
  const [ix, iy, iz] = add(K201, INLET);
  const [ox, oh, oz] = blown;
  // Discharge: the casing's flange opens out to the pipe's size through a cone, then a check valve.
  k.use(P.steel).rod([ox, oh + 0.115, oz], [ox, 2.03, oz], 0.128, { to: 0.2 });
  k.use(P.pump).in(at(ox, 2.75, oz), () => k.lathe([[0.2, -0.28], [0.27, -0.22], [0.29, 0], [0.27, 0.22], [0.2, 0.28]]));
  // Inlet: elbow, absorptive silencer, and the filter house on its legs with a hood over every row of cells.
  const up = ix + 0.75;
  const house = 4.42;
  k.use(P.galvanised).pipe([[ix, iy, iz], [up, iy, iz], [up, 1.9, iz]], 0.136, { bend: 0.24 });
  k.in(at(up, 1.9, iz), () => {
    k.lathe([[0.136, 0], [0.33, 0.2], [0.33, 1.35], [0.22, 1.5], [0.22, 1.7], [0.6, 1.95]]);
    k.use(P.band);
    for (const h of [0.24, 0.78, 1.31]) k.lathe([[0.33, h - 0.02], [0.345, h - 0.02], [0.345, h + 0.02], [0.33, h + 0.02]]);
  });
  k.use(P.galvanised).box([up, house, iz], [1.25, 1.12, 1.25]);
  k.box([up, house + 0.6, iz], [1.45, 0.05, 1.45]);
  for (let side = 0; side < 4; side++) k.in(at(up, house, iz, (side * Math.PI) / 2), () => {
    for (let i = 0; i < 4; i++) {
      const h = -0.32 + i * 0.25;
      k.use(P.dark).box([0, h - 0.05, 0.628], [1.1, 0.12, 0.012]);
      k.use(P.galvanised).face([[-0.57, h - 0.05, 0.8], [0.57, h - 0.05, 0.8], [0.57, h + 0.06, 0.63], [-0.57, h + 0.06, 0.63]]);
    }
  });
  k.use(P.grey);
  for (const dx of [-0.58, 0.58]) for (const dz of [-0.58, 0.58]) {
    k.beam([up + dx, 0.1, iz + dz], [up + dx, house - 0.55, iz + dz], 0.09, 0.09, [1, 0, 0]);
    k.box([up + dx, 0.05, iz + dz], [0.24, 0.1, 0.24]);
  }
  for (const s of [-0.58, 0.58]) k.angle([up - 0.58, 0.4, iz + s], [up + 0.58, 3.6, iz + s], 0.05);
  // The preheater: steam from the boiler's drum round the tubes that the air goes through, on its own two frames.
  k.in([[0, 1, 0], [1, 0, 0], [0, 0, -1], [-2.1, 5.9, oz]], () => {
    k.use(P.steel).lathe([[0.2, -1.42], [0.2, -1.36], [0.43, -1.06], [0.56, -1.06], [0.56, -0.98], [0.46, -0.98]]);
    k.lathe([[0.46, 0.98], [0.56, 0.98], [0.56, 1.06], [0.43, 1.06], [0.2, 1.36], [0.2, 1.42]]);
    k.use(P.jacket).lathe([[0.46, -0.98], [0.46, 0], [0.46, 0.98]]);
    k.use(P.band);
    for (const at1 of [-0.55, 0, 0.55]) k.lathe([[0.46, at1 - 0.02], [0.474, at1 - 0.02], [0.474, at1 + 0.02], [0.46, at1 + 0.02]]);
  });
  k.in(at(-2.1, 5.9, oz), () => saddles(k, 0.46, 1.7, 0.72));
  flange(k, [-1.6, 6.44, oz], [0, 1, 0], 0.06);
  flange(k, [-2.7, 5.38, oz], [0, 1, 0], 0.045);
  for (const x of [-2.72, -1.48]) {
    for (const s of [-0.42, 0.42]) {
      k.use(P.grey).beam([x, 0.1, oz + s], [x, 5.14, oz + s], 0.15, 0.15, [1, 0, 0]);
      k.use(P.concrete).box([x, 0.12, oz + s], [0.4, 0.26, 0.4]);
    }
    k.use(P.grey).beam([x, 5.08, oz - 0.55], [x, 5.08, oz + 0.55], 0.18, 0.12);
    k.use(P.galvanised).angle([x, 0.5, oz - 0.42], [x, 4.8, oz + 0.42], 0.07);
  }
  for (const s of [-0.42, 0.42]) k.use(P.grey).beam([-2.72, 5.08, oz + s], [-1.48, 5.08, oz + s], 0.16, 0.1);
}

/**
 * The drop former: molten sulfur is pressed through the holes of a turning drum onto a steel belt that is sprayed with
 * water from below, sets there as pastilles, and falls off the far end onto the conveyor.
 */
function former(k: Kit) {
  const [half, high, drum1] = [1.55, 1.95, 0.3];
  // The belt round its two drums, and the frame between its strands.
  const belt: V3[] = [];
  for (const [x, from] of [[half, Math.PI / 2], [-half, -Math.PI / 2]] as const) for (let i = 0; i <= 9; i++) {
    const a = from - (Math.PI * i) / 9;
    belt.push([x + Math.cos(a) * drum1, high - drum1 + Math.sin(a) * drum1, 0]);
  }
  k.use(P.bright);
  for (let i = 0; i < belt.length; i++) {
    const [a, b] = [belt[i]!, belt[(i + 1) % belt.length]!];
    const n = Math.max(1, Math.round(len(sub(b, a)) / 1.2));
    for (let j = 0; j < n; j++) {
      const [p, q] = [add(a, mul(sub(b, a), j / n)), add(a, mul(sub(b, a), (j + 1) / n))];
      k.face([[p[0], p[1], 0.5], [p[0], p[1], -0.5], [q[0], q[1], -0.5], [q[0], q[1], 0.5]]);
    }
  }
  for (const x of [-half, half]) {
    k.use(P.steel).rod([x, high - drum1, -0.52], [x, high - drum1, 0.52], drum1 - 0.01, { cuts: 24, ends: true });
    for (const z of [-0.62, 0.62]) k.use(P.grey).box([x, high - drum1, z], [0.22, 0.2, 0.1]);
  }
  for (const z of [-0.62, 0.62]) {
    k.beam([-half - 0.1, high - drum1 - 0.16, z], [half + 0.1, high - drum1 - 0.16, z], 0.16, 0.08);
    for (const x of [-half + 0.1, 0, half - 0.1]) k.beam([x, 0.22, z], [x, high - drum1 - 0.2, z], 0.1, 0.1, [1, 0, 0]);
  }
  // Pastilles on the upper strand, seven millimetres across: from here their rows read as one yellow layer.
  k.use(P.sulfur).box([-0.25, high + 0.004, 0], [2 * half - 0.6, 0.006, 0.9]);
  // The former itself, its drive, and the water pan with its drain.
  k.use(P.bright).rod([half - 0.15, high + 0.15, -0.5], [half - 0.15, high + 0.15, 0.5], 0.135, { cuts: 24, ends: true });
  k.use(P.jacket).box([half - 0.15, high + 0.42, 0], [0.34, 0.26, 1.12]);
  k.in([[0, 0, 1], [0, 1, 0], [-1, 0, 0], [half - 0.15, high + 0.15, 0.95]], () => motor(k, 0.1, 0.24));
  k.use(P.galvanised).box([-0.1, high - 0.42, 0], [2 * half - 0.8, 0.1, 1.05]);
  k.pipe([[-0.1, high - 0.5, -0.4], [-0.1, 0.5, -0.4], [-0.1, 0.5, -1.4]], 0.05, { cuts: 8 });
}

/** The product shed, and the inclined belt to the heap. The belt's top is where the physics says it is. */
function sulfur(y: Yard) {
  const { k } = y;
  // Covered pit beside the condensers.
  k.use(P.concrete).box([20.6, 0.2, F + 3.95], [12.4, 0.42, 2.6]);
  for (const x of [16.2, 18.4, 20.6, 22.8, 25]) {
    k.use(P.grey).in(at(x, 0.41, F + 4.4), () => k.lathe([[0.36, 0], [0.36, 0.06], [0.3, 0.08], [0, 0.08]], { cuts: 18 }));
  }
  k.use(P.jacket).pipe([[24.2, 0.4, F + 4.8], [24.2, 2.4, F + 4.8], [24.2, 2.4, F + 4.4], [24.2, 6.8, F + 4.4]], 0.12);
  pump(k, 27.2, 11.4, Math.PI, 0.62);
  // Forming shed.
  const s: V3 = [47.5, 0, 14.5];
  k.use(P.concrete).box([s[0], 0.1, s[2]], [7.4, 0.24, 6.4]);
  for (const dx of [-3.4, 0, 3.4]) for (const dz of [-2.9, 2.9]) k.use(P.grey).beam([s[0] + dx, 0.2, s[2] + dz], [s[0] + dx, 5, s[2] + dz], 0.24, 0.24, [1, 0, 0]);
  for (const dx of [-3.4, 0, 3.4]) for (const e of [-1, 1]) k.beam([s[0] + dx, 5, s[2] + e * 3.1], [s[0] + dx, 5.95, s[2]], 0.24, 0.12);
  gable(k, s[0] - 3.8, s[0] + 3.8, s[2], 3.3, 5.26, 6.26);
  k.use(P.white);
  sheet(k, [s[0] - 3.5, 1.9, s[2] - 3], [7, 0, 0], [0, 3.1, 0]);
  k.in(at(49.1, 0, BELT.z), () => former(k));
  y.lamps.push({ p: [s[0], 4.6, s[2]], hue: "cool", power: 4 });
}
/** The conveyor in its own frame: x along the throw, the head pulley's axle over the origin. Also the close-up's. */
export function conveyor(k: Kit, from: number, head = 5.6, slope = 0.244_346_095, pulley = 0.25) {
  const d: V3 = [Math.cos(slope), Math.sin(slope), 0];
  const n: V3 = [-Math.sin(slope), Math.cos(slope), 0];
  const spot = (s: number, off: number, z = 0): V3 => add(add([0, head, 0], add(mul(d, -s), mul(n, off))), [0, 0, z]);
  const fine = k.detail >= 0.8;
  const turns = fine ? 20 : 9;
  // A pair of Pratt trusses. The head pulley hangs out beyond the first panel, whose raking end post closes them.
  const panel = 1.1;
  const joints = Math.floor((from - 0.7) / panel);
  for (const z of [-0.52, 0.52]) {
    k.use(P.grey).beam(spot(-0.12, -0.22, z), spot(from, -0.22, z), 0.16, 0.08);
    k.beam(spot(0.7 + panel - 0.06, -0.86, z), spot(from, -0.86, z), 0.1, 0.07);
    k.use(P.galvanised);
    for (let i = 0; i < joints; i++) {
      const s = 0.7 + i * panel;
      if (i) k.angle(spot(s, -0.3, z), spot(s, -0.81, z), 0.05);
      k.angle(i ? spot(s, -0.81, z) : spot(s, -0.3, z), i ? spot(s + panel, -0.3, z) : spot(s + panel, -0.81, z), i ? 0.05 : 0.07);
      // Gusset plates where the members meet the lower chord.
      if (fine && i) k.in([d, n, [0, 0, 1], spot(s, -0.79, z - Math.sign(z) * 0.012)], () => k.plate([[-0.1, -0.05], [0.16, -0.05], [0.16, 0.03], [0.05, 0.1], [-0.1, 0.1]], -0.004, 0.004));
    }
  }
  // Between the lower chords, struts and a zigzag of braces against the wind.
  for (let i = 1; i <= joints; i++) {
    const s = 0.7 + i * panel;
    k.use(P.galvanised).angle(spot(s, -0.86, -0.5), spot(s, -0.86, 0.5), 0.05);
    if (i < joints) k.angle(spot(s, -0.88, i % 2 ? -0.5 : 0.5), spot(s + panel, -0.88, i % 2 ? 0.5 : -0.5), 0.045);
  }
  for (let s = 0.8; s < from - 0.4; s += 1.1) {
    // An idler: a bar across the stringers, four posts, and three rolls, the outer two at 35 degrees.
    k.use(P.galvanised).angle(spot(s, -0.125, -0.56), spot(s, -0.125, 0.56), 0.06);
    for (const z of [-1, 1]) {
      k.beam(spot(s, -0.12, z * 0.475), spot(s, 0.335, z * 0.475), 0.05, 0.012, [0, 0, 1]);
      k.beam(spot(s, -0.12, z * 0.163), spot(s, 0.175, z * 0.163), 0.05, 0.012, [0, 0, 1]);
      k.use(P.bright).rod(spot(s, 0.182, z * 0.165), spot(s, 0.182 + 0.217, z * 0.475), 0.011, { cuts: 8 });
      k.use(P.steel).rod(spot(s, 0.196, z * 0.185), spot(s, 0.196 + 0.182, z * 0.445), 0.054, { cuts: turns, ends: true });
      k.use(P.galvanised);
    }
    k.use(P.steel).rod(spot(s, 0.194, -0.145), spot(s, 0.194, 0.145), 0.054, { cuts: turns, ends: true });
    if (Math.round(s / 1.1) % 3 === 0) {
      k.rod(spot(s, -0.306, -0.46), spot(s, -0.306, 0.46), 0.054, { cuts: turns, ends: true });
      for (const z of [-1, 1]) k.use(P.galvanised).beam(spot(s, -0.2, z * 0.475), spot(s, -0.34, z * 0.475), 0.05, 0.01, [0, 0, 1]);
    }
  }
  // Trestles.
  for (let s = 2.6; s < from; s += 5.2) {
    const top = spot(s, -0.92);
    if (top[1] < 0.8) continue;
    for (const z of [-1, 1]) {
      k.use(P.grey).beam([top[0], top[1], z * 0.52], [top[0], 0.15, z * 1.05], 0.16, 0.12, [1, 0, 0]);
      k.use(P.concrete).box([top[0], 0.08, z * 1.05], [0.55, 0.2, 0.55]);
    }
    k.use(P.galvanised).angle([top[0], top[1] * 0.45, -0.8], [top[0], top[1] * 0.45, 0.8], 0.07);
    k.angle([top[0], top[1] * 0.45, -0.8], [top[0], top[1] * 0.92, 0.55], 0.06);
  }
  // Head pulley bearings, drive and chute hood; tail bearings.
  k.use(P.grey);
  for (const z of [-0.56, 0.56]) k.box(spot(0, -0.02, z), [0.34, 0.24, 0.12]);
  k.in([[0, 0, 1], [0, 1, 0], [-1, 0, 0], spot(0, 0, 1.05)], () => motor(k, 0.17, 0.36));
  // The drive's gearbox on the pulley's shaft, and the bracket that carries both of them out from the stringer.
  k.in([[1, 0, 0], [0, 1, 0], [0, 0, 1], spot(0, 0, 0.74)], () => {
    k.use(P.motor).plate([[-0.17, -0.18], [0.17, -0.18], [0.17, 0.08], [0.08, 0.18], [-0.08, 0.18], [-0.17, 0.08]], -0.12, 0.12);
    k.use(P.steel).box([0, -0.2, 0.26], [0.42, 0.024, 0.8]);
    for (const x of [-0.16, 0.16]) k.use(P.grey).in([[0, 0, 1], [0, 1, 0], [-1, 0, 0], [x, -0.212, -0.14]], () => k.plate([[0, 0], [0.78, 0], [0.78, -0.03], [0.02, -0.2], [0, -0.2]].reverse() as [number, number][], -0.006, 0.006));
    if (fine) for (const x of [-0.13, 0.13]) for (const y of [-0.14, 0.06]) k.use(P.bolt).in(along([x, y, 0.12], [0, 0, 1]), () => k.lathe([[0.013, 0], [0.013, 0.01], [0, 0.011]], { cuts: 6 }));
  });
  // A scraper of rubber held up against the belt as it leaves the pulley.
  if (fine) {
    const [c, q] = [spot(0.02, -0.36, 0), Math.atan2(d[1], d[0])];
    k.use(P.steel).rod(add(c, [0, 0, -0.6]), add(c, [0, 0, 0.6]), 0.024, { cuts: 16, ends: true });
    k.use(P.rubber).in([[Math.cos(q - 0.5), Math.sin(q - 0.5), 0], [-Math.sin(q - 0.5), Math.cos(q - 0.5), 0], [0, 0, 1], c], () => k.box([0.012, 0.062, 0], [0.014, 0.086, 0.88]));
    for (const z of [-0.6, 0.6]) k.use(P.galvanised).beam(add(c, [0, 0, z]), spot(0.02, -0.16, z), 0.05, 0.012, [0, 0, 1]);
  }
  // Walkway on one side.
  k.use(P.grating);
  const [a, b] = [spot(0.4, -0.2, -1), spot(from, -0.2, -1)];
  k.in([d, n, [0, 0, 1], mul(add(a, b), 0.5)], () => k.box([0, 0, 0], [len(sub(a, b)), 0.03, 0.72]));
  const posts = Math.round((from - 0.4) / 1.7);
  rail(k, Array.from({ length: posts + 1 }, (_, i) => spot(0.4 + ((from - 0.4) * i) / posts, -0.18, -1.34)));
  return { pulley };
}

/** A windsock mast: the cloth itself hangs from the physics. */
function mast(y: Yard) {
  const { k } = y;
  const { x, z, top } = SOCK;
  k.use(P.concrete).box([x, 0.12, z], [0.8, 0.26, 0.8]);
  k.use(P.white).rod([x, 0.2, z], [x, top + 0.45, z], 0.06, { to: 0.045, cuts: 10, ends: true });
  k.use(P.steel).hoop([x, top, z], 0.075, 0.02, { round: 5, cuts: 12 });
}

/** Everything that has no unit number: hydrants, monitors, bollards, light poles, kerbs and signs. */
function streets(y: Yard) {
  const { k } = y;
  for (const [x, z, a] of [[-14, 14.5, -1.57], [1.5, 15.5, -1.57], [13.2, 16.6, -1.57], [37.5, 5.5, 3.1], [-34, 13, -1.4], [-17, -21, 0.4], [30, -19, 2.4], [12.6, -24, 1.57], [-3, -25, 1.57]] as const) pole(y, x, z, 9.5, a, 7);
  // Fire hydrants with their monitors.
  for (const [x, z] of [[-5, 12.4], [29.5, 9.7], [-19, 11.4]] as const) {
    k.use(P.red).in(at(x, 0, z), () => {
      k.lathe([[0.2, 0], [0.2, 0.05], [0.12, 0.08], [0.12, 0.75], [0.17, 0.77], [0.17, 0.85], [0.1, 0.98], [0, 1.02]], { cuts: 14 });
      for (const s of [-1, 1]) k.rod([s * 0.1, 0.6, 0], [s * 0.25, 0.6, 0], 0.06, { ends: true, cuts: 10 });
      k.pipe([[0, 0.95, 0], [0, 1.35, 0], [0.22, 1.35, 0], [0.22, 1.62, 0], [-0.55, 1.9, 0]], 0.045, { cuts: 8 });
      k.rod([-0.55, 1.9, 0], [-0.8, 1.99, 0], 0.045, { to: 0.075, cuts: 10 });
    });
  }
  for (let x = 12; x < 28; x += 2.2) k.use(P.rail).rod([x, 0, 12.6], [x, 1.05, 12.6], 0.07, { cuts: 9, ends: true });
  // Kerbed paving under the process areas.
  k.use(P.concrete);
  for (const [x, z, w, d] of [[5.6, -14, 40, 8.6], [11, 6, 33, 8]] as const) {
    for (const s of [-1, 1]) {
      const n = Math.ceil(w / 4);
      for (let i = 0; i < n; i++) k.box([x - w / 2 + ((i + 0.5) * w) / n, 0.07, z + (s * d) / 2], [w / n - 0.02, 0.16, 0.16]);
      for (let i = 0; i < 2; i++) k.box([x + (s * w) / 2, 0.07, z - d / 4 + (i * d) / 2], [0.16, 0.16, d / 2 - 0.02]);
    }
  }
}

/* ---------- The whole yard ---------- */
export function yard(y: Yard) {
  const { k } = y;
  tank(y, -34, B - 9, 7.2, 11, 0.35);
  tank(y, -17, -38, 8.2, 12.5, 0.9);
  tank(y, 26, -35, 6.2, 9.6, 0.7);
  pump(k, -19.6, B, Math.PI);
  pump(k, -19.6, B + 2.6, Math.PI);

  vessel(y, {
    x: -10.5, z: B, r: 1.5, base: 4.2, top: 14.4, hemi: true, ladder: 1.05, davit: true,
    decks: [{ y: 9, from: 0.35, to: 2.7, lamps: [1.7] }, { y: 14, lamps: [0.6, 2.4] }], manways: [[10.1, 2.1]], nozzles: [[6.4, 1.9, 0.06], [8, 1.9, 0.06], [12, 1.9, 0.06]],
  });
  vessel(y, {
    x: -4.5, z: B, r: 1.35, base: 4.2, top: 13.1, hemi: true, ladder: 1.05, davit: true,
    decks: [{ y: 8.4, from: 0.35, to: 2.7, lamps: [1.7] }, { y: 12.7, lamps: [0.9, 2.6] }], manways: [[9.5, 2.1]], nozzles: [[6.4, 1.9, 0.06], [7.6, 1.9, 0.06], [11, 1.9, 0.06]],
  });
  drum(k, { x: 2.8, y: 3.35, z: B, r: 1.1, long: 5.2, boot: 0.36, manway: true, tops: [[-1.8, 0.15], [0.2, 0.06], [1.8, 0.13]] });
  vessel(y, {
    x: 10, z: B, r: 0.9, base: 4, top: 21.4, ladder: 1.2,
    decks: [{ y: 8.2, from: 0.5, to: 2.8, lamps: [1.8] }, { y: 14.4, from: 0.5, to: 2.8, lamps: [1.8] }, { y: 21, lamps: [0.8, 2.6] }],
    manways: [[9.3, 2.2], [15.5, 2.2]], nozzles: [[5.6, Math.PI, 0.13], [19.8, 0.3, 0.09]], davit: true,
  });
  drum(k, { x: 15.9, y: 3, z: B, r: 0.92, long: 3.9, boot: 0.3, tops: [[-1.3, 0.13], [1.3, 0.11]] });
  vessel(y, {
    x: 22.6, z: B, r: 1.05, base: 4, top: 17.6, ladder: 1.2, neck: { y: 12.2, r: 0.78 },
    decks: [{ y: 7.4, from: 0.5, to: 2.8, lamps: [1.8] }, { y: 14.7, from: 0.5, to: 3.2, lamps: [1.8] }, { y: 17.2, lamps: [0.7, 2.5] }],
    manways: [[8.5, 2.2], [15.7, 2.2]], nozzles: [[13.6, Math.PI, 0.13], [5.2, 1.5, 0.12]], davit: true,
  });
  // Reboiler for the stripper: live steam goes in through it.
  exchanger(k, 23.4, 2.3, B + 3.6, 0.5, 3.8, 0, 0);
  k.use(P.jacket).pipe([[22.9, 2.9, B + 3.6], [22.9, 5.2, B + 3.6], [22.9, 5.2, B + 1.3]], 0.14);

  rack(y);
  cooler(y);
  blower(y);
  coolingTower(y);
  furnace(y);
  claus(y);
  stack(y);
  compressorHouse(y);
  hydrogen(y);
  sulfur(y);
  k.in(at(BELT.x, 0, BELT.z, BELT.turn), () => conveyor(k, 18.5));
  mast(y);
  streets(y);

  // The lines themselves, with valves, supports and flanges where a plant has them.
  for (const [name, line] of Object.entries(LINES) as [string, Line][]) {
    if (name === "furnace") continue;
    const pts = name === "stack" ? line.pts.slice(0, 4) : line.pts;
    if (name === "pit") {
      // From the pit to the pump that empties it, and on from there. In between is the pump itself.
      for (const part of [pts.slice(2, 5), pts.slice(5)]) k.use(P.jacket).pipe(part, line.r);
      continue;
    }
    if (name === "claus") {
      for (const part of [pts.slice(0, 5), pts.slice(6, 10), pts.slice(11, 15)]) {
        k.use(P.jacket).pipe(part, line.r, { bend: 0.5 });
        flange(k, add(part[part.length - 1]!, [0, 1.35, 0]), [0, 1, 0], line.r);
      }
      for (const x of [16.2, 20.6, 25]) k.use(P.jacket).rod([x, 3.95, F], [x, 2.4, F], 0.26);
      continue;
    }
    k.use(P[line.paint ?? "jacket"]).pipe(pts, line.r);
    // A flange at each end that meets a vessel.
    for (const [a, b] of [[pts[0]!, pts[1]!], [pts[pts.length - 1]!, pts[pts.length - 2]!]] as const) flange(k, add(a, mul(unit(sub(b, a)), 0.05)), sub(b, a), line.r);
  }
  control(k, [-20.4, 3, B - 0.31], [0, 1, 0], 0.11);
  gate(k, [-23.6, 0.86, B - 3], [0, 0, 1], 0.13);
  gate(k, [5, 0.75, -17.6], [0, 0, 1], 0.12);
  control(k, [-15.5, 0.75, -23], [0, 0, 1], 0.12);
  gate(k, [18.4, 0.8, B], [1, 0, 0], 0.12);
  control(k, [22.6, 0.7, -18.6], [0, 0, 1], 0.12);
  gate(k, [31.2, 0.55, 11.4], [1, 0, 0], 0.09);
  control(k, [26, 8.3, -7], [0, 0, 1], 0.1);
  gate(k, [-18.9, 5.42, -5.6], [1, 0, 0], 0.2);
  gate(k, [-18.9, 5.42, -6.6], [1, 0, 0], 0.2);
  // Pipe supports where a run leaves the rack.
  k.use(P.grey);
  for (const [x, h, z] of [[-2.6, 7.2, 2], [8.8, 8.05, 1.6], [27.2, 3.05, 4.4], [3.2, 8.2, 4], [-1.4, 8.2, 4], [MAIN + 0.5, 5.12, -25.6], [MAIN + 0.5, 5.12, -20.8], [MAIN + 0.5, 5.12, -11.4]] as const) {
    k.beam([x, 0.1, z], [x, h, z], 0.22, 0.2, [1, 0, 0]);
    k.beam([x - 0.5, h, z], [x + 0.5, h, z], 0.16, 0.12);
    if (h === 5.12) k.beam([x - 0.9, h, z], [x + 0.9, h, z], 0.16, 0.14);
  }
  // The spare feed pump hangs on the same lines as the one that runs.
  k.use(P.jacket).pipe([[-23.6, 0.86, B], [-23.6, 0.86, B + 2.6], [-20.9, 0.86, B + 2.6]], 0.13);
  k.pipe([[-20.4, 1.56, B + 2.29], [-20.4, 2.5, B + 2.29], [-20.4, 2.5, B - 0.31]], 0.11);
  gate(k, [-22.4, 0.86, B + 2.6], [1, 0, 0], 0.13);
  gate(k, [-22.4, 0.86, B], [1, 0, 0], 0.13);
  for (const [x, z, h] of [[-14, B - 0.31, 16], [-7.6, B, 15], [11.9, B, 20], [24.4, B, 17]] as const) for (let y2 = 4; y2 < h; y2 += 5) k.box([x, y2, z], [0.36, 0.06, 0.4]);
}
export { cross, unit };
