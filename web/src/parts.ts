import { html, readings } from "./format";

const icons: Record<string, string> = {
  right: '<path d="M5 12h14M13 6l6 6-6 6"/>',
  left: '<path d="M19 12H5M11 6l-6 6 6 6"/>',
  up: '<path d="M12 19V5M6 11l6-6 6 6"/>',
  down: '<path d="M12 5v14M6 13l6 6 6-6"/>',
  out: '<path d="M7 17 17 7M8 7h9v9"/>',
  menu: '<path d="M4 8h16M4 16h16"/>',
  check: '<path d="m5 12.500 4.500 4.500L19 7.500"/>',
  stop: '<path d="M8 3h8l5 5v8l-5 5H8l-5-5V8zM8.500 12h7"/>',
  clock: '<circle cx="12" cy="12" r="8.500"/><path d="M12 7v5l3.200 2"/>',
  copy: '<rect x="9" y="9" width="11" height="11" rx="2.400"/><path d="M15 9V6.400A2.400 2.400 0 0 0 12.600 4H6.400A2.400 2.400 0 0 0 4 6.400v6.200A2.400 2.400 0 0 0 6.400 15H9"/>',
  star: '<path d="m12 3.500 2.600 5.300 5.900.900-4.200 4.100 1 5.800-5.300-2.800-5.300 2.800 1-5.800-4.200-4.100 5.900-.900z"/>',
  scale: '<path d="M12 4v16M7 20h10M4.500 7h15M4.500 7 2 13.500h5zM19.500 7 17 13.500h5z"/>',
  crew: '<circle cx="8.500" cy="8" r="3.500"/><path d="M2 20a6.500 6.500 0 0 1 13 0M16 4.800a3.500 3.500 0 0 1 0 6.400M18 14.200A6.500 6.500 0 0 1 22 20"/>',
  drop: '<path d="M12 3c3.700 4.700 6.500 7.900 6.500 11.500a6.500 6.500 0 0 1-13 0C5.500 10.900 8.300 7.700 12 3z"/>',
  hand: '<path d="M6 3.500 18.500 10l-5.600 1.700L10.600 17z"/><path d="m13 11.800 5 5"/>',
  bolt: '<path d="M13 3 5 13.500h6L10 21l8-10.500h-6z"/>',
  flask: '<path d="M9.500 3h5M10.500 3v6.200L5 18.600A1.600 1.600 0 0 0 6.400 21h11.200a1.600 1.600 0 0 0 1.400-2.400L13.500 9.200V3M7.600 15h8.800"/>',
  tower: '<path d="M8 21V6a4 4 0 0 1 8 0v15M8 9.500h8M8 13.500h8M8 17.500h8M5 21h14"/>',
  swap: '<path d="M4 8h14M14 4l4 4-4 4M20 16H6M10 12l-4 4 4 4"/>',
  filter: '<path d="M4 5h16l-6.200 7.400V19l-3.600 2v-8.600z"/>',
  wind: '<path d="M3 9h11a2.700 2.700 0 1 0-2.500-3.700M3 13h15.500a2.700 2.700 0 1 1-2.500 3.700M3 17h7"/>',
  tank: '<path d="M4 7c0-1.700 3.600-3 8-3s8 1.300 8 3v10c0 1.700-3.600 3-8 3s-8-1.300-8-3z"/><path d="M4 7c0 1.700 3.600 3 8 3s8-1.300 8-3"/>',
  chart: '<path d="M4 4v16h16M8 15l3.500-4.500 3 2.500L20 7"/>',
  flame: '<path d="M12 3c.600 3.400 5.500 5.400 5.500 10.500a5.500 5.500 0 0 1-11 0c0-2.300 1.200-3.700 2.200-4.700.400 1.400 1.100 2 1.800 2.200C10.200 8.300 10.500 5.500 12 3z"/>',
  seal: '<path d="M12 3 5 6v5.500c0 4.300 2.900 7.500 7 9.500 4.100-2 7-5.200 7-9.500V6z"/><path d="m9 12 2.200 2.200L15.200 10"/>',
  loop: '<path d="M4 12a8 8 0 0 1 13.700-5.600L20 8.700M20 4v4.700h-4.700M20 12a8 8 0 0 1-13.700 5.600L4 15.300M4 20v-4.700h4.700"/>',
  share: '<path d="M12 15V3.500M7.500 8 12 3.500 16.500 8"/><path d="M6 11.500H5a1 1 0 0 0-1 1V20a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-7.500a1 1 0 0 0-1-1h-1"/>',
};
export const icon = (name: string) => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${icons[name]}</svg>`;

/** "Plain words *with one phrase* in the accent colour." A slash starts a new line where there is room. */
export const title = (s: string) => html(s).replace(/\*(.+?)\*/g, '<em class="g">$1</em>').replaceAll(" / ", ' <br class="wide">');

/* ---------- Controls ---------- */
export function range(o: { k: string; label: string; min: number; max: number; step: number; value: number; as: string; hue?: string }) {
  const at = ((o.value - o.min) / (o.max - o.min)) * 100;
  const hue = o.hue ? ` style="--hue:var(--${o.hue})"` : "";
  return `<label class="ctl range"${hue}><span class="ctl-top"><span>${o.label}</span><output data-reads="${o.k}" data-as="${o.as}">${readings[o.as]!(o.value)}</output></span><input type="range" data-k="${o.k}" data-num min="${o.min}" max="${o.max}" step="${o.step}" value="${o.value}" style="--at:${at}%"></label>`;
}

let groups = 0;
export function choose(o: { k: string; label: string; value: string | number; options: [string | number, string, string?][] }) {
  const name = `${o.k}-${groups++}`;
  const num = typeof o.value === "number" ? " data-num" : "";
  return `<fieldset class="ctl choose"><legend>${o.label}</legend><div class="seg">${o.options
    .map(
      ([v, label, small]) =>
        `<label><input type="radio" name="${name}" data-k="${o.k}"${num} value="${v}"${v === o.value ? " checked" : ""}><span>${label}${small ? `<small>${small}</small>` : ""}</span></label>`,
    )
    .join("")}</div></fieldset>`;
}

/** Buttons that set several controls at once. */
export const presets = (label: string, items: [string, Record<string, number | string>][]) =>
  `<div class="presets" role="group" aria-label="${label}">${items
    .map(([name, set]) => `<button type="button" class="chip" data-set='${JSON.stringify(set)}'>${name}</button>`)
    .join("")}</div>`;

type Axis = [k: string, min: number, max: number, step: number];
/** A map to drag on. Both of its axes are also sliders beside it, so nothing here needs a pointer. */
export function pad(o: { x: Axis; y: Axis; at: [number, number]; label: string; under: string; over?: string; xs: [number, string][]; ys: [number, string][]; xName: string; yName: string }) {
  const across = (v: number) => +(((v - o.x[1]) / (o.x[2] - o.x[1])) * 100).toFixed(3);
  const up = (v: number) => +(100 - ((v - o.y[1]) / (o.y[2] - o.y[1])) * 100).toFixed(3);
  const [l, t] = [across(o.at[0]), up(o.at[1])];
  return `<div class="map"><p class="map-y">${o.yName}</p><ol class="ys" aria-hidden="true">${o.ys.map(([v, s]) => `<li style="top:${up(v)}%">${s}</li>`).join("")}</ol><div class="pad" data-pad='${JSON.stringify({ x: o.x, y: o.y })}' role="img" aria-label="${html(o.label)}">${o.under}<i class="hair v" style="left:${l}%"></i><i class="hair h" style="top:${t}%"></i>${o.over ?? ""}<b class="here" style="left:${l}%;top:${t}%"></b></div><ol class="xs" aria-hidden="true">${o.xs.map(([v, s]) => `<li style="left:${across(v)}%">${s}</li>`).join("")}</ol><p class="map-x">${o.xName}</p></div>`;
}

/* ---------- Figures ---------- */
const tags = {
  runs: "Runs in this page",
  recorded: "From the program itself",
  real: "Real public data",
  registry: "Straight from the source",
};
export type Tag = keyof typeof tags;
/** The page rewrites a running figure's tag with how long its last answer took. */
export const tag = (kind: Tag) => `<span class="tag ${kind}"${kind === "runs" ? " data-took" : ""}>${tags[kind]}</span>`;

export interface Panel {
  name: string;
  label: string;
  say: string;
  hint: string;
  controls: string;
  body: string;
  tag: Tag;
  /** Whose readings it starts from, when they are public ones. */
  source?: string;
  note?: string;
  how?: string;
}
/** An instrument: its finding as the headline, how to use it, the controls, the picture, and how it was worked out. */
export const panel = (o: Panel) =>
  `<figure class="fig" id="fig-${o.name}" data-fig="${o.name}" aria-label="${html(o.label)}"><header class="fig-head"><div class="fig-lead"><p class="fig-say" role="status">${o.say}</p><p class="hint">${icon("hand")}<span>${o.hint}</span></p></div><div class="fig-tags">${o.source ? `<span class="tag real">${o.source}</span>` : ""}${tag(o.tag)}</div></header>${
    o.controls ? `<div class="fig-ctl">${o.controls}</div>` : ""
  }<div class="fig-out">${o.body}</div>${
    o.note || o.how
      ? `<footer class="fig-foot">${o.note ? `<p>${o.note}</p>` : ""}${o.how ? `<details class="how"><summary>How it’s worked out</summary><p>${o.how}</p></details>` : ""}</footer>`
      : ""
  }</figure>`;

/** A number with what it counts. */
export const stat = (value: string, label: string, cls = "") => `<div class="stat${cls ? ` ${cls}` : ""}"><b>${value}</b><span>${label}</span></div>`;
