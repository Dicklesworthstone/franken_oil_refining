/** A month that an AI agent played, order by order. The orders and the words are the agent's own; the refinery's answers are worked out again wherever the page is open. */
import type { Figure } from "../figure";
import { group, html } from "../format";
import { icon, range } from "../parts";
import { read } from "../store";
import { bestSimple, by, ceiling, type Ended, type Game, hue, type Morning, names, play, products } from "./month";
import { money } from "./refinery";

export interface Day {
  /** What the agent said before it gave these orders. */
  said?: string;
  run?: string;
  sell: Record<string, number>;
}
export interface Agent {
  model: string;
  month: number;
  /** How many settings it asked about, and on how many mornings its orders were refused. */
  tried: number;
  refused: number;
  days: Day[];
  /** What the month told the agent at its end: its dollars, and the fingerprint over everything that moved. */
  earned_usd: number;
  world: string;
  /** The fingerprint that the same orders give in the refinery as it is now. FORL has closed the refinery's heat since (RC-33.89), which moves no ton and no dollar of this month. */
  again: string;
}
type S = { day: number };
interface D {
  mornings: Morning[];
  you: Ended & { world: string };
}

/** The agent's month as the lines that the program reads. */
export const orders = ({ days }: Agent) =>
  days
    .map(({ run, sell }) => [...(run ? [`run ${run}`] : []), ...Object.entries(sell).map(([name, tons]) => `sell ${name} ${tons}`), "done"].join("\n"))
    .concat("")
    .join("\n");

const flows = ["kerosene", "diesel", "gas oil"];
/** `1100/1000/1000` in words. */
function setting(run: string) {
  const [parts, heat] = [run.split(/[+-]/)[0]!.split("/").map(Number), /[+-]\d+$/.exec(run)?.[0]];
  const moved = parts.flatMap((part, k) => (part === 1000 ? [] : [`${Math.abs(part - 1000) / 10}% ${part > 1000 ? "more" : "less"} ${flows[k]}`]));
  if (heat) moved.push(`the hydrotreater ${Math.abs(Number(heat))} K ${Number(heat) > 0 ? "hotter" : "colder"}`);
  return moved.length ? moved.join(", ") : "the usual way";
}
const worth = (day: Day, morning: Morning) => Object.entries(day.sell).reduce((sum, [name, tons]) => sum + Math.min(tons, morning.tank_tons[name]!) * morning.usd_a_ton[name]!, 0);

const fig: Figure<S, D> = {
  start: { day: 13 },
  async load(_, call) {
    const agent = read<Agent>("agent");
    const { mornings, you } = await play(call, agent.month, orders(agent));
    return { mornings, you: you as D["you"] };
  },
  controls: ({ day }) => `<div class="dials one">${range({ k: "day", label: "Look over its shoulder", min: 1, max: read<Agent>("agent").days.length, step: 1, value: day, as: "dayof" })}</div>`,
  say(_, { you }) {
    const agent = read<Agent>("agent");
    const { others } = read<Game>("game").months.find((m) => m.month === agent.month)!;
    const [rule, planner] = [bestSimple(others), by(others, "plans ahead").earned_usd];
    const share = Math.floor((you.earned_usd / ceiling(others)) * 100);
    if (you.earned_usd > planner) return `The agent earned ${money(you.earned_usd)} and <em class="g">beat FORL’s own planner by ${money(you.earned_usd - planner)}.</em>`;
    return `The agent earned ${money(you.earned_usd)}: <em class="g">${share}% of what anybody could</em>${you.earned_usd > rule ? ", and more than every simple rule" : ""}.`;
  },
  view({ day }, { mornings, you }) {
    const [agent, game] = [read<Agent>("agent"), read<Game>("game")];
    const { others } = game.months.find((m) => m.month === agent.month)!;
    const [now, morning, most] = [agent.days[day - 1]!, mornings[day - 1]!, ceiling(others)];
    // Its last words stand until it says something else.
    const spoke = agent.days.slice(0, day).findLastIndex((d) => d.said);
    const words = spoke < 0 ? "" : `<blockquote><p>${html(agent.days[spoke]!.said!)}</p><footer>${spoke === day - 1 ? "Said this morning" : `Said on day ${spoke + 1}`}</footer></blockquote>`;
    const sales = products.filter((name) => now.sell[name]);
    const lines = [
      ...(now.run ? [`<li class="k-works"><span>Run</span><b>${setting(now.run)}</b></li>`] : []),
      ...sales.map((name) => `<li class="${hue[name]}"><span>Sell ${names[name]!.replace(/^[A-Z](?=[a-z])/, (c) => c.toLowerCase())}</span><b>${group(Math.round(Math.min(now.sell[name]!, morning.tank_tons[name]!)))} t</b><i>$${morning.usd_a_ton[name]!.toFixed(0)}</i></li>`),
    ];
    const card = `<div class="agent-says"><h5>${html(agent.model)}<small>day ${day} of ${agent.days.length}</small></h5>${words}<ul class="calls">${lines.join("") || "<li><span>Sell nothing today</span></li>"}</ul><p class="micro">${sales.length ? `${money(worth(now, morning))} over the jetty` : "The tanks fill up"}</p></div>`;
    const tanks = ["crude", ...products]
      .map((name) => {
        const [room, there] = [game.opening.room_tons[name]!, morning.tank_tons[name]!];
        const goes = Math.min(now.sell[name] ?? 0, there);
        const [full, sold] = [(there / room) * 100, (goes / room) * 100];
        const off = morning.usd_a_ton[name]! / game.usual[name]! - 1;
        const price = `$${morning.usd_a_ton[name]!.toFixed(0)}`;
        const says = `${names[name]}: ${Math.round(full)}% full, ${price} a ton, ${off >= 0 ? "above" : "below"} the usual $${game.usual[name]}${goes ? `, ${group(Math.round(goes))} tons go` : ""}`;
        return `<li class="${hue[name]}" title="${says}" aria-label="${says}"><i><u style="height:${(full - sold).toFixed(1)}%"></u><s style="height:${sold.toFixed(1)}%"></s></i><b class="${off >= 0 ? "dear" : "cheap"}">${price}</b><span>${names[name]}</span></li>`;
      })
      .join("");
    const takings = agent.days.map((d, k) => worth(d, mornings[k]!));
    const top = Math.max(...takings);
    const strip = agent.days
      .map((d, k) => `<button type="button" tabindex="-1" aria-pressed="${k === day - 1}" ${d.said ? 'data-said=""' : ""} title="Day ${k + 1}: ${money(takings[k]!)} sold" aria-label="Day ${k + 1}, ${money(takings[k]!)} sold" data-set='{"day":${k + 1}}'><u style="height:${((takings[k]! / top) * 100).toFixed(1)}%"></u></button>`)
      .join("");
    const bar = (name: string, usd: number, cls: string) => `<div class="earn ${cls}"><span>${name}</span><i><u style="width:${Math.max(0, (usd / most) * 100).toFixed(2)}%"></u></i><b>${money(usd)}</b></div>`;
    const same = you.earned_usd === agent.earned_usd && you.world === agent.again;
    const proof = same
      ? `<p class="proof wide">${icon("seal")}<span><b>Played again here, to the same dollar.</b>Your browser gave FORL the agent’s ${agent.days.length} days of orders and got $${group(you.earned_usd)}, with the fingerprint that these orders have to leave.</span></p>`
      : `<p class="verdict no">${icon("stop")}<span><b>This replay ended differently from the agent’s month.</b> Reload the page and try again.</span></p>`;
    return `<div class="shoulder">${card}<ul class="store">${tanks}</ul></div><div class="takings" role="group" aria-label="What each day’s sales brought">${strip}</div><div class="duel four">${bar("The agent", you.earned_usd, "you")}${bar("Best simple rule", bestSimple(others), "rule")}${bar("FORL’s planner", by(others, "plans ahead").earned_usd, "best")}${bar("Proved ceiling", most, "roof")}</div>${proof}`;
  },
};
export default fig;
