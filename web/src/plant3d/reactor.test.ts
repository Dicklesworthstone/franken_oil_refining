/** Holds the reformer's drawing and its data to the plant's paper, and the reader to the file's format. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import train from "../../data/reformer.json";
import { inside, reach } from "../client/beds";
import { read, reformer } from "../state";
import { Kit } from "./kit";
import { CHANNEL, levels, radius, reactors, RINGS } from "./reactor";

const figures = readFileSync(join(import.meta.dir, "../../../tests/fixtures/plant/figures.tsv"), "utf8");
const printed = (quantity: string) => Number(figures.split("\n").find((l) => l.startsWith(`reformer/pashikanti\t${quantity}\t`))!.split("\t")[2]);

describe("the reformer's data", () => {
  test("sizes and inlets are the ones that the paper prints", () => {
    expect(train.density).toBe(printed("catalyst_density"));
    expect(train.open).toBe(printed("void_fraction"));
    train.beds.forEach((b, i) => {
      expect([b.catalyst, b.depth, b.pascal, b.measured]).toEqual([printed(`catalyst_${i + 1}`), printed(`bed_length_${i + 1}`), 1000 * printed(`pressure_${i + 1}`), printed(`drop_${i + 1}`)]);
      expect(b.places[0]!.kelvin).toBeCloseTo(printed(`inlet_${i + 1}`) + 273.15, 2);
      expect(b.places.map((p) => p.share)).toEqual([0, 0.2, 0.4, 0.6, 0.8, 1]);
    });
  });
  test("the beds cool the gas about as much as the plant's did", () => {
    const misses = train.beds.map((b) => Math.abs(b.places[0]!.kelvin - b.places.at(-1)!.kelvin - b.measured));
    expect(Math.max(...misses)).toBeLessThan(15);
    expect(misses.reduce((a, b) => a + b) / 4).toBeLessThan(7);
  });
  test("the gas is in a bed as long as the room between the grains lets it be", () => {
    for (const b of train.beds) {
      const room = (train.open * b.catalyst) / train.density;
      const flows = b.places.map((p) => p.flow);
      expect(b.places.at(-1)!.seconds).toBeGreaterThan(room / Math.max(...flows));
      expect(b.places.at(-1)!.seconds).toBeLessThan(room / Math.min(...flows));
    }
  });
  test("the slider goes through all of the catalyst, and readings between two places lie between theirs", () => {
    expect(reach(0)).toEqual([0, 0]);
    expect(reach(1)).toEqual([3, 1]);
    const all = train.beds.reduce((sum, b) => sum + b.catalyst, 0);
    expect(reach((train.beds[0]!.catalyst + train.beds[1]!.catalyst / 2) / all)[0]).toBe(1);
    for (const at of [0, 0.1, 0.5, 0.93, 1]) expect(inside(3, inside(3, at, "seconds"), "share", "seconds")).toBeCloseTo(at, 6);
    expect(inside(0, 0.3, "kelvin")).toBeLessThan(train.beds[0]!.places[1]!.kelvin);
    expect(inside(0, 0.3, "kelvin")).toBeGreaterThan(train.beds[0]!.places[2]!.kelvin);
  });
});

describe("the reader", () => {
  const head = "# format\tforl.plant-state\t1\n# step_s\t3600\ntime_s\tobject\tquantity\tvalue\tunit\tlevel\tsource\n";
  test("keeps an empty value apart from a zero", () => {
    expect(read(`${head}0\tA\theat\t\tJ\t\tnone\n0\tA\twork\t0\tJ\t3\tmodel:x\n`).rows.map((r) => r.value)).toEqual([undefined, 0]);
  });
  test("refuses another format, other columns, a short row and another unit", () => {
    expect(() => read(head.replace("state\t1", "state\t2"))).toThrow("forl.plant-state 1");
    expect(() => read(head.replace("level\t", ""))).toThrow("columns");
    expect(() => read(`${head}0\tA\theat\n`)).toThrow("all its columns");
    expect(() => reformer(read(`${head}0\tREFORMER\tcatalyst_density\t0.56\tt/m3\tprinted\tx\n`), figures)).toThrow("not in kg/m3");
  });
});

describe("the reactors as drawn", () => {
  test("each ring holds the plant's catalyst", () => {
    RINGS.forEach((r, i) => {
      expect(Math.PI * (r.outer ** 2 - r.inner ** 2) * (r.top - r.bottom) * train.density).toBeCloseTo(train.beds[i]!.catalyst, 3);
      expect(radius(r, 0)).toBeCloseTo(r.outer, 9);
      expect(radius(r, 1)).toBeCloseTo(r.inner, 9);
    });
  });
  test("no reactor touches the next, and the channels fit between the catalyst and the wall", () => {
    for (const r of RINGS) expect(levels(r).shell - r.outer).toBeCloseTo(CHANNEL, 9);
    for (let i = 1; i < RINGS.length; i++) expect(RINGS[i]!.x - levels(RINGS[i]!).skin - (RINGS[i - 1]!.x + levels(RINGS[i - 1]!).skin)).toBeGreaterThan(1);
  });
  test("every vertex has a place", () => {
    const k = new Kit(0.8);
    reactors.still(k);
    const { position, index } = k.shape();
    expect(position.every(Number.isFinite)).toBe(true);
    expect(index.length / 3).toBeLessThan(600_000);
  });
});
