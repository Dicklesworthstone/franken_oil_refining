/** A tank gauge, a delayed reading, and a planner who only has the reading. `decided_dispatch`, unchanged. */
import type { Figure, Reply } from "../figure";
import { group } from "../format";
import { choose } from "../parts";

type S = { release: string };
const HOUR = 3_600_000_000_000;
/** The drawing's top of tank, in grams. */
const FULL = 1500;
const reading = (r: Reply) => [...r.wakes].reverse().find((w: any) => w.channel === "tank-product-mass-fg");
const words: Record<string, string> = { abstain: "Does nothing", stop_receiving: "Stops filling the tank", recover_receiving: "Tries to start again" };

const fig: Figure<S, Reply> = {
  start: { release: "on-time" },
  load: (s, call) => call("dispatch", s),
  controls: (s) =>
    choose({ k: "release", label: "The gauge reading is due at hour 2. It arrives", value: s.release, options: [["on-time", "On time"], ["late", "Late", "by a nanosecond"], ["hidden", "Late", "and nobody says so"]] }),
  say(_, r) {
    const wake = reading(r);
    if (wake?.state === "Known") return `The reading is in, so the planner <em class="g">shuts the valve</em>.`;
    return wake?.state === "Pending" ? `The planner knows a reading is coming, and <em class="g">waits</em>.` : `The planner has no sign of trouble, and <em class="g">does nothing</em>.`;
  },
  view(_, r) {
    const wake = reading(r);
    const knows = wake?.state === "Known";
    const limit = Number(r.threshold_grams);
    const tank = (label: string, grams: number | null, cls: string, note: string) =>
      `<div class="vessel ${cls}"><div class="glass"><i style="height:${grams === null ? 0 : Math.min(100, (grams / FULL) * 100)}%"></i><u style="bottom:${(limit / FULL) * 100}%"><em>limit ${group(limit)} g</em></u><b>${grams === null ? "?" : `${group(grams)} g`}</b></div><p><strong>${label}</strong>${note}</p></div>`;
    const sees = (w: any) => (w.state === "Known" ? `<b>${group(w.grams)} g</b>over the limit` : w.state === "Pending" ? "<b>A reading is due</b>but not in yet" : "<b>Nothing</b>and no warning");
    const hour = (n: number) => {
      const now = (x: any) => Number(BigInt(x.at_ns)) === n * HOUR;
      const w = r.wakes.find(now);
      const moves = r.moves.filter(now);
      return `<li><h4>Hour ${n}</h4><p class="${w.state === "Known" ? "known" : "blind"}"><span class="micro">Sees</span>${sees(w)}</p>${moves
        .map((m: any) => {
          const refused = m.outcome !== "applied";
          return `<p class="${refused ? "no" : m.request === "abstain" ? "idle" : "go"}"><span class="micro">${refused ? "Refused" : "Does"}</span><b>${words[m.request]}</b>${refused ? `code ${m.code}: the last move still has the tank` : ""}</p>`;
        })
        .join("")}</li>`;
    };
    return `<div class="split even"><div class="vessels">${tank("In the tank", Number(r.tank_grams), "truth", "Sealed. Only the simulator sees it.")}${tank("What the planner knows", knows ? Number(wake.grams) : null, knows ? "known" : "blank", knows ? "Measured an hour ago." : wake?.state === "Pending" ? "A reading is due." : "Nothing to go on.")}</div><ol class="wakes">${hour(1)}${hour(2)}</ol></div>`;
  },
};
export default fig;
