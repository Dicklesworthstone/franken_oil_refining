/** Holds the country round the plant, and the way its light is stored, to what they claim. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { gear_facts, initSync } from "../../motion/dist/forl_web_motion.js";
import { CENTRES } from "./blower";
import { FENCE, grass, PICTURES, woods } from "./field";
import { pack, unpack } from "./light";
import type { Lamp } from "./parts";

const lamps: Lamp[] = [{ p: [0, 9, 14], hue: "warm", power: 7 }];

test("grass grows outside the fence, and the first part of the list is a whole field too", () => {
  const g = grass(lamps, 6000);
  expect(g.count).toBe(6000);
  const field = (from: number, to: number) => {
    let [west, back, sum] = [0, 0, 0];
    for (let i = from; i < to; i++) {
      const [x, z] = [g.spot[i * 4]!, g.spot[i * 4 + 1]!];
      const inside = x > FENCE.west + 1 && x < FENCE.east - 1 && z > FENCE.north + 1 && z < FENCE.south - 1;
      expect(inside).toBe(false);
      if (x < 0) west++;
      if (z < 0) back++;
      sum += g.glow[i * 3]!;
    }
    return [west, back, sum].map((v) => v / (to - from)) as [number, number, number];
  };
  const [first, all] = [field(0, 2000), field(0, 6000)];
  expect(Math.abs(first[0] - all[0])).toBeLessThan(0.05);
  expect(Math.abs(first[1] - all[1])).toBeLessThan(0.05);
});

test("grass near a lamp is brighter than grass far from it", () => {
  const g = grass(lamps, 3000);
  const far = Array.from({ length: g.count }, (_, i) => [Math.hypot(g.spot[i * 4]!, g.spot[i * 4 + 1]! - 14), g.glow[i * 3]!] as const).sort((a, b) => a[0] - b[0]);
  expect(far[0]![1]).toBeGreaterThan(far[far.length - 1]![1] * 20);
});

test("the woods are drawn from the back to the front, and no two pines share a place", () => {
  const w = woods();
  expect(w.count).toBeGreaterThan(1000);
  let last = Infinity;
  const pines: [number, number][] = [];
  for (let i = 0; i < w.count; i++) {
    const [x, z, , picture] = w.spot.subarray(i * 4, i * 4 + 4) as unknown as [number, number, number, number];
    const far = Math.hypot(x - 20, z - 104);
    expect(far).toBeLessThanOrEqual(last + 1e-3);
    expect(picture).toBeLessThan(PICTURES);
    // The ground is drawn to 430 m: nothing may stand beyond the plant's own fields and yet in front of the wood.
    expect(z).toBeLessThan(FENCE.north - 50);
    last = far;
    if (picture < 6) pines.push([x, z]);
  }
  let near = Infinity;
  for (let i = 0; i < pines.length; i++) for (let j = 0; j < i; j++) near = Math.min(near, Math.hypot(pines[i]![0] - pines[j]![0], pines[i]![1] - pines[j]![1]));
  expect(near).toBeGreaterThan(0.6);
});

test("a wide open sky survives being stored", () => {
  // Rounded in steps of four, 255 used to become 256, which is 0 in a byte: open roofs went black.
  const open = [0, 0.4, 0.97, 0.99, 1];
  const light = new Float32Array(open.flatMap((sky) => [0.5, 0.4, 0.2, sky]));
  const back = unpack(pack(light), 0, open.length);
  open.forEach((sky, i) => expect(Math.abs(back[i * 4 + 3]! / 255 - sky)).toBeLessThan(0.02));
});

test("the blower in the yard has its shafts as far apart as the physics' gears", () => {
  initSync({ module: readFileSync(join(import.meta.dir, "../../motion/dist/forl_web_motion_bg.wasm")) });
  expect(gear_facts()[0]!).toBeCloseTo(CENTRES, 6);
});
