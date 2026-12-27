/** Numbers as text. Engine amounts arrive as decimal strings of integers and are never compared as floats. */
const MINUS = "\u2212";
export const group = (v: bigint | string | number) => {
  const s = String(v);
  return (s.startsWith("-") ? MINUS : "") + s.replace("-", "").replace(/\B(?=(\d{3})+(?!\d))/g, ",");
};

/** Millionths of a dollar, cut to `places` decimals. */
export function usd(micro: bigint | string | number, places = 2) {
  let v = BigInt(micro);
  const neg = v < 0n;
  if (neg) v = -v;
  const units = v / 10n ** BigInt(6 - places);
  const base = 10n ** BigInt(places);
  const part = places ? "." + String(units % base).padStart(places, "0") : "";
  return (neg && units > 0n ? MINUS : "") + "$" + group(units / base) + part;
}

/** Nanomoles as moles, dropping trailing zeros. */
export function mol(nmol: bigint | string, places = 9) {
  const v = BigInt(nmol);
  const s = String(v < 0n ? -v : v).padStart(10, "0");
  const part = s.slice(-9).slice(0, places).replace(/0+$/, "");
  return (v < 0n ? MINUS : "") + group(s.slice(0, -9)) + (part ? "." + part : "");
}

export const share = (part: bigint, whole: bigint) =>
  whole === 0n ? 0 : Number((part * 1_000_000n) / whole) / 1_000_000;

export function percent(part: bigint, whole: bigint) {
  if (part === 0n) return "0%";
  const p = share(part, whole) * 100;
  if (p < 0.01) return "under 0.01%";
  if (p >= 99.95 && part !== whole) return "99.9%";
  return `${p.toFixed(p < 10 ? 2 : 1).replace(/\.0+$/, "")}%`;
}

export const html = (s: string) =>
  s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");

/** Millionths of a dollar as cents. */
export const cents = (micro: number) => `${+(micro / 1e4).toFixed(1)}\u00a2`;

/** How a slider writes its own value. Shared, so the server and the browser print the same words. */
export const readings: Record<string, (v: number) => string> = {
  umol: (v) => `${(v / 1e6).toFixed(2)} mol`,
  nmol: (v) => `${(v / 1e9).toFixed(2)} mol`,
  usd: (v) => usd(Math.round(v)),
  cents: (v) => `${cents(v)} per kg`,
  joule: (v) => `${group(v)} J`,
  dollar: (v) => `$${v}`,
  dollars: (v) => `$${group(v)}`,
  gigajoule: (v) => `$${(v / 100).toFixed(2)}/GJ`,
  tenths: (v) => `${(v / 10).toFixed(1)} mol`,
  edge: (v) => `$${(v / 100).toFixed(2)} a barrel`,
  celsius: (v) => `${v}\u00b0C`,
  permille: (v) => `${+(v / 10).toFixed(1)}%`,
  cst: (v) => `${v} cSt`,
  split: (v) => `${v}% / ${100 - v}%`,
  each: (v) => `$${v}`,
  barrels: (v) => `${v} barrels`,
  kbd: (v) => (v ? `${v}k bbl/day` : "none"),
  mmscf: (v) => (v ? `${v}M cu ft/day` : "none"),
  tonnes: (v) => `${v} t/day`,
  persulfur: (v) => (v ? `$${(v / 100).toFixed(2)} per 1% S` : "nothing"),
  every: (v) => `every ${v} h`,
  drums: (v) => `${v / 192} cuts`,
  recipe: (v) => `${v * 2.5}% sour`,
  overusual: (v) => (v ? `${Math.abs(v)}% ${v > 0 ? "above" : "below"} the usual` : "the usual or better"),
  dayof: (v) => `day ${v}`,
  year: String,
  days: (v) => (v ? `${v} ${v === 1 ? "day" : "days"}` : "sell every day"),
};

/** A colour between dark and bright for a share of the way up, through the stops given. */
export function ramp(stops: string[], t: number) {
  const at = Math.max(0, Math.min(1, t)) * (stops.length - 1);
  const i = Math.min(stops.length - 2, Math.floor(at));
  const part = (hex: string, k: number) => parseInt(hex.slice(1 + 2 * k, 3 + 2 * k), 16);
  return `#${[0, 1, 2].map((k) => Math.round(part(stops[i]!, k) + (part(stops[i + 1]!, k) - part(stops[i]!, k)) * (at - i)).toString(16).padStart(2, "0")).join("")}`;
}

/** 2008-06 in words. */
export const nice = (month: string, long = true) => new Date(`${month}-01T00:00Z`).toLocaleDateString("en-US", { month: long ? "long" : "short", year: "numeric", timeZone: "UTC" });
