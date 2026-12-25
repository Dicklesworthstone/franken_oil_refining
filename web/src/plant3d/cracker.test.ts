/** Holds the riser's data to the plant's figures and to a second solver, and the cracker's drawing to its flows and to the room it has. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { grown, hollow, PASSED, stand, VOID } from "../client/cracking";
import { exhibits } from "../exhibits";
import { riser } from "../riser";
import { read } from "../state";
import { BED, CYCLONE, ENDS, FINE, FIRE, HOT, INNER, meets, PAIRS, PIPE, REACTOR, REGENERATOR, RISER, ROUGH, RUN, slant, SPENT, STANDPIPE, STRIPPER, USUAL, VAPOR } from "./cracker";
import { cracker } from "./machines";
import { Kit } from "./kit";

const plant = join(resolve(import.meta.dir, "../../.."), "tests/fixtures/plant");
const rows = (file: string) => readFileSync(join(plant, file), "utf8").trim().split("\n").slice(1).map((l) => l.split("\t"));
const area = (r: number) => Math.PI * r * r;

describe("the riser's data", () => {
  test("what went in and what the plant measured are its own figures", () => {
    const figures = new Map(rows("figures.tsv").map(([thing, quantity, value]) => [`${thing} ${quantity}`, Number(value)]));
    expect(RISER.runs.map((r) => r.number)).toEqual([1, 2, 3, 4]);
    for (const r of RISER.runs) {
      const get = (quantity: string) => figures.get(`cracker/ali-rohani-${r.number} ${quantity}`)!;
      expect([r.oil, r.oilKelvin, r.catalystKelvin, r.pascal]).toEqual([get("feed_flow"), get("feed_temperature"), get("catalyst_temperature"), get("inlet_pressure") * 1000]);
      expect(r.catalyst / r.oil).toBeCloseTo(get("catalyst_to_oil"), 2);
      expect([r.measured.kelvin, r.measured.gasoline, r.measured.coke]).toEqual([get("outlet_temperature"), Number((get("gasoline") / 100).toFixed(4)), Number((get("coke") / 100).toFixed(4))]);
    }
  });
  test("SciPy finds the same at the top of every run", () => {
    const second = rows("riser_reference.tsv").filter(([, activity, coke]) => Number(activity) === 0.13 && Number(coke) === 2.17);
    expect(second.length).toBe(4);
    for (const [run, , , , gasoline, , coke, kelvin] of second) {
      const { solved } = RISER.runs[Number(run) - 1]!;
      expect([run, Math.abs(solved.gasoline - Number(gasoline)) < 2e-5, Math.abs(solved.coke - Number(coke)) < 2e-5, Math.abs(solved.kelvin - Number(kelvin)) < 0.02]).toEqual([run, true, true, true]);
    }
  });
  test("on the way up gasoline grows, the mixture cools and speeds up, and catalyst stays behind the vapor", () => {
    const all = RISER.heights;
    expect([all[0]!.up, all.at(-1)!.up, all.length]).toEqual([0, RISER.height, 67]);
    all.slice(1).forEach((h, i) => {
      const b = all[i]!;
      expect([h.up, h.gasoline > b.gasoline, h.kelvin < b.kelvin, h.speed > b.speed, h.seconds > b.seconds]).toEqual([h.up, true, true, true, true]);
      const slip = (b.speed + h.speed) / 2 / ((h.up - b.up) / (h.seconds - b.seconds));
      expect([h.up, slip > 1.9 && slip < 2.6]).toEqual([h.up, true]);
    });
    expect(PASSED.at(-1)!).toBeCloseTo(2, 1);
  });
  test("between two listed heights the page reads what lies between them", () => {
    const [a, b] = [RISER.heights[10]!, RISER.heights[11]!];
    const at = stand((a.up + b.up) / 2);
    expect(at.gasoline).toBeCloseTo((a.gasoline + b.gasoline) / 2, 9);
    expect(stand(0).passed).toBe(0);
    expect(stand(RISER.height)).toMatchObject(RISER.heights.at(-1)!);
  });
  test("a file whose oil doesn't add up is refused", () => {
    const say = (object: string, list: [string, number, string][]) => list.map(([q, v, u]) => `0\t${object}\t${q}\t${v}\t${u}\t2\t-`);
    const run: [string, number, string][] = [["oil", 1, "kg/s"], ["oil_temperature", 500, "K"], ["steam", 1, "kg/s"], ["steam_temperature", 500, "K"], ["catalyst", 6, "kg/s"], ["catalyst_temperature", 1000, "K"], ["pressure", 2e5, "Pa"], ["gasoline", 0.4, "kg/kg"], ["coke", 0.1, "kg/kg"], ["temperature", 800, "K"]];
    const height = (oil: number): [string, number, string][] => [["temperature", 800, "K"], ["gas_oil", oil, "kg/kg"], ["gasoline", 0.4, "kg/kg"], ["gas", 0.1, "kg/kg"], ["coke", 0.1, "kg/kg"], ["gas_speed", 10, "m/s"], ["seconds", 0, "s"]];
    const file = (oil: number) => read(["# format\tforl.plant-state\t1", "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource", ...say("RISER", [["diameter", 1, "m"], ["height", 0, "m"]]), ...say("RISER/run.1", run), ...say("RISER/run.1@0", height(oil))].join("\n") + "\n");
    expect(riser(file(0.4)).shown).toBe(1);
    expect(() => riser(file(0.5))).toThrow("of its oil");
  });
});

describe("the cracker as drawn", () => {
  test("every width follows from a flow at a speed that is usual for its kind", () => {
    expect(FIRE.volume / area(BED.r)).toBeCloseTo(USUAL.bed, 6);
    expect(VAPOR / 2 / (CYCLONE.mouth[0] * CYCLONE.mouth[1] * ROUGH.d ** 2)).toBeCloseTo(USUAL.cyclone, 6);
    expect(FIRE.volume / PAIRS / (CYCLONE.mouth[0] * CYCLONE.mouth[1] * FINE.d ** 2)).toBeCloseTo(USUAL.cyclone, 6);
    expect(RUN.catalyst / (area(STRIPPER.r) - area(PIPE.out))).toBeCloseTo(USUAL.stripper, 6);
    expect(RUN.catalyst / area(STANDPIPE)).toBeCloseTo(USUAL.standpipe, 6);
    // Above the bed the gas has more room, so that catalyst falls back.
    expect(REGENERATOR.wide / BED.r).toBeGreaterThan(1.25);
  });
  test("the air burns the coke: carbon dioxide and water weigh what coke and oxygen did", () => {
    expect(FIRE.air / FIRE.coke).toBeGreaterThan(12);
    expect(FIRE.air / FIRE.coke).toBeLessThan(14.5);
  });
  test("the cyclones have room beside each other and inside their vessels", () => {
    expect(ROUGH.away + ROUGH.d / 2).toBeLessThan(REACTOR.r);
    expect(ROUGH.away - ROUGH.d / 2).toBeGreaterThan(PIPE.out);
    const [outer, inner] = FINE.ring;
    expect(outer + FINE.d / 2).toBeLessThan(REGENERATOR.wide);
    expect(2 * outer * Math.sin(Math.PI / PAIRS)).toBeGreaterThan(FINE.d);
    expect(2 * inner * Math.sin(Math.PI / PAIRS)).toBeGreaterThan(FINE.d);
    expect(outer - inner).toBeGreaterThan(FINE.d);
  });
  test("catalyst slides down both pipes from one vessel into the other", () => {
    for (const [name, [a, b], [from, to]] of [["hot", HOT, ENDS.hot], ["spent", SPENT, ENDS.spent]] as const) {
      expect([name, Math.atan2(a[1] - b[1], Math.abs(a[0] - b[0])) * (180 / Math.PI) > 49.9]).toEqual([name, true]);
      const [frame] = slant(a, b);
      // The four corners of the sawn pipe lie on the two walls.
      for (const [wall, s] of [[from, 0], [from, Math.PI], [to, 0], [to, Math.PI]] as const) {
        const along = meets(frame, wall, STANDPIPE, s);
        const x = frame[3][0] + frame[0][0] * STANDPIPE * Math.cos(s) + frame[1][0] * along;
        expect(Math.abs(x - wall.x)).toBeCloseTo(wall.r, 9);
      }
    }
    // The spent catalyst comes in under the bed's top, and the hot leaves over the grid.
    expect(SPENT[1][1] + STANDPIPE * 2).toBeLessThan(BED.level);
    expect(HOT[0][1] - STANDPIPE * 2).toBeGreaterThan(BED.grid - 0.3);
  });
  test("the two vessels stand clear of each other, and their outlines close", () => {
    expect(PIPE.x - REACTOR.r - (BED.x + REGENERATOR.wide)).toBeGreaterThan(1.5);
    for (const line of Object.values(INNER)) for (let i = 1; i < line.length; i++) expect(line[i]![1]).toBeGreaterThanOrEqual(line[i - 1]![1]);
  });
  test("pockets of gas grow and take up less than half of the bed", () => {
    for (let part = 0.05; part <= 1; part += 0.05) {
      expect(grown(VOID, part)).toBeGreaterThanOrEqual(grown(VOID, part - 0.05));
      expect(hollow(VOID, part)).toBeLessThan(0.5);
    }
  });
  test("it can be drawn, coarse for a phone and fine for a desk", () => {
    const [coarse, fine] = [0.6, 1].map((detail) => {
      const k = new Kit(detail);
      cracker.still(k);
      const s = k.shape();
      expect(s.position.every(Number.isFinite)).toBe(true);
      return s.index.length / 3;
    });
    expect(coarse!).toBeLessThan(90_000);
    expect(fine!).toBeGreaterThan(coarse! * 2);
  });
  test("the page says what the plant measured beside what FORL finds", () => {
    const { says, solved } = exhibits.find((e) => e.id === "cracker")!;
    for (const t of [RUN.solved, RUN.measured]) for (const n of [`${Math.round(t.gasoline * 100)}%`, `${Math.round(t.kelvin - 273.15)} °C`]) expect(says).toContain(n);
    expect(solved).toContain("two constants set to four measured runs");
  });
});
