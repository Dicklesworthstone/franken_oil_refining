/**
 * C-101, the crude tower, sawn in half from top to bottom, with its three side strippers, its condenser and the three
 * rounds of oil that take heat out of it.
 *
 * What goes where is the refinery's own: 42 trays, the tray that each stream leaves or enters, and every flow, from
 * `data/crude.json`. The paper prints no diameter and no distance between trays. Those are chosen here (`TWIN.md`), and
 * from them and the flows follow the depth of the froth on each tray, the level in each downcomer, how far the valves lift
 * and how wide each pipe is.
 */
import tower from "../../data/crude.json";
import type { Tray } from "../crude";
import { add, anchor, CUT, mul, TAU, type Kit, type P2, type V3 } from "./bits";
import { at, paint } from "./kit";
import type { Machine } from "./machines";
import { drum, exchanger, flange, gallery, ladder, manway, P, pump, round } from "./parts";

export const TRAYS: Tray[] = tower.trays;
const STEEL = paint(0x6f6961, 0.55, 0.65, { finish: "forged" });
const DECK = paint(0xa39d93, 0.38, 0.88, { finish: "forged" });
const WOOL = paint(0xb9a878, 0.97, 0, { finish: "fired" });
const LIQUID = 9.80665;

/* ---------- Sizes that no source prints ---------- */
/** Inside of the shell, and of the strippers' [m]. */
export const R = 3.5;
export const SIDE_R = 1.0;
/** From one deck to the next. */
export const STEP = 0.61;
/** Across the downcomers: the two at the sides, the one in the middle, and a stripper's. */
const WING = 0.9;
const MIDDLE = 0.8;
const SIDE_WING = 0.32;
/** The weir's height, and the slot under a downcomer. */
export const WEIR = 0.05;
export const SLOT = 0.05;
const THICK = 0.004;
const WALL = 0.028;
const JACKET = 0.12;
/** Lowest tray, the room over the feed, and the room over the top tray. */
const SOLE = 9.4;
const FLASH = 2.4;
const CROWN = 1.7;
/** Feet of the two shells: where the straight part ends below. */
const FOOT = 6.0;

const { tray: FEED } = tower.feed;
/** Height of a tray's deck, counted from the top as the refinery counts them. */
export const deck = (n: number) => SOLE + (TRAYS.length - n) * STEP + (n < FEED ? FLASH - STEP : 0);
const TOP = deck(1) + CROWN;
/** How far back the wall is at this place across. */
export const chord = (x: number, r = R) => Math.sqrt(Math.max(0, r * r - x * x));
/** Oil runs from the sides to the middle on every other tray, and from the middle to the sides on the rest. */
export const inward = (n: number) => n % 2 === 1;

/** One pass of froth over a deck, from where the oil lands to the weir that it leaves by. */
export interface Panel {
  from: number;
  to: number;
}
export const panels = (n: number): Panel[] => {
  const [a, b] = [MIDDLE / 2, R - WING];
  return inward(n) ? [{ from: -b, to: -a }, { from: b, to: a }] : [{ from: -a, to: -b }, { from: a, to: b }];
};
/** The downcomers that carry a tray's oil to the next: from here to here across. */
export const falls = (n: number): [number, number][] => (inward(n) ? [[-MIDDLE / 2, MIDDLE / 2]] : [[-R, -(R - WING)], [R - WING, R]]);

/* ---------- What the flows make of them ---------- */
const segment = (r: number, wide: number) => r * r * Math.acos((r - wide) / r) - (r - wide) * Math.sqrt(2 * r * wide - wide * wide);
/** Valves to a square meter of deck, the hole under each, and what holds it down [Pa]: 1.9 mm of steel. */
const VALVES = { across: 0.076, along: 0.11, hole: 0.0195, disc: 0.0245, weight: 0.0019 * 7900 * LIQUID, rest: 0.0025, open: 0.0083 };
export interface Wet {
  /** Clear oil that the tray holds, and the froth that the vapor blows it up to [m]. */
  clear: number;
  froth: number;
  /** Level of the froth in the downcomer over the next deck [m]. */
  backed: number;
  /** Speeds [m/s]: vapor between the trays, oil over the deck, oil down the downcomer. */
  vapor: number;
  across: number;
  down: number;
  /** How far the valves stand off the deck [m]. */
  lift: number;
}
/** The horn over the feed's tray: how far it stands in from the wall, its lip over that deck, and its height [m]. */
export const HORN = { deep: 0.62, lip: 1.13, high: 0.84, from: Math.PI + Math.acos((R - WING) / R) + 0.02 };
/** `under` is the tray whose vapor comes up through the valves, where that is not about what leaves the tray itself. */
function wet(t: Tray, area: number, weir: number, width: number, down: number, slot: number, drop: number, under = t): Wet {
  const [gas, oil] = [(under.vapor + under.steam) / under.thin, t.liquid / t.thick];
  const vapor = gas / area;
  // Bennett, Agrawal and Cook (AIChE Journal 29, 1983, 434): how much of the froth is oil, and how much oil stands on the deck.
  const share = Math.exp(-12.55 * (vapor * Math.sqrt(t.thin / (t.thick - t.thin))) ** 0.91);
  const clear = share * (WEIR + (0.5 + 0.438 * Math.exp(-137.8 * WEIR)) * (oil / weir / share) ** (2 / 3));
  // The oil in the downcomer stands against the tray's pressure drop, the oil on the next deck and the squeeze through the slot. Half of it is gas.
  const head = drop / (t.thick * LIQUID) + clear + 0.165 * (oil / slot) ** 2;
  // A valve floats up once the gas pushes harder than it weighs.
  const push = (5.34 * t.thin * (vapor * VALVES.across * VALVES.along) ** 2) / (Math.PI * VALVES.hole ** 2) ** 2 / 2;
  return { clear, froth: clear / share, backed: head / 0.5, vapor, across: oil / (clear * width), down: oil / down, lift: push > VALVES.weight ? VALVES.open : VALVES.rest };
}
const drops = (list: Tray[], i: number) => (list[Math.min(i + 1, list.length - 1)]!.pascal - list[Math.min(i, list.length - 2)]!.pascal);
export const WET: Wet[] = TRAYS.map((t, i) => {
  const wings = 2 * segment(R, WING);
  const strip = 2 * (MIDDLE / 2) * chord(MIDDLE / 4) * 2;
  const weir = inward(i + 1) ? 4 * chord(MIDDLE / 2) : 4 * chord(R - WING);
  return wet(t, Math.PI * R * R - wings - strip, weir, 4 * chord((MIDDLE / 2 + R - WING) / 2), inward(i + 1) ? strip : wings, weir * SLOT, drops(TRAYS, i), i + 1 === FEED ? TRAYS[FEED] : t);
});
/** The inside radius of a pipe that carries this much [m3/s] at this speed [m/s]. */
const bore = (volume: number, speed: number) => Math.sqrt(volume / speed / Math.PI);
const oil = (flow: number) => flow / 700;

/* ---------- Strippers: three in one shell, each lower than the tray that feeds it ---------- */
export const SIDE_X = R + 3.75;
export interface Stripper {
  name: string;
  from: number;
  back: number;
  /** Decks from the top one down, the heads above and below, and the level of the product. */
  decks: number[];
  top: number;
  foot: number;
  level: number;
  trays: Tray[];
  wet: Wet[];
}
let above = Infinity;
export const SIDES: Stripper[] = tower.sides.map((s) => {
  // Low enough for its oil to run down to it, and clear of the stripper above.
  const top = Math.min(deck(s.from) - 0.55, above - 1.7);
  const decks = s.trays.map((_, i) => top - 1.0 - i * STEP);
  const foot = decks.at(-1)! - 1.75;
  above = foot;
  const area = Math.PI * SIDE_R ** 2;
  const wing = segment(SIDE_R, SIDE_WING);
  const weir = 2 * chord(SIDE_R - SIDE_WING, SIDE_R);
  // The file gives the three strippers one pressure for all their trays, so their drop is taken to be the tower's.
  const drop = drops(TRAYS, s.from - 1);
  return { name: s.name, from: s.from, back: s.back, decks, top, foot, level: foot + 0.95, trays: s.trays, wet: s.trays.map((t) => wet(t, area - 2 * wing, weir, 1.9 * SIDE_R, wing, weir * SLOT, drop)) };
});
/** A stripper's oil runs to the right on every other tray. */
export const sideways = (i: number) => (i % 2 === 0 ? 1 : -1);
export const sidePanel = (i: number): Panel => ({ from: -sideways(i) * (SIDE_R - SIDE_WING), to: sideways(i) * (SIDE_R - SIDE_WING) });
/** Oil that stands in the tower's own foot, waiting for the pump. */
export const SUMP = SOLE - 1.5;

/** Where valves stand on a deck: across and back from the saw cut, as far back as `deep`. */
export function valves(from: number, to: number, deep: number, r = R): P2[] {
  const [a, b] = [Math.min(from, to) + 0.09, Math.max(from, to) - 0.09];
  const [n, spots] = [Math.floor((b - a) / VALVES.along), [] as P2[]];
  for (let j = 0; (j + 0.5) * VALVES.across < deep; j++) {
    for (let i = 0; i <= n; i++) {
      const x = a + (b - a - n * VALVES.along) / 2 + (i + (j % 2) / 2) * VALVES.along;
      const z = (j + 0.5) * VALVES.across;
      if (x < b && z < chord(x, r) - 0.12) spots.push([x, -z]);
    }
  }
  return spots;
}

/* ---------- Drawing ---------- */
const HALF = { from: Math.PI, to: TAU, caps: true, cut: CUT };
/** A flat plate between two places across, from the saw cut to the wall. */
export function outline(from: number, to: number, r: number): P2[] {
  const [a, b] = [Math.min(from, to), Math.max(from, to)];
  const n = Math.max(3, Math.round((b - a) * 5));
  // Around from the near edge along the wall. Where the plate ends on the wall itself, the last point is the near corner already.
  const back = Array.from({ length: n + 1 }, (_, i): P2 => [b - ((b - a) * i) / n, chord(b - ((b - a) * i) / n, r)]).filter((p) => p[1] > 1e-3);
  return [[a, 0], [b, 0], ...back];
}
const flat = (k: Kit, x: number, y: number, work: () => void) => k.in([[1, 0, 0], [0, 0, -1], [0, 1, 0], [x, y, 0]], work);
const plate = (k: Kit, from: number, to: number, y: number, r: number, x = 0) => flat(k, x, y, () => k.plate(outline(from, to, r), -THICK, 0));
/** A downcomer's wall, or a weir: an upright plate across the tower. */
const wall = (k: Kit, x: number, low: number, high: number, r: number, off = 0) => k.box([off + x, (low + high) / 2, -chord(x, r) / 2], [0.008, high - low, chord(x, r)]);

const dome = (s: number, r: number) => (s / 2) * Math.sqrt(Math.max(0, 1 - (r / s) ** 2));
/** Half a shell with its two 2:1 heads, wool and jacket. */
function shell(k: Kit, x: number, r: number, low: number, high: number) {
  k.in(at(x, 0, 0), () => {
    const line = (s: number): P2[] => {
      const n = 16;
      const bow = Array.from({ length: n + 1 }, (_, i) => s * Math.sin((i / n) * (Math.PI / 2)));
      return [...bow.map((q): P2 => [q, low - dome(s, q)]), ...[...bow].reverse().map((q): P2 => [q, high + dome(s, q)])];
    };
    const out = line(r + WALL);
    k.use(STEEL).lathe([...out, ...line(r).reverse(), out[0]!], HALF);
    k.use(WOOL).lathe([...line(r + JACKET), ...line(r + WALL + 0.002).reverse(), line(r + JACKET)[0]!], { ...HALF, cut: WOOL });
    k.use(P.jacket).lathe(line(r + JACKET + 0.002), { from: HALF.from, to: HALF.to });
    const s = r + JACKET;
    for (let y = low + 0.6; y < high; y += 1.2) k.use(P.band).lathe([[s + 0.002, y - 0.02], [s + 0.01, y - 0.016], [s + 0.01, y + 0.016], [s + 0.002, y + 0.02]], { from: HALF.from, to: HALF.to });
  });
}
function skirt(k: Kit, x: number, r: number, high: number) {
  const s = r + WALL;
  k.in(at(x, 0, 0), () => {
    k.use(P.grey).lathe([[s, 0.03], [s + 0.02, 0.03], [s + 0.02, high], [s, high], [s, 0.03]], HALF);
    k.use(P.steel).lathe([[s - 0.12, 0], [s + 0.24, 0], [s + 0.24, 0.04], [s - 0.12, 0.04], [s - 0.12, 0]], HALF);
    const n = Math.round(r * 12);
    for (let i = 0; i < n; i++) {
      const a = Math.PI * (1 + (i + 0.5) / n);
      anchor(k, Math.cos(a) * (s + 0.14), 0.04, Math.sin(a) * (s + 0.14), 0.032);
    }
    k.use(P.concrete).lathe([[s + 0.6, -0.3], [s + 0.6, -0.04], [s + 0.56, 0], [0, 0]]);
  });
}
/** A deck with its support ring, beams, weirs and the downcomers that hang from it. */
function tray(k: Kit, n: number) {
  const y = deck(n);
  const next = n < TRAYS.length ? deck(n + 1) : SUMP - 0.35;
  const [mid, wing] = [MIDDLE / 2, R - WING];
  k.use(DECK);
  if (inward(n)) for (const s of [-1, 1]) plate(k, s * mid, s * (R - 0.005), y, R);
  else plate(k, -wing, wing, y, R);
  const [low, high] = [next + SLOT, y + WEIR];
  for (const x of inward(n) ? [-mid, mid] : [-wing, wing]) wall(k, x, n < TRAYS.length ? low : next, high, R);
  k.use(P.steel).lathe([[R - 0.07, y - THICK - 0.012], [R - 0.001, y - THICK - 0.012], [R - 0.001, y - THICK - 0.001], [R - 0.07, y - THICK - 0.001], [R - 0.07, y - THICK - 0.012]], HALF);
  for (const d of [0.95, 1.9, 2.75]) {
    const reach = chord(d) - 0.03;
    for (const [a, b] of inward(n) ? [[-reach, -mid - 0.01], [mid + 0.01, reach]] : [[-Math.min(wing - 0.01, reach), Math.min(wing - 0.01, reach)]]) if (b! - a! > 0.3) k.beam([a!, y - 0.085, -d], [b!, y - 0.085, -d], 0.14, 0.075);
  }
}
function stripper(k: Kit, s: Stripper) {
  s.decks.forEach((y, i) => {
    const way = sideways(i);
    const edge = SIDE_R - SIDE_WING;
    k.use(DECK);
    plate(k, -way * SIDE_R * 0.998, way * edge, y, SIDE_R, SIDE_X);
    wall(k, way * edge, i < s.decks.length - 1 ? s.decks[i + 1]! + SLOT : s.level - 0.25, y + WEIR, SIDE_R, SIDE_X);
  });
}

/** Where a line meets the tower or the strippers: from the wall outward, a little behind the saw cut. */
const LEFT = Math.PI + 0.34;
const RIGHT = -0.34;
const mouth = (y: number, a: number, r = R, x = 0): V3 => add([x, y, 0], mul(round(a), r + JACKET));
function port(k: Kit, p: V3, a: number, r: number) {
  const out = round(a);
  k.use(P.steel).rod(add(p, mul(out, -JACKET - 0.05)), add(p, mul(out, 0.32)), r);
  flange(k, add(p, mul(out, 0.32)), out, r);
}
/** A line that starts square to the wall, and turns off behind its flange. */
function line(k: Kit, p: V3, a: number, r: number, rest: V3[], m = P.jacket) {
  port(k, p, a, r);
  k.use(m).pipe([add(p, mul(round(a), 0.32)), add(p, mul(round(a), 0.75)), ...rest], r, { bend: Math.max(0.3, r * 1.6) });
}
/** The floor that oil is pumped and cooled on, and the frame with the condensers over the drum that they drain into. */
const BAY = { x: -12.2, wide: 7.2, z: -3.4, deep: 5, drum: 4.4, top: 9.2 };

function rounds(k: Kit) {
  tower.rounds.forEach((o, i) => {
    const r = bore(oil(o.flow), 1.6);
    const z = 1.0 + 2.6 * i;
    const [down, up] = [-(R + 1.15 + 0.95 * i), -(R + 1.6 + 0.95 * i)];
    const x = -8.4;
    pump(k, x, z, 0, 1.0);
    const from = deck(o.from) - 0.3;
    // A side downcomer is drained through the wall next to it, the middle one through the wall behind it.
    const start = inward(o.from) ? -Math.PI / 2 : LEFT;
    const p = mouth(from, start);
    const lane = -0.9 - 0.5 * i;
    const way: V3[] = inward(o.from) ? [[down, from, -(R + JACKET + 0.75)], [down, from, lane]] : [[down, from, p[2] - 0.27]];
    line(k, p, start, r, [...way, [down, 0.86, way.at(-1)![2]], [down, 0.86, z], [x + 1.28, 0.86, z]]);
    // From the pump through the cooler, and up to the tray that it goes back to.
    const shellR = Math.max(0.42, Math.sqrt(o.watts / 13e6) * 0.62);
    const c: V3 = [x - 5.4, 1.9, z];
    exchanger(k, c[0], c[1], c[2], shellR, 6);
    k.use(P.jacket).pipe([[x + 0.8, 1.5, z + 0.31], [x + 0.8, 3.5, z + 0.31], [c[0] - 2, 3.5, z + 0.31], [c[0] - 2, 3.5, z], [c[0] - 2, c[1] + shellR + 0.2, z]], r * 0.86, { bend: 0.34 });
    const back = deck(o.back) + 0.4;
    const q = mouth(back, LEFT);
    k.pipe([[c[0] + 2.3, c[1] - shellR - 0.18, z], [c[0] + 2.3, 0.45, z], [c[0] + 2.3, 0.45, z + 0.95], [x + 2.2, 0.45, z + 0.95], [x + 2.2, 4.1 + 0.55 * i, z + 0.95], [up, 4.1 + 0.55 * i, z + 0.95], [up, 4.1 + 0.55 * i, q[2] - 0.27 - 0.4 * i], [up, back, q[2] - 0.27 - 0.4 * i], add(q, mul(round(LEFT), 0.75)), add(q, mul(round(LEFT), 0.32))], r * 0.86, { bend: 0.34 });
    port(k, q, LEFT, r * 0.86);
    // Inside, a pipe with slots along its foot spreads it: along the side where the tray is fed from there, or across to the middle.
    k.use(DECK);
    if (inward(o.back)) {
      const [x, turn] = [R - WING / 2, 0.36];
      const ring = Array.from({ length: 13 }, (_, j): V3 => { const a = Math.PI + turn + ((Math.PI - 2 * turn) * j) / 12; return [Math.cos(a) * 3.2, back, Math.sin(a) * 3.2]; });
      k.pipe([[-x, back, -0.22], [-x, back, -0.8], ...ring, [x, back, -0.8], [x, back, -0.22]], r * 0.55, { bend: 0.2 });
    }
    else k.pipe([[-(chord(1.15) + 0.02), back, -1.15], [0, back, -1.15], [0, back, -0.3]], r * 0.7, { bend: 0.3 });
  });
}
function overhead(k: Kit) {
  const top = TRAYS[0]!;
  const r = bore((top.vapor + top.steam) / top.thin, 20);
  const crown = TOP + dome(R + JACKET, r);
  const [x, y] = [-(R + 1.9), BAY.top + 3.4];
  const { z } = BAY;
  k.use(P.steel).rod([0, TOP + dome(R, r) - 0.05, 0], [0, crown + 0.5, 0], r);
  flange(k, [0, crown + 0.5, 0], [0, 1, 0], r);
  k.use(P.jacket).pipe([[0, crown + 0.5, 0], [0, crown + 2, 0], [x, crown + 2, 0], [x, crown + 2, z], [x, y, z], [BAY.x + 1.9, y, z]], r, { bend: r * 1.5 });
  // Two condensers side by side, over the drum where water and naphtha part.
  for (const s of [-1, 1]) {
    exchanger(k, BAY.x, BAY.top + 1.35, z + s * 1.15, 0.74, 6.1, 0, BAY.top + 0.12);
    k.use(P.jacket).pipe([[BAY.x + 2.2, y, z], [BAY.x - 2.05, y, z], [BAY.x - 2.05, y, z + s * 1.15], [BAY.x - 2.05, BAY.top + 1.35 + 0.9, z + s * 1.15]], r * 0.68, { bend: r });
    k.pipe([[BAY.x + 2.35, BAY.top + 0.4, z + s * 1.15], [BAY.x + 2.35, BAY.drum + 3.3, z + s * 1.15], [BAY.x + 2.35, BAY.drum + 3.3, z], [BAY.x + 2.35, BAY.drum + 2.4, z]], 0.24, { bend: 0.3 });
  }
  drum(k, { x: BAY.x, y: BAY.drum + 1.75, z, r: 1.15, long: 5.6, boot: 0.42, tops: [[-1.9, 0.2], [2.35, 0.26]], floor: BAY.drum + 0.12 });
  // Reflux: from the drum to its pump, and back over the top tray.
  const pipe = bore(oil(tower.condenser.reflux), 1.6);
  const q = mouth(deck(1) + 0.95, LEFT + 0.45);
  const up = -(R + 0.95);
  pump(k, BAY.x + 1.2, z, 0, 0.9);
  k.use(P.jacket).pipe([[BAY.x + 1, BAY.drum + 0.55, z + 0.9], [BAY.x + 1, 2.6, z + 0.9], [BAY.x + 3.4, 2.6, z + 0.9], [BAY.x + 3.4, 0.78, z + 0.9], [BAY.x + 3.4, 0.78, z], [BAY.x + 2.36, 0.78, z]], pipe, { bend: 0.3 });
  k.pipe([[BAY.x + 1.92, 1.36, z + 0.28], [BAY.x + 1.92, 3.4, z + 0.28], [up, 3.4, z + 0.28], [up, q[1], z + 0.28], add(q, mul(round(LEFT + 0.45), 0.75)), add(q, mul(round(LEFT + 0.45), 0.32))], pipe, { bend: 0.34 });
  port(k, q, LEFT + 0.45, pipe);
  // Inside, it runs across and down over both landing places of the top tray.
  k.use(DECK).pipe([[-2.78, q[1] - 0.5, -1.55], [-2.78, q[1], -1.55], [2.78, q[1], -1.55], [2.78, q[1] - 0.5, -1.55]], pipe * 0.7, { bend: 0.2 });
  k.rod(add(q, mul(round(LEFT + 0.45), -JACKET)), [-2.2, q[1], -1.55], pipe * 0.8);
  // The frame.
  const [w, d] = [BAY.wide / 2, BAY.deep / 2];
  k.use(P.grey);
  for (const sx of [-1, 1]) for (const sz of [-1, 1]) {
    k.beam([BAY.x + sx * w, 0, z + sz * d], [BAY.x + sx * w, BAY.top + 0.1, z + sz * d], 0.3, 0.3);
    k.use(P.concrete).box([BAY.x + sx * w, 0.05, z + sz * d], [0.7, 0.5, 0.7]);
    k.use(P.grey);
  }
  for (const y of [BAY.drum, BAY.top]) {
    for (const s of [-1, 1]) {
      k.beam([BAY.x - w, y - 0.12, z + s * d], [BAY.x + w, y - 0.12, z + s * d], 0.36, 0.18);
      k.beam([BAY.x + s * w, y - 0.12, z - d], [BAY.x + s * w, y - 0.12, z + d], 0.36, 0.18);
    }
    for (let i = 1; i < 5; i++) k.beam([BAY.x - w + (BAY.wide * i) / 5, y - 0.1, z - d], [BAY.x - w + (BAY.wide * i) / 5, y - 0.1, z + d], 0.24, 0.13);
    k.use(P.grating).box([BAY.x, y + 0.1, z], [BAY.wide + 0.5, 0.03, BAY.deep + 0.5]);
    k.use(P.rail);
    for (const h of [0.55, 1.05]) k.pipe([[BAY.x - w - 0.2, y + 0.1 + h, z + d + 0.2], [BAY.x + w + 0.2, y + 0.1 + h, z + d + 0.2], [BAY.x + w + 0.2, y + 0.1 + h, z - d - 0.2], [BAY.x - w - 0.2, y + 0.1 + h, z - d - 0.2], [BAY.x - w - 0.2, y + 0.1 + h, z + d + 0.2]], 0.022, { bend: 0.06 });
    for (let i = 0; i <= 5; i++) for (const s of [-1, 1]) k.rod([BAY.x - w - 0.2 + ((BAY.wide + 0.4) * i) / 5, y + 0.1, z + s * (d + 0.2)], [BAY.x - w - 0.2 + ((BAY.wide + 0.4) * i) / 5, y + 1.15, z + s * (d + 0.2)], 0.022, { cuts: 6 });
    k.use(P.grey);
  }
}
function sides(k: Kit) {
  SIDES.forEach((s, i) => {
    shell(k, SIDE_X, SIDE_R, s.foot, s.top);
    stripper(k, s);
    const side = tower.sides[i]!;
    const r = bore(oil(side.draw), 0.9);
    const p = mouth(deck(s.from) - 0.3, inward(s.from) ? -Math.PI / 2 : RIGHT);
    const inlet = mouth(s.decks[0]! + 0.45, Math.PI - RIGHT, SIDE_R, SIDE_X);
    const mid = R + 0.95;
    // Down to the stripper by its own weight.
    const way: V3[] = inward(s.from) ? [[mid, p[1], -(R + JACKET + 0.75)], [mid, p[1], inlet[2] - 0.2]] : [];
    line(k, p, inward(s.from) ? -Math.PI / 2 : RIGHT, r, [...way, [mid, way.length ? p[1] : p[1] - 0.05, inlet[2] - 0.2], [mid, inlet[1], inlet[2] - 0.2], add(inlet, mul(round(Math.PI - RIGHT), 0.32))]);
    port(k, inlet, Math.PI - RIGHT, r);
    // Vapor goes back over the head.
    const gas = s.trays[0]!;
    const g = Math.max(0.11, bore((gas.vapor + gas.steam) / gas.thin, 16));
    const crown = s.top + dome(SIDE_R + JACKET, g);
    const back = mouth(deck(s.back) + 0.36, RIGHT - 0.42);
    k.use(P.steel).rod([SIDE_X, s.top + dome(SIDE_R, g) - 0.04, 0], [SIDE_X, crown + 0.12, 0], g);
    flange(k, [SIDE_X, crown + 0.12, 0], [0, 1, 0], g);
    port(k, back, RIGHT - 0.42, g);
    k.use(P.jacket).pipe([[SIDE_X, crown + 0.12, 0], [SIDE_X, crown + 0.5 + g, 0], [SIDE_X, crown + 0.5 + g, back[2] - 0.7], [mid + 0.75, crown + 0.5 + g, back[2] - 0.7], [mid + 0.75, back[1], back[2] - 0.7], add(back, mul(round(RIGHT - 0.42), 0.75)), add(back, mul(round(RIGHT - 0.42), 0.32))], g, { bend: g * 1.6 });
    // Steam in under the lowest tray, and the product out of the foot to its pump.
    const steam = mouth(s.decks.at(-1)! - 0.42, RIGHT, SIDE_R, SIDE_X);
    const x = SIDE_X + 2.2 + 0.55 * i;
    line(k, steam, RIGHT, 0.07, [[x, steam[1], steam[2] - 0.25], [x, 2.2, steam[2] - 0.25]], P.galvanised);
    const out = bore(oil(tower.products.find((q) => q.name === s.name)!.flow), 1.0);
    const low = mouth(s.foot + 0.12, RIGHT - 0.5, SIDE_R, SIDE_X);
    const z = -1.6 + 2.4 * i;
    line(k, low, RIGHT - 0.5, out, [[x + 0.35, low[1], low[2] - 0.35], [x + 0.35, 0.72, low[2] - 0.35], [x + 0.35, 0.72, z], [SIDE_X + 5.62, 0.72, z]]);
    pump(k, SIDE_X + 6.7, z, Math.PI, 0.84);
  });
  // The light diesel goes from its tray straight to its pump, behind the strippers.
  const plain = tower.products.find((q) => q.name === "light_diesel")!;
  const r = bore(oil(plain.flow), 1.0);
  const p = mouth(deck(plain.tray!) - 0.3, RIGHT - 0.3);
  line(k, p, RIGHT - 0.3, r, [[R + 0.95, p[1], -4], [R + 0.95, 0.72, -4], [SIDE_X + 5.62, 0.72, -4]]);
  pump(k, SIDE_X + 6.7, -4, Math.PI, 0.84);
  // Between one stripper and the next the shell runs on as a skirt.
  k.in(at(SIDE_X, 0, 0), () => {
    k.use(P.grey);
    for (const [low, high] of SIDES.slice(1).map((s, i): [number, number] => [s.top, SIDES[i]!.foot])) k.lathe([[SIDE_R + WALL, low], [SIDE_R + WALL + 0.02, low], [SIDE_R + WALL + 0.02, high], [SIDE_R + WALL, high], [SIDE_R + WALL, low]], HALF);
  });
  skirt(k, SIDE_X, SIDE_R, SIDES.at(-1)!.foot);
}

export const crudeTower: Machine = {
  still(k) {
    shell(k, 0, R, FOOT, TOP);
    skirt(k, 0, R, FOOT);
    for (let n = 1; n <= TRAYS.length; n++) tray(k, n);
    // The feed comes in between two trays through a horn along the wall that throws its liquid down.
    const gas = tower.feed.flow * tower.feed.vapor / TRAYS[FEED - 1]!.thin;
    const r = bore(gas, 45);
    const y = deck(FEED) + HORN.lip + HORN.high / 2;
    const p = mouth(y, HORN.from + 0.24);
    line(k, p, HORN.from + 0.24, r, [[-(R + 1.7), y, p[2] - 0.5], [-(R + 1.7), y, -6.6], [-16.5, y, -6.6]]);
    const [near, low, high] = [R - HORN.deep, deck(FEED) + HORN.lip, deck(FEED) + HORN.lip + HORN.high];
    k.use(DECK).lathe([[near, low], [near, high], [R - 0.014, high], [R - 0.014, high - 0.006], [near + 0.006, high - 0.006], [near + 0.006, low], [near, low]], { from: HORN.from, to: 3 * Math.PI - HORN.from, caps: true });
    // Steam under the lowest tray, and what never boiled out of the foot.
    const steam = mouth(SOLE - 0.7, RIGHT);
    line(k, steam, RIGHT, bore(TRAYS.at(-1)!.steam / 1.1, 25), [[R + 1.3, SOLE - 0.7, steam[2] - 0.3], [R + 1.3, 0.6, steam[2] - 0.3]], P.galvanised);
    const heavy = bore(tower.products.find((q) => q.name === "residue")!.flow / 780, 0.9);
    k.use(P.jacket).pipe([[0, FOOT - dome(R, 0) - 0.02, -0.02], [0, 2.9, -0.02], [0, 2.9, -R - 2.4], [6, 2.9, -R - 2.4]], heavy, { bend: 0.5 });
    flange(k, [0, 3.7, -0.02], [0, 1, 0], heavy);
    rounds(k);
    overhead(k);
    sides(k);
    // Platforms and ladders on the side that is still whole, and the doors that they lead to.
    const yard = { k, lamps: [] };
    const floors = [deck(FEED) + 0.7, deck(26), deck(13), TOP - 0.2];
    for (const h of floors) gallery(yard, 0, 0, h, R + JACKET + 0.06, R + JACKET + 1.05, Math.PI * 1.3, Math.PI * 1.7);
    for (const h of floors.slice(0, 3)) manway(k, mouth(h + 0.95, Math.PI * 1.5 - 0.18), round(Math.PI * 1.5 - 0.18));
    let foot = 0;
    floors.forEach((h, i) => {
      const a = Math.PI * (i % 2 ? 1.36 : 1.64);
      ladder(k, add([0, foot, 0], mul(round(a), R + JACKET)), h, round(a));
      foot = h;
    });
  },
  parts: {
    /** A valve: a disc on three legs that hang through its hole. */
    valve(k) {
      const { disc } = VALVES;
      k.use(DECK).lathe([[disc, 0], [disc, 0.0016], [disc * 0.86, 0.0022], [0, 0.0022]], { cuts: 10 });
    },
  },
};
