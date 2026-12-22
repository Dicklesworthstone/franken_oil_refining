/** Jobs FORL does, each beside how it is usually done, with the place on the page to try it. */
import type { Figure } from "../figure";
import { icon } from "../parts";
import { read } from "../store";

export interface Job {
  name: string;
  today: string;
  ours: string;
  /** A number the engine gave when the page was built. */
  value: string;
  says: string;
  to: string;
  hue: string;
}
type S = { job: number };
const fig: Figure<S, Job[]> = {
  start: { job: 0 },
  load: async () => read<Job[]>("jobs"),
  view(s, jobs) {
    const now = jobs[s.job]!;
    const step = (to: number, label: string, side: "left" | "right") => `<button type="button" class="chip round" data-set='{"job":${(to + jobs.length) % jobs.length}}' aria-label="${label}">${icon(side)}</button>`;
    return `<div class="jobs"><ol class="turns">${jobs
      .map((j, i) => `<li style="--c:${j.hue}"><button type="button" data-set='{"job":${i}}' aria-pressed="${i === s.job}" class="${i === s.job ? "on" : ""}"><b>${String(i + 1).padStart(2, "0")}</b><span>${j.name}</span></button></li>`)
      .join("")}</ol><div class="job" style="--c:${now.hue}"><h3>${now.name}</h3><div class="before"><p class="micro">The usual way</p><p>${now.today}</p></div><div class="after"><p class="micro">With FORL</p><p>${now.ours}</p><p class="gain"><b>${now.value}</b><span>${now.says}</span></p></div><div class="job-foot"><a class="btn go sm" href="#${now.to}">Try it on this page${icon("down")}</a><p>${step(s.job - 1, "Previous job", "left")}<span>${s.job + 1} of ${jobs.length}</span>${step(s.job + 1, "Next job", "right")}</p></div></div></div>`;
  },
};
export default fig;
