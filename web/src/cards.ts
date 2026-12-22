/**
 * The share cards: one for the home page and one for each chapter's own address. Each is drawn here as HTML and SVG
 * from the data the page itself reads, and photographed by share.ts in Chrome at twice the size, then halved into
 * media/share/<id>.jpg (1200 × 630, Open Graph) and <id>-wide.jpg (1200 × 600, X). `print` is a fingerprint of the
 * drawing: the build compares it with the one in media/share/drawn.json and says so when a photograph is out of date.
 */
import * as data from "./data";
import type { Question } from "./data";
import { domains } from "./domains";
import { gallons, standard, streams, type Crude } from "./figures/barrel";
import { ledger } from "./figures/fates";
import { bump, day } from "./figures/forecast";
import { normal } from "./figures/plant";
import { money, unitName, type Plan } from "./figures/refinery";
import { need } from "./figures/refuse";
import { drawing } from "./figures/river";
import { year, type Day } from "./figures/season";
import { turn } from "./figures/session";
import { group, html, percent } from "./format";
import { chapters, film, mark } from "./layout";
import { icon, title } from "./parts";
import { keep } from "./store";

export interface Card {
  id: string;
  /** What the picture shows, for anyone who can't see it. */
  alt: string;
  body: string;
  print: string;
}

/* ---------- Drawings ---------- */
/** One barrel standing up, its layers as deep as their share of the 42 gallons. */
function cask(products: any[], crude: Crude) {
  const [w, h, ry, x, y0] = [280, 408, 34, 20, 42];
  const total = products.reduce((n, p) => n + p.microbarrels, 0);
  let y = y0;
  const layers = products.map((p, i) => {
    const tall = (p.microbarrels / total) * h;
    const at = y;
    y += tall;
    return { id: streams[i]![0], name: streams[i]![1], says: gallons(p).toFixed(1), y: at, tall };
  });
  const arc = (yy: number, sweep: 0 | 1) => `A${w / 2} ${ry} 0 0 ${sweep}`;
  const body = layers
    .map((l) => `<path class="p-${l.id}" d="M${x} ${l.y.toFixed(1)}V${(l.y + l.tall).toFixed(1)}${arc(0, 0)} ${x + w} ${(l.y + l.tall).toFixed(1)}V${l.y.toFixed(1)}${arc(0, 1)} ${x} ${l.y.toFixed(1)}Z"/>`)
    .reverse()
    .join("");
  const seams = layers.slice(1).map((l) => `<path class="seam" d="M${x} ${l.y.toFixed(1)}${arc(0, 0)} ${x + w} ${l.y.toFixed(1)}"/>`).join("");
  // Labels keep a line's distance from each other even where a layer is thin.
  let floor = -Infinity;
  const names = layers
    .map((l) => {
      const mid = l.y + l.tall / 2 + 14;
      const ly = Math.max(mid, floor + 45);
      floor = ly;
      return `<path class="lead" d="M${x + w + 6} ${mid.toFixed(1)}h14L${x + w + 40} ${ly.toFixed(1)}h16"/><circle class="p-${l.id}" cx="${x + w + 62}" cy="${ly.toFixed(1)}" r="8"/><text x="${x + w + 82}" y="${(ly + 9).toFixed(1)}">${l.name}<tspan dx="12">${l.says} gal</tspan></text>`;
    })
    .join("");
  return `<svg class="sc-cask" viewBox="0 0 620 510"><defs><linearGradient id="shade" x1="0" x2="1"><stop offset="0" stop-color="#000" stop-opacity=".62"/><stop offset=".2" stop-color="#000" stop-opacity=".12"/><stop offset=".36" stop-color="#fff" stop-opacity=".3"/><stop offset=".5" stop-color="#fff" stop-opacity=".04"/><stop offset="1" stop-color="#000" stop-opacity=".68"/></linearGradient></defs>${body}${seams}<path fill="url(#shade)" d="M${x} ${y0}V${y0 + h}${arc(0, 0)} ${x + w} ${y0 + h}V${y0}${arc(0, 1)} ${x} ${y0}Z"/><ellipse class="mouth" cx="${x + w / 2}" cy="${y0}" rx="${w / 2}" ry="${ry}"/><path class="rib" d="M${x} ${y0 + h * 0.33}${arc(0, 0)} ${x + w} ${y0 + h * 0.33}M${x} ${y0 + h * 0.67}${arc(0, 0)} ${x + w} ${y0 + h * 0.67}M${x} ${y0 + h}${arc(0, 0)} ${x + w} ${y0 + h}"/>${names}<text class="whose" x="${x + w / 2}" y="506" text-anchor="middle">${crude.site} ${crude.kind}</text></svg>`;
}

/** What the best plan earned on every trading day of the year, coloured by the crude it ran. */
function skyline(days: Day[]) {
  const [w, h] = [1200, 330];
  const top = Math.max(...days.map((d) => Number(d.dollars))) * 1.04;
  const step = w / days.length;
  const mixes = [...new Set(days.map((d) => Math.round((Number(d.sour) / Number(d.crude)) * 100)))].sort((a, b) => a - b);
  const bars = days
    .map((d, i) => {
      const tall = (Number(d.dollars) / top) * h;
      const sour = Math.round((Number(d.sour) / Number(d.crude)) * 100);
      return `<rect class="m${mixes.indexOf(sour)}" x="${(i * step + 0.7).toFixed(1)}" y="${(h - tall).toFixed(1)}" width="${(step - 1.4).toFixed(1)}" height="${tall.toFixed(1)}" rx="1.500"/>`;
    })
    .join("");
  const peak = days.reduce((a, b, i) => (Number(b.dollars) > Number(days[a]!.dollars) ? i : a), 0);
  return { svg: `<svg class="sc-sky" viewBox="0 0 ${w} ${h}">${bars}</svg>`, peak: days[peak]!, at: ((peak + 0.5) / days.length) * w };
}

/** All the forecasts as ridges over their baselines, on one axis. */
function ridges(all: Question[]) {
  const [w, gap, rise, span] = [560, 31.5, 74, 30];
  const xs = Array.from({ length: 141 }, (_, i) => -span + (i / 140) * 2 * span);
  const px = (p: number) => ((p + span) / (2 * span)) * w;
  const rows = all.map((x) => {
    const middle = x.baseline.values[9]!;
    const shape = (v: number[]) => bump(v.map((n) => (n / middle - 1) * 100), xs, 0.9);
    return { x, ours: shape(x.forecast), base: shape(x.baseline.values) };
  });
  const top = Math.max(...rows.flatMap((r) => [...r.ours, ...r.base]));
  const line = (v: number[], y: number) => xs.map((p, i) => `${px(p).toFixed(1)} ${(y - (v[i]! / top) * rise).toFixed(1)}`).join("L");
  const drawn = rows
    .map(({ x, ours, base }, i) => {
      const y = rise + i * gap;
      const kind = x.name.replace("refinery ", "").replace(" stocks", "");
      return `<g><path class="b" d="M0 ${y}L${line(base, y)}L${w} ${y}Z"/><path class="o" d="M0 ${y}L${line(ours, y)}L${w} ${y}Z"/><path class="ol" d="M${line(ours, y)}"/><text x="-14" y="${y - 2}" text-anchor="end">${html(x.region)} <tspan>${html(kind)}</tspan></text></g>`;
    })
    .join("");
  const bottom = rise + (rows.length - 1) * gap;
  return `<svg class="sc-ridges" viewBox="-200 0 ${w + 200} ${bottom + 34}"><defs><linearGradient id="ridge" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stop-color="#c4daff"/><stop offset=".5" stop-color="#5d8df0"/><stop offset="1" stop-color="#1b2a52"/></linearGradient></defs>${drawn}<path class="mid" d="M${w / 2} 0V${bottom}"/><text class="ax" x="0" y="${bottom + 28}">${span}% lower</text><text class="ax" x="${w / 2}" y="${bottom + 28}" text-anchor="middle">baseline’s middle</text><text class="ax" x="${w}" y="${bottom + 28}" text-anchor="end">${span}% higher</text></svg>`;
}

/** The library as a small city: one tower for each subject, as tall as the tests that hold it up. */
function city() {
  const all = domains.map((d) => ({ ...d, ...data.measured(d) }));
  const most = Math.max(...all.map((d) => d.tests));
  const [cols, cell, m] = [4, 120, 13];
  type P3 = [x: number, y: number, z: number];
  const iso = ([x, y, z]: P3): [number, number] => [(x - y) * 0.866, (x + y) * 0.5 - z];
  const face = (cls: string, ...ps: P3[]) => `<path class="${cls}" d="M${ps.map((p) => iso(p).map((n) => n.toFixed(1)).join(" ")).join("L")}Z"/>`;
  // The tallest towers stand at the back, so nothing hides behind them.
  const spots = all.map((_, i) => ({ x: i % cols, y: Math.floor(i / cols) })).sort((a, b) => a.x + a.y - b.x - b.y || a.x - b.x);
  const placed = [...all].sort((a, b) => b.tests - a.tests).map((d, i) => ({ d, ...spots[i]! })).sort((a, b) => a.x + a.y - b.x - b.y);
  const towers = placed
    .map(({ d, x, y }) => {
      const [x0, y0, x1, y1, z] = [x * cell + m, y * cell + m, (x + 1) * cell - m, (y + 1) * cell - m, 16 + (d.tests / most) * 235];
      const [cx, cy] = iso([(x0 + x1) / 2, (y0 + y1) / 2, z]);
      const rings = Array.from({ length: Math.floor(z / 20) }, (_, k) => `<path class="ring" d="M${[[x0, y1, z - (k + 1) * 20], [x1, y1, z - (k + 1) * 20], [x1, y0, z - (k + 1) * 20]].map((p) => iso(p as P3).map((n) => n.toFixed(1)).join(" ")).join("L")}"/>`).join("");
      return `<g style="--h:${d.hue}">${face("left", [x0, y1, 0], [x1, y1, 0], [x1, y1, z], [x0, y1, z])}${face("right", [x1, y0, 0], [x1, y1, 0], [x1, y1, z], [x1, y0, z])}${rings}${face("lid", [x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z])}<text x="${cx.toFixed(1)}" y="${(cy + 8).toFixed(1)}" text-anchor="middle">${d.tests}</text></g>`;
    })
    .join("");
  const [W, D] = [cols * cell, Math.ceil(all.length / cols) * cell];
  const [left, right, low] = [iso([0, D, 0])[0], iso([W, 0, 0])[0], iso([W, D, 0])[1]];
  return `<svg class="sc-city" viewBox="${(left - 12).toFixed(0)} -262 ${(right - left + 24).toFixed(0)} ${(low + 274).toFixed(0)}">${face("slab", [-8, -8, 0], [W + 8, -8, 0], [W + 8, D + 8, 0], [-8, D + 8, 0])}${towers}</svg>`;
}

/* ---------- The set ---------- */
export async function cards(): Promise<Card[]> {
  const crudes = await data.crudes();
  keep("crudes", crudes);
  keep("close", data.close);
  const r = await data.ask("sulfur", normal);
  const { charged, out, gap } = ledger(r);
  if (gap !== 0n) throw Error("The plant card says nothing is missing, and something is");
  const part = (n: bigint) => percent(n, charged);
  const [refusals, asked] = [data.refusals.length, data.questions.length];
  const short = data.refusals.find((x) => x.code === 111)!;
  const on = day(data.questions[0]!.recorded);
  const sour = crudes.find((c) => c.id === "bh-sour")!;
  const barrel = await data.ask("barrel", { crude: sour.id, ...standard });
  const days = (await year(data.ask, data.close.last + 1)).days;
  if (!days.every((d) => d.proved)) throw Error("The decision card says every plan is proved, and one isn't");
  const sky = skyline(days);
  const [first, trip, again] = [await turn(1, data.ask), await turn(3, data.ask), await turn(4, data.ask)];
  const [best, after] = [first.reply.best as Plan, again.reply.best as Plan];

  const top = (path = "") => `<header class="sc-top"><span class="brand">${mark}<span>Franken<b>OilRefining</b></span></span><span class="sc-url">franken-refining.com${path && `<b>/${path}</b>`}</span></header>`;
  const count = (value: string, name: string, note: string) => `<div class="sc-num"><b>${value}</b><p><strong>${name}</strong>${note}</p></div>`;
  const chapter = (id: string, o: { eye: string; head: string; sub?: string; num?: string; art: string; alt: string }) => {
    const i = chapters.findIndex((c) => c.id === id);
    const sub = o.sub ? `<p class="sc-sub">${o.sub}</p>` : "";
    return {
      id,
      alt: o.alt,
      body: `<div class="sc sc-${id}" style="--c:${chapters[i]!.hue}">${film}${o.art}${top(id)}<div class="sc-copy"><p class="sc-eye"><b>0${i + 1}</b>${o.eye}</p><h1>${title(o.head)}</h1>${sub}</div>${o.num ?? ""}<i class="sc-bar"></i></div>`,
    };
  };
  const facts: [id: string, value: string, says: string][] = [
    ["crude", String(crudes.length), "real crudes to distill"],
    ["decide", money(best.dollars), "a day, proven best"],
    ["plant", "0 nmol", "of sulfur goes missing"],
    ["limits", String(refusals), "ways to say no"],
    ["engine", group(data.source.tests), "tests in the source"],
  ];
  const mix = (p: Plan) => p.crudes.filter((c) => Number(c.barrels)).map((c) => `<i class="${c.id.split("-")[1]}" style="flex-grow:${c.barrels}">${Math.round((Number(c.barrels) / 1000))}% ${c.id.split("-")[1]}</i>`).join("");
  const stopped = (trip.reply.yours as Plan).blocked_by!.map((n) => unitName[n] ?? n).join(" and ");

  const set = [
    {
      id: "home",
      alt: `A refinery sulfur plant at first light on New Year’s Day, its lamps lit and steam rising from the cooling tower. The words read: The whole refinery, down to the last atom. Five numbers below: ${facts.map(([, v, says]) => `${v} ${says}`).join("; ")}.`,
      body: `<div class="sc sc-home">${film}<div class="sc-photo"></div>${top()}<div class="sc-copy"><h1>${title("The whole refinery, / down to / *the last atom.*")}</h1><p class="sc-sub">Real crude, proven plans and AI agents on shift. Run it in your browser.</p></div><ul class="sc-facts">${facts.map(([id, v, says]) => `<li style="--c:${chapters.find((c) => c.id === id)!.hue}"><b>${v}</b><span>${says}</span></li>`).join("")}</ul><i class="sc-bar"></i></div>`,
    },
    chapter("crude", {
      eye: "Real crude oil",
      head: "What’s inside / *42 gallons?*",
      sub: "Pick a crude from the US emergency reserve / and distill it in your browser.".replace(" / ", "<br>"),
      num: count("7", "Elements counted", "in every slice of the barrel"),
      art: cask(barrel.products, sour),
      alt: `A barrel of ${sour.site} ${sour.kind} crude drawn as colored layers: ${barrel.products.map((p: any, i: number) => `${gallons(p).toFixed(1)} gallons of ${streams[i]![1].toLowerCase()}`).join(", ")}. The words read: What’s inside 42 gallons?`,
    }),
    chapter("decide", {
      eye: "Real prices, exact plans",
      head: "Beat the planner, / *if you can.*",
      num: count(String(days.length), "Trading days", "each with a proven best plan"),
      art: `${sky.svg}<p class="sc-peak" style="left:${sky.at.toFixed(0)}px"><b>${money(sky.peak.dollars)}</b>best day of the year</p><p class="sc-key2"><span><i class="lo"></i>more sweet crude</span><span><i class="hi"></i>more sour</span></p>`,
      alt: `${days.length} bars, one for each trading day of a year, show what the best plan for a sample refinery earned at that day’s real prices, up to ${money(sky.peak.dollars)}. Each plan is proven best. The words read: Beat the planner, if you can.`,
    }),
    chapter("plant", {
      eye: "The plant",
      head: "Follow every atom / *through eleven units.*",
      sub: `${group(charged)} nanomoles of sulfur go in. All of them are accounted for.`,
      art: `<div class="sc-river">${drawing(r, false, 282)}</div>`,
      alt: `A ribbon of sulfur runs through a refinery plant and sheds a branch at each unit: ${part(out.oil)} stays in the oil, ${part(out.gas)} is lost in the gas, ${part(out.water)} stays in the water, ${part(out.stack)} goes up the stack, and ${part(out.sulfur)} is recovered.`,
    }),
    chapter("limits", {
      eye: "Limits",
      head: "A simulator / that says no, / *and says why.*",
      num: count(String(refusals), "Ways to say no", "each with a number and a fix"),
      art: `<div class="sc-wall"><div>${data.refusals.map((x) => `<i class="live${x === short ? " on" : ""}">${x.code}</i>`).join("")}</div></div><div class="sc-ticket"><b>${short.code}</b><p><strong>Offsite capacity exceeded</strong>The heater is 1 joule short of ${group(need.naphtha!)}.</p><p class="fix"><span>Fix</span>${html(short.fix)}.</p></div>`,
      alt: `A wall of ${refusals} numbered tiles, one for each reason the simulator can refuse. Tile ${short.code} is lit: offsite capacity exceeded, because the heater is 1 joule short of ${group(need.naphtha!)}.`,
    }),
    chapter("agents", {
      eye: "AI agents",
      head: "Put an agent / *on shift.*",
      sub: "Real prices, late gauges, hard limits.<br>Every move on the record.",
      art: `<ol class="sc-talk"><li class="ok"><p><span>1</span>What should we run today?</p><div>${icon("check")}<b>${money(best.dollars)}</b><small>a day, proven best</small></div><div class="mixes">${mix(best)}</div></li><li class="no"><p><span>2</span>A compressor tripped. Keep going?</p><div>${icon("stop")}<b>No.</b><small>${stopped} can’t keep up</small></div></li><li class="ok"><p><span>3</span>Then what can we run?</p><div>${icon("check")}<b>${money(after.dollars)}</b><small>a day, proven best</small></div><div class="mixes">${mix(after)}</div></li></ol>`,
      alt: `An AI agent’s morning at a refinery. It asks for the best plan and gets ${money(best.dollars)} a day. A compressor trips, and the simulator refuses the old plan because ${stopped.toLowerCase()} can’t keep up. The agent replans and gets ${money(after.dollars)} a day, proven best. The words read: Put an agent on shift.`,
    }),
    chapter("forecasts", {
      eye: "Forecasts",
      head: "On the record / *before the / answer.*",
      num: count(String(asked), "Forecasts", `filed ${on.replace("November", "Nov")}`),
      art: ridges(data.questions),
      alt: `${asked} forecast curves for refinery use and fuel stocks in the US and Canada, each drawn over the simple baseline it has to beat. All were registered on ${on}, before the answers were published.`,
    }),
    chapter("engine", {
      eye: "The engine",
      head: "Pure Rust, / *all the / way down.*",
      num: count(group(data.source.tests), "Tests", `in ${group(Math.floor(data.source.lines / 1000))}k lines of Rust`),
      art: city(),
      alt: `The codebase drawn as a city of ${domains.length} towers, one for each subject it covers, from crude and distillation to plans, agents and records. Each tower is as tall as its number of tests. ${group(data.source.tests)} tests in all.`,
    }),
  ];
  return set.map((c) => ({ ...c, print: Bun.hash(c.body).toString(36) }));
}
