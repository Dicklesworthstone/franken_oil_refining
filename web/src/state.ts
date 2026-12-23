/**
 * Reads the state of FORL's refinery, the text file that the example `plant_state` of `forl-flowsheet` writes, and keeps
 * what the page draws of it: the four beds of the catalytic reformer. `bun run state FILE` writes `data/reformer.json`.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

export interface Row {
  time: number;
  object: string;
  quantity: string;
  /** Absent where nobody has computed it. */
  value: number | undefined;
  unit: string;
  level: string;
  source: string;
}
export interface State {
  /** The lines ahead of the table, under their first word. */
  head: Map<string, string[][]>;
  rows: Row[];
}
const COLUMNS = "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource";

export function read(text: string): State {
  const lines = text.trimEnd().split("\n");
  const top = lines.indexOf(COLUMNS);
  if (top < 0) throw Error("The state file has other columns than this reader knows");
  const head = new Map<string, string[][]>();
  for (const line of lines.slice(0, top)) {
    const [key, ...rest] = line.replace(/^# /, "").split("\t") as [string, ...string[]];
    head.set(key, [...(head.get(key) ?? []), rest]);
  }
  const format = head.get("format")?.[0]?.join(" ");
  if (format !== "forl.plant-state 1") throw Error(`This reader knows forl.plant-state 1, and the file is ${format}`);
  const rows = lines.slice(top + 1).map((line): Row => {
    const [time, object, quantity, value, unit, level, source] = line.split("\t") as [string, string, string, string, string, string, string];
    if (source === undefined) throw Error(`A row without all its columns: ${line}`);
    return { time: Number(time), object, quantity, value: value === "" ? undefined : Number(value), unit, level, source };
  });
  return { head, rows };
}

export interface Place {
  /** How much of the bed's catalyst the gas has passed, 0 to 1. */
  share: number;
  kelvin: number;
  hydrogen: number;
  aromatics: number;
  /** Volume of gas that goes by in a second [m3/s], and how long the gas has been in this bed [s]. */
  flow: number;
  seconds: number;
}
export interface Bed {
  /** What the plant's paper prints: catalyst [kg], the way through it [m], the gas's pressure [Pa]. */
  catalyst: number;
  depth: number;
  pascal: number;
  /** The pipe in the middle [m]. No source prints it: the file calls it invented. */
  pipe: number;
  /** What the heater ahead of it gives to the gas [W]. */
  heater: number;
  /** By how much the plant's own thermometers saw the gas cool [K]. */
  measured: number;
  places: Place[];
}
export interface Train {
  about: string;
  /** Mass of catalyst in a cubic meter of bed [kg/m3], and the share of it between the grains. Both are defaults of the authors' simulator. */
  density: number;
  open: number;
  beds: Bed[];
}

const GAS = 8.314462618;

/** The reformer in the first hour of the file. The file changes only the flow of diesel, so every hour has the same one. */
export function reformer({ head, rows }: State, figures: string): Train {
  const step = Number(head.get("step_s")![0]![0]);
  const units: Record<string, string> = { catalyst: "kg", depth: "m", inner_radius: "m", pressure: "Pa", temperature: "K", heat: "J", catalyst_density: "kg/m3", gas_amount: "mol" };
  const first = new Map(rows.filter((r) => r.time === rows[0]!.time && r.object.startsWith("REFORMER")).map((r) => [`${r.object} ${r.quantity}`, r]));
  const get = (object: string, quantity: string) => {
    const row = first.get(`${object} ${quantity}`);
    if (row?.value === undefined) throw Error(`${object} has no ${quantity}`);
    const unit = units[quantity] ?? "1";
    if (row.unit !== unit) throw Error(`${object}: ${quantity} is in ${row.unit}, not in ${unit}`);
    return row.value;
  };
  /** A figure that the plant's paper prints. */
  const figure = (quantity: string, unit: string, kind: string) => {
    const f = figures.split("\n").find((l) => l.startsWith(`reformer/pashikanti\t${quantity}\t`))?.split("\t");
    if (f?.[3] !== unit || f[4] !== kind) throw Error(`${quantity} is not in ${unit}, or not ${kind}`);
    return Number(f[2]);
  };
  const density = get("REFORMER", "catalyst_density");
  const open = get("REFORMER", "catalyst_void");
  const to = (x: number, digits: number) => Number(x.toFixed(digits));
  const beds = [1, 2, 3, 4].map((n): Bed => {
    const bed = `REFORMER/bed.${n}`;
    const shares = [...first.values()].filter((r) => r.object.startsWith(`${bed}@`) && r.quantity === "temperature").map((r) => r.object.slice(bed.length + 1));
    const [catalyst, pascal] = [get(bed, "catalyst"), get(bed, "pressure")];
    // An ideal gas, in the room that the grains leave it.
    const flows = shares.map((share) => (get(`${bed}@${share}`, "gas_amount") / step) * GAS * get(`${bed}@${share}`, "temperature") / pascal);
    const room = (open * catalyst) / density;
    let seconds = 0;
    return {
      catalyst, depth: get(bed, "depth"), pascal, pipe: get(bed, "inner_radius"),
      heater: Math.round(get(`REFORMER/heater.${n}`, "heat") / step), measured: figure(`drop_${n}`, "K", "measured"),
      places: shares.map((share, i): Place => {
        const at = `${bed}@${share}`;
        if (i) seconds += (room * (Number(share) - Number(shares[i - 1])) * (1 / flows[i - 1]! + 1 / flows[i]!)) / 2;
        return { share: Number(share), kelvin: to(get(at, "temperature"), 2), hydrogen: to(get(at, "mole_fraction.H2"), 4), aromatics: to(get(at, "mole_fraction.aromatics"), 4), flow: to(flows[i]!, 3), seconds: to(seconds, 3) };
      }),
    };
  });
  return { about: "Written by `bun run state` from FORL's plant state. `measured` is the plant's own, from tests/fixtures/plant/figures.tsv.", density, open, beds };
}

if (import.meta.main) {
  const root = resolve(import.meta.dir, "..");
  const file = process.argv[2];
  if (!file) throw Error("usage: bun run state FILE");
  const train = reformer(read(readFileSync(file, "utf8")), readFileSync(join(root, "../tests/fixtures/plant/figures.tsv"), "utf8"));
  writeFileSync(join(root, "data/reformer.json"), JSON.stringify(train, null, 1) + "\n");
  console.log(train.beds.map((b) => `${b.catalyst} kg: ${(b.places[0]!.kelvin - b.places.at(-1)!.kelvin).toFixed(1)} K computed, ${b.measured} K measured, ${b.places.at(-1)!.seconds.toFixed(1)} s`).join("\n"));
}
