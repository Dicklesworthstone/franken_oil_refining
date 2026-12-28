/** Holds the refinery's power over its day to the turbine in 3D, to the sheet of its usual hour, and to its own sums. */
import { describe, expect, test } from "bun:test";
import moved from "../data/power.json";
import blades from "../data/turbine.json";
import sheet from "../data/whole.json";
import { exhibits } from "./exhibits";
import fig, { left, lifted, named, taken } from "./figures/power";
import type { Power } from "./power";
import { read } from "./state";

const p = moved as Power;
const drawn = (at: number, pick: number) => fig.view({ at, pick }, p);

describe("a state file", () => {
  const file = (value: string) => ["# format\tforl.plant-state 1", "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource", `0\tMACHINES\tpower\t${value}\tW\t1\tmodel:x`].join("\n");
  test("may leave a value out, and holds nothing but finite numbers", () => {
    expect(read(file("5e6")).rows[0]!.value).toBe(5e6);
    expect(read(file("")).rows[0]!.value).toBeUndefined();
    for (const bad of ["NaN", "inf", "Infinity", "none"]) expect(() => read(file(bad))).toThrow("something else than a number");
  });
});

describe("the refinery's own power", () => {
  test("the turbine gives in every hour what the turbine in 3D gives", () => {
    expect(p.hours.length).toBe(blades.hours.length);
    for (const [i, h] of p.hours.entries()) expect(Math.abs(h.turbine - blades.hours[i]!.power)).toBeLessThan(1000);
  });
  test("the page says when more is taken than the turbine gives, and most goes into the cracker's air", () => {
    for (const [at, h] of p.hours.entries()) {
      const [page, says] = [drawn(at, 0), fig.say!({ at, pick: 0 }, p)];
      expect(page.includes("Power bought at")).toBe(left(h) < 0);
      expect(page.includes("Power left over at")).toBe(left(h) >= 0);
      expect(says.includes("are bought")).toBe(left(h) < 0);
      expect(page).toContain(`In ${p.hours.filter((o) => left(o) < 0).length} of them it is not enough`);
      expect(taken(h)).toBe([...h.takes, ...h.lifts, h.fans.takes, h.cold.takes].reduce((n, w) => n + w, 0));
      expect(Math.max(...h.takes)).toBe(h.takes[p.movers.findIndex((m) => m.id === "air-blower")]!);
    }
  });
  test("every machine pushes a stream that the sheet of the refinery knows by its units, to a higher pressure", () => {
    const units = new Set(sheet.streams.flatMap((s) => [s.from, s.to]));
    for (const m of p.movers) {
      expect(m.pascal[1]).toBeGreaterThan(m.pascal[0]);
      expect(m.moves.length).toBeGreaterThan(0);
      for (const s of m.moves) expect(s.startsWith("feed.") || units.has(s.split(".")[0]!)).toBe(true);
    }
  });
  test("the hours with the least gas to burn are those with the least power, as the page says", () => {
    const least = (of: (h: Power["hours"][number]) => number) => [...p.hours.keys()].sort((a, b) => of(p.hours[a]!) - of(p.hours[b]!)).slice(0, 6).sort((a, b) => a - b);
    expect(least((h) => h.fuel)).toEqual(least((h) => h.turbine));
  });
  test("what cools takes little power for the heat it carries, and the propane is colder than any water", () => {
    for (const h of p.hours) {
      expect(h.fans.heat).toBeGreaterThan(100 * h.fans.takes);
      expect(h.cold.heat).toBeGreaterThan(h.cold.takes);
      // The tower's water comes back at 16 °C.
      expect(h.cold.kelvin).toBeLessThan(273.15 + 16);
    }
    expect(drawn(0, p.movers.length + 2)).toContain("Propane in an hour");
    expect(drawn(0, p.movers.length + 1)).toContain("Heat into the air");
  });
  test("the page counts eight machines, and every hour has the power of every pump", () => {
    expect(p.movers.length).toBe(8);
    expect(new Set(p.pumps).size).toBe(p.pumps.length);
    for (const h of p.hours) {
      expect(h.lifts.length).toBe(p.pumps.length);
      expect(Math.min(...h.lifts)).toBeGreaterThan(0);
      // The pumps are a thin layer under the machines, as the chart shows them.
      expect(lifted(h)).toBeLessThan(taken(h) / 3);
    }
  });
  test("only machines for hydrogen-rich gas have pistons, as their efficiency says", () => {
    expect(p.movers.filter((m) => m.pistons).map((m) => m.id).sort()).toEqual(["gas-oil-hydrogen", "naphtha-hydrogen", "net-gas-1", "net-gas-2"]);
  });
  test("every machine has a name and a row, the layers meet without a hole, and what is left over closes the sum", () => {
    expect([...p.movers.map((m) => m.id), "pumps", "fans", "cold"].sort()).toEqual(Object.keys(named).sort());
    for (const at of p.hours.keys())
      for (const pick of Object.keys(named).keys()) {
        const page = drawn(at, pick);
        expect(page).not.toMatch(/NaN|undefined|Infinity/);
        expect(page.match(/aria-pressed="true"/g)!.length).toBe(1);
        expect(page.match(/class="layer k-/g)!.length).toBe(new Set(Object.values(named).map((n) => n[1])).size);
      }
    const h = p.hours[16]!;
    const left = drawn(16, 0).match(/left over at 16:00<\/dt><dd>([\d.]+)/)![1]!;
    expect(Math.abs(Number(left) - (h.turbine - taken(h)) / 1e6)).toBeLessThan(0.051);
  });
  test("only the chart answers to pointing, because the list may stand below words that change", () => {
    const [chart, list] = drawn(3, 1).split('<ol class="board">') as [string, string];
    expect(chart.match(/data-peek/g)!.length).toBe(p.hours.length);
    expect(list).not.toContain("data-peek");
  });
  test("its link leads to an exhibit that is there", () => {
    expect(exhibits.map((e) => e.id as string)).toContain(drawn(0, 0).match(/data-exhibit="([^"]+)"/)![1]!);
  });
});
