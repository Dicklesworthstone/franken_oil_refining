/**
 * Cuts the gas plant out of the refinery that `crude_state` of `forl-flowsheet` writes: its four towers stage by stage, every
 * pipe between them, and where each molecule leaves. `bun run state FILE` puts it into `data/gas.json`, for the page to draw.
 */
import type { Tray } from "./crude";
import type { State } from "./state";

export const SHELLS = ["absorber", "reabsorber", "desorber", "stabilizer"] as const;
export type Shell = (typeof SHELLS)[number];

/** A stage that stands beside its tower and is heated or cooled there. Heat in watts, given to the oil. */
export interface Ends {
  /** The number that FORL gives this stage, counted from the top. */
  stage: number;
  watts: number;
  kelvin: number;
  pascal: number;
  /** What it sends down or away as liquid, and what rises from it [kg/s]. */
  liquid: number;
  vapor: number;
}
export interface Tower {
  name: Shell;
  /** The number of its first tray, counted from the top. It is 2 where a condenser is stage 1. */
  first: number;
  trays: Tray[];
  condenser?: Ends;
  reboiler?: Ends;
}
/** A pipe of the plant. Its ends are places such as `absorber.7`, and empty for the world outside. */
export interface Pipe {
  name: string;
  from: string;
  to: string;
  flow: number;
  kelvin: number;
  /** The share of its weight that is gas. */
  gas: number;
}
/** One kind of molecule that comes in as gas, and where it goes, in moles an hour. */
export interface Split {
  name: string;
  enters: number;
  fuel: number;
  lpg: number;
  gasoline: number;
}
export interface Gas {
  about: string;
  towers: Tower[];
  /** The drum in which gas and gasoline settle after the compressor. */
  drum: { kelvin: number; pascal: number; watts: number };
  pipes: Pipe[];
  /** Heat taken out of the pipes on their way [W]. */
  coolers: { name: string; watts: number }[];
  split: Split[];
}

const PLANT = "GASPLANT/";
const UNITS: Record<string, string> = {
  temperature: "K", pressure: "Pa", heat: "J", gas_share: "kg/kg", liquid_density: "kg/m3", vapor_density: "kg/m3",
  liquid_flow: "kg/s", vapor_flow: "kg/s", mass_flow: "kg/s",
};

/** The gas plant in the first hour of the file. */
export function gas({ head, rows }: State): Gas {
  const step = Number(head.get("step_s")![0]![0]);
  const first = new Map(rows.filter((r) => r.time === rows[0]!.time && r.object.startsWith(PLANT)).map((r) => [`${r.object.slice(PLANT.length)} ${r.quantity}`, r]));
  const find = (object: string, quantity: string) => {
    const row = first.get(`${object} ${quantity}`);
    const unit = quantity.startsWith("amount.") ? "mol" : UNITS[quantity];
    if (row && row.unit !== unit) throw Error(`${object}: ${quantity} is in ${row.unit}, not in ${unit}`);
    return row?.value;
  };
  const get = (object: string, quantity: string, digits: number) => {
    const value = find(object, quantity);
    if (value === undefined) throw Error(`${object} has no ${quantity}`);
    return Number(value.toFixed(digits));
  };
  const watts = (object: string) => Math.round(get(object, "heat", 0) / step);

  const towers = SHELLS.map((name): Tower => {
    let stages = 0;
    while (first.has(`${name}.${stages + 1} temperature`)) stages++;
    if (!stages) throw Error(`The file has no stages of the ${name}`);
    const all = Array.from({ length: stages }, (_, i) => i + 1);
    const end = (stage: number): Ends => ({
      stage, watts: watts(`${name}.${stage}`), kelvin: get(`${name}.${stage}`, "temperature", 2), pascal: get(`${name}.${stage}`, "pressure", 0),
      liquid: get(`${name}.${stage}`, "liquid_flow", 2), vapor: get(`${name}.${stage}`, "vapor_flow", 2),
    });
    const heated = all.filter((n) => find(`${name}.${n}`, "heat") !== undefined).map(end);
    const [condenser, reboiler] = [heated.find((e) => e.watts < 0), heated.find((e) => e.watts > 0)];
    if (heated.some((e) => e !== condenser && e !== reboiler) || (condenser && condenser.stage !== 1) || (reboiler && reboiler.stage !== stages)) {
      throw Error(`The ${name} is heated or cooled in the middle, which this page cannot draw`);
    }
    const own = all.filter((n) => n !== condenser?.stage && n !== reboiler?.stage);
    return {
      name, first: own[0]!,
      trays: own.map((n): Tray => {
        const at = `${name}.${n}`;
        return {
          kelvin: get(at, "temperature", 2), pascal: get(at, "pressure", 0), liquid: get(at, "liquid_flow", 2), vapor: get(at, "vapor_flow", 2),
          steam: 0, thick: get(at, "liquid_density", 1), thin: get(at, "vapor_density", 3),
        };
      }),
      ...(condenser && { condenser }), ...(reboiler && { reboiler }),
    };
  });

  const near = (place: string) => (place === "-" ? "" : place.slice(PLANT.length));
  const pipes = head.get("inside")!.filter(([stream]) => stream!.startsWith(PLANT)).map(([stream, from, to]): Pipe => {
    const name = stream!.slice(PLANT.length);
    return { name, from: near(from!), to: near(to!), flow: get(name, "mass_flow", 3), kelvin: get(name, "temperature", 2), gas: get(name, "gas_share", 4) };
  });

  const [moles, into] = [(pipe: string, molecule: string) => find(pipe, `amount.${molecule}`) ?? 0, pipes.filter((p) => !p.from).map((p) => p.name)];
  const molecules = [...first.values()].filter((r) => r.object === `${PLANT}raw-gas` && r.quantity.startsWith("amount.")).map((r) => r.quantity.slice("amount.".length));
  const split = molecules.map((name): Split => {
    const hourly = (list: string[]) => Math.round((list.reduce((n, p) => n + moles(p, name), 0) * 3600) / step);
    return { name, enters: hourly(into), fuel: hourly(["dry-gas"]), lpg: hourly(["lpg"]), gasoline: hourly(["gasoline", "cycle-oils.cooled"]) };
  });
  return {
    about: "Written by `bun run state` from FORL's plant state. The gas plant in the first hour of the day.",
    towers,
    drum: { kelvin: get("drum", "temperature", 2), pascal: get("drum", "pressure", 0), watts: watts("drum") },
    pipes,
    coolers: [...first.keys()].filter((k) => k.startsWith("cooler.") && k.endsWith(" heat")).map((k) => k.replace(" heat", "")).map((k) => ({ name: k.slice("cooler.".length), watts: watts(k) })),
    split,
  };
}
