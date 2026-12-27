/**
 * The page's side of the engines. `call` sends one JSON request to forl-web; `program` runs one of the
 * README's example programs with real command-line arguments. Both are FORL's own Rust, compiled to WebAssembly.
 */
import type { Call, Reply } from "../figure";
import { answered, asked, HOURS, past } from "../month";
import type { Done, Job } from "./worker";

declare const WORKER_URL: string;
declare const WASM: Record<string, string>;
declare const HOURS_URL: string;
declare const PROOFS_URL: string;

/** The first worker answers the page. The others play months, so that nothing on the page waits for one and the parts of a proof run side by side. */
const workers: (Worker | undefined)[] = [];
let next = 1;
const waiting = new Map<number, (d: Done) => void>();

function post(job: Omit<Job, "id">, at = 0): Promise<Done> {
  let worker = workers[at];
  if (!worker) {
    workers[at] = worker = new Worker(WORKER_URL, { type: "module" });
    worker.addEventListener("message", ({ data }: MessageEvent<Done>) => {
      waiting.get(data.id)?.(data);
      waiting.delete(data.id);
    });
    worker.addEventListener("error", () => {
      for (const [id, done] of waiting) done({ id, code: -1, stdout: "", stderr: "", ms: 0, failed: "The worker did not start" });
      waiting.clear();
      workers[at] = undefined;
    });
  }
  const id = next++;
  return new Promise((resolve) => {
    waiting.set(id, resolve);
    worker!.postMessage({ id, ...job });
  });
}

/** Milliseconds the engine has worked, and how many requests it has answered. */
let spent = 0;
let runs = 0;
/** Starts counting; the function it returns gives the engine's own time since, or nothing if every answer was already known. */
export function stopwatch() {
  const [from, before] = [spent, runs];
  return () => (runs === before ? undefined : spent - from);
}

/** The one answer that comes from no engine. The program that gives it and the lines that it reads are fetched when somebody asks. */
async function second(month: number) {
  const [{ answer }, lines] = await Promise.all([import("../second"), fetch(PROOFS_URL)]);
  if (!lines.ok) throw Error(`${PROOFS_URL} answered ${lines.status}`);
  return answer(await lines.text(), month);
}

/** The worker for a play or for a part of a proof. One core stays free for the page, and where there are few of them the parts take turns. */
const seat = (part = 0) => 1 + (part % Math.max(1, (navigator.hardwareConcurrency || 4) - 1));
const MONTH = () => ({ url: WASM.refinery_month!, files: { [HOURS]: HOURS_URL } });

/** How often somebody has asked for a play that was not known yet. */
let plays = 0;
/**
 * Plays the months that the first press will most likely ask for, one after the other, until somebody asks for another one. Their answers are then there at once, and the browser has
 * compiled the program better by the time it plays the next. If one fails, the press tries again and says so.
 */
export async function ahead(requests: Parameters<typeof asked>[0][]) {
  const before = plays;
  for (const request of requests) {
    if (plays > before) return;
    await answer("month", request).catch(() => {});
  }
}

const cache = new Map<string, Promise<Reply>>();
export const call: Call = (op, request = {}) => answer(op, request, () => plays++);
const answer = (op: string, request: Record<string, unknown>, isNew = () => {}) => {
  if (op === "proof") return second(request.month as number);
  const stdin = JSON.stringify({ op, ...request });
  let reply = cache.get(stdin);
  if (!reply) {
    if (op === "month") isNew();
    const month = op === "month" ? asked(request as Parameters<typeof asked>[0]) : op === "history" ? past() : undefined;
    const done = month ? post({ ...MONTH(), ...month }, seat(request.part as number | undefined)) : post({ url: WASM["forl-web"]!, stdin });
    reply = done.then((d) => {
      if (d.failed) throw Error(d.failed);
      spent += d.ms;
      runs++;
      return { ...(month ? answered(d) : JSON.parse(d.stdout)), ms: d.ms } as Reply;
    });
    reply.catch(() => cache.delete(stdin));
    cache.set(stdin, reply);
  }
  return reply;
};

export const program = (name: string, args: string[]) => post({ url: WASM[name]!, args });
