/** Holds the steam turbine's data to FORL's day, its blades to the steam that they were laid out for, its drawing to a machine that can turn, and its streaks to the steam's ways. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { hourAt, lifted, opened, SLOWED, timed, wayOf } from "../client/wheels";
import { exhibits } from "../exhibits";
import { read } from "../state";
import { turbine } from "../turbine";
import { bladeCut, laid, LAST, leaving, ofPart, outline, relative, ROOMS, ROWS, SET, TAPS, vaneCut, walls, way, type Cut } from "./blading";
import { Kit } from "./kit";
import { band, banded, bore, INSIDE, MOUTH, outside, PIPES, reach, shaft, spread, stays, steamTurbine, VALVES, vanesOf } from "./turbine";

const web = resolve(import.meta.dir, "../..");
const TAU = Math.PI * 2;
const sum = (all: number[]) => all.reduce((a, b) => a + b, 0);
/** What a kilogram gives in each part [J]. */
const given = SET.parts.map((p) => p.power / p.steam);

describe("the turbine's data", () => {
  test("three parts, nineteen wheels and the 24 hours of FORL's day", () => {
    expect([SET.parts.length, SET.stages.length, SET.hours.length, SET.speed]).toEqual([3, 19, 24, 50]);
    expect(SET.parts.map((_, i) => ofPart(i + 1).length)).toEqual([6, 6, 7]);
  });
  test("the wheels of a part take from the steam what FORL says that the part gives", () => {
    SET.parts.forEach((_, i) => {
      const work = sum(SET.stages.filter((s) => s.part === i + 1).map((s) => s.work));
      expect(work / given[i]!).toBeCloseTo(1, 4);
    });
  });
  test("from wheel to wheel the steam has less pressure, is colder and takes up more room, and it gets wet only near the end", () => {
    let was = SET.live;
    for (const { behind } of SET.stages) {
      expect([behind.pascal < was.pascal, behind.kelvin < was.kelvin, behind.volume > was.volume, behind.dry <= was.dry]).toEqual([true, true, true, true]);
      was = behind;
    }
    expect(SET.stages.filter((s) => s.behind.dry < 1).every((s) => s.part === 3)).toBe(true);
    expect(was.dry).toBeGreaterThan(0.85);
  });
  test("in no hour does a part get more than it can swallow, and what goes by it goes on", () => {
    for (const [h, hour] of SET.hours.entries()) {
      hour.through.forEach((t, i) => expect([h, i, t <= SET.parts[i]!.steam * 1.0001, hour.around[i]! >= 0]).toEqual([h, i, true, true]));
      const { live, taps, condenser } = hourAt(h / 23);
      expect(taps.every((t) => t >= 0)).toBe(true);
      expect(live - sum(taps)).toBeCloseTo(condenser, 6);
    }
  });
  test("a file with another unit in it is refused", () => {
    const line = (time: number, object: string, quantity: string, value: number, unit: string) => `${time}\t${object}\t${quantity}\t${value}\t${unit}\t1\t-`;
    const file = (...more: string[]) => read(["# format\tforl.plant-state\t1", "# step_s\t3600", "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource",
      ...Array.from({ length: 24 }, (_, h) => line(h * 3600, "TURBINE", "power", 1e7, "W")), ...more].join("\n"));
    expect(() => turbine(file(line(0, "BLADES", "speed", 3000, "1/min")))).toThrow("not in 1/s");
    expect(() => turbine(read(["# format\tforl.plant-state\t1", "# step_s\t3600", "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource", line(0, "TURBINE", "power", 1e7, "W")].join("\n")))).toThrow("not 24 hours");
  });
});

describe("the blades", () => {
  test("they are as long as the steam behind them needs", () => {
    for (const row of ROWS) {
      const room = Math.PI * (row.tip ** 2 - row.foot ** 2) * row.axial;
      expect(room / (SET.parts[row.part - 1]!.steam * SET.stages[row.n - 1]!.behind.volume)).toBeCloseTo(1, 6);
    }
    for (const part of [1, 2, 3]) {
      const long = ofPart(part).map((r) => r.tip - r.foot);
      expect(long).toEqual([...long].sort((a, b) => a - b));
    }
  });
  test("they are bent for the work that the steam gives them: at the foot, in the middle and at the tip", () => {
    for (const row of ROWS) for (const t of [0, 0.25, 0.5, 0.75, 1]) {
      const r = row.foot + (row.tip - row.foot) * t;
      const u = TAU * SET.speed * r;
      const [comes, goes] = relative(row, r);
      const turned = row.axial * (Math.tan(comes) - Math.tan(goes));
      expect((u * turned) / SET.stages[row.n - 1]!.work).toBeCloseTo(1, 6);
      // As the nozzles let it go, so it comes to the blades that run away from it.
      expect(row.axial * Math.tan(leaving(row, r)) - u).toBeCloseTo(row.axial * Math.tan(comes), 6);
    }
  });
  test("the drawn blade begins and ends in the directions that the steam has there", () => {
    for (const row of ROWS) for (const t of [0, 0.5, 1]) {
      const cut = bladeCut(row, t);
      relative(row, cut.r).forEach((way, end) => expect(cut.way(end)).toBeCloseTo(way, 9));
      const nozzle = vaneCut(row, t);
      expect([nozzle.way(0), nozzle.way(1)]).toEqual([0, leaving(row, nozzle.r)]);
    }
  });
  test("their tips stay slower than steel can bear, and the last ones are the only long ones", () => {
    // The makers' longest steel blades run at some 450 to 650 m/s at the tip.
    expect(TAU * SET.speed * LAST.tip).toBeLessThan(450);
    for (const row of ROWS) expect([row.n, row.foot > shaft(row) + 0.05, (row.tip - row.foot) / (2 * row.r) < 0.32]).toEqual([row.n, true, true]);
  });
  test("between two neighbors the steam has the room that it needs to leave at its angle: on the wheels and in the nozzles", () => {
    /** The narrowest place between a cut and its neighbor's, over the width of a stream that leaves between them at the last angle. */
    const open = (cut: Cut, all: number) => {
      const apart = (TAU * cut.r) / all;
      const line = outline(cut, 96);
      const near = Math.min(...line.flatMap(([x, y]) => line.map(([u, v]) => Math.hypot(x - u, y - v - apart))));
      return near / (apart * Math.cos(cut.way(1)));
    };
    for (const row of ROWS) for (const t of [0, 0.5, 1]) for (const [what, share, low, high] of [["blade", open(bladeCut(row, t), row.blades), 0.7, 1.4], ["nozzle", open(vaneCut(row, t), row.vanes), 0.9, 1.15]] as const)
      expect([row.n, t, what, share > low && share < high]).toEqual([row.n, t, what, true]);
  });
});

describe("the machine as drawn", () => {
  test("nothing that turns meets anything that stands still", () => {
    ROWS.forEach((row, i) => {
      // The wheel between the nozzles before it and those behind it, and its rim, which is 3 mm wider on both sides.
      expect([row.n, row.wheel[0] - 0.003 > row.nozzle[1]]).toEqual([row.n, true]);
      const next = ROWS[i + 1];
      if (next) expect([row.n, next.nozzle[0] > row.wheel[1] + 0.003, next.part !== row.part || reach(row) < next.nozzle[0] + 0.002]).toEqual([row.n, true, true]);
      // The blades themselves, all round their outline and with all their length.
      const mid = (row.wheel[0] + row.wheel[1]) / 2;
      for (const t of [0, 0.5, 1]) for (const [x] of laid(bladeCut(row, t), mid, 1, 24)) expect([row.n, t, x > row.nozzle[1] + 0.002 && x < (next?.nozzle[0] ?? Infinity) - 0.002]).toEqual([row.n, t, true]);
      expect([row.n, bore(row) > row.tip + (banded(row) ? band(row) + 0.011 : 0.008)]).toEqual([row.n, true]);
    });
  });
  test("the casing holds every ring of nozzles, and is thicker outside than inside everywhere", () => {
    for (let i = 1; i < INSIDE.length; i++) expect([i, INSIDE[i]![1] >= INSIDE[i - 1]![1]]).toEqual([i, true]);
    for (const row of ROWS) for (const x of [row.nozzle[0] + 0.01, reach(row)]) expect([row.n, outside(x) - bore(row) > 0.04]).toEqual([row.n, true]);
    // At the far end the walls hold back a sixth of an atmosphere or less, at the near one 40 bar.
    expect(outside(ROWS[1]!.nozzle[0]) - bore(ROWS[1]!)).toBeGreaterThan(0.09);
  });
  test("where the saw went, no nozzle was cut in two", () => {
    for (const row of ROWS) {
      const left = vanesOf(row);
      const [low, high] = spread(row);
      expect(left.length / row.vanes).toBeGreaterThan(0.55);
      expect(left.length / row.vanes).toBeLessThan(0.75);
      for (const a of left) expect([row.n, stays(a + low), stays(a + high), a + low > Math.PI / 2, a + high < TAU]).toEqual([row.n, true, true, true, true]);
    }
  });
  test("the taps leave from the rooms between the parts, and their pipes fit between the walls", () => {
    TAPS.forEach(([a, b], i) => {
      expect(b - a).toBeCloseTo(ROOMS[i]! + 0.012 + 0.12 * (ofPart(i + 1).at(-1)!.tip - ofPart(i + 1).at(-1)!.foot), 6);
      const { x, r } = PIPES.taps[i]!;
      expect([i, x - r > a, x + r < b]).toEqual([i, true, true]);
    });
    // Steam in pipes goes some 20 to 60 m/s: slower costs steel, faster costs pressure.
    const volume = [SET.stages[5]!, SET.stages[11]!].map((s) => s.behind.volume);
    const most = [0, 1].map((i) => Math.max(...SET.hours.map((_, h) => hourAt(h / 23).taps[i]!)));
    PIPES.taps.forEach(({ r }, i) => expect([i, (most[i]! * volume[i]!) / (Math.PI * r * r) < 90]).toEqual([i, true]));
    expect((Math.max(...SET.hours.map((h) => h.through[0]!)) * SET.live.volume) / (Math.PI * PIPES.live ** 2)).toBeLessThan(60);
  });
  test("it can be drawn, coarse for a phone and fine for a desk", () => {
    const count = [0.7, 1.2].map((detail) => {
      const size = (work: (k: Kit) => void) => {
        const k = new Kit(detail);
        work(k);
        const s = k.shape();
        expect(s.position.every(Number.isFinite)).toBe(true);
        return s.index.length / 3;
      };
      const part = steamTurbine.parts;
      return size(steamTurbine.still) + size(part.rotor!) + size(part.bar!) + 3 * size(part.plug!) + sum(ROWS.map((r) => r.blades * size(part[`blade${r.n}`]!) + vanesOf(r).length * size(part[`vane${r.n}`]!)));
    });
    expect(count[0]!).toBeLessThan(count[1]!);
    expect(count[1]!).toBeLessThan(600_000);
  });
});

describe("the hour's steam", () => {
  test("the slider goes through the day hour by hour", () => {
    expect([0, 0.5, 1].map((at) => hourAt(at).hour)).toEqual([0, 12, 23]);
    expect(new Set(Array.from({ length: 24 }, (_, h) => hourAt(h / 23).hour)).size).toBe(24);
  });
  test("more steam lifts the bar further, and one valve opens after the other", () => {
    const by = SET.hours.map((h, i) => [h.through[0]!, lifted(i / 23)] as const).sort((a, b) => a[0] - b[0]);
    by.slice(1).forEach(([, lift], i) => expect(lift).toBeGreaterThanOrEqual(by[i]![1]));
    expect(opened(0)).toEqual([0, 0, 0]);
    expect(opened(VALVES.slack * 0.9).filter((v) => v > 0)).toHaveLength(1);
    expect(opened(VALVES.slack * 2).filter((v) => v > 0)).toHaveLength(2);
    expect(opened(VALVES.lift).filter((v) => v > 0)).toHaveLength(3);
  });
  test("every way starts in the valves, stays between the walls that hold the steam, and ends in its tap or in the condenser", () => {
    for (const parts of [1, 2, 3]) for (const share of [0.0625, 0.5, 0.9375]) {
      const all = wayOf(share, parts);
      expect([all[0]!.valve, all[0]!.x]).toEqual([1, VALVES.x]);
      const inside = all.filter((p) => p.x >= ROWS[0]!.nozzle[0] && p.x <= ofPart(parts).at(-1)!.wheel[1] && !p.out && !p.valve);
      expect(inside.length).toBeGreaterThan(50);
      for (const p of inside) expect([parts, p.r > walls(p.x)[0] - 1e-9, p.r < walls(p.x)[1] + 1e-9]).toEqual([parts, true, true]);
      const end = all.at(-1)!;
      if (parts < 3) expect([end.out, end.x, end.r > outside(end.x)]).toEqual([1, PIPES.taps[parts - 1]!.x, true]);
      else expect([end.x > MOUTH[0], end.dry < 1]).toEqual([true, true]);
    }
  });
  test("between the wheels it goes as fast as the blades were bent for, and passes them without going through one", () => {
    for (const row of ROWS) {
      const on = way(0.5, 3).filter((p) => p.x >= row.wheel[0] - 1e-9 && p.x <= row.wheel[1] + 1e-9);
      const [comes, goes] = [on[0]!, on.at(-1)!];
      // The steam gives what its whirl loses, times the blades' speed.
      expect((TAU * SET.speed * (comes.round * comes.r - goes.round * goes.r)) / SET.stages[row.n - 1]!.work).toBeCloseTo(1, 6);
      expect(comes.axial).toBe(row.axial);
    }
  });
  test("equal steps of time are longer where the steam is faster", () => {
    const [a, b] = [new Float32Array(5 * 8), 5 * 4];
    const spot = (x: number, axial: number, round = 0) => ({ x, r: 1, axial, round, kelvin: 300, dry: 1, valve: 0, out: 0 });
    expect(timed([spot(0, 1), spot(2, 1), spot(2.0000001, 5), spot(12, 5)], 5, a, 0, b)).toBeCloseTo(4, 3);
    expect([a[4]!, a[8]!, a[12]!, a[16]!].map((v) => Number(v.toFixed(2)))).toEqual([1, 2, 7, 12]);
  });
});

test("the page and the document say what the data say", () => {
  const e = exhibits.find((x) => x.id === "turbine")!;
  const powers = SET.hours.map((h) => h.power / 1e6);
  expect(e.heading).toContain(`${Math.round(sum(powers) / 24)} megawatts`);
  expect(e.says).toContain(`${ROWS.length} wheels`);
  expect(e.says).toContain(`from ${Math.round((ROWS[0]!.tip - ROWS[0]!.foot) * 100)} to ${Math.round((LAST.tip - LAST.foot) * 100)} centimeters`);
  expect(e.pace).toContain(`${SLOWED} times`);
  const twin = readFileSync(join(web, "TWIN.md"), "utf8").replace(/\s+/g, " ");
  expect(twin).toContain(`between ${Math.min(...powers).toFixed(1)} and ${Math.max(...powers).toFixed(1)} MW, ${(sum(powers) / 24).toFixed(1)} MW on average`);
  expect(twin).toContain(`the tips of the last blades run at ${(TAU * SET.speed * LAST.tip).toFixed(0)} m/s`);
  expect(twin).toContain("two of four real machines within 1% and 8%, and two about twice as strong as they are");
});
