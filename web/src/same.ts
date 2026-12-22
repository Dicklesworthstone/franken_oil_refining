/**
 * Runs all of the 3D plant's physics in this Bun, in WebKit, in Firefox and in Chromium, long enough for each one's
 * compiler to finish its work, and compares 284 results bit by bit. One module must give one answer everywhere: an engine
 * once made the sky a tenth too bright. Run it with `bun run same` after `bun run motion`.
 */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium, firefox, webkit } from "playwright-core";
import * as physics from "../motion/dist/forl_web_motion.js";
import { hourAt, type Year } from "./hours";

const root = resolve(import.meta.dir, "..");
const dist = join(root, "motion/dist");
const year = JSON.parse(readFileSync(join(root, "data/weather.json"), "utf8")) as Year;
/** Ten hours from all over the year, two of them at dawn. */
const hours = [0, 756, 757, 3000, 4000, 5500, 5600, 6000, 7000, 8000].map((i) => {
  const h = hourAt(year, i);
  return [h.unix, h.celsius, h.dew, h.hpa, h.wind, h.from, h.cover, h.base, h.sight];
});

/** Runs inside whichever engine it is sent to, so it uses nothing from outside. One line for each thing asked. */
function exercise(m: typeof physics, hours: number[][]): string[] {
  const out: string[] = [];
  const say = (what: string, v: ArrayLike<number>) => {
    const bytes = new Uint8Array(Float64Array.from(v, (x) => (Number.isNaN(x) ? 0 : x)).buffer);
    let digest = 0x811c9dc5;
    for (const b of bytes) digest = Math.imul(digest ^ b, 0x01000193) >>> 0;
    out.push(`${what} ${digest.toString(16)}`);
  };
  const p = new m.Plant(20261222, new Float64Array([0, 13, -36, 40.5, 11, -9]));
  for (let i = 0; i < 12; i++) p.plant_tree(-40 + 7 * i, -30, 15 + i, 40, 30);
  p.set(1, 1, 1, 0.8, true);
  for (let round = 0; round < 4; round++) {
    for (const h of hours) {
      const [unix, c, dew, hpa, wind, from, cover, base, sight] = h as [number, number, number, number, number, number, number, number, number];
      const at = `at ${unix}, round ${round}`;
      say(`sky ${at}`, m.sky_of(unix, c, hpa, cover, base, sight));
      say(`wet slab ${at}`, [m.wet_slab(new Float64Array([unix - 3600, c, dew, hpa, wind, cover, 2, unix, c, dew, hpa, wind, cover, 0]))]);
      p.weather(c, dew, hpa, wind, from);
      say(`balance ${at}`, p.balance());
      for (let i = 0; i < 20; i++) p.step(1 / 60, 63, 0.125, 1 / 60, 0.125, 4);
      say(`machines ${at}`, p.pose());
      say(`plume ${at}`, p.plume());
      say(`lumps ${at}`, p.lumps());
      say(`furnace ${at}`, p.furnace());
    }
    say(`checks, round ${round}`, Array.from(m.check_table(), (c) => c.charCodeAt(0)));
  }
  return out;
}

const server = Bun.serve({
  port: 0,
  fetch(request) {
    const { pathname } = new URL(request.url);
    if (pathname === "/") return new Response("<!doctype html><title>physics</title>", { headers: { "content-type": "text/html" } });
    return /^\/forl_web_motion(_bg\.wasm|\.js)$/.test(pathname) ? new Response(Bun.file(dist + pathname)) : new Response("not found", { status: 404 });
  },
});
physics.initSync({ module: readFileSync(join(dist, "forl_web_motion_bg.wasm")) });
const work = `(async () => {
  const m = await import("/forl_web_motion.js");
  await m.default({ module_or_path: "/forl_web_motion_bg.wasm" });
  return (${exercise.toString()})(m, ${JSON.stringify(hours)});
})()`;
const browsers = Promise.all(
  Object.entries({ WebKit: webkit, Firefox: firefox, Chromium: chromium }).map(async ([name, kind]): Promise<[string, string[]]> => {
    const browser = await kind.launch();
    const page = await browser.newPage();
    await page.goto(`http://localhost:${server.port}/`);
    const list = (await page.evaluate(work)) as string[];
    await browser.close();
    return [`${name} ${browser.version()}`, list];
  }),
);
const want = exercise(physics, hours);
let wrong = 0;
for (const [name, list] of await browsers) {
  const off = want.filter((line, i) => line !== list[i]);
  wrong += off.length;
  console.log(`${name}: ${list.length - off.length} of ${want.length} results are the same as Bun ${Bun.version}'s${off.length ? `. These are not: ${off.slice(0, 8).join("; ")}` : ""}`);
}
server.stop(true);
process.exit(wrong ? 1 : 0);
