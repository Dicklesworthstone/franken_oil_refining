/** Holds the agent's month in the page to what the agent was told at its end, and the drawing to the orders that it gave. */
import { describe, expect, test } from "bun:test";
import kept from "../data/agent.json";
import played from "../data/month.json";
import { month } from "./engine";
import fig, { type Agent, orders } from "./figures/agent";
import { type Game, told } from "./figures/month";
import { DAYS, told as lines } from "./month";
import { keep } from "./store";

const agent = kept as Agent;
const game = played as unknown as Game;
keep("agent", agent);
keep("game", game);
const replay = async (words: string) => {
  const r = await month({ month: agent.month, words });
  expect([r.stderr.split("\n").at(-1), r.code]).toEqual(["", 0]);
  const { mornings, you } = told(lines(r.stdout));
  return { mornings, you: you as typeof you & { world: string } };
};
/** One replay for all tests that need the agent's own month. */
const its = replay(orders(agent));

describe("the month that an AI agent ran", () => {
  test("ends here with the agent's dollars, and with the fingerprint of its orders in today's refinery", async () => {
    const { mornings, you } = await its;
    expect([you.earned_usd, you.world]).toEqual([agent.earned_usd, agent.again]);
    expect([mornings.length, agent.days.length]).toEqual([DAYS, DAYS]);
    expect([you.missing_nmol, you.missing_j]).toEqual([0, 0]);
  }, 60_000);
  test("another order gives another fingerprint, and the page says so", async () => {
    const days = structuredClone(agent.days);
    const sold = days.find((day) => (day.sell.diesel ?? 0) > 1000)!;
    sold.sell.diesel! -= 1;
    const other = await replay(orders({ ...agent, days }));
    expect(other.you.world).not.toBe(agent.again);
    expect(fig.view({ day: 1 }, other)).toContain("ended differently");
    expect(fig.view({ day: 1 }, await its)).toContain("to the same dollar");
  }, 60_000);
  test("each morning shows the orders of that day, and never more than the tank held", async () => {
    const data = await its;
    agent.days.forEach((day, k) => {
      const page = fig.view({ day: k + 1 }, data);
      const list = /<ul class="calls">(.*?)<\/ul>/.exec(page)![1]!;
      const asked = Object.keys(day.sell).length;
      expect(list.match(/<li/g)!.length).toBe(asked + (day.run ? 1 : 0) || 1);
      for (const [, height] of page.matchAll(/<[us] style="height:(-?[\d.]+)%"/g)) {
        expect(Number(height)).toBeGreaterThanOrEqual(0);
        expect(Number(height)).toBeLessThanOrEqual(100);
      }
    });
  }, 60_000);
  test("the finding names no winner that the numbers don't", async () => {
    const { mornings, you } = await its;
    const planner = game.months.find((m) => m.month === agent.month)!.others.find((o) => o.manager === "plans ahead")!.earned_usd;
    expect(fig.say!({ day: 1 }, { mornings, you: { ...you, earned_usd: planner + 1 } })).toContain("beat FORL’s own planner");
    expect(fig.say!({ day: 1 }, { mornings, you: { ...you, earned_usd: planner } })).not.toContain("beat");
  }, 60_000);
});
