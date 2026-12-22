/** What the twin's numbers are held up against, and where each number that goes into it comes from. Both tables are printed by the physics crate itself. */
import { group, html } from "./format";
import { icon, title } from "./parts";
import { checks, inputs, sources, type Check, type Input } from "./twin";

/** A source's long citation, as a reader would say it. */
const short: [string, string][] = [
  ["Ibrahim", "A running sulfur plant, 2023"],
  ["ASHRAE", "ASHRAE Handbook"],
  ["Janiczek", "US Naval Observatory"],
];
const said = (source: string) => {
  const found = short.find(([start]) => source.startsWith(start));
  if (!found) throw Error(`No short name for the source ${source}`);
  return found[1];
};
/** A number as the page writes it: thousands apart, and tiny or huge ones as powers of ten. */
function figure(value: string): string {
  const n = Number(value);
  if (!Number.isFinite(n)) return html(value);
  if (n && (Math.abs(n) < 1e-3 || Math.abs(n) >= 1e7)) {
    const [digits, power] = n.toExponential().split("e") as [string, string];
    return `${digits.replace("-", "−")} × 10<sup>${String(Number(power)).replace("-", "−")}</sup>`;
  }
  const [whole, rest] = value.replace("-", "").split(".") as [string, string?];
  return (n < 0 ? "−" : "") + (whole.length > 4 ? group(Number(whole)) : whole) + (rest ? `.${rest}` : "");
}

/** Half the width of the scale that shows how far apart two numbers are. */
const WIDE = 0.2;
function row(c: Check): string {
  const apart = Number(c.ours) - Number(c.theirs);
  // A temperature's share depends on where its scale starts, so its gap is given in degrees.
  const gap = c.unit === "°C" ? `${group(Math.abs(apart))} °C ${apart < 0 ? "lower" : "higher"}` : `${c.off < 0 ? "−" : "+"}${(Math.abs(c.off) * 100).toFixed(Math.abs(c.off) < 0.001 ? 2 : 1)}%`;
  const at = Math.max(-1, Math.min(1, c.off / WIDE)) * 50;
  const unit = `<small>${c.unit}</small>`;
  return `<tr><th scope="row">${html(c.what.replaceAll("'", "’"))}</th><td data-label="Computed here"><b>${figure(c.ours)}</b> ${unit}</td><td data-label="${said(c.source)}"><b>${figure(c.theirs)}</b> ${unit}<a href="${html(c.url)}" title="${html(c.source)}">${said(c.source)}${icon("out")}</a></td><td data-label="Apart"><span class="apart"><i style="left:${Math.min(50, 50 + at).toFixed(1)}%;width:${Math.abs(at).toFixed(1)}%"></i></span><b>${gap}</b></td></tr>`;
}

/** An input and its unit. A moment is given as the time in Greenwich. */
const amount = (i: Input) =>
  i.unit.startsWith("s since 1970") ? `${new Date(Number(i.value) * 1000).toISOString().slice(11, 16)} <small>UTC</small>` : `${figure(i.value)} <small>${html(i.unit)}</small>`;

function given(): string {
  return sources
    .map(([source, url, all]) => `<section><h4>${url ? `<a href="${html(url)}">${html(source)}${icon("out")}</a>` : "Chosen for this sample plant"}</h4><dl>${all
      .map((i) => `<div><dt>${html(i.what)}<small>${html(i.at)}</small></dt><dd>${amount(i)}</dd></div>`)
      .join("")}</dl></section>`)
    .join("");
}

export function proof(): string {
  const flame = checks.find((c) => c.what.includes("flame"))!;
  const sourced = inputs.filter((i) => i.url).length;
  const from = sources.filter(([, url]) => url).length;
  const share = Math.round(Number(flame.ours) * 100);
  if (share !== Math.round(Number(flame.theirs) * 100)) throw Error("The twin's flame no longer makes the share of sulfur that the paper's simulation does");
  return `<div class="beside" id="checked"><header class="why-head"><h2>${title("Checked against / *the real thing.*")}</h2><p class="lede">Give the furnace the gases that a working sulfur plant published. The flame turns ${share}% of their sulfur into the element, the same as in the simulation published with them. The cooling tower matches the engineers’ handbook, and the daylight follows the US Naval Observatory’s.</p></header>
  <div class="beside-box"><table><thead><tr><th scope="col">Quantity</th><th scope="col">Computed here</th><th scope="col">Measured or published</th><th scope="col">Apart</th></tr></thead><tbody>${checks.map(row).join("")}</tbody></table>
  <details class="inputs"><summary><span><b>${inputs.length} inputs set its flows, its weather and its light.</b> ${sourced} come from ${from} published sources, and the other ${inputs.length - sourced} are this plant’s own design.</span><span class="more">See every one${icon("down")}</span></summary><div class="given">${given()}</div></details></div></div>`;
}
