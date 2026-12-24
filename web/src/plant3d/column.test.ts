/** Holds the crude tower's data to the refinery's paper, and its drawing to the room that a tower has. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import tower from "../../data/crude.json";
import { chosen, hue } from "../client/trays";
import { crude, type Tray } from "../crude";
import { missed } from "../exhibits";
import { read } from "../state";
import { chord, crudeTower, deck, falls, HORN, panels, R, SIDE_R, SIDE_X, sidePanel, SIDES, STEP, SUMP, TRAYS, valves, WEIR, WET, type Wet } from "./column";
import { Kit } from "./kit";

const figures = readFileSync(join(import.meta.dir, "../../../tests/fixtures/plant/figures.tsv"), "utf8").split("\n");
const printed = (quantity: string) => {
  const row = figures.find((l) => l.startsWith(`crude-column/radu\t${quantity}\t`));
  return row === undefined ? undefined : Number(row.split("\t")[2]!.replace(",", ""));
};
const total = (list: number[]) => list.reduce((a, b) => a + b, 0);

describe("the crude tower's data", () => {
  test("trays, crude and thermometers are the ones that the paper prints", () => {
    expect(TRAYS.length).toBe(printed("trays")!);
    expect((tower.feed.flow * 86400) / 1000).toBeCloseTo(printed("crude")!, -1);
    expect(tower.feed.kelvin - 273.15).toBeCloseTo(printed("feed_temperature")!, 6);
    expect(tower.condenser.kelvin - 273.15).toBeCloseTo(printed("condenser_temperature")!, 6);
    TRAYS.forEach((t, i) => {
      const shown = printed(`tray_${i + 1}_temperature`);
      expect(t.measured && Number((t.measured - 273.15).toFixed(2))).toBe(shown);
    });
    for (const name of ["kerosene", "light_diesel", "diesel", "gas_oil"]) {
      const p = tower.products.find((q) => q.name === name)!;
      expect("measured" in p && p.measured! - 273.15).toBeCloseTo(printed(`${name}_temperature`)!, 6);
    }
  });
  test("the page says how far FORL is from the twelve thermometers", () => {
    const misses = [...TRAYS, ...tower.products].flatMap((t) => ("measured" in t && t.measured ? [t.kelvin - t.measured] : []));
    expect(misses.length).toBe(12);
    expect(missed).toBeCloseTo(total(misses.map(Math.abs)) / 12, 9);
    expect(Math.sqrt(total(misses.map((d) => d * d)) / 12)).toBeCloseTo(9.3, 1);
    expect(Math.max(...misses.map(Math.abs))).toBeLessThan(20);
  });
  test("what goes in comes out, and it gets hotter all the way to the feed", () => {
    // The steam at the foot and in the three strippers, which the overhead's water carries out again.
    const steam = TRAYS[0]!.steam;
    expect(steam).toBeGreaterThan(tower.steam);
    expect(tower.steam * 3.6).toBeCloseTo(printed("steam")!, 3);
    expect(total(tower.products.map((p) => p.flow))).toBeCloseTo(tower.feed.flow + steam, 1);
    for (let i = 1; i < tower.feed.tray; i++) expect(TRAYS[i]!.kelvin).toBeGreaterThan(TRAYS[i - 1]!.kelvin);
  });
  test("a file that does not say where a stream goes is refused", () => {
    const head = "# format\tforl.plant-state\t1\n# step_s\t3600\n# column\tCDU/tray\t1\n# inside\tfeed.crude\t-\tCDU/vessel\n# measured\tCDU/tray.1\ttemperature\t400\tK\tx\n# connect\tfeed.crude\t-\tCDU\n";
    expect(() => crude(read(`${head}time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource\n0\tCDU/tray.1\ttemperature\t400\tK\t3\tx\n`))).toThrow("does not say which tray it enters");
  });
});

/** What a tray's flows ask of the room that it has: the froth under the next deck, the downcomer not full, and no speed out of the ordinary. */
const roomy = (list: Tray[], wet: Wet[], room: number) =>
  list.forEach((t, i) => {
    const w = wet[i]!;
    expect(w.froth).toBeGreaterThan(WEIR);
    expect(w.froth * 1.22).toBeLessThan(room * 0.6);
    expect(w.backed).toBeLessThan(room);
    expect(w.backed).toBeGreaterThan(w.clear);
    expect(w.vapor).toBeGreaterThan(0);
    expect(w.vapor).toBeLessThan(1.6);
    expect(w.down).toBeLessThan(0.2);
    expect(t.thick).toBeGreaterThan(t.thin);
  });

describe("the crude tower as drawn", () => {
  test("froth and downcomers have room on every tray", () => {
    roomy(TRAYS, WET, STEP);
    for (const s of SIDES) roomy(s.trays, s.wet, STEP);
  });
  test("the valves are up over the feed, and down from its tray on, where little but steam comes up through them", () => {
    WET.forEach((w, i) => expect([i + 1, w.lift > 0.005]).toEqual([i + 1, i + 1 < tower.feed.tray]));
  });
  test("oil runs over each deck from where it lands to a downcomer that takes it to the next", () => {
    for (let n = 1; n < TRAYS.length; n++) {
      const [down, next] = [falls(n), falls(n + 1)];
      for (const p of panels(n)) {
        const edge = down.some(([a, b]) => Math.abs(p.to - a) < 1e-9 || Math.abs(p.to - b) < 1e-9);
        expect([n, edge]).toEqual([n, true]);
      }
      // The next tray's oil goes down where this one's did not.
      for (const [a, b] of down) for (const [c, d] of next) expect(Math.min(b, d) - Math.max(a, c)).toBeLessThan(0);
      expect(deck(n) - deck(n + 1)).toBeGreaterThanOrEqual(STEP - 1e-9);
    }
    expect(deck(TRAYS.length)).toBeGreaterThan(SUMP);
  });
  test("the horn that the crude comes in through fits between the downcomers and under the tray above", () => {
    const above = falls(tower.feed.tray - 1);
    expect(Math.abs(Math.cos(HORN.from)) * R).toBeLessThan(Math.min(...above.map(([a, b]) => Math.min(Math.abs(a), Math.abs(b)))));
    expect(deck(tower.feed.tray) + HORN.lip + HORN.high).toBeLessThan(deck(tower.feed.tray - 1) - 0.2);
    expect(HORN.lip).toBeGreaterThan(WET[tower.feed.tray - 1]!.froth);
  });
  test("each stripper hangs under the tray that feeds it, clear of the tower and of the next one", () => {
    SIDES.forEach((s, i) => {
      expect(s.decks[0]! + 0.45).toBeLessThan(deck(s.from) - 0.3);
      expect(s.level).toBeLessThan(s.decks.at(-1)!);
      if (i) expect(s.top + SIDE_R / 2).toBeLessThan(SIDES[i - 1]!.foot - SIDE_R / 2);
    });
    expect(SIDE_X - SIDE_R - R).toBeGreaterThan(1.5);
  });
  test("every valve stands on its deck, clear of the wall and of its neighbors", () => {
    for (const [list, r] of [[panels(1), R], [panels(2), R], [[sidePanel(0)], SIDE_R]] as const) {
      const spots = list.flatMap((p) => valves(p.from, p.to, 1.1, r));
      expect(spots.length).toBeGreaterThan(20);
      for (const [x, z] of spots) expect(-z).toBeLessThan(chord(x, r) - 0.1);
      const near = spots.map((a, i) => Math.min(...spots.slice(0, i).map((b) => Math.hypot(a[0] - b[0], a[1] - b[1]))));
      expect(Math.min(...near)).toBeGreaterThan(0.049);
    }
  });
  test("the slider reaches every tray, and a hotter one is never darker", () => {
    expect([chosen(0), chosen(1)]).toEqual([1, TRAYS.length]);
    expect(new Set(Array.from({ length: 96 }, (_, i) => chosen(i / 95))).size).toBe(TRAYS.length);
    const light = TRAYS.map((t) => t.kelvin).sort((a, b) => a - b).map((k) => { const c = hue(k); return 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b; });
    for (let i = 1; i < light.length; i++) expect(light[i]!).toBeGreaterThanOrEqual(light[i - 1]! - 1e-9);
  });
  test("every vertex has a place, and the whole is no larger than the reactors may be", () => {
    const k = new Kit(0.8);
    crudeTower.still(k);
    const { position, index } = k.shape();
    expect(position.every(Number.isFinite)).toBe(true);
    expect(index.length / 3).toBeLessThan(600_000);
  });
});
