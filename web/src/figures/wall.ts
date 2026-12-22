/** Every refusal in the registry, one tile each, grouped by what it protects. */
import type { Refusal } from "../data";
import type { Figure } from "../figure";
import { html } from "../format";
import { read } from "../store";

/** The registry's classes, in the order the page walks them, and what each one guards. */
export const groups: [id: string, name: string, guards: string][] = [
  ["Law", "Physics", "mass, energy and equipment limits"],
  ["Evidence", "Evidence", "what a number is allowed to rest on"],
  ["Safety", "Safety", "acts that need care, or a person"],
  ["Authority", "Authority", "who may do what"],
  ["Commercial", "Commerce", "contracts, credit and fuel rules"],
  ["StudyLaw", "Fair play", "the rules of the gym"],
  ["Rights", "Data rights", "licenses on the sources"],
  ["Verification", "Proof", "whether a claim was really tested"],
  ["Integrity", "Records", "digests and stale versions"],
  ["Inputs", "Inputs", "files and identifiers"],
  ["Substrate", "Software", "numerics, solvers and storage"],
];
const words = (key: string) => {
  const s = key.replaceAll("_", " ");
  return s[0]!.toUpperCase() + s.slice(1);
};
const hit = (r: Refusal, q: string) => `${r.code} ${r.key.replaceAll("_", " ")} ${r.fix}`.toLowerCase().includes(q);

type S = { code: number; q: string };
const fig: Figure<S, Refusal[]> = {
  start: { code: 111, q: "" },
  load: async () => read<Refusal[]>("refusals"),
  controls: () => `<label class="ctl find"><span class="ctl-top"><span>Search the refusals</span></span><input type="search" data-k="q" placeholder="hydrogen, contract, solver, 204…" autocomplete="off" spellcheck="false"></label>`,
  say(s, all) {
    const q = s.q.trim().toLowerCase();
    if (!q) return `<em class="g">${all.length}</em> reasons to say no, each with a number and a way forward.`;
    const n = all.filter((r) => hit(r, q)).length;
    return n ? `<em class="g">${n}</em> of ${all.length} ${n === 1 ? "mentions" : "mention"} “${html(s.q.trim())}”.` : `None of the ${all.length} mentions “${html(s.q.trim())}”.`;
  },
  view(s, all) {
    const q = s.q.trim().toLowerCase();
    const now = all.find((r) => r.code === s.code) ?? all[0]!;
    const guard = groups.find(([id]) => id === now.group)!;
    const district = ([id, name, guards]: (typeof groups)[number]) => {
      const mine = all.filter((r) => r.group === id);
      return `<li class="district${id === now.group ? " on" : ""}" style="--n:${mine.length}"><h4>${name}<span>${mine.length}</span></h4><p>${guards}</p><div class="tiles">${mine
        .map((r) => `<button type="button" class="${[r.code === now.code ? "on" : "", q && !hit(r, q) ? "off" : ""].filter(Boolean).join(" ")}" data-set='{"code":${r.code}}' data-peek aria-pressed="${r.code === now.code}" aria-label="${r.code}, ${words(r.key)}">${r.code}</button>`)
        .join("")}</div></li>`;
    };
    return `<p class="pick" aria-hidden="true"><b>${now.code}</b> ${words(now.key)}. <span>${html(now.fix)}.</span></p><div class="split wall-split"><ul class="wall">${groups.map(district).join("")}</ul><div class="side"><div class="ticket no"><p class="micro">${guard[1]}</p><p class="code"><b>${now.code}</b></p><h4>${words(now.key)}</h4><dl><div><dt>How to fix it</dt><dd>${html(now.fix)}.</dd></div><div><dt>What it protects</dt><dd>${guard[2][0]!.toUpperCase() + guard[2].slice(1)}.</dd></div></dl></div></div></div>`;
  },
};
export default fig;
