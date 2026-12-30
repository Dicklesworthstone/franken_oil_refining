/** The page: a live plant, what the library covers, then seven chapters. Every number in the copy comes from the engine or the repository at build time. */
import { bench } from "./bench";
import * as data from "./data";
import { domains } from "./domains";
import { program } from "./engine";
import type { Figure } from "./figure";
import agent from "./figures/agent";
import agents, { request as crewRequest } from "./figures/crew";
import assay, { parse } from "./figures/assay";
import authority, { levels } from "./figures/authority";
import barrel from "./figures/barrel";
import blend from "./figures/blend";
import cargo, { type Corners } from "./figures/cargo";
import coke, { HOURS } from "./figures/coke";
import { ledger, ways } from "./figures/fates";
import flow from "./figures/flow";
import forecast, { day } from "./figures/forecast";
import hold from "./figures/hold";
import jobs, { type Job } from "./figures/jobs";
import observe from "./figures/observe";
import opmap, { plants } from "./figures/opmap";
import plant, { normal } from "./figures/plant";
import month from "./figures/month";
import pool from "./figures/pool";
import refinery, { ask as planFor, money, settings, slate, sourShare, unitName, type Plan } from "./figures/refinery";
import refuse from "./figures/refuse";
import river from "./figures/river";
import season, { planned, replanning } from "./figures/season";
import session, { steps, TRIPPED, turn } from "./figures/session";
import { commands, panel as terminal } from "./figures/terminal";
import wall, { groups } from "./figures/wall";
import powered, { left, taken } from "./figures/power";
import warm, { given } from "./figures/warm";
import wash, { costs } from "./figures/wash";
import past from "./figures/past";
import whole from "./figures/whole";
import { cents, group, nice, percent, share, usd } from "./format";
import { chapters, repo } from "./layout";
import type { Power } from "./power";
import type { Warm } from "./warm";
import { hourbar } from "./hourbar";
import { icon, panel, title, type Panel } from "./parts";
import { plantStills, still } from "./stills";
import { everything, keep } from "./store";
import seat from "../data/agent.json";
import moved from "../data/power.json";
import played from "../data/month.json";
import warmed from "../data/warm.json";
import made from "../data/whole.json";

/** Where the hero's labels hang, in the 3D scene's own coordinates. */
const signs: [string, string, [number, number, number]][] = [
  ["Reactors", "", [-10.5, 17.4, -14]],
  ["Water wash", "", [10, 24.4, -14]],
  ["Steam stripper", "", [22.6, 20.6, -14]],
  ["Furnace", "", [1.6, 4.6, 6]],
  ["Cooling tower", "", [0, 14.6, -36]],
  ["Recovered sulfur", "sulfur", [27.6, 6.1, 15.2]],
  ["Stack", "stack", [32.5, 30.6, -1.5]],
];

interface Row {
  name: string;
  /** Length, 0 to 1. */
  at: number;
  says: string;
  cls?: string;
}
const bars = (rows: Row[]) => `<ul class="bars">${rows.map((r) => `<li${r.cls ? ` class="${r.cls}"` : ""}><span>${r.name}</span><i><u style="width:${(r.at * 100).toFixed(2)}%"></u></i><b>${r.says}</b></li>`).join("")}</ul>`;

interface Head {
  id: string;
  kicker: string;
  heading: string;
  lede: string;
  card: { name: string; from: string; body: string; foot: string };
  stats: [value: string, label: string, to: string][];
}
const chapter = (o: Head, body: string) => {
  const n = chapters.findIndex((c) => c.id === o.id);
  return `<section class="chapter" id="${o.id}" data-chapter="${o.id}" style="--c:${chapters[n]!.hue}"><div class="wrap"><header class="chap"><div class="chap-copy"><p class="kicker"><b>0${n + 1}</b>${o.kicker}<a class="share" href="/${o.id}/" data-share>${icon("share")}<span>Share</span></a></p><h2>${title(o.heading)}</h2><p class="lede">${o.lede}</p></div><div class="card"><span class="numeral" aria-hidden="true">0${n + 1}</span><p class="card-top"><span>${o.card.name}</span><span>${o.card.from}</span></p>${o.card.body}<p class="card-foot">${o.card.foot}</p></div><ul class="stats">${o.stats
    .map(([value, label, to]) => `<li><a href="#${to}"><b>${value}</b><span>${label}</span>${icon("down")}</a></li>`)
    .join("")}</ul></header>${body}</div></section>`;
};
interface Part {
  id: string;
  kicker: string;
  heading: string;
  lede: string;
  code?: string;
  link?: [string, string];
}
const section = (o: Part, body: string) => {
  const [href, label] = o.link ?? [`${repo}/blob/main/${o.code}`, o.code!.split("/").at(-1)!];
  return `<section class="sec" id="${o.id}"><header class="sec-head"><div><p class="kicker">${o.kicker}</p><h3>${title(o.heading)}</h3><p class="lede">${o.lede}</p></div><a class="more" href="${href}">${label}${icon("out")}</a></header>${body}</section>`;
};

/** Where the ideas come from. Each is in the code, under the name given. */
const lineage: [year: string, who: string, idea: string, here: string, to: string][] = [
  ["1789", "Lavoisier", "Nothing is created or destroyed", "Atoms are counted in whole numbers, from the assay to the stack", "sulfur"],
  ["1932", "Fenske", "How many trays a split needs", "Shortcut columns that size a separation", "barrel"],
  ["1947", "Dantzig", "The simplex method", "The same method, run in exact fractions", "refinery"],
  ["1952", "Charnes, Cooper and Mellon", "A refinery’s blending as a linear program", "Eight real crudes, seven unit limits", "refinery"],
  ["1959", "Smith", "Reforming as four reactions", "Reformer kinetics that close on every element", "map-of-it"],
  ["1966", "Howard", "Information has a price", "What a faster lab result is worth, in dollars", "assay"],
  ["1978", "Haverly", "The pooling problem and its false peaks", "Solved, with a ceiling that proves it", "pool"],
  ["2016", "OpenAI Gym", "One interface for agents to act through", "Seats, late readings and limits an agent can’t talk its way past", "session"],
];

export async function home() {
  /* ---------- What the figures read ---------- */
  const corners: Corners = {};
  for (const hydrogen_nmol of [4e9, 3e9, 1.5e9]) {
    const r = await data.ask("bids", { ...cargo.start, hydrogen_nmol });
    corners[hydrogen_nmol] = ["light", "heavy"].map((c) => Number(r.offers.find((o: any) => o.cargo === c).break_even)) as [number, number];
  }
  const storage = await data.storageEdges();
  const releases = parse((await program("assay_value")).stdout);
  const crudes = await data.crudes();
  const months = (await planned(data.ask, data.market.count)).months;
  const calm = await data.ask("agents", crewRequest(agents.start));
  keep("oil", await data.oilMap(normal.steam_umol));
  keep("corners", corners);
  keep("storage", storage);
  keep("assay", releases);
  keep("refusals", data.refusals);
  keep("decisions", data.decisions);
  keep("questions", data.questions);
  keep("crudes", crudes);
  keep("market", data.market);
  keep("season", months);
  keep("whole", made);
  keep("warm", warmed);
  keep("power", moved);
  keep("game", played);
  keep("agent", seat);
  keep("crew", { head: calm.head, plant: calm.plant });

  /* ---------- Figures ---------- */
  const drawn = async (fig: Figure) => {
    const got = await fig.load(fig.start, data.ask);
    if (got?.ok === false) throw Error(got.error);
    return { controls: fig.controls?.(fig.start) ?? "", say: fig.say?.(fig.start, got) ?? "", body: fig.view(fig.start, got) };
  };
  const show = async (name: string, fig: Figure, o: Pick<Panel, "label" | "hint" | "tag" | "note" | "how" | "source">) => panel({ name, ...o, ...(await drawn(fig)) });
  const hero = await drawn(plant);

  /* ---------- Numbers quoted in the copy ---------- */
  const worth = (hydrogen: number, which: "light" | "heavy") => corners[hydrogen]![which === "light" ? 0 : 1];
  const mole = worth(4e9, "heavy") - worth(3e9, "heavy");
  const usual = ledger(await data.ask("sulfur", normal));
  const expected = (n: number) => releases.find((r) => r.day === n)!.expected;
  const sooner = expected(1) - expected(2);
  const kept = data.decisions.filter((d) => d.level === "none").length;
  const at = data.market.at;
  const best = (await planFor(data.ask, settings, at)).best as Plan;
  const tripped = (await planFor(data.ask, { ...settings, hydrogen: TRIPPED }, at)).best as Plan;
  const stranded = await turn(3, data.ask);
  if (stranded.reply.yours.feasible) throw Error("The page's opening example no longer strands the crude on order");
  if (![best, tripped].every((p) => p.proved && p.earns === p.bound)) throw Error("A plan on the page has no proof");
  const lost = Number(best.dollars) - Number(tripped.dollars);
  const start = await data.ask("refinery", { ...(await stakes()) });
  const behind = Number((start.best as Plan).dollars) - Number((start.yours as Plan).dollars);
  async function stakes() {
    const s = refinery.start;
    return { month: at, sulfur_discount: s.sulfur_discount, sulfur_plant: s.sulfur_plant, coker: s.coker, hydrogen: s.hydrogen, slate: slate(s.first, s.second, s.split) };
  }
  const about = (kelvin: number) => (kelvin - 273.15).toFixed(0);
  const megawatts = (watts: number) => (watts / 1e6).toFixed(0);
  const spread = (of: (h: Power["hours"][number]) => number) => [Math.min, Math.max].map((end) => megawatts(end(...(moved as Power).hours.map(of)))).join(" to ");
  const short = (moved as Power).hours.flatMap((h, i) => (left(h) < 0 ? [i] : []));
  if (!short.length || short.some((i) => i < 18)) throw Error("The hours in which power is bought no longer lie in the evening");
  if (behind < 1000) throw Error("The planner's opening move is already the best one");
  const yearly = replanning(months);
  const haverly = await pool.load(pool.start, data.ask);
  if (!haverly.proved) throw Error("The pooling example has no proof");
  const thinned = await blend.load(blend.start, data.ask);
  const fouled = await wash.load(wash.start, data.ask);
  const fuels = await data.ask("barrel", barrel.start);
  const gallons = fuels.products.slice(1, 4).reduce((n: number, p: any) => n + (p.microbarrels * 42) / 1e6, 0);
  const sour = crudes.filter((c) => c.kind === "sour");
  const dates = [...new Set(data.questions.map((q) => q.due))].sort();
  const rounds = [...new Set(data.questions.map((q) => q.recorded.slice(0, 10)))].sort();
  const first = await program(commands[0]!.name, commands[0]!.args ? commands[0]!.args.split(" ") : []);
  const spr = "US Energy Department assays";
  const lately = nice(data.market.month);
  const eia = `EIA surveys, ${lately}`;

  /* ---------- The opening ---------- */
  const flip = (name: string, a: [string, number], b: [string, number], note: string) =>
    `<li><h3>${name}</h3><p class="was"><span>${a[0]}</span><i><u style="width:${(a[1] * 100).toFixed(1)}%"></u></i></p><p class="now"><span>${b[0]}</span><i><u style="width:${(b[1] * 100).toFixed(1)}%"></u></i></p><p>${note}</p></li>`;
  const cells: [id: string, name: string, value: string, says: string][] = [
    ["crude", "Real crudes", String(crudes.length), "from the US emergency reserve"],
    ["decide", "Gap to the proof", "$0", `on a ${money(best.dollars)}-a-day plan`],
    ["plant", "Sulfur missing", "0 nmol", `of ${group(usual.charged)}`],
    ["limits", "Ways to say no", String(data.refusals.length), "each with a number and a fix"],
    ["agents", "Kinds of decision", String(data.decisions.length), "each with a ceiling for agents"],
    ["forecasts", "Forecasts on record", String(data.forecasts), "timestamped before the answer"],
    ["engine", "Tests in the source", group(data.source.tests), `in ${group(Math.floor(data.source.lines / 1000))}k lines of Rust`],
  ];
  const [was, is] = [sourShare(best), sourShare(tripped)];
  const opening = `
<section class="hero" data-fig="plant">
  <div class="stage" aria-hidden="true">${still(plantStills, "poster", 'fetchpriority="high"')}<canvas></canvas><div class="labels">${signs
    .map(([label, kind, at]) => `<span class="${kind}" data-at="${JSON.stringify(at)}">${label}</span>`)
    .join("")}</div></div>
  <div class="wrap hero-copy">
    <p class="pill"><i></i>Open source Rust, running in this page</p>
    <h1>${title("The whole refinery, / down to / *the last atom.*")}</h1>
    <p class="lede">FrankenOilRefining (FORL) distills real crude, finds the most profitable way to run the plant, and proves nothing beats it. It counts every atom on the way, and it gives AI agents a refinery to run.</p>
    <div class="cta"><a class="btn go" href="#refinery">Beat the planner${icon("down")}</a><a class="btn" href="#barrel">Distill a barrel</a></div>
  </div>
  <div class="wrap"><div class="console" role="group" aria-label="Controls for the plant above">${hourbar()}<div class="fig-ctl">${hero.controls}</div><div class="fig-out">${hero.body}</div></div>
  <p class="fine">That’s the real engine, compiled to WebAssembly. Move a slider and your own machine solves the plant again.</p>
  <ul class="strip">${cells.map(([id, name, value, says]) => `<li style="--c:${chapters.find((c) => c.id === id)!.hue}"><a href="#${id}"><span>${name}</span><b>${value}</b><small>${says}</small></a></li>`).join("")}</ul></div>
</section>
<section class="why" id="why"><div class="wrap">
  <header class="why-head"><h2>${title("In a refinery, / *every choice moves another one.*")}</h2><p class="lede">Say a hydrogen compressor trips overnight. Sour crude needs hydrogen to clean it, so the right crude to buy has just changed, and so has the plan for every unit downstream. FORL works all of it out at once.</p></header>
  <ol class="chain">${flip("Hydrogen you can buy", [`${settings.hydrogen}M cu ft`, 1], [`${TRIPPED}M cu ft`, TRIPPED / settings.hydrogen], "A compressor trips.")}${flip("Sour crude in the best slate", [`${was}%`, was / 100], [`${is}%`, is / 100], "Sour oil takes the most hydrogen.")}${flip("The best day you can have", [money(best.dollars), 1], [money(tripped.dollars), Number(tripped.dollars) / Number(best.dollars)], `So a repair is worth ${money(lost)} a day.`)}<li class="cost"><h3>The crude already on order</h3><p class="lost"><b>Can’t run</b><span>${stranded.shows[1]![1].toLowerCase()} can’t keep up, and FORL proves it</span></p><a class="more" href="#session">Watch an agent handle it${icon("right")}</a></li></ol>
  <div class="versus"><p class="micro">The usual way</p><div><ul class="tools-row">${["Crude trading", "Planning model", "Unit simulators", "Tanks and lab", "Accounts"].map((t) => `<li>${t}</li>`).join("")}</ul><p>A tool for each desk, joined by files, spreadsheets and meetings.</p></div><p class="micro">With FORL</p><div><p class="one-model"><b>One model of the plant</b>${["crude", "units", "tanks", "contracts", "books", "agents"].map((t) => `<span>${t}</span>`).join("")}</p><p>Every desk reads the same plant, so a change in one place shows up everywhere it matters.</p></div></div>
</div></section>`;

  /* ---------- What it covers ---------- */
  const counted = domains.map((d) => ({ ...d, ...data.measured(d) }));
  const models = counted.reduce((n, d) => n + (d.units?.length ?? 0), 0);
  const covers = `<section class="covers" id="map-of-it"><div class="wrap"><header class="why-head"><h2>${title("Every part of the plant, / *in one program.*")}</h2><p class="lede">Salt comes out of the crude at one end and sulfur leaves by truck at the other. In between, ${models} unit models hand each other the same exact streams, all in one Rust codebase.</p></header><ul class="domains">${counted
    .map((d) => `<li style="--c:${d.hue}"><a href="#${d.to}"><p class="domain-top"><span class="glyph">${icon(d.icon)}</span><b>${group(d.tests)}<small>tests</small></b></p><h3>${d.name}</h3><ul class="chips">${d.parts.map((p) => `<li>${p}</li>`).join("")}</ul><p class="fact">${d.fact}</p><p class="more">${d.see}${icon("right")}</p></a></li>`)
    .join("")}</ul></div></section>`;

  /* ---------- Jobs ---------- */
  const hue = (id: string) => chapters.find((c) => c.id === id)!.hue;
  const need = thinned.least_both as number;
  const work: Job[] = [
    { name: "Choose the crude", hue: hue("decide"), to: "refinery", today: "The planning model hands back an optimum, and you take it on trust. Asking why means another run.", ours: "Eight crudes, seven unit limits and one best slate, with a proof attached and a price on every bottleneck.", value: money(behind), says: "a day between an even split and the proven best" },
    { name: "Price a cargo before it’s gone", hue: hue("decide"), to: "cargo", today: "The offer expires while someone rebuilds the case, so the trader falls back on a rule of thumb.", ours: "FORL plans the refinery with the cargo and without it. The difference is the most you should pay.", value: usd(mole), says: "off a heavy barrel’s worth when one mole of hydrogen goes" },
    { name: "Set the cutpoints", hue: hue("crude"), to: "barrel", today: "Cuts come from an assay summary, and the sulfur in each one is an average of averages.", ours: "Move a cut by five degrees. Gallons, sulfur and all seven elements move with it, and nothing goes missing.", value: `${gallons.toFixed(1)} gal`, says: `of fuel stock from a 42-gallon barrel of ${sour.at(-1)!.site} ${sour.at(-1)!.kind}` },
    { name: "Blend right up to the limit", hue: hue("crude"), to: "blend", today: "Thickness doesn’t average, so blenders pour in extra diesel to be safe.", ours: "FORL finds the least that passes, to a tenth of a percent, and checks the sulfur as a ratio of whole numbers.", value: `${(need / 10).toFixed(1)}%`, says: "diesel is enough to thin this residue to 380 cSt" },
    { name: "Decide on a rush lab test", hue: hue("decide"), to: "assay", today: "The rush fee gets argued about by feel.", ours: "FORL plans every way the result could come out, for every day it could land.", value: `$${sooner}`, says: "is the most a day’s head start is worth in this example" },
    { name: "Keep the coke drums moving", hue: hue("limits"), to: "coke", today: "The crane runs late, the pit fills, and a drum has nowhere to go.", ours: "Run the week ahead of time. If the pit would overflow, you get the hour it happens, with nothing spilled.", value: `${HOURS} hours`, says: "of drums, cuts and crane calls, before the shift starts" },
    { name: "Wash an exchanger on the right day", hue: hue("plant"), to: "wash", today: "The crust grows out of sight, and the wash waits for the next gap in the calendar.", ours: "Four thermometers and two flow meters are enough. FORL says each morning what the crust costs, and whether a wash pays yet.", value: `$${group(Math.round(((costs(fouled, fouled.last) - costs(fouled, fouled.wash_on!)) * 365) / 1000) * 1000)}`, says: `a year on one exchanger, if it’s washed on day ${fouled.wash_on} and not on day ${fouled.last}` },
    { name: "Explain a rejected plan", hue: hue("limits"), to: "refusal", today: "The solver says “infeasible” and somebody spends the morning finding out why.", ours: "You get the number of the rule it broke, the limit behind it and a way to fix it.", value: String(data.refusals.length), says: "numbered reasons, each with a remedy" },
    { name: "Close the sulfur balance", hue: hue("plant"), to: "sulfur", today: "It never quite closes, and the gap gets written off as meter error.", ours: "Every nanomole is in the oil, the water, the gas, the stack or the sulfur pit.", value: group(usual.gap), says: `nanomoles missing, of ${group(usual.charged)}` },
    { name: "Put an agent on shift", hue: hue("agents"), to: "session", today: "Agents get tested on questions with answers in the back of the book.", ours: "Here the gauges run late, other seats want the same tank, and the limits hold however well the agent argues.", value: `${steps.length} moves`, says: "in one morning, each a real request to the engine" },
    { name: "Put a forecast on the record", hue: hue("forecasts"), to: "board", today: "Forecasts are remembered kindly, once the answer is out.", ours: "Each one is filed with two independent timestamps, beside the baseline it has to beat.", value: String(data.questions.length), says: "filed for US and Canadian refining" },
  ];
  keep("jobs", work);
  const built = await drawn(jobs);
  const tasks = `<section class="covers tasks" id="jobs"><div class="wrap"><header class="why-head"><h2>${title("Eleven jobs / *it’s built for.*")}</h2><p class="lede">Pick the one that ate your last Tuesday. Each number beside it came out of the engine, and each job has a working version further down this page.</p></header><div class="fig" data-fig="jobs"><div class="fig-out">${built.body}</div></div></div></section>`;

  /* ---------- 1. Crude ---------- */
  const most = Math.max(...crudes.map((c) => c.sulfur));
  const one = chapter(
    {
      id: "crude",
      kicker: "Crude oil",
      heading: "Start with / *a real barrel.*",
      lede: "The United States keeps eight kinds of crude in salt caverns for emergencies, and publishes a full lab assay of each. FORL turns those assays into atoms and runs them through its own distillation code, here in the page.",
      card: { name: "Sulfur in the US reserve’s crudes", from: "by weight", body: bars(crudes.map((c) => ({ name: `${c.site}, ${c.kind}`, at: c.sulfur / most, says: `${c.sulfur.toFixed(2)}%`, cls: c.kind }))), foot: "Sour crude is cheaper to buy and harder to clean" },
      stats: [
        [`${crudes.length} crudes`, "assayed by the US Energy Department", "barrel"],
        ["7 elements", "counted in every slice of the barrel", "barrel"],
        [`${(need / 10).toFixed(1)}% diesel`, "is the least that thins a barrel’s heavy end to spec", "blend"],
      ],
    },
    section(
      { id: "barrel", kicker: "Distillation", heading: "What’s inside *42 gallons?*", lede: "Boil the barrel and draw off a product at each temperature. Slide a cut and watch gallons, sulfur and atoms move from one product to the next. Push it past the lab’s last reading and FORL stops you.", code: "crates/forl-unitops/src/cdu/assay.rs" },
      await show("barrel", barrel, { label: "One barrel of crude, distilled into six products", hint: "Pick a crude, then slide the cuts.", tag: "runs", source: spr, how: "The assay’s measured cuts become cumulative atoms by temperature, in five-degree slots. The engine draws the products at your cutpoints, mixes them back together, and checks that the result is the original charge. The lab leaves hydrogen blank for the lightest cuts, so there it’s estimated from density. Volumes spread evenly by temperature inside each measured cut." }),
    ) +
      section(
        { id: "blend", kicker: "Blending", heading: "Thickness *doesn’t average.*", lede: "The bottom of the barrel is too thick to pump until it’s thinned with diesel, and diesel is worth far more than fuel oil. A straight average says to pour in most of a tank. The chemistry says to use much less.", code: "crates/forl-stream/src/blend.rs" },
        await show("blend", blend, { label: "Thinning a heavy residue to a fuel-oil specification", hint: "Slide the diesel, then tighten the sulfur limit.", tag: "runs", source: spr, how: "Each crude’s residue is thinned with its own diesel cut, desulfurized to 10 ppm. Viscosity at 50°C comes from two lab readings by the ASTM D341 line, and blends follow the Refutas rule. Sulfur is checked as an exact ratio of atoms. Diesel is priced at what American refiners got for it in June 2012." }),
      ),
  );

  /* ---------- 2. Decide ---------- */
  const tight = best.units.filter((u) => Number(u.worth_cents) > 0).sort((a, b) => Number(b.worth_cents) - Number(a.worth_cents));
  const two = chapter(
    {
      id: "decide",
      kicker: "Decisions",
      heading: "Beat the planner, / *if you can.*",
      lede: `A 100,000-barrel refinery, eight real crudes and the prices that American refiners really paid and got. Choose what to run. FORL answers with the best plan there is and a proof that nothing beats it, then tells you what each bottleneck costs.`,
      card: { name: "What one more unit is worth", from: `at the prices of ${lately}`, body: bars(tight.map((u) => ({ name: unitName[u.name]!, at: Number(u.worth_cents) / Number(tight[0]!.worth_cents), says: `$${(Number(u.worth_cents) / 100).toFixed(2)}`, cls: u.name === "hydrogen" ? "hydro" : "" }))), foot: "Dollars per barrel, or per 1,000 cubic feet of hydrogen" },
      stats: [
        [`${money(best.dollars)} a day`, `is the proven best at the prices of ${lately}`, "refinery"],
        [`${money(yearly)} a year`, "from replanning every month, against one good fixed recipe", "season"],
        ["2 peaks, 1 proof", "in a puzzle that stops ordinary search", "pool"],
      ],
    },
    section(
      { id: "refinery", kicker: "The crude slate", heading: "Your crude *against the best there is.*", lede: "Sour crude is cheap until the hydrogen runs out. Sweet crude is easy and expensive. Pick two, split them, and see how close you get.", link: [`${repo}/tree/main/crates/forl-opt`, "forl-opt"] },
      await show("refinery", refinery, { label: "Choosing crude for a refinery, against the proven best", hint: "Change your crudes and the split until the gap closes.", tag: "runs", source: eia, how: "Yields come from the assays above. Prices are the Energy Information Administration’s surveys of June 2012: what producers got for West Texas Intermediate and West Texas Sour, and what refiners got for gasoline, diesel, jet fuel, propane and heavy fuel oil. What sulfur knocks off a barrel is the gap between the two Texas crudes, about 1.3 points of sulfur apart. The sample refinery’s sizes and conversion yields are typical of the Gulf Coast. FORL solves the linear program by simplex in exact fractions, and a separate checker verifies the answer from the problem and its dual prices alone." }),
    ) +
      section(
        { id: "season", kicker: "28 years of prices", heading: `${months.length} months, *${months.length} proven plans.*`, lede: `Since 1994 a barrel of West Texas crude has sold for as little as $${data.market.low} and as much as $${data.market.high}. Some years sour crude was a bargain, and in others it wasn’t. FORL replans the refinery at every month’s prices, and proves every plan. Your own machine can do them all while you watch.`, link: ["https://www.eia.gov/dnav/pet/hist/LeafHandler.ashx?n=PET&s=EMA_EPM0_PWG_NUS_DPG&f=M", "EIA price surveys"] },
        await show("season", season, { label: "The best plan’s daily margin, month by month since 1994", hint: "Drag through the years, or solve them all yourself.", tag: "runs", source: "EIA surveys, 1994 to 2022", note: "Margin before fixed costs, at the unit sizes in the planner above. Five months lack a price and are left out." }),
      ) +
      section(
        { id: "past", kicker: "Forty years of prices", heading: "Oil crashed, spiked and crashed again. *How would you have done?*", lede: "Take FORL’s whole refinery back to 1983 and run it for as long as you like. These are the prices that American refiners really paid for crude and got for their fuel, month by month, through the crash of 1986, the peak of 2008 and the lockdowns of 2020.", code: "crates/forl-arena/src/month/history.rs" },
        await show("past", past, { label: "What a barrel left over the price of its crude, year by year", hint: "Pick the year you take over and the year you leave.", tag: "runs", source: "EIA surveys, 1983 to 2022", note: "Before wages, energy and freight.", how: "A build host worked out what an hour of the refinery makes under each of eight settings of the crude tower. The program sells those tons at each month’s prices from EIA’s surveys of refiners, which ended in March 2022, and pays what imported crude of the same weight cost on landing. Tons become barrels by the table in the Environmental Protection Agency’s greenhouse gas rule. Coke has no price in the surveys and brings nothing. Five months lack a price and are left out. FORL’s pick is the best of the eight settings at each month’s own prices, and one setting, the widest cut of kerosene, wins nearly every month." }),
      ) +
      section(
        { id: "month", kicker: "A month in charge", heading: "Thirty days, eight tanks, *one jetty.*", lede: "Ships bring crude when they please. Seven products fill their tanks and prices move every morning. Pick how the crude tower runs and what to sell on which day. When a tank is full, the whole refinery stands still.", code: "crates/forl-arena/src/month/mod.rs" },
        await show("month", month, { label: "A month at the refinery, day by day", hint: "Click a day to sell or keep. FORL’s planner saw each morning’s prices only. You see all thirty days.", tag: "runs", note: "Ships, tanks and prices are invented for the game. To run it in your own terminal, <a href=\"https://github.com/Dicklesworthstone/franken_oil_refining#readme\">install <code>forl</code></a> with <code>--features month</code> and type <code>forl month play</code>.", how: "A build host worked out what one hour of the refinery makes under each setting of the crude tower, unit by unit, from Leona crude’s published assay. The program checks each of those hours by its digest and plays the month with them, counting atoms and joules in whole numbers. Earnings are sales, less the crude, plus what the tanks gained, at the last morning’s prices. FORL’s planner solves the rest of the month again every morning. The best simple rule is the best of four that never look ahead, such as selling only at the usual price or better. The ceiling is an exact linear program that knows every price ahead, and a separate checker confirms it from the prices of its limits. Luck is what the prices did to full tanks overnight beyond what the maker of those prices expected. Over many months it brings nothing to anybody who cannot see ahead. You can." }),
      ) +
      section(
        { id: "pool", kicker: "Pooling", heading: "The puzzle that *fools a search.*", lede: "Two stocks have to share one tank. In 1978 Haverly showed that a planner who improves one step at a time can stop on a false peak and never know. FORL finds the true one and builds a ceiling over every other recipe.", code: "crates/forl-opt/src/pooling.rs" },
        await show("pool", pool, { label: "Haverly’s pooling problem, with its false peak", hint: "Start your recipe on either side and see where a search ends up.", tag: "runs", note: "Prices and qualities are Haverly’s own, from 1978.", how: "FORL fixes the tank’s recipe at each of 41 points and solves an exact plan for each. Between neighboring points it solves a looser problem that no real recipe can beat, which gives the ceiling. When the best plan touches the highest ceiling, the search is over." }),
      ) +
      section(
        { id: "cargo", kicker: "Buying a cargo", heading: "Two ships, *one plan.*", lede: "One crude is already bought and two more are on offer. The map shows what to buy at every pair of asking prices, and its corner moves when hydrogen gets scarce.", code: "crates/forl-flowsheet/examples/crude_bids.rs" },
        await show("cargo", cargo, { label: "Which cargo to buy at each pair of prices", hint: "Drag the point to set both asking prices.", tag: "runs", note: "Sample prices for a small plant. The dotted trail joins the map’s corner at 4, 3 and 1.5 mol of hydrogen.", how: "The engine plans the refinery with each cargo and without it. The gap in profit, per barrel, is what the cargo is worth, and it doesn’t depend on the asking price. A choice has to lead the next best by more than 25¢ a barrel, or the engine returns code 204 and names no winner." }),
      ) +
      section(
        { id: "assay", kicker: "Paying for information", heading: "The price of knowing *a day sooner.*", lede: "A $1,000 cargo is sweet or sour, and only the lab can say which. You buy on day 1 and choose how to run it on day 3, so the day the result lands decides what you can still change.", code: "crates/forl-opt/examples/assay_value.rs" },
        await show("assay", assay, { label: "What the lab result is worth by the day it arrives", hint: "Set the lab’s rush fee and see which plan wins.", tag: "recorded" }),
      ) +
      section(
        { id: "hold", kicker: "Using the tanks", heading: "When to keep oil *in the tank.*", lede: "Clean oil held back now can dilute a dirtier crude that lands an hour later. Storage costs money, and the ship still has to reach the dock.", code: "crates/forl-flowsheet/examples/refinery_plan.rs" },
        await show("hold", hold, { label: "Hold, buy or pass, by hydrogen and storage cost", hint: "Drag the point, then try low tide.", tag: "runs", note: "Bench-scale batches of a few kilograms, so the sums are in cents.", how: `The lines on the map come from the engine. The build searched for the least hydrogen that changes the plan (${storage.hydrogen / 10} mol) and the storage cost that ends the purchase (${cents(storage.carry)}).` }),
      ),
  );

  /* ---------- 3. Plant ---------- */
  const joined = new Set(made.streams.flatMap((s) => [s.from, s.to]).filter(Boolean)).size;
  const reach = Math.max(...ways.map((w) => share(usual.out[w.id], usual.charged)));
  const three = chapter(
    {
      id: "plant",
      kicker: "The plant",
      heading: "Follow every atom / *through the plant.*",
      lede: "FORL counts each element in whole nanomoles, so a run balances exactly or it doesn’t run. Nobody can sell oil that was never there.",
      card: {
        name: "Where the sulfur goes",
        from: "normal run",
        body: bars(ways.map((w) => ({ name: w.name, at: share(usual.out[w.id], usual.charged) / reach, says: percent(usual.out[w.id], usual.charged), cls: `f-${w.id}` }))),
        foot: `<b>${group(usual.gap)}</b> nanomoles missing, of ${group(usual.charged)}`,
      },
      stats: [
        [`${joined} units`, "from crude oil to coke, in one network", "whole"],
        ["0 J, 0 nmol", "left over when the run is added up", "sulfur"],
        [`${plants} plants`, "solved to draw one map", "map"],
      ],
    },
    section(
      { id: "whole", kicker: "The whole refinery", heading: "Crude goes in, *and this comes out.*", lede: `A refinery of ${joined} connected units takes in 15,300 tonnes of Venezuelan crude a day. Every ribbon is as wide as what it carries, and all of it comes from FORL’s own models of the units. Follow the sulfur, or the metals, and see where they end up.`, code: "crates/forl-flowsheet/examples/crude_refinery.rs" },
      await show("whole", whole, { label: "A refinery from its crude to its products", hint: "Pick a plant, or follow one element.", tag: "recorded", source: "Leona crude’s published assay", note: "Weights are for one hour.", how: "The crude is Leona, as the Oil &amp; Gas Journal printed it in 1997. Temperatures, pressures and catalysts come from published plants, and each unit runs its own model: 42 trays in the crude tower, four beds in the reformer, one dated run of a working cracker. Eleven heaters and the boilers burn the refinery’s own gas. What goes into a unit comes out of it, element by element. Nobody has printed a crude together with everything a refinery made from it, so these streams are worked out and not measured." }),
    ) +
      section(
        { id: "warm", kicker: "Before the heater", heading: "The oil going out *warms the oil coming in.*", lede: `Crude comes in at ${about(warmed.exchangers[0]!.warms[0]!)} °C and enters its tower at ${about(warmed.fire.warms[1]!)}. In ${warmed.exchangers.length} exchangers it first takes the heat of the oils that the towers send out. That leaves the heater ${megawatts(warmed.fire.gives)} MW to give, where cold crude would take ${megawatts(warmed.fire.gives + given(warmed as Warm))}.`, code: "crates/forl-flowsheet/src/train.rs" },
        await show("warm", warm, { label: "The crude's temperature on its way to the heater", hint: "Pick an exchanger, or let the heater do it all.", tag: "recorded", note: "The same hour as the picture above.", how: "In every exchanger the hot oil and the crude flow against each other. One number says how readily heat passes in all of them, and it was set on a refinery at Suez. The order in which they stand is FORL’s own. The oils and their temperatures come from FORL’s models of the two towers, so this is worked out and not measured. Between two points the lines are drawn straight." }),
      ) +
      section(
        { id: "wash", kicker: "When to clean", heading: "Wash it today, *or give it another month?*", lede: "Crude leaves a crust on hot metal, and the furnace burns more fuel to make up for it. A wash costs money and takes the exchanger out for five days. These are a real refinery’s thermometers. Pick your day, then see what FORL would have said that morning.", code: "crates/forl-world/examples/wash_day.rs" },
        await show("wash", wash, { label: "What a crusted heat exchanger costs, and the day to wash it", hint: "Drag your day, or make fuel dearer.", tag: "runs", source: "Diaz-Bejarano and others, 2017", how: "The first reading after a wash shows how well the clean exchanger passes heat. FORL works out what it would pass clean at each later day’s flows and temperatures, and what is missing has to be burned. It washes on the first day whose crust costs more than the run has cost a day so far, counting the wash and the days without the exchanger. So it needs nothing but the readings up to that morning. The usual price of a wash, $55,300, is the mean of 17 washes in another study by the same group. The price of gas and the five days are ours. A furnace is taken to turn 85% of its gas into heat." }),
      ) +
      section(
        { id: "power", kicker: "The refinery’s own power", heading: "Its fires raise the steam *that moves its gas and its oil.*", lede: `One turbine takes the steam that is left over and gives ${spread((h) => h.turbine)}\u00a0MW, hour by hour. Eight machines press air, hydrogen and cracked gas through the plant, ${(moved as Power).pumps.length} pumps lift its liquids, and fans and a propane loop keep it cool. Together they take about ${megawatts((moved as Power).hours.reduce((sum, hour) => sum + taken(hour), 0) / moved.hours.length)}\u00a0MW. In the evening there is less gas to burn, so for ${["no", "one", "two", "three", "four", "five", "six"][short.length]} hours the refinery buys power.`, code: "crates/forl-flowsheet/src/gas_machines.rs" },
        await show("power", powered, { label: "The turbine’s power over a day, and what machines, pumps and cooling take", hint: "Point at an hour, or pick what takes the power.", tag: "recorded", note: "The day of the refinery above.", how: "The least work that a gas needs comes from FrankenSim’s real-gas data, and a published efficiency for each kind of machine turns it into power. Beside two hydrogen compressors of a real refinery, FORL asks for about 16 in 100 more than their maker calculated. The pumps and their motors are as good as two laws of the European Union ask of new ones. For 15 pumps of a crude unit designed for Taranto that comes to 17 in 100 less power than its designers list. The turbine follows a published law. It dips when there is less gas to burn, because the boilers get what the heaters leave. The day is worked out and not measured: every hour the cracker runs another of a working plant’s dated runs, and FORL chose their order." }),
      ) +
      section(
      { id: "flow", kicker: "The process diagram", heading: "Open any unit *and read its books.*", lede: "This plant takes sulfur and nitrogen out of oil, then turns part of that sulfur into something to sell. Color shows what form the sulfur is in, and thickness shows how much of it there is.", code: "crates/forl-flowsheet/examples/hydroprocessing_sulfur.rs" },
      await show("flow", flow, { label: "Process diagram of the sulfur plant", hint: "Pick a unit, or change what the plant is fed.", tag: "runs", note: "Amounts are moles, from the engine’s own stream table." }),
    ) +
      section(
        { id: "sulfur", kicker: "Sulfur, end to end", heading: "Five ways out, *and they add up.*", lede: `A batch goes in with ${group(usual.charged)} nanomoles of sulfur. The reactors are set to take out half. Each branch is as wide as the sulfur that left by it.`, code: "crates/forl-flowsheet/examples/hydroprocessing_sulfur.rs" },
        await show("river", river, { label: "Sulfur through the plant", hint: "Try a preset, then move the dials.", tag: "runs", how: "The page adds up the engine’s own stream table: H₂S, SO₂ and sulfur leaving each unit, plus the sulfur still in the oil. The difference from the charge is printed as it comes." }),
      ) +
      section(
        { id: "map", kicker: "The operating map", heading: "More hydrogen *isn’t always better.*", lede: "Each square is a whole plant, solved at one setting of hydrogen and air. Recovery peaks early, and a cliff opens up where the furnace runs short of oxygen.", code: "crates/forl-unitops/src/network/claus_air.rs" },
        await show("opmap", opmap, { label: "Sulfur recovery by hydrogen and air", hint: "Drag on the map to read any plant.", tag: "runs", how: `The build solved ${plants} plants and saved the shares in tenths of a percent. The button solves them all again on your machine, with the same engine. The plant under your crosshair is always solved live.` }),
      ),
  );

  /* ---------- 4. Limits ---------- */
  const count = (id: string) => data.refusals.filter((r) => r.group === id).length;
  const four = chapter(
    {
      id: "limits",
      kicker: "Limits",
      heading: "A simulator that says no, / *and says why.*",
      lede: "A spreadsheet will happily overfill a tank. FORL stops at the limit, tells you which one it was, and hands back a way to fix it that a person or a program can act on.",
      card: { name: "Refusals by what they protect", from: "refusals.toml", body: bars(groups.map(([id, name]) => ({ name, at: count(id) / count("Substrate"), says: String(count(id)) }))), foot: `<b>${data.refusals.length}</b> in all, in one registry` },
      stats: [
        ["1 joule", "short of the heat it needs, and the run is refused", "refusal"],
        ["Nothing spilled", "when a coke pit fills: the whole step is undone", "coke"],
        [String(data.refusals.length), "numbered refusals, each with a remedy", "wall"],
      ],
    },
    section(
      { id: "refusal", kicker: "One refusal, up close", heading: "One joule short *is short.*", lede: "Ask a cracking reactor to run on a little less heat than it needs. No rounding or tolerance lets it through.", code: "crates/forl-flowsheet/examples/l0_conversion.rs" },
      await show("refuse", refuse, { label: "A reactor at the edge of its heater", hint: "Add one joule.", tag: "runs", note: "The magnified scale is logarithmic, so a single joule shows." }),
    ) +
      section(
        { id: "coke", kicker: "Time and space", heading: "Four drums, one pit, *one late crane.*", lede: "Coke drums fill, cool and get cut open on a clock. The coke drops into a pit that a crane has to empty. Stretch the crane’s rounds and FORL finds the exact hour it stops working.", code: "crates/forl-world/examples/coker_campaign.rs" },
        await show("coke", coke, { label: "A coker’s drums, pit and crane over five days", hint: "Send the crane less often.", tag: "runs", how: "Each drum follows a 32-hour cycle, eight hours behind the one before. A cut moves its coke from the drum to the pit in one transaction. If the pit can’t take it, the engine undoes the whole step, so the drum, the pit and the clock stay in agreement." }),
      ) +
      section(
        { id: "wall", kicker: "All of them", heading: "Every reason to say no, *on one wall.*", lede: "A program can read the code and repair its plan. A person can read the remedy.", code: "registries/refusals.toml" },
        await show("wall", wall, { label: `All ${data.refusals.length} refusals`, hint: "Pick a tile, or search.", tag: "registry" }),
      ),
  );

  /* ---------- 5. Agents ---------- */
  const rungs = levels.map(([id, name]) => ({ id, name, n: data.decisions.filter((d) => d.level === id).length }));
  const five = chapter(
    {
      id: "agents",
      kicker: "AI agents",
      heading: "Put an agent / *on shift.*",
      lede: "An agent can’t bluff a mass balance. FORL gives it a refinery with real prices, late gauges, colleagues who want the same tank, and limits that hold. What it’s worth shows up in dollars, and every move can be replayed.",
      card: { name: "The most an agent may do", from: "kinds of decision", body: bars(rungs.map((r) => ({ name: r.name, at: r.n / Math.max(...rungs.map((x) => x.n)), says: String(r.n), cls: `l-${r.id}` }))), foot: `<b>${data.acts.length}</b> acts are reserved for a named person` },
      stats: [
        [`${steps.length} moves`, "in one morning, each a live request", "session"],
        ["1 nanosecond", "of delay is enough to leave a planner without its reading", "observe"],
        [String(kept), "kinds of decision that no agent can reach", "authority"],
      ],
    },
    section(
      { id: "session", kicker: "Ride along", heading: "One agent, *one busy morning.*", lede: "Step through a shift. Each move is a plain JSON request to the engine in this page, with the answer it gave back.", link: [`${repo}/tree/main/crates/forl-gym-contract`, "forl-gym-contract"] },
      await show("session", session, { label: "An agent’s morning at the refinery, move by move", hint: "Press Next move, or jump to any step.", tag: "runs", source: eia }),
    ) +
      section(
        { id: "agent", kicker: "An AI agent in charge", heading: "Thirty days, *run by an AI agent.*", lede: "We gave a language model three tools: begin a month, look into a setting, run a day. Nobody told it how to win. Look over its shoulder on any morning, at the tanks and prices it saw and the orders it gave.", code: "scripts/play/refinery_mcp.py" },
        await show("agent", agent, { label: "A month at the refinery, run by an AI agent", hint: "Drag through the month. A dot marks a day on which the agent said something.", tag: "runs", note: "Ships, tanks and prices are invented for the game. To seat your own agent, <a href=\"https://github.com/Dicklesworthstone/franken_oil_refining#readme\">install <code>forl</code></a> with <code>--features month</code> and run <code class=\"long\">claude mcp add refinery -- python3 scripts/play/refinery_mcp.py forl month</code>", how: "The tools are an MCP server, so any agent that speaks the Model Context Protocol can take the same seat. The words and orders are the agent’s own, copied from its run. FORL checked each order before the day began, and the agent saw a morning’s prices only when that morning came. Your browser now plays the same orders again. It has to reach the agent’s dollars and the fingerprint that these orders leave in today’s refinery. The agent’s own fingerprint was another one, because FORL has worked out the refinery’s heat more closely since. That moved no ton and no dollar of this month." }),
      ) +
      section(
        { id: "crew", kicker: "Several agents at once", heading: "Any order in, *one history out.*", lede: "Three agents answer over a network that drops calls and shuffles replies. FORL collects the round first and applies it in one fixed order, so a slow connection can’t change who gets the tank.", code: "crates/forl-world/examples/concurrent_dispatch.rs" },
        await show("crew", agents, { label: "Three agents answering in one round", hint: "Shuffle the order, drop a call, or silence someone.", tag: "runs", note: "Each woven square is drawn from the digest beside it. Same digest, same picture." }),
      ) +
      section(
        { id: "observe", kicker: "What an agent can see", heading: "A planner knows *what the gauge has told it.*", lede: "This tank is at twice its limit. Whether the planner does anything depends on one reading getting through.", code: "crates/forl-world/examples/decided_dispatch.rs" },
        await show("observe", observe, { label: "A tank and what the planner knows about it", hint: "Hold the reading back by a nanosecond.", tag: "runs", note: "The true level is sealed off from the planner, and only the simulator can read it." }),
      ) +
      section(
        { id: "authority", kicker: "What an agent may decide", heading: "The worse the mistake, *the shorter the leash.*", lede: `${data.decisions.length} kinds of decision, sorted by how much they could cost and how hard they are to undo. Each has a ceiling on what an agent may do, and nothing an agent says can raise it.`, code: "registries/decision_classes.toml" },
        await show("authority", authority, { label: "Kinds of decision by cost and reversibility", hint: "Pick a decision to see its ceiling.", tag: "registry", how: "Each decision sits at the worst case the registry lists for it. A ceiling is the most any agent could be granted, and a particular grant can only be tighter." }),
      ),
  );

  /* ---------- 6. Forecasts ---------- */
  const dueOn = (iso: string) => {
    const due = data.questions.filter((q) => q.due === iso);
    const kind = due.every((q) => q.unit === "RINs") ? "fuel credit" : due.every((q) => /Canada|Ontario/.test(q.region)) ? "Canadian" : due.some((q) => /Canada|Ontario/.test(q.region)) ? "" : "US";
    return `${due.length} ${kind} ${due.length === 1 ? "answer" : "answers"} due`.replace("  ", " ");
  };
  const many = ["Ten", "Eleven", "Twelve", "Thirteen", "Fourteen", "Fifteen", "Sixteen", "Seventeen", "Eighteen", "Nineteen", "Twenty"][data.questions.length - 10] ?? String(data.questions.length);
  const six = chapter(
    {
      id: "forecasts",
      kicker: "Forecasts",
      heading: "On the record / *before the answer.*",
      lede: "FORL keeps score against the real world. It forecast how hard refineries would run, how much oil and fuel would be in storage and how many renewable fuel credits would be earned, then filed every number before the answer was due.",
      card: {
        name: "From question to answer",
        from: "forecasts/wk0",
        body: `<ol class="track">${[
          ...rounds.map((on) => [day(on), `${data.filedOn(on).forecasts} forecasts registered, with ${data.filedOn(on).baselines} baselines`, "done"]),
          ["Each time", "DigiCert and freeTSA both timestamp every file, so a later edit would show", "done"],
          ...dates.map((iso) => [day(iso), dueOn(iso), "due"]),
        ]
          .map(([when, what, cls]) => `<li class="${cls}"><b>${when}</b><span>${what}</span></li>`)
          .join("")}</ol>`,
        foot: "Nobody can revise one now, including us",
      },
      stats: [
        [`${data.forecasts} forecasts`, "for the US, its regions and Canada", "board"],
        ["2 timestamps", "on each one, from separate authorities", "board"],
        ["19 levels", "in each forecast, from a 5% chance to a 95% one", "board"],
      ],
    },
    section(
      { id: "board", kicker: "The ledger", heading: `${many} forecasts, *one axis.*`, lede: "Each row shows FORL’s range against the range of a simple baseline, such as the same week or month last year. Beating that baseline is the test.", link: [`${repo}/tree/main/forecasts/wk0`, "Open the ledger"] },
      await show("forecast", forecast, { label: `${many} registered forecasts against their baselines`, hint: "Pick a row to see its shape.", tag: "real", note: "Built from public US and Canadian government statistics.", how: "Wide bars cover 90% of the forecast and thick bars the middle half. A bar that fades out at the edge runs past it. The curve smooths over the 19 registered levels, so read its shape and take the numbers from the table." }),
    ),
  );

  /* ---------- 7. Engine ---------- */
  const biggest = [...counted].sort((a, b) => b.tests - a.tests).slice(0, 8);
  const seven = chapter(
    {
      id: "engine",
      kicker: "The engine",
      heading: "Pure Rust, / *all the way down.*",
      lede: "Memory-safe from the assay to the agent’s shift, with whole numbers where money and matter are concerned. The code in this page is the code in the repository.",
      card: { name: "Tests by subject", from: "in the source today", body: bars(biggest.map((d) => ({ name: d.name, at: d.tests / biggest[0]!.tests, says: String(d.tests) }))), foot: `<b>${group(data.source.tests)}</b> tests in ${group(data.source.lines)} lines of Rust` },
      stats: [
        [`${data.examples} programs`, `to run with cargo, ${new Set(commands.map((c) => c.name)).size} of them right here`, "run"],
        [`${data.source.crates} crates`, "in one workspace, with no unsafe code", "run"],
        ["227 years", "of ideas, from Lavoisier’s balance to the AI gym", "lineage"],
      ],
    },
    section(
      { id: "run", kicker: "The examples", heading: "Run them here, *then on your machine.*", lede: "Seven of the project’s own programs, compiled without changes. Pick one and it runs in the page with the same arguments you’d type.", link: [`${repo}#readme`, "Open the README"] },
      `<div class="fig bare" data-fig="terminal">${terminal((first.stdout + first.stderr).trimEnd())}</div>`,
    ) +
      section(
        { id: "lineage", kicker: "Where it comes from", heading: "Good ideas, *finally under one roof.*", lede: "Refining gave the world some of its first linear programs. FORL puts eight of the ideas it was built on into one codebase, where they check each other.", link: [`${repo}/tree/main/crates`, "Browse the crates"] },
        `<ol class="lineage">${lineage.map(([when, who, idea, here, to]) => `<li><a href="#${to}"><b>${when}</b><h4>${who}</h4><p>${idea}</p><p class="ours">${icon("check")}<span>${here}</span></p></a></li>`).join("")}</ol>
<div class="asked"><h3>Fair questions</h3><div>${(
          [
            ["Who is it for?", "Planners and process engineers who want an answer they can check. Researchers and teachers who want a refinery they can open up. Teams building AI agents who want a job with real physics and real money in it."],
            ["How is it different from a planning model?", "A planning model takes yields as given. FORL carries the crude’s own atoms through the units, plans on top of that, and returns a proof with the answer. When something can’t run, it says which limit stopped it."],
            ["Can I check the answers myself?", "Yes. Each plan comes with dual prices that a separate checker verifies in exact fractions. Each run comes with a digest, so you can replay it on your own machine and compare."],
            ["Where does the data on this page come from?", "Crude assays from the US Department of Energy’s Strategic Petroleum Reserve and monthly price surveys from the Energy Information Administration. The refinery is a 100,000-barrel sample sized like a Gulf Coast plant, and the smaller puzzles use round sample numbers you can change."],
            ["What can an agent do, and what can’t it?", "It reads its gauges, asks for plans and files requests through a typed interface. Each kind of decision has a ceiling, and the decisions that law or safety gives to people stay with people."],
            ["What does it cost?", `Nothing. It’s open source under the MIT license with <a href="${repo}/blob/main/LICENSE">a rider</a>.`],
          ] as const
        )
          .map(([q, a]) => `<details><summary>${q}</summary><p>${a}</p></details>`)
          .join("")}</div></div>`,
      ),
  );

  const close = `<section class="last"><div class="wrap"><h2>${title("Run a refinery / *before lunch.*")}</h2><p class="lede">Clone it, run a program, and change a number to see what moves.</p><pre class="clone" tabindex="0" role="region" aria-label="Commands to run it yourself"><code><i>$</i> git clone ${repo}
<i>$</i> cd franken_oil_refining
<i>$</i> cargo run --locked -p forl-flowsheet --example crude_bids</code></pre><div class="cta"><a class="btn go" href="${repo}">${icon("star")}Star it on GitHub</a><a class="btn" href="#refinery">Beat the planner${icon("up")}</a></div></div></section>`;

  data.remember();
  return { body: opening + bench() + covers + tasks + one + two + three + four + five + six + seven + close, data: everything() };
}
