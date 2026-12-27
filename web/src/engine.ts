/** Runs the same WebAssembly programs at build time that the page runs in the browser. */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { run } from "./client/wasi";
import type { Call, Reply } from "./figure";
import { answered, asked, HOURS, past } from "./month";
import { answer, PROOFS } from "./second";

export const dist = resolve(import.meta.dir, "../engine/dist");
export const names = ["forl-web", "assay_value", "crude_bids", "refinery_plan", "l0_conversion", "hydroprocessing_sulfur", "decided_dispatch", "coker_campaign", "concurrent_dispatch", "blend_recipe", "fcc_regenerator", "refinery_month"];
export const hours = resolve(import.meta.dir, "../data", HOURS);
export const proofs = resolve(import.meta.dir, "../data", PROOFS);
const modules = new Map<string, WebAssembly.Module>();
const load = (name: string) => {
  if (!modules.has(name)) modules.set(name, new WebAssembly.Module(readFileSync(join(dist, `${name}.wasm`))));
  return modules.get(name)!;
};
export async function program(name: string, args: string[] = []) {
  const r = await run(load(name), { args });
  return { ...r, stdout: new TextDecoder().decode(r.stdout) };
}
/** One month at the refinery, from the same kept hours that the page fetches. */
export const month = (request: Parameters<typeof asked>[0], settled?: Uint8Array) => fromHours(asked(request), settled);
async function fromHours(job: ReturnType<typeof asked>, settled: Uint8Array = new Uint8Array(readFileSync(hours))) {
  const r = await run(load("refinery_month"), { ...job, files: new Map([[HOURS, settled]]) });
  return { ...r, stdout: new TextDecoder().decode(r.stdout) };
}
export const call: Call = async (op, request = {}) => {
  if (op === "proof") return answer(readFileSync(proofs, "utf8"), request.month as number);
  if (op === "history") return answered(await fromHours(past()));
  if (op === "month") return answered(await month(request as Parameters<typeof asked>[0]));
  const r = await run(load("forl-web"), { stdin: JSON.stringify({ op, ...request }) });
  if (r.code !== 0) throw Error(`forl-web ${op} exited ${r.code}: ${r.stderr}`);
  return JSON.parse(new TextDecoder().decode(r.stdout)) as Reply;
};
