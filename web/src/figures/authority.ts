/** What an agent would be allowed to decide: the registry's decision classes, by how much is at stake and how easily it is undone. */
import type { Decision } from "../data";
import type { Figure } from "../figure";
import { html } from "../format";
import { read } from "../store";

/** The registry’s ids in plain words: a name short enough for the map, and what the decision covers. */
const words: Record<string, [name: string, covers: string]> = {
  "DC-SIS": ["Trips and relief", "Emergency trips, interlocks and relief valves"],
  "DC-REG": ["Control loops", "Setpoints on the loops that run the plant from second to second"],
  "DC-APC": ["Unit targets", "Targets for a unit’s advanced control, inside its safe window"],
  "DC-OPS": ["Rates and severity", "How hard to run each unit over the next hours or days"],
  "DC-BLEND": ["Final blend", "The recipe that finishes a batch of fuel"],
  "DC-TANK": ["Tank line-ups", "Which tank feeds what, shift by shift"],
  "DC-SCHED": ["Daily schedule", "Releasing the day’s schedule"],
  "DC-LAB": ["Lab retests", "A retest, an extra sample or a new sampling plan"],
  "DC-DQ": ["Flag a bad meter", "Setting a suspect reading aside and opening an investigation"],
  "DC-FCST": ["Forecasts", "Forecasts and reconciliation runs"],
  "DC-NOM": ["Pipeline changes", "Revising a pipeline booking within its contract"],
  "DC-NOM-AFFIDAVIT": ["Pipeline affidavit", "The sworn statement a carrier asks for"],
  "DC-SPOT": ["Spot sales", "Buying and selling spot barrels"],
  "DC-HEDGE": ["Hedges", "Hedges inside an approved programme"],
  "DC-RIN-TRADE": ["Fuel credits", "Buying renewable-fuel credits within limits"],
  "DC-RIN-RETIRE": ["Retire credits", "Retiring fuel credits, and the yearly compliance filing"],
  "DC-WO": ["Work orders", "The order of repair jobs that don’t affect safety"],
  "DC-DEFER": ["Put off safety work", "Postponing work on safety-critical equipment"],
  "DC-CRUDE": ["Buy a cargo", "Choosing and buying a cargo of crude"],
  "DC-CAT-TA-TIME": ["Shift a shutdown", "Moving a planned shutdown inside its approved band"],
  "DC-CAT-TA": ["Shutdown scope", "What a shutdown covers, how often one comes, and catalyst changes"],
  "DC-MOC": ["Change a procedure", "Changes to equipment or procedures that need a safety review"],
  "DC-ENV-REPORT": ["Emissions reports", "Air, toxics, greenhouse-gas and fuel-standard filings"],
  "DC-FIN-CLOSE": ["Close the books", "Journal entries and closing the period"],
  "DC-CAPEX": ["Build or sell", "Projects, acquisitions, closures and conversions"],
  "DC-ROSTER": ["Shift patterns", "Shift patterns, crew size and overtime"],
  "DC-PRA": ["Report prices", "Reporting trades to the agencies that publish prices"],
};
export const nameOf = (d: Decision) => words[d.id]?.[0] ?? d.id;
export const levels: [id: string, name: string, means: string][] = [
  ["none", "No agent", "No agent path exists. This stays with people and plant systems."],
  ["A1", "Advise", "An agent may write advice. A person decides whether to use it."],
  ["draft", "Draft", "An agent may draft the paperwork. A named person signs and files it."],
  ["A2", "Prepare", "An agent may prepare one action, with its evidence. A person releases it."],
  ["A3", "Act, with a veto", "An agent may act after a waiting period in which any reviewer can stop it."],
  ["A4", "Act, then sampled", "An agent may act inside a signed grant. People review samples afterwards."],
  ["books", "Draft the books", "An agent may prepare entries on a side branch. It can’t approve or close."],
];
const stakes = ["", "Small", "Serious", "Severe"];
const undo = ["Can’t be undone", "Hard to undo", "Undone with effort", "Easily undone"];

type S = { id: string };
const fig: Figure<S, Decision[]> = {
  start: { id: "DC-CRUDE" },
  load: async () => read<Decision[]>("decisions"),
  say(s, all) {
    const d = all.find((x) => x.id === s.id)!;
    const l = levels.find(([id]) => id === d.level)!;
    return `${nameOf(d)}: <em class="g">${l[1]}</em>. ${l[2].split(". ")[0]!.replace(/\.$/, "")}.`;
  },
  view(s, all) {
    const now = all.find((x) => x.id === s.id)!;
    const chip = (d: Decision) => `<button type="button" class="act l-${d.level}${d.id === now.id ? " on" : ""}" data-set='{"id":"${d.id}"}' data-peek aria-pressed="${d.id === now.id}">${nameOf(d)}</button>`;
    const grid = [3, 2, 1]
      .map(
        (sev) =>
          `<div class="rowhead"><b>${stakes[sev]}</b><span>loss if wrong</span></div>${undo
            .map((label, rev) => {
              const here = all.filter((d) => d.sev === sev && d.rev === rev);
              return `<div class="cell${here.length ? "" : " empty"}"><span class="micro">${label}</span>${here.map(chip).join("")}</div>`;
            })
            .join("")}`,
      )
      .join("");
    const other = all.filter((d) => d.rev === null);
    const level = levels.find(([id]) => id === now.level)!;
    const counts = levels.map(([id, name]) => [id, name, all.filter((d) => d.level === id).length] as const);
    return `<p class="pick" aria-hidden="true">${fig.say!(s, all)}</p><div class="split wide-left"><div class="stakes"><div class="colhead" aria-hidden="true"><span></span>${undo.map((u) => `<b>${u}</b>`).join("")}</div><div class="grid">${grid}</div>${other.length ? `<p class="rest">${other.map(chip).join("")}<span>depends on the accounting system’s own rules</span></p>` : ""}</div><div class="side"><ul class="ladder">${counts.map(([id, name, n]) => `<li class="l-${id}${id === now.level ? " on" : ""}"><i></i><span>${name}</span><b>${n}</b></li>`).join("")}</ul><div class="ticket"><h4>${nameOf(now)}</h4><p>${words[now.id]?.[1] ?? now.id}.</p><p>${level[2]}</p>${now.acts.length ? `<p class="micro">Kept for people</p><ul class="people">${now.acts.map((a) => a.split("|")).map(([act, role]) => `<li><b>${html(act!)}</b><span>${html(role!)}</span></li>`).join("")}</ul>` : ""}</div></div></div>`;
  },
};
export default fig;
