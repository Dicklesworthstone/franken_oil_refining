/** Holds the drawing of the refinery from crude to the streams that FORL's program wrote. */
import { describe, expect, test } from "bun:test";
import gas from "../data/gas.json";
import made from "../data/whole.json";
import { exhibits } from "./exhibits";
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
        const streams = all.filter((l) => l.from === plant || l.to === plant).reduce((n, l) => n + l.count, 0);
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
      // The list of the fires stands in the corner below the first four columns, whatever is followed.
      const [most, first] = [sheet(all, "weight").height, drawing(made, { follow: f, unit: "tower" }).match(/<text class="heat-title" x="\d+" y="([\d.]+)"/)!];
      expect(sheet(all, f).height).toBeLessThanOrEqual(most);
      const left = [...at].filter(([id]) => ["tower", "splitter", "vacuum", "cracker", "coker", "reformer"].includes(id) || /@[123]$/.test(id));
      for (const [, place] of left) expect(place.y + place.h + 24).toBeLessThan(Number(first[1]) - 14);
    }
  });
  test("every fire that burns the refinery's own gas is in the corner with its heat, and no other", () => {
    const burning = made.streams.filter((s) => s.from === "BURNERS").map((s) => s.to);
    expect(burning.length).toBe(10);
    // Four of the ten are the reformer's, and stand in one line.
    expect(made.fires.length).toBe(7);
    const drawn = drawing(made, { follow: "weight", unit: "coker" });
    expect([...drawn.matchAll(/<g class="heat( near)?"><text[^>]*>([^<]+)</g)].map((m) => [m[2], !!m[1]])).toEqual([
      ["Steam", false], ["Crude tower", false], ["Coker", true], ["Catalytic cracker", false], ["Reformer", false], ["Vacuum tower", false], ["Hydrotreater", false],
    ]);
    // 365 MW of gas in docs/twin.md's usual hour. This hour's cracker makes a little more, and what the fires give is less than what they burn.
    const [gives, burns] = [made.fires.reduce((n, f) => n + f.gives, 0) / 1e6, made.fires.reduce((n, f) => n + f.burns, 0) / 1e6];
    expect(burns).toBeCloseTo(369.2, 1);
    expect(gives).toBeCloseTo(300.1, 1);
    for (const f of made.fires) expect(f.gives / f.burns).toBeWithin(0.77, 0.84);
  });
  test("flue gas leaves beside its plant and not among the products", () => {
    const { at, out } = sheet(all, "weight");
    const chimneys = all.filter((l) => l.kind === "stack");
    expect(chimneys.map((l) => [l.from, l.to, l.count])).toEqual([["cracker", "", 1], ["hydrogen", "", 1], ["fuel", "", 10]]);
    for (const l of chimneys) {
      expect([...at.keys()].filter((k) => k.startsWith(`${l.id}@`))).toEqual([]);
      const [box, stub] = [at.get(l.from)!, out.get(l.id)!];
      expect(stub.y).toBeGreaterThanOrEqual(box.y - 1e-6);
      expect(stub.y + stub.h).toBeLessThanOrEqual(box.y + box.h + 1e-6);
    }
  });
  test("a plant that can be seen cut open is the same plant there, stream by stream", () => {
    expect(plants.filter((p) => p.cut).map((p) => [p.id, p.cut])).toEqual([["gasplant", "gas"]]);
    expect(plants.filter((p) => p.like).map((p) => [p.id, p.like])).toEqual([["tower", "crude"], ["cracker", "cracker"], ["reformer", "reformer"], ["hydrogen", "steam"]]);
    for (const p of plants) if (p.cut ?? p.like) expect(exhibits.map((e) => e.id as string)).toContain((p.cut ?? p.like)!);
    const names = { "dry-gas": "GASPLANT.0", lpg: "GASPLANT.1", gasoline: "GASPLANT.2", "cycle-oils.cooled": "GASPLANT.3" };
    const leaves = gas.pipes.filter((p) => !p.to);
    expect(leaves.map((p) => p.name).sort()).toEqual(Object.keys(names).sort());
    for (const p of leaves) {
      const stream = all.find((l) => l.id === names[p.name as keyof typeof names])!.stream.weight;
      // gas.json rounds a pipe's flow to a gram a second, which is up to 1.8 kg in the hour that whole.json adds up.
      expect([p.name, Math.abs(p.flow * 3.6e6 - stream) <= 1801]).toEqual([p.name, true]);
    }
  });
  test("the copy's numbers", () => {
    expect(all.find((l) => l.id === "feed.crude")!.stream.weight * 24).toBe(15_300e6);
    expect(whole.say!({ follow: "S", unit: "tower" }, made)).toBe('<em class="g">9.78\u00a0t</em> of sulfur an hour. The biggest share, 2.04\u00a0t, leaves in the coker gas oil.');
  });
});
