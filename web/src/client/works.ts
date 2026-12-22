/** The sulfur works: belt, pulleys, heap and loose lumps. The plant behind the headline and the close-up both move them from one pose. */
import { BufferAttribute, BufferGeometry, DynamicDrawUsage, Group, InstancedBufferAttribute, InstancedMesh, Matrix4, Mesh, Quaternion, Vector3, type Material } from "three";
import { Kit, type Shape } from "../plant3d/kit";
import { belt, core, crushed, HEAP, pulley } from "../plant3d/moving";
import { PILE, POSE, type Moved } from "./motion";

/** A drawn shape on the graphics card. */
export function geometry(s: Shape, light?: Uint8Array): BufferGeometry {
  const g = new BufferGeometry();
  g.setAttribute("position", new BufferAttribute(s.position, 3));
  g.setAttribute("normal", new BufferAttribute(s.normal, 4, true));
  g.setAttribute("tint", new BufferAttribute(s.tint, 4, true));
  g.setAttribute("make", new BufferAttribute(s.make, 4, true));
  if (s.lay) g.setAttribute("lay", new BufferAttribute(s.lay, 1));
  if (light) g.setAttribute("light", new BufferAttribute(light, 4, true));
  g.setIndex(new BufferAttribute(s.index, 1));
  return g;
}
export const draw = (work: (k: Kit) => void, detail: number) => {
  const k = new Kit(detail);
  work(k);
  return geometry(k.shape());
};

const SHAPES = 8;
const [m4, q4, p3, s3] = [new Matrix4(), new Quaternion(), new Vector3(), new Vector3()];
/** Lumps of one shape: as many as are asked for, each with its own shade of yellow. */
class Lumps {
  readonly mesh: InstancedMesh;
  private shade: InstancedBufferAttribute;
  /** Which place of the heap each instance is, so that the last one can fill the gap that another leaves. */
  private who: number[] = [];
  constructor(shape: BufferGeometry, paint: Material, room: number) {
    this.mesh = new InstancedMesh(shape.clone(), paint, room);
    this.shade = new InstancedBufferAttribute(new Float32Array(room), 1);
    this.mesh.geometry.setAttribute("shadeOf", this.shade);
    this.mesh.instanceMatrix.setUsage(DynamicDrawUsage);
    this.shade.setUsage(DynamicDrawUsage);
    this.mesh.frustumCulled = false;
    this.mesh.count = 0;
  }
  put(i: number, from: Float32Array, at: number, kind: number, r: number) {
    m4.compose(p3.fromArray(from, at), q4.fromArray(from, at + 4), s3.setScalar(r));
    this.mesh.setMatrixAt(i, m4);
    this.shade.setX(i, (kind * 0.618034) % 1);
  }
  sent() {
    this.mesh.instanceMatrix.needsUpdate = this.shade.needsUpdate = true;
  }
  add(place: number, from: Float32Array, at: number, kind: number, r: number): number {
    if (this.who.length >= this.mesh.instanceMatrix.count) return -1;
    const i = this.who.push(place) - 1;
    this.put(i, from, at, kind, r);
    this.mesh.count = this.who.length;
    return i;
  }
  /** Takes one out and says which place has moved into its slot. */
  drop(i: number): number {
    const last = this.who.length - 1;
    const moved = this.who[last]!;
    if (i < last) {
      this.mesh.getMatrixAt(last, m4);
      this.mesh.setMatrixAt(i, m4);
      this.shade.setX(i, this.shade.getX(last));
      this.who[i] = moved;
    }
    this.who.pop();
    this.mesh.count = last;
    return i < last ? moved : -1;
  }
}

export interface Paints {
  metal: Material;
  rubber: Material;
}
/** `long` is how much of the belt is drawn. `slip` tells the rubber how far it has run. */
export function works(paints: Paints, long: number, detail: number): { group: Group; pose(m: Moved): void } {
  const group = new Group();
  // Under the lumps, where only slits of it show, the heap is one dark cone.
  const middle = new Mesh(draw(core, detail), paints.metal);
  group.add(middle);
  const b = belt(long);
  const loop = new BufferGeometry();
  loop.setAttribute("position", new BufferAttribute(b.position, 3)).setAttribute("normal", new BufferAttribute(b.normal, 3)).setAttribute("run", new BufferAttribute(b.along, 1));
  loop.setAttribute("tint", new BufferAttribute(new Uint8Array(b.along.length * 4).map((_, i) => [52, 50, 52, 214][i % 4]!), 4, true));
  loop.setAttribute("make", new BufferAttribute(new Uint8Array(b.along.length * 4).map((_, i) => (i % 4 === 3 ? 150 : 0)), 4, true));
  loop.setIndex(new BufferAttribute(b.index, 1));
  group.add(new Mesh(loop, paints.rubber));
  const drum = draw(pulley, detail);
  const ends = [0, long].map((s) => {
    const mesh = new Mesh(drum, paints.metal);
    mesh.position.set(-Math.cos(HEAP.slope) * s, HEAP.head - Math.sin(HEAP.slope) * s, 0);
    group.add(mesh);
    return mesh;
  });
  const shapes = Array.from({ length: SHAPES }, (_, seed) => draw((k) => crushed(k, seed + 1, detail >= 1 ? 13 : detail >= 0.8 ? 5 : 0), detail));
  const awake = shapes.map((s) => new Lumps(s, paints.metal, 160));
  const asleep = shapes.map((s) => new Lumps(s, paints.metal, Math.ceil((PILE.places / SHAPES) * 1.5)));
  group.add(...awake.map((l) => l.mesh), ...asleep.map((l) => l.mesh));
  group.traverse((o) => (o.castShadow = o.receiveShadow = true));
  /** Where each place of the heap is drawn: its shape, and its number among those. */
  const drawn = new Int32Array(PILE.places * 2).fill(-1);
  let read = 0;
  function pile() {
    const { log, at } = PILE;
    if (read === log.length) return;
    const fresh = new Set(log.slice(read));
    const touched = new Set<number>();
    read = log.length;
    for (const place of fresh) {
      const [shape, i] = [drawn[place * 2]!, drawn[place * 2 + 1]!];
      if (shape >= 0) {
        touched.add(shape);
        const moved = asleep[shape]!.drop(i);
        if (moved >= 0) drawn[moved * 2 + 1] = i;
        drawn[place * 2] = -1;
      }
      const size = at[place * 8 + 3]!;
      if (!size) continue;
      const kind = Math.floor(size);
      touched.add(kind % SHAPES);
      const next = asleep[kind % SHAPES]!.add(place, at, place * 8, kind, size - kind);
      if (next >= 0) [drawn[place * 2], drawn[place * 2 + 1]] = [kind % SHAPES, next];
    }
    for (const s of touched) asleep[s]!.sent();
  }
  return {
    group,
    pose({ pose, lumps }) {
      middle.position.x = pose[POSE.reach]!;
      const roll = pose[POSE.belt]! / HEAP.pulley;
      for (const e of ends) e.rotation.z = -roll;
      if (!lumps) return;
      const n = awake.map(() => 0);
      for (let i = 0; i < lumps.length; i += 8) {
        const size = lumps[i + 3]!;
        if (!size) continue;
        const kind = Math.floor(size);
        const s = kind % SHAPES;
        if (n[s]! < 160) awake[s]!.put(n[s]!++, lumps, i, kind, size - kind);
      }
      awake.forEach((l, s) => {
        l.mesh.count = n[s]!;
        l.sent();
      });
      pile();
    },
  };
}
