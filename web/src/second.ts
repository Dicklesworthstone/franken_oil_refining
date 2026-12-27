/**
 * Checks a month at the refinery without FORL. It reads a line that `refinery_month proof` printed, and it shares no code with the program that printed it. `scripts/verify/check_month.py` is
 * the same check in Python and says at length why it proves anything.
 *
 * Every number is a whole one: femtograms, cents for a ton, hours. Money is counted in femtograms times cents for a ton, and 10²¹ of those are a cent.
 * What the tanks hold at the end counts the last morning's prices, and what they held at first is taken off at the same prices.
 */
import type { Reply } from "./figure";

const TON = 10n ** 21n;

interface Tank { name: string; room_fg: bigint; opens_fg: bigint }
interface Setting { setting: string; wear_cents_h: bigint; makes_fg_h: bigint[] }
export interface Line {
  proof: bigint;
  manager: string;
  earned_cents: bigint;
  most_cents: bigint;
  crude_fg_h: bigint;
  tanks: Tank[];
  jetty_fg: bigint[];
  settings: Setting[];
  /** Cents for a ton in each tank, day by day. */
  prices: bigint[][];
  /** The hour at which a ship lands, and its hours of crude. */
  ships: [bigint, bigint][];
  /** From which hour, for how many, under which setting, and how many of them it ran. */
  ran: [bigint, bigint, bigint, bigint][];
  landed: [bigint, bigint][];
  sold: [bigint, bigint, bigint][];
  /** What a ton in each tank, and an hour of standing, shall count after each morning's sales and at the end of each day. */
  worths: bigint[][];
}
export interface Judged {
  /** What does not hold. Nothing, if the line is true. */
  wrong: string[];
  most_cents: bigint;
  moves: number;
}

const least = (...all: bigint[]) => all.reduce((a, b) => (b < a ? b : a));
const most = (...all: bigint[]) => all.reduce((a, b) => (b > a ? b : a));
const sum = (all: bigint[]) => all.reduce((a, b) => a + b, 0n);

/** The usual parser would round a number of 26 digits. */
export function parse(line: string): Line {
  const marked = line.replace(/"(?:[^"\\]|\\.)*"|-?\d+(?:[.eE][-+\d.eE]*)?/g, (part) => (part[0] === '"' ? part : `"=${part}"`));
  return JSON.parse(marked, (_, value) => (typeof value === "string" && value[0] === "=" ? BigInt(value.slice(1)) : value));
}

/** The month once more, from its moves alone: what is wrong with them, what they earned, and the same as the month tells it, which rounds three sums to a cent. */
export function replay(m: Line) {
  const held = m.tanks.map((tank) => tank.opens_fg);
  const room = m.tanks.map((tank) => tank.room_fg);
  const end = 24 * m.prices.length;
  const wrong: string[] = [];
  const check = (at: number) => held.forEach((fg, tank) => (fg < 0n || fg > room[tank]!) && wrong.push(`hour ${at}: ${m.tanks[tank]!.name} holds ${fg} fg`));
  check(0);
  const ships = m.ships.map(([hour, hours]) => [Number(hour), hours] as const);
  const lands = new Map(ships);
  if (lands.size < ships.length) wrong.push("two ships in one hour");
  let [sales, paid, wear] = [0n, 0n, 0n];
  let [free, last] = [0, -1];
  const loaded = new Map<string, bigint>();
  const moves: [at: number, kind: number, what: () => void][] = [];

  for (const [from, of, chosen, hours] of m.ran) {
    const [start, at, setting] = [Number(from), Number(from + of), Number(chosen)];
    moves.push([at, 0, () => {
      if (start !== free || of < 1n || Math.floor(start / 24) !== Math.floor((at - 1) / 24) || ships.some(([hour]) => start < hour && hour < at)) wrong.push(`hour ${start}: hours that are told twice or not at all, or go on over a ship or a morning`);
      const way = m.settings[setting];
      if (!way) throw Error(`hour ${start}: no setting ${setting}`);
      if (start % 24 && setting !== last) wrong.push(`hour ${start}: another setting, and it is no morning`);
      [free, last] = [at, setting];
      const fits = least(of, held[0]! / m.crude_fg_h, ...way.makes_fg_h.map((fg, i) => (room[i + 1]! - held[i + 1]!) / most(1n, fg)));
      if (hours !== fits) wrong.push(`hour ${start}: the refinery runs ${hours} hours of ${of}, and ${fits} fit`);
      held[0]! -= m.crude_fg_h * hours;
      way.makes_fg_h.forEach((fg, i) => (held[i + 1]! += fg * hours));
      wear += way.wear_cents_h * hours;
    }]);
  }
  for (const [hour, hours] of m.landed) {
    const at = Number(hour);
    moves.push([at, 1, () => {
      const sent = lands.get(at);
      if (sent === undefined) throw Error(`hour ${at}: crude lands, and there is no ship`);
      lands.delete(at);
      // What finds room lands, in whole hours of crude. The rest stays on the ship.
      if (hours !== least(sent, (room[0]! - held[0]!) / m.crude_fg_h)) wrong.push(`hour ${at}: ${hours} hours of crude land`);
      held[0]! += m.crude_fg_h * hours;
      paid += m.crude_fg_h * hours * m.prices[Math.floor(at / 24)]![0]!;
    }]);
  }
  for (const [hour, which, fg] of m.sold) {
    const [at, tank] = [Number(hour), Number(which)];
    moves.push([at, 2, () => {
      if (at % 24 || at < 0 || at >= end || tank < 1 || tank >= held.length) throw Error(`hour ${at}: a sale from tank ${tank}, which nobody can`);
      const all = (loaded.get(`${at} ${tank}`) ?? 0n) + fg;
      loaded.set(`${at} ${tank}`, all);
      if (fg < 0n || all > m.jetty_fg[tank]!) wrong.push(`hour ${at}: ${fg} fg sold from tank ${tank}, which nobody can`);
      held[tank]! -= fg;
      sales += fg * m.prices[at / 24]![tank]!;
    }]);
  }
  // In one hour the run ends, then a ship lands, then somebody sells.
  moves.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  for (const [at, , move] of moves) {
    move();
    check(at);
  }
  if (lands.size) wrong.push(`ships that nobody saw: ${[...lands.keys()]}`);
  if (free !== end) wrong.push(`the hours are told until ${free}, and the month has ${end}`);
  const grew = sum(m.tanks.map((tank, i) => (held[i]! - tank.opens_fg) * m.prices.at(-1)![i]!));
  return { wrong, earned: sales - paid + grew - wear * TON, told: sales / TON - paid / TON + grew / TON - wear, moves: moves.length };
}

/** What nobody can pass, by the worths on the line, in whole cents. Bad worths make it higher and never too low. */
export function bound(m: Line) {
  const [tanks, days] = [m.tanks.length, m.prices.length];
  const crude = m.crude_fg_h;
  if (m.worths.length !== 2 * days || m.worths.some((step) => step.length !== tanks + 1)) throw Error("a list of worths for each morning and each day, and one worth more than there are tanks");
  const ships = Array(days).fill(0n) as bigint[];
  let sent = m.tanks[0]!.opens_fg;
  for (const [hour, hours] of [...m.ships].sort((a, b) => Number(a[0] - b[0]))) {
    if (hour < 0n || hour >= 24 * days || hours < 1n) throw Error(`a ship with ${hours} hours of crude at hour ${hour}, which cannot be`);
    ships[Math.floor(Number(hour) / 24)]! += crude * hours;
    sent += crude * hours;
    if (sent - crude * hour > m.tanks[0]!.room_fg) throw Error(`the ship of hour ${hour} could find the crude tank full although the refinery never stood: for such ships this proves nothing`);
  }
  // What the refinery can have stood at most, as crude that it did not take.
  const room = [...m.tanks.map((tank) => tank.room_fg), BigInt(24 * days) * crude];
  const ends = [...m.prices.at(-1)!, 0n];
  let total = sum(m.tanks.map((tank, i) => tank.opens_fg * (m.worths[0]![i]! - ends[i]!)));
  m.prices.forEach((prices, day) => {
    const [morning, evening, later] = [m.worths[2 * day]!, m.worths[2 * day + 1]!, m.worths[2 * day + 2] ?? ends];
    // A morning earns at most the jetty's load times what the price is above the worth.
    for (let tank = 1; tank < tanks; tank++) total += most(0n, prices[tank]! - morning[tank]!) * m.jetty_fg[tank]!;
    // An hour earns at most what the best setting makes of it, or what standing is worth.
    const hours = m.settings.map((way) => sum(way.makes_fg_h.map((fg, i) => fg * evening[i + 1]!)) - evening[0]! * crude - way.wear_cents_h * TON);
    total += 24n * most(evening[tanks]! * crude, ...hours);
    // A ship's crude is paid and counts its worth. What stays on the ship uses hours up in which the refinery stood.
    total += ships[day]! * (evening[0]! - prices[0]! + most(0n, prices[0]! - evening[0]! - evening[tanks]!));
    // What stays in a tank earns the difference between two worths, and a tank holds at most its room.
    room.forEach((fg, tank) => (total += (most(0n, evening[tank]! - morning[tank]!) + most(0n, later[tank]! - evening[tank]!)) * fg));
  });
  return total > 0n ? (total + TON - 1n) / TON : total / TON;
}

export function judge(m: Line): Judged {
  try {
    const cents = bound(m);
    const { wrong, earned, told, moves } = replay(m);
    if (told !== m.earned_cents) wrong.push(`the moves earn ${told} cents`);
    if (cents > m.most_cents) wrong.push(`the worths prove only ${cents} cents`);
    if (earned > cents * TON) wrong.push("it earned more than anybody could: one of the two is wrong");
    return { wrong, most_cents: cents, moves };
  } catch (error) {
    return { wrong: [error instanceof Error ? error.message : String(error)], most_cents: 0n, moves: 0 };
  }
}

/** The months that the page offers, each played by FORL's planner and written down by `refinery_month proof`. */
export const PROOFS = "proof.jsonl";
/** What this check says of one of them. */
export function answer(text: string, month: number): Reply {
  const line = text.split("\n").find((line) => line.startsWith(`{"proof":${month},`));
  if (!line) return { ok: false, error: `Nobody wrote month ${month} down` };
  const from = performance.now();
  const { wrong, most_cents, moves } = judge(parse(line));
  return { ok: true, wrong, most_usd: Number(most_cents / 100n), moves, ms: performance.now() - from };
}
