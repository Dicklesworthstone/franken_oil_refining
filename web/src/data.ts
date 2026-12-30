/**
 * What the page says about the project, read from the repository as last pushed when the site is built: refusals,
 * decisions, crates, milestones and forecasts from their registries, and the maps from the engine itself. Nothing here is
 * typed in twice.
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { call, dist } from "./engine";
import type { Call, Reply } from "./figure";
import { standard, type Crude } from "./figures/barrel";
import { ledger } from "./figures/fates";
import { oil, storage, type OilMap, type StorageEdges } from "./figures/grids";
import { has, text, under } from "./repo";

const web = resolve(import.meta.dir, "..");
const registry = (name: string) => Bun.TOML.parse(text(`registries/${name}.toml`)) as any;
const hash = (data: string | Uint8Array) => Bun.hash(data).toString(16).padStart(16, "0").slice(0, 12);

/* ---------- The engine, remembered between builds ---------- */
/** The maps ask for hundreds of plans. A reply is kept under the engine's own hash, so a new engine is always asked again. */
const kept = join(web, ".cache", `replies-${hash(readFileSync(join(dist, "forl-web.wasm")))}.json`);
const replies = new Map<string, Reply>(existsSync(kept) ? Object.entries(JSON.parse(readFileSync(kept, "utf8"))) : []);
const before = replies.size;
export const ask: Call = async (op, request = {}) => {
  const key = JSON.stringify({ op, ...request });
  if (!replies.has(key)) replies.set(key, await call(op, request));
  return replies.get(key)!;
};
export function remember() {
  if (replies.size === before) return;
  mkdirSync(join(web, ".cache"), { recursive: true });
  writeFileSync(kept, JSON.stringify(Object.fromEntries(replies)));
}

/* ---------- Maps ---------- */
export async function oilMap(steam_umol: number): Promise<OilMap> {
  const sulfur: number[] = [];
  const nitrogen: number[] = [];
  for (const oxygen_umol of oil.air)
    for (const hydrogen_umol of oil.hydrogen) {
      const r = await ask("sulfur", { hydrogen_umol, steam_umol, oxygen_umol });
      if (r.refused) throw Error(`The operating map meets a refusal at ${hydrogen_umol}, ${steam_umol}, ${oxygen_umol}`);
      sulfur.push(oil.tenths(ledger(r).out.sulfur, BigInt(r.charged_s_nmol)));
      nitrogen.push(oil.tenths(BigInt(r.charged_n_nmol) - BigInt(r.oil_n_nmol), BigInt(r.charged_n_nmol)));
    }
  return { steam_umol, sulfur, nitrogen };
}
/** The two lines on the storage map: the least hydrogen that changes the plan, and the storage cost that ends the purchase. */
export async function storageEdges(): Promise<StorageEdges> {
  const at = async (hydrogen_tenths_mol: number, carry_micro_usd: number) => {
    const r = await ask("plan", { hydrogen_tenths_mol, carry_micro_usd });
    return storage.choose(r);
  };
  const [h0, h1] = storage.hydrogen;
  let hydrogen = h0;
  while (hydrogen <= h1 && (await at(hydrogen, 0)) !== "deep") hydrogen++;
  let [buys, passes] = storage.carry as [number, number];
  if ((await at(h0, buys)) !== "hold" || (await at(h0, passes)) !== "pass") throw Error("The storage map no longer has its three regions");
  while (passes - buys > 10) {
    const mid = Math.round((buys + passes) / 20) * 10;
    if ((await at(h0, mid)) === "hold") buys = mid;
    else passes = mid;
  }
  return { hydrogen, carry: passes };
}

/* ---------- Refusals ---------- */
export interface Refusal {
  code: number;
  key: string;
  group: string;
  fix: string;
}
const crateNames = new Set(under("crates").map((p) => p.split("/")[1]!).filter((n) => n.startsWith("forl-")));
const fixes: Record<string, (f: any) => string> = {
  None: (f) => f.why.replace(/\s*\((?:§|INV|INC|R-|App)[^)]*\)/g, "").replace(/§\S+ /g, ""),
  FixBasisMap: () => "Correct the map between bases so that it conserves",
  RaiseWorkBudget: () => "Allow more work, or ask an easier question",
  NarrowDomain: () => "Come back inside the limit",
  SupplyInput: (f) => `Supply the missing ${f.field.replaceAll("_", " ")}`,
  AddMeasurement: () => "Take the measurement that would settle it",
  RegisterStudy: () => "Register a study large enough to answer the question",
  AttachAdmissibleClaimOrRemoveDecisiveness: () => "Attach evidence that is allowed to decide this, or stop letting it decide",
  OpenReconCase: () => "Open a reconciliation case and resolve it",
  ResolveOrAcknowledgeGap: () => "Close the gap, or have a reviewer acknowledge it",
  ObtainGrant: () => "Get a grant that covers this action",
  HumanAct: (f) => (f.act.startsWith("HA-") ? "A named person has to do this" : f.act),
  RunSimulation: () => "Do a dry run first",
  Reanchor: () => "Reload the current version and try again",
  ObtainRights: () => "Get the right to use this data",
  RerunOnAdmittedCatalogue: () => "Run it again on the admitted set",
  NarrowClaim: () => "Claim less",
  UseAttestedOsEntropy: () => "Draw the seed from the operating system’s attested source",
  UseAdmittedPin: () => "Use the admitted version",
  ResolveEffectFirst: () => "Find out what the first attempt did before trying again",
  SourceBinaryInteraction: () => "Find a source for the pair’s interaction data",
  DeclarePrecedence: () => "Say which event goes first",
};
export const refusals: Refusal[] = registry("refusals").refusal.map((r: any) => {
  const fix = fixes[r.fix.kind];
  if (!fix) throw Error(`Refusal ${r.code} has a remedy this page can't put in words: ${r.fix.kind}`);
  const words = fix(r.fix);
  return {
    code: r.code,
    key: r.key,
    group: r.class,
    fix: words[0]!.toUpperCase() + words.slice(1),
  };
});

/* ---------- Decisions and the acts kept for people ---------- */
export interface Decision {
  id: string;
  rev: number | null;
  sev: number;
  /** none, A1, A2, draft, A3, A4 or books, as the registry's ceiling reads. */
  level: string;
  acts: string[];
}
/** Registry terms of art, in words a reader from outside a refinery knows. */
const plain: Record<string, string> = {
  "MOC authorization": "Authorizing the change",
  "MOC authority": "whoever owns changes",
  "MOOC certification": "Certifying the staffing change",
  "MI authority": "whoever owns inspection",
  "PSSR team": "the startup review team",
  "GHGRP report certification": "Certifying the greenhouse-gas report",
  "RMP certification": "Certifying the risk management plan",
  "RFS report and annual compliance demonstration": "The renewable-fuel report and yearly compliance filing",
  "DoA holder for the tier": "the approver for that amount",
  "named ATS operator": "a named operator",
  "board approval of appropriations above the DoA tier, acquisitions, divestitures, closures and conversions": "Approving large projects, deals and closures",
};
const actNames = new Map<string, { act: string; role: string }>(registry("human_acts").act.map((a: any) => [a.id, a]));
export const acts = [...actNames.values()];
export const decisions: Decision[] = registry("decision_classes").class.map((c: any) => {
  const { kind, level, high, sev1 } = c.ceiling;
  const at = { none: "none", barred: "none", level, range: high, by_sev: sev1, draft: "draft", fa_profile: "books" }[kind as string];
  if (!at) throw Error(`${c.id} has a ceiling this page can't draw: ${kind}`);
  return {
    id: c.id,
    rev: /^REV\d$/.test(c.rev.worst) ? Number(c.rev.worst.slice(3)) : null,
    sev: Number(c.sev.worst.slice(3)),
    level: at,
    acts: c.acts.map((id: string) => {
      const a = actNames.get(id);
      if (!a) throw Error(`${c.id} names an act that is not registered: ${id}`);
      const act = a.act.replace(/`[^`]*`/g, "").replace(/\s*\([^)]*\)\s*$/, "").replace(/\(\s*is false by type\)/, "");
      return [act, a.role.replace(/\s*\[U\]/, "")].map((s) => plain[s.trim()] ?? s.trim()).join("|");
    }),
  };
});

/* ---------- Programs ---------- */
/** Example programs anyone can run with cargo. */
export const examples = under("crates").filter((p) => /^crates\/forl-[^/]+\/examples\/[^/]+\.rs$/.test(p)).length;

/* ---------- Forecasts, from the registered files ---------- */
export interface Question {
  name: string;
  region: string;
  measure: string;
  unit: string;
  due: string;
  recorded: string;
  digest: string;
  /** Quantiles from 5% to 95%, in steps of 5. */
  forecast: number[];
  baseline: { kind: string; values: number[] };
}
export const registered = new Map(under("forecasts/wk0/registrations").filter((p) => p.endsWith(".json")).map((p) => [`blake3:${p.split("/").at(-1)!.slice(0, -5)}`, JSON.parse(text(p))]));
/** Each region as a name, and as it reads after a verb. */
const regions: Record<string, [string, string]> = {
  "PADD 1": ["East Coast", "on the East Coast"],
  "PADD 2": ["Midwest", "in the Midwest"],
  "PADD 3": ["Gulf Coast", "on the Gulf Coast"],
  "PADD 4": ["Rockies", "in the Rockies"],
  "PADD 5": ["West Coast", "on the West Coast"],
  Ontario: ["Ontario", "in Ontario"],
  "Quebec & Eastern Canada": ["Eastern Canada", "in Quebec and eastern Canada"],
  "Western Canada": ["Western Canada", "in western Canada"],
  US: ["US", "in the US"],
};
/** The kinds of renewable fuel credit (RIN) by the fuels that earn them. */
const credits: Record<string, string> = { D4: "biomass-based diesel", D5: "other advanced biofuels", D6: "ethanol and other conventional renewable fuels" };
const baselines: Record<string, string> = { SeasonalNaive: "same week last year", Persistence: "same as the last reading" };
function measure(q: { quantity: string; region: string }, series: { instance: string; propkey: string; series: string }) {
  const when = series.instance;
  if (series.propkey === "rin_generation") {
    const fuel = credits[series.series];
    if (!fuel) throw Error(`The page has no words for credits of the kind ${series.series}`);
    const month = new Date(`${when.replace("month ", "")}-01T00:00Z`).toLocaleDateString("en-US", { month: "long", year: "numeric", timeZone: "UTC" });
    return { short: `${series.series} fuel credits`, long: `How many US renewable fuel credits go to ${fuel} in ${month}?` };
  }
  const where = regions[q.region]![1];
  const week = when.match(/week ending (\S+)/)?.[1];
  const dated = week ? `on ${new Date(week).toLocaleDateString("en-US", { day: "numeric", month: "long", timeZone: "UTC" })}` : when;
  const stock = q.quantity.match(/^ending stocks (?:of total |of |excluding SPR of )(.+)$/)?.[1];
  if (stock) return { short: `${stock.replace(" fuel oil", "").replace(" oil", "")} stocks`, long: `How many barrels of ${stock.replace("distillate fuel oil", "diesel and heating oil")} were in storage ${where} ${dated}?` };
  return { short: "refinery use", long: `How hard did refineries ${where} run in the week to ${week ? dated.slice(3) : when}, as a share of capacity?` };
}
const levels = Array.from({ length: 19 }, (_, i) => (0.05 * (i + 1)).toFixed(2)).join();
const filed = [...registered].filter(([, d]) => d.segment.role === "forecast");
/** Every forecast on record, older rounds included. */
export const forecasts = filed.length;
/** How many forecasts and baselines were registered on a day, such as 2026-11-30. */
export const filedOn = (date: string) => {
  const all = [...registered.values()].filter((d) => d.recorded.startsWith(date));
  const ours = all.filter((d) => d.segment.role === "forecast").length;
  return { forecasts: ours, baselines: all.length - ours };
};
/** A question comes back every week or month; the board shows its newest forecast. */
const newest = new Map<string, [string, any]>();
for (const [digest, d] of filed) {
  const key = `${d.target_series.family}|${d.target_series.series}`;
  const known = newest.get(key);
  if (!known || known[1].recorded < d.recorded) newest.set(key, [digest, d]);
}
export const questions: Question[] = [...newest.values()]
  .map(([digest, d]) => {
    const base = registered.get(d.baseline.registrations[d.baseline.primary]);
    if (!base) throw Error(`${digest} names a baseline that is not registered`);
    if (d.dist.levels.join() !== levels || base.dist.levels.join() !== levels) throw Error(`${digest} or its baseline uses other quantiles`);
    const words = measure(d.quantity, d.target_series);
    return {
      name: words.short,
      region: regions[d.quantity.region]![0],
      measure: words.long,
      unit: d.quantity.unit,
      due: d.release_due,
      recorded: d.recorded,
      digest,
      forecast: d.dist.values.map(Number),
      baseline: { kind: baselines[d.baseline.primary]!.replace("week", d.quantity.aggregation === "monthly" ? "month" : "week"), values: base.dist.values.map(Number) },
    };
  })
  .sort((a, b) => b.unit.localeCompare(a.unit) || a.name.localeCompare(b.name) || a.region.localeCompare(b.region));

/* ---------- Real crude, real prices ---------- */
const table = (name: string) => JSON.parse(readFileSync(join(web, "data", `${name}.json`), "utf8"));
/** The eight crudes, each with its barrel already distilled by the engine at the standard cutpoints. */
export async function crudes(): Promise<Crude[]> {
  return Promise.all(
    table("assays").crudes.map(async (c: any) => {
      const r = await ask("barrel", { crude: c.id, ...standard });
      if (!r.ok || r.refused || !r.exact) throw Error(`${c.id} did not distill: ${r.error ?? r.refused?.why ?? "atoms are missing"}`);
      return {
        id: c.id,
        site: c.site,
        kind: c.kind,
        api: Number(c.api),
        sulfur: Number(c.sulfur),
        year: new Date(`${c.reported}T00:00Z`).toLocaleDateString("en-US", { month: "short", year: "numeric", timeZone: "UTC" }),
        parts: r.products.map((p: any) => Math.round(p.microbarrels / 1000)),
      };
    }),
  );
}
const months: string[][] = table("prices").months;
const crude = months.map((d) => Number(d[1]));
/** The planner opens on this month, when sour crude was cheap. */
const opens = months.findIndex((d) => d[0] === "2012-06");
/** Fuels are in dollars a barrel here, and `low` and `high` are the crude's. */
export const market = { count: months.length, at: opens, month: months[opens]![0]!, wti: crude[opens]!, diesel: Number(months[opens]![3]) * 42, low: Math.round(Math.min(...crude)), high: Math.round(Math.max(...crude)) };

/* ---------- The source, counted ---------- */
function rust(path: string): { lines: number; tests: number } {
  const at = `crates/${path}`;
  const files = has(at) ? [at] : under(at).filter((f) => f.endsWith(".rs"));
  if (!files.length) throw Error(`No Rust source at ${at}`);
  return files.reduce(
    (n, f) => {
      const code = text(f);
      return { lines: n.lines + code.split("\n").length - 1, tests: n.tests + (code.match(/^\s*#\[test\]/gm)?.length ?? 0) };
    },
    { lines: 0, tests: 0 },
  );
}
const add = (all: { lines: number; tests: number }[]) => all.reduce((n, c) => ({ lines: n.lines + c.lines, tests: n.tests + c.tests }), { lines: 0, tests: 0 });
export const source = { crates: crateNames.size, ...add([...crateNames].map(rust)) };
/** Adds up a domain's crates, and its unit models and test files, each with whatever sits in a folder of the same name. */
export const measured = (o: { crates?: string[]; units?: string[]; tests?: string }) =>
  add([
    ...(o.crates ?? []).map((c) => rust(`forl-${c}`)),
    ...[...(o.units ?? []).map((u) => `src/${u}`), ...(o.tests?.split(" ") ?? []).map((t) => `tests/${t}`)].flatMap((path) => {
      const found = [`${path}.rs`, path].map((p) => `forl-unitops/${p}`).filter((p) => has(`crates/${p}`) || under(`crates/${p}`).length);
      if (!found.length) throw Error(`The capability map names ${path}, which forl-unitops doesn't have`);
      return found.map(rust);
    }),
  ]);
