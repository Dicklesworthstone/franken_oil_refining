/**
 * The page's side of the engines. `call` sends one JSON request to forl-web; `program` runs one of the
 * README's example programs with real command-line arguments. Both are FORL's own Rust, compiled to WebAssembly.
 */
import type { Call, Reply } from "../figure";
import type { Done, Job } from "./worker";

declare const WORKER_URL: string;
declare const WASM: Record<string, string>;

let worker: Worker | undefined;
let next = 1;
const waiting = new Map<number, (d: Done) => void>();

function post(job: Omit<Job, "id">): Promise<Done> {
  if (!worker) {
    worker = new Worker(WORKER_URL, { type: "module" });
    worker.addEventListener("message", ({ data }: MessageEvent<Done>) => {
      waiting.get(data.id)?.(data);
      waiting.delete(data.id);
    });
    worker.addEventListener("error", () => {
      for (const [id, done] of waiting) done({ id, code: -1, stdout: "", stderr: "", ms: 0, failed: "The worker did not start" });
      waiting.clear();
      worker = undefined;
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

const cache = new Map<string, Promise<Reply>>();
export const call: Call = (op, request = {}) => {
  const stdin = JSON.stringify({ op, ...request });
  let reply = cache.get(stdin);
  if (!reply) {
    reply = post({ url: WASM["forl-web"]!, stdin }).then((d) => {
      if (d.failed) throw Error(d.failed);
      spent += d.ms;
      runs++;
      return { ...JSON.parse(d.stdout), ms: d.ms } as Reply;
    });
    reply.catch(() => cache.delete(stdin));
    cache.set(stdin, reply);
  }
  return reply;
};

export const program = (name: string, args: string[]) => post({ url: WASM[name]!, args });
