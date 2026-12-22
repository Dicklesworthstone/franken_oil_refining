/** Holds `TWIN.md` to the physics that it describes. */
import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { filled, path } from "./manual";

const text = readFileSync(path, "utf8");
test("every table of TWIN.md is what the physics says now; if not, run `bun run twin`", () => {
  expect(filled(text)).toBe(text);
});
test("every file that TWIN.md names is there", () => {
  const web = resolve(import.meta.dir, "..");
  const named = [...text.matchAll(/`((?:src|data|motion)\/[\w./-]+|\w+\.rs)`/g)].map((m) => m[1]!);
  expect(named.length).toBeGreaterThan(20);
  for (const n of named) expect([n, existsSync(join(web, n.endsWith(".rs") && !n.includes("/") ? `motion/src/${n}` : n))]).toEqual([n, true]);
});
