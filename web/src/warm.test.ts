/** Holds the way of the crude to its heater to the sheet of the same hour, and to what an exchanger can do. */
import { describe, expect, test } from "bun:test";
import warmed from "../data/warm.json";
import sheet from "../data/whole.json";
import { exhibits } from "./exhibits";
import fig, { given, oils } from "./figures/warm";
import type { Warm } from "./warm";

const w = warmed as Warm;
const drawn = (at: number, by: "oils" | "fire") => fig.view({ at, by }, w);

describe("how the crude warms up", () => {
  test("the crude leaves one exchanger as warm as it enters the next, and the heater takes it from the last", () => {
    for (const [i, e] of w.exchangers.entries()) expect((w.exchangers[i + 1] ?? w.fire).warms[0]).toBe(e.warms[1]);
  });
  test("heat goes from the hot oil to the crude at both ends of every exchanger", () => {
    for (const e of w.exchangers) {
      expect(e.gives).toBeGreaterThan(0);
      expect(e.cools[0]).toBeGreaterThan(e.cools[1]);
      // They flow against each other.
      expect(e.cools[0]).toBeGreaterThan(e.warms[1]);
      expect(e.cools[1]).toBeGreaterThan(e.warms[0]);
    }
  });
  test("the crude takes up more heat for a degree the warmer it is, and never by a jump", () => {
    const each = w.exchangers.map((e) => e.gives / (e.warms[1] - e.warms[0]));
    // The temperatures are kept to a hundredth of a kelvin, which is 1 in 300 of the smallest step.
    for (const [i, now] of each.slice(1).entries()) {
      expect(now / each[i]!).toBeGreaterThan(0.99);
      expect(now / each[i]!).toBeLessThan(1.15);
    }
  });
  test("the heater gives what the sheet of the same hour says", () => {
    expect(w.fire.gives).toBe(sheet.fires.find((f) => f.unit === "TOWER")!.gives);
  });
  test("every hot oil has a name and a row, and the chart has no hole", () => {
    expect(w.exchangers.map((e) => e.hot).filter((h) => !oils[h])).toEqual([]);
    expect(new Set(w.exchangers.map((e) => e.hot)).size).toBe(Object.keys(oils).length);
    for (const by of ["oils", "fire"] as const)
      for (const at of w.exchangers.keys()) {
        const page = drawn(at, by);
        expect(page).not.toMatch(/NaN|undefined|Infinity/);
        expect(page.match(/aria-pressed="true"/g)?.length ?? 0).toBe(by === "oils" ? 1 : 0);
        expect(page.match(/class="hot /g)?.length ?? 0).toBe(by === "oils" ? w.exchangers.length : 0);
      }
  });
  test("the heater alone gives all of it", () => {
    const all = ((given(w) + w.fire.gives) / 1e6).toFixed(0);
    expect(fig.say!({ at: 0, by: "fire" }, w)).toContain(`${all}\u00a0MW`);
    expect(drawn(0, "fire")).toContain(`Heater<span>${all}\u00a0MW`);
  });
  test("only the chart answers to pointing, because the list may stand below words that change", () => {
    const [chart, list] = drawn(3, "oils").split('<ol class="board">') as [string, string];
    expect(chart.match(/data-peek/g)!.length).toBe(w.exchangers.length);
    expect(list).not.toContain("data-peek");
  });
  test("its link leads to an exhibit that is there", () => {
    const link = drawn(0, "oils").match(/data-exhibit="([^"]+)"/)![1]!;
    expect(exhibits.map((e) => e.id as string)).toContain(link);
  });
});
