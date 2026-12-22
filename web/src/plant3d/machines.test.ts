/** Holds the drawn machines to the physics that moves them: gears that fit, a belt in its grooves, a piston in its bore. */
import { beforeAll, describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { furnace_size, gear_facts, gear_outline, initSync, Plant } from "../../motion/dist/forl_web_motion.js";
import { PILE, POSE, SHOWS } from "../client/motion";
import { print, plant } from "./light";
import { COMP, DRIVE, FIRE, meshed, timing } from "./machines";
import { HEAP } from "./moving";
import { grove, GROVE, SPRAY } from "./trees";
import { TOWER } from "./tower";
import { SOCK } from "./yard";

const root = join(import.meta.dir, "../..");
const TAU = Math.PI * 2;
beforeAll(() => void initSync({ module: readFileSync(join(root, "motion/dist/forl_web_motion_bg.wasm")) }));
const fresh = () => {
  const p = new Plant(7, new Float64Array([TOWER.x, TOWER.mouth, TOWER.z, SOCK.x, SOCK.top, SOCK.z]));
  p.set(0.7, 0.7, 0.6, 0.9, true);
  return p;
};

type P = [number, number];
const pairs = (flat: Float32Array): P[] => Array.from({ length: flat.length / 2 }, (_, i) => [flat[i * 2]!, flat[i * 2 + 1]!]);
/** How far a point is from an outline: above zero outside, below zero inside. */
function outside([x, y]: P, outline: P[]): number {
  let near = Infinity;
  let within = false;
  for (let i = 0, j = outline.length - 1; i < outline.length; j = i++) {
    const [[ax, ay], [bx, by]] = [outline[j]!, outline[i]!];
    if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) within = !within;
    const t = Math.max(0, Math.min(1, ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2)));
    near = Math.min(near, Math.hypot(x - ax - t * (bx - ax), y - ay - t * (by - ay)));
  }
  return within ? -near : near;
}

describe("K-201, the blower", () => {
  test("the teeth touch and never cut in, all the way round and under load", () => {
    const [wheel, pinion] = [pairs(gear_outline(0, 24)), pairs(gear_outline(1, 24))];
    const [centres, , , backlash] = gear_facts() as unknown as [number, number, number, number];
    const touch = backlash / 2 / (centres * (23 / 94));
    const p = fresh();
    for (let i = 0; i < 400; i++) p.step(1 / 60, SHOWS.blower, 1, 1, 1, 0);
    let [deepest, widest] = [Infinity, -Infinity];
    for (let i = 0; i < 60; i++) {
      p.step(1 / 60, SHOWS.blower, 1, 1 / 60, 1, 0);
      const pose = p.pose();
      const [a, b] = [pose[POSE.wheel]!, pose[POSE.pinion]! - touch];
      // Seen along the shafts, the wheel turns by +a and the pinion by -b, `centres` apart.
      const turned = ([x, y]: P, by: number): P => [x * Math.cos(by) - y * Math.sin(by), x * Math.sin(by) + y * Math.cos(by)];
      let gap = Infinity;
      for (const q of pinion) {
        const [x, y] = turned(q, -b);
        if (x > -centres * 0.18) continue;
        gap = Math.min(gap, outside(turned([x + centres, y], -a), wheel));
      }
      deepest = Math.min(deepest, gap);
      widest = Math.max(widest, gap);
    }
    // A loaded tooth bends by a few micrometres, and the page's angles are 32-bit.
    expect(deepest).toBeGreaterThan(-30e-6);
    expect(widest).toBeLessThan(backlash);
  }, 30_000);
});

describe("K-101, the compressor", () => {
  test("the pistons sweep the bore and clear both heads", () => {
    const p = fresh();
    let [near, far] = [Infinity, -Infinity];
    for (let i = 0; i < 900; i++) {
      p.step(1 / 240, SHOWS.compressor, 1, 1, 1, 0);
      const pose = p.pose();
      const at = pose[POSE.pin]! + COMP.piston;
      near = Math.min(near, at - COMP.half);
      far = Math.max(far, at + COMP.half);
      // The wrist pin is where the crank and the rod put it.
      const [s, c] = [pose[POSE.sin]!, pose[POSE.cos]!];
      expect(pose[POSE.pin]!).toBeCloseTo(COMP.crank * c + Math.sqrt(COMP.rod ** 2 - (COMP.crank * s) ** 2), 3);
    }
    expect(near).toBeGreaterThan(COMP.inner);
    expect(far).toBeLessThan(COMP.outer);
    expect(far - near).toBeCloseTo(2 * COMP.crank + 2 * COMP.half, 2);
  });
});

test("E-101: every belt tooth on a sheave sits in a groove, at any angle of the fan", () => {
  const { big, small, centres, pitch, teeth } = DRIVE;
  for (const theta of [0, 0.3, 1.7, 4.4, 11]) {
    const { first, motor } = meshed(theta);
    let seated = 0;
    for (let i = 0; i < teeth; i++) {
      const { p: [x, z], n } = timing(first + i * pitch);
      for (const [r, cx, turned, grooves] of [[big, 0, theta, 112], [small, centres, motor, 28]] as const) {
        if (Math.abs(Math.hypot(x - cx, z) - r) > 1e-9 || Math.abs(n[0] * (x - cx) + n[1] * z - r) > 1e-9) continue;
        const off = ((Math.atan2(z, x - cx) + turned) / TAU) * grooves;
        expect(Math.abs(off - Math.round(off))).toBeLessThan(1e-6);
        seated++;
      }
    }
    expect(seated).toBeGreaterThan(70);
  }
});

test("F-201: the furnace's picture is the lattice that the physics solves", () => {
  const p = fresh();
  p.step(1 / 60, SHOWS.flame, 1, 1, 1, 4);
  const [along, across, face, cell, gas] = furnace_size() as unknown as [number, number, number, number, number];
  expect([along, across, face, cell]).toEqual([FIRE.nx, FIRE.across, FIRE.face, FIRE.cell]);
  const field = p.furnace();
  expect(field.length).toBe(along * across * across * 2);
  // Hot gas lies inside the brick that is drawn, and nowhere else.
  let inside = 0;
  for (let i = 0; i < field.length; i += 2) {
    if (!field[i]) continue;
    const c = i / 2;
    const [x, y, z] = [((c % along) - face - 0.5) * cell, (Math.floor(c / along) % across) * cell, Math.floor(c / along / across) * cell];
    const r = Math.hypot(y - ((across - 1) / 2) * cell, z - ((across - 1) / 2) * cell);
    expect(r).toBeLessThan((x > FIRE.choke[0] && x < FIRE.choke[1] ? FIRE.choke[2] : FIRE.radius) + cell / 2);
    inside++;
  }
  expect(inside).toBeWithin(gas * 0.5, gas * 1.05);
});

test("V-301: lumps come to rest on one another, on the heap that is drawn, and stay whole", () => {
  for (const share of [0.3, 0.9]) {
    const p = fresh();
    p.set(0.7, 0.7, 0.6, share, true);
    // What the page draws: eight numbers a lump, of which the fourth is its kind plus its radius.
    const still = new Float32Array(PILE.places * 8);
    const fell = new Set<number>();
    const take = (news: Float32Array) => {
      for (let i = 0; i < news.length; i += 9) {
        still.set(news.subarray(i + 1, i + 9), news[i]! * 8);
        fell.add(news[i]!);
      }
    };
    const radius = (all: Float32Array, i: number) => all[i + 3]! % 1;
    /** How near a lump is to the closest sleeping one, as a share of the two radii together. */
    const nearest = (all: Float32Array, i: number) => {
      let least = Infinity;
      for (let j = 0; j < still.length; j += 8) {
        if (!still[j + 3] || (all === still && i === j)) continue;
        const [x, y, z] = [all[i]! - still[j]!, all[i + 1]! - still[j + 1]!, all[i + 2]! - still[j + 2]!];
        if (Math.abs(x) + Math.abs(y) + Math.abs(z) < 0.5) least = Math.min(least, Math.hypot(x, y, z) / (radius(all, i) + radius(still, j)));
      }
      return least;
    };
    take(p.pile());
    expect(fell.size).toBeGreaterThan(9000);
    fell.clear();
    let [awake, inside] = [0, 0];
    for (let i = 0; i < 1500; i++) {
      p.step(1 / 60, SHOWS.sulfur, 1, 1, 1, 0);
      take(p.pile());
      if (i % 75) continue;
      const lumps = p.lumps();
      for (let j = 0; j < lumps.length; j += 8) {
        if (!lumps[j + 3]) continue;
        awake++;
        if (nearest(lumps, j) < 0.8) inside++;
      }
    }
    // One that lands hard may dent its neighbours for a moment. None goes through them.
    expect(awake).toBeGreaterThan(400);
    expect(inside).toBeLessThan(awake * 0.01);
    const reach = p.pose()[POSE.reach]!;
    let [landed, held] = [0, 0];
    for (let j = 0; j < still.length; j += 8) {
      if (!still[j + 3]) continue;
      const d = Math.hypot(still[j]! - reach, still[j + 2]!);
      // The dark core that is drawn under the lumps never reaches past the middle of one.
      if (d < HEAP.core) expect((still[j + 1]! - (HEAP.core - d) * Math.tan(HEAP.repose)) * Math.cos(HEAP.repose)).toBeGreaterThan(-0.02);
      if (!fell.has(j / 8)) continue;
      landed++;
      if (nearest(still, j) < 1.05 || still[j + 1]! < radius(still, j) * 1.1) held++;
    }
    expect(landed).toBeGreaterThan(30);
    expect(held).toBeGreaterThan(landed * 0.95);
  }
}, 20_000);

describe("the trees keep their species' habit", () => {
  const { pines, oaks } = grove();
  test("loblolly pine: tall, slender, bare below", () => {
    for (const t of pines) {
      expect(t.height).toBeWithin(18, 28);
      expect(t.trunk).toBeWithin(28, 55);
      let low = Infinity;
      for (let i = 0; i < t.sprays.length; i += SPRAY) low = Math.min(low, t.sprays[i + 1]!);
      expect(low / t.height).toBeGreaterThan(0.3);
    }
  });
  test("southern live oak: wider than it is tall, on a short thick trunk", () => {
    for (const t of oaks) {
      let reach = 0;
      for (let i = 0; i < t.sprays.length; i += SPRAY) reach = Math.max(reach, Math.hypot(t.sprays[i]!, t.sprays[i + 2]!));
      expect(2 * reach).toBeGreaterThan(t.height * 1.4);
      expect(t.trunk).toBeGreaterThan(60);
    }
  });
  test("each one leans with the wind and comes back", () => {
    const p = fresh();
    // The page opens in a calm. This is a breezy hour: 20 miles an hour out of the south.
    p.weather(20, 14, 1016, 9, 180);
    for (const g of GROVE) {
      const t = (g.kind === "pine" ? pines : oaks)[g.model]!;
      p.plant_tree(g.x, g.z, t.height * g.size, t.trunk * g.size, t.area * g.size ** 2);
    }
    let most = 0;
    for (let i = 0; i < 1800; i++) {
      p.step(1 / 60, SHOWS.site, 1, 1, 1, 0);
      const pose = p.pose();
      for (let j = 0; j < GROVE.length * 2; j++) most = Math.max(most, Math.abs(pose[POSE.trees + j]!));
    }
    expect(most).toBeWithin(0.01, 1.5);
  }, 30_000);
});

test("the traced light belongs to the plant as it is drawn", () => {
  expect(JSON.parse(readFileSync(join(root, "media/plant-light.json"), "utf8")).print).toBe(print(plant().shape));
});
