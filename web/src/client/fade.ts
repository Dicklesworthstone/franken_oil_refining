/**
 * How a picture changes without a cut or a stall. `Fade` keeps the last frame and lets it thin out over the new one, so a
 * new hour, a new machine or a coarser picture dissolves in. The rest spreads long work over frames: the driver compiles
 * and links by itself, and shapes go to the graphics card one at a time.
 */
import {
  ConstantAlphaFactor, CustomBlending, DoubleSide, FramebufferTexture, LinearFilter, Mesh, MeshBasicMaterial, OneMinusConstantAlphaFactor, OrthographicCamera,
  PlaneGeometry, Scene, ShaderMaterial, Vector2, WebGLRenderTarget, type BufferGeometry, type Object3D, type WebGLRenderer,
} from "three";

export const pause = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));
/** The next frame. A page in the background has none, so there it is a moment later. */
export const frame = () =>
  new Promise<void>((done) => {
    const late = setTimeout(done, 120);
    requestAnimationFrame(() => {
      clearTimeout(late);
      done();
    });
  });
/** Does one part of the work in each frame, or as many as fit into `ms`. A part ends where the work yields. */
export async function sliced<T>(work: Generator<unknown, T>, ms = 0): Promise<T> {
  for (;;) {
    const until = performance.now() + ms;
    do {
      const part = work.next();
      if (part.done) return part.value;
    } while (performance.now() < until);
    await frame();
  }
}

/** Waits until the driver has linked every program that was asked for. A frame that needs one sooner would stand still for it. */
export async function linked(renderer: WebGLRenderer): Promise<void> {
  while (renderer.info.programs?.some((p) => !(p as unknown as { isReady(): boolean }).isReady())) await pause(8);
}

/** What `loaded` draws with. It is nothing to look at: a shape goes to the card whole, whatever is drawn of it. */
const blank = new MeshBasicMaterial({ colorWrite: false, side: DoubleSide });
/** Puts the shapes of `parts` on the graphics card, one after the other, so that the first frame with them does not have to. */
export function* loaded(renderer: WebGLRenderer, parts: Object3D, most = 1_500_000): Generator<void, void> {
  const [scene, lens, target] = [new Scene(), new OrthographicCamera(), new WebGLRenderTarget(1, 1)];
  const shapes = new Set<BufferGeometry>();
  parts.traverse((o) => o instanceof Mesh && shapes.add(o.geometry));
  let sent = 0;
  for (const shape of shapes) {
    const { start, count } = shape.drawRange;
    const stand = new Mesh(shape, blank);
    stand.frustumCulled = false;
    scene.add(stand);
    shape.setDrawRange(0, 0);
    renderer.setRenderTarget(target);
    renderer.render(scene, lens);
    renderer.setRenderTarget(null);
    shape.setDrawRange(start, count);
    scene.remove(stand);
    for (const a of Object.values(shape.attributes)) sent += a.array.byteLength;
    if (sent < most) continue;
    sent = 0;
    yield;
  }
  target.dispose();
}

export class Fade {
  private kept: FramebufferTexture | undefined;
  private readonly size = new Vector2();
  private readonly lens = new OrthographicCamera(-1, 1, 1, -1, 0, 1);
  /** Mixes whole pixels, with their transparency: so much of the old one, and the rest of the new. */
  private readonly paint = new ShaderMaterial({
    vertexShader: "varying vec2 at; void main() { at = uv; gl_Position = vec4(position.xy, 0., 1.); }",
    fragmentShader: "varying vec2 at; uniform sampler2D kept; void main() { gl_FragColor = texture2D(kept, at); }",
    uniforms: { kept: { value: null } },
    transparent: true, depthTest: false, depthWrite: false, toneMapped: false,
    blending: CustomBlending, blendSrc: ConstantAlphaFactor, blendDst: OneMinusConstantAlphaFactor,
  });
  /** Compile it with the scene, or the first dissolve waits for it. */
  readonly quad = new Mesh(new PlaneGeometry(2, 2), this.paint);
  private left = 0;
  private seconds = 0;

  constructor(private readonly renderer: WebGLRenderer) {
    this.quad.frustumCulled = false;
  }
  /** Something of the old picture is still to be seen. */
  get on() {
    return this.left > 0;
  }
  /** Keeps the frame that was drawn just now, in this same task: once a canvas has been shown, its picture is gone. */
  keep() {
    this.renderer.getDrawingBufferSize(this.size);
    if (this.kept?.image.width !== this.size.x || this.kept.image.height !== this.size.y) {
      this.kept?.dispose();
      this.kept = new FramebufferTexture(this.size.x, this.size.y);
      this.kept.minFilter = this.kept.magFilter = LinearFilter;
    }
    this.renderer.copyFramebufferToTexture(this.kept);
    this.paint.uniforms.kept!.value = this.kept;
    [this.left, this.seconds] = [1, 0];
  }
  /** Forgets the kept frame. */
  drop() {
    this.left = 0;
  }
  /** Lets the kept frame go, over so many seconds. */
  release(seconds: number) {
    this.seconds = seconds;
  }
  /** `dt` counts for no more than two frames, so that a slow frame does not become a jump. */
  step(dt: number) {
    if (this.seconds) this.left = Math.max(0, this.left - Math.min(dt, 0.034) / this.seconds);
  }
  /** Draws what is left of the kept frame over the new one. */
  draw() {
    if (!this.left) return;
    this.paint.blendAlpha = this.left * this.left * (3 - 2 * this.left);
    const auto = this.renderer.autoClear;
    this.renderer.autoClear = false;
    this.renderer.render(this.quad, this.lens);
    this.renderer.autoClear = auto;
  }
  dispose() {
    this.kept?.dispose();
    this.paint.dispose();
  }
}
