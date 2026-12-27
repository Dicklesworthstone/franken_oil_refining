/** Runs the engines off the main thread, so a slow solve never stalls a slider. */
import { run } from "./wasi";

export interface Job {
  id: number;
  url: string;
  args?: string[];
  stdin?: string;
  /** Files the program may read, each under its name in /data, with the address it comes from. */
  files?: Record<string, string>;
  /** Fetch and compile only, so that the first run does not wait for the network. */
  ahead?: true;
}
export interface Done {
  id: number;
  code: number;
  stdout: string;
  stderr: string;
  ms: number;
  failed?: string;
}

const modules = new Map<string, Promise<WebAssembly.Module>>();
function load(url: string) {
  let module = modules.get(url);
  if (!module) {
    module = fetch(url).then((r) => {
      if (!r.ok) throw Error(`${url} answered ${r.status}`);
      return r.headers.get("content-type")?.startsWith("application/wasm")
        ? WebAssembly.compileStreaming(r)
        : r.arrayBuffer().then((b) => WebAssembly.compile(b));
    });
    module.catch(() => modules.delete(url));
    modules.set(url, module);
  }
  return module;
}

const texts = new Map<string, Promise<Uint8Array>>();
function text(url: string) {
  let bytes = texts.get(url);
  if (!bytes) {
    bytes = fetch(url).then(async (r) => {
      if (!r.ok) throw Error(`${url} answered ${r.status}`);
      return new Uint8Array(await r.arrayBuffer());
    });
    bytes.catch(() => texts.delete(url));
    texts.set(url, bytes);
  }
  return bytes;
}

addEventListener("message", async ({ data }: MessageEvent<Job>) => {
  let done: Done;
  try {
    const [module, ...held] = await Promise.all([load(data.url), ...Object.entries(data.files ?? {}).map(async ([name, url]) => [name, await text(url)] as const)]);
    if (data.ahead) return postMessage({ id: data.id, code: 0, stdout: "", stderr: "", ms: 0 } satisfies Done);
    const r = await run(module, { args: data.args, stdin: data.stdin, files: new Map(held) });
    done = { id: data.id, code: r.code, stdout: new TextDecoder().decode(r.stdout), stderr: r.stderr, ms: r.ms };
  } catch (error) {
    done = { id: data.id, code: -1, stdout: "", stderr: "", ms: 0, failed: String(error) };
  }
  postMessage(done);
});
