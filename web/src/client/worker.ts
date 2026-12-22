/** Runs the engines off the main thread, so a slow solve never stalls a slider. */
import { run } from "./wasi";

export interface Job {
  id: number;
  url: string;
  args?: string[];
  stdin?: string;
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

addEventListener("message", async ({ data }: MessageEvent<Job>) => {
  let done: Done;
  try {
    const r = await run(await load(data.url), { args: data.args, stdin: data.stdin });
    done = { id: data.id, code: r.code, stdout: new TextDecoder().decode(r.stdout), stderr: r.stderr, ms: r.ms };
  } catch (error) {
    done = { id: data.id, code: -1, stdout: "", stderr: "", ms: 0, failed: String(error) };
  }
  postMessage(done);
});
