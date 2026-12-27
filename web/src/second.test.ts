/** Holds the page's check without FORL to the months it is shown beside, and plants lies in them that it has to find. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import kept from "../data/month.json";
import { proofs } from "./engine";
import fig, { type Game } from "./figures/month";
import { answer, judge, type Line, parse, replay } from "./second";
import { keep } from "./store";

const game = kept as unknown as Game;
keep("game", game);
const text = readFileSync(proofs, "utf8");
const lines = text.trim().split("\n");
const TON = 10n ** 21n;

describe("a month checked without FORL", () => {
  test("holds for every month on the page, move for move and under FORL's own ceiling", () => {
    expect(lines.length).toBe(game.months.length);
    for (const { month, prices, others } of game.months) {
      const m = parse(lines.find((line) => line.startsWith(`{"proof":${month},`))!);
      const reply = answer(text, month);
      expect(reply).toMatchObject({ ok: true, wrong: [] });
      // It is the month that the page shows: the same planner, the same prices and the same money.
      const planner = others.find((o) => o.manager === m.manager)!;
      expect(m.manager).toBe("plans ahead");
      expect(Number(m.earned_cents) / 100).toBeCloseTo(planner.earned_usd, -1);
      expect(m.prices.map((day) => day.map(Number))).toEqual(prices.map((day) => m.tanks.map((tank) => Math.round(day[tank.name]! * 100))));
      expect(reply.most_usd).toBeLessThanOrEqual(planner.most_usd!);
      expect(reply.most_usd).toBeGreaterThan(planner.most_usd! * 0.999);
    }
    expect(answer(text, 99).ok).toBe(false);
  });
  test("finds every lie", () => {
    const again = (m: Line) => {
      // Whoever lies about a move also says the money that it brings.
      const told = /the moves earn (-?\d+) cents/.exec(judge(m).wrong.join())?.[1];
      if (told) m.earned_cents = BigInt(told);
    };
    const lies: Record<string, (m: Line) => void> = {
      "a kilogram more sold": (m) => (m.sold[0]![2] += 10n ** 18n),
      "more than the jetty loads": (m) => {
        const [, tank] = m.sold[0]!;
        m.sold[0]![2] = m.jetty_fg[Number(tank)]! + 1n;
        again(m);
      },
      "a sale too few": (m) => void m.sold.pop(),
      "a cent more earned": (m) => (m.earned_cents += 1n),
      "a better price": (m) => (m.prices[Number(m.sold[0]![0]) / 24]![Number(m.sold[0]![1])]! += 1n),
      "an hour told twice": (m) => void m.ran.push([...m.ran[3]!]),
      "an hour of standing that nothing forced": (m) => {
        m.ran.find((ran) => ran[3] === 24n)![3] -= 1n;
        again(m);
      },
      "crude that stays on a ship": (m) => {
        m.landed[0]![1] -= 1n;
        again(m);
      },
      "a ship unseen": (m) => {
        m.landed.pop();
        again(m);
      },
      "a tank that is too full at first": (m) => (m.tanks[2]!.opens_fg = m.tanks[2]!.room_fg + 1n),
      "a sale at noon": (m) => {
        m.sold[0]![0] += 12n;
        again(m);
      },
      "a sale of less than nothing": (m) => {
        m.sold.push([0n, 1n, -TON]);
        again(m);
      },
      "tanks that count more than the last morning's prices": (m) => {
        const last = m.prices.at(-1)!;
        m.prices[29] = last.map((cents) => cents + 100n);
        const { told } = replay(m);
        m.prices[29] = last;
        m.earned_cents = told;
      },
      "a setting that does not exist": (m) => (m.ran[0]![2] = 99n),
      "a lower ceiling than the worths prove": (m) => (m.most_cents = judge(m).most_cents - 1n),
      "worths for too few days": (m) => void m.worths.pop(),
      "a ship every day": (m) => (m.ships = Array.from({ length: 30 }, (_, day) => [BigInt(24 * day + 1), 120n])),
    };
    for (const [lie, tell] of Object.entries(lies)) {
      const m = parse(lines[0]!);
      expect(judge(m).wrong).toEqual([]);
      tell(m);
      expect([lie, judge(m).wrong.length > 0]).toEqual([lie, true]);
    }
  });
  test("no list of worths proves less than the planner earned", () => {
    // Bad worths may make the ceiling higher and never too low.
    let seed = 7;
    const dice = (sides: number) => (seed = (seed * 48271) % 2147483647) % sides;
    const m = parse(lines[0]!);
    for (const wild of [100, 3_000, 60_000]) {
      const worths = m.worths.map((step) => step.map((worth) => worth + BigInt(dice(2 * wild + 1) - wild)));
      const { wrong, most_cents } = judge({ ...m, worths, most_cents: 10n ** 15n });
      expect(wrong).toEqual([]);
      expect(most_cents).toBeGreaterThan(m.earned_cents);
    }
  });
  test("the page says what the check found, and tells a mistake as one", () => {
    const s = { ...fig.start, check: true };
    const second = answer(text, 1) as any;
    const shown = (second: any) => fig.view(s, { ...game.first, second });
    expect(shown(second)).toContain("Checked without FORL");
    expect(shown(second)).toContain(`all ${second.moves} moves`);
    expect(shown({ ...second, wrong: ["hour 3: <b>"] })).toContain("found a mistake.</b> hour 3: &lt;b&gt;.");
    expect(shown("failed")).toContain("did not run");
    expect(shown(second)).not.toContain("Check it without FORL");
    expect(fig.view(fig.start, game.first)).toContain("Check it without FORL");
  });
});
