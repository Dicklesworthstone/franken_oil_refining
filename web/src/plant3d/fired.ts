/**
 * A steam reformer's furnace, sawn open in front of its first tubes. How many tubes there are, how long, wide and thick they
 * are and how much fuel the burners get is what the furnace at Kutina has (`data/tubes.json`). Its paper doesn't print how they
 * stand, so that is chosen here, in the way of other furnaces fired from the roof: rows of tubes with a row of burners on
 * either side, one burner for four tubes, and under each row of burners a brick tunnel through which the smoke leaves.
 */
import data from "../../data/tubes.json";
import { SIZE } from "../rings";
import type { Tubes } from "../tubes";
import { along, at, CUT, type Kit, type P2 } from "./bits";
import { paint, type Paint } from "./kit";
import type { Machine } from "./machines";
import { flange, gauge, ladder, manway, P, rail, round } from "./parts";
import { bore, HALF } from "./trayed";

export const TUBES = data as Tubes;

/* ---------- Chosen sizes ---------- */
/** Rows, from one row to the next, and from one tube to the next in a row [m]. */
export const ROWS = 10;
export const GAP = 1.9;
export const PITCH = 0.26;
export const EACH = TUBES.count / ROWS;
const FOR = 4;
/** The height at which the fire ends below, and the tubes' heated length over it the roof. */
export const FLOOR = 4.2;
export const ROOF = FLOOR + TUBES.length;
export const row = (i: number) => (i - (ROWS - 1) / 2) * GAP;
export const lane = (i: number) => (i - ROWS / 2) * GAP;
export const tubeZ = (n: number) => -n * PITCH;
/** Burners along one lane: the first stands between the second and the third tube. */
export const FIRES = Array.from({ length: EACH / FOR }, (_, i) => tubeZ(i * FOR + (FOR - 1) / 2));
export const BURNERS = FIRES.length * (ROWS + 1);
export const BOX = { half: lane(ROWS) + 0.8, back: tubeZ(EACH - 1) - 0.45, lining: 0.3 };
/** The saw went through here, just in front of the first tubes. Only the tube that the slider goes along is sawn itself. */
const FRONT = 0.1;
/** The tube that the slider goes along. */
export const SHOWN = 4;
export const INNER = TUBES.inside / 2;
export const OUTER = TUBES.outside / 2;

/* ---------- What burns ---------- */
const [GAS, AIR] = [8.314462618, 101_325];
/** Moles of fuel that one burner gets in a second, and of the air that goes with it: a tenth more than methane needs. */
const FUEL = TUBES.fuel / 3.6 / BURNERS;
const BREATH = FUEL * 2 * 4.76 * 1.1;
/** Moles of smoke that all of them give off in a second. */
export const smoke = (FUEL + BREATH) * BURNERS;
/** Fuel leaves a burner through this many tips at this speed [m/s]. Both are chosen. */
export const TIPS = 8;
export const JET = 100;
const tip = 2 * bore((FUEL * GAS * 300) / AIR / TIPS, JET);
/**
 * How long a flame is [m]. Where a jet's push counts for more than its lift, Delichatsios found it to be 23 widths of the tip,
 * times the root of the fuel's density over the air's, over the share of fuel in a mixture that burns out (1 to 18.2 by weight).
 */
export const FLAME = (23 * tip * Math.sqrt(16.04 / 28.96)) / (1 / 18.2);
/** Air leaves the burner's throat at 25 m/s, warmed to 300 °C. */
export const THROAT = bore((BREATH * GAS * 573) / AIR, 25);

const GLOW = (hex: number, glow: number): Paint => paint(hex, 0.95, 0, { finish: "fired", glow });
/** Fiber and brick that the fire keeps at a red heat, and the tubes between them. */
const LINING = GLOW(0xb9693a, 0.2);
const SEAM = GLOW(0x93502a, 0.16);
const BRICK = GLOW(0xa9582f, 0.19);
export const HOT = paint(0x8f3a1d, 0.62, 0.3, { finish: "cast", glow: 0.24 });
const FIBER = paint(0xd9d0bd, 0.97, 0, { finish: "fired" });
const ALLOY = paint(0x837c78, 0.5, 0.75, { finish: "cast" });
const WARM = paint(0x9c9286, 0.6, 0.35, { finish: "cast" });
const FRAME = paint(0x5d6b78, 0.55, 0.2);

/** A block between two corners. */
const block = (k: Kit, m: Paint, [x0, x1]: P2, [y0, y1]: P2, [z0, z1]: P2) => k.use(m).box([(x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2], [x1 - x0, y1 - y0, z1 - z0]);
/** The skin of the saw's cut over a block that reaches the front. */
const sawn = (k: Kit, m: Paint, x: P2, y: P2) => block(k, m, x, y, [FRONT - 0.004, FRONT + 0.002]);

function box(k: Kit) {
  const { half, back, lining } = BOX;
  const [out, plate] = [half + lining, 0.02];
  // The walls and the roof are ceramic fiber in modules, on steel plate.
  for (const s of [-1, 1]) {
    const [a, b] = [s * half, s * out].sort((p, q) => p - q) as P2;
    block(k, FIBER, [a, b], [FLOOR - lining, ROOF + lining], [back - lining, FRONT]);
    block(k, FRAME, s > 0 ? [b, b + plate] : [a - plate, a], [FLOOR - lining - plate, ROOF + lining + plate], [back - lining - plate, FRONT]);
    sawn(k, CUT, s > 0 ? [b, b + plate] : [a - plate, a], [FLOOR - lining - plate, ROOF + lining + plate]);
    block(k, SEAM, s > 0 ? [half - 0.004, half] : [-half, -half + 0.004], [FLOOR, ROOF], [back, FRONT]);
    for (let y = FLOOR; y < ROOF - 0.01; y += 0.5) for (let z = FRONT; z > back + 0.1; z -= 0.99) block(k, LINING, s > 0 ? [half - 0.012, half] : [-half, -half + 0.012], [y + 0.008, y + 0.492], [Math.max(back, z - 0.982), z - 0.008]);
  }
  block(k, FIBER, [-out, out], [ROOF, ROOF + lining], [back - lining, FRONT]);
  block(k, FRAME, [-out, out], [ROOF + lining, ROOF + lining + plate], [back - lining, FRONT]);
  sawn(k, CUT, [-out, out], [ROOF + lining, ROOF + lining + plate]);
  block(k, FIBER, [-out, out], [FLOOR - lining, FLOOR], [back - lining, FRONT]);
  block(k, FRAME, [-out, out], [FLOOR - lining - plate, FLOOR - lining], [back - lining, FRONT]);
  sawn(k, CUT, [-out, out], [FLOOR - lining - plate, FLOOR - lining]);
  block(k, FIBER, [-out, out], [FLOOR - lining, ROOF + lining], [back - lining, back]);
  block(k, FRAME, [-out, out], [FLOOR - lining, ROOF + lining], [back - lining - plate, back - lining]);
  block(k, SEAM, [-half, half], [FLOOR, ROOF], [back, back + 0.004]);
  for (let y = FLOOR; y < ROOF - 0.01; y += 0.5) for (let x = -half; x < half - 0.1; x += 1) block(k, LINING, [x + 0.008, Math.min(half, x + 0.992)], [y + 0.008, y + 0.492], [back, back + 0.012]);
  for (let i = 0; i <= ROWS; i++) {
    const [a, b] = [Math.max(-half, lane(i) - GAP / 2 + 0.1), Math.min(half, lane(i) + GAP / 2 - 0.1)];
    block(k, LINING, [a, b], [ROOF - 0.012, ROOF], [back, FRONT]);
  }
  block(k, BRICK, [-half, half], [FLOOR, FLOOR + 0.012], [back, FRONT]);
}

/** Brick tunnels on the floor under the burners. Smoke goes in through the gaps in their walls and leaves at the back. */
export const TUNNEL = { wide: 0.9, high: 2.1, brick: 0.115 };
function tunnels(k: Kit) {
  const { wide, high, brick } = TUNNEL;
  for (let i = 0; i <= ROWS; i++) {
    const x = lane(i);
    const top = FLOOR + high;
    for (const s of [-1, 1]) {
      const wall = [x + s * (wide / 2 - brick), x + s * (wide / 2)].sort((p, q) => p - q) as P2;
      block(k, BRICK, wall, [FLOOR, FLOOR + 0.36], [BOX.back, FRONT]);
      block(k, BRICK, wall, [FLOOR + 0.72, top - brick], [BOX.back, FRONT]);
      for (let z = FRONT; z > BOX.back + 0.3; z -= 0.52) block(k, BRICK, wall, [FLOOR + 0.36, FLOOR + 0.72], [z - 0.32, z]);
    }
    for (let z = FRONT; z > BOX.back + 0.2; z -= 0.4) block(k, BRICK, [x - wide / 2 - 0.03, x + wide / 2 + 0.03], [top - brick, top], [z - 0.392, z]);
  }
}

/** Where the gas comes in over the roof, and where it is gathered under the floor. */
export const HEADER = { y: ROOF + 2.3, off: 0.52, r: 0.125 };
export const MANIFOLD = { y: FLOOR - 1.75, r: 0.2 };
const TOP = ROOF + 0.95;
const FOOT = FLOOR - 0.72;
function tubes(k: Kit) {
  for (let i = 0; i < ROWS; i++) for (let n = 0; n < EACH; n++) {
    const [x, z] = [row(i), tubeZ(n)];
    const open = n === 0 && i === SHOWN;
    const cut = open ? HALF : { cuts: 12 };
    k.in(at(x, 0, z), () => {
      // In the fire it is red, and outside it isn't.
      for (const [m, low, high] of [[ALLOY, FOOT, FLOOR], [HOT, FLOOR, ROOF], [ALLOY, ROOF, TOP]] as const) {
        k.use(m).lathe(open ? [[INNER, low], [OUTER, low], [OUTER, high], [INNER, high], [INNER, low]] : [[OUTER, low], [OUTER, high]], cut);
      }
      k.use(P.steel).lathe([[open ? INNER : 0, TOP], [0.115, TOP], [0.115, TOP + 0.09], [0, TOP + 0.09]], open ? HALF : { cuts: 10 });
      k.use(ALLOY).lathe([[0, FOOT - 0.03], [OUTER, FOOT - 0.01], [OUTER, FOOT]], cut);
    });
    // A thin pipe can bend as the tube grows in the heat: 18 centimeters from cold to red.
    const [hx, low] = [x + HEADER.off, ROOF + 0.66];
    // Behind the first few, nobody sees how finely their bends are cut, and there are a thousand of them.
    const detail = k.detail;
    if (n > 5) k.detail = Math.min(detail, 0.4);
    k.use(P.steel).pipe([[hx, HEADER.y, z - 0.03], [hx, low, z - 0.03], [x + OUTER * 0.8, low, z - 0.03]], 0.017, { bend: 0.16, cuts: 6 });
    k.use(ALLOY).pipe([[x + OUTER * 0.8, FOOT + 0.2, z - 0.03], [x + 0.42, FOOT + 0.2, z - 0.03], [x + 0.42, MANIFOLD.y, z - 0.03], [x + 0.1, MANIFOLD.y, z - 0.03]], 0.02, { bend: 0.13, cuts: 6 });
    k.detail = detail;
    // The tube hangs, so that its own weight pulls it straight: a rod, and a can with a spring in it.
    k.use(P.steel).rod([x, TOP + 0.09, z - 0.03], [x, HANG - 0.62, z - 0.03], 0.011, { cuts: 5 });
    k.use(P.guard).in(at(x, HANG - 0.62, z - 0.03), () => k.lathe([[0, 0], [0.05, 0], [0.05, 0.34], [0, 0.34]], { cuts: 8 }));
  }
  const end = BOX.back - 1.6;
  for (let i = 0; i < ROWS; i++) {
    const x = row(i);
    k.use(P.jacket).in(along([x + HEADER.off, HEADER.y, 0.1], [0, 0, -1]), () => k.lathe([[0, -0.05], [HEADER.r * 0.8, -0.03], [HEADER.r, 0], [HEADER.r, -end + 0.1]], { cuts: 20 }));
    k.use(WARM).in(along([x, MANIFOLD.y, 0.16], [0, 0, -1]), () => k.lathe([[0, -0.08], [MANIFOLD.r * 0.8, -0.05], [MANIFOLD.r, 0], [MANIFOLD.r, -end + 0.16]], { cuts: 24 }));
    for (let z = -1.2; z > BOX.back; z -= 3.1) block(k, P.grey, [x - 0.09, x + 0.09], [0, MANIFOLD.y - MANIFOLD.r + 0.02], [z - 0.09, z + 0.09]);
  }
  k.use(P.jacket).rod([-BOX.half, HEADER.y, end], [BOX.half + 4.6, HEADER.y, end], 0.27, { ends: true });
  k.use(WARM).rod([-BOX.half, MANIFOLD.y, end], [BOX.half + 5.4, MANIFOLD.y, end], 0.46, { ends: true });
}

/** Steel over the roof from which the tubes hang. */
export const HANG = ROOF + 4.1;
/** Air for the burners comes down a duct over each lane, and fuel beside it. */
const DUCT = { low: ROOF + 1.15, high: ROOF + 1.75, wide: 0.56 };
function burners(k: Kit) {
  const skin = 0.012;
  const end = BOX.back - 0.9;
  for (let i = 0; i <= ROWS; i++) {
    const x = lane(i);
    const [a, b] = [x - DUCT.wide / 2, x + DUCT.wide / 2];
    for (const [px, py] of [[[a, a + skin], [DUCT.low, DUCT.high]], [[b - skin, b], [DUCT.low, DUCT.high]], [[a, b], [DUCT.low, DUCT.low + skin]], [[a, b], [DUCT.high - skin, DUCT.high]]] as [P2, P2][]) {
      block(k, P.galvanised, px, py, [end, FRONT]);
      sawn(k, CUT, px, py);
    }
    for (let z = -0.9; z > end; z -= 1.8) block(k, P.steel, [a - 0.03, b + 0.03], [DUCT.low - 0.03, DUCT.high + 0.03], [z - 0.03, z + 0.03]);
    const fx = x + 0.42;
    k.use(P.rail).rod([fx, DUCT.low - 0.18, 0.05], [fx, DUCT.low - 0.18, end], 0.045, { cuts: 12, ends: true });
    for (const z of FIRES) {
      k.in(at(x, 0, z), () => {
        // Windbox, register and the tile that opens into the fire.
        k.use(P.dark).lathe([[0, ROOF + 0.32], [0.33, ROOF + 0.32], [0.33, ROOF + 0.72], [0.2, ROOF + 0.9], [0.2, DUCT.low]], { cuts: 20 });
        k.use(P.steel).lathe([[0.33, ROOF + 0.36], [0.38, ROOF + 0.36], [0.38, ROOF + 0.4], [0.33, ROOF + 0.4]], { cuts: 20 });
        k.use(BRICK).lathe([[THROAT, ROOF - 0.01], [THROAT + 0.05, ROOF - 0.075], [0.31, ROOF - 0.075], [0.33, ROOF]], { cuts: 24 });
        k.use(P.port).lathe([[THROAT, ROOF - 0.012], [0, ROOF - 0.012]], { cuts: 20 });
      });
      k.use(P.rail).pipe([[fx, DUCT.low - 0.18, z], [fx, ROOF + 0.55, z], [x + 0.3, ROOF + 0.55, z]], 0.014, { bend: 0.08, cuts: 6 });
      k.use(P.red).box([fx, ROOF + 0.74, z], [0.05, 0.07, 0.05]);
    }
  }
  // All ducts drink from one across the back.
  block(k, P.galvanised, [-BOX.half - 0.3, BOX.half + 2.4], [DUCT.low - 0.35, DUCT.high + 0.55], [end - 1.3, end]);
  for (let x = -BOX.half + 0.5; x < BOX.half + 2; x += 1.9) block(k, P.steel, [x - 0.04, x + 0.04], [DUCT.low - 0.4, DUCT.high + 0.6], [end - 1.35, end + 0.05]);
  k.use(P.galvanised).pipe([[BOX.half + 2, (DUCT.low + DUCT.high) / 2 + 0.1, end - 0.65], [BOX.half + 3, (DUCT.low + DUCT.high) / 2 + 0.1, end - 0.65], [BOX.half + 3, 2.1, end - 0.65], [BOX.half + 3, 2.1, end + 4]], 0.7, { bend: 0.9 });
}

/** The smoke's way out: a box behind the tunnels, then past the pipes that raise steam from its heat, and up the stack. */
export const AFTER: { x: P2; y: P2; z: P2 } = { x: [BOX.half + 5.2, BOX.half + 9.4], y: [2.6, 13.6], z: [BOX.back - 2.9, BOX.back + 4.3] };
export const STACK = { x: BOX.half + 7.3, z: BOX.back - 7.2, r: 1.35, high: 36 };
function wayOut(k: Kit) {
  const { half, back, lining } = BOX;
  const behind: P2 = [back - lining - 2.6, back - lining - 0.02];
  block(k, FRAME, [-half - 0.3, half + 0.3], [FLOOR - 0.4, FLOOR + 2.1], behind);
  block(k, FRAME, [half + 0.3, AFTER.x[0]], [FLOOR - 0.4, FLOOR + 2.1], behind);
  block(k, FRAME, AFTER.x, AFTER.y, AFTER.z);
  const stay = (x: P2, y: P2, z: P2) => block(k, P.grey, x, y, z);
  for (let x = -half; x < half + 5; x += 1.9) stay([x - 0.06, x + 0.06], [FLOOR - 0.5, FLOOR + 2.22], [behind[0] - 0.12, behind[1]]);
  for (let y = AFTER.y[0] + 0.5; y < AFTER.y[1]; y += 1.5) stay([AFTER.x[0] - 0.13, AFTER.x[1] + 0.13], [y - 0.07, y + 0.07], [AFTER.z[0] - 0.13, AFTER.z[1] + 0.13]);
  // The coils' bends stand out of the front, each coil with its own two headers.
  for (const [low, m] of [[3.5, WARM], [6.5, P.jacket], [9.5, P.jacket]] as const) {
    for (let i = 0; i < 8; i++) for (let j = 0; j < 2; j++) {
      const [x, y, z] = [AFTER.x[0] + 0.55 + i * 0.44, low + j * 0.62, AFTER.z[1] + 0.1];
      k.use(P.steel).pipe([[x, y, z], [x, y, z + 0.34], [x, y + 0.3, z + 0.34], [x, y + 0.3, z]], 0.055, { bend: 0.14, cuts: 10 });
    }
    for (const y of [low - 0.35, low + 1.35]) k.use(m).rod([AFTER.x[0] + 0.1, y, AFTER.z[1] + 0.45], [AFTER.x[1] + 0.8, y, AFTER.z[1] + 0.45], 0.15, { ends: true });
  }
  for (const [x, z] of [[AFTER.x[0] + 0.3, AFTER.z[0] + 0.3], [AFTER.x[1] - 0.3, AFTER.z[0] + 0.3], [AFTER.x[0] + 0.3, AFTER.z[1] - 0.3], [AFTER.x[1] - 0.3, AFTER.z[1] - 0.3]]) stay([x! - 0.2, x! + 0.2], [0, AFTER.y[0]], [z! - 0.2, z! + 0.2]);
  const mid = (AFTER.x[0] + AFTER.x[1]) / 2;
  k.use(FRAME).pipe([[mid, AFTER.y[1] - 0.1, AFTER.z[0] + 2], [mid, AFTER.y[1] + 1.7, AFTER.z[0] + 2], [mid, AFTER.y[1] + 1.7, STACK.z], [STACK.x, AFTER.y[1] - 1, STACK.z]], 0.95, { bend: 1.2 });
  k.in(at(STACK.x, 0, STACK.z), () => {
    const { r, high } = STACK;
    k.use(P.concrete).lathe([[r + 0.8, -0.3], [r + 0.8, 0.35], [0, 0.35]]);
    k.use(P.grey).lathe([[r + 0.4, 0.35], [r, 7], [r * 0.84, high], [r * 0.84 - 0.05, high], [r * 0.84 - 0.05, high - 1.5]]);
    for (const y of [12, 18, 24, 30]) k.use(P.steel).lathe([[r - 0.02, y], [r + 0.05, y + 0.01], [r + 0.05, y + 0.1], [r - 0.04, y + 0.11]]);
    ladder(k, [0, 0.4, r + 0.12], high - 1, round(Math.PI / 2));
  });
  // The hot gas gives its heat to a boiler before anything else touches it.
  k.in(along([half + 5.4, MANIFOLD.y, back - 1.6], [0, 0, 1]), () => k.use(P.jacket).lathe([[0, 0.3], [0.8, 0.5], [1.05, 1], [1.05, 9.5], [0.7, 10.1], [0, 10.2]]));
  for (const z of [back + 0.6, back + 6]) block(k, P.concrete, [half + 4.7, half + 6.1], [0, MANIFOLD.y - 0.7], [z - 0.25, z + 0.25]);
}

/** Posts, beams, stairs and walkways. */
function frame(k: Kit) {
  const { half, back } = BOX;
  const x = half + 0.95;
  const posts = [-1.1, -4.5, -7.9, back + 0.3];
  for (const z of posts) {
    for (const s of [-1, 1]) {
      k.use(FRAME).beam([s * x, 0.1, z], [s * x, HANG + 0.35, z], 0.34, 0.3, [0, 0, 1]);
      k.use(P.concrete).box([s * x, 0.05, z], [0.8, 0.4, 0.8]);
      // Stays keep the box's walls flat.
      for (let y = FLOOR + 1.2; y < ROOF; y += 2.4) k.use(FRAME).beam([s * (half + 0.33), y, z], [s * x, y, z], 0.2, 0.14);
    }
    k.use(FRAME).beam([-x, HANG + 0.2, z], [x, HANG + 0.2, z], 0.5, 0.26);
    k.beam([-x, FLOOR - 0.55, z], [x, FLOOR - 0.55, z], 0.42, 0.26);
    for (let i = 1; i < 6; i++) k.beam([-x + (2 * x * i) / 6, 0.1, z - 0.4], [-x + (2 * x * i) / 6, FLOOR - 0.75, z - 0.4], 0.28, 0.28, [0, 0, 1]);
  }
  for (const s of [-1, 1]) for (const y of [FLOOR + 1.2, FLOOR + 6, ROOF + 0.2, HANG + 0.2]) k.use(FRAME).beam([s * x, y, -0.6], [s * x, y, back], 0.26, 0.16);
  // From these beams the tubes hang.
  for (let i = 0; i < ROWS; i++) k.use(FRAME).beam([row(i), HANG - 0.13, -0.02], [row(i), HANG - 0.13, back], 0.22, 0.14);
  for (const s of [-1, 1]) for (const y of [FLOOR + 1.35, ROOF + 0.35]) {
    const [a, b] = [s * (x + 0.2), s * (x + 1.3)].sort((p, q) => p - q) as P2;
    block(k, P.grating, [a, b], [y, y + 0.03], [back, -0.6]);
    const edge = s * (x + 1.3);
    rail(k, [[s * (x + 0.2), y, -0.6], [edge, y, -0.6], [edge, y, back], [s * (x + 0.2), y, back]]);
    for (const z of posts) k.use(FRAME).beam([s * x, y - 0.12, z], [edge, y - 0.12, z], 0.16, 0.1);
  }
  ladder(k, [-(x + 1.42), 0.1, -3.2], ROOF + 0.35, [-1, 0, 0]);
  // Doors to look at the fire through, and one to climb in by.
  for (const s of [-1, 1]) for (const z of [-2.8, -6.2, -9.6]) {
    k.use(P.dark).box([s * (half + 0.36), FLOOR + 2.6, z], [0.1, 0.3, 0.3]);
    k.use(P.port).box([s * (half + 0.42), FLOOR + 2.6, z], [0.02, 0.16, 0.16]);
  }
  manway(k, [-(half + 0.32), FLOOR + 2.1, -11.2], [-1, 0, 0], 0.36);
  gauge(k, [half + 0.5, FLOOR + 1.9, -3.4], [1, 0, 0]);
  flange(k, [BOX.half + 2.2, HEADER.y, back - 1.6], [1, 0, 0], 0.27);
}

export const fired: Machine = {
  still(k) {
    box(k);
    tunnels(k);
    tubes(k);
    burners(k);
    wayOut(k);
    frame(k);
  },
  parts: {
    /** One ring of catalyst about its own axis, its edges a little round. */
    ring(k) {
      const [r, h] = [TUBES.ring / 2, RING.high / 2];
      const b = RING.hole / 2;
      const e = 0.0006;
      k.use(paint(0x8d8f88, 0.9, 0, { finish: "fired" })).lathe([[b, -h + e], [b + e, -h], [r - e, -h], [r, -h + e], [r, h - e], [r - e, h], [b + e, h], [b, h - e], [b, -h + e]], { cuts: k.detail < 1.3 ? 16 : 26 });
    },
  },
};
/** A ring is 12 mm high. The hole follows from the printed volume over surface: see `engine/src/bin/rings_poured.rs`. */
export const RING = { high: 2 * SIZE.half, hole: 2 * SIZE.inner };
