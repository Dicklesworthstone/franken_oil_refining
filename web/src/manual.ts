/**
 * Fills in the tables of `TWIN.md`, each between two markers that carry its name, from the same module that the page
 * runs. Run it with `bun run twin` after `bun run motion`; a test fails while a table is out of date.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { group } from "./format";
import { hourAt, says, when } from "./hours";
import crude from "../data/crude.json";
import clog from "../data/exchanger.json";
import gas from "../data/gas.json";
import reformer from "../data/reformer.json";
import pipe from "../data/riser.json";
import tubes from "../data/tubes.json";
import { WET } from "./plant3d/column";
import { flooded, TOWERS } from "./plant3d/gasplant";
import { leaving, relative, ROWS, SET, vaneCut } from "./plant3d/blading";
import { RINGS } from "./plant3d/reactor";
import { balanceAt, checks, inputs, landmarks, sources, year } from "./twin";

export const path = join(resolve(import.meta.dir, ".."), "TWIN.md");
const table = (head: string[], rows: string[][], right: number[] = []) =>
  [head, head.map((_, i) => (right.includes(i) ? "---:" : "---")), ...rows].map((r) => `| ${r.map((c) => c.replaceAll("|", "\\|")).join(" | ")} |`).join("\n");
const share = (n: number) => `${n < 0 ? "−" : "+"}${(Math.abs(n) * 100).toFixed(Math.abs(n) < 0.001 ? 2 : 1)}%`;
/** All three supplies at the end of their sliders: the plant at its full size. */
const FULL = { hydrogen_umol: 5_000_000, steam_umol: 7_500_000, oxygen_umol: 4_000_000 };

const tables: Record<string, () => string> = {
  checks: () =>
    table(
      ["Quantity", "Computed", "Measured or published", "Unit", "Apart", "Whose number it is"],
      checks.map((c) => [c.what, c.ours, c.theirs, c.unit, c.unit === "°C" ? `${Number(c.ours) - Number(c.theirs)} °C`.replace("-", "−") : share(c.off), `${c.how}. [${c.source}](${c.url})`]),
      [1, 2, 4],
    ),
  hours: () =>
    table(
      ["Hour", "Local time", "Weather", "Furnace, °C", "Air drawn in, m³/h", "Boiler, MW", "Cold water, °C", "Evaporated, t/h"],
      landmarks.map(([name, i]) => {
        const h = hourAt(year, i);
        const b = balanceAt(FULL, h);
        return [name.replace("’", "'"), when(h), says(h), group(Math.round(b[1]!)), group(Math.round(b[3]!)), (b[9]! / 1e6).toFixed(1), b[12]!.toFixed(1), (b[16]! * 3.6).toFixed(1)];
      }),
      [3, 4, 5, 6, 7],
    ),
  crude: () =>
    table(
      ["Tray, from the top", "FORL, °C", "Refinery, °C", "Vapor up, t/h", "Oil down, t/h", "Vapor, m/s", "Froth, cm", "Froth in the downcomer, cm"],
      crude.trays.flatMap((t, i) => ("measured" in t && t.measured ? [[String(i + 1), (t.kelvin - 273.15).toFixed(0), (t.measured - 273.15).toFixed(0), ((t.vapor + t.steam) * 3.6).toFixed(0), (t.liquid * 3.6).toFixed(0), WET[i]!.vapor.toFixed(2), (WET[i]!.froth * 100).toFixed(0), (WET[i]!.backed * 100).toFixed(0)]] : [])),
      [0, 1, 2, 3, 4, 5, 6, 7],
    ),
  products: () =>
    table(
      ["Product as it leaves", "FORL, °C", "Refinery, °C", "t/h"],
      crude.products.flatMap((p) => ("measured" in p && p.measured ? [[p.name.replace("_", " "), (p.kelvin - 273.15).toFixed(0), (p.measured - 273.15).toFixed(0), (p.flow * 3.6).toFixed(0)]] : [])),
      [1, 2, 3],
    ),
  reformer: () =>
    table(
      ["Bed", "Catalyst, t", "Thickness, m", "Height, m", "Gas in, °C", "Cooled by, computed", "Cooled by, measured", "Gas takes, s"],
      reformer.beds.map((b, i) => {
        const [first, last] = [b.places[0]!, b.places.at(-1)!];
        return [String(i + 1), (b.catalyst / 1000).toFixed(2), b.depth.toFixed(3), (RINGS[i]!.top - RINGS[i]!.bottom).toFixed(1), (first.kelvin - 273.15).toFixed(1), `${(first.kelvin - last.kelvin).toFixed(1)} °C`, `${b.measured.toFixed(1)} °C`, last.seconds.toFixed(1)];
      }),
      [1, 2, 3, 4, 5, 6, 7],
    ),
  riser: () =>
    table(
      ["Run", "Oil, kg/s", "Catalyst to oil", "Catalyst in, °C", "Gasoline, FORL", "Gasoline, plant", "Coke, FORL", "Coke, plant", "Top, FORL, °C", "Top, plant, °C"],
      pipe.runs.map(({ number, oil, catalyst, catalystKelvin, solved, measured }) => {
        const both = (say: (t: typeof solved) => string) => [say(solved), say(measured)];
        return [
          String(number), oil.toFixed(1), (catalyst / oil).toFixed(1), (catalystKelvin - 273.15).toFixed(0),
          ...both((t) => `${(t.gasoline * 100).toFixed(1)}%`), ...both((t) => `${(t.coke * 100).toFixed(1)}%`), ...both((t) => (t.kelvin - 273.15).toFixed(0)),
        ];
      }),
      [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    ),
  tubes: () =>
    table(
      ["Tube walls, °C", "Gas leaves, FORL, °C", "Gas leaves, plant, °C", "Apart, °C"],
      [tubes.walls[0]!, { wall: tubes.wall, measured: tubes.measured.kelvin, solved: tubes.solved.kelvin }, tubes.walls[1]!].map((w) => [...[w.wall, w.solved, w.measured].map((k, i) => (k - 273.15).toFixed(i ? 1 : 0)), (w.solved - w.measured).toFixed(1)]),
      [0, 1, 2, 3],
    ),
  crust: () =>
    table(
      ["Days since the cleaning", "Crust, mm", "It resists, FORL, m² K/kW", "Refinery, m² K/kW", "Heat passed on, MW", "Without the crust, MW", "Crude leaves, FORL, °C", "Refinery, °C"],
      clog.crusts.map(({ day, crust }) => {
        const now = clog.days.find((d) => d.day === day)!;
        const read = clog.meters.findLast((m) => m.day <= day)!;
        return [String(day), (now.thick * 1e3).toFixed(1), (now.crust * 1e3).toFixed(1), (crust * 1e3).toFixed(1), (now.heat / 1e6).toFixed(1), (now.clean / 1e6).toFixed(1), (now.crude - 273.15).toFixed(0), (read.crudeOut - 273.15).toFixed(0)];
      }),
      [0, 1, 2, 3, 4, 5, 6, 7],
    ),
  blades: () =>
    table(
      ["Wheel", "Behind it, bar", "Behind it, °C", "Still vapor", "Gives, kJ/kg", "Across, m", "Blades, mm", "Blades", "Nozzles", "Steam leaves the nozzles at", "Blades begin at, foot to tip", "Blades end at, foot to tip"],
      ROWS.map((row) => {
        const { behind, work } = SET.stages[row.n - 1]!;
        const angle = (rad: number) => `${((rad * 180) / Math.PI).toFixed(0).replace("-", "−")}°`;
        const [foot, tip] = [relative(row, row.foot), relative(row, row.tip)];
        return [
          `${row.n} (part ${row.part})`, (behind.pascal / 1e5).toFixed(behind.pascal < 1e5 ? 2 : 1), (behind.kelvin - 273.15).toFixed(0), `${(behind.dry * 100).toFixed(behind.dry < 1 ? 1 : 0)}%`, (work / 1000).toFixed(1), (2 * row.r).toFixed(2),
          ((row.tip - row.foot) * 1000).toFixed(0), String(row.blades), String(row.vanes), angle(leaving(row, vaneCut(row, 0.5).r)), [foot, tip].map((a) => angle(a[0])).join(" to "), [foot, tip].map((a) => angle(a[1])).join(" to "),
        ];
      }),
      [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
    ),
  gas: () =>
    table(
      ["Tower", "Stages", "Pressure, bar", "Top, °C", "Foot, °C", "Reboiler, MW", "Condenser, MW", "Drawn width, m", "Fullest tray, of flooding"],
      TOWERS.map((s) => {
        const { trays, condenser, reboiler } = s.tower;
        const [top, foot] = [condenser ?? trays[0]!, reboiler ?? trays.at(-1)!];
        const heat = (e?: { watts: number }) => (e ? (Math.abs(e.watts) / 1e6).toFixed(1) : "none");
        const stages = trays.length + (condenser ? 1 : 0) + (reboiler ? 1 : 0);
        const full = Math.max(...s.decks.map((_, i) => flooded(s, i)));
        return [s.name, String(stages), (trays[0]!.pascal / 1e5).toFixed(1), (top.kelvin - 273.15).toFixed(0), (foot.kelvin - 273.15).toFixed(0), heat(reboiler), heat(condenser), (2 * s.r).toFixed(2), `${(full * 100).toFixed(0)}%`];
      }),
      [1, 2, 3, 4, 5, 6, 7, 8],
    ),
  split: () =>
    table(
      ["Molecule in the gas", "Comes in, kmol/h", "To fuel", "To LPG", "To gasoline"],
      gas.split.map((m) => [m.name, group(Math.round(m.enters / 1000)), ...[m.fuel, m.lpg, m.gasoline].map((n) => `${((n / m.enters) * 100).toFixed(1)}%`)]),
      [1, 2, 3, 4],
    ),
  inputs: () =>
    `${inputs.length} inputs, ${inputs.filter((i) => i.url).length} of them from ${sources.filter(([, url]) => url).length} published sources.\n\n` +
    sources
      .map(([source, url, all]) => `### ${url ? `[${source}](${url})` : "Chosen for this sample plant"}\n\n${table(["Input", "Value", "Unit", url ? "Where it stands" : "Why"], all.map((i) => [i.what, i.value, i.unit || "none", i.at]), [1])}`)
      .join("\n\n"),
};

/** The document with every table as it is now. */
export function filled(text: string): string {
  for (const [name, write] of Object.entries(tables)) {
    const [open, close] = [`<!-- table:${name} -->`, `<!-- end:${name} -->`];
    const [from, to] = [text.indexOf(open), text.indexOf(close)];
    if (from < 0 || to < from) throw Error(`TWIN.md has no place for the table of ${name}`);
    text = `${text.slice(0, from + open.length)}\n\n${write()}\n\n${text.slice(to)}`;
  }
  return text;
}
if (import.meta.main) {
  writeFileSync(path, filled(readFileSync(path, "utf8")));
  console.log(`${path}: ${Object.keys(tables).length} tables`);
}
