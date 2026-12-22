/**
 * The light of one real hour, for every shader of the yard. `motion/src/sky.rs` works out the sky from where the sun
 * stood, the air, NASA's haze and the clouds that the airport reported; here it becomes a texture, nine numbers of
 * diffuse light, the sun's own light with its shadows, and how far one can see. One unit is a white wall under the
 * plant's own lamps, which give it `LAMP_LUX`.
 */
import {
  DataTexture, DataUtils, DepthTexture, FloatType, HalfFloatType, LessEqualCompare, LinearFilter, Matrix4, OrthographicCamera, RGBAFormat, Vector3, WebGLRenderTarget,
  type Object3D, type Scene, type Texture, type WebGLRenderer,
} from "three";

/** What `sky_of` puts before its picture. The order is that of `sky` in `motion/src/sky.rs`. */
export const SKY_HEAD = 20;
const [ROUND, UP] = [49, 25];
/** The lamps go out once a tenth of the daylight, which is what reaches under the decks, gives as much as they do. */
const LAMPS_OUT = 450;
/** What pale concrete and grass send back up of the light that falls on them. */
const GROUND_KEEPS = 0.18;
/** The part of the scene that the sun's shadows are drawn for [m]: the plant, and the trees that could shade it. */
const SHADED = [[-60, 60], [0, 34], [-64, 34]] as const;

export interface Daylight {
  /** Shared by every material that stands outdoors. */
  uniforms: Record<string, { value: unknown }>;
  /** Takes on a sky, and how much water stands on the slab [mm]. */
  take(sky: Float32Array, wet: number): void;
  /** Draws the sun's shadows. Whatever is in `hidden` throws none. */
  cast(renderer: WebGLRenderer, scene: Scene, hidden: (Object3D | undefined)[]): void;
  /** How far the camera's iris is open for this light. */
  exposure: number;
  /** Share of full brightness that a lamp's glare keeps against the daylight. */
  glare: { value: number };
}

/** Diffuse light on a surface, by the way it faces: nine numbers for each colour stand for the whole sky (Ramamoorthi and Hanrahan 2001). */
export function diffuse(radiance: (d: [number, number, number]) => [number, number, number], bounce: [number, number, number], sunX: number, sunZ: number): number[][] {
  const sum = Array.from({ length: 9 }, () => [0, 0, 0]);
  const add = (x: number, y: number, z: number, share: number, c: readonly number[]) => {
    const b = [1, y, z, x, x * y, y * z, 3 * y * y - 1, x * z, x * x - z * z];
    for (let i = 0; i < 9; i++) for (let k = 0; k < 3; k++) sum[i]![k]! += b[i]! * share * c[k]!;
  };
  const [rows, turns] = [48, 96];
  for (let j = 0; j < rows; j++) {
    const [low, high] = [((j / rows) ** 2 * Math.PI) / 2, (((j + 1) / rows) ** 2 * Math.PI) / 2];
    const h = (low + high) / 2;
    const share = ((Math.sin(high) - Math.sin(low)) * 2 * Math.PI) / turns;
    for (let a = 0; a < turns; a++) {
      const t = ((a + 0.5) / turns) * 2 * Math.PI;
      const [c, s, l] = [Math.cos(t), Math.sin(t), Math.cos(h)];
      const [x, z] = [(sunX * c - sunZ * s) * l, (sunZ * c + sunX * s) * l];
      add(x, Math.sin(h), z, share, radiance([x, Math.sin(h), z]));
      add(x, -Math.sin(h), z, share, bounce);
    }
  }
  // Each term's own constant squared, times how much of it a matt surface keeps, over pi.
  const keep = [0.282095 ** 2, ...Array(3).fill((2 / 3) * 0.488603 ** 2), 1.092548 ** 2 / 4, 1.092548 ** 2 / 4, 0.315392 ** 2 / 4, 1.092548 ** 2 / 4, 0.546274 ** 2 / 4] as number[];
  return sum.map((v, i) => v.map((q) => q * keep[i]!));
}

/** The clear sky's picture as a function of direction, as the shader reads it. */
export function reader(sky: Float32Array): (d: [number, number, number]) => [number, number, number] {
  const flat = Math.hypot(sky[0]!, sky[2]!) || 1;
  const [sx, sz] = [sky[0]! / flat, sky[2]! / flat];
  const cover = sky[14]!;
  return ([x, y, z]) => {
    const l = Math.hypot(x, z) || 1;
    const a = (Math.acos(Math.max(-1, Math.min(1, (x * sx + z * sz) / l))) / Math.PI) * (ROUND - 1);
    const h = Math.sqrt((Math.asin(Math.max(0, Math.min(1, y))) * 2) / Math.PI) * (UP - 1);
    const [i, j] = [Math.min(ROUND - 2, Math.floor(a)), Math.min(UP - 2, Math.floor(h))];
    const [u, v] = [a - i, h - j];
    return [0, 1, 2].map((c) => {
      const at = (p: number, q: number) => sky[SKY_HEAD + (q * ROUND + p) * 3 + c]!;
      const clear = (at(i, j) * (1 - u) + at(i + 1, j) * u) * (1 - v) + (at(i, j + 1) * (1 - u) + at(i + 1, j + 1) * u) * v;
      // A sky under full cloud is three times as bright overhead as at the horizon: the CIE's standard overcast sky.
      return clear * (1 - cover) + (cover * sky[11 + c]! * 3 * (1 + 2 * Math.max(0, y))) / 7;
    }) as [number, number, number];
  };
}

/** Room for the sun's shadows, which the graphics card compares and smooths by itself. */
function depths(size: number): DepthTexture {
  const t = new DepthTexture(size, size, FloatType);
  t.compareFunction = LessEqualCompare;
  t.minFilter = t.magFilter = LinearFilter;
  return t;
}

/** All the daylight that falls on level ground. */
const level = (sky: Float32Array) => [0, 1, 2].map((c) => sky[8 + c]! + sky[5 + c]! * Math.max(0, sky[1]!));
const bright = (c: readonly number[]) => c[0]! * 0.2126 + c[1]! * 0.7152 + c[2]! * 0.0722;
/**
 * How a camera takes this light: its white balance, and how far it opens. It goes halfway to making the light on the
 * ground neutral, so a blue dawn stays blue. It meters three parts of sky in the view to one of ground, as one does
 * against the light. It never opens so far that a night looks like a day.
 */
export function seen(sky: Float32Array, lamps: number): [balance: [number, number, number], exposure: number] {
  const ground = level(sky).map((v, c) => v + lamps * [0.36, 0.23, 0.12][c]! + 1e-4);
  const pull = ground.map((v) => Math.sqrt(bright(ground) / v));
  const keep = bright(ground) / bright(ground.map((v, c) => v * pull[c]!));
  const look = reader(sky);
  let [sum, n] = [0, 0];
  for (let a = -30; a <= 30; a += 5) for (let e = 1; e < 20; e += 3) {
    const [q, h] = [(a * Math.PI) / 180, (e * Math.PI) / 180];
    sum += Math.log(bright(look([Math.sin(q) * Math.cos(h), Math.sin(h), -Math.cos(q) * Math.cos(h)])) + 0.02);
    n++;
  }
  const meter = Math.exp((0.75 * sum) / n) * (0.2 * bright(ground)) ** 0.25;
  return [pull.map((v) => v * keep) as [number, number, number], Math.min(1.2, 0.32 / meter)];
}

export function daylight(small: boolean): Daylight {
  const half = new Uint16Array(ROUND * UP * 4);
  const map = new DataTexture(half, ROUND, UP, RGBAFormat, HalfFloatType);
  map.minFilter = map.magFilter = LinearFilter;
  const sh = Array.from({ length: 9 }, () => new Vector3());
  const [sunAt, sunHue, cloudHue, air] = [new Vector3(0, -1, 0), new Vector3(), new Vector3(), new Vector3(0, 1500, 1e-4)];
  const lampOn = new Vector3(1, 1, 1);
  // A shadow sampler must always hold a depth texture. This one stands in before sunrise, and while the real one is drawn.
  const none = depths(1);
  none.needsUpdate = true;
  const shade: { value: Texture } = { value: none };
  const shadeAt = new Matrix4();
  const [wet, casting] = [{ value: 1 }, { value: 0 }];
  let target: WebGLRenderTarget | undefined;
  const it: Daylight = {
    uniforms: { skyMap: { value: map }, sh: { value: sh }, sunAt: { value: sunAt }, sunHue: { value: sunHue }, cloudHue: { value: cloudHue }, air: { value: air }, lampOn: { value: lampOn }, shade, shadeAt: { value: shadeAt }, wet, casting },
    glare: { value: 1 },
    exposure: 1,
    take(measured, water) {
      const lamps = measured[17]! < LAMPS_OUT ? 1 : 0;
      const [balance, exposure] = seen(measured, lamps);
      // Light adds up, so what the camera does to its colours can be done to every source of it instead.
      const sky = measured.slice();
      for (const at of [5, 8, 11]) for (let c = 0; c < 3; c++) sky[at + c]! *= balance[c]!;
      for (let i = SKY_HEAD; i < sky.length; i++) sky[i]! *= balance[(i - SKY_HEAD) % 3]!;
      for (let i = 0; i < ROUND * UP; i++) {
        for (let c = 0; c < 3; c++) half[i * 4 + c] = DataUtils.toHalfFloat(Math.min(60000, sky[SKY_HEAD + i * 3 + c]!));
        half[i * 4 + 3] = DataUtils.toHalfFloat(1);
      }
      map.needsUpdate = true;
      sunAt.set(sky[0]!, sky[1]!, sky[2]!).normalize();
      sunHue.set(sky[5]!, sky[6]!, sky[7]!);
      cloudHue.set(sky[11]!, sky[12]!, sky[13]!);
      air.set(sky[14]!, Math.max(60, sky[15]!), sky[16]!);
      lampOn.set(...balance).multiplyScalar(lamps);
      wet.value = Math.max(0, Math.min(1, water));
      const flat = Math.hypot(sky[0]!, sky[2]!) || 1;
      const kept = GROUND_KEEPS * (1 - 0.4 * wet.value);
      diffuse(reader(sky), level(sky).map((v) => v * kept) as [number, number, number], sky[0]! / flat, sky[2]! / flat).forEach((v, i) => sh[i]!.set(v[0]!, v[1]!, v[2]!));
      it.exposure = exposure;
      it.glare.value = lamps * Math.min(1, 0.55 * (exposure / 0.035) ** 0.25);
    },
    cast(renderer, scene, hidden) {
      shade.value = none;
      if (sunHue.x + sunHue.y <= 0 || sunAt.y <= 0) return;
      if (!target) {
        const size = small ? 1024 : Math.min(4096, renderer.capabilities.maxTextureSize);
        target = new WebGLRenderTarget(size, size);
        target.depthTexture = depths(size);
      }
      // An eye far off in the sun, square to its light, that just takes in the plant.
      const eye = new OrthographicCamera();
      eye.position.copy(sunAt).multiplyScalar(300).add(new Vector3(0, 0, -15));
      eye.lookAt(0, 0, -15);
      eye.updateMatrixWorld();
      const [lo, hi, p] = [new Vector3(1e9, 1e9, 1e9), new Vector3(-1e9, -1e9, -1e9), new Vector3()];
      for (const x of SHADED[0]) for (const y of SHADED[1]) for (const z of SHADED[2]) {
        p.set(x, y, z).applyMatrix4(eye.matrixWorldInverse);
        lo.min(p);
        hi.max(p);
      }
      [eye.left, eye.right, eye.bottom, eye.top, eye.near, eye.far] = [lo.x, hi.x, lo.y, hi.y, 1, -lo.z + 5];
      eye.updateProjectionMatrix();
      const were = hidden.map((o) => o?.visible);
      for (const o of hidden) if (o) o.visible = false;
      casting.value = 1;
      renderer.setRenderTarget(target);
      renderer.clear();
      renderer.render(scene, eye);
      renderer.setRenderTarget(null);
      casting.value = 0;
      hidden.forEach((o, i) => o && (o.visible = were[i]!));
      shadeAt.set(0.5, 0, 0, 0.5, 0, 0.5, 0, 0.5, 0, 0, 0.5, 0.5, 0, 0, 0, 1).multiply(eye.projectionMatrix).multiply(eye.matrixWorldInverse);
      shade.value = target.depthTexture!;
    },
  };
  return it;
}
