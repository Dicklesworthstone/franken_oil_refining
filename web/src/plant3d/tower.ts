/**
 * CT-401, the cooling tower: one counterflow cell, as `motion/src/tower.rs` works it. The fan on the roof draws the
 * outside air in through the louvres round the foot and up past the water that falls through the fill. Warm water
 * comes in under the roof, and the pumps in front take the cold water out of the basin.
 */
import { add, at, cross, paint, unit, type Kit, type V3 } from "./kit";
import { flange, floodlight, gate, ladder, motor, P, pump, rail, sheet, type Yard } from "./parts";

const TAU = Math.PI * 2;
/** Its middle, half the side of its fill, and heights: water, air inlet, roof, and the fan's mouth, which is `TOWER_FAN` wide. */
export const TOWER = { x: 0, z: -36, half: 4.5, water: 1.45, inlet: [1.75, 4.6], deck: 10, mouth: 13, fan: 5.5 } as const;
/** Where the return line goes in under the roof, and where the two pumps let the cold water go. */
export const RETURN: V3 = [TOWER.x - 0.4, 8.6, TOWER.z + TOWER.half + 0.12];
const PUMPS = [-4.4, -2.2].map((x) => ({ x: TOWER.x + x, z: TOWER.z + 7.4 }));
const SIZE = 1.3;
export const COLD: V3[] = PUMPS.map(({ x, z }) => [x + 0.31 * SIZE, 1.52 * SIZE + 0.04, z - 0.8 * SIZE]);

const LAMINATE = paint(0xaeb7a6, 0.62, 0.02);
const FRAME = paint(0x9aa391, 0.7, 0.02);
const STACK = paint(0xc3c8bd, 0.55, 0.03);
const WATER = paint(0x1d2b2d, 0.06, 0);
const WET = paint(0x62605b, 0.45, 0);

export function coolingTower(y: Yard) {
  const { k } = y;
  const { x, z, half: H, water, inlet, deck, mouth, fan } = TOWER;
  const [low, high] = inlet;
  const wall = H + 0.32;
  k.in(at(x, 0, z), () => {
    // The basin, wet where the splash reaches it.
    for (let side = 0; side < 4; side++) k.in(at(0, 0, 0, (side * Math.PI) / 2), () => {
      k.use(P.concrete).box([0, low / 2, wall], [2 * wall + 0.3, low, 0.3]);
      k.use(WET).box([0, (low + water) / 2, wall - 0.17], [2 * wall - 0.3, low - water, 0.03]);
    });
    k.use(WATER).face([[-wall, water, wall], [wall, water, wall], [wall, water, -wall], [-wall, water, -wall]]);
    // Columns on a grid of 1.8 m. The outer ones carry the louvres, the inner ones the fill.
    for (let i = 0; i <= 5; i++) for (let j = 0; j <= 5; j++) {
      const outer = i === 0 || j === 0 || i === 5 || j === 5;
      const [a, b] = [-H + i * 1.8, -H + j * 1.8];
      if (!outer && k.detail < 0.8 && (i + j) % 2) continue;
      k.use(FRAME).beam([a, outer ? low : water - 0.4, b], [a, high + 0.1, b], 0.11, 0.11, [1, 0, 0]);
    }
    k.use(P.black).box([0, high + 0.12, 0], [2 * H - 0.06, 0.05, 2 * H - 0.06]);
    for (let side = 0; side < 4; side++) k.in(at(0, 0, 0, (side * Math.PI) / 2), () => {
      // Louvres rise outward, so that what splashes on them runs back in.
      const lean = unit([0, 0.62, 0.78]);
      for (let i = 0; i < 5; i++) {
        k.use(LAMINATE).in([[1, 0, 0], lean, cross([1, 0, 0], lean), [0, low + 0.28 + i * 0.56, H + 0.12]], () => k.box([0, 0, 0], [2 * H + 0.1, 0.52, 0.012]));
      }
      // Diagonals in the end bays.
      k.use(FRAME);
      for (const s of [-1, 1]) k.beam([s * H, low, H - 0.02], [s * (H - 1.8), high, H - 0.02], 0.09, 0.06, [0, 0, 1]);
      // Casing of ribbed laminate, its corner trim, and the beam that its foot stands on.
      k.use(LAMINATE);
      sheet(k, [H + 0.1, high, H + 0.1], [-2 * H - 0.2, 0, 0], [0, deck - high, 0], 0.4, 0.035);
      k.box([0, high - 0.03, H + 0.1], [2 * H + 0.3, 0.16, 0.1]);
      k.box([H + 0.12, (high + deck) / 2, H + 0.12], [0.16, deck - high, 0.16]);
      for (const h of [6.3, 8.1]) k.use(P.bright).box([0, h, H + 0.15], [2 * H + 0.2, 0.05, 0.012]);
    });
    roof(k, wall, deck, fan / 2 + 0.42);
    fanStack(k, deck, mouth, fan / 2);
    propeller(k, deck);
    // The motor stands outside the wet air and turns the gearbox through a long shaft.
    k.in(at(0, deck + 0.72, 0), () => {
      k.use(P.steel).rod([0.45, 0, 0], [3.75, 0, 0], 0.07, { cuts: 16 });
      k.use(P.guard).rod([fan / 2 + 0.16, 0, 0], [3.72, 0, 0], 0.12, { cuts: 16 });
      k.in(at(4.1, 0, 0, Math.PI), () => motor(k, 0.27, 0.66));
      k.use(P.grey).box([4.1, -0.36, 0], [0.8, 0.2, 0.62]);
      for (const s of [-1, 1]) k.beam([3.6, -0.55, s * 0.26], [4.75, -0.55, s * 0.26], 0.16, 0.09);
    });
    rail(k, [[wall, deck + 0.06, wall], [wall, deck + 0.06, -wall], [-wall, deck + 0.06, -wall], [-wall, deck + 0.06, wall]], true);
    ladder(k, [wall + 0.16, 0.05, 2.4], deck, [1, 0, 0]);
    for (const [a, b, d] of [[wall, wall - 0.6, [0, 0, 1]], [-wall, wall - 0.6, [0, 0, 1]], [wall, -1.6, [1, 0, 0]]] as [number, number, V3][]) floodlight(y, [a, deck + 1.1, b], d, "warm", 0.9);
  });
  // Warm water in: the header's flange on the casing.
  flange(k, add(RETURN, [0, 0, 0.12]), [0, 0, 1], 0.2);
  // Two pumps, one of them spare, each with a strainer's flange and a valve on its suction.
  for (const { x: px, z: pz } of PUMPS) {
    pump(k, px, pz, Math.PI / 2, SIZE);
    const h = 0.86 * SIZE;
    const nose = pz - 1.28 * SIZE;
    k.use(P.jacket).rod([px, h, nose - 0.1], [px, h, nose - 0.34], 0.143, { to: 0.2 });
    k.rod([px, h, nose - 0.34], [px, h, z + wall], 0.2);
    gate(k, [px, h, (nose - 0.34 + z + wall) / 2], [0, 0, 1], 0.2);
    flange(k, [px, h, z + wall + 0.2], [0, 0, 1], 0.2);
  }
  y.lamps.push({ p: [x - 3.3, 3.6, z + wall + 0.5], hue: "warm", power: 1.2 });
  k.use(P.dark).box([x - 3.3, 3.72, z + wall + 0.36], [0.34, 0.14, 0.4]);
  k.use(P.lens).box([x - 3.3, 3.64, z + wall + 0.42], [0.26, 0.02, 0.24]);
}
/** The roof's boards, with a round hole for the fan. */
function roof(k: Kit, wall: number, deck: number, hole: number) {
  const n = 48;
  const spot = (i: number, out: boolean, h: number): V3 => {
    const a = (i / n) * TAU;
    const [c, s] = [Math.cos(a), Math.sin(a)];
    const r = out ? (wall + 0.12) / Math.max(Math.abs(c), Math.abs(s)) : hole;
    return [c * r, h, s * r];
  };
  k.use(LAMINATE);
  for (let i = 0; i < n; i++) {
    k.face([spot(i + 1, false, deck + 0.06), spot(i + 1, true, deck + 0.06), spot(i, true, deck + 0.06), spot(i, false, deck + 0.06)]);
    k.face([spot(i, false, deck), spot(i, true, deck), spot(i + 1, true, deck), spot(i + 1, false, deck)]);
  }
  for (let side = 0; side < 4; side++) k.in(at(0, 0, 0, (side * Math.PI) / 2), () => k.box([0, deck - 0.02, wall + 0.12], [2 * wall + 0.3, 0.2, 0.05]));
}
/** The ring round the fan: a bell where the air goes in, straight above, stiffened by ribs and hoops. */
function fanStack(k: Kit, deck: number, mouth: number, r: number) {
  const cuts = Math.round(96 * k.detail) + 16;
  k.use(STACK).lathe([
    [r + 0.46, deck + 0.06], [r + 0.46, deck + 0.12], [r + 0.26, deck + 0.3], [r + 0.12, deck + 0.62], [r + 0.045, deck + 1], [r + 0.035, mouth - 0.05], [r + 0.1, mouth - 0.045], [r + 0.1, mouth],
    [r, mouth], [r, deck + 1], [r + 0.08, deck + 0.62], [r + 0.22, deck + 0.3], [r + 0.42, deck + 0.06],
  ], { cuts });
  for (const h of [deck + 1.35, deck + 2.2]) k.lathe([[r + 0.035, h - 0.05], [r + 0.1, h - 0.04], [r + 0.1, h + 0.04], [r + 0.035, h + 0.05]], { cuts });
  for (let i = 0; i < 16; i++) {
    const a = ((i + 0.5) / 16) * TAU;
    k.in(at(Math.cos(a) * (r + 0.065), 0, Math.sin(a) * (r + 0.065), -a), () => k.box([0, (deck + 1 + mouth - 0.06) / 2, 0], [0.075, mouth - deck - 1.06, 0.06]));
  }
}
/** Eight laminate blades, twisted more at the root, on the gearbox's upright shaft. */
function propeller(k: Kit, deck: number) {
  const h = deck + 1.25;
  k.use(P.dark).box([0, deck + 0.62, 0], [0.95, 0.5, 0.7]);
  k.use(P.steel).rod([0, deck + 0.85, 0], [0, h + 0.1, 0], 0.09, { cuts: 16 });
  k.lathe([[0, h + 0.13], [0.52, h + 0.1], [0.72, h + 0.05], [0.72, h - 0.05], [0, h - 0.05]], { cuts: 32 });
  for (const s of [-1, 1]) k.use(P.grey).beam([-3.1, deck + 0.3, s * 0.42], [3.3, deck + 0.3, s * 0.42], 0.24, 0.12);
  for (let b = 0; b < 8; b++) {
    k.in(at(0, h, 0, (b / 8) * TAU), () => {
      const rings: V3[][] = Array.from({ length: 7 }, (_, i) => {
        const t = i / 6;
        const [r, chord, pitch] = [0.66 + 2.03 * t, 0.62 - 0.24 * t, 0.42 - 0.24 * t];
        const [c, s] = [Math.cos(pitch), Math.sin(pitch)];
        return [[-0.35, 0.012], [0, 0.05], [0.4, 0.03], [0.65, -0.006], [0.4, -0.012], [0, -0.012]].map(([u, v]): V3 => [r, u! * chord * s + v! * c, -(u! * chord * c - v! * s)]);
      });
      k.use(LAMINATE);
      for (let i = 0; i < 6; i++) for (let j = 0; j < 6; j++) k.face([rings[i]![j]!, rings[i + 1]![j]!, rings[i + 1]![(j + 1) % 6]!, rings[i]![(j + 1) % 6]!]);
      k.face(rings[6]!);
    });
  }
}
