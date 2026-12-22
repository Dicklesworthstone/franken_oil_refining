/**
 * Traces the light of the yard's lamps and writes `media/plant-light.gz`: run it with `bun run light` after changing
 * anything in `yard.ts` or `parts.ts`. For every vertex and every ground texel it sums each lamp by its distance,
 * angle and shadow, then casts rays over the hemisphere for the open sky and for light that comes off its surroundings.
 */
import { gzipSync } from "node:zlib";
import { cpus } from "node:os";
import { join, resolve } from "node:path";
import { BufferAttribute, BufferGeometry, DoubleSide, Ray, Vector3 } from "three";
import { MeshBVH } from "three-mesh-bvh";
import { GROUND, pack, plant, print } from "./light";

/** Lamp colours in linear sRGB: LED floods at 3000 K and 5000 K, the furnace, obstruction red. */
const HUES = { warm: [1, 0.62, 0.3], cool: [0.86, 0.94, 1], fire: [1, 0.36, 0.08], red: [1, 0.05, 0.03] } as const;
const RAYS = Number(process.env.RAYS ?? 40);
const GOLD = Math.PI * (3 - Math.sqrt(5));

function tracer() {
  const { shape, lamps } = plant();
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(shape.position, 3));
  geometry.setIndex(new BufferAttribute(shape.index.slice(), 1));
  const bvh = new MeshBVH(geometry, { maxLeafSize: 6 });
  const index = geometry.index!.array as Uint32Array;
  const ray = new Ray(new Vector3(), new Vector3());
  const thin = (v: number) => shape.make[v * 4 + 1]! / 255;
  /** What a ray meets first. Grating and mesh let part of the light through, by the luck of `chance`. */
  const cast = (o: number[], d: number[], far: number, chance: number) => {
    ray.origin.set(o[0]!, o[1]!, o[2]!);
    ray.direction.set(d[0]!, d[1]!, d[2]!);
    let near = 0;
    for (let tries = 0; tries < 4; tries++) {
      const hit = bvh.raycastFirst(ray, DoubleSide, near, far);
      if (!hit) return undefined;
      const pass = thin(index[hit.faceIndex! * 3]!);
      if (pass <= chance && shape.make[index[hit.faceIndex! * 3]! * 4 + 2]! < 250) return hit;
      near = hit.distance + 0.01;
    }
    return undefined;
  };
  /** Light straight from the lamps at a point that faces `n`. */
  const direct = (p: number[], n: number[], out: number[]) => {
    out[0] = out[1] = out[2] = 0;
    for (const lamp of lamps) {
      const d = [lamp.p[0] - p[0]!, lamp.p[1] - p[1]!, lamp.p[2] - p[2]!];
      const far2 = d[0]! ** 2 + d[1]! ** 2 + d[2]! ** 2;
      const far = Math.sqrt(far2);
      const cos = (d[0]! * n[0]! + d[1]! * n[1]! + d[2]! * n[2]!) / far;
      if (cos <= 0) continue;
      // Floods are aimed down and throw most of their light within 60 degrees of it.
      const down = d[1]! / far;
      const aim = lamp.hue === "fire" || lamp.hue === "red" ? 1 : 0.1 + 0.9 * Math.max(0, Math.min(1, (down + 0.15) / 0.75));
      const e = (lamp.power * 15 * aim * cos) / (far2 + 1.4);
      if (e < 0.004) continue;
      const u = d.map((v) => v / far);
      if (cast(p, u, far - 0.12, 0.5)) continue;
      const hue = HUES[lamp.hue];
      for (let c = 0; c < 3; c++) out[c]! += e * hue[c]!;
    }
  };
  return { shape, lamps, index, cast, direct };
}

/** One worker's share: every `of`th point from `part`. `first` holds direct light once all of it is known. */
interface Ask {
  part: number;
  of: number;
  first?: Float32Array;
}
const verts = (n: number) => n / 3;
const at = (shape: { position: Float32Array; normal: Int8Array }, i: number, total: number) => {
  if (i < total) {
    const n = [0, 1, 2].map((c) => shape.normal[i * 4 + c]! / 127);
    return { p: [0, 1, 2].map((c) => shape.position[i * 3 + c]! + n[c]! * 0.03), n };
  }
  const g = i - total;
  const [x, z] = [g % GROUND.nx, Math.floor(g / GROUND.nx)];
  return { p: [GROUND.x + ((x + 0.5) / GROUND.nx) * GROUND.w, 0.03, GROUND.z + ((z + 0.5) / GROUND.nz) * GROUND.d], n: [0, 1, 0] };
};

if (!Bun.isMainThread) {
  const t = tracer();
  const total = verts(t.shape.position.length);
  const all = total + GROUND.nx * GROUND.nz;
  const ground = (x: number, z: number) => {
    const i = Math.floor(((x - GROUND.x) / GROUND.w) * GROUND.nx);
    const j = Math.floor(((z - GROUND.z) / GROUND.d) * GROUND.nz);
    return i < 0 || j < 0 || i >= GROUND.nx || j >= GROUND.nz ? -1 : total + j * GROUND.nx + i;
  };
  self.onmessage = ({ data }: MessageEvent<Ask>) => {
    const out: number[] = [];
    const e = [0, 0, 0];
    for (let i = data.part; i < all; i += data.of) {
      const { p, n } = at(t.shape, i, total);
      if (!data.first) {
        t.direct(p, n, e);
        out.push(e[0]!, e[1]!, e[2]!);
        continue;
      }
      // Cosine-weighted rays, turned by the point's own number so that neighbours do not share a pattern.
      const first = data.first;
      const side = Math.abs(n[1]!) > 0.9 ? [1, 0, 0] : [0, 1, 0];
      const x = [side[1]! * n[2]! - side[2]! * n[1]!, side[2]! * n[0]! - side[0]! * n[2]!, side[0]! * n[1]! - side[1]! * n[0]!];
      const l = Math.hypot(...x);
      for (let c = 0; c < 3; c++) x[c]! /= l;
      const y = [n[1]! * x[2]! - n[2]! * x[1]!, n[2]! * x[0]! - n[0]! * x[2]!, n[0]! * x[1]! - n[1]! * x[0]!];
      let sky = 0;
      const sum = [0, 0, 0];
      for (let r = 0; r < RAYS; r++) {
        const u = (r + 0.5) / RAYS;
        const a = r * GOLD + (i % 97) * 0.7;
        const [q, h] = [Math.sqrt(u), Math.sqrt(1 - u)];
        const d = [0, 1, 2].map((c) => x[c]! * Math.cos(a) * q + y[c]! * Math.sin(a) * q + n[c]! * h);
        const hit = t.cast(p, d, 60, ((r * 0.618) % 1) * 0.98 + 0.01);
        const floor = d[1]! < -1e-4 ? -p[1]! / d[1]! : Infinity;
        if (hit && hit.distance < floor) {
          const f = hit.faceIndex! * 3;
          for (let c = 0; c < 3; c++) {
            let light = 0;
            for (let v = 0; v < 3; v++) light += (first[t.index[f + v]! * 3 + c]! * (t.shape.tint[t.index[f + v]! * 4 + c]! / 255) ** 2) / 3;
            sum[c]! += light;
          }
        } else if (floor < 60) {
          const g = ground(p[0]! + d[0]! * floor, p[2]! + d[2]! * floor);
          if (g >= 0) for (let c = 0; c < 3; c++) sum[c]! += first[g * 3 + c]! * 0.24;
        } else if (d[1]! > 0) sky++;
      }
      out.push(first[i * 3]! + sum[0]! / RAYS, first[i * 3 + 1]! + sum[1]! / RAYS, first[i * 3 + 2]! + sum[2]! / RAYS, sky / RAYS);
    }
    postMessage(new Float32Array(out));
  };
} else {
  const started = performance.now();
  const { shape, lamps } = plant();
  const total = verts(shape.position.length);
  const all = total + GROUND.nx * GROUND.nz;
  const of = Math.max(2, Math.min(8, Math.floor(cpus().length / 2)));
  const crew = Array.from({ length: of }, () => new Worker(import.meta.path));
  const pass = async (width: number, first?: Float32Array) => {
    const out = new Float32Array(all * width);
    await Promise.all(
      crew.map(
        (w, part) =>
          new Promise<void>((done, fail) => {
            w.onerror = (e) => fail(Error(e.message));
            w.onmessage = ({ data }: MessageEvent<Float32Array>) => {
              for (let j = 0; j < data.length / width; j++) for (let c = 0; c < width; c++) out[(part + j * of) * width + c] = data[j * width + c]!;
              done();
            };
            w.postMessage({ part, of, first } satisfies Ask);
          }),
      ),
    );
    return out;
  };
  const light = await pass(4, await pass(3));
  for (const w of crew) w.terminate();
  const bytes = new Uint8Array(4 * all);
  bytes.set(pack(light.subarray(0, total * 4)), 0);
  bytes.set(pack(light.subarray(total * 4)), total * 4);
  const file = gzipSync(bytes, { level: 9 });
  const dir = resolve(import.meta.dir, "../../media");
  await Bun.write(join(dir, "plant-light.gz"), file);
  await Bun.write(join(dir, "plant-light.json"), `${JSON.stringify({ print: print(shape), vertices: total })}\n`);
  console.log(`${total} vertices, ${lamps.length} lamps, ${of} workers, ${((performance.now() - started) / 1000).toFixed(1)} s, ${Math.round(file.length / 1024)} KB`);
}
