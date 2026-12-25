/**
 * The catalyst in one tube of the steam reformer: how each ring lies, as `engine/src/bin/rings_poured.rs` wrote it to
 * `data/rings.bin` once it had poured them all.
 */
export interface Lying {
  /** The ring's middle: across the tube, over the foot of the bed, and toward the viewer [m]. */
  x: number;
  y: number;
  z: number;
  /** Where its axis points. */
  axis: [number, number, number];
}
/** Of a ring: outer and inner radius and half the height [m], and how far its edge is from its middle. */
export const SIZE = { outer: 0.0095, inner: 0.00373, half: 0.006 };
export const REACH = Math.hypot(SIZE.outer, SIZE.half);

export function bed(file: ArrayBuffer): Lying[] {
  const read = new DataView(file);
  const n = read.getUint32(0, true);
  if (file.byteLength !== 4 + n * 10) throw Error("The file of the rings has another length than it says.");
  let high = 0;
  return Array.from({ length: n }, (_, i) => {
    const at = 4 + i * 10;
    high += read.getUint16(at, true);
    const [turn, rise] = [(read.getUint16(at + 6, true) / 65_536) * 2 * Math.PI, (read.getUint16(at + 8, true) / 65_535) * (Math.PI / 2)];
    return {
      x: read.getInt16(at + 2, true) * 2e-6,
      y: high * 1e-6,
      z: read.getInt16(at + 4, true) * 2e-6,
      axis: [Math.cos(rise) * Math.cos(turn), Math.sin(rise), Math.cos(rise) * Math.sin(turn)],
    };
  });
}
