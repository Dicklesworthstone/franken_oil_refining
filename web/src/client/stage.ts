/** Joins the engine's answers to the 3D plant. The still picture stays up until the first frame is drawn. */
import type { Reply, State } from "../figure";
import { share } from "../format";
import { ledger, ways } from "../figures/fates";
import type { Moment } from "./motion";
import { plant, type Fate, type Flows, type Plant } from "./plant";

export interface Stage {
  set(state: State, reply: Reply): void;
  /** Puts the plant into another hour. Missing where the browser has no 3D to show it in. */
  hour?: (of: Moment) => Promise<void>;
}

export function stage(calm: boolean): Stage {
  const holder = document.querySelector<HTMLElement>(".stage")!;
  const canvas = holder.querySelector("canvas")!;
  let scene: Plant | undefined;
  let last: Flows["fates"] = { oil: 0.5, gas: 0, water: 0, sulfur: 0.5, stack: 0 };
  try {
    scene = plant(canvas, holder.querySelector<HTMLElement>(".labels"), calm, () => {
      holder.classList.add("live");
      dispatchEvent(new Event("plant-up"));
    });
  } catch (error) {
    // No WebGL: the still picture is the hero, and the console works the same.
    console.info("The 3D plant is off:", error);
  }
  return {
    set(state, reply) {
      if (!reply.refused) {
        const { charged, out } = ledger(reply);
        last = Object.fromEntries(ways.map((w) => [w.id, share(out[w.id], charged)])) as Record<Fate, number>;
      }
      holder.classList.toggle("refusing", !!reply.refused);
      scene?.set({
        fates: last,
        hydrogen: Number(state.hydrogen_umol) / 5_000_000,
        steam: Number(state.steam_umol) / 7_500_000,
        air: Number(state.oxygen_umol) / 4_000_000,
        refused: !!reply.refused,
      });
    },
    hour: scene && ((of) => scene!.hour(of)),
  };
}
