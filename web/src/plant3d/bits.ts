/** What the cutaway machines share: their paints, frames that lay a lathe along a shaft, and small standard parts. */
import { add, along, at, cross, mul, paint, sub, unit, type Frame, type Kit, type Paint, type V3 } from "./kit";
import { P } from "./parts";

export const TAU = Math.PI * 2;
/** Sawn faces of a cutaway are painted, as they are on a training machine. */
export const CUT = paint(0x9e241c, 0.58, 0.02);
export const CAST = paint(0x2d5874, 0.52, 0.05, { finish: "cast" });
/** Grey iron under primer, and the same bare. */
export const IRON = paint(0x767b80, 0.62, 0.08, { finish: "cast" });
export const BORE = paint(0xc6cacf, 0.2, 0.96, { finish: "turned" });
export const GROUND = paint(0xd3d6da, 0.15, 0.97, { finish: "turned" });
export const TURNED = paint(0xa7acb2, 0.33, 0.92, { finish: "turned" });
export const BABBITT = paint(0xbdb9ab, 0.3, 0.85, { finish: "turned" });
export const SEAL = paint(0x24201c, 0.6, 0, { finish: "rubber" });
export const FORGED = paint(0x8f949a, 0.36, 0.9, { finish: "forged" });
export const BRONZE = paint(0xb4843c, 0.3, 0.92, { finish: "turned" });
export const PLATE = paint(0xdcd8cc, 0.4, 0.3);
/** Skids and the plinth each machine is shown on. */
export const SKID = paint(0x434a54, 0.5, 0.05);
export const PLINTH = paint(0x4a4b49, 0.9, 0, { finish: "fired" });

/** Turns the lathe's axis onto x. An angle of 0 is up, a quarter turn is away from the viewer. */
export const onX = (p: V3 = [0, 0, 0]): Frame => [[0, 1, 0], [1, 0, 0], [0, 0, -1], p];
/** Turns it onto z. An angle of 0 is +x, a quarter turn is up. */
export const onZ = (p: V3 = [0, 0, 0]): Frame => [[1, 0, 0], [0, 0, 1], [0, 1, 0], p];
/** Turns a drawing in x and y so that its axis lies on x, and what was +x points at the viewer. */
export const gearFrame: Frame = [[0, 0, 1], [0, 1, 0], [-1, 0, 0], [0, 0, 0]];

export type P2 = [number, number];
export const pairs = (flat: Float32Array): P2[] => Array.from({ length: flat.length / 2 }, (_, i) => [flat[i * 2]!, flat[i * 2 + 1]!]);
export const arc = (c: P2, r: number, from: number, to: number, n: number): P2[] => Array.from({ length: n + 1 }, (_, i) => [c[0] + Math.cos(from + ((to - from) * i) / n) * r, c[1] + Math.sin(from + ((to - from) * i) / n) * r]);

/** A plate with a round hole, between two planes of z. Its outline sees its own centre. */
export function bored(k: Kit, outline: P2[], hole: number, back: number, front: number, smooth = false) {
  const n = outline.length;
  const inner = outline.map(([x, y]): P2 => [(x / Math.hypot(x, y)) * hole, (y / Math.hypot(x, y)) * hole]);
  for (const [z, s] of [[front, 1], [back, -1]] as const) {
    const a = outline.map(([x, y]) => k.vertex([x, y, z], [0, 0, s]));
    const b = inner.map(([x, y]) => k.vertex([x, y, z], [0, 0, s]));
    for (let i = 0; i < n; i++) {
      const j = (i + 1) % n;
      if (s > 0) k.quad(b[i]!, a[i]!, a[j]!, b[j]!);
      else k.quad(b[j]!, a[j]!, a[i]!, b[i]!);
    }
  }
  const normal = (i: number): V3 => {
    const [p, q] = [outline[(i + n) % n]!, outline[(i + 1 + n) % n]!];
    return unit([q[1] - p[1], p[0] - q[0], 0]);
  };
  for (let i = 0; i < n; i++) {
    const [p, q] = [outline[i]!, outline[(i + 1) % n]!];
    const here = normal(i);
    const soft = (o: V3): V3 => (smooth && o[0] * here[0] + o[1] * here[1] > 0.9 ? unit(add(o, here)) : here);
    const [a, b] = [soft(normal(i - 1)), soft(normal(i + 1))];
    k.quad(k.vertex([p[0], p[1], back], a), k.vertex([q[0], q[1], back], b), k.vertex([q[0], q[1], front], b), k.vertex([p[0], p[1], front], a));
  }
  k.in(onZ(), () => k.lathe([[hole, front], [hole, back]], { cuts: 64 }));
}

/**
 * One row of slanted teeth about z, from `from` to `to`. The outline is the one at z = 0 and turns by `twist` a metre as
 * |z| grows, so that two rows either side of the middle are of opposite hands.
 */
export function helical(k: Kit, outline: P2[], hole: number, from: number, to: number, twist: number) {
  const n = outline.length;
  const slices = 9;
  const turned = (z: number) => {
    const [s, c] = [Math.sin(twist * Math.abs(z)), Math.cos(twist * Math.abs(z))];
    return outline.map(([x, y]): P2 => [x * c - y * s, x * s + y * c]);
  };
  const rows = Array.from({ length: slices + 1 }, (_, i) => from + ((to - from) * i) / slices).map((z) => {
    const line = turned(z);
    const lead = twist * Math.sign(z);
    // The face through each pair of points: along the outline, and along the slant.
    const face = line.map((p, i): V3 => {
      const q = line[(i + 1) % n]!;
      const [x, y] = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2];
      return unit(cross([q[0] - p[0], q[1] - p[1], 0], [-lead * y, lead * x, 1]));
    });
    return line.map((p, i) => {
      const [a, b] = [face[(i + n - 1) % n]!, face[i]!];
      // A flank is one smooth curve; the tip and the root are corners.
      const soft = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] > 0.88 ? unit(add(a, b)) : undefined;
      return [k.vertex([p[0], p[1], z], soft ?? a, z), k.vertex([p[0], p[1], z], soft ?? b, z)] as const;
    });
  });
  for (let s = 0; s < slices; s++) for (let i = 0; i < n; i++) {
    const [a, b, c, d] = [rows[s]![i]![1], rows[s]![(i + 1) % n]![0], rows[s + 1]![(i + 1) % n]![0], rows[s + 1]![i]![1]];
    k.quad(a, b, c, d);
  }
  // The ends, cut a tooth at a time: the root of a real tooth runs back under its own flank and cannot see the middle.
  const out = outline.map(([x, y]) => Math.hypot(x, y));
  const middle = (Math.min(...out) + Math.max(...out)) / 2;
  const teeth = out.filter((r, i) => r < middle && out[(i + 1) % n]! >= middle).length;
  const per = n / teeth;
  if (!Number.isInteger(per)) throw new Error(`${n} points do not make ${teeth} teeth`);
  let root = 0;
  for (let i = 1; i < per; i++) if (out[i]! < out[root]! - 1e-7) root = i;
  for (const [z, s] of [[from, -1], [to, 1]] as const) {
    const line = turned(z);
    for (let t = 0; t < teeth; t++) {
      const tooth = Array.from({ length: per + 1 }, (_, i) => line[(root + t * per + i) % n]!);
      const [a, b] = [tooth[per]!, tooth[0]!].map(([x, y]) => Math.atan2(y, x)) as P2;
      const pitch = Math.atan2(Math.sin(b - a), Math.cos(b - a));
      k.flat([...tooth, ...arc([0, 0], hole, a, a + pitch, 4)], (q) => [q[0], q[1], z], [0, 0, s]);
    }
  }
}

/** A hex bolt head or nut with its washer on a face at `p` that looks along `d`. `size` is the thread's diameter. */
export function nut(k: Kit, p: V3, d: V3, size: number, stud = 0, metal: Paint = P.bolt) {
  k.use(metal).in(along(p, d), () => {
    k.lathe([[size * 1.12, 0], [size * 1.12, size * 0.16], [0, size * 0.16]], { cuts: 18 });
    k.lathe([[size * 0.9, size * 0.16], [size * 0.9, size * 0.86], [size * 0.74, size], [0, size]], { cuts: 6 });
    if (stud) k.lathe([[size * 0.5, size], [size * 0.5, size + stud - size * 0.1], [size * 0.4, size + stud], [0, size + stud]], { cuts: 12 });
  });
}
/** Nuts on a circle of radius `r` about an axis through `p` along `d`. `skip` leaves some out. */
export function ringOf(k: Kit, p: V3, d: V3, r: number, n: number, size: number, stud = 0, skip?: (out: V3) => boolean, metal?: Paint) {
  const f = along(p, d);
  for (let i = 0; i < n; i++) {
    const a = ((i + 0.5) / n) * TAU;
    const out = add(mul(f[0], Math.cos(a)), mul(f[2], Math.sin(a)));
    if (!skip?.(out)) nut(k, add(p, mul(out, r)), d, size, stud, metal);
  }
}
/** A socket-head screw, its hexagon sunk in. */
export function screw(k: Kit, p: V3, d: V3, size: number) {
  k.use(P.black).in(along(p, d), () => {
    k.lathe([[size * 0.78, 0], [size * 0.78, size * 0.9], [size * 0.68, size], [size * 0.42, size], [size * 0.42, size * 0.5], [0, size * 0.5]], { cuts: 18 });
  });
}
/** A maker's plate held by four screws: centre, the way it faces, and which way is up on it. */
export function badge(k: Kit, p: V3, out: V3, up: V3, w: number, h: number) {
  const x = unit(cross(up, out));
  k.in([x, unit(up), unit(out), p], () => {
    k.use(PLATE).box([0, 0, 0.001], [w, h, 0.002]);
    k.use(P.black);
    for (let i = 0; i < 4; i++) k.box([-w * 0.06, h * (0.3 - i * 0.17), 0.0022], [w * (0.72 - 0.1 * (i % 2)), h * 0.05, 0.0006]);
    k.box([w * 0.33, h * 0.1, 0.0022], [w * 0.16, h * 0.34, 0.0006]);
    for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]] as const) k.use(P.bright).in(along([a * w * 0.46, b * h * 0.42, 0.002], [0, 0, 1]), () => k.lathe([[h * 0.035, 0], [h * 0.02, h * 0.03], [0, h * 0.035]], { cuts: 10 }));
  });
}
/** A stiffening rib: a triangular web in the plane of `out` and `up`, from its corner at `p`. */
export function gusset(k: Kit, p: V3, out: V3, up: V3, reach: number, rise: number, thick: number) {
  const [x, y] = [unit(out), unit(up)];
  k.in([x, y, cross(x, y), p], () => k.plate([[0, 0], [reach, 0], [reach, rise * 0.12], [reach * 0.14, rise], [0, rise]], -thick / 2, thick / 2));
}
/** An anchor bolt through a foot: washer, two nuts and the end of the stud. */
export const anchor = (k: Kit, x: number, y: number, z: number, size = 0.02) => nut(k, [x, y, z], [0, 1, 0], size, size * 1.6);

/** A grouted plinth of concrete with its edges taken off. */
export function plinth(k: Kit, x: number, top: number, z: number, w: number, h: number, d: number) {
  const e = 0.03;
  k.use(PLINTH).in([[1, 0, 0], [0, 0, -1], [0, 1, 0], [x, top - h, z]], () =>
    k.plate([[-w / 2 + e, -d / 2], [w / 2 - e, -d / 2], [w / 2, -d / 2 + e], [w / 2, d / 2 - e], [w / 2 - e, d / 2], [-w / 2 + e, d / 2], [-w / 2, d / 2 - e], [-w / 2, -d / 2 + e]], 0, h));
}
export { add, along, at, cross, mul, sub, unit, type Frame, type Kit, type V3 };
