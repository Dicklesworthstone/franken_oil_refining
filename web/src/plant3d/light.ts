/**
 * How the traced light travels from the build to the page: luminance, two colour differences and open sky for each
 * vertex of the yard, then the same for each texel of the ground. Each is a byte, stored plane by plane as steps
 * from the last value, and gzipped.
 */
import { Kit, type Shape } from "./kit";
import type { Lamp } from "./parts";
import { yard } from "./yard";

/** How finely the plant is cut when it is seen whole. The page and the light trace must agree. */
export const DETAIL = 0.5;
export const SPAN = 1.7;
/** The lit ground: west, north, width and depth in metres, and its texels. */
export const GROUND = { x: -62, z: -56, w: 124, d: 92, nx: 372, nz: 276 };
/** The brightest irradiance a byte can hold, in the trace's units. */
export const TOP = 6;

export function plant(): { shape: Shape; lamps: Lamp[] } {
  const k = new Kit(DETAIL, SPAN);
  const lamps: Lamp[] = [];
  yard({ k, lamps });
  return { shape: k.shape(), lamps };
}
/** Changes when the geometry does, so light is never laid on a plant that it was not traced for. */
export function print(shape: Shape): string {
  let h = 2166136261;
  const mix = (v: number) => {
    h ^= v;
    h = Math.imul(h, 16777619) >>> 0;
  };
  mix(shape.index.length);
  for (let i = 0; i < shape.position.length; i++) mix(Math.round(shape.position[i]! * 50) | 0);
  for (let i = 0; i < shape.tint.length; i += 4) mix(shape.tint[i]!);
  return h.toString(16).padStart(8, "0");
}

/** Linear light and sky (0 to 1) in fours, to bytes. */
export function pack(light: Float32Array): Uint8Array {
  const n = light.length / 4;
  const out = new Uint8Array(n * 4);
  const last = [0, 0, 0, 0];
  for (let i = 0; i < n; i++) {
    const [r, g, b] = [0, 1, 2].map((c) => Math.sqrt(Math.min(1, light[i * 4 + c]! / TOP)));
    const y = (r! + 2 * g! + b!) / 4;
    const bytes = [y * 255, 128 + (r! - b!) * 127, 128 + (g! - (r! + b!) / 2) * 127, light[i * 4 + 3]! * 255].map((v) => Math.max(0, Math.min(255, Math.round(v))));
    // Colour and sky are smooth: a coarser step saves half their bytes and cannot be seen.
    for (const c of [1, 2, 3]) bytes[c] = Math.min(252, Math.round(bytes[c]! / 4) * 4);
    for (let c = 0; c < 4; c++) {
      out[c * n + i] = (bytes[c]! - last[c]!) & 255;
      last[c] = bytes[c]!;
    }
  }
  return out;
}
/** Back to square-root-encoded colour and sky, four bytes each, ready for the GPU. */
export function unpack(bytes: Uint8Array, from: number, n: number): Uint8Array {
  const out = new Uint8Array(n * 4);
  const last = [0, 0, 0, 0];
  for (let i = 0; i < n; i++) {
    for (let c = 0; c < 4; c++) last[c] = (last[c]! + bytes[from + c * n + i]!) & 255;
    const y = last[0]! / 255;
    const p = (last[1]! - 128) / 127;
    const q = (last[2]! - 128) / 127;
    // y = (r + 2g + b)/4, p = r - b, q = g - (r + b)/2.
    const g = y + q / 2;
    const half = y - q / 2;
    out[i * 4] = Math.max(0, Math.min(255, Math.round((half + p / 2) * 255)));
    out[i * 4 + 1] = Math.max(0, Math.min(255, Math.round(g * 255)));
    out[i * 4 + 2] = Math.max(0, Math.min(255, Math.round((half - p / 2) * 255)));
    out[i * 4 + 3] = last[3]!;
  }
  return out;
}
