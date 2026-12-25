/** Holds the clogging exchanger's data to the refinery's figures, its drawing to what is printed, and its streaks to the ways that the oils have. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { crudeWay, dayAt, residueWay, SLOWED, timed } from "../client/crust";
import { exchanger, PERIOD, thick } from "../exchanger";
import { exhibits, strayed } from "../exhibits";
import { read } from "../state";
import { BAFFLES, baffle, bundle, CHANNEL, CLOG, DISH, EDGE, ENDS, HIGH, INNER, LANE, LONG, LOW, MOUTH, NOZZLE, OUTER, PITCH, R, ROOM, ROWS, SAWN, SHEET, SPLIT, TUBES, under } from "./bundle";
import { Kit } from "./kit";
import { chord } from "./trayed";

const web = resolve(import.meta.dir, "../..");
const plant = join(resolve(web, ".."), "tests/fixtures/plant");
const rows = (file: string) => readFileSync(join(plant, file), "utf8").trim().split("\n").slice(1).map((l) => l.split("\t"));
const printed = new Map(rows("figures.tsv").filter(([thing]) => thing === "preheat/e02ab-e05ab").map(([, quantity, value]) => [quantity!, Number(value)]));
const [clean, dirty] = [CLOG.days[0]!, CLOG.days.at(-1)!];

describe("the exchanger's data", () => {
  test("the exchanger is the one that the paper prints", () => {
    expect([CLOG.shells, CLOG.passes, CLOG.tubes, CLOG.inside * 1000, CLOG.outside * 1000]).toEqual(["shells", "tube_passes", "tubes", "tube_inner", "tube_outer"].map((q) => printed.get(q)!));
    // As long as the surface makes them that FORL set on the first period.
    const area = rows("slow_reference.tsv").find((r) => r[0] === "preheat" && r[2] === "area_m2")!;
    expect(CLOG.shells * CLOG.tubes * Math.PI * CLOG.outside * CLOG.length).toBeCloseTo(Number(area[3]), 0);
  });
  test("the plant's meters and its crust are those of the period that nothing was set to", () => {
    expect(PERIOD).toBe("E05-P3");
    const table = rows("preheat_fouling.tsv").filter(([period]) => period === PERIOD);
    expect(CLOG.meters.map((m) => [m.residueIn, m.residueOut, m.crudeIn, m.crudeOut].map((k) => (k - 273.15).toFixed(1)))).toEqual(table.map((r) => r.slice(3, 7)));
    expect(CLOG.crusts.map((c) => [c.day, Number((c.crust * 1e3).toFixed(4))])).toEqual(rows("preheat_resistance.tsv").filter(([period]) => period === PERIOD).map(([, day, r]) => [Number(day), Number(r)]));
  });
  test("the crust only grows, starts from the plant's, and takes away more and more of the heat", () => {
    expect(clean.crust).toBeCloseTo(CLOG.crusts[0]!.crust, 9);
    CLOG.days.slice(1).forEach((d, i) => expect([d.day, d.crust > CLOG.days[i]!.crust, d.thick > CLOG.days[i]!.thick]).toEqual([5 * (i + 1), true, true]));
    expect(1 - clean.heat / clean.clean).toBeLessThan(0.2);
    expect(1 - dirty.heat / dirty.clean).toBeGreaterThan(0.6);
  });
  test("what the crude takes up is what the residue gives, by heats that an oil can have", () => {
    for (const d of CLOG.days) {
      const m = CLOG.meters.findLast((w) => w.day <= d.day)!;
      const [crude, residue] = [d.heat / (m.crudeFlow * (d.crude - m.crudeIn)), d.heat / (m.residueFlow * (m.residueIn - d.residue))];
      for (const heat of [crude, residue]) expect([d.day, heat > 2300 && heat < 3100]).toEqual([d.day, true]);
    }
  });
  test("a layer as thick as the page says resists as much as FORL says", () => {
    for (const d of CLOG.days) expect(((OUTER / CLOG.conducts) * Math.log(INNER / (INNER - d.thick))) / d.crust).toBeCloseTo(1, 2);
    expect([thick(0, CLOG.inside, CLOG.outside), thick(0.1, CLOG.inside, CLOG.outside) < INNER]).toEqual([0, true]);
  });
  test("between two rows the crust grows evenly, and at both ends of the slider stands the row itself", () => {
    expect([dayAt(0).day, dayAt(0).thick, dayAt(1).day, dayAt(1).thick]).toEqual([0, clean.thick, 300, dirty.thick]);
    const [a, b] = [CLOG.days[20]!, CLOG.days[21]!];
    expect(dayAt(20.5 / 60).thick).toBeCloseTo((a.thick + b.thick) / 2, 9);
    expect(dayAt(20.5 / 60).meters.day).toBe(85);
  });
  test("a file with another unit in it, or without a day, is refused", () => {
    const line = (object: string, quantity: string, value: number, unit: string) => `0\t${object}\t${quantity}\t${value}\t${unit}\t2\t-`;
    const file = (...more: string[]) => read(["# format\tforl.plant-state\t1", "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource",
      ...[["shells", 2, "count"], ["passes", 4, "count"], ["tubes", 880, "count"], ["inside_diameter", 0.02, "m"], ["outside_diameter", 0.025, "m"]].map(([q, v, u]) => line("EXCHANGER", q as string, v as number, u as string)), ...more].join("\n"));
    expect(() => exchanger(file(line("EXCHANGER", "area", 600, "ft2")))).toThrow("not in m2");
    expect(() => exchanger(file(line("EXCHANGER", "area", 600, "m2"), line(`EXCHANGER/${PERIOD}@0`, "crust", 0.001, "m2 K/W"), line(`EXCHANGER/${PERIOD}@2`, "crust", 0.001, "m2 K/W")))).toThrow("leaves out a day");
  });
});

describe("the exchanger as drawn", () => {
  test("880 tubes stand in four equal passes, clear of each other, of the plates between the passes and of the shell", () => {
    expect([TUBES.length, new Set(TUBES.map((t) => t.map((v) => v.toFixed(5)).join())).size]).toEqual([CLOG.tubes, CLOG.tubes]);
    const passes = [[SPLIT, R], [0, SPLIT], [-SPLIT, 0], [-R, -SPLIT]].map(([low, high]) => TUBES.filter(([, y]) => y - OUTER > low! && y + OUTER < high!).length);
    expect(passes).toEqual([220, 220, 220, 220]);
    let near = Infinity;
    TUBES.forEach((a, i) => TUBES.slice(i + 1).forEach((b) => (near = Math.min(near, Math.hypot(a[0] - b[0], a[1] - b[1])))));
    expect(near).toBeCloseTo(PITCH, 9);
    // Makers leave a quarter of a tube between two, and more where they have to clean there.
    expect(PITCH / (2 * OUTER)).toBeGreaterThan(1.25);
    expect(Math.max(...TUBES.map(([z, y]) => Math.hypot(z, y))) + OUTER).toBeLessThan(DISH.r);
    expect([DISH.r < SHEET.floats, SHEET.floats < R, LANE > 0.012]).toEqual([true, true, true]);
    expect(SAWN).toHaveLength(ROWS.length * 2);
  });
  test("each baffle leaves a window where the one before it had none, and no tube is cut by its edge", () => {
    for (let i = 1; i < BAFFLES; i++) expect(under(i, true)).toBe(!under(i - 1, true));
    for (const { y } of ROWS) expect(Math.abs(y - EDGE)).toBeGreaterThan(OUTER);
    expect([baffle(0) - SHEET.left[1], SHEET.right[0] - baffle(BAFFLES - 1)].map((v) => v.toFixed(6))).toEqual([ROOM.toFixed(6), ROOM.toFixed(6)]);
    // A window of a fifth to a third of the shell's width is usual, and so are rooms of a fifth to all of it.
    expect((R - EDGE) / (2 * R)).toBeGreaterThan(0.18);
    expect((R - EDGE) / (2 * R)).toBeLessThan(0.33);
    expect(ROOM / (2 * R)).toBeGreaterThan(0.2);
  });
  test("one shell stands clear of the other, and the pipes keep within the parts that they lead to", () => {
    expect(HIGH - LOW).toBeGreaterThan(2 * R + 0.3);
    expect(MOUTH - NOZZLE.crude).toBeGreaterThan(-CHANNEL);
    expect(MOUTH + NOZZLE.crude).toBeLessThan(-0.07);
    for (const x of ENDS) expect([x - NOZZLE.residue > SHEET.left[1] + 0.07, x + NOZZLE.residue < SHEET.right[0]]).toEqual([true, true]);
  });
  test("it can be drawn, coarse for a phone and fine for a desk", () => {
    const [coarse, fine] = [1.2, 1.5].map((detail) => {
      const k = new Kit(detail);
      bundle.still(k);
      const s = k.shape();
      expect(s.position.every(Number.isFinite)).toBe(true);
      return s.index.length / 3;
    });
    expect(fine!).toBeGreaterThanOrEqual(coarse!);
    expect(fine!).toBeLessThan(400_000);
  });
});

describe("the ways of the oils", () => {
  const rowsOut = ROWS.filter((r) => r.outer).length;
  test("crude goes four times along the tubes, each time in a row that is there", () => {
    for (let q = 0; q < rowsOut; q++) {
      const way = crudeWay(q, dirty.thick, dirty.speed);
      const long = way.slice(1).flatMap((s, i) => (Math.abs(s.x - way[i]!.x) > LONG * 0.99 ? [s] : []));
      expect(long.map((s) => ROWS.some((r) => Math.abs(r.y - Math.abs(s.y)) < 1e-9))).toEqual([true, true, true, true]);
      expect(long.map((s) => s.y)).toEqual([...long.map((s) => s.y)].sort((a, b) => a - b));
      // It never leaves the shell but by the nozzles, and in the dish it stays in the dish.
      for (const s of way) if (Math.abs(s.y) < R) expect([q, s.x > -CHANNEL && s.x < DISH.x + DISH.deep, Math.hypot(s.y) < R]).toEqual([q, true, true]);
    }
  });
  test("a narrower bore makes the same crude faster, by as much as it is narrower", () => {
    const pipe = (thickness: number) => Math.max(...crudeWay(3, thickness, 2).filter((s) => s.back < INNER).map((s) => s.speed));
    expect(pipe(0)).toBeCloseTo(2, 9);
    expect(pipe(dirty.thick) / pipe(0)).toBeCloseTo((INNER / (INNER - dirty.thick)) ** 2, 9);
  });
  test("residue passes each baffle through its window and never through its plate", () => {
    for (const upper of [true, false]) for (const u of [0.05, 0.35, 0.5, 0.95]) {
      const way = residueWay(u, 0.3, upper);
      for (let i = 0; i < BAFFLES; i++) {
        const at = way.slice(1).flatMap((s, n) => ((s.x - baffle(i)) * (way[n]!.x - baffle(i)) <= 0 ? [s.y] : []));
        expect(at.length).toBeGreaterThan(0);
        for (const y of at) expect([i, upper, under(i, upper) ? y < -EDGE + 1e-9 : y > EDGE - 1e-9]).toEqual([i, upper, true]);
      }
      expect(way.every((s) => s.x > SHEET.left[1] && s.x < SHEET.right[0])).toBe(true);
    }
  });
  test("equal steps of time are longer where the oil is faster", () => {
    const out = new Float32Array(5 * 4);
    const all = timed([{ x: 0, y: 0, up: 0, back: 0, speed: 1 }, { x: 2, y: 0, up: 0, back: 0, speed: 1 }, { x: 2, y: 6, up: 0, back: 0, speed: 5 }], 5, out, 0);
    expect(all).toBeCloseTo(4, 9);
    expect([out[4], out[8], out[13], out[17]].map((v) => Number(v!.toFixed(3)))).toEqual([1, 2, 3, 6]);
  });
});

test("the page and the document say what the data say", () => {
  const e = exhibits.find((x) => x.id === "exchanger")!;
  expect(e.heading).toContain(`${Math.round(dirty.thick * 1e3)} millimeters`);
  expect(e.heading).toContain(`${Math.round((1 - dirty.heat / dirty.clean) * 100)}%`);
  expect(e.pace).toContain(`${SLOWED} times`);
  const off = CLOG.meters.map((m) => Math.abs(CLOG.days.find((d) => d.day === m.day)!.crude - m.crudeOut));
  const twin = readFileSync(join(web, "TWIN.md"), "utf8").replace(/\s+/g, " ");
  expect(twin).toContain(`The crude leaves ${strayed.toFixed(1)} °C from the plant's reading on average, and ${Math.max(...off).toFixed(1)} °C at worst.`);
  const at = (k: number) => (INNER * (1 - Math.exp((-k * dirty.crust) / OUTER)) * 1e3).toFixed(1);
  expect(twin).toContain(`With 0.2 the crust at the end would be ${at(0.2)} mm thick, with 0.4 it would be ${at(0.4)} mm.`);
  expect(chord(0, R)).toBe(R);
});
