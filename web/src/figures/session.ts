/** A morning at the plant, as an agent works it: each step is a real request to the engine and what came back. */
import type { Call, Figure, Reply } from "../figure";
import { group, html } from "../format";
import { icon } from "../parts";
import { read } from "../store";
import { weave } from "./crew";
import { ask, crudeName, money, settings, slate, sourShare, unitName, type Plan } from "./refinery";

type S = { step: number };
interface Turn {
  op: string;
  request: Record<string, unknown>;
  reply: Reply;
  /** The lines of the reply worth reading. */
  shows: [string, string][];
  /** The answer as a small picture. */
  art?: string;
  /** What the agent makes of it. */
  finds: string;
  tone?: "no" | "ok";
}
/** After the compressor trips, this much hydrogen is left, in millions of cubic feet a day. */
export const TRIPPED = 8;
export const steps: [name: string, does: string][] = [
  ["Read the market", "The last closing prices"],
  ["Ask for the best plan", "Eight crudes, seven units"],
  ["Ask what holds it back", "The value of one more of each"],
  ["A compressor trips", "Hydrogen falls from 14 to 8"],
  ["Replan", "Same prices, less hydrogen"],
  ["Thin the residue", "The least diesel that passes"],
  ["Check the coke pit", "Will the crane keep up?"],
  ["Sign off with the crew", "Three seats, one record"],
];

/** A plan's crude as one bar, sweet beside sour. */
const mixbar = (p: Plan, label = "") =>
  `<p class="mixbar">${label ? `<span>${label}</span>` : ""}<i>${p.crudes.filter((c) => Number(c.barrels) > 0).map((c) => `<u class="${c.id.endsWith("sour") ? "sour" : "sweet"}" style="flex-grow:${c.barrels}">${Math.round(Number(c.barrels) / 1000)}% ${c.id.endsWith("sour") ? "sour" : "sweet"}</u>`).join("")}</i></p>`;
const short: Record<string, string> = { "crude unit": "Tower", reformer: "Ref.", cracker: "FCC", coker: "Coker", hydrotreater: "HDT", hydrogen: "H₂", "sulfur plant": "Sulfur" };
/** How full each unit runs. */
const gauges = (p: Plan) =>
  `<ul class="gauges">${p.units.map((u) => `<li class="${Number(u.worth_cents) > 0 ? "tight" : ""}"><i><u style="height:${((Number(u.used) / Math.max(1, Number(u.size))) * 100).toFixed(1)}%"></u></i><span>${short[u.name]}</span></li>`).join("")}</ul>`;
/** The pit filling and emptying, hour by hour. */
function pit(r: Reply, full: number) {
  let d = "M0 60";
  let level = 0;
  const at = (g: number) => (60 - (g / full) * 50).toFixed(1);
  for (const q of r.steps as { hour_tenths: number; cut: number; pit: number; crane: boolean }[]) {
    const x = ((q.hour_tenths / 10 / r.hours) * 300).toFixed(1);
    d += `L${x} ${at(level)}L${x} ${at(q.pit)}`;
    level = q.pit;
    if (q.crane) {
      d += `L${x} 60`;
      level = 0;
    }
  }
  const end = ((r.reached_tenths / 10 / r.hours) * 300).toFixed(1);
  return `<svg class="minipit" viewBox="0 0 300 60" preserveAspectRatio="none" aria-hidden="true"><path class="level" d="${d}L${end} ${at(level)}L${end} 60Z"/><path class="limit" d="M0 10H300"/>${r.complete ? "" : `<path class="stop" d="M${end} 0V60"/>`}</svg>`;
}

export async function turn(step: number, call: Call): Promise<Turn> {
  const last = read<{ last: number }>("close").last;
  const low = { ...settings, hydrogen: TRIPPED };
  const base = { op: "refinery", request: { day: last, ...settings } };
  if (step <= 2) {
    const reply = await ask(call, settings, last);
    const [best, c] = [reply.best as Plan, reply.cents];
    const per = (k: string, by = 1) => `$${(Number(c[k]) / 100 / by).toFixed(2)}`;
    if (step === 0) return { ...base, reply, shows: [["day", reply.day], ["wti", `${per("wti")} a barrel`], ["gasoline", `${per("gasoline", 42)} a gallon`], ["diesel", `${per("diesel", 42)} a gallon`], ["jet", `${per("jet", 42)} a gallon`]], finds: `Diesel is ${per("diesel", 42)} a gallon against ${per("gasoline", 42)} for gasoline, so middle distillate is the prize today.` };
    if (step === 1) return { ...base, reply, tone: "ok", shows: [["earns", `${money(best.dollars)} a day`], ...best.crudes.filter((x) => Number(x.barrels)).map((x): [string, string] => [crudeName(x.id), `${group(x.barrels)} barrels`]), ["gap to the proof", best.earns === best.bound ? "0" : "open"]], finds: `Run ${sourShare(best)}% sour. The plan comes back with a proof that nothing earns more, so there is nothing to second-guess.`, art: mixbar(best) + gauges(best) };
    const tight = best.units.filter((u) => Number(u.worth_cents) > 0).sort((a, b) => Number(b.worth_cents) - Number(a.worth_cents));
    const h = best.units.find((u) => u.name === "hydrogen")!;
    return { ...base, reply, shows: tight.map((u) => [unitName[u.name]!, `+$${(Number(u.worth_cents) / 100).toFixed(2)} ${u.name === "hydrogen" ? "per 1,000 cu ft" : "a barrel"}`]), finds: `Another million cubic feet of hydrogen a day would add $${group(Number(h.worth_cents) * 10)}. That is the phone call to make.`, art: gauges(best) };
  }
  if (step === 3) {
    const plan = (await ask(call, settings, last)).best as Plan;
    const [a, b] = plan.crudes.filter((x) => Number(x.barrels));
    const keep = slate(a!.id, b!.id, Math.round(Number(a!.barrels) / 1000));
    const reply = await ask(call, low, last, keep);
    const yours = reply.yours as Plan;
    return { op: "refinery", request: { day: last, ...low, slate: keep }, reply, tone: "no", shows: [["feasible", String(yours.feasible)], ["blocked by", (yours.blocked_by ?? []).map((n) => unitName[n] ?? n).join(", ")], ["proof checked", String(yours.proved)]], finds: "The crude already lined up can’t be cleaned on this much hydrogen. The engine refuses the plan and proves no rearrangement saves it.", art: mixbar(plan, "On order") };
  }
  if (step === 4) {
    const [reply, before] = [await ask(call, low, last), (await ask(call, settings, last)).best as Plan];
    const best = reply.best as Plan;
    return { op: "refinery", request: { day: last, ...low }, reply, tone: "ok", shows: [["earns", `${money(best.dollars)} a day`], ...best.crudes.filter((x) => Number(x.barrels)).map((x): [string, string] => [crudeName(x.id), `${group(x.barrels)} barrels`]), ["gap to the proof", best.earns === best.bound ? "0" : "open"]], finds: `Drop from ${sourShare(before)}% sour to ${sourShare(best)}% and keep running. The outage costs ${money(Number(before.dollars) - Number(best.dollars))} a day, which is the most a repair crew is worth tonight.`, art: mixbar(before, "Before") + mixbar(best, "Now") + gauges(best) };
  }
  if (step === 5) {
    const request = { crude: "bm-sour", sulfur_ppm: 35_000, cst: 380, cutter_thousandths: 0 };
    const reply = await call("blend", request);
    const least = reply.least_both as number;
    return { op: "blend", request, reply, tone: "ok", shows: [["residue alone", `${group(Math.round(reply.residue_cst_milli / 1000))} cSt`], ["diesel alone", `${(reply.cutter_cst_milli / 1000).toFixed(1)} cSt`], ["least that passes", `${(least / 10).toFixed(1)}% diesel`]], finds: `Every barrel of diesel used as thinner is one not sold as diesel. ${(least / 10).toFixed(1)}% is enough, to a tenth of a percent.`, art: `<p class="mixbar"><i><u class="p-residue" style="flex-grow:${1000 - least}">residue</u><u class="p-diesel" style="flex-grow:${least}">diesel</u></i></p>` };
  }
  if (step === 6) {
    const request = { hours: 96, pit_g: 768, crane_every_h: 36, crane_first_h: 36 };
    const reply = await call("coke", request);
    const hour = reply.reached_tenths / 10;
    return { op: "coke", request, reply, tone: reply.complete ? "ok" : "no", shows: [["drum cuts made", String(reply.steps.filter((q: any) => q.cut).length)], ["reached", `hour ${hour} of ${reply.hours}`], ["pit", reply.complete ? "never full" : "full"]], finds: reply.complete ? "One crane call every 36 hours is enough. The pit never fills." : `On a 36-hour crane the pit fills at hour ${hour}. Book the crane sooner, before a drum has nowhere to go.`, art: pit(reply, request.pit_g) };
  }
  const request = { order: ["seat-planner-2", "seat-hse-1", "seat-planner-1"], safety: "answers", planner: "drops", second: "answers" };
  const reply = await call("agents", request);
  const round = (reply.moves as any[]).slice(-3);
  return { op: "agents", request, reply, tone: "ok", shows: [...round.map((m): [string, string] => [m.seat.replace("seat-", ""), m.applied ? "applied" : `refused, ${m.code}`]), ["record", `${reply.head.slice(0, 16)}…`]], finds: "Safety wins the tank, both planners get a numbered refusal, and the whole morning replays from one digest.", art: weave(reply.head) };
}

const fig: Figure<S, Turn> = {
  start: { step: 1 },
  load: (s, call) => turn(s.step, call),
  say: (s, t) => `<span class="n">${s.step + 1} of ${steps.length}</span> ${t.finds}`,
  view(s, t) {
    const json = (v: Record<string, unknown>) =>
      Object.entries(v)
        .map(([k, x]) => `  <i>"${k}"</i>: ${html(JSON.stringify(x)).replaceAll(",", ", ")}`)
        .join(",\n");
    const list = steps.map(([name, does], i) => `<li><button type="button" data-set='{"step":${i}}' aria-pressed="${i === s.step}" class="${i === s.step ? "on" : i < s.step ? "past" : ""}"><b>${String(i + 1).padStart(2, "0")}</b><span>${name}<small>${does}</small></span></button></li>`).join("");
    const go = (to: number, label: string, cls: string, side: "left" | "right") => `<button type="button" class="btn sm ${cls}" data-set='{"step":${to}}'${to === s.step ? " disabled" : ""}>${side === "left" ? icon("left") : ""}${label}${side === "right" ? icon("right") : ""}</button>`;
    const rows = t.shows.map(([k, v]) => `<li><span>${html(k)}</span><b>${html(v)}</b></li>`).join("");
    return `<div class="session"><ol class="turns">${list}</ol><div class="wire"><div class="sent"><p class="micro">The agent asks</p><pre tabindex="0" role="region" aria-label="Request">{\n  <i>"op"</i>: "${t.op}",\n${json(t.request)}\n}</pre></div><div class="got ${t.tone ?? ""}"><p class="micro">${icon(t.tone === "no" ? "stop" : "check")}FORL answers</p><ul>${rows}</ul>${t.art ?? ""}</div><p class="walk">${go(Math.max(0, s.step - 1), "Back", "", "left")}${go((s.step + 1) % steps.length, s.step === steps.length - 1 ? "Start over" : "Next move", "go", "right")}</p></div></div>`;
  },
};
export default fig;
