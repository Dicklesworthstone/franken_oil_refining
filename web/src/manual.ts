/**
 * Fills in the tables of `TWIN.md`, each between two markers that carry its name, from the same module that the page
 * runs. Run it with `bun run twin` after `bun run motion`; a test fails while a table is out of date.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { group } from "./format";
import { hourAt, says, when } from "./hours";
import crude from "../data/crude.json";
import reformer from "../data/reformer.json";
import { WET } from "./plant3d/column";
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
