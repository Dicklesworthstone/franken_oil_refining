/** Parts that move in the yard as well as in the close-ups: the cooler's fan, crushed sulfur, the heap and the belt. */
import { add, at, cross, dice, dot, len, mul, paint, square, sub, unit, type Kit, type V3 } from "./kit";
import { P } from "./parts";

const TAU = Math.PI * 2;
export const FAN = { radius: 1.75, blades: 5 };
/** Repose of crushed sulfur, the radius of the heap's foot and of the cone under its lumps, and the belt's slope, pulley and height. */
export const HEAP = { repose: 0.610_865_238, base: 5.4, core: 5.18, slope: 0.244_346_095, pulley: 0.25, head: 5.6 };

const CLAMP = paint(0x6b7077, 0.5, 0.75, { finish: "forged" });
/**
 * The fan's rotor about +y, blowing up. `blade` is what the physics solved for: radius share, chord and pitch of each
 * section. The sections are cambered plates of 12 percent thickness, the camber the rotor model was given.
 */
export function fanRotor(k: Kit, blade: Float32Array) {
  const NECK = k.detail >= 0.8 ? 7 : 3;
  const stations = blade.length / 3 + NECK;
  const around = Math.max(10, Math.round(26 * k.detail));
  const section = Array.from({ length: around }, (_, i): [number, number] => {
    // Along the chord from the trailing edge, over the top to the nose, and back underneath.
    const a = (i / around) * TAU;
    const x = (1 + Math.cos(a)) / 2;
    const t = 0.6 * (0.2969 * Math.sqrt(x) - 0.126 * x - 0.3516 * x * x + 0.2843 * x ** 3 - 0.1036 * x ** 4);
    const camber = 4 * 0.035 * x * (1 - x);
    return [x - 0.42, camber + Math.sign(Math.sin(a)) * t];
  });
  for (let b = 0; b < FAN.blades; b++) {
    k.use(P.aluminium).in(at(0, 0, 0, (b / FAN.blades) * TAU), () => {
      const rings: number[][] = [];
      // The first few stations are the neck, where the round shank opens out into the blade.
      const spot = (at1: number, i: number): V3 => {
        const s = Math.max(0, at1 - NECK);
        const [root, chord, pitch] = [blade[s * 3]! * FAN.radius, blade[s * 3 + 1]!, blade[s * 3 + 2]!];
        const t = Math.min(1, at1 / NECK);
        const r = at1 < NECK ? root - 0.13 * (1 - t) : root;
        const open = t * t * (3 - 2 * t);
        const a = (i / around) * TAU;
        const x = section[i]![0] * chord * open + Math.cos(a) * 0.036 * (1 - open);
        const y = section[i]![1] * chord * open + Math.sin(a) * 0.036 * (1 - open);
        // It turns from +x toward -z, so the nose leads that way and rises with the pitch.
        const [c, q] = [Math.cos(pitch), Math.sin(pitch)];
        return [r, y * c - x * q, x * c + y * q];
      };
      for (let s = 0; s < stations; s++) {
        rings.push(
          section.map((_, i) => {
            const p = spot(s, i);
            const along1 = sub(spot(s, (i + 1) % around), spot(s, (i + around - 1) % around));
            const span = sub(spot(Math.min(stations - 1, s + 1), i), spot(Math.max(0, s - 1), i));
            return k.vertex(p, unit(cross(along1, span)));
          }),
        );
      }
      for (let s = 0; s < stations - 1; s++) for (let i = 0; i < around; i++) k.quad(rings[s]![i]!, rings[s + 1]![i]!, rings[s + 1]![(i + 1) % around]!, rings[s]![(i + 1) % around]!);
      const end = section.map((_, i) => k.vertex(spot(stations - 1, i), [1, 0, 0]));
      for (let i = 1; i < around - 1; i++) k.tri(end[0]!, end[i + 1]!, end[i]!);
      // Round shank and the clamp that sets the pitch.
      const fine = k.detail >= 0.8;
      k.use(P.steel).rod([0.14, 0, 0], [blade[0]! * FAN.radius - 0.12, 0, 0], 0.0359, { cuts: fine ? 32 : 10 });
      if (!fine) k.box([0.2, 0, 0], [0.12, 0.11, 0.13]);
      else {
        // Two half shells grip the shank between the hub's plates. Four bolts go through plates and shells alike.
        for (const s of [-1, 1]) k.use(CLAMP).in([[0, 0, 1], [0, s, 0], [s, 0, 0], [0.2, 0, 0]], () => k.plate([[-0.068, 0.0015], [-0.0365, 0.0015], ...Array.from({ length: 13 }, (_, i): [number, number] => [-0.0365 * Math.cos((i / 12) * Math.PI), 0.0015 + 0.0365 * Math.sin((i / 12) * Math.PI)]), [0.0365, 0.0015], [0.068, 0.0015], [0.068, 0.055], [-0.068, 0.055]], -0.055, 0.055));
        for (const dx of [-0.035, 0.035]) for (const dz of [-0.052, 0.052]) {
          for (const s of [-1, 1]) k.use(P.bolt).in([[1, 0, 0], [0, s, 0], [0, 0, 1], [0.2 + dx, 0.0745 * s, dz]], () => {
            k.lathe([[0.0135, 0], [0.0135, 0.002], [0, 0.002]], { cuts: 20 });
            k.lathe([[0.0105, 0.002], [0.0105, 0.01], [0.009, 0.0115], [0, 0.0115]], { cuts: 6 });
            if (s > 0) k.lathe([[0.006, 0.0115], [0.006, 0.018], [0, 0.019]], { cuts: 12 });
          });
        }
      }
      k.use(P.aluminium);
    });
  }
  k.use(P.galvanised).lathe([[0, -0.0745], [0.268, -0.0745], [0.27, -0.0725], [0.27, -0.057], [0.268, -0.055], [0.12, -0.055], [0.12, 0.055], [0.268, 0.055], [0.27, 0.057], [0.27, 0.0725], [0.268, 0.0745], [0, 0.0745]]);
  if (k.detail >= 0.8) {
    // The bush that draws the hub tight on its shaft, a tenth of a turn off the bolts' line.
    k.use(CLAMP).lathe([[0.092, 0.0745], [0.092, 0.092], [0.088, 0.096], [0.037, 0.096]], { cuts: 48 });
    for (let i = 0; i < 6; i++) k.use(P.bolt).in(at(Math.cos((i / 6) * TAU + 0.3) * 0.066, 0.096, Math.sin((i / 6) * TAU + 0.3) * 0.066), () => k.lathe([[0.0125, 0], [0.0125, 0.0085], [0.011, 0.01], [0, 0.01]], { cuts: 6 }));
  }
}

/**
 * A crushed lump of about unit radius. Sulfur has no planes of its own to split along: it breaks like glass, in flat and
 * slightly uneven faces. So this is a block with `breaks` pieces knocked off it, each along a plane.
 */
export function crushed(k: Kit, seed: number, breaks: number) {
  const roll = dice(seed * 7919 + 13);
  const long: V3 = [1.18, 0.98 - 0.12 * roll(), 0.9 - 0.1 * roll()];
  const c = [-1, 1];
  let faces: V3[][] = [0, 1, 2].flatMap((axis) => c.map((s) => {
    const [u, v] = [(axis + 1) % 3, (axis + 2) % 3];
    const round = s > 0 ? [[-1, -1], [1, -1], [1, 1], [-1, 1]] : [[-1, -1], [-1, 1], [1, 1], [1, -1]];
    return round.map(([a, b]) => { const p: V3 = [0, 0, 0]; p[axis] = s; p[u] = a!; p[v] = b!; return p; });
  }));
  const breakOff = (n: V3, d: number) => {
    const edge: V3[] = [];
    faces = faces.flatMap((face) => {
      const kept: V3[] = [];
      face.forEach((p, i) => {
        const q = face[(i + 1) % face.length]!;
        const [a, b] = [dot(p, n) - d, dot(q, n) - d];
        if (a <= 0) kept.push(p);
        if (a <= 0 !== b <= 0) {
          const at1 = add(p, mul(sub(q, p), a / (a - b)));
          kept.push(at1);
          edge.push(at1);
        }
      });
      return kept.length > 2 ? [kept] : [];
    });
    if (edge.length < 3) return;
    const middle = mul(edge.reduce((s, p) => add(s, p), [0, 0, 0] as V3), 1 / edge.length);
    const x = square(n);
    const y = cross(n, x);
    const turned = edge.map((p) => ({ p, a: Math.atan2(dot(sub(p, middle), y), dot(sub(p, middle), x)) })).sort((a, b) => a.a - b.a);
    faces.push(turned.filter((t, i) => len(sub(t.p, turned[(i + 1) % turned.length]!.p)) > 1e-4).map((t) => t.p));
  };
  // Every corner of the block goes first, or it would still look like a block.
  for (let i = 0; i < 8; i++) breakOff(unit([(i & 1 ? 1 : -1) * (0.5 + roll()), (i & 2 ? 1 : -1) * (0.5 + roll()), (i & 4 ? 1 : -1) * (0.5 + roll())]), 0.86 + 0.24 * roll());
  for (let i = 0; i < breaks; i++) breakOff(unit([roll() * 2 - 1, roll() * 2 - 1, roll() * 2 - 1]), 0.8 + 0.2 * roll());
  k.use(P.sulfur);
  for (const face of faces) if (face.length > 2) k.face(face.map((p): V3 => [p[0] * long[0], p[1] * long[1], p[2] * long[2]]));
}

/** What lies under the lumps of the heap, its axis over the origin. */
export function core(k: Kit) {
  k.use(paint(0x3f3008, 1, 0, { finish: "crystal" }));
  k.lathe([[HEAP.core, 0], [0, HEAP.core * Math.tan(HEAP.repose)]], { cuts: 72 });
}

/** The belt as one closed loop in the conveyor's frame. The paint's `thin` slot is free here: the page moves the ribs. */
export function belt(from: number): { position: Float32Array; along: Float32Array; index: Uint32Array; normal: Float32Array } {
  const { slope, pulley, head } = HEAP;
  const d: V3 = [Math.cos(slope), Math.sin(slope), 0];
  const n: V3 = [-Math.sin(slope), Math.cos(slope), 0];
  const spot = (s: number, off: number, z: number): V3 => add(add([0, head, 0], add(mul(d, -s), mul(n, off))), [0, 0, z]);
  // Across the belt: flat in the middle, troughed at 35 degrees outside. Flat again as it nears a pulley.
  const wide = [-0.45, -0.3, -0.15, 0, 0.15, 0.3, 0.45];
  const position: number[] = [];
  const along: number[] = [];
  const normal: number[] = [];
  const index: number[] = [];
  let rows = 0;
  const row = (centre: (z: number, lift: number) => V3, up: V3, trough: number, s: number) => {
    for (const z of wide) {
      const rise = Math.max(0, Math.abs(z) - 0.15);
      const p = centre(z - Math.sign(z) * rise * (1 - Math.cos(0.61)) * trough, rise * Math.sin(0.61) * trough);
      position.push(...p);
      const m = unit(add(up, [0, 0, -Math.sign(z) * (rise > 0 ? 0.6 : 0) * trough]));
      normal.push(...m);
      along.push(s);
    }
    if (rows++) for (let i = 0; i < wide.length - 1; i++) {
      const a = (rows - 2) * wide.length + i;
      index.push(a, a + 1, a + wide.length + 1, a, a + wide.length + 1, a + wide.length);
    }
  };
  const steps = Math.round(from / 0.4);
  for (let i = steps; i >= 0; i--) {
    const s = (from * i) / steps;
    row((z, lift) => spot(s, pulley + lift, z), n, Math.min(1, s / 0.9, (from - s) / 0.9), from - s);
  }
  const wrap = 14;
  for (let i = 1; i <= wrap; i++) {
    const a = (Math.PI * i) / wrap;
    const up = add(mul(n, Math.cos(a)), mul(d, Math.sin(a)));
    row((z) => add(add([0, head, 0], mul(up, pulley)), [0, 0, z]), up, 0, from + a * pulley);
  }
  for (let i = 1; i <= steps; i++) {
    const s = (from * i) / steps;
    row((z) => spot(s, -pulley, z), mul(n, -1), 0, from + Math.PI * pulley + s);
  }
  for (let i = 1; i <= wrap; i++) {
    const a = (Math.PI * i) / wrap;
    const up = add(mul(n, -Math.cos(a)), mul(d, -Math.sin(a)));
    row((z) => add(spot(from, 0, z), mul(up, pulley)), up, 0, 2 * from + Math.PI * pulley + a * pulley);
  }
  return { position: new Float32Array(position), along: new Float32Array(along), normal: new Float32Array(normal), index: new Uint32Array(index) };
}

/** Head or tail pulley, lagged in rubber, about z. */
export function pulley(k: Kit) {
  k.in([[1, 0, 0], [0, 0, 1], [0, -1, 0], [0, 0, 0]], () => {
    k.use(P.rubber).lathe([[HEAP.pulley - 0.012, -0.48], [HEAP.pulley - 0.006, -0.47], [HEAP.pulley - 0.006, 0.47], [HEAP.pulley - 0.012, 0.48]]);
    k.use(P.grey).lathe([[0, -0.46], [0.2, -0.46], [0.235, -0.48], [HEAP.pulley - 0.012, -0.48]]);
    k.lathe([[HEAP.pulley - 0.012, 0.48], [0.235, 0.48], [0.2, 0.46], [0, 0.46]]);
    k.use(P.bright).rod([0, -0.72, 0], [0, 0.82, 0], 0.045, { ends: true });
    for (const s of [-0.462, 0.462]) for (let i = 0; i < 5; i++) k.use(P.dark).in(at(Math.cos((i / 5) * TAU) * 0.13, s, Math.sin((i / 5) * TAU) * 0.13), () => k.lathe([[0.034, -0.004], [0.034, 0.004], [0, 0.004]], { cuts: 12 }));
  });
}
