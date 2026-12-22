/** Where the charged sulfur went, read off the engine's stream table. Shared by the hero and the sulfur river. */
import type { Fate } from "../client/plant";
import type { Reply } from "../figure";

export interface Way {
  id: Fate;
  name: string;
  where: string;
  /** The outlets it leaves by. The flash vent is counted with the wash gas; it is empty across this page's settings. */
  from: [unit: string, outlet: number][];
}
export const ways: Way[] = [
  { id: "oil", name: "Still in the oil", where: "stays in the product", from: [] },
  { id: "gas", name: "Lost in the gas", where: "H\u2082S that got past the water wash", from: [["WASH", 0], ["FLASH", 1]] },
  { id: "water", name: "Left in the water", where: "H\u2082S the steam didn\u2019t drive out", from: [["SWS", 0]] },
  { id: "sulfur", name: "Recovered", where: "liquid sulfur, a product", from: [["CLAUS", 1]] },
  { id: "stack", name: "Up the stack", where: "SO\u2082 and unburned H\u2082S", from: [["INCINERATOR", 0]] },
];

/** Sulfur atoms in one stream, in nanomoles: one each in H2S, SO2 and elemental S. */
export function sulfurIn(reply: Reply, unit: string, outlet: number): bigint {
  const s = reply.streams.find((x: any) => x.unit === unit && x.outlet === outlet);
  if (!s) throw Error(`The engine sent no stream ${unit} ${outlet}`);
  return BigInt(s.h2s) + BigInt(s.so2) + BigInt(s.s);
}

export interface Ledger {
  charged: bigint;
  out: Record<Fate, bigint>;
  /** Charged minus everything that left. The page prints it; nothing on the page forces it to zero. */
  gap: bigint;
}
export function ledger(reply: Reply): Ledger {
  const out = {} as Record<Fate, bigint>;
  for (const w of ways) out[w.id] = w.id === "oil" ? BigInt(reply.oil_s_nmol) : w.from.reduce((n, [unit, outlet]) => n + sulfurIn(reply, unit, outlet), 0n);
  const charged = BigInt(reply.charged_s_nmol);
  return { charged, out, gap: charged - Object.values(out).reduce((a, b) => a + b, 0n) };
}
