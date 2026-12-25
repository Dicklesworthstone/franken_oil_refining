/**
 * Cuts the exchanger that clogs out of the file that `exchanger_state` of the page's engine writes: how the crust in its tubes
 * grows in FORL, what heat still gets through it, and what the plant's thermometers read meanwhile. `bun run state FILE` puts it
 * into `data/exchanger.json`, for the page to draw.
 */
import type { State } from "./state";

/** One day since the exchanger was cleaned. */
export interface Day {
  day: number;
  /** The crust as a resistance on the outside of the tubes [m2 K/W], and how thick that makes it [m]. */
  crust: number;
  thick: number;
  /** Heat that gets through [W], and what would without the crust. */
  heat: number;
  clean: number;
  /** The crude and the residue as they leave [K]. */
  crude: number;
  residue: number;
  /** How fast the crude goes through the tubes if they are clean [m/s]. */
  speed: number;
}
/** What the plant's own meters read over the 25 days from this one on. */
export interface Meters {
  day: number;
  crudeIn: number;
  crudeOut: number;
  residueIn: number;
  residueOut: number;
  /** [kg/s] */
  crudeFlow: number;
  residueFlow: number;
}
export interface Exchanger {
  about: string;
  shells: number;
  passes: number;
  /** Tubes in each shell, and how wide each is [m]. */
  tubes: number;
  inside: number;
  outside: number;
  /** The outer surface of all tubes [m2], as FORL set it on the first period, and the length of a tube that follows from it. */
  area: number;
  length: number;
  /** What the crust is taken to conduct [W/(m K)]. */
  conducts: number;
  days: Day[];
  meters: Meters[];
  /** The plant's crust, worked out from its thermometers by those who described it [m2 K/W]. */
  crusts: { day: number; crust: number }[];
}

/** The period that was foretold: nothing in FORL was set to it. */
export const PERIOD = "E05-P3";
/** Every so many days there is a row. */
const EVERY = 5;
/**
 * Nobody measured what this crust conducts. Its authors ran their own model with several values and found 0.2 to 0.4 W/(m K)
 * believable, by the pressure that the exchanger lost. This is the middle.
 */
export const CONDUCTS = 0.3;

/** A layer inside a tube that resists as much as this does on the tube's outside [m]. */
export const thick = (resistance: number, inside: number, outside: number) => (inside / 2) * (1 - Math.exp((-2 * CONDUCTS * resistance) / outside));

const UNITS: Record<string, string> = {
  shells: "count", passes: "count", tubes: "count", inside_diameter: "m", outside_diameter: "m", area: "m2", crust: "m2 K/W", heat: "W", clean_heat: "W", crude_in: "K", crude_out: "K",
  residue_in: "K", residue_out: "K", crude_speed: "m/s", crude_flow: "kg/s", residue_flow: "kg/s",
};

export function exchanger({ rows }: State): Exchanger {
  const all = new Map(rows.map((r) => [`${r.object} ${r.quantity}`, r]));
  const get = (object: string, quantity: string, digits = 9) => {
    const row = all.get(`${object} ${quantity}`);
    if (row?.value === undefined) throw Error(`${object} has no ${quantity}`);
    if (row.unit !== UNITS[quantity]) throw Error(`${object}: ${quantity} is in ${row.unit}, not in ${UNITS[quantity]}`);
    return Number(row.value.toFixed(digits));
  };
  const run = `EXCHANGER/${PERIOD}`;
  /** The days that a place in the file has this quantity for. */
  const days = (place: string, quantity: string) => rows.filter((r) => r.object.startsWith(`${place}@`) && r.quantity === quantity).map((r) => Number(r.object.split("@")[1]));
  const [shells, tubes, inside, outside, area] = [get("EXCHANGER", "shells"), get("EXCHANGER", "tubes"), get("EXCHANGER", "inside_diameter"), get("EXCHANGER", "outside_diameter"), get("EXCHANGER", "area", 1)];
  const solved = days(run, "crust");
  if (solved.some((d, i) => d !== i)) throw Error(`${run} leaves out a day`);
  return {
    about: "Written by `bun run state` from the file of the engine's exchanger_state. `meters` and `crusts` are the plant's own, from tests/fixtures/plant/preheat_*.tsv.",
    shells, passes: get("EXCHANGER", "passes"), tubes, inside, outside, area,
    length: Number((area / (shells * tubes * Math.PI * outside)).toFixed(3)),
    conducts: CONDUCTS,
    days: solved.filter((d) => d % EVERY === 0).map((day): Day => {
      const at = `${run}@${day}`;
      const crust = get(at, "crust", 7);
      return {
        day, crust, thick: Number(thick(crust, inside, outside).toFixed(6)), heat: get(at, "heat", 0), clean: get(at, "clean_heat", 0), crude: get(at, "crude_out", 2), residue: get(at, "residue_out", 2),
        speed: get(at, "crude_speed", 3),
      };
    }),
    meters: days(`${run}/meters`, "crude_in").map((day): Meters => {
      const at = `${run}/meters@${day}`;
      const k = (quantity: string) => get(at, quantity, 2);
      return { day, crudeIn: k("crude_in"), crudeOut: k("crude_out"), residueIn: k("residue_in"), residueOut: k("residue_out"), crudeFlow: k("crude_flow"), residueFlow: k("residue_flow") };
    }),
    crusts: days(`${run}/meters`, "crust").map((day) => ({ day, crust: get(`${run}/meters@${day}`, "crust", 6) })),
  };
}
