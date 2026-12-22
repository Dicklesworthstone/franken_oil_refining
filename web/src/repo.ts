/**
 * The repository as it was last pushed: crates, registries and forecasts. The page describes what anyone can read on
 * GitHub, so neither unfinished files in this checkout nor commits still being tested reach it. A clone without that
 * branch reads its last commit. Where there is no git, as in a copy on a build host, the files on disk are read.
 */
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../..");
const PARTS = ["crates", "registries", "forecasts"];

function committed(): Map<string, string> | null {
  const git = (args: string[], stdin?: string) => Bun.spawnSync(["git", "-C", root, ...args], { stdin: stdin === undefined ? "ignore" : Buffer.from(stdin), stderr: "ignore" });
  const pushed = git(["rev-parse", "--verify", "--quiet", "origin/main"]);
  const commit = pushed.success ? pushed.stdout.toString().trim() : "HEAD";
  const listed = git(["ls-tree", "-r", "-z", "--name-only", commit, "--", ...PARTS]);
  if (!listed.success) return null;
  const paths = listed.stdout.toString().split("\0").filter(Boolean);
  const all = git(["cat-file", "--batch"], paths.map((p) => `${commit}:${p}\n`).join("")).stdout;
  const files = new Map<string, string>();
  let at = 0;
  for (const path of paths) {
    // Each file comes as a line with its size, its bytes, and a newline.
    const end = all.indexOf(10, at);
    const size = Number(all.subarray(at, end).toString().split(" ")[2]);
    if (!Number.isInteger(size)) throw Error(`git did not give ${path}`);
    files.set(path, all.subarray(end + 1, end + 1 + size).toString("utf8"));
    at = end + 1 + size + 1;
  }
  return files;
}
const files =
  committed() ??
  new Map(
    PARTS.flatMap((part) =>
      (readdirSync(join(root, part), { recursive: true, withFileTypes: true }))
        .filter((f) => f.isFile() && !f.parentPath.includes("/target"))
        .map((f): [string, string] => [join(f.parentPath, f.name).slice(root.length + 1), readFileSync(join(f.parentPath, f.name), "utf8")]),
    ),
  );

export const has = (path: string) => files.has(path);
export function text(path: string): string {
  const t = files.get(path);
  if (t === undefined) throw Error(`The published repository has no ${path}`);
  return t;
}
/** The files in a folder and below it. */
export const under = (dir: string) => [...files.keys()].filter((p) => p.startsWith(`${dir}/`));
