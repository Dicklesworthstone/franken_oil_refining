/**
 * Cuts the steam reformer's tubes out of the file that `tubes_state` of the page's engine writes: the furnace as its paper prints
 * it, and what FORL makes of the gas on the way down. `bun run state FILE` puts it into `data/tubes.json`, for the page to draw.
 */
import type { State } from "./state";

/** One depth below the top of the heated tubes. */
export interface Depth {
  down: number;
  kelvin: number;
  /** The inner side of the tube's wall. */
  metal: number;
  /** How much of the methane has been turned by now, and how much of the gas is hydrogen once its steam is taken out. */
  turned: number;
  hydrogen: number;
  /** Heat through a square meter of the inner wall [W/m2], and what all tubes have taken up so far [W]. */
  flux: number;
  heat: number;
  /** The share of the catalyst that would do, if the gas got to all of it at once. */
  works: number;
  /** How fast the gas goes between the rings [m/s], and how long it has been in the tube [s]. */
  speed: number;
  seconds: number;
  pascal: number;
}
/** The gas at the end of the tubes: how hot, and what is in it without its steam. */
export interface End {
  kelvin: number;
  methane: number;
  monoxide: number;
  dioxide: number;
}
export interface Tubes {
  about: string;
  /** How many, and how long, wide and thick each is [m]. */
  count: number;
  length: number;
  inside: number;
  outside: number;
  /** The width of a ring of catalyst [m], and the mass of all of them [kg]. */
  ring: number;
  catalyst: number;
  /** Fuel [kmol/h]. */
  fuel: number;
  /** What comes in [kmol/h], and the temperature of the outer wall [K]. */
  methane: number;
  steam: number;
  wall: number;
  measured: End;
  solved: End;
  /** The plant ran with hotter walls and then with cooler ones. */
  walls: { wall: number; measured: number; solved: number }[];
  depths: Depth[];
}

const UNITS: Record<string, string> = {
  tubes: "count", length: "m", inside_diameter: "m", outside_diameter: "m", ring_diameter: "m", catalyst: "kg", fuel: "kmol/h", wall: "K", temperature: "K", metal: "K",
  pressure: "Pa", heat: "W", flux: "W/m2", gas_speed: "m/s", seconds: "s",
  methane: "kmol/h", carbon_monoxide: "kmol/h", carbon_dioxide: "kmol/h", hydrogen: "kmol/h", steam: "kmol/h", nitrogen: "kmol/h",
  methane_dry: "mol/mol", carbon_monoxide_dry: "mol/mol", carbon_dioxide_dry: "mol/mol",
};
const GASES = ["methane", "carbon_monoxide", "carbon_dioxide", "hydrogen", "nitrogen"] as const;

export function tubes({ rows }: State): Tubes {
  const all = new Map(rows.map((r) => [`${r.object} ${r.quantity}`, r]));
  const get = (object: string, quantity: string, digits = 9) => {
    const row = all.get(`${object} ${quantity}`);
    if (row?.value === undefined) throw Error(`${object} has no ${quantity}`);
    const unit = UNITS[quantity] ?? "1";
    if (row.unit !== unit) throw Error(`${object}: ${quantity} is in ${row.unit}, not in ${unit}`);
    return Number(row.value.toFixed(digits));
  };
  const to = (x: number, digits: number) => Number(x.toFixed(digits));
  const places = (run: string) => rows.filter((r) => r.object.startsWith(`${run}@`) && r.quantity === "temperature").map((r) => r.object);
  const dry = (at: string, gas: (typeof GASES)[number]) => get(at, gas) / GASES.reduce((sum, g) => sum + get(at, g), 0);
  const run = "TUBES/design";
  const list = places(run);
  const [first, last] = [list[0]!, list.at(-1)!];
  const carbon = (at: string) => get(at, "methane") + get(at, "carbon_monoxide") + get(at, "carbon_dioxide");
  const depths = list.map((at): Depth => {
    if (Math.abs(carbon(at) / carbon(first) - 1) > 1e-6) throw Error(`${at} has lost some of its carbon`);
    return {
      down: Number(at.split("@")[1]), kelvin: get(at, "temperature", 2), metal: get(at, "metal", 2), turned: to(1 - get(at, "methane") / get(first, "methane"), 5), hydrogen: to(dry(at, "hydrogen"), 5),
      flux: get(at, "flux", 0), heat: get(at, "heat", 0), works: get(at, "effectiveness", 5), speed: get(at, "gas_speed", 4), seconds: get(at, "seconds", 4), pascal: get(at, "pressure", 0),
    };
  });
  return {
    about: "Written by `bun run state` from the file of the engine's tubes_state. `measured` is the plant's own, from tests/fixtures/plant/figures.tsv.",
    count: get("TUBES", "tubes"), length: get("TUBES", "length"), inside: get("TUBES", "inside_diameter"), outside: get("TUBES", "outside_diameter"), ring: get("TUBES", "ring_diameter"),
    catalyst: get("TUBES", "catalyst"), fuel: get("TUBES", "fuel"), methane: get(first, "methane", 1), steam: get(first, "steam", 1), wall: get(run, "wall", 2),
    measured: { kelvin: get(run, "temperature", 2), methane: get(run, "methane_dry", 4), monoxide: get(run, "carbon_monoxide_dry", 4), dioxide: get(run, "carbon_dioxide_dry", 4) },
    solved: { kelvin: get(last, "temperature", 2), methane: to(dry(last, "methane"), 4), monoxide: to(dry(last, "carbon_monoxide"), 4), dioxide: to(dry(last, "carbon_dioxide"), 4) },
    walls: ["before", "after"].map((when) => ({ wall: get(`TUBES/${when}`, "wall", 2), measured: get(`TUBES/${when}`, "temperature", 2), solved: get(places(`TUBES/${when}`).at(-1)!, "temperature", 2) })),
    depths,
  };
}
