/** The section with the cutaway machines, as it is before any script runs: every word and every reading's place. */
import { exhibits } from "./exhibits";
import { html } from "./format";
import { icon, title } from "./parts";
import { proof } from "./proof";
import { benchStills, still } from "./stills";

const suite = "https://github.com/Dicklesworthstone/frankensim";

export function bench(): string {
  const tab = (e: (typeof exhibits)[number], i: number) =>
    `<button type="button" role="tab" id="tab-${e.id}" data-machine="${e.id}" aria-controls="bench-${e.id}" aria-selected="${!i}" tabindex="${i ? -1 : 0}"><small>${e.tag}</small><span>${e.name}</span></button>`;
  const panel = (e: (typeof exhibits)[number], i: number) =>
    `<div class="bench-panel" role="tabpanel" id="bench-${e.id}" aria-labelledby="tab-${e.id}"${i ? " hidden" : ""}><div class="bench-copy"><h3>${e.heading}</h3><p>${e.says}</p><p class="solved">${icon("bolt")}<span>${e.solved}.</span></p></div><div class="bench-hands"><dl class="bench-reads">${e.reads
      .map(([label, unit]) => `<div><dt>${label}</dt><dd><b data-read>–</b>${unit ? `<small>${unit}</small>` : ""}</dd></div>`)
      .join("")}</dl><label class="ctl"><span class="ctl-top">${e.load.label}</span><input type="range" data-load min="5" max="100" step="1" value="${Math.round(e.load.at * 100)}" style="--at:${((e.load.at - 0.05) / 0.0095).toFixed(1)}%" aria-label="${html(e.load.label)}, percent"><span class="ends"><span>${e.load.low}</span><span>${e.load.high}</span></span></label><div class="bench-views" role="group" aria-label="Views of the ${e.name.toLowerCase()}">${e.views
      .map((v, n) => `<button type="button" class="chip" data-view="${n}" aria-pressed="${!n}">${v.name}</button>`)
      .join("")}<span class="pace">${e.pace}</span></div></div></div>`;
  const tags = exhibits.flatMap((e, i) => e.parts.map(([name, at]) => `<span data-of="${e.id}" data-at="${JSON.stringify(at)}"${i ? " hidden" : ""}><i></i><b>${name}</b></span>`)).join("");
  return `<section class="bench" id="machines"><div class="wrap">
  <header class="why-head"><h2>${title("Machines that / *run on physics.*")}</h2><p class="lede">Five machines from the plant above, cut open. A crank drives pistons, teeth push teeth, and each blade bites the air it meets. <a href="${suite}">FrankenSim</a> solves them in this page while you watch, so load one up and see it work harder. Beside them stand a crude oil tower, an exchanger that clogs, a catalytic cracker, a gas plant, the four reactors of a gasoline unit, a furnace that makes hydrogen and the steam turbine, as FORL solved them.</p></header>
  <div class="bench-box"><div class="bench-tabs" role="tablist" aria-label="Machines">${exhibits.map(tab).join("")}</div>
  <div class="bench-stage waiting">${still(benchStills, "bench-still", 'loading="lazy" decoding="async"')}<canvas tabindex="0" role="application" aria-label="A machine cut open, in 3D. The arrow keys turn it; plus and minus move closer and further."></canvas><div class="bench-tags" aria-hidden="true">${tags}</div>
  <svg class="loop" viewBox="0 0 190 132" aria-hidden="true"><text x="30" y="8">Gas in one cylinder end</text><path class="grid" d="M30 95H176M30 23H176M30 104V16"/><text class="n" x="25" y="98">20</text><text class="n" x="25" y="26">60</text><text class="n" x="25" y="62">bar</text><text class="v" x="176" y="118">volume</text><path class="line" d=""/><circle r="3.6" cx="-9" cy="-9"/></svg>
  <div class="bench-zoom"><button type="button" class="chip round" data-zoom="in" aria-label="Closer">+</button><button type="button" class="chip round" data-zoom="out" aria-label="Further">−</button></div><p class="bench-hint" aria-hidden="true">${icon("hand")}Drag to turn it</p></div>
  ${exhibits.map(panel).join("")}</div>
  ${proof()}
</div></section>`;
}
