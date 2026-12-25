/** The plant's own worker: it draws up the 3D models, and it runs the machines' physics. */
import init, { black_body, fan_blade, gear_facts, furnace_size, gear_outline, guide_facts, Plant, first_hour, sky_of, wet_slab } from "../../motion/dist/forl_web_motion.js";
import { Kit } from "../plant3d/kit";
import { blower, bundle, compressor, cooler, cracker, crudeTower, fired, furnace, gasPlant, reactors, steamTurbine, stockpile, type Machine } from "../plant3d/machines";
import { draft, places, rooted } from "./draft";
import type { Hour } from "../hours";
import { SHOWS, type Drawn, type Facts, type Moved, type Order, type Weathered } from "./motion";

let plant: Plant | undefined;
let known: Facts | undefined;
let wanted: { to: number[]; running: boolean } | undefined;

/** Work that follows an answer, once the answer is on its way. */
let later: (() => void) | undefined;
/** The hour that the plant should stand in, unless it is the one that it starts in. */
let hour: Hour | undefined;
let loading: Promise<unknown> | undefined;
let starting: Promise<void> | undefined;
/** The module alone, which the sky needs before there is a plant under it. */
const load = (wasm: string) => (loading ??= init({ module_or_path: wasm }));
/** Lets things settle before anyone looks: the wind and the steam, and at the start the machines too. */
const settle = (p: Plant, shows: number, steps: number) => {
  for (let i = 0; i < steps; i++) p.step(1 / 30, shows, 1, 0.02, 1, 0);
};
const weathered = (p: Plant, h: Hour) => p.weather(h.celsius, h.dew, h.hpa, h.wind, h.from);

async function start(wasm: string) {
  await load(wasm);
  const p = new Plant(20261222, new Float64Array(places()));
  for (const t of rooted()) p.plant_tree(t.x, t.z, t.height, t.trunk, t.area);
  plant = p;
  if (wanted) tell(wanted.to, wanted.running);
  if (hour) weathered(p, hour);
  // The steam and the trees go through their time at once. The windsock, the fans and the belt need three seconds to settle, and the sulfur on it twenty.
  p.blow(33);
  settle(p, SHOWS.site | SHOWS.sulfur | SHOWS.cooler, 90);
  settle(p, SHOWS.sulfur, 510);
  for (let i = 0; i < 60; i++) p.step(1 / 60, SHOWS.compressor, 1, 0.02, 1, 0);
  const size = furnace_size();
  known = { wheel: gear_outline(0, 9), pinion: gear_outline(1, 9), gears: gear_facts(), guides: guide_facts(), blade: fan_blade(), furnace: size, glow: black_body(size[5]!, size[6]!, 256) };
}
/** Once the first machine is on show, the cooler's air is blown through in the time this worker has to spare. */
let filling = false;
function spare() {
  if (plant!.fill_cooler()) setTimeout(spare, 2);
}
async function answer(order: Order): Promise<unknown> {
  if (order.kind === "yard") return draft(order.light);
  if (order.kind === "facts") {
    await (starting ??= start(order.wasm));
    // The page gets a copy: what is sent away is gone from here, and the machines are cut from these.
    return structuredClone(known);
  }
  if (order.kind === "hour") {
    await load(order.wasm);
    const { hour: h, before } = order.of;
    const reply: Weathered = { sky: sky_of(h.unix, h.celsius, h.hpa, h.cover, h.base, h.sight), wet: wet_slab(new Float64Array(before)) };
    if (hour || h.unix !== first_hour()) {
      hour = h;
      // The sky goes out at once. The steam and the trees then go through their first 36 seconds in the new air. A slow phone shows the last of them.
      if (plant) later = () => {
        weathered(plant!, h);
        const until = performance.now() + 400;
        for (let i = 0; i < 12 && performance.now() < until; i++) plant!.blow(3);
      };
    }
    return reply;
  }
  if (order.kind === "balance") {
    await starting;
    return plant!.balance();
  }
  if (order.kind === "machine") return drawn(order.name, order.detail, order.known);
  if (order.kind === "aired") return undefined;
  if (order.kind === "set") {
    wanted = order;
    if (plant) tell(order.to, order.running);
    return undefined;
  }
  // Whatever needs the physics waits for it: the page may ask while the module is still on its way.
  await starting;
  if (order.kind === "fill") {
    let more = true;
    for (const until = performance.now() + order.ms; more && performance.now() < until; ) more = plant!.fill_cooler();
    if (!order.ms && !filling) {
      filling = true;
      setTimeout(spare, 1500);
    }
    return more;
  }
  if (!plant) throw Error("the physics has not started");
  const { dt, shows, slow, flame } = order.ask;
  const started = performance.now();
  plant.step(dt, shows, ...slow, flame);
  const moved: Moved = { pose: plant.pose(), ms: 0 };
  if (shows & SHOWS.site) moved.plume = plant.plume();
  if (shows & SHOWS.sulfur) [moved.lumps, moved.pile] = [plant.lumps(), plant.pile()];
  if (shows & SHOWS.flame) [moved.furnace, moved.soot] = [plant.furnace(), plant.soot()];
  if (shows & SHOWS.cooler && !(shows & SHOWS.site)) moved.smoke = plant.smoke();
  if (shows & SHOWS.compressor) moved.indicator = plant.indicator();
  moved.ms = performance.now() - started;
  return moved;
}
/** Cuts the parts of one machine, to the dimensions that the physics works with. */
function drawn(name: string, detail: number, known: Facts): Drawn {
  const m: Machine = { compressor, blower: blower(known), flame: furnace, cooler: cooler(known), sulfur: stockpile, crude: crudeTower, cracker, gas: gasPlant, reformer: reactors, steam: fired, exchanger: bundle, turbine: steamTurbine }[name]!;
  const shape = (work: (k: Kit) => void) => {
    const k = new Kit(detail);
    work(k);
    return k.shape();
  };
  return { still: shape((k) => m.still(k)), parts: Object.fromEntries(Object.entries(m.parts).map(([part, work]) => [part, shape(work)])) };
}
const tell = ([h, s, a, r]: number[], running: boolean) => plant!.set(h!, s!, a!, r!, running);

/** Every buffer in a reply, so that it is handed over and not copied. */
function buffers(value: unknown, found = new Set<ArrayBuffer>()): ArrayBuffer[] {
  if (ArrayBuffer.isView(value)) found.add(value.buffer as ArrayBuffer);
  else if (value && typeof value === "object") for (const v of Object.values(value)) buffers(v, found);
  return [...found];
}
addEventListener("message", async ({ data }: MessageEvent<Order>) => {
  try {
    const value = await answer(data);
    const next = later;
    later = undefined;
    postMessage({ id: data.id, value }, { transfer: buffers(value) });
    next?.();
  } catch (error) {
    postMessage({ id: data.id, failed: String(error) });
  }
});
