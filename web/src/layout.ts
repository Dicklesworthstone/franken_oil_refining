import { html } from "./format";
import { icon } from "./parts";

export const origin = "https://franken-refining.com";
export const repo = "https://github.com/Dicklesworthstone/franken_oil_refining";
export const plan = `${repo}/blob/main/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`;
export const name = "FrankenOilRefining";

/** The mark: a drop with a column's trays in it. */
export const mark = `<svg class="mark" viewBox="0 0 32 32" aria-hidden="true"><path class="drop" d="M16 2.500c4.900 6.300 9.500 11.300 9.500 17a9.500 9.500 0 0 1-19 0c0-5.700 4.600-10.700 9.500-17z"/><path class="trays" d="M10.500 17.500h11M9.900 21.500h12.200"/></svg>`;
export const film = `<svg class="defs" width="0" height="0" aria-hidden="true"><linearGradient id="film" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ffd98a"/><stop offset=".4" stop-color="#ff8fb3"/><stop offset=".72" stop-color="#b18cff"/><stop offset="1" stop-color="#5ce1d6"/></linearGradient></svg>`;

export interface Chapter {
  id: string;
  name: string;
  /** Its colour, from one end of the oil film to the other. */
  hue: string;
  /** What its share link says. */
  title: string;
  description: string;
}
export const chapters: Chapter[] = [
  { id: "crude", name: "Crude", hue: "#ffc94d", title: "Distill a real barrel of crude in your browser", description: "Eight crudes from the US emergency reserve, cut where you choose. Watch the gallons, the sulfur and every atom land in a product." },
  { id: "decide", name: "Decide", hue: "#ff9466", title: "Beat the planner, if you can", description: "Pick the crude for a 100,000-barrel refinery at real prices. Then see the best plan there is, with a proof that nothing beats it." },
  { id: "plant", name: "Plant", hue: "#ff6d96", title: "Follow every atom through eleven units", description: "Oil goes in with a billion nanomoles of sulfur. Change the hydrogen, steam or air and see where each one ends up, solved live in your browser." },
  { id: "limits", name: "Limits", hue: "#e57bdf", title: "A simulator that says no, and says why", description: "One joule short is short. FORL stops a plan that can\u2019t run, names the limit it broke, and says how to fix it." },
  { id: "agents", name: "Agents", hue: "#b08bff", title: "Put an AI agent on shift at a refinery", description: "Follow an agent through a morning at the plant: real prices, a compressor trip, a new plan in milliseconds and a record nobody can argue with." },
  { id: "forecasts", name: "Forecasts", hue: "#7aa8ff", title: "Forecasts on the record, before the answer", description: "Refinery use, fuel stocks and renewable fuel credits across the US and Canada, forecast and timestamped before the numbers came out." },
  { id: "engine", name: "Engine", hue: "#47dcc6", title: "Pure Rust, all the way down", description: "One memory-safe codebase from the crude assay to the agent\u2019s shift. Run its programs in the page, then on your own machine." },
];

export interface Share {
  og: string;
  wide: string;
  alt: string;
}
export interface Shell {
  title: string;
  description: string;
  path: string;
  body: string;
  head: string;
  share?: Share;
  /** Data the figures read without a request, by id. */
  data?: Record<string, unknown>;
}

const nav = chapters.map((c) => `<a href="/#${c.id}" data-spy="${c.id}" style="--c:${c.hue}"><i></i>${c.name}</a>`).join("");
const brand = `<a href="/" class="brand" aria-label="${name}, home">${mark}<span>Franken<b>OilRefining</b></span></a>`;

export function shell(o: Shell) {
  const missing = o.path === "/404/";
  const image = o.share
    ? `<meta property="og:image" content="${origin}${o.share.og}"><meta property="og:image:type" content="image/jpeg"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="630"><meta property="og:image:alt" content="${html(o.share.alt)}"><meta name="twitter:card" content="summary_large_image"><meta name="twitter:title" content="${html(o.title)}"><meta name="twitter:description" content="${html(o.description)}"><meta name="twitter:image" content="${origin}${o.share.wide}"><meta name="twitter:image:alt" content="${html(o.share.alt)}">`
    : "";
  const data = Object.entries(o.data ?? {})
    .map(([id, v]) => `<script type="application/json" id="data-${id}">${JSON.stringify(v).replaceAll("<", "\\u003c")}</script>`)
    .join("");
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"><meta name="theme-color" content="#07060b"><meta name="color-scheme" content="dark"><title>${html(o.title)}</title><meta name="description" content="${html(o.description)}">${
    missing ? '<meta name="robots" content="noindex">' : `<link rel="canonical" href="${origin}/">`
  }<meta property="og:type" content="website"><meta property="og:site_name" content="${name}"><meta property="og:title" content="${html(o.title)}"><meta property="og:description" content="${html(o.description)}"><meta property="og:url" content="${origin}${missing ? "/" : o.path}">${image}<link rel="icon" href="/icon.svg" type="image/svg+xml"><link rel="apple-touch-icon" href="/apple-touch-icon.png">${["inter-latin", "fraunces-italic", "mono-latin"].map((f) => `<link rel="preload" href="/fonts/${f}.woff2" as="font" type="font/woff2" crossorigin>`).join("")}${o.head}</head>
<body>${film}<a class="skip" href="#main">Skip to content</a><header class="top"><div class="bar">${brand}<nav class="chapters" aria-label="Chapters">${nav}</nav><div class="tools"><a class="btn go sm" href="${repo}">${icon("star")}GitHub</a><details class="menu"><summary aria-label="Menu">${icon("menu")}</summary><nav aria-label="Menu">${nav}<a class="btn go" href="${repo}">${icon("star")}Star on GitHub</a></nav></details></div></div><span class="progress" aria-hidden="true"><i></i></span></header>
<main id="main">${o.body}</main>
<footer class="end"><div class="wrap end-top"><div class="end-brand">${brand}<p>The whole refinery in one open-source program: exact, provable, and built for AI agents to run.</p></div><nav class="end-cols" aria-label="Footer"><div><h2 class="micro">Chapters</h2><ul>${chapters.map((c) => `<li><a href="/#${c.id}">${c.name}</a></li>`).join("")}</ul></div><div><h2 class="micro">Project</h2><ul><li><a href="${repo}">GitHub</a></li><li><a href="${plan}">The plan</a></li><li><a href="${repo}#readme">README</a></li><li><a href="${repo}/blob/main/LICENSE">License</a></li></ul></div><div><h2 class="micro">Its siblings</h2><ul><li><a href="https://frankensim.org">FrankenSim</a></li><li><a href="https://frankenaccounting.com">FrankenAccounting</a></li><li><a href="https://frankenmining.com">FrankenMining</a></li><li><a href="https://frankenrobotics.com">FrankenRobotics</a></li></ul></div></nav></div><p class="wrap end-base">Crude assays: US Department of Energy, Strategic Petroleum Reserve. Prices: US Energy Information Administration, to December 15, 2026. The sample refinery runs 100,000 barrels a day. MIT license with a rider.</p></footer>${data}</body></html>`;
}
