/** Three agents answer at once, in any order. `concurrent_dispatch`, with the visitor as the network. */
import type { Figure, Reply } from "../figure";
import { icon } from "../parts";
import { read } from "../store";

type S = { order: string; safety: string; planner: string; second: string };
export const seats = [
  { id: "seat-hse-1", k: "safety", name: "Safety", wants: "Stop filling the tank" },
  { id: "seat-planner-1", k: "planner", name: "Planner 1", wants: "Keep filling it" },
  { id: "seat-planner-2", k: "second", name: "Planner 2", wants: "Keep filling it" },
] as const;
const orders = ["012", "021", "102", "120", "201", "210"];
const fates: [string, string][] = [
  ["answers", "Answers"],
  ["drops", "Drops twice"],
  ["silent", "Never answers"],
];
export const request = (s: S) => ({ order: [...s.order].map((i) => seats[Number(i)]!.id), safety: s.safety, planner: s.planner, second: s.second });

/** A digest as a little woven flag: the same run always draws the same one. */
export function weave(hex: string) {
  let out = "";
  for (let i = 0; i < 32; i++) {
    const v = parseInt(hex.slice(i * 2, i * 2 + 2), 16);
    out += `<rect x="${(i % 8) * 10}" y="${Math.floor(i / 8) * 10}" width="9.200" height="9.200" rx="2" fill="hsl(${250 + (v % 130)} ${62 + (v % 25)}% ${26 + (v >> 3) * 1.5}%)"/>`;
  }
  return `<svg class="weave" viewBox="0 0 80 40" aria-hidden="true">${out}</svg>`;
}

const fig: Figure<S, Reply> = {
  start: { order: "012", safety: "answers", planner: "answers", second: "answers" },
  load: (s, call) => call("agents", request(s)),
  controls: (s) =>
    `<fieldset class="ctl choose"><legend>Answers arrive in this order</legend><div class="seg orders">${orders
      .map((o) => `<label><input type="radio" name="crew-order" data-k="order" value="${o}"${o === s.order ? " checked" : ""}><span>${[...o].map((i) => `<i class="s${i}">${["S", "1", "2"][Number(i)]}</i>`).join("")}</span></label>`)
      .join("")}</div></fieldset>` +
    seats
      .map((q, i) => `<label class="ctl choice s${i}"><span class="ctl-top"><span>${q.name}</span></span><select data-k="${q.k}">${fates.map(([v, w]) => `<option value="${v}"${v === s[q.k] ? " selected" : ""}>${w}</option>`).join("")}</select></label>`)
      .join(""),
  say(s, r) {
    const same = r.plant === read<{ plant: string }>("crew").plant;
    if (!same) return `With Safety silent, a planner’s request goes through. The silence is <em class="g">on the record too</em>.`;
    if (seats.some((q) => s[q.k] === "silent")) return `Safety still answers first, so the plant ends up <em class="g">exactly where it did before</em>.`;
    return `Shuffle the answers however you like. The plant ends in <em class="g">the same state, to the bit</em>.`;
  },
  view(s, r) {
    const base = read<{ head: string; plant: string }>("crew");
    const last = (r.moves as any[]).slice(-3);
    const arrivals = [...s.order]
      .map((i, at) => {
        const q = seats[Number(i)]!;
        const fate = s[q.k];
        return `<li class="s${i} ${fate}"><b>${at + 1}</b><span>${q.name}<small>${fate === "silent" ? "no answer before the deadline" : fate === "drops" ? "two dropped calls, then the same view again" : `“${q.wants}”`}</small></span></li>`;
      })
      .join("");
    const applied = seats
      .map((q, i) => {
        const m = last.find((v) => v.seat === q.id);
        const silent = s[q.k] === "silent" || !m;
        return `<li class="s${i} ${silent ? "silent" : m.applied ? "ok" : "no"}">${icon(silent ? "clock" : m.applied ? "check" : "stop")}<span>${q.name}<small>${silent ? "timed out, counted" : m.applied ? "applied" : `refused, code ${m.code}: that tank is taken`}</small></span></li>`;
      })
      .join("");
    const print = (label: string, hex: string, before: string) => `<div class="print${hex === before ? " same" : ""}">${weave(hex)}<p><b>${label}</b><code>${hex.slice(0, 16)}…</code><small>${hex === before ? "matches the first run" : "a different history, kept"}</small></p></div>`;
    return `<div class="crew-round"><section><h4 class="over">As they arrive</h4><ol class="arrive">${arrivals}</ol></section><div class="gate" aria-hidden="true"><i></i><span>one round, one order</span><i></i></div><section><h4 class="over">As the plant applies them</h4><ol class="apply">${applied}</ol></section><section class="prints"><h4 class="over">What’s left behind</h4>${print("State of the plant", r.plant, base.plant)}${print("Full history", r.head, base.head)}</section></div>`;
  },
};
export default fig;
