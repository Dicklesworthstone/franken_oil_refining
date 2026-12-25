/**
 * The whole refinery in the first hour of a state file that `crude_state` of `forl-flowsheet` writes: every stream
 * between two units, with its weight and the elements in it. `bun run state FILE` puts it into `data/whole.json`.
 *
 * The naphtha's hydrotreater works on a copy of what the reformer gets, and the file's header says so. The copy is no oil of the
 * refinery's, so neither it nor what becomes of it is a stream here. The hydrogen that it takes up is real, and leaves by itself.
 */
import type { State } from "./state";

export interface Stream {
  /** The unit it leaves and the number of its outlet, or `feed.` and a name. */
  id: string;
  /** Empty for the world outside. */
  from: string;
  to: string;
  /** Grams an hour, all told and by element. Nickel and vanadium are counted together. */
  weight: number;
  C: number;
  H: number;
  S: number;
  metals: number;
}
/** The fires of one unit of the network that burn the refinery's own gas, in the first hour, in watts. */
export interface Fire {
  unit: string;
  gives: number;
  /** What its gas holds. The rest goes up the stack and through the walls. */
  burns: number;
}
export interface Whole {
  about: string;
  streams: Stream[];
  fires: Fire[];
}

/** The outlets that hold what became of a copied stream. The file's header names the copy, and its unit's notes name these. */
const COPIED: Record<string, string[]> = { NAPHTHATREATER: ["NAPHTHATREATER.0", "NAPHTHATREATER.1"] };
const PARTS = ["weight", "C", "H", "S", "metals"] as const;

/** The streams without the copies, and with what each copy took from the refinery. */
export function own(all: Stream[], copies: string[]): Stream[] {
  let streams = all;
  for (const id of copies) {
    const copy = all.find((s) => s.id === id);
    const after = all.filter((s) => COPIED[copy?.to ?? ""]?.includes(s.id));
    if (!copy || copy.from || !after.length || after.some((s) => s.to)) throw Error(`This reader does not know what becomes of ${id}`);
    const took = Object.fromEntries(PARTS.map((f) => [f, after.reduce((n, s) => n + s[f], -copy[f])])) as Pick<Stream, (typeof PARTS)[number]>;
    // Every stream is rounded to a gram. Beyond that, a copy may gain hydrogen and nothing else.
    const off = after.length + 1;
    if (Math.abs(took.weight - took.H) > 2 * off || Math.abs(took.C) > off || Math.abs(took.S) > off || Math.abs(took.metals) > off) throw Error(`${copy.to} gives its copy more than hydrogen`);
    streams = streams.filter((s) => s !== copy && !after.includes(s));
    streams.push({ id: `${copy.to}.taken`, from: copy.to, to: "", weight: took.weight, C: 0, H: took.weight, S: 0, metals: 0 });
  }
  return streams;
}

/** Grams in a mole. */
const MOLAR: Record<string, number> = { C: 12.011, H: 1.008, S: 32.06, Ni: 58.693, V: 50.942 };

export function whole({ head, rows }: State): Whole {
  const hour = 3600 / Number(head.get("step_s")![0]![0]);
  const formulas = new Map(head.get("component")!.map(([name, formula]) => [name!, new Map(formula!.split(" ").map((p) => p.split(":") as [string, string]))]));
  const first = new Map<string, Map<string, { value: number; unit: string }>>();
  for (const row of rows) {
    if (row.time !== rows[0]!.time || row.value === undefined) continue;
    if (!first.has(row.object)) first.set(row.object, new Map());
    first.get(row.object)!.set(row.quantity, { value: row.value, unit: row.unit });
  }
  const all = head.get("connect")!.map(([id, from, to]): Stream => {
    const get = (quantity: string, unit: string) => {
      const found = first.get(id!)?.get(quantity);
      if (found && found.unit !== unit) throw Error(`${id}: ${quantity} is in ${found.unit}, not in ${unit}`);
      return found?.value;
    };
    const grams = (element: string) => {
      let mol = get(`oil.${element}`, "mol") ?? 0;
      for (const [name, formula] of formulas) mol += (get(`amount.${name}`, "mol") ?? 0) * Number(formula.get(element) ?? 0);
      return mol * MOLAR[element]! * hour;
    };
    const flow = get("mass_flow", "kg/s");
    if (flow === undefined) throw Error(`${id} has no weight`);
    return {
      id: id!, from: from === "-" ? "" : from!, to: to === "-" ? "" : to!, weight: Math.round(flow * 3_600_000),
      C: Math.round(grams("C")), H: Math.round(grams("H")), S: Math.round(grams("S")), metals: Math.round(grams("Ni") + grams("V")),
    };
  });
  const streams = own(all, (head.get("copy") ?? []).map(([id]) => id!));
  const fires = new Map<string, Fire>();
  for (const [object, of] of first) {
    if (!of.has("fuel_share")) continue;
    const watts = (quantity: string) => {
      const found = of.get(quantity);
      if (found?.unit !== "J") throw Error(`${object} has no ${quantity} in J`);
      return (found.value * hour) / 3600;
    };
    const unit = object.split("/")[0]!;
    const { gives, burns } = fires.get(unit) ?? { gives: 0, burns: 0 };
    fires.set(unit, { unit, gives: gives + watts("heat"), burns: burns + watts("gross_heat") });
  }
  return {
    about: "Written by `bun run state` from FORL's plant state. Grams an hour, and watts, in the first hour of the day.",
    streams, fires: [...fires.values()].map((f) => ({ unit: f.unit, gives: Math.round(f.gives), burns: Math.round(f.burns) })),
  };
}
