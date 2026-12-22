/** Holds the year of real weather, its map, its light and its rain to what they claim. */
import { describe, expect, test } from "bun:test";
import { first_hour, sky_of, wet_slab } from "../motion/dist/forl_web_motion.js";
import { diffuse, reader } from "./client/daylight";
import { DROPS, rain } from "./client/rain";
import { before, cell, COLUMNS, hourAt, HOURS, indexAt, says, wall, when } from "./hours";
import { checks, inputs, landmarks, opened, year } from "./twin";

const all = Array.from({ length: HOURS }, (_, i) => hourAt(year, i));

describe("the year", () => {
  test("the page opens in the hour that the physics starts in", () => {
    expect(all[opened]!.unix).toBe(first_hour());
    expect(when(all[opened]!)).toBe("Jan 1, 2026, 6:53 am");
    expect(says(all[opened]!)).toBe("37 °F (3 °C), calm, clear, mist");
    // The report itself, word for word: calm, five miles, mist, clear, 2.8 degrees.
    expect(year.opening.report).toContain("00000KT 5SM BR CLR 03/03");
  });
  test("the named hours are the year's own extremes", () => {
    const of = Object.fromEntries(landmarks.map(([name, i]) => [name, all[i]!]));
    expect(of["Hottest hour"]!.celsius).toBe(Math.max(...all.map((h) => h.celsius)));
    expect(of["Coldest hour"]!.celsius).toBe(Math.min(...all.map((h) => h.celsius)));
    expect(of["Hardest rain"]!.rain).toBe(Math.max(...all.map((h) => h.rain)));
    expect(of["Strongest wind"]!.wind).toBe(Math.max(...all.map((h) => h.wind)));
    // A squall line on Valentine's Day: 39 knots, gusting to 63.
    expect(of["Strongest wind"]!.wind).toBeCloseTo(39 * 0.514444, 1);
  });
  test("every hour has weather that the station could have reported", () => {
    for (const h of all) {
      expect(h.celsius).toBeWithin(-15, 45);
      expect(h.dew).toBeLessThanOrEqual(h.celsius + 0.11);
      expect(h.wind).toBeWithin(0, 25);
      expect(h.cover).toBeWithin(0, 1.0001);
    }
    // The airport also sums its rain each morning, and those sums add up to 999 mm.
    expect(all.reduce((mm, h) => mm + h.rain, 0)).toBeWithin(900, 1050);
  });
  test("the map has a square for every hour, and each square finds its hour again", () => {
    const seen = new Set<string>();
    for (let i = 0; i < HOURS; i++) {
      const [column, row] = cell(i);
      expect(column).toBeWithin(0, COLUMNS);
      expect(indexAt(column, row)).toBe(i);
      seen.add(`${column} ${row}`);
      // The rows are hours of standard time: in winter the wall clock says the same.
      if (i === opened) expect(`${row}:53 am`).toBe(wall(all[i]!).time);
    }
    expect(seen.size).toBe(HOURS);
  });
  test("the sun stands highest near noon and highest of all in June", () => {
    const sun = year.year.sun!;
    const top = sun.indexOf(Math.max(...sun));
    expect(wall(all[top]!).date).toMatch(/^(May|Jun|Jul)/);
    expect(cell(top)[1]).toBeWithin(11, 13);
    expect(sun[top]).toBeWithin(82, 84);
  });
});

describe("the light", () => {
  test("nine numbers give level ground the light that the sky works out for it", () => {
    const noon = hourAt(year, opened + 6);
    const sky = sky_of(noon.unix, noon.celsius, noon.hpa, 0, 1500, noon.sight);
    const flat = Math.hypot(sky[0]!, sky[2]!);
    const nine = diffuse(reader(sky), [0, 0, 0], sky[0]! / flat, sky[2]! / flat);
    for (let c = 0; c < 3; c++) expect((nine[0]![c]! + nine[1]![c]! + 2 * nine[6]![c]!) / sky[8 + c]!).toBeWithin(0.93, 1.07);
  });
  test("rain stands on the slab after a storm and is gone two dry days later", () => {
    const storm = landmarks.find(([name]) => name === "Hardest rain")![1];
    expect(wet_slab(new Float64Array(before(year, storm)))).toBeGreaterThan(0.5);
    const dry = all.findIndex((_, i) => i > 200 && all.slice(i - 47, i + 1).every((h) => !h.rain) && all.slice(i - 47, i + 1).reduce((n, h) => n + h.celsius - h.dew, 0) > 48 * 8);
    expect(wet_slab(new Float64Array(before(year, dry)))).toBe(0);
  });
});

test("falling rain has the drops that Marshall and Palmer counted, in a box as heavy as the gauge says", () => {
  const u = () => ({ value: 0 });
  for (const mm of [2, 12, 37.1]) {
    const r = rain({}, u(), u(), u(), false);
    r.falls(mm);
    const drops = r.mesh.geometry.getAttribute("drop");
    const n = (r.mesh.geometry as unknown as { instanceCount: number }).instanceCount;
    const wide = Array.from({ length: n }, (_, i) => drops.getW(i));
    const least = Math.min(...wide);
    const thins = 4.1 * mm ** -0.21;
    expect(n / (((8000 * Math.exp(-thins * least)) / thins) * DROPS.box ** 3)).toBeWithin(0.95, 1.05);
    // Among the drops drawn, half are wider than the size that halves them.
    const half = wide.filter((d) => d > least + Math.LN2 / thins).length;
    expect(half / n).toBeWithin(0.46, 0.54);
    r.falls(0);
    expect(r.mesh.visible).toBe(false);
  }
});

test("each check and each input names its source", () => {
  for (const c of checks) expect(c.url).toStartWith("https://");
  for (const c of checks) expect(Math.abs(c.off)).toBeLessThan(0.21);
  for (const i of inputs) expect(i.at.length).toBeGreaterThan(3);
  expect(inputs.filter((i) => !i.url).every((i) => i.source.startsWith("Chosen for this sample plant"))).toBe(true);
});
