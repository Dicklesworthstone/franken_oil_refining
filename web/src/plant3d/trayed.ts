/**
 * What all towers with trays have in common: how the froth stands on a tray and in its downcomers, given its flows, and how
 * the steel round it is drawn. Every tower is sawn in half from top to bottom, and the saw cut lies at z = 0.
 */
import type { Tray } from "../crude";
import { add, anchor, CUT, mul, TAU, type Kit, type P2, type V3 } from "./bits";
import { at, paint } from "./kit";
import { flange, P, round } from "./parts";

export const STEEL = paint(0x6f6961, 0.55, 0.65, { finish: "forged" });
export const DECK = paint(0xa39d93, 0.38, 0.88, { finish: "forged" });
export const WOOL = paint(0xb9a878, 0.97, 0, { finish: "fired" });
export const GRAVITY = 9.80665;

/** From one deck to the next [m]. */
export const STEP = 0.61;
/** The weir's height, and the slot under a downcomer. */
export const WEIR = 0.05;
export const SLOT = 0.05;
export const THICK = 0.004;
export const WALL = 0.028;
export const JACKET = 0.12;

/** A shell with trays: where it stands, its inside radius, and how wide its downcomers are at the sides and in the middle. */
export interface Body {
  x: number;
  r: number;
  wing: number;
  /** Zero where the oil crosses a tray in one pass, from side to side. */
  middle: number;
}
/** One pass of froth over a deck, from where the oil lands to the weir that it leaves by. */
export interface Panel {
  from: number;
  to: number;
}
/** How far back the wall is at this place across. */
export const chord = (x: number, r: number) => Math.sqrt(Math.max(0, r * r - x * x));
/** Oil runs from the sides to the middle on every other tray, and from the middle to the sides on the rest. */
export const inward = (n: number) => n % 2 === 1;
/** The passes of tray `n`, counted from the top, across and measured from the tower's own middle. */
export function panels(b: Body, n: number): Panel[] {
  const [a, c] = [b.middle / 2, b.r - b.wing];
  if (!b.middle) return inward(n) ? [{ from: -c, to: c }] : [{ from: c, to: -c }];
  return inward(n) ? [{ from: -c, to: -a }, { from: c, to: a }] : [{ from: -a, to: -c }, { from: a, to: c }];
}
/** The downcomers that carry a tray's oil to the next: from here to here across. */
export function falls(b: Body, n: number): [number, number][] {
  const c = b.r - b.wing;
  if (!b.middle) return inward(n) ? [[c, b.r]] : [[-b.r, -c]];
  return inward(n) ? [[-b.middle / 2, b.middle / 2]] : [[-b.r, -c], [c, b.r]];
}

/* ---------- What the flows make of them ---------- */
/** The area between a chord and the wall, `wide` across [m2]. */
export const segment = (r: number, wide: number) => r * r * Math.acos((r - wide) / r) - (r - wide) * Math.sqrt(2 * r * wide - wide * wide);
/** Valves to a square meter of deck, the hole under each, and what holds it down [Pa]: 1.9 mm of steel. */
export const VALVES = { across: 0.076, along: 0.11, hole: 0.0195, disc: 0.0245, weight: 0.0019 * 7900 * GRAVITY, rest: 0.0025, open: 0.0083 };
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
/** What a tray offers its flows: deck to bubble through [m2], weir and path [m], downcomer [m2], and the slot under it [m2]. */
export interface Room {
  area: number;
  weir: number;
  width: number;
  down: number;
  slot: number;
}
export function room(b: Body, n: number): Room {
  const wings = (b.middle ? 2 : 1) * segment(b.r, b.wing);
  const all = Math.PI * b.r * b.r;
  if (!b.middle) {
    const weir = 2 * chord(b.r - b.wing, b.r);
    return { area: all - 2 * wings, weir, width: 1.9 * b.r, down: wings, slot: weir * SLOT };
  }
  const strip = 2 * (b.middle / 2) * chord(b.middle / 4, b.r) * 2;
  const weir = inward(n) ? 4 * chord(b.middle / 2, b.r) : 4 * chord(b.r - b.wing, b.r);
  return { area: all - wings - strip, weir, width: 4 * chord((b.middle / 2 + b.r - b.wing) / 2, b.r), down: inward(n) ? strip : wings, slot: weir * SLOT };
}
/** What the gas pushes with against the valves, or loses in passing them [Pa], at this speed over the deck. */
const push = (t: Tray, vapor: number) => (5.34 * t.thin * (vapor * VALVES.across * VALVES.along) ** 2) / (Math.PI * VALVES.hole ** 2) ** 2 / 2;
/**
 * `under` is the tray whose vapor comes up through the valves, where that is not about what leaves the tray itself. `drop` is
 * the pressure between this tray and the next [Pa]. Without it, it is what the gas loses in the valves and in the oil on the deck.
 */
export function wet(t: Tray, { area, weir, width, down, slot }: Room, drop?: number, under = t): Wet {
  const [gas, oil] = [(under.vapor + under.steam) / under.thin, t.liquid / t.thick];
  const vapor = gas / area;
  // Bennett, Agrawal and Cook (AIChE Journal 29, 1983, 434): how much of the froth is oil, and how much oil stands on the deck.
  const share = Math.exp(-12.55 * (vapor * Math.sqrt(t.thin / (t.thick - t.thin))) ** 0.91);
  const clear = share * (WEIR + (0.5 + 0.438 * Math.exp(-137.8 * WEIR)) * (oil / weir / share) ** (2 / 3));
  // A valve floats up once the gas pushes harder than it weighs.
  const force = push(t, vapor);
  const lost = drop ?? Math.max(force, VALVES.weight) + clear * t.thick * GRAVITY;
  // The oil in the downcomer stands against the tray's pressure drop, the oil on the next deck and the squeeze through the slot. Half of it is gas.
  const head = lost / (t.thick * GRAVITY) + clear + 0.165 * (oil / slot) ** 2;
  return { clear, froth: clear / share, backed: head / 0.5, vapor, across: oil / (clear * width), down: oil / down, lift: force > VALVES.weight ? VALVES.open : VALVES.rest };
}
/**
 * The speed at which vapor would carry the oil up with it [m/s]: Fair's chart for sieve and valve trays, in the form that
 * Lygeros and Magoulas gave it (Hydrocarbon Processing 65, 1986, 43), at the distance `STEP` between decks.
 */
export function flood(t: Tray): number {
  const flows = (t.liquid / (t.vapor + t.steam)) * Math.sqrt(t.thin / t.thick);
  return (0.0105 + 8.127e-4 * (STEP * 1000) ** 0.755 * Math.exp(-1.463 * flows ** 0.842)) * Math.sqrt((t.thick - t.thin) / t.thin);
}
/** The inside radius of a pipe that carries this much [m3/s] at this speed [m/s]. */
export const bore = (volume: number, speed: number) => Math.sqrt(volume / speed / Math.PI);

/** Where valves stand on a deck: across and back from the saw cut, as far back as `deep`. */
export function valves(from: number, to: number, deep: number, r: number): P2[] {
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
export const HALF = { from: Math.PI, to: TAU, caps: true, cut: CUT };
/** A flat plate between two places across, from the saw cut to the wall. */
export function outline(from: number, to: number, r: number): P2[] {
  const [a, b] = [Math.min(from, to), Math.max(from, to)];
  const n = Math.max(3, Math.round((b - a) * 5));
  // Around from the near edge along the wall. Where the plate ends on the wall itself, the last point is the near corner already.
  const back = Array.from({ length: n + 1 }, (_, i): P2 => [b - ((b - a) * i) / n, chord(b - ((b - a) * i) / n, r)]).filter((p) => p[1] > 1e-3);
  return [[a, 0], [b, 0], ...back];
}
const flat = (k: Kit, x: number, y: number, work: () => void) => k.in([[1, 0, 0], [0, 0, -1], [0, 1, 0], [x, y, 0]], work);
export const plate = (k: Kit, from: number, to: number, y: number, r: number, x = 0) => flat(k, x, y, () => k.plate(outline(from, to, r), -THICK, 0));
/** A downcomer's wall, or a weir: an upright plate across the tower. */
export const wall = (k: Kit, x: number, low: number, high: number, r: number, off = 0) => k.box([off + x, (low + high) / 2, -chord(x, r) / 2], [0.008, high - low, chord(x, r)]);

export const dome = (s: number, r: number) => (s / 2) * Math.sqrt(Math.max(0, 1 - (r / s) ** 2));
/** Half a shell with its two 2:1 heads, wool and jacket. */
export function shell(k: Kit, x: number, r: number, low: number, high: number) {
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
export function skirt(k: Kit, x: number, r: number, high: number) {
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
/**
 * A deck at `y` with its support ring, beams, weirs and the downcomers that hang from it over the deck at `next`, or into the
 * pool below the last one.
 */
export function deckOf(k: Kit, b: Body, n: number, y: number, next: number, last: boolean) {
  const { x, r } = b;
  const [mid, wing] = [b.middle / 2, r - b.wing];
  k.use(DECK);
  const [low, high] = [last ? next : next + SLOT, y + WEIR];
  if (!b.middle) {
    const way = inward(n) ? 1 : -1;
    plate(k, -way * r * 0.998, way * wing, y, r, x);
    wall(k, way * wing, low, high, r, x);
    return;
  }
  if (inward(n)) for (const s of [-1, 1]) plate(k, s * mid, s * (r - 0.005), y, r, x);
  else plate(k, -wing, wing, y, r, x);
  for (const w of inward(n) ? [-mid, mid] : [-wing, wing]) wall(k, w, low, high, r, x);
  k.in(at(x, 0, 0), () => {
    k.use(P.steel).lathe([[r - 0.07, y - THICK - 0.012], [r - 0.001, y - THICK - 0.012], [r - 0.001, y - THICK - 0.001], [r - 0.07, y - THICK - 0.001], [r - 0.07, y - THICK - 0.012]], HALF);
    for (const d of [0.95, 1.9, 2.75]) {
      if (d > r - 0.2) continue;
      const reach = chord(d, r) - 0.03;
      for (const [a, c] of inward(n) ? [[-reach, -mid - 0.01], [mid + 0.01, reach]] : [[-Math.min(wing - 0.01, reach), Math.min(wing - 0.01, reach)]]) if (c! - a! > 0.3) k.beam([a!, y - 0.085, -d], [c!, y - 0.085, -d], 0.14, 0.075);
    }
  });
}

/** Where a line meets a tower, a little behind the saw cut: from the wall outward. */
export const LEFT = Math.PI + 0.34;
export const RIGHT = -0.34;
export const mouth = (y: number, a: number, r: number, x = 0): V3 => add([x, y, 0], mul(round(a), r + JACKET));
export function port(k: Kit, p: V3, a: number, r: number) {
  const out = round(a);
  k.use(P.steel).rod(add(p, mul(out, -JACKET - 0.05)), add(p, mul(out, 0.32)), r);
  flange(k, add(p, mul(out, 0.32)), out, r);
}
/** A line that starts square to the wall, and turns off behind its flange. */
export function line(k: Kit, p: V3, a: number, r: number, rest: V3[], m = P.jacket) {
  port(k, p, a, r);
  k.use(m).pipe([add(p, mul(round(a), 0.32)), add(p, mul(round(a), 0.75)), ...rest], r, { bend: Math.max(0.3, r * 1.6) });
}

/** A steel frame with railed floors, for what has to stand higher than the ground: its middle, its size, and the floors' heights. */
export interface Bay {
  x: number;
  z: number;
  wide: number;
  deep: number;
  floors: number[];
}
export function bay(k: Kit, b: Bay) {
  const { z } = b;
  const [w, d] = [b.wide / 2, b.deep / 2];
  k.use(P.grey);
  for (const sx of [-1, 1]) for (const sz of [-1, 1]) {
    k.beam([b.x + sx * w, 0, z + sz * d], [b.x + sx * w, Math.max(...b.floors) + 0.1, z + sz * d], 0.3, 0.3);
    k.use(P.concrete).box([b.x + sx * w, 0.05, z + sz * d], [0.7, 0.5, 0.7]);
    k.use(P.grey);
  }
  for (const y of b.floors) {
    for (const s of [-1, 1]) {
      k.beam([b.x - w, y - 0.12, z + s * d], [b.x + w, y - 0.12, z + s * d], 0.36, 0.18);
      k.beam([b.x + s * w, y - 0.12, z - d], [b.x + s * w, y - 0.12, z + d], 0.36, 0.18);
    }
    for (let i = 1; i < 5; i++) k.beam([b.x - w + (b.wide * i) / 5, y - 0.1, z - d], [b.x - w + (b.wide * i) / 5, y - 0.1, z + d], 0.24, 0.13);
    k.use(P.grating).box([b.x, y + 0.1, z], [b.wide + 0.5, 0.03, b.deep + 0.5]);
    k.use(P.rail);
    for (const h of [0.55, 1.05]) k.pipe([[b.x - w - 0.2, y + 0.1 + h, z + d + 0.2], [b.x + w + 0.2, y + 0.1 + h, z + d + 0.2], [b.x + w + 0.2, y + 0.1 + h, z - d - 0.2], [b.x - w - 0.2, y + 0.1 + h, z - d - 0.2], [b.x - w - 0.2, y + 0.1 + h, z + d + 0.2]], 0.022, { bend: 0.06 });
    for (let i = 0; i <= 5; i++) for (const s of [-1, 1]) k.rod([b.x - w - 0.2 + ((b.wide + 0.4) * i) / 5, y + 0.1, z + s * (d + 0.2)], [b.x - w - 0.2 + ((b.wide + 0.4) * i) / 5, y + 1.15, z + s * (d + 0.2)], 0.022, { cuts: 6 });
    k.use(P.grey);
  }
}
