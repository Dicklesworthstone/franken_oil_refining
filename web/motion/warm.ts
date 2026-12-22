/**
 * Two things take a while before they look like themselves, so the physics does them ahead of time and saves how they
 * end. `bun motion/warm.ts furnace` lights the sulfur furnace cold and burns it until it is hot from end to end
 * (src/furnace.bin). `bun motion/warm.ts pile` pours the sulfur heap and lets it settle (src/pile.bin). Run them after
 * a change to src/flame.rs or src/sulfur.rs, with that change built into motion/dist/, and then build the physics again.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { initSync, pack_heap, warm_furnace } from "./dist/forl_web_motion.js";

initSync({ module: readFileSync(join(import.meta.dir, "dist/forl_web_motion_bg.wasm")) });
const [what, count] = [process.argv[2], Number(process.argv[3] ?? 0)];
const started = performance.now();
if (what !== "furnace" && what !== "pile") throw Error("furnace or pile?");
const state = what === "pile" ? pack_heap(count || 6000) : warm_furnace(count || 9000);
writeFileSync(join(import.meta.dir, `src/${what}.bin`), state);
console.log(`src/${what}.bin: ${state.length} bytes in ${((performance.now() - started) / 1000).toFixed(1)} s`);
