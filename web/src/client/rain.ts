/**
 * Falling rain, as heavy as the airport's gauge says. Marshall and Palmer (1948) give how many drops of each size are in
 * the air at a rate of rain, and Atlas, Srivastava and Sekhon (1973) how fast each size falls. The largest ones near the
 * camera are drawn, each as long as it falls while a shutter is open for a sixtieth of a second. All the others are in
 * the haze, because the airport measured how far one could see through them.
 */
import { DoubleSide, InstancedBufferAttribute, InstancedBufferGeometry, Mesh, PlaneGeometry, ShaderMaterial, type IUniform } from "three";
import { OUT, SKY } from "./glsl";

/** Side of the box of air that the drops fall through, which stands before the camera [m]. */
const BOX = 9;
export const DROPS = { box: BOX };
const RAIN = {
  vertex: `
attribute vec4 drop; uniform float time; uniform vec2 wind; uniform vec2 gone; uniform vec3 middle; uniform float pixel;
varying float vClear; varying float vAcross;
void main() {
  vec3 v = vec3(wind.x, -(9.65 - 10.3 * exp(-.6 * drop.w)), wind.y);
  vec3 p = mod(drop.xyz * ${BOX.toFixed(1)} + vec3(gone.x, v.y * time, gone.y) - middle, ${BOX.toFixed(1)}) + middle - ${(BOX / 2).toFixed(1)};
  vec4 a = viewMatrix * vec4(p, 1.); vec3 m = mat3(viewMatrix) * v / 60.;
  float wide = drop.w * .001, seen = max(wide, -a.z * pixel);
  vec2 along = normalize(m.xy + vec2(1e-6, 0.));
  a.xyz += m * position.y; a.xy += vec2(-along.y, along.x) * position.x * seen;
  vClear = wide / seen; vAcross = position.x * 2.;
  gl_Position = a.z > -.8 ? vec4(2., 2., 2., 1.) : projectionMatrix * a;
}`,
  fragment: `
varying float vClear; varying float vAcross;
${SKY}
void main() {
  // A drop is a small round lens: it shows most of the sky, upside down, whatever stands behind it.
  gl_FragColor = vec4(day(vec3(0., 1., 0.)) * .36, vClear * .55 * (1. - .5 * vAcross * vAcross));
${OUT}
}`,
};

/** `wind` is the air's speed [m/s], and `gone` is how far it has blown by since the page opened [m]. */
export function rain(sky: Record<string, IUniform>, time: IUniform, wind: IUniform, gone: IUniform, small: boolean) {
  const most = small ? 3000 : 9000;
  const g = new InstancedBufferGeometry();
  const quad = new PlaneGeometry(1, 1);
  g.setIndex(quad.index).setAttribute("position", quad.getAttribute("position"));
  const drops = new InstancedBufferAttribute(new Float32Array(most * 4), 4);
  g.setAttribute("drop", drops);
  const [middle, pixel] = [{ value: { x: 0, y: 0, z: 0 } }, { value: 0.001 }];
  const mesh = new Mesh(g, new ShaderMaterial({ vertexShader: RAIN.vertex, fragmentShader: RAIN.fragment, uniforms: { ...sky, time, wind, gone, middle, pixel }, transparent: true, depthWrite: false, side: DoubleSide }));
  mesh.frustumCulled = false;
  mesh.renderOrder = 8;
  mesh.visible = false;
  // Places that fill the box evenly, and a size for each from the same run of numbers.
  const spread = (i: number, by: number) => (0.5 + i * by) % 1;
  return {
    mesh,
    /** Millimetres in the hour. */
    falls(rate: number) {
      mesh.visible = rate > 0;
      if (!rate) return;
      const thins = 4.1 * rate ** -0.21;
      const all = (8000 / thins) * BOX ** 3;
      // Larger than this there are as many drops in the box as are drawn, or fewer.
      const least = Math.max(0.3, Math.log(all / most) / thins);
      g.instanceCount = Math.min(most, Math.round(all * Math.exp(-thins * least)));
      for (let i = 0; i < g.instanceCount; i++) drops.setXYZW(i, spread(i, 0.8191725134), spread(i, 0.6710436067), spread(i, 0.5497004779), Math.min(6, least - Math.log(1 - spread(i, 0.6180339887)) / thins));
      drops.needsUpdate = true;
    },
    /** Keeps the box before the camera. `one` is how wide a point of the picture is, a metre away. */
    before(at: { x: number; y: number; z: number }, ahead: { x: number; y: number; z: number }, one: number) {
      const far = BOX / 2 + 0.5;
      middle.value = { x: at.x + ahead.x * far, y: at.y + ahead.y * far, z: at.z + ahead.z * far };
      pixel.value = one;
    },
  };
}
