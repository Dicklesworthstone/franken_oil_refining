/** Holds the month in the page to the month on a build host, and the drawing to what was played. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import kept from "../data/month.json";
import { hours, month } from "./engine";
import fig, { type Game, recipes, told, words } from "./figures/month";
import { DAYS, told as lines } from "./month";
import { keep } from "./store";

const game = kept as unknown as Game;
keep("game", game);
const s = fig.start;
const known = game.months.find((m) => m.month === s.month)!;
const sha256 = (text: string) => new Bun.CryptoHasher("sha256").update(text).digest("hex");

describe("a month at the refinery", () => {
  test("the page's engine plays the opening month as a build host did, byte for byte", async () => {
    const r = await month({ month: s.month, words: words(game, known, s), all: false });
    expect([r.stderr.split("\n").at(-1), r.code, sha256(r.stdout)]).toEqual(["", 0, game.print]);
    const { mornings, you } = told(lines(r.stdout));
    expect(mornings.length).toBe(DAYS);
    expect(you.earned_usd).toBe(game.first.you.earned_usd);
    expect([you.missing_nmol, you.missing_j]).toEqual([0, 0]);
  }, 60_000);
  test("the other managers earn here what they earned there, under the same ceiling", async () => {
    const r = await month({ month: s.month, words: words(game, known, s), all: true });
    const { you, others } = told(lines(r.stdout));
    const short = (all: typeof others) => all.map(({ manager, earned_usd, most_usd, luck_usd }) => ({ manager, earned_usd, most_usd, luck_usd }));
    expect(short(others)).toEqual(short(known.others));
    for (const one of [you, ...others]) expect(one.earned_usd).toBeLessThanOrEqual(one.most_usd!);
  }, 300_000);
  test("the refinery refuses here what it refused there, and a setting nobody settled", async () => {
    const [setting] = Object.keys(game.refused);
    const r = await month({ month: s.month, words: `run ${setting}\nrun 1011/1000/1000\ndone\n`, all: false });
    const [why, unknown] = lines(r.stdout).filter((line) => line.refused?.length && !line.tank_tons);
    expect(why.refused.replace(/^HYDROTREATER/, "The hydrotreater")).toBe(game.refused[setting!]);
    expect(unknown.refused).toContain("nobody worked this setting out");
  }, 60_000);
  test("hours in which one digit is another are refused", async () => {
    const text = readFileSync(hours, "utf8");
    const at = text.indexOf("\t", text.indexOf("\n")) + 2;
    const other = text[at] === "7" ? "8" : "7";
    const r = await month({ month: 1, words: "", all: false }, new TextEncoder().encode(text.slice(0, at) + other + text.slice(at + 1)));
    expect(r.code).not.toBe(0);
    expect(r.stderr).toContain("the text is not the one that its digest names");
  }, 60_000);
  test("a day that the visitor turns around changes that product's sales alone", () => {
    const sales = (flips: string, name: string) => words(game, known, { ...s, flips }).split("done\n").map((day) => day.split("\n").filter((line) => line.startsWith(`sell ${name} `)).length);
    const [before, after] = [sales("", "diesel"), sales(`${s.month}:diesel.12`, "diesel")];
    expect(before[12]! + after[12]!).toBe(1);
    expect(after.slice(0, 12)).toEqual(before.slice(0, 12));
    expect(sales(`${s.month}:diesel.12`, "coke")).toEqual(sales("", "coke"));
    // The days of another month stay out of it.
    expect(words(game, known, { ...s, flips: `${s.month + 1}:diesel.12` })).toBe(words(game, known, s));
  });
  test("the game goes on while a ceiling is being proved, and a proof that failed is not begun again", async () => {
    const { mornings, you } = game.first;
    let proofs = 0;
    const run = async (wait: number, end: (proof: { resolve: (reply: any) => void }) => void) => {
      const s = { ...fig.start, wait };
      const proof = `${s.month}|${s.set}|${s.over}|${wait}|`;
      const slow = Promise.withResolvers<any>();
      const call = (async (_op: string, request?: Record<string, unknown>) => {
        if (request!.all) proofs += 1;
        return request!.all ? slow.promise : { ok: true, lines: [...mornings, { ...you, manager: "you" }], ms: 1 };
      }) as any;
      const redo = Promise.withResolvers<void>();
      const early: any = await fig.load({ ...s, proof }, call, undefined, redo.resolve);
      expect(early.proof).toBe("proving");
      expect(fig.view(s, early)).toContain("Play on meanwhile");
      end(slow);
      await redo.promise;
      return [await fig.load({ ...s, proof }, call), s] as const;
    };
    const [proved, s] = await run(4, (slow) => slow.resolve({ ok: true, lines: [{ ...you, manager: "you" }, ...known.others], ms: 9000 }));
    expect(fig.view(s, proved)).toContain("Proved in this browser");
    const [failed, t] = await run(5, (slow) => slow.resolve({ ok: false, error: "The browser stopped it (a test)" }));
    expect((failed as any).proof).toBe("failed");
    expect(fig.view(t, failed)).not.toContain("Prove it here");
    expect(proofs).toBe(2);
  });
  test("the planner stands beside the best of the simple rules, whichever that was", () => {
    for (const { month, others } of game.months) {
      const rules = others.filter((o) => !["plans ahead", "cheats and knows all"].includes(o.manager)).map((o) => o.earned_usd);
      expect(rules.length).toBe(4);
      const drawn = fig.view({ ...s, month }, { ...game.first, proof: undefined } as any);
      expect(drawn).toContain(`<span>Best simple rule</span><i><u style="width:${((Math.max(...rules) / Math.max(...others.map((o) => o.most_usd!))) * 100).toFixed(2)}%"`);
    }
  });
  test("the drawing holds every tank, every day and no broken number, and names only settings with an answer", () => {
    const drawn = fig.view(s, game.first) + fig.say!(s, game.first) + fig.controls!(s);
    expect(drawn).not.toMatch(/NaN|undefined|Infinity/);
    expect(drawn.match(/aria-pressed="(?:true|false)" title/g)!.length).toBe(7 * DAYS);
    expect(Object.keys(game.refused).every((setting) => recipes.some(([known]) => known === setting))).toBe(true);
    expect(recipes.length - Object.keys(game.refused).length).toBeGreaterThan(3);
  });
});
