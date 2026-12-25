/** Holds the steam reformer's data to the plant's figures and to a second solver, its rings to what rings can do, and its drawing to its flows. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { deep, SLOWED } from "../client/firebox";
import { exhibits } from "../exhibits";
import { bed, REACH, SIZE, type Lying } from "../rings";
import { read } from "../state";
import { tubes } from "../tubes";
import { BOX, BURNERS, EACH, FIRES, FLAME, FLOOR, GAP, HANG, HEADER, INNER, lane, OUTER, PITCH, RING, ROOF, ROWS, row, SHOWN, smoke, STACK, THROAT, TUBES, TUNNEL, tubeZ } from "./fired";
import { Kit } from "./kit";
import { fired } from "./machines";

const web = resolve(import.meta.dir, "../..");
const plant = join(resolve(web, ".."), "tests/fixtures/plant");
const rows = (file: string) => readFileSync(join(plant, file), "utf8").trim().split("\n").slice(1).map((l) => l.split("\t"));
const printed = new Map(rows("figures.tsv").filter(([thing]) => thing === "smr/petrokemija").map(([, quantity, value]) => [quantity!, value!]));
const figure = (quantity: string) => Number.parseFloat(printed.get(quantity)!);
const area = (r: number) => Math.PI * r * r;
const { depths } = TUBES;

describe("the tubes' data", () => {
  test("the furnace is the one that the paper prints", () => {
    expect([TUBES.count, TUBES.length, TUBES.inside, TUBES.outside, TUBES.ring * 1000, TUBES.catalyst / 1000, TUBES.fuel]).toEqual(
      ["tubes", "tube_heated_length", "tube_inside_diameter", "tube_outside_diameter", "ring_outside_diameter", "catalyst", "fuel_flow"].map(figure));
    expect(TUBES.wall - 273.15).toBeCloseTo(figure("skin_temperature"), 6);
    expect(TUBES.measured.kelvin - 273.15).toBeCloseTo(figure("outlet_temperature"), 6);
    for (const [gas, quantity] of [["methane", "outlet_methane"], ["monoxide", "outlet_carbon_monoxide"], ["dioxide", "outlet_carbon_dioxide"]] as const) expect(TUBES.measured[gas] * 100).toBeCloseTo(figure(quantity), 6);
    expect(TUBES.walls.map((w) => w.measured - 273.15).map((c) => Number(c.toFixed(6)))).toEqual([figure("outlet_before"), figure("outlet_after")]);
    // A range is printed for the walls, and its middle is what FORL is given.
    expect(TUBES.walls.map((w) => Number((w.wall - 273.15).toFixed(6)))).toEqual(["before", "after"].map((t) => (figure(`wall_low_${t}`) + figure(`wall_high_${t}`)) / 2));
  });
  test("SciPy finds the same gas at the foot of the tubes", () => {
    const second = new Map(rows("furnace_reference.tsv").filter(([run, depth]) => run === "tube-840" && Number(depth) === TUBES.length).map(([, , quantity, value]) => [quantity!, Number(value)]));
    expect(second.size).toBeGreaterThan(3);
    const celsius = second.get("celsius") ?? second.get("kelvin")! - 273.15;
    expect(Math.abs(TUBES.solved.kelvin - 273.15 - celsius)).toBeLessThan(0.1);
  });
  test("on the way down methane is used up, hydrogen grows, and the gas speeds up as it swells", () => {
    expect([depths[0]!.down, depths.at(-1)!.down, depths.length]).toEqual([0, TUBES.length, 101]);
    depths.slice(1).forEach((d, i) => {
      const b = depths[i]!;
      expect([d.down, d.turned > b.turned, d.hydrogen > b.hydrogen, d.pascal < b.pascal, d.seconds > b.seconds, d.heat > b.heat]).toEqual([d.down, true, true, true, true, true]);
      expect([d.down, d.kelvin < d.metal && d.metal < TUBES.wall]).toEqual([d.down, true]);
    });
    // The reaction drinks heat faster than the wall gives it at the very top, so the gas cools there first.
    expect(Math.min(...depths.map((d) => d.kelvin))).toBeLessThan(depths[0]!.kelvin - 1);
    expect(depths.at(-1)!.kelvin).toBe(TUBES.solved.kelvin);
  });
  test("what the walls let through is what the gas has taken up", () => {
    const wall = TUBES.count * Math.PI * TUBES.inside;
    let heat = 0;
    depths.slice(1).forEach((d, i) => (heat += ((d.flux + depths[i]!.flux) / 2) * wall * (d.down - depths[i]!.down)));
    expect(heat / depths.at(-1)!.heat).toBeCloseTo(1, 2);
    // About half of what the fuel gives, as in other such furnaces. The rest leaves with the smoke and raises steam.
    expect(depths.at(-1)!.heat / ((TUBES.fuel / 3.6) * 802_000)).toBeCloseTo(0.53, 2);
  });
  test("between two listed depths the page reads what lies between them", () => {
    const [a, b] = [depths[60]!, depths[61]!];
    expect(deep((a.down + b.down) / 2, "kelvin")).toBeCloseTo((a.kelvin + b.kelvin) / 2, 9);
    expect([deep(0, "kelvin"), deep(TUBES.length, "kelvin")]).toEqual([depths[0]!.kelvin, depths.at(-1)!.kelvin]);
  });
  test("a file that has lost carbon on the way is refused", () => {
    const gases = ["methane", "carbon_monoxide", "carbon_dioxide", "hydrogen", "steam", "nitrogen"];
    const line = (object: string, quantity: string, value: number, unit: string) => `0\t${object}\t${quantity}\t${value}\t${unit}\t3\t-`;
    const at = (depth: string, methane: number) => [line(`TUBES/design@${depth}`, "temperature", 800, "K"), ...gases.map((g) => line(`TUBES/design@${depth}`, g, g === "methane" ? methane : 1, "kmol/h"))];
    const file = ["# format\tforl.plant-state\t1", "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource", ...at("0.0000", 5), ...at("1.0000", 4)].join("\n");
    expect(() => tubes(read(file))).toThrow();
  });
});

const lying = bed(new Uint8Array(readFileSync(join(web, "data/rings.bin"))).buffer);
type V = [number, number, number];
const dot = (a: V, b: V) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V, b: V): V => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** How deep a point lies in a ring. Below zero it is outside. */
const within = (p: V, r: Lying) => {
  const d: V = [p[0] - r.x, p[1] - r.y, p[2] - r.z];
  const up = dot(d, r.axis);
  const out = Math.sqrt(Math.max(0, dot(d, d) - up * up));
  return Math.min(SIZE.half - Math.abs(up), SIZE.outer - out, out - SIZE.inner);
};

describe("the poured rings", () => {
  test("a ring is the paper's: its width, its height, and volume over surface", () => {
    const [wide, high] = printed.get("ring_outside_diameter")!.match(/[\d.]+/g)!.map(Number) as [number, number];
    expect([SIZE.outer * 2000, SIZE.half * 2000]).toEqual([wide, high]);
    const { outer, inner, half } = SIZE;
    const volume = Math.PI * (outer ** 2 - inner ** 2) * 2 * half;
    const surface = 2 * Math.PI * (outer ** 2 - inner ** 2) + 2 * Math.PI * (outer + inner) * 2 * half;
    expect(volume / surface).toBeCloseTo(figure("catalyst_characteristic_length"), 5);
    expect([RING.high, RING.hole]).toEqual([2 * half, 2 * inner]);
  });
  test("they fill the tube from its foot to its top, and none is in the wall", () => {
    expect(lying[0]!.y).toBeLessThan(0.02);
    expect(lying.at(-1)!.y).toBeGreaterThan(TUBES.length - 0.03);
    const out = lying.map((r) => {
      const away = Math.hypot(r.x, r.z);
      const lean = Math.abs(r.x * r.axis[0] + r.z * r.axis[2]) / Math.max(away, 1e-9);
      return away + SIZE.half * lean + SIZE.outer * Math.sqrt(Math.max(0, 1 - lean * lean)) - INNER;
    });
    expect(Math.max(...out)).toBeLessThan(2e-4);
  });
  test("no two of them share more than a sliver of room", () => {
    let most = 0;
    lying.forEach((a, i) => {
      const side = cross(Math.abs(a.axis[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0], a.axis);
      const x = side.map((v) => v / Math.hypot(...side)) as V;
      const z = cross(x, a.axis);
      for (let j = i + 1; j < lying.length && lying[j]!.y - a.y < 2 * REACH; j++) {
        const b = lying[j]!;
        if (Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z) > 2 * REACH) continue;
        for (const h of [-1, -0.5, 0, 0.5, 1]) for (let k = 0; k < 60; k++) {
          const [c, s] = [Math.cos((k / 30) * Math.PI) * SIZE.outer, Math.sin((k / 30) * Math.PI) * SIZE.outer];
          most = Math.max(most, within([0, 1, 2].map((n) => [a.x, a.y, a.z][n]! + c * x[n]! + s * z[n]! + h * SIZE.half * a.axis[n]!) as V, b));
        }
      }
    });
    expect(most).toBeLessThan(5e-4);
  });
  test("they lie as loosely all the way up, with a little more than half of the tube left to the gas", () => {
    const ring = Math.PI * (SIZE.outer ** 2 - SIZE.inner ** 2) * 2 * SIZE.half;
    for (let y = 0.5; y < TUBES.length - 0.5; y += 1) {
      const here = lying.filter((r) => r.y >= y && r.y < y + 1).length;
      const free = 1 - (here * ring) / area(INNER);
      expect([y, free > 0.52 && free < 0.6]).toEqual([y, true]);
    }
  });
  test("a file cut short is refused", () => {
    expect(() => bed(new Uint8Array(readFileSync(join(web, "data/rings.bin"))).buffer.slice(0, -2))).toThrow("another length");
  });
});

describe("the furnace as drawn", () => {
  test("all tubes hang in it, and there is one burner for four of them on either side", () => {
    expect([ROWS * EACH, BURNERS, FIRES.length * 4]).toEqual([TUBES.count, 143, EACH]);
    expect([OUTER - INNER, ROOF - FLOOR]).toEqual([(TUBES.outside - TUBES.inside) / 2, TUBES.length]);
    expect(PITCH).toBeGreaterThan(TUBES.outside * 2);
    expect(tubeZ(EACH - 1) - OUTER).toBeGreaterThan(BOX.back + 0.2);
    expect(Math.abs(row(0)) + OUTER).toBeLessThan(BOX.half);
    expect(SHOWN).toBeLessThan(ROWS);
  });
  test("flames keep off the tubes, and the tunnels leave room between them", () => {
    expect(FLAME).toBeGreaterThan(2);
    expect(FLAME).toBeLessThan(TUBES.length / 3);
    expect(THROAT).toBeLessThan(0.31);
    expect(GAP - TUNNEL.wide).toBeGreaterThan(TUBES.outside * 3);
    for (let i = 0; i < ROWS; i++) expect((lane(i) + lane(i + 1)) / 2).toBeCloseTo(row(i), 9);
  });
  test("the ways out are wide enough for the smoke: slow past the tubes, faster in the tunnels and the stack", () => {
    const volume = (kelvin: number) => (smoke * 8.314462618 * kelvin) / 101_325;
    expect(volume(1300) / (2 * BOX.half * -BOX.back)).toBeLessThan(2);
    const tunnel = volume(1300) / (ROWS + 1) / ((TUNNEL.wide - 2 * TUNNEL.brick) * (TUNNEL.high - TUNNEL.brick));
    expect(tunnel).toBeGreaterThan(8);
    expect(tunnel).toBeLessThan(20);
    expect(volume(450) / area(STACK.r)).toBeGreaterThan(10);
    expect(volume(450) / area(STACK.r)).toBeLessThan(20);
  });
  test("the tubes hang from above the pipes that feed them", () => {
    expect(HANG).toBeGreaterThan(HEADER.y + HEADER.r + 1);
    expect(HEADER.y).toBeGreaterThan(ROOF + 1);
  });
  test("it can be drawn, coarse for a phone and fine for a desk", () => {
    const [coarse, fine] = [1.2, 1.5].map((detail) => {
      const k = new Kit(detail);
      fired.still(k);
      const s = k.shape();
      expect(s.position.every(Number.isFinite)).toBe(true);
      return s.index.length / 3;
    });
    expect(fine!).toBeGreaterThanOrEqual(coarse!);
    expect(fine!).toBeLessThan(550_000);
  });
  test("the page gives the plant's number beside FORL's, and says how much slower its gas is", () => {
    const { says, solved, pace } = exhibits.find((e) => e.id === "steam")!;
    const [hotter, cooler] = TUBES.walls as [(typeof TUBES.walls)[number], (typeof TUBES.walls)[number]];
    for (const of of ["measured", "solved"] as const) expect(says).toContain(`${(hotter[of] - cooler[of]).toFixed(1)} °C`);
    for (const t of [TUBES.measured, TUBES.solved]) expect(solved).toContain(`${Math.round(t.kelvin - 273.15)} °C`);
    expect(pace).toContain(`${SLOWED} times`);
  });
});
