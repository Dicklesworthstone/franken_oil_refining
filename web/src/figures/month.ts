/** A month at the refinery: choose how the crude tower runs and what to sell on which day. FORL plays all thirty days and proves what was possible. */
import type { Call, Figure } from "../figure";
import { group, html } from "../format";
import { type asked, OTHERS } from "../month";
import { icon, range } from "../parts";
import { read } from "../store";
import { money } from "./refinery";

type Tons = Record<string, number>;
export interface Morning {
  day: number;
  tank_tons: Tons;
  usd_a_ton: Tons;
  hours_run: number;
}
export interface Ended {
  manager: string;
  earned_usd: number;
  most_usd?: number;
  /** What prices did to the tanks overnight beyond what their own law expected. */
  luck_usd: number;
  hours: number;
  missing_nmol: number;
  missing_j: number;
}
export interface Opening {
  usual_hour_tons: Tons;
  room_tons: Tons;
  jetty_tons_a_day: Tons;
  ship_tons: number;
}
/** What the other managers earned here, with the ceiling that this browser proved over each of them. */
interface Checked {
  others: Ended[];
  ms: number;
}
/** What a month brings to whoever plays it. The build asks the same program for it. */
export interface Known {
  month: number;
  prices: Tons[];
  others: Ended[];
}
export interface Game {
  opening: Opening;
  /** The usual prices, in dollars a ton. */
  usual: Tons;
  /** Why the refinery refuses a setting, under the setting. */
  refused: Record<string, string>;
  months: Known[];
  /** The play that the page opens with. A test plays it again. */
  first: D;
  /** The SHA-256 of all that the program printed in it, on a build host. */
  print: string;
}
/** `flips` are the days of one month on which the visitor does the other thing than the rule, as `1:diesel.12 coke.3`. `proof` names the play whose ceiling they want proved here, and `check` asks for the check without FORL. */
type S = { month: number; set: string; over: number; wait: number; flips: string; proof: string; check: boolean };
/** What `src/second.ts` says of the planner's month and of its ceiling. */
interface Second {
  wrong: string[];
  most_usd: number;
  moves: number;
  ms: number;
}
export interface D {
  mornings: Morning[];
  you: Ended;
  /** The other managers, once this browser has played them and proved the ceiling itself. */
  proof?: Checked | "proving" | "failed";
  second?: Second | "failed";
}

export const products = ["gasoline", "diesel", "heavy-oil", "kerosene", "lpg", "coker-naphtha", "coke"];
export const names: Record<string, string> = { crude: "Crude", gasoline: "Gasoline", diesel: "Diesel", "heavy-oil": "Heavy oil", kerosene: "Kerosene", lpg: "LPG", "coker-naphtha": "Coker naphtha", coke: "Coke" };
export const hue: Record<string, string> = { crude: "k-crude", gasoline: "p-naphtha", diesel: "p-diesel", "heavy-oil": "p-residue", kerosene: "p-kerosene", lpg: "p-gas", "coker-naphtha": "p-light", coke: "k-coke" };
export const recipes: [string, string][] = [
  ["1000/1000/1000", "As usual"],
  ["1100/1000/1000", "More kerosene"],
  ["1200/950/1000", "Even more kerosene"],
  ["850/1000/1000", "Less kerosene"],
  ["1000/1030/1000", "More diesel"],
  ["1000/920/1000", "Less diesel"],
  ["1000/1060/1000", "Too much diesel"],
];

/** The visitor's own days in this month. Those of another month stay out of it. */
const mine = ({ month, flips }: Pick<S, "month" | "flips">) => (flips.startsWith(`${month}:`) ? flips.slice(`${month}:`.length) : "");
/** A play as the lines that its manager says, all mornings at once: a rule for selling, and the days on which the visitor does the other thing. */
export function words(game: Game, known: Known, { set, over, wait, flips }: Pick<S, "set" | "over" | "wait" | "flips">) {
  const waited: Tons = {};
  const other = new Set(mine({ month: known.month, flips }).split(" "));
  const out: string[] = [];
  known.prices.forEach((prices, day) => {
    if (!day) out.push(`run ${set}`);
    for (const name of products) {
      const rule = prices[name]! >= game.usual[name]! * (1 + over / 100) || (waited[name] ?? 0) >= wait;
      if (rule !== other.has(`${name}.${day}`)) {
        out.push(`sell ${name} ${Math.floor(game.opening.jetty_tons_a_day[name]!)}`);
        waited[name] = 0;
      } else waited[name] = (waited[name] ?? 0) + 1;
    }
    out.push("done");
  });
  return `${out.join("\n")}\n`;
}
/** The lines that the program prints, as a play. */
export function told(lines: any[]) {
  const ended = lines.filter((line) => line.manager) as Ended[];
  if (!ended[0]) throw Error("The month has no end");
  return { mornings: lines.filter((line) => line.tank_tons) as Morning[], you: ended[0], others: ended.slice(1) };
}
async function lines(call: Call, request: Parameters<typeof asked>[0]): Promise<any[]> {
  const reply = await call("month", request);
  if (!reply.ok) throw Error(reply.error);
  return reply.lines;
}
export const play = async (call: Call, month: number, commands: string) => told(await lines(call, { month, words: commands }));
/** The others' month and the ceiling over the visitor's, in parts that run side by side. Everybody here runs the menu's settings, so the one ceiling is over all of them. */
export async function prove(call: Call, month: number, commands: string): Promise<Checked> {
  const from = performance.now();
  const [own, ...rest] = await Promise.all([lines(call, { month, words: commands, part: 0 }), ...OTHERS.map((_, i) => lines(call, { month, part: i + 1 }))]);
  const most_usd = told(own!).you.most_usd!;
  const others = rest.flat().filter((line) => line.manager).map((line) => ({ ...line, most_usd }) as Ended);
  if (!(others.length === OTHERS.flat().length && others.every((o) => o.earned_usd <= most_usd))) throw Error("Somebody is missing or earned more than the ceiling");
  return { others, ms: performance.now() - from };
}
/** The tons that left on each morning: what was asked for, or all that the tank held. */
function sold(game: Game, known: Known, s: S, mornings: Morning[]) {
  const days: Tons[] = [{}];
  for (const line of words(game, known, s).split("\n")) {
    const [verb, name, tons] = line.split(" ");
    if (verb === "sell") days.at(-1)![name!] = Math.min(Number(tons), mornings[days.length - 1]!.tank_tons[name!]!);
    if (verb === "done") days.push({});
  }
  return days.slice(0, mornings.length);
}

const turned = (s: S, cell: string) => {
  const all = new Set(mine(s).split(" ").filter(Boolean));
  if (!all.delete(cell)) all.add(cell);
  return all.size ? `${s.month}:${[...all].sort().join(" ")}` : "";
};
/** The ceilings that this browser proves, under the play that they belong to. One that failed is not begun again by itself. */
const proofs = new Map<string, Checked | "proving" | "failed">();
const played = (s: S) => [s.month, s.set, s.over, s.wait, mine(s)].join("|");
const ofMonth = (s: S) => read<Game>("game").months.find((m) => m.month === s.month)!;
export const by = (others: Ended[], name: string) => others.find((o) => o.manager === name)!;
const signed = (usd: number) => `${usd < 0 ? "−" : "+"}${money(Math.abs(usd))}`;
/** Those that decide each morning without looking ahead. */
const simple = ["idle", "usual", "follows the prices", "waits for a price"];
export const bestSimple = (others: Ended[]) => Math.max(...others.filter((o) => simple.includes(o.manager)).map((o) => o.earned_usd));
export const ceiling = (others: Ended[]) => Math.max(...others.map((o) => o.most_usd!));
const set = (state: Partial<S>) => `data-set="${html(JSON.stringify(state))}"`;

const fig: Figure<S, D> = {
  start: { month: 1, set: "1000/1000/1000", over: 0, wait: 2, flips: "", proof: "", check: false },
  async load(s, call, _note, redo) {
    const [game, known] = [read<Game>("game"), ofMonth(s)];
    // The opening play comes with the page, so the program is only fetched when somebody wants another.
    const [key, commands] = [played(s), words(game, known, s)];
    // It takes a while, so the game goes on beside it.
    if (s.proof === key && !proofs.has(key)) {
      proofs.set(key, "proving");
      void prove(call, s.month, commands)
        .then((proof) => proofs.set(key, proof))
        .catch((error) => {
          console.error("month:", error);
          proofs.set(key, "failed");
        })
        .finally(redo);
    }
    const failed = (error: unknown) => {
      console.error("month:", error);
      return "failed" as const;
    };
    const second = s.check ? await call("proof", { month: s.month }).then((reply) => (reply.ok ? (reply as unknown as Second) : failed(reply.error)), failed) : undefined;
    const beside = () => ({ proof: proofs.get(key), second });
    if (key === played(fig.start)) return { ...game.first, ...beside() };
    const { mornings, you } = await play(call, s.month, commands);
    return { mornings, you, ...beside() };
  },
  controls(s) {
    const { months } = read<Game>("game");
    const chips = (label: string, items: [string, Partial<S>][]) => `<div class="presets" role="group" aria-label="${label}">${items.map(([name, state]) => `<button type="button" class="chip" ${set(state)}>${name}</button>`).join("")}</div>`;
    return (
      chips("Month", months.map((m) => [`Month ${m.month}`, { month: m.month }])) +
      chips("What the crude tower gives", recipes.map(([setting, name]) => [name, { set: setting }])) +
      `<div class="dials two">${range({ k: "over", label: "Sell a product when its price is", min: -10, max: 10, step: 1, value: s.over, as: "overusual" })}${range({ k: "wait", label: "But hold it no longer than", min: 0, max: 6, step: 1, value: s.wait, as: "days" })}</div>`
    );
  },
  say(s, { you }) {
    const { others } = ofMonth(s);
    const planner = by(others, "plans ahead").earned_usd;
    const why = read<Game>("game").refused[s.set];
    if (why) return `The refinery refuses that setting and <em class="g">keeps its old one.</em>`;
    const share = Math.floor((you.earned_usd / ceiling(others)) * 100);
    if (you.earned_usd > planner) return `Your month earned ${money(you.earned_usd)}. That beats FORL’s planner and is <em class="g">${share}% of what anybody could earn</em>.`;
    return `Your month earned ${money(you.earned_usd)}. FORL’s planner earned <em class="g">${money(planner - you.earned_usd)} more</em>.`;
  },
  view(s, { mornings, you, proof: state, second }) {
    const game = read<Game>("game");
    const known = ofMonth(s);
    const checked = typeof state === "object" ? state : undefined;
    const others = checked?.others ?? known.others;
    const most = ceiling(others);
    const n = mornings.length;
    const why = game.refused[s.set];
    const left = sold(game, known, s, mornings);
    const bar = (name: string, usd: number, cls: string) => `<div class="earn ${cls}"><span>${name}</span><i><u style="width:${Math.max(0, (usd / most) * 100).toFixed(2)}%"></u></i><b>${money(usd)}</b></div>`;
    const row = (name: string) => {
      const [room, usual] = [game.opening.room_tons[name]!, game.usual[name]!];
      const H = 40;
      const y = (tons: number) => (H - Math.min(1, tons / room) * H).toFixed(2);
      // What stood there in the morning, and right after the sale. Then the day fills the tank again.
      const line = mornings.map((m, d) => `L${d} ${y(m.tank_tons[name]!)}L${(d + 0.1).toFixed(1)} ${y(m.tank_tons[name]! - (left[d]![name] ?? 0))}`).join("");
      const cells = mornings
        .map((m, d) => {
          const [tons, usd] = [left[d]![name] ?? 0, m.usd_a_ton[name]!];
          const off = usd / usual - 1;
          const look = `class="${off >= 0 ? "dear" : "cheap"}" style="--off:${Math.min(100, Math.abs(off) * 900).toFixed(0)}%"`;
          if (name === "crude") return `<i ${look}></i>`;
          const did = tons ? `${group(Math.round(tons))} tons sold` : "nothing sold";
          return `<button type="button" tabindex="-1" ${look} aria-pressed="${tons > 0}" title="Day ${d + 1}, $${usd.toFixed(0)} a ton: ${did}" aria-label="${names[name]}, day ${d + 1}, $${usd.toFixed(0)} a ton: ${did}" ${set({ flips: turned(s, `${name}.${d}`) })}></button>`;
        })
        .join("");
      const usd = mornings.reduce((sum, m, d) => sum + (left[d]![name] ?? 0) * m.usd_a_ton[name]!, 0);
      const ships = mornings.filter((m, d) => d && m.tank_tons.crude! > mornings[d - 1]!.tank_tons.crude!).length;
      return `<li class="${hue[name]}"><h5>${names[name]}<small>usually $${usual} a ton</small></h5><div class="tank"><svg viewBox="0 0 ${n} ${H}" preserveAspectRatio="none" aria-hidden="true"><path d="M0 ${H}${line}L${n} ${y(mornings.at(-1)!.tank_tons[name]! - (left[n - 1]![name] ?? 0))}V${H}Z"/></svg><div class="days">${cells}</div></div><b>${name === "crude" ? `${ships} ships` : money(usd)}</b></li>`;
    };
    // The last day has no morning after it, so its hours are what the month's sum leaves.
    const ran = mornings.map((_, d) => mornings[d + 1]?.hours_run ?? you.hours - mornings.reduce((sum, m) => sum + m.hours_run, 0));
    const full = new Map<string, number>();
    ran.forEach((hours, d) => {
      const next = mornings[d + 1];
      if (hours >= 24 || !next) return;
      // It stands before a tank would run over, so the tank that stopped it has room for less than about an hour.
      const room = (name: string) => (game.opening.room_tons[name]! - next.tank_tons[name]!) / game.opening.usual_hour_tons[name]!;
      const tightest = products.reduce((a, b) => (room(b) < room(a) ? b : a));
      const cause = next.tank_tons.crude! < game.opening.usual_hour_tons.crude! ? "crude" : room(tightest) < 1.25 ? tightest : undefined;
      if (cause) full.set(cause, (full.get(cause) ?? 0) + 24 - hours);
    });
    const [worst] = [...full].sort((a, b) => b[1] - a[1]);
    const stood = n * 24 - you.hours;
    const cause = worst && (worst[0] === "crude" ? "it had no crude" : `the ${names[worst[0]]!.replace(/^[A-Z](?=[a-z])/, (c) => c.toLowerCase())} tank was full`);
    const stopped = stood && !why ? `<p class="verdict no">${icon("stop")}<span><b>The refinery stood still for ${stood} of ${n * 24} hours.</b>${cause ? ` For ${worst![1] === stood ? "all" : worst![1]} of them ${cause}.` : ""}</span></p>` : "";
    const works = `<li class="k-works"><h5>Refinery<small>hours it ran each day</small></h5><div class="tank"><div class="days ran">${ran.map((hours, d) => `<i title="Day ${d + 1}: ran ${hours} of 24 hours"><u style="height:${((hours / 24) * 100).toFixed(0)}%"></u></i>`).join("")}</div></div><b>${Math.round((you.hours / (n * 24)) * 100)}%</b></li>`;
    const cell = (label: string, value: string) => `<div><dt>${label}</dt><dd>${value}</dd></div>`;
    const refused = why ? `<p class="verdict no">${icon("stop")}<span><b>Refused.</b> ${html(why)}.</span></p>` : "";
    const ask = (name: string, state: Partial<S>) => `<button type="button" class="chip" ${set(state)}>${name}</button>`;
    const asks = (state ? "" : ask("Prove it here", { proof: played(s) })) + (s.check ? "" : ask("Check it without FORL", { check: true }));
    const below = asks && `<span class="asks">${asks}</span>`;
    const proof = checked
      ? `<p class="proof wide">${icon("seal")}<span><b>Proved in this browser.</b>Nobody could have earned more than $${group(most)} with these settings, not even with every price known ahead. Playing the other managers and proving it took ${Math.round(checked.ms / 1000)} seconds here.${below}</span></p>`
      : state === "proving"
        ? `<p class="proof wide">${icon("seal")}<span><b>Proving it here…</b>Six other managers play this month in your browser, and then the ceiling is proved. Play on meanwhile.${below}</span></p>`
        : `<p class="proof wide">${icon("seal")}<span><b>Nobody could have earned more than $${group(most)}.</b>That holds even for a manager who knows every price and every ship ahead.${below}</span></p>`;
    const time = (ms: number) => (ms < 1.5 ? "about a millisecond" : `${Math.round(ms)} milliseconds`);
    const without = !second
      ? ""
      : second === "failed"
        ? `<p class="verdict no">${icon("stop")}<span><b>The check without FORL did not run.</b> Reload the page and try again.</span></p>`
        : second.wrong.length
          ? `<p class="verdict no">${icon("stop")}<span><b>The check without FORL found a mistake.</b> ${html(second.wrong[0]!)}.</span></p>`
          : `<p class="proof wide">${icon("seal")}<span><b>Checked without FORL.</b>This page has a second program that shares no code with FORL. It played the planner’s month again, all ${second.moves} moves, and every one was possible. Then it worked out for itself what nobody can pass: $${group(second.most_usd)}. That took ${time(second.ms)} here.</span></p>`;
    return `<div class="duel four">${bar("You", you.earned_usd, "you")}${bar("Best simple rule", bestSimple(others), "rule")}${bar("FORL’s planner", by(others, "plans ahead").earned_usd, "best")}${bar("Proved ceiling", most, "roof")}</div>${refused}${stopped}<ul class="farm">${works}${["crude", ...products].map(row).join("")}</ul><p class="key"><span><i class="k-dear"></i>dearer than usual</span><span><i class="k-cheap"></i>cheaper than usual</span><span><i class="k-sold"></i>sold that morning</span>${mine(s) ? `<button type="button" class="chip" ${set({ flips: "" })}>Undo my days</button>` : ""}</p><dl class="counts four">${cell("Hours the refinery ran", `${you.hours} of ${n * 24}`)}${cell("Your luck with prices", `${signed(you.luck_usd)}<small>FORL’s planner ${signed(by(others, "plans ahead").luck_usd)}</small>`)}${cell("Atoms missing at the end", group(you.missing_nmol))}${cell("Joules missing at the end", group(you.missing_j))}</dl>${proof}${without}`;
  },
};
/** What the buttons with settings ask for in the month that the page opens with. */
export const soon = () => {
  const known = ofMonth(fig.start);
  return recipes.slice(1).map(([set]) => ({ month: known.month, words: words(read<Game>("game"), known, { ...fig.start, set }) }));
};
export default fig;
