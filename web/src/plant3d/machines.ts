/**
 * Machines of this plant, opened up, and seven units that FORL solved: a crude tower, a catalytic cracker, a gas
 * plant, the reformer's reactors, the furnace that makes hydrogen, an exchanger that clogs and the steam turbine. Every dimension that the
 * physics uses is the one drawn: crank, rod, bore and stroke from `motion/src/compressor.rs`, tooth flanks from `fs-machine`
 * by way of `gear_outline`, blade sections from the solver's own stations, and the furnace's walls from the flame's lattice.
 *
 * A machine is a still part and its moving parts, each drawn about its own axis. The page puts them where the
 * physics says they are.
 */
import type { Kit } from "./kit";
import { conveyor } from "./yard";

export interface Machine {
  still(k: Kit): void;
  parts: Record<string, (k: Kit) => void>;
}
export { COMP, compressor, running, VALVE } from "./compressor";
export { BLOW, blower, PUSH, VANES } from "./blower";
export { FIRE, furnace } from "./furnace";
export { reactors } from "./reactor";
export { crudeTower } from "./column";
export { cracker } from "./cracker";
export { gasPlant } from "./gasplant";
export { fired } from "./fired";
export { bundle } from "./bundle";
export { steamTurbine } from "./turbine";
export { cooler, DRIVE, meshed, timing, TOOTH } from "./cooler";

/** How much of the sulfur belt the close-up shows [m]. */
export const RUN = 8.6;
export const stockpile: Machine = {
  still(k) {
    conveyor(k, RUN);
  },
  parts: {},
};
