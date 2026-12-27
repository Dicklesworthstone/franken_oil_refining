/** Holds the exhibit of the wash to the plant's own readings, and its words to its numbers. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { call } from "./engine";
import fig, { costs, LAST, runs, type Wash } from "./figures/wash";

const rows = readFileSync(resolve(import.meta.dir, "../../tests/fixtures/plant/preheat_fouling.tsv"), "utf8")
  .trim()
  .split("\n")
  .slice(1)
  .map((line) => line.split("\t"));
const ask = (more: Partial<typeof fig.start> = {}) => fig.load({ ...fig.start, ...more }, call) as Promise<Wash>;

describe("the day of the wash", () => {
  test("every reading of the plant is there, on its day and with the crude's own temperature", async () => {
    for (const [campaign] of runs) {
      const r = await ask({ campaign });
      const theirs = rows.filter((c) => c[0] === campaign);
      expect(r.days.length).toBe(theirs.length);
      theirs.forEach((c, i) => {
        expect(r.days[i]!.day).toBe(Math.max(0, Number(c[2]) - Number(c[1])));
        expect(r.days[i]!.crude_out_tenths_c).toBe(Math.round(Number(c[6]) * 10));
      });
      expect(r.last).toBe(r.days.at(-1)!.day + 25);
      expect(r.ends.length).toBe(r.last);
      expect(r.last).toBeGreaterThanOrEqual(LAST);
    }
  });
  test("what a run costs a day is the wash, the days without heat and the crust so far, over its days", async () => {
    const r = await ask();
    // Worked out here from the readings alone. The engine prints whole dollars and kilowatts, so a dollar a day is close enough.
    const out = ((r.days[0]!.clean_kw * 1e3 * 86_400) / 1e9 / 0.85) * (fig.start.fuel_cents_gj / 100) * r.days_out;
    for (const end of [30, 100, 185, r.last]) {
      let gone = 0;
      for (let day = 0; day < end; day++) gone += r.days.findLast((d) => d.day <= day)!.loss_usd;
      expect(Math.abs(costs(r, end) - (fig.start.wash_usd + out + gone) / (end + r.days_out))).toBeLessThan(1.5);
    }
  });
  test("the best day is the cheapest of all, and FORL's rule comes close without knowing what follows", async () => {
    for (const [campaign] of runs) {
      const r = await ask({ campaign });
      expect(costs(r, r.best)).toBe(Math.min(...r.ends));
      expect(costs(r, r.wash_on!) / costs(r, r.best)).toBeLessThan(1.01);
      const said = r.days.find((d) => d.loss_usd >= d.average_usd)!;
      expect(r.wash_on).toBe(said.day);
    }
  });
  test("dearer fuel washes sooner, a dearer wash later", async () => {
    const [usual, fuel, wash] = await Promise.all([ask(), ask({ fuel_cents_gj: 1200 }), ask({ wash_usd: 155_300 })]);
    expect(fuel.wash_on!).toBeLessThan(usual.wash_on!);
    expect(wash.wash_on ?? wash.last).toBeGreaterThan(usual.wash_on!);
  });
  test("the words follow the numbers", async () => {
    const r = await ask();
    expect(fig.say!({ ...fig.start, day: 20 }, r)).toContain("too early");
    expect(fig.say!({ ...fig.start, day: LAST }, r)).toContain("too late");
    expect(fig.say!({ ...fig.start, day: r.wash_on! }, r)).toContain("Good eye");
    const never = { ...r, wash_on: null };
    expect(fig.say!(fig.start, never)).toContain("keep it running");
    expect(fig.view(fig.start, never)).not.toContain('class="said"');
    for (const day of [5, 60, LAST]) expect(fig.view({ ...fig.start, day }, r)).not.toContain("NaN");
  });
});
