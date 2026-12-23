/**
 * What the close-ups are made of. A drawing says how each surface was made (`Finish` in `plant3d/kit.ts`), and the shader
 * here shows it: the skin of a sand casting, the fine rings a lathe tool leaves and the way they draw out a reflection,
 * the spangle of zinc, the face of a fired brick. `Crevices` finds how much of its surroundings each point can see.
 */
import {
  BackSide, BoxGeometry, Color, DepthTexture, DoubleSide, HalfFloatType, LinearFilter, Mesh, MeshBasicMaterial, MeshStandardMaterial, NearestFilter,
  Group, InstancedMesh, MeshDepthMaterial, OrthographicCamera, PlaneGeometry, RedFormat, RGBADepthPacking, Scene, ShaderChunk, ShaderMaterial, Texture, UnsignedByteType, UnsignedIntType, Vector2, WebGLRenderTarget,
  type PerspectiveCamera, type WebGLRenderer,
} from "three";
import { FINISHES, type Finish } from "../plant3d/kit";
import { NOISE } from "./glsl";

/** Layer of what light passes through: flames, gas, air. It casts no shade into corners. */
export const CLEAR = 1;

const is = (f: Finish) => `(abs(kind - ${FINISHES.indexOf(f)}.) < .5 ? 1. : 0.)`;
/** Where the share of open surroundings is kept, and how big the picture is. All materials here read the same two. */
export const crevices = { shade: { value: new Texture() as Texture | null }, frame: { value: new Vector2(1, 1) }, deep: { value: 0 } };

export function metal(define: "" | "FIRED" | "RUBBER" = "", uniforms: Record<string, { value: unknown }> = {}): MeshStandardMaterial {
  const m = new MeshStandardMaterial({ roughness: 1, metalness: 1, side: DoubleSide });
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, uniforms, crevices);
    const flags = define ? `#define ${define}\n` : "";
    s.vertexShader =
      flags +
      s.vertexShader
        .replace("#include <common>", `#include <common>
attribute vec4 tint; attribute vec4 make; attribute float lay;
varying vec4 vTint; varying vec4 vMake; varying vec3 vOwn; varying float vLay;
#ifdef USE_INSTANCING
attribute float shadeOf;
#endif
#ifdef RUBBER
attribute float run; varying float vRun;
#endif`)
        .replace("#include <begin_vertex>", `#include <begin_vertex>
vTint = vec4(tint.rgb * tint.rgb, tint.a); vMake = make; vOwn = position; vLay = lay;
#ifdef USE_INSTANCING
vTint.rgb *= .72 + .5 * shadeOf; vOwn = position * .07 + shadeOf * 7.;
#endif
#ifdef RUBBER
vRun = run;
#endif`);
    s.fragmentShader =
      flags +
      s.fragmentShader
        .replace("#include <common>", `#include <common>
varying vec4 vTint; varying vec4 vMake; varying vec3 vOwn; varying float vLay;
uniform sampler2D shade; uniform vec2 frame; uniform float deep;${NOISE}
vec3 rough3(vec3 p) { return vec3(noise(p), noise(p + 19.7), noise(p + 43.1)) - .5; }
float ring(float x) { float i = floor(x), f = fract(x); f = f * f * (3. - 2. * f); return mix(fract(sin(i * 91.345) * 47453.5), fract(sin((i + 1.) * 91.345) * 47453.5), f); }
#ifdef FIRED
uniform sampler2D fire; uniform sampler2D glow; uniform float half_; uniform float bore; uniform vec3 lining; uniform vec3 falls; uniform float shell; uniform float bright;
#endif
#ifdef RUBBER
varying float vRun; uniform float slip;
#endif`)
        .replace("#include <color_fragment>", `#include <color_fragment>
float kind = floor(vMake.a * 8.5 + .5);
float sand = ${is("cast")}, turned = ${is("turned")}, fired = ${is("fired")}, zinc = ${is("galvanised")}, forged = ${is("forged")}, crystal = ${is("crystal")}, paint = ${is("painted")};
// Metres that one point of the picture covers. Grain finer than that is left out, or it would crawl.
vec3 stepX = dFdx(vViewPosition), stepY = dFdy(vViewPosition);
float foot = max(length(stepX), length(stepY));
#define SEEN(size) clamp(1.6 - 2.2 * foot / (size), 0., 1.)
float open = mix(1., texture2D(shade, gl_FragCoord.xy / frame).r, deep);
float broad = fbm(vOwn * 5.), close = noise(vOwn * 90.);
vec3 skin = vTint.rgb;
// Dirt keeps to the corners, and hands and tools wear the paint off the edges.
float bend = length(fwidth(vNormal)) / max(foot, 1e-5);
float worn = (paint + sand) * (1. - vMake.r) * smoothstep(170., 420., bend) * smoothstep(.35, .62, noise(vOwn * 38.)) * SEEN(.006);
float grime = (1. - open) * (.35 + .5 * broad);
skin *= mix(1., .86 + .28 * broad, .8 - .55 * turned);
skin *= 1. - grime * (sand + paint + fired * .4) * .75;
skin = mix(skin, vec3(.24, .23, .22), worn * .7);
if (zinc > .5) {
  // Zinc freezes in flat crystals, each at its own angle to the light.
  vec3 q = vOwn * 85.; vec3 c = floor(q); float first = 9., own = 0.;
  for (int i = 0; i < 8; i++) { vec3 o = vec3(i & 1, (i >> 1) & 1, i >> 2); vec3 at = c + o; float d = distance(q, at + .5 * vec3(hash(at), hash(at + 5.), hash(at + 9.))); if (d < first) { first = d; own = hash(at + 3.); } }
  skin *= mix(1., .80 + .40 * own, SEEN(.012));
}
if (fired > .5) skin *= mix(1., .72 + .56 * noise(vOwn * 160.), .55 * SEEN(.006)) * (.9 + .2 * noise(vOwn * 21.));
if (crystal > .5) skin *= .82 + .36 * noise(vOwn * 46.);
diffuseColor.rgb = skin;
#ifdef RUBBER
// The rubber wears grey along the middle, in streaks that the load has drawn, and fines of sulfur settle there. One
// vulcanised splice comes round every 9 m, cut on the slant.
float runs = vRun - slip, half1 = abs(vOwn.z);
float streak = noise(vec3(runs * .8, vOwn.z * 46., 1.)) * .6 + noise(vec3(runs * 3.1, vOwn.z * 17., 7.)) * .4, middle = smoothstep(.40, .16, half1);
diffuseColor.rgb *= 1. + middle * (.5 + 1.1 * streak);
float fines = noise(vec3(runs * 170., vOwn.z * 170., 3.)) * .55 + noise(vec3(runs * 48., vOwn.z * 60., 9.)) * .45;
diffuseColor.rgb = mix(diffuseColor.rgb, vec3(.46, .34, .05), middle * mix(.13, .42 * smoothstep(.50, .74, fines) * (.4 + streak), SEEN(.012)));
float splice = abs(fract((runs + vOwn.z * .35) / 9.) - .5) * 9.;
diffuseColor.rgb *= 1. - .55 * smoothstep(.006, .002, abs(splice - .12)) * SEEN(.012);
#endif
if (vMake.g > .02) {
  // Open grating: bearing bars every 30 mm, cross rods every 100. Too far off to tell apart, it is a screen.
  vec2 q = vOwn.xz / vec2(.1, .03), w = fwidth(q);
  float bars = max(step(.82, fract(q.y)), step(.93, fract(q.x))), fine = clamp(1.5 - max(w.x, w.y) * 2., 0., 1.);
  if (mix(1. - vMake.g, bars, fine) < mix(fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715)))), .5, fine)) discard;
}`)
        .replace("#include <roughnessmap_fragment>", `
float lines = ring(vLay * 210.) * .6 + ring(vLay * 47.) * .4;
float roughnessFactor = vTint.a * (.88 + .28 * broad) + grime * .18;
roughnessFactor = mix(roughnessFactor, vTint.a * (.78 + .5 * lines) + .05 * broad, turned);
roughnessFactor = clamp(roughnessFactor + (1. - SEEN(.003)) * .06 * (sand + forged) - worn * .15, .06, 1.);`)
        .replace("#include <metalnessmap_fragment>", "float metalnessFactor = mix(vMake.r, .75, worn * .8);")
        .replace("#include <normal_fragment_maps>", `#include <normal_fragment_maps>
vec3 bent = normal;
{
  vec3 grain = vec3(0.);
  if (sand > .5) grain = rough3(vOwn * 95.) * .085 * SEEN(.010) + rough3(vOwn * 390.) * .20 * SEEN(.0026);
  else if (fired > .5) grain = rough3(vOwn * 130.) * .24 * SEEN(.008) + rough3(vOwn * 31.) * .07;
  else if (forged > .5) grain = rough3(vOwn * 60.) * .035;
  else if (crystal > .5) grain = rough3(vOwn * 70.) * .16;
  else if (paint > .5) grain = rough3(vOwn * 240.) * .022 * SEEN(.004) + rough3(vOwn * 9.) * .012;
  else if (zinc > .5) grain = rough3(vOwn * 70.) * .03;
  normal = normalize(normal + grain);
  bent = normal;
  if (turned > .5) {
    // Across the tool's lines the surface is rough, and along them it is smooth: that draws a reflection out sideways.
    vec3 r1 = cross(stepY, normal), r2 = cross(normal, stepX); float area = dot(stepX, r1);
    vec3 across = -(dFdx(vLay) * r1 + dFdy(vLay) * r2) * sign(area) / max(abs(area), 1e-12);
    float much = length(across);
    if (much > .2 && much < 5.) {
      across /= much;
      normal = normalize(normal + across * ((ring(vLay * 1250.) - .5) * .20 * SEEN(.0016) + (ring(vLay * 260.) - .5) * .05 * SEEN(.007)));
      vec3 v = normalize(vViewPosition), groove = normalize(cross(normal, across));
      bent = normalize(mix(normal, normalize(cross(cross(groove, v), groove)), .62));
    } else bent = normal;
  }
}`)
        .replace("#include <lights_fragment_maps>", ShaderChunk.lights_fragment_maps.replace("getIBLRadiance( geometryViewDir, geometryNormal, material.roughness )", "getIBLRadiance( geometryViewDir, bent, material.roughness )"))
        .replace("#include <aomap_fragment>", `
{
  // What a corner cannot see does not light it. A mirror there sees less still.
  float seen = saturate(dot(normal, normalize(vViewPosition)));
  float mirror = saturate(pow(seen + open, exp2(-16. * roughnessFactor - 1.)) - 1. + open);
  vec3 tinted = max(vec3(open), ((open * (2.0404 * diffuseColor.rgb - .3324) + (-4.7951 * diffuseColor.rgb + .6417)) * open + (2.7552 * diffuseColor.rgb + .6903)) * open);
  reflectedLight.indirectDiffuse *= tinted;
  reflectedLight.indirectSpecular *= mirror;
  reflectedLight.directDiffuse *= mix(1., open, .35);
  reflectedLight.directSpecular *= mix(1., open, .5);
}`)
        .replace("#include <emissivemap_fragment>", `totalEmissiveRadiance += vTint.rgb * vMake.b * 2.5;
#ifdef FIRED
{
  // Brick is lit by the flame, and glows by itself: at the heat of its wall inside, and less and less on the way out to the shell.
  vec2 at = vec2((vOwn.x + half_) / (2. * half_), atan(vOwn.y, vOwn.z) / 6.2831853);
  vec4 near = texture2D(fire, at);
  float out_ = length(vOwn.yz);
  float inside = step(abs(vOwn.x), half_ + .05) * step(out_, lining.z + .01);
  vec3 through = clamp((vec3(out_) - vec3(bore, lining.xy)) / (lining - vec3(bore, lining.xy)), 0., 1.);
  float hot = near.a - (near.a - shell) * dot(falls, through);
  // Pale brick gives off a little less than dark, and joints and hollows, which see only other hot brick, a little more.
  float gives = mix(1., .74 + .30 * (1. - dot(diffuseColor.rgb, vec3(.3333))) , fired) + .10 * (1. - open);
  totalEmissiveRadiance += inside * bright * (fired * gives * texture2D(glow, vec2(hot, .5)).rgb + near.rgb * diffuseColor.rgb * step(out_, bore + .012));
}
#endif`);
  };
  m.customProgramCacheKey = () => "metal" + define;
  return m;
}

/** A photographer's studio in neutral light: a wide soft box overhead, a tall one to either side, and dark between them. */
export function studio(): Scene {
  const s = new Scene();
  const room = new Mesh(new BoxGeometry(24, 14, 24), new MeshBasicMaterial({ color: new Color(0.085, 0.086, 0.094), side: BackSide }));
  room.position.y = 4;
  s.add(room);
  const panel = (w: number, h: number, at: [number, number, number], hue: [number, number, number]) => {
    const m = new Mesh(new PlaneGeometry(w, h), new MeshBasicMaterial({ color: new Color(...hue), side: DoubleSide }));
    m.position.set(...at);
    m.lookAt(0, 0, 0);
    s.add(m);
  };
  // Overhead, in two leaves with a gap, so that a shaft shows a dark line between two bright ones.
  panel(4.6, 8, [-3, 9, 1], [7.4, 7.5, 7.7]);
  panel(4.6, 8, [3.2, 9, 1], [8.2, 8.0, 7.6]);
  panel(1.7, 8, [-10, 3.2, 3.5], [6.0, 7.2, 9.2]);
  panel(1.9, 8, [10, 3, 1.5], [8.6, 7.0, 5.2]);
  panel(10, 1.4, [0, 2.6, -11], [3.6, 3.8, 4.6]);
  panel(7, 2.2, [1.5, 4.2, 11], [2.3, 2.3, 2.4]);
  // The floor throws a little of it back.
  panel(16, 16, [0, -2.9, 0.01], [0.16, 0.155, 0.16]);
  return s;
}

const solid = new MeshBasicMaterial({ colorWrite: false, side: DoubleSide });
/**
 * Never seen: one shape alone and one in numbers, in what draws the shadows and what draws the corners' depth. Compiled with
 * the scene, they spare the first frame of every machine that work.
 */
export const shades = new Group();
for (const m of [solid, new MeshDepthMaterial({ depthPacking: RGBADepthPacking, side: DoubleSide })]) shades.add(new Mesh(new PlaneGeometry(), m), new InstancedMesh(new PlaneGeometry(), m, 1));
shades.visible = false;

/** How open each point of the picture is to its surroundings, from the depth of what is round it. */
export class Crevices {
  readonly depth: WebGLRenderTarget;
  private raw: WebGLRenderTarget;
  private soft: WebGLRenderTarget;
  private quad = new Mesh(new PlaneGeometry(2, 2));
  private flat = new Scene().add(this.quad);
  private lens = new OrthographicCamera(-1, 1, 1, -1, 0, 1);
  private find: ShaderMaterial;
  private smooth: ShaderMaterial;

  constructor(private renderer: WebGLRenderer) {
    const target = () => new WebGLRenderTarget(4, 4, { format: RedFormat, type: UnsignedByteType, depthBuffer: false, minFilter: LinearFilter, magFilter: LinearFilter });
    this.depth = new WebGLRenderTarget(4, 4, { type: HalfFloatType, minFilter: NearestFilter, magFilter: NearestFilter });
    this.depth.depthTexture = new DepthTexture(4, 4, UnsignedIntType);
    [this.raw, this.soft] = [target(), target()];
    const vertexShader = "varying vec2 at; void main() { at = uv; gl_Position = vec4(position.xy, 0., 1.); }";
    const shared = `
varying vec2 at; uniform sampler2D depth; uniform vec2 pixel; uniform vec2 lens; uniform vec2 range;
float away(vec2 uv) { float z = texture2D(depth, uv).r; return range.x * range.y / (range.y - z * (range.y - range.x)); }
vec3 spot(vec2 uv) { float z = away(uv); return vec3((uv * 2. - 1.) * lens * z, -z); }`;
    this.find = new ShaderMaterial({
      vertexShader,
      fragmentShader: `${shared}
uniform float reach;
void main() {
  vec3 p = spot(at);
  if (-p.z > range.y * .98) { gl_FragColor = vec4(1.); return; }
  // The nearer neighbour on each side is on the same surface.
  vec3 l = p - spot(at - vec2(pixel.x, 0.)), r = spot(at + vec2(pixel.x, 0.)) - p, d = p - spot(at - vec2(0., pixel.y)), u = spot(at + vec2(0., pixel.y)) - p;
  vec3 n = normalize(cross(abs(l.z) < abs(r.z) ? l : r, abs(d.z) < abs(u.z) ? d : u));
  float toss = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715)))) * 6.2831853;
  vec2 far = vec2(reach) / (lens * 2. * -p.z);
  far *= min(1., .22 / far.y);
  float sum = 0.;
  for (int i = 0; i < 18; i++) {
    float t = (float(i) + .5) / 18.; float a = toss + t * 6.2831853 * 5.;
    vec3 v = spot(at + vec2(cos(a), sin(a)) * far * t * t) - p;
    float vv = dot(v, v), vn = dot(v, n) + p.z * .0011;
    float near = max(0., 1. - vv / (reach * reach));
    sum += near * near * max(0., vn) / (sqrt(vv) + reach * .01) * 1.;
  }
  gl_FragColor = vec4(pow(max(0., 1. - sum * 2.3 / 18.), 1.35));
}`,
      uniforms: { depth: { value: this.depth.depthTexture }, pixel: { value: new Vector2() }, lens: { value: new Vector2() }, range: { value: new Vector2() }, reach: { value: 0.2 } },
      depthTest: false,
      depthWrite: false,
    });
    this.smooth = new ShaderMaterial({
      vertexShader,
      fragmentShader: `${shared}
uniform sampler2D raw;
void main() {
  float z = away(at), sum = 0., w = 0.;
  for (int i = -2; i < 2; i++) for (int j = -2; j < 2; j++) {
    vec2 q = at + (vec2(i, j) + .5) * pixel; float k = max(1e-3, 1. - abs(away(q) - z) / (z * .012));
    sum += k * texture2D(raw, q).r; w += k;
  }
  gl_FragColor = vec4(sum / w);
}`,
      uniforms: { depth: { value: this.depth.depthTexture }, pixel: { value: new Vector2() }, lens: { value: new Vector2() }, range: { value: new Vector2() }, raw: { value: this.raw.texture } },
      depthTest: false,
      depthWrite: false,
    });
  }
  /** Has the driver compile both steps ahead of the first picture. */
  compile() {
    for (const [m, to] of [[this.find, this.raw], [this.smooth, this.soft]] as const) {
      this.quad.material = m;
      this.renderer.setRenderTarget(to);
      this.renderer.compile(this.flat, this.lens);
      this.renderer.setRenderTarget(null);
    }
  }
  /** `reach` is how far off a wall still shades a point [m]. The picture is worked out at half its size. */
  look(scene: Scene, camera: PerspectiveCamera, size: Vector2, reach: number) {
    const [w, h] = [Math.max(1, Math.round(size.x / 2)), Math.max(1, Math.round(size.y / 2))];
    if (this.raw.width !== w || this.raw.height !== h) for (const t of [this.depth, this.raw, this.soft]) t.setSize(w, h);
    const r = this.renderer;
    const [auto, layers, was] = [r.shadowMap.autoUpdate, camera.layers.mask, scene.environment];
    r.shadowMap.autoUpdate = false;
    camera.layers.set(0);
    scene.overrideMaterial = solid;
    r.setRenderTarget(this.depth);
    r.clear();
    r.render(scene, camera);
    scene.overrideMaterial = null;
    scene.environment = was;
    camera.layers.mask = layers;
    const tall = Math.tan((camera.fov * Math.PI) / 360);
    for (const [m, to] of [[this.find, this.raw], [this.smooth, this.soft]] as const) {
      m.uniforms.pixel!.value.set(1 / w, 1 / h);
      m.uniforms.lens!.value.set(tall * camera.aspect, tall);
      m.uniforms.range!.value.set(camera.near, camera.far);
      if (m === this.find) m.uniforms.reach!.value = reach;
      this.quad.material = m;
      r.setRenderTarget(to);
      r.render(this.flat, this.lens);
    }
    r.setRenderTarget(null);
    r.shadowMap.autoUpdate = auto;
    crevices.shade.value = this.soft.texture;
    crevices.frame.value.copy(size);
    crevices.deep.value = 1;
  }
}
