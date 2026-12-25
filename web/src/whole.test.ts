/** Holds the drawing of the refinery from crude to the streams that FORL's program wrote. */
import { describe, expect, test } from "bun:test";
import made from "../data/whole.json";
import whole, { crossing, drawing, links, plants, sheet } from "./figures/whole";

const all = links(made);
const follow = ["weight", "C", "H", "S", "metals"] as const;
type Follow = (typeof follow)[number];
const grams = (plant: string, way: "from" | "to", f: Follow) => crossing(all, plant, way, f).reduce((n, l) => n + l.stream[f], 0);

describe("the refinery from crude", () => {
  test("what goes into a plant comes out of it, and what goes into the refinery too", () => {
    // The file rounds every stream to a gram, so a balance may miss by half a gram for each stream.
    for (const plant of ["", ...plants.map((p) => p.id)])
      for (const f of follow) {
        const streams = all.filter((l) => l.from === plant || l.to === plant).length;
        expect([plant, f, Math.abs(grams(plant, "to", f) - grams(plant, "from", f)) <= streams / 2]).toEqual([plant, f, true]);
      }
  });
  test("every unit of the network stands in one plant", () => {
    const units = made.streams.flatMap((s) => [s.from, s.to]).filter(Boolean);
    expect(plants.flatMap((p) => p.holds).sort()).toEqual([...new Set(units)].sort());
  });
  test("steam that is written under a plant leaves it as water, and is not drawn", () => {
    for (const plant of ["tower", "vacuum", "cracker"]) {
      const weigh = (way: "from" | "to") => all.filter((l) => l[way] === plant && l.kind === "steam").map((l) => l.stream.weight);
      expect([plant, weigh("to").length, weigh("to")]).toEqual([plant, 1, weigh("from")]);
    }
  });
  test("a ribbon is as wide as what it carries, and nothing lies on anything else", () => {
    for (const f of follow) {
      const { at, out, into } = sheet(all, f);
      const crude = into.get("feed.crude")!.h / all.find((l) => l.id === "feed.crude")!.stream[f];
      for (const l of all.filter((l) => l.kind !== "steam"))
        for (const end of [l.from ? out.get(l.id)! : [], l.to ? into.get(l.id)! : []].flat()) expect(end.h).toBeCloseTo(l.stream[f] ? Math.max(1.4, l.stream[f] * crude) : 0, 6);
      const columns = new Map<string, { y: number; h: number }[]>();
      for (const [id, place] of at) {
        const column = id.split("@")[1];
        if (column) columns.set(column, [...(columns.get(column) ?? []), place]);
      }
      for (const places of columns.values())
        for (const [i, b] of places.slice(1).entries()) expect(b.y).toBeGreaterThanOrEqual(places[i]!.y + places[i]!.h);
      expect(drawing(made, { follow: f, unit: "tower" })).not.toMatch(/NaN|undefined|Infinity/);
    }
  });
  test("the copy's numbers", () => {
    expect(all.find((l) => l.id === "feed.crude")!.stream.weight * 24).toBe(15_300e6);
    expect(whole.say!({ follow: "S", unit: "tower" }, made)).toBe('<em class="g">9.78\u00a0t</em> of sulfur an hour. The biggest share, 2.04\u00a0t, leaves in the coker gas oil.');
  });
});
