/** Holds the gas plant's data to its own balances, and its drawing to the room that towers, kettles and pipes have. */
import { describe, expect, test } from "bun:test";
import { exhibits } from "../exhibits";
import { gas } from "../gas";
import { read } from "../state";
import { ABSORBER, DESORBER, DRAWN, DRUM, FEED, flooded, GAS, gasPlant, KETTLES, PANS, STABILIZER, STOPS, stopOf, TOWERS, TUBE } from "./gasplant";
import { Kit } from "./kit";
import { falls, panels, STEP, WEIR } from "./trayed";

const total = (list: number[]) => list.reduce((a, b) => a + b, 0);
const pipes = (of: string, side: "from" | "to") => total(GAS.pipes.filter((p) => p[side].split(".")[0] === of && p.name !== "cycle-oils").map((p) => p.flow));

describe("the gas plant's data", () => {
  test("every tower and the drum pass on what they take in", () => {
    for (const { name } of GAS.towers) expect([name, Math.abs(pipes(name, "to") - pipes(name, "from")) < 0.02]).toEqual([name, true]);
    expect(pipes("drum", "to")).toBeCloseTo(pipes("drum", "from"), 1);
  });
  test("what enters the plant leaves it", () => {
    const [into, out] = (["from", "to"] as const).map((side) => total(GAS.pipes.filter((p) => !p[side]).map((p) => p.flow)));
    expect(into!).toBeGreaterThan(50);
    expect(into!).toBeCloseTo(out!, 1);
  });
  test("every molecule of the gas leaves as fuel, LPG or gasoline, and only the light ones as fuel", () => {
    for (const m of GAS.split) expect([m.name, Math.abs(m.enters - m.fuel - m.lpg - m.gasoline) <= 2]).toEqual([m.name, true]);
    const burned = (name: string) => { const m = GAS.split.find((s) => s.name === name)!; return m.fuel / m.enters; };
    for (const name of ["H2", "CH4", "ethylene"]) expect([name, burned(name) > 0.95]).toEqual([name, true]);
    for (const name of ["propylene", "C3H8", "isobutane", "isobutene"]) expect([name, burned(name) < 0.06]).toEqual([name, true]);
  });
  test("each tower is hotter at its foot than at its top, but for the reabsorber, whose oil comes in cold and leaves cold", () => {
    for (const s of [ABSORBER, DESORBER, STABILIZER]) expect(s.tower.trays.at(-1)!.kelvin).toBeGreaterThan(s.tower.trays[0]!.kelvin);
    for (const q of KETTLES) expect(q.ends.kelvin).toBeGreaterThan(q.of.tower.trays.at(-1)!.kelvin);
  });
  test("a file whose tower is heated in the middle is refused", () => {
    const head = "# format\tforl.plant-state\t1\n# step_s\t3600\n# inside\tGASPLANT/x\t-\tGASPLANT/drum\ntime_s\tobject\tquantity\tvalue\tunit\tlevel\tsource\n";
    const tower = [1, 2, 3].flatMap((n) => [["temperature", 300, "K"], ["pressure", 1e6, "Pa"], ["liquid_flow", 1, "kg/s"], ["vapor_flow", 1, "kg/s"], ...(n === 2 ? [["heat", 7200, "J"]] : [])].map(([q, v, u]) => `0\tGASPLANT/absorber.${n}\t${q}\t${v}\t${u}\t1\tx`));
    expect(() => gas(read(`${head}${tower.join("\n")}\n`))).toThrow("heated or cooled in the middle");
  });
});

describe("the gas plant as drawn", () => {
  test("no tray is near flooding, and none is far too wide", () => {
    for (const s of TOWERS) {
      const all = s.decks.map((_, i) => flooded(s, i));
      expect([s.name, Math.max(...all) < 0.85, Math.max(...all) > 0.7]).toEqual([s.name, true, true]);
    }
  });
  test("froth and downcomers have room on every tray", () => {
    for (const s of TOWERS) s.wet.forEach((w, i) => {
      const at = `${s.name} ${i + 1}`;
      const under = i < s.decks.length - 1 ? s.decks[i]! - s.decks[i + 1]! : s.decks[i]! - s.sump;
      expect([at, w.froth > WEIR, w.froth * 1.22 < STEP * 0.6, w.backed < (s.pans.includes(i + 1) ? DRAWN : under), w.backed > w.clear, w.down < 0.13]).toEqual([at, true, true, true, true, true]);
    });
  });
  test("oil runs over each deck from where it lands to a downcomer that takes it to the next", () => {
    for (const s of TOWERS) for (let n = 1; n < s.decks.length; n++) {
      const [down, next] = [falls(s, n), falls(s, n + 1)];
      for (const p of panels(s, n)) expect(down.some(([a, b]) => Math.abs(p.to - a) < 1e-9 || Math.abs(p.to - b) < 1e-9)).toBe(true);
      for (const [a, b] of down) for (const [c, d] of next) expect(Math.min(b, d) - Math.max(a, c)).toBeLessThan(0);
      expect(s.decks[n - 1]! - s.decks[n]!).toBeGreaterThanOrEqual(STEP - 1e-9);
    }
  });
  test("the side coolers take all oil of trays 7 and 13, and the desorber's oil enters the stabilizer at stage 10, as in the data", () => {
    expect(PANS).toEqual([7, 13]);
    expect(STABILIZER.tower.first + FEED - 1).toBe(10);
    PANS.forEach((n, i) => expect(ABSORBER.tower.trays[n - 1]!.liquid).toBeCloseTo(GAS.pipes.find((p) => p.name === `side.${i + 1}`)!.flow, 1));
  });
  test("the slider visits every stage that FORL calculates once, and what it shows is there", () => {
    expect(STOPS.length).toBe(total(GAS.towers.map((t) => t.trays.length + (t.condenser ? 1 : 0) + (t.reboiler ? 1 : 0))));
    expect(new Set(STOPS.map((s) => `${s.of.name}.${s.stage}`)).size).toBe(STOPS.length);
    for (const s of TOWERS) s.tower.trays.forEach((t, i) => {
      const stop = STOPS[stopOf(s, s.tower.first + i) - 1]!;
      expect([stop.x, stop.kelvin]).toEqual([s.x, t.kelvin]);
      expect(Math.abs(stop.y - s.decks[i]!)).toBeLessThan(STEP);
    });
  });
  test("a kettle's tubes pass its heat at 40 kW/m2, lie under its oil and touch neither the shell nor each other", () => {
    for (const q of KETTLES) {
      const area = q.tubes.length * 2 * Math.PI * TUBE.r * TUBE.long;
      expect(q.ends.watts / area / TUBE.watts).toBeCloseTo(1, 2);
      for (const [x, y] of q.tubes) {
        expect(Math.hypot(x, q.bundle + y - q.y) + TUBE.r).toBeLessThan(q.r);
        expect(q.bundle + y + TUBE.r).toBeLessThan(q.level);
      }
      expect(new Set(q.tubes.map(([x, y]) => `${x.toFixed(4)} ${y.toFixed(4)}`)).size).toBe(q.tubes.length);
      expect(TUBE.pitch).toBeGreaterThan(2 * TUBE.r);
      expect(q.level).toBeLessThan(q.of.sump);
    }
    expect(DRUM.level).toBeLessThan(DRUM.y + DRUM.r);
  });
  test("no two vessels stand in each other's way", () => {
    const all = [...TOWERS.map((s) => [s.x - s.r, s.x + s.r]), ...[DRUM, ...KETTLES].map((v) => [v.x - v.r, v.x + v.r])].sort((a, b) => a[0]! - b[0]!);
    all.slice(1).forEach(([left], i) => expect(left! - all[i]![1]!).toBeGreaterThan(0.24));
  });
  test("a phone gets fewer triangles than a desk, and both get sound ones", () => {
    const [far, near] = [0.5, 1].map((detail) => { const k = new Kit(detail); gasPlant.still(k); return k.shape(); });
    expect(near!.index.length).toBeGreaterThan(2 * far!.index.length);
    for (const s of [far!, near!]) {
      expect(s.position.every(Number.isFinite)).toBe(true);
      expect(s.index.reduce((a, b) => Math.max(a, b), 0)).toBeLessThan(s.position.length / 3);
    }
  });
  test("the page's text says what the data says", () => {
    const e = exhibits.find((x) => x.id === "gas")!;
    const m = GAS.split.find((s) => s.name === "propylene")!;
    expect(e.says).toContain(`${Math.round((1 - m.fuel / m.enters) * 100)}% of the propylene`);
    expect(e.says).toContain("81 tonnes of gas an hour");
    expect(e.reads.length).toBe(5);
  });
});
