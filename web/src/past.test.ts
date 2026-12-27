/** Holds the exhibit of the forty years to the survey's own table, and its words to its numbers. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { call } from "./engine";
import fig, { big, earned, events, FIRST, LAST, type Past } from "./figures/past";

const survey = readFileSync(resolve(import.meta.dir, "../../tests/fixtures/eia_refiner_prices/prices.tsv"), "utf8")
  .trim()
  .split("\n")
  .slice(1)
  .map((line) => line.split("\t"));
const sold = ["crude-20-25-api", "propane", "gasoline", "jet", "fuel-oil-no-2", "residual-over-1-sulfur"];
const past = (await fig.load(fig.start, call)) as Past;

describe("forty years of real prices", () => {
  test("every year of the survey is there, with the months that have all their prices", () => {
    expect(past.years.map((y) => y.year)).toEqual(Array.from({ length: LAST - FIRST + 1 }, (_, i) => FIRST + i));
    for (const { year, months, crude_usd_a_barrel } of past.years) {
      const rows = sold.map((name) => survey.find((row) => row[0] === name && row[1] === String(year))!.slice(2));
      const whole = rows[0]!.flatMap((_, month) => (rows.every((row) => !["-", "NA", "W"].includes(row[month]!)) ? [month] : []));
      expect(months).toBe(whole.length);
      const crude = whole.reduce((sum, month) => sum + Number(rows[0]![month]), 0) / whole.length;
      expect(Math.abs(crude - crude_usd_a_barrel)).toBeLessThan(0.006);
    }
  });
  test("two spans side by side earn what the whole does, and FORL's pick never less than the usual setting", () => {
    for (const run of ["usual", "best"] as const) {
      const parts = earned(past, FIRST, 1999, run) + earned(past, 2000, LAST, run);
      expect(parts / earned(past, FIRST, LAST, run)).toBeCloseTo(1, 9);
    }
    for (const y of past.years) expect(y.best_usd_a_barrel).toBeGreaterThanOrEqual(y.usual_usd_a_barrel);
    expect(past.one).toBe("1200/950/1000");
  });
  test("the words follow the numbers, whichever way the sliders cross", () => {
    const say = (s: Partial<typeof fig.start>) => fig.say!({ ...fig.start, ...s }, past);
    expect(say({ from: 1990, to: 2000 })).toBe(say({ from: 2000, to: 1990 }));
    expect(say({ from: 2008, to: 2008 })).toStartWith("In 2008 ");
    expect(say({ from: 1990, to: 2000 })).toContain(big(earned(past, 1990, 2000, "usual")));
    expect(say({ run: "best" })).toContain(big(earned(past, fig.start.from, fig.start.to, "best") - earned(past, fig.start.from, fig.start.to, "usual")));
    const poor = { ...past, years: past.years.map((y) => ({ ...y, usual_usd_a_barrel: -1 })) };
    expect(fig.say!(fig.start, poor)).toContain("less");
  });
  test("only the years that somebody runs are lit, and only their news is told", () => {
    const seen = fig.view({ ...fig.start, from: 1986, to: 1990 }, past);
    expect(seen.match(/<rect class="mine"/g)!.length).toBe(5);
    expect(seen.match(/<rect /g)!.length).toBe(past.years.length);
    for (const [year, what] of events) expect(seen.includes(what)).toBe(year >= 1986 && year <= 1990);
  });
});
