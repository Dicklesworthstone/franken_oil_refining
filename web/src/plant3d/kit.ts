/**
 * The drawing office: solids of revolution, swept pipe, rolled sections and plate, written straight into vertex
 * arrays. Lengths are metres, y is up. No three.js here, so the same code runs in the page's worker and in the
 * build, where the light is traced.
 */
export type V3 = [number, number, number];
/** Colour as sRGB hex, roughness and metalness 0 to 1. `thin` marks grating and mesh that light passes through. */
export interface Paint {
  hex: number;
  rough: number;
  metal: number;
  thin?: number;
  /** Radiates by itself: lamp glass, a sight port. 0 to 1. */
  glow?: number;
  /** How the surface was made. A close-up shows it; without it, bright metal is taken for turned and the rest for painted. */
  finish?: Finish;
}
/** Ways to make a surface, and how round each leaves its edges [m]. The shader in `client/metal.ts` counts them in this order. */
const EDGE = { painted: 0.0025, cast: 0.006, turned: 0.0011, fired: 0.004, galvanised: 0.0015, rubber: 0.003, forged: 0.003, crystal: 0 };
export type Finish = keyof typeof EDGE;
export const FINISHES = Object.keys(EDGE) as Finish[];
export const paint = (hex: number, rough: number, metal: number, more: Partial<Paint> = {}): Paint => ({ hex, rough, metal, ...more });

export const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
export const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
export const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const len = (a: V3) => Math.hypot(a[0], a[1], a[2]);
export const unit = (a: V3): V3 => mul(a, 1 / (len(a) || 1));
/** Any direction square to `d`, steady for steady input. */
export const square = (d: V3): V3 => unit(cross(Math.abs(d[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0], d));

/** Column vectors x, y, z and an origin: a rigid placement (or a scaled one). */
export type Frame = [V3, V3, V3, V3];
export const here: Frame = [[1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, 0]];
export const place = (f: Frame, p: V3): V3 => [
  f[0][0] * p[0] + f[1][0] * p[1] + f[2][0] * p[2] + f[3][0],
  f[0][1] * p[0] + f[1][1] * p[1] + f[2][1] * p[2] + f[3][1],
  f[0][2] * p[0] + f[1][2] * p[1] + f[2][2] * p[2] + f[3][2],
];
const turn = (f: Frame, n: V3): V3 => [
  f[0][0] * n[0] + f[1][0] * n[1] + f[2][0] * n[2],
  f[0][1] * n[0] + f[1][1] * n[1] + f[2][1] * n[2],
  f[0][2] * n[0] + f[1][2] * n[1] + f[2][2] * n[2],
];
export const compose = (a: Frame, b: Frame): Frame => [turn(a, b[0]), turn(a, b[1]), turn(a, b[2]), place(a, b[3])];
/** A frame at `p` whose y axis points along `d`, with x as near to `side` as it can be. */
export function along(p: V3, d: V3, side?: V3): Frame {
  const y = unit(d);
  let x = side ? sub(side, mul(y, dot(side, y))) : square(y);
  if (len(x) < 1e-6) x = square(y);
  x = unit(x);
  return [x, y, cross(x, y), p];
}
export const at = (x: number, y: number, z: number, turnY = 0): Frame => {
  const [s, c] = [Math.sin(turnY), Math.cos(turnY)];
  return [[c, 0, -s], [0, 1, 0], [s, 0, c], [x, y, z]];
};

export interface Shape {
  position: Float32Array;
  normal: Int8Array;
  /** Colour in square-root encoding, then roughness. */
  tint: Uint8Array;
  /** Metalness, thinness, glow, and in a close-up the finish. */
  make: Uint8Array;
  /** In a close-up: how far along its profile a turned surface is [m]. A tool leaves its lines where this is constant. */
  lay?: Float32Array;
  index: Uint32Array;
}

export class Kit {
  private position = new Float32Array(1 << 16);
  private normal = new Int8Array(1 << 16);
  private tint = new Uint8Array(1 << 16);
  private make = new Uint8Array(1 << 16);
  private list = new Uint32Array(1 << 16);
  count = 0;
  indices = 0;
  private frame: Frame = here;
  private rgba: [number, number, number, number] = [128, 128, 128, 128];
  private how: [number, number, number, number] = [0, 0, 0, 0];
  private lay = new Float32Array(1 << 14);
  /** How round the present paint leaves an edge. Seen from afar, edges are sharp. */
  private edge = 0;
  readonly fine: boolean;

  /**
   * `detail` scales how finely curves are cut: 1 is a close-up, about 0.5 the plant seen whole. No straight run goes
   * further than `span` metres without a ring of vertices, because the plant's light is stored on them.
   */
  constructor(public detail = 1, public span = Infinity) {
    this.fine = detail >= 0.8;
  }

  use(p: Paint) {
    const enc = (shift: number) => {
      const s = ((p.hex >> shift) & 255) / 255;
      const linear = s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
      return Math.round(Math.sqrt(linear) * 255);
    };
    this.rgba = [enc(16), enc(8), enc(0), Math.round(p.rough * 255)];
    const finish = p.finish ?? (p.metal < 0.7 ? "painted" : p.rough <= 0.36 ? "turned" : "forged");
    this.how = [Math.round(p.metal * 255), Math.round((p.thin ?? 0) * 255), Math.round((p.glow ?? 0) * 255), this.fine ? FINISHES.indexOf(finish) * 30 : 0];
    this.edge = this.fine && !p.thin && !p.glow ? EDGE[finish] : 0;
    return this;
  }
  /** Everything drawn by `work` stands in `f`, itself in the frame outside. */
  in(f: Frame, work: () => void) {
    const was = this.frame;
    this.frame = compose(was, f);
    work();
    this.frame = was;
    return this;
  }
  /** Where a point of the present frame is in the scene. */
  where(p: V3): V3 {
    return place(this.frame, p);
  }
  vertex(p: V3, n: V3, lay = 0): number {
    if ((this.count + 1) * 4 > this.normal.length) {
      const grow = <T extends Float32Array | Int8Array | Uint8Array>(old: T): T => {
        const next = new (old.constructor as any)(old.length * 2) as T;
        next.set(old as any);
        return next;
      };
      this.position = grow(this.position);
      this.normal = grow(this.normal);
      this.tint = grow(this.tint);
      this.make = grow(this.make);
      this.lay = grow(this.lay);
    }
    this.lay[this.count] = lay;
    const q = place(this.frame, p);
    const m = unit(turn(this.frame, n));
    const i = this.count++;
    this.position.set(q, i * 4);
    this.normal[i * 4] = Math.round(m[0] * 127);
    this.normal[i * 4 + 1] = Math.round(m[1] * 127);
    this.normal[i * 4 + 2] = Math.round(m[2] * 127);
    this.tint.set(this.rgba, i * 4);
    this.make.set(this.how, i * 4);
    return i;
  }
  tri(a: number, b: number, c: number) {
    if (this.indices + 3 > this.list.length) {
      const next = new Uint32Array(this.list.length * 2);
      next.set(this.list);
      this.list = next;
    }
    this.list[this.indices++] = a;
    this.list[this.indices++] = b;
    this.list[this.indices++] = c;
  }
  quad(a: number, b: number, c: number, d: number) {
    this.tri(a, b, c);
    this.tri(a, c, d);
  }
  /** A flat face through the points, counter-clockwise from outside. */
  face(points: V3[]) {
    const n = unit(cross(sub(points[1]!, points[0]!), sub(points[2]!, points[0]!)));
    const ids = points.map((p) => this.vertex(p, n));
    for (let i = 1; i < ids.length - 1; i++) this.tri(ids[0]!, ids[i]!, ids[i + 1]!);
  }
  shape(): Shape {
    const position = new Float32Array(this.count * 3);
    for (let i = 0; i < this.count; i++) for (let k = 0; k < 3; k++) position[i * 3 + k] = this.position[i * 4 + k]!;
    return {
      position,
      normal: this.normal.slice(0, this.count * 4),
      tint: this.tint.slice(0, this.count * 4),
      make: this.make.slice(0, this.count * 4),
      index: this.list.slice(0, this.indices),
      ...(this.fine && { lay: this.lay.slice(0, this.count) }),
    };
  }

  /** How many cuts a circle of radius `r` gets. */
  round(r: number) {
    if (this.fine) return Math.max(10, Math.min(168, Math.round((10 + 62 * Math.sqrt(r)) * Math.min(1.25, this.detail))));
    return Math.max(5, Math.min(72, Math.round((9 + 26 * Math.sqrt(r)) * this.detail)));
  }

  /* ---------- Solids ---------- */
  box(centre: V3, size: V3, turnY = 0) {
    const half: V3 = [size[0] / 2, size[1] / 2, size[2] / 2];
    const b = Math.min(this.edge, 0.2 * Math.min(...size));
    const sign = (corner: number, axis: number) => ((corner >> axis) & 1 ? 1 : -1);
    const axes = [0, 1, 2] as const;
    this.in(at(centre[0], centre[1], centre[2], turnY), () => {
      // Three vertices to a corner, one for each face that meets there, drawn in from the edges by the edge's own radius.
      const ids = Array.from({ length: 8 }, (_, corner) =>
        axes.map((axis) => this.vertex(axes.map((k) => sign(corner, k) * (half[k] - (k === axis ? 0 : b))) as V3, axes.map((k) => (k === axis ? sign(corner, k) : 0)) as V3)),
      );
      for (const axis of axes) {
        const [u, v] = [(axis + 1) % 3, (axis + 2) % 3];
        for (const s of [0, 1]) {
          const corner = (i: number, j: number) => (s << axis) | (i << u) | (j << v);
          const n = axes.map((k) => (k === axis ? s * 2 - 1 : 0)) as V3;
          this.joined([corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)].map((c) => ids[c]![axis]!), n);
          if (!b) continue;
          // The edge along this axis, between the faces of the other two.
          for (const t of [0, 1]) {
            const [a, z] = [(s << u) | (t << v), (s << u) | (t << v) | (1 << axis)];
            this.joined([ids[a]![u]!, ids[z]![u]!, ids[z]![v]!, ids[a]![v]!], axes.map((k) => (k === axis ? 0 : sign(a, k))) as V3);
          }
        }
      }
      if (b) ids.forEach((three, corner) => this.joined(three, axes.map((k) => sign(corner, k)) as V3));
    });
  }
  /** Joins corners into a face that looks along `n`, whichever way round they come. */
  private joined(ids: number[], n: V3) {
    const p = (i: number): V3 => [this.position[ids[i]! * 4]!, this.position[ids[i]! * 4 + 1]!, this.position[ids[i]! * 4 + 2]!];
    const list = dot(cross(sub(p(1), p(0)), sub(p(2), p(0))), turn(this.frame, n)) >= 0 ? ids : [...ids].reverse();
    for (let i = 1; i < list.length - 1; i++) this.tri(list[0]!, list[i]!, list[i + 1]!);
  }

  /**
   * Turns a profile of [radius, height] about y. It runs so that the outside is on its right as it climbs.
   * Corners sharper than about 30 degrees stay corners, with the radius that the paint's finish leaves on an edge. Six cuts
   * make a hexagon with flat sides. `from` and `to` leave a wedge out; `caps` closes the cut, in the paint of `cut` if
   * there is one.
   */
  lathe(profile: [number, number][], options: { cuts?: number; from?: number; to?: number; caps?: boolean; cut?: Paint } = {}) {
    const { from = 0, to = Math.PI * 2, caps = false } = options;
    const widest = profile.reduce((m, p) => Math.max(m, p[0]), 0);
    const whole = Math.abs(to - from) > Math.PI * 2 - 1e-6;
    const cuts = Math.max(whole ? 3 : 1, Math.round((options.cuts ?? this.round(widest)) * (whole ? 1 : Math.abs(to - from) / (Math.PI * 2))));
    const hex = this.fine && options.cuts === 6;
    const n = profile.length - 1;
    const long: number[] = [];
    const facing: [number, number][] = [];
    for (let i = 0; i < n; i++) {
      const [a, b] = [profile[i]!, profile[i + 1]!];
      const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
      long.push(l);
      facing.push([(b[1] - a[1]) / l, -(b[0] - a[0]) / l]);
    }
    const loop = n > 2 && Math.hypot(profile[0]![0] - profile[n]![0], profile[0]![1] - profile[n]![1]) < 1e-9;
    const before = (i: number) => (i > 0 ? i - 1 : loop ? n - 1 : -1);
    const soft = (i: number, j: number) => facing[i]![0] * facing[j]![0] + facing[i]![1] * facing[j]![1] >= 0.86;
    /** How far the corner at the start of segment `i` is taken off. */
    const off = facing.map((_, i) => {
      const j = before(i);
      return j < 0 || soft(i, j) || profile[i]![0] < 1e-6 ? 0 : Math.min(this.edge, 0.2 * long[i]!, 0.2 * long[j]!);
    });
    const ringAt = (p: [number, number], m: [number, number], lay: number) => {
      const first = this.count;
      const put = (a: number, facet: number) => this.vertex([p[0] * Math.cos(a), p[1], p[0] * Math.sin(a)], [m[0] * Math.cos(facet), m[1], m[0] * Math.sin(facet)], lay);
      for (let k = 0; k <= cuts; k++) {
        const a = from + ((to - from) * k) / cuts;
        if (!hex) put(a, a);
        else if (k < cuts) {
          const next = from + ((to - from) * (k + 1)) / cuts;
          put(a, (a + next) / 2);
          put(next, (a + next) / 2);
        }
      }
      return first;
    };
    const blend = (i: number, j: number): [number, number] => {
      const a = facing[i]!;
      if (j < 0 || j >= n || !soft(i, j)) return a;
      const [x, y] = [a[0] + facing[j]![0], a[1] + facing[j]![1]];
      const l = Math.hypot(x, y);
      return [x / l, y / l];
    };
    const band = (low: number, high: number, open: boolean, shut: boolean) => {
      for (let k = 0; k < cuts; k++) {
        const [a, b] = hex ? [k * 2, k * 2 + 1] : [k, k + 1];
        if (open) this.tri(low + a, high + a, low + b);
        if (shut) this.tri(high + a, high + b, low + b);
      }
    };
    const line: [number, number][] = [];
    let run = 0;
    let [last, first] = [-1, -1];
    for (let i = 0; i < n; i++) {
      const [p, q] = [profile[i]!, profile[i + 1]!];
      const d: [number, number] = [(q[0] - p[0]) / long[i]!, (q[1] - p[1]) / long[i]!];
      const end = i + 1 < n ? off[i + 1]! : loop ? off[0]! : 0;
      const [a, b]: [number, number][] = [[p[0] + d[0] * off[i]!, p[1] + d[1] * off[i]!], [q[0] - d[0] * end, q[1] - d[1] * end]];
      const low = ringAt(a!, blend(i, before(i)), run + off[i]!);
      const high = ringAt(b!, blend(i, i + 1), run + long[i]! - end);
      if (off[i]! && last >= 0) band(last, low, true, true);
      if (i === 0) first = low;
      band(low, high, p[0] > 1e-9, q[0] > 1e-9);
      line.push(a!);
      if (end || i === n - 1) line.push(b!);
      run += long[i]!;
      last = high;
    }
    if (loop && off[0]!) band(last, first, true, true);
    if (caps && !whole) {
      const was = [this.rgba, this.how, this.edge] as const;
      if (options.cut) this.use(options.cut);
      for (const [angle, flip] of [[from, false], [to, true]] as const) {
        const [s, c] = [Math.sin(angle), Math.cos(angle)];
        this.flat(line, (p) => [p[0] * c, p[1], p[0] * s], flip ? [-s, 0, c] : [s, 0, -c]);
      }
      [this.rgba, this.how, this.edge] = was;
    }
  }

  /** A flat plate cut to a simple outline, laid into the scene by `lay`, facing `n`. Gives the outline's vertices. */
  flat(outline: [number, number][], lay: (p: [number, number]) => V3, n: V3): number[] {
    const ids = outline.map((p) => this.vertex(lay(p), n));
    const facing = turn(this.frame, n);
    const spot = (i: number): V3 => [this.position[ids[i]! * 4]!, this.position[ids[i]! * 4 + 1]!, this.position[ids[i]! * 4 + 2]!];
    for (const [a, b, c] of clip(outline)) {
      const normal = cross(sub(spot(b), spot(a)), sub(spot(c), spot(a)));
      if (dot(normal, facing) >= 0) this.tri(ids[a]!, ids[b]!, ids[c]!);
      else this.tri(ids[a]!, ids[c]!, ids[b]!);
    }
    return ids;
  }

  /** A plate of the given outline in x and y, from z = `back` to z = `front`. The outline is counter-clockwise. */
  plate(outline: [number, number][], back: number, front: number, smooth = false) {
    const n = outline.length;
    const side = (i: number): V3 => {
      const [a, b] = [outline[(i + n) % n]!, outline[(i + 1 + n) % n]!];
      return unit([b[1] - a[1], a[0] - b[0], 0]);
    };
    const r = Math.min(this.edge, 0.2 * Math.abs(front - back));
    // Both faces are drawn in by the radius of the edge, along the middle of each corner.
    const drawn = !r ? outline : outline.map((p, i): [number, number] => {
      const [a, b] = [side(i - 1), side(i)];
      const m = r / Math.max(0.35, 1 + dot(a, b));
      return [p[0] - (a[0] + b[0]) * m, p[1] - (a[1] + b[1]) * m];
    });
    const faces = ([[front, 1], [back, -1]] as const).map(([z, s]) => this.flat(drawn, (p) => [p[0], p[1], z], [0, 0, s]));
    for (let i = 0; i < n; i++) {
      const j = (i + 1) % n;
      const [a, b] = [outline[i]!, outline[j]!];
      const here = side(i);
      const soft = (o: V3): V3 => (smooth && dot(o, here) > 0.8 ? unit(add(o, here)) : here);
      const [na, nb] = [soft(side(i - 1)), soft(side(i + 1))];
      const [low, lowNext, highNext, high] = [this.vertex([a[0], a[1], back + r], na), this.vertex([b[0], b[1], back + r], nb), this.vertex([b[0], b[1], front - r], nb), this.vertex([a[0], a[1], front - r], na)];
      this.quad(low, lowNext, highNext, high);
      if (!r) continue;
      this.quad(high, highNext, faces[0]![j]!, faces[0]![i]!);
      this.quad(faces[1]![i]!, faces[1]![j]!, lowNext, low);
    }
  }

  /** Straight round bar or pipe between two points, open-ended unless `ends`. */
  rod(a: V3, b: V3, r: number, options: { cuts?: number; ends?: boolean; to?: number } = {}) {
    const d = sub(b, a);
    const l = len(d);
    if (l < 1e-6) return;
    const last = options.to ?? r;
    const n = Math.max(1, Math.ceil(l / this.span));
    const wall = Array.from({ length: n + 1 }, (_, i): [number, number] => [r + ((last - r) * i) / n, (l * i) / n]);
    this.in(along(a, d), () => this.lathe(options.ends ? [[0, 0], ...wall, [0, l]] : wall, { cuts: options.cuts }));
  }

  /** A closed or open section carried along a path without twist. The section is in the plane square to the path. */
  sweep(path: V3[], section: [number, number][], options: { up?: V3; closed?: boolean; smooth?: boolean; ends?: boolean } = {}) {
    const { up, closed = true, smooth = true, ends = false } = options;
    const n = path.length;
    let side: V3 | undefined;
    const rings: number[] = [];
    const m = section.length;
    const wideOf = (i: number) => {
      const [a, b] = [section[(i + m) % m]!, section[(i + 1 + m) % m]!];
      return Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    };
    const edge = (i: number): [number, number] => {
      const [a, b] = [section[(i + m) % m]!, section[(i + 1 + m) % m]!];
      const l = wideOf(i);
      return [(b[1] - a[1]) / l, -(b[0] - a[0]) / l];
    };
    // Rolled and folded steel has rounded corners: each corner of the section is taken off on both sides of itself.
    const off = section.map((_, k) => (smooth || !closed ? 0 : Math.min(this.edge, 0.2 * wideOf(k - 1), 0.2 * wideOf(k))));
    for (let i = 0; i < n; i++) {
      const d = unit(sub(path[Math.min(n - 1, i + 1)]!, path[Math.max(0, i - 1)]!));
      const x: V3 = side ? unit(sub(side, mul(d, dot(side, d)))) : up ? unit(cross(up, d)) : square(d);
      side = x;
      const y = cross(d, x);
      rings.push(this.count);
      for (let k = 0; k < m; k++) {
        const s = section[k]!;
        const put = (e: [number, number], shift = 0) => {
          // `shift` moves along the edge that `e` faces out of.
          const q = [s[0] - e[1] * shift, s[1] + e[0] * shift];
          this.vertex(add(path[i]!, add(mul(x, q[0]!), mul(y, q[1]!))), add(mul(x, e[0]), mul(y, e[1])));
        };
        if (smooth) {
          const [a, b] = [closed || k > 0 ? edge(k - 1) : edge(k), closed || k < m - 1 ? edge(k) : edge(k - 1)];
          put([a[0] + b[0], a[1] + b[1]]);
        } else {
          put(closed || k > 0 ? edge(k - 1) : edge(k), -off[k]!);
          put(closed || k < m - 1 ? edge(k) : edge(k - 1), off[k]!);
        }
      }
    }
    const step = smooth ? 1 : 2;
    const wide = m * step;
    for (let i = 0; i < n - 1; i++) {
      const [r, s] = [rings[i]!, rings[i + 1]!];
      for (let k = 0; k < (closed ? m : m - 1); k++) {
        const [a, b] = [k * step + (smooth ? 0 : 1), ((k + 1) * step) % wide];
        this.quad(r + a, r + b, s + b, s + a);
        if (off[k]!) this.quad(r + k * 2, r + k * 2 + 1, s + k * 2 + 1, s + k * 2);
      }
    }
    if (ends && closed) {
      const both = !smooth && off.some((v) => v > 0);
      const shape = both ? section.flatMap((s, k): [number, number][] => [edge(k - 1), edge(k)].map((e, j) => [s[0] - e[1] * off[k]! * (j ? 1 : -1), s[1] + e[0] * off[k]! * (j ? 1 : -1)])) : section;
      for (const [i, flip] of [[0, true], [n - 1, false]] as const) {
        const d = unit(sub(path[Math.min(n - 1, i + 1)]!, path[Math.max(0, i - 1)]!));
        const first = rings[i]!;
        const lay = shape.map((_, k): V3 => {
          const j = (first + (both ? k : k * step)) * 4;
          return [this.position[j]!, this.position[j + 1]!, this.position[j + 2]!];
        });
        const was = this.frame;
        this.frame = here;
        this.flat(shape, (p) => lay[shape.indexOf(p)]!, turn(was, flip ? mul(d, -1) : d));
        this.frame = was;
      }
    }
  }

  /** Pipe through the given corners with long-radius elbows. */
  pipe(corners: V3[], r: number, options: { bend?: number; cuts?: number; ends?: boolean } = {}) {
    const cuts = options.cuts ?? this.round(r);
    const ring = Array.from({ length: cuts }, (_, i): [number, number] => {
      const a = (i / cuts) * Math.PI * 2;
      return [Math.cos(a) * r, Math.sin(a) * r];
    });
    this.sweep(this.long(elbows(corners, options.bend ?? r * 3, Math.max(3, Math.round(8 * this.detail)))), ring, { ends: options.ends });
  }

  /** A rolled wide-flange beam: depth, flange width, web and flange thickness. */
  beam(a: V3, b: V3, depth = 0.3, width = 0.2, up: V3 = [0, 1, 0]) {
    const [d, w, t, f] = [depth / 2, width / 2, Math.max(0.008, depth * 0.03), Math.max(0.012, depth * 0.05)];
    const section: [number, number][] = [[-w, -d], [w, -d], [w, -d + f], [t, -d + f], [t, d - f], [w, d - f], [w, d], [-w, d], [-w, d - f], [-t, d - f], [-t, -d + f], [-w, -d + f]];
    this.sweep(this.long([a, b]), section, { up: Math.abs(dot(unit(sub(b, a)), up)) > 0.95 ? [1, 0, 0] : up, smooth: false, ends: true });
  }
  /** The same line with a point at least every `span`. */
  long(path: V3[]): V3[] {
    if (this.span === Infinity) return path;
    const out = [path[0]!];
    for (let i = 1; i < path.length; i++) {
      const [a, b] = [path[i - 1]!, path[i]!];
      const n = Math.ceil(len(sub(b, a)) / this.span);
      for (let j = 1; j < n; j++) out.push(add(a, mul(sub(b, a), j / n)));
      out.push(b);
    }
    return out;
  }
  /** Angle iron. */
  angle(a: V3, b: V3, leg = 0.08, up: V3 = [0, 1, 0]) {
    const t = Math.max(0.008, leg * 0.12);
    this.sweep([a, b], [[0, 0], [leg, 0], [leg, t], [t, t], [t, leg], [0, leg]], { up: Math.abs(dot(unit(sub(b, a)), up)) > 0.95 ? [1, 0, 0] : up, smooth: false, ends: true });
  }
  /** A ring of round bar about y. */
  hoop(centre: V3, radius: number, r: number, options: { from?: number; to?: number; axis?: V3; cuts?: number; round?: number } = {}) {
    const { from = 0, to = Math.PI * 2, axis = [0, 1, 0] } = options;
    const n = options.cuts ?? Math.max(6, Math.round((this.round(radius) * Math.abs(to - from)) / (Math.PI * 2)));
    const sides = options.round ?? Math.max(4, Math.round(8 * this.detail));
    const ring = Array.from({ length: sides }, (_, i): [number, number] => [Math.cos((i / sides) * 6.283185) * r, Math.sin((i / sides) * 6.283185) * r]);
    this.in(along(centre, axis), () => {
      this.sweep(Array.from({ length: n + 1 }, (_, i): V3 => {
        const a = from + ((to - from) * i) / n;
        return [Math.cos(a) * radius, 0, Math.sin(a) * radius];
      }), ring);
    });
  }
  sphere(centre: V3, r: number, cuts = this.round(r)) {
    const n = Math.max(4, Math.round(cuts / 2));
    this.in(at(...centre), () => this.lathe(Array.from({ length: n + 1 }, (_, i): [number, number] => {
      const a = -Math.PI / 2 + (Math.PI * i) / n;
      return [Math.max(0, Math.cos(a) * r), Math.sin(a) * r];
    }), { cuts }));
  }
}

/** Points along a pipe: straight runs, and elbows bent to the given radius (tighter where there is no room). */
export function elbows(corners: V3[], bend: number, cuts = 8): V3[] {
  const out: V3[] = [corners[0]!];
  for (let i = 1; i < corners.length - 1; i++) {
    const p = corners[i]!;
    const [before, after] = [sub(p, corners[i - 1]!), sub(corners[i + 1]!, p)];
    const [a, b] = [unit(before), unit(after)];
    const angle = Math.acos(Math.max(-1, Math.min(1, dot(a, b))));
    if (angle < 0.02) continue;
    const room = Math.min(len(before) * (i === 1 ? 1 : 0.5), len(after) * (i === corners.length - 2 ? 1 : 0.5));
    const cut = Math.min(bend * Math.tan(angle / 2), room * 0.98);
    const r = cut / Math.tan(angle / 2);
    const start = sub(p, mul(a, cut));
    const inward = unit(sub(b, mul(a, dot(a, b))));
    const centre = add(start, mul(inward, r));
    const steps = Math.max(2, Math.round((cuts * angle) / (Math.PI / 2)));
    for (let k = 0; k <= steps; k++) {
      const t = (angle * k) / steps;
      out.push(add(centre, add(mul(inward, -Math.cos(t) * r), mul(a, Math.sin(t) * r))));
    }
  }
  out.push(corners[corners.length - 1]!);
  return out;
}

/** Cuts a simple polygon into triangles by its ears. */
function clip(points: [number, number][]): [number, number, number][] {
  const n = points.length;
  let area = 0;
  for (let i = 0; i < n; i++) {
    const [a, b] = [points[i]!, points[(i + 1) % n]!];
    area += a[0] * b[1] - b[0] * a[1];
  }
  const left = Array.from({ length: n }, (_, i) => (area > 0 ? i : n - 1 - i));
  const out: [number, number, number][] = [];
  const side = (a: number, b: number, c: number) => {
    const [p, q, r] = [points[a]!, points[b]!, points[c]!];
    return (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
  };
  let guard = n * n;
  for (let i = 0; left.length > 3 && guard-- > 0; ) {
    const m = left.length;
    const [a, b, c] = [left[(i + m - 1) % m]!, left[i % m]!, left[(i + 1) % m]!];
    const flatHere = side(a, b, c);
    let ear = flatHere > 0;
    if (ear) for (const p of left) if (p !== a && p !== b && p !== c && side(a, b, p) >= 0 && side(b, c, p) >= 0 && side(c, a, p) >= 0) { ear = false; break; }
    if (ear || Math.abs(flatHere) < 1e-14) {
      if (ear) out.push([a, b, c]);
      left.splice(i % m, 1);
      i = Math.max(0, (i % m) - 1);
    } else i = (i + 1) % m;
  }
  if (left.length === 3) out.push([left[0]!, left[1]!, left[2]!]);
  return out;
}

/** A small, steady source of random numbers. */
export function dice(seed: number) {
  let s = seed >>> 0 || 1;
  return () => {
    s ^= s << 13;
    s >>>= 0;
    s ^= s >>> 17;
    s ^= s << 5;
    s >>>= 0;
    return s / 4294967296;
  };
}
