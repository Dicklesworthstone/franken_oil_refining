/** Holds the page's engine to the README's published answers, and the figures to the engine. */
import { describe, expect, test } from "bun:test";
import { call, program } from "./engine";
import { parse } from "./figures/assay";
import * as data from "./data";
import cargo, { choice, X, Y } from "./figures/cargo";
import { domains } from "./domains";
import { gallons, standard } from "./figures/barrel";
import { request, seats } from "./figures/crew";
import { ledger } from "./figures/fates";
import { imbalance, units } from "./figures/flow";
import { oil, storage } from "./figures/grids";
import hold from "./figures/hold";
import observe from "./figures/observe";
import { climb, STEPS } from "./figures/pool";
import { settings, type Plan } from "./figures/refinery";
import refuse from "./figures/refuse";
import { normal } from "./figures/plant";
import season, { planned, replanning } from "./figures/season";
import { steps, turn } from "./figures/session";
import { commands } from "./figures/terminal";
import { keep } from "./store";

describe("sulfur train", () => {
  test("every nanomole of sulfur and every joule is accounted for, across the sliders' range", async () => {
    let runs = 0;
    for (let h = 0; h <= 5_000_000; h += 1_250_000)
      for (let s = 0; s <= 7_500_000; s += 2_500_000)
        for (const o of [0, 250_000, 1_500_000, 4_000_000]) {
          const r = await call("sulfur", { hydrogen_umol: h, steam_umol: s, oxygen_umol: o });
          expect(r.refused).toBeUndefined();
          expect(ledger(r).gap).toBe(0n);
          expect(r.energy_residual_j).toBe("0");
          runs++;
        }
    expect(runs).toBe(80);
  });
  test("the copy's claims: half stays in the oil, and doubling the hydrogen lowers recovery", async () => {
    const at = async (h: number) => ledger(await call("sulfur", { hydrogen_umol: h, steam_umol: 4_500_000, oxygen_umol: 1_500_000 })).out;
    const [usual, double] = await Promise.all([at(2_500_000), at(5_000_000)]);
    expect(usual.oil).toBe(500_000_000n);
    expect(double.sulfur).toBeLessThan(usual.sulfur);
    expect(double.gas).toBeGreaterThan(usual.gas);
  });
  test("each of the eleven units lets out the sulfur it took in, whatever the plant is fed", async () => {
    expect(units.length).toBe(11);
    for (const s of [normal, { ...normal, hydrogen_umol: 5_000_000 }, { ...normal, steam_umol: 0 }, { ...normal, oxygen_umol: 0 }, { ...normal, hydrogen_umol: 0 }]) {
      const r = await call("sulfur", s);
      for (const u of units) expect([u.id, imbalance(u.id, r, s)]).toEqual([u.id, 0n]);
    }
  });
  test("the operating map holds what the engine answers, and its peak is where the copy says", async () => {
    const map = await data.oilMap(normal.steam_umol);
    const peak = Math.max(...map.sulfur);
    expect(peak).toBe(482);
    expect(oil.hydrogen[map.sulfur.indexOf(peak) % oil.hydrogen.length]).toBe(1_000_000);
    for (let i = 0; i < map.sulfur.length; i += 37) {
      const r = await call("sulfur", { ...normal, hydrogen_umol: oil.hydrogen[i % oil.hydrogen.length]!, oxygen_umol: oil.air[Math.floor(i / oil.hydrogen.length)]! });
      expect(map.sulfur[i]).toBe(oil.tenths(ledger(r).out.sulfur, BigInt(r.charged_s_nmol)));
    }
  });
  test("the JSON engine and the README's own program agree", async () => {
    const r = await call("sulfur", { hydrogen_umol: 2_500_000, steam_umol: 4_500_000, oxygen_umol: 1_500_000 });
    const p = await program("hydroprocessing_sulfur");
    expect(p.stdout).toContain(`liquid-sulfur,0,0,0,0,${ledger(r).out.sulfur}`);
    expect(p.stderr).toContain(r.receipt);
  });
});

describe("planning", () => {
  test("refinery_plan makes the README's four choices", async () => {
    const plan = async (h: number, c: number) => {
      const r = await call("plan", { hydrogen_tenths_mol: h, carry_micro_usd: c });
      return [r.buy_heavy, r.deep, BigInt(r.held_mg) > 0n];
    };
    expect(await plan(15, 10_000)).toEqual([true, false, true]);
    expect(await plan(20, 10_000)).toEqual([true, false, true]);
    expect(await plan(25, 10_000)).toEqual([true, true, false]);
    expect(await plan(15, 500_000)).toEqual([false, false, false]);
  });
  test("low tide and the waiting fee both turn the heavy cargo away", async () => {
    for (const port of ["low", "wait"]) {
      const state = { hydrogen_tenths_mol: 15, carry_micro_usd: 10_000, port };
      expect((await hold.load(state, call)).port!.landed).toBe(false);
    }
  });
  test("dear storage stops the purchase, at the cost that the map draws", async () => {
    const buys = async (carry_micro_usd: number) => (await call("plan", { hydrogen_tenths_mol: 15, carry_micro_usd })).buy_heavy;
    const { carry } = await data.storageEdges();
    expect(await buys(carry - 1_000)).toBe(true);
    expect(await buys(carry + 1_000)).toBe(false);
  });
  test("less hydrogen turns the heavy cargo into a loss, and a near tie is left unresolved", async () => {
    const at = (s: object) => cargo.load({ ...cargo.start, ...s }, call);
    expect((await at({})).buy).toBe("heavy");
    expect((await at({ hydrogen_nmol: 3e9 })).buy).toBe("light");
    // The heavy cargo wins below this price, and a little above it neither leads by enough.
    const wins = Number((await at({})).offers.find((o: { cargo: string }) => o.cargo === "heavy").wins_at);
    expect((await at({ heavy_quote: wins + 100_000 })).refusal).toBe(204);
    expect((await at({ heavy_quote: wins + 1_000_000 })).buy).toBe("light");
  });
  test("the crude map gives the engine's own answer all over", async () => {
    for (const hydrogen_nmol of [4e9, 3e9, 1.5e9]) {
      const at = (light_quote: number, heavy_quote: number) => call("bids", { light_quote, heavy_quote, hydrogen_nmol });
      const middle = await at(82e6, 75e6);
      const worth = (["light", "heavy"] as const).map((c) => Number(middle.offers.find((o: any) => o.cargo === c).break_even)) as [number, number];
      for (let l = X[0]; l <= X[1]; l += 7.5e6)
        for (let h = Y[0]; h <= Y[1]; h += 10e6) {
          const said = choice(worth, l, h);
          if (said === null) continue;
          const r = await at(l, h);
          expect([hydrogen_nmol, l, h, r.buy ?? "neither"]).toEqual([hydrogen_nmol, l, h, said]);
        }
    }
  }, 20_000);
  test("the storage map's edges are where the plan changes its mind", async () => {
    const edge = await data.storageEdges();
    const at = async (hydrogen_tenths_mol: number, carry_micro_usd: number) => storage.choose(await call("plan", { hydrogen_tenths_mol, carry_micro_usd }));
    for (const h of [15, 18, 21, 24, 25, 28, 30])
      for (const c of [0, 10_000, 20_000, edge.carry - 20, edge.carry, 40_000, 60_000])
        expect([h, c, await at(h, c)]).toEqual([h, c, h >= edge.hydrogen ? "deep" : c >= edge.carry ? "pass" : "hold"]);
  });
  test("assay_value prints 0, 100 and 200 dollars for days 4, 2 and 1", async () => {
    const days = parse((await program("assay_value")).stdout).map((r) => [r.day, r.expected]);
    expect(days).toEqual([[4, 0], [2, 100], [1, 200]]);
  });
});

describe("real crude", () => {
  const table = (name: string) => Bun.file(new URL(`../data/${name}.json`, import.meta.url)).json();
  test("all eight barrels keep every atom and add up to 42 gallons, wherever the cuts are", async () => {
    const crudes = (await table("assays")).crudes as { id: string }[];
    expect(crudes.length).toBe(8);
    for (const { id } of crudes)
      for (const cuts of [standard, { naphtha_c: 150, kerosene_c: 230, diesel_c: 320, gasoil_c: 500 }, { naphtha_c: 205, kerosene_c: 290, diesel_c: 370, gasoil_c: 565 }]) {
        const r = await call("barrel", { crude: id, ...cuts });
        expect([id, r.refused, r.exact]).toEqual([id, undefined, true]);
        expect(r.products.reduce((n: number, p: any) => n + gallons(p), 0)).toBeCloseTo(42, 2);
        expect(r.products.reduce((n: bigint, p: any) => n + BigInt(p.mass_fg), 0n)).toBe(BigInt(r.mass_fg));
      }
  });
  test("a cut past the lab's last reading is refused", async () => {
    expect((await call("barrel", { crude: "bh-sour", ...standard, gasoil_c: 580 })).refused).toBeDefined();
  });
  test("the least diesel passes both limits, and a tenth of a percent less doesn't", async () => {
    const at = (cutter_thousandths: number) => call("blend", { crude: "bh-sour", sulfur_ppm: 35_000, cst: 380, cutter_thousandths });
    const least = (await at(150)).least_both as number;
    expect(least).toBe(169);
    expect((await at(least)).yours.cst_milli).toBeLessThanOrEqual(380_000);
    expect((await at(least - 1)).yours.cst_milli).toBeGreaterThan(380_000);
  });
  const month = data.market.at;
  const plan = (over: object) => call("refinery", { month, ...settings, ...over });
  test("no pair of crudes beats the best plan, which earns its own bound to the last fraction", async () => {
    const r = await plan({});
    const best = r.best as Plan;
    expect(best.earns).toBe(r.best.bound);
    for (let i = 0; i < 8; i++)
      for (let j = i; j < 8; j++) {
        const slate = Array(8).fill(0);
        slate[i] += 50;
        slate[j] += 50;
        const { yours } = await plan({ slate });
        if (yours.feasible) expect(Number(yours.dollars)).toBeLessThanOrEqual(Number(best.dollars));
      }
  });
  test("one more unit of hydrogen is worth what the plan says it is", async () => {
    const [less, more] = await Promise.all([plan({ hydrogen: 13 }), plan({ hydrogen: 14 })]);
    const worth = Number(more.best.units.find((u: any) => u.name === "hydrogen").worth_cents) / 100;
    expect((Number(more.best.dollars) - Number(less.best.dollars)) / 1000).toBeGreaterThanOrEqual(worth - 0.02);
  });
  test("every month since 1994 is planned, proved, and never beaten by the fixed recipe", async () => {
    const { months } = await planned(call, data.market.count);
    expect(months.length).toBe(334);
    expect(season.start.at).toBe(month);
    expect(data.market.month).toBe("2012-06");
    for (const d of months) {
      expect(d.proved).toBe(true);
      expect(Number(d.dollars)).toBeGreaterThanOrEqual(Number(d.fixed));
    }
    expect(replanning(months)).toBeGreaterThan(3e6);
  });
  test("sour crude is as cheap as the month's two Texas crudes say, and the planner opens at that discount", async () => {
    const own = async (at: number) => Number((await call("refinery", { month: at, ...settings })).cents.sulfur);
    expect(await own(month)).toBe(settings.sulfur_discount);
    // The two crudes' difference over 1.3 percent. In July 2015 the sour crude was the dearer one, 49.93 against 47.79.
    const { sulfur_discount: _, ...units } = settings;
    const [mine, theirs] = [await plan({}), await call("refinery", { month, ...units })];
    expect(theirs.best.dollars).toBe(mine.best.dollars);
    const all = await Promise.all(Array.from({ length: data.market.count }, (_, i) => own(i)));
    expect([Math.min(...all), Math.max(...all)]).toEqual([-160, 810]);
  });
  test("Haverly's puzzle: a search from the sour side stops at $100, and the proven best is $400", async () => {
    const r = await call("pool", { x_demand: 100, cost_b: 16, steps: STEPS });
    const recipes = r.recipes.map(Number);
    expect(Math.max(...recipes)).toBe(400_00);
    expect(recipes[climb(recipes, 30).at(-1)!]).toBe(100_00);
    expect(recipes[climb(recipes, 4).at(-1)!]).toBe(400_00);
  });
});

describe("agents", () => {
  test("the three seats end in one state in every order, retried or not, and a silent one changes it", async () => {
    const run = (o: object) => call("agents", request({ order: "012", safety: "answers", planner: "answers", second: "answers", ...o }));
    expect(seats.length).toBe(3);
    const first = await run({});
    for (const order of ["012", "021", "102", "120", "201", "210"]) for (const safety of ["answers", "drops"]) {
      const r = await run({ order, safety });
      expect([order, safety, r.plant, r.head]).toEqual([order, safety, first.plant, first.head]);
    }
    expect((await run({ safety: "silent" })).head).not.toBe(first.head);
  });
  test("the morning's story holds: the old slate is refused, and the new one earns less", async () => {
    keep("market", data.market);
    keep("crudes", await data.crudes());
    const talk = await Promise.all(steps.map((_, i) => turn(i, call)));
    expect(talk.length).toBe(8);
    expect(talk[3]!.reply.yours.feasible).toBe(false);
    expect(Number(talk[4]!.reply.best.dollars)).toBeLessThan(Number(talk[1]!.reply.best.dollars));
    expect(talk[6]!.reply.complete).toBe(true);
  });
});

describe("the capability map", () => {
  test("counts each crate and each test file once, and leaves none out", () => {
    const names = domains.flatMap((d) => [...(d.crates ?? []), ...(d.units ?? []), ...(d.tests?.split(" ") ?? []).map((t) => `tests/${t}`)]);
    expect(new Set(names).size).toBe(names.length);
    const counted = domains.reduce((n, d) => n + data.measured(d).tests, 0);
    expect(data.source.tests - counted).toBeGreaterThanOrEqual(0);
    expect(data.source.tests - counted).toBeLessThanOrEqual(5);
  });
});

describe("refusals and observations", () => {
  test("one joule short refuses with 111, and the exact need runs", async () => {
    for (const [mode, needs] of [["naphtha", 225_125], ["distillate", 233_675]] as const) {
      const at = (heat_j: number) => refuse.load({ mode, heat_j, hydrogen_umol: 2_500_000 }, call);
      expect((await at(needs - 1)).refused!.code).toBe(111);
      const runs = await at(needs);
      expect(runs.refused).toBeUndefined();
      expect(refuse.view({ mode, heat_j: needs, hydrogen_umol: 2_500_000 }, runs)).toContain("the run balances");
    }
  });
  test("a reading a nanosecond late leaves the planner with nothing to act on", async () => {
    const acts = async (release: string) => (await observe.load({ release }, call)).moves.map((m: any) => m.request);
    expect(await acts("on-time")).toContain("stop_receiving");
    expect(await acts("late")).toEqual(["abstain", "abstain"]);
    expect(await acts("hidden")).toEqual(["abstain", "abstain"]);
  });
  test("every terminal command runs, and only the joule request exits with an error", async () => {
    for (const c of commands) expect([c.name, (await program(c.name, c.args ? c.args.split(" ") : [])).code]).toEqual([c.name, c.name === "l0_conversion" ? 1 : 0]);
  });
});
