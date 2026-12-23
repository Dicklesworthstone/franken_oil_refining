/**
 * Draws the country round the plant: grass that leans with the physics' wind, and a belt of pine woods. A tree of the
 * woods is a picture of one of the page's own grown trees, taken here when the page opens.
 */
import {
  AddEquation, BufferAttribute, CanvasTexture, CustomBlending, DoubleSide, HalfFloatType, InstancedBufferAttribute, InstancedBufferGeometry, LinearFilter,
  LinearMipmapLinearFilter, Mesh, OneFactor, OneMinusSrcAlphaFactor, OrthographicCamera, Scene, ShaderMaterial, Vector2, WebGLRenderTarget, type Texture, type WebGLRenderer,
} from "three";
import { CLUMPS, PICTURES, type Grass, type Woods } from "../plant3d/field";
import { GRASS, WOODS } from "./glsl";

/**
 * Paints four clumps: bahia grass in seed, the same cut short, broomsedge, and dog fennel. A blade droops as its own
 * weight bends it. Above each stands a drift of the same, seven clumps four times as wide, for grass that is far off.
 */
function sward(): Texture {
  const size = 256;
  const canvas = document.createElement("canvas");
  canvas.width = size * CLUMPS;
  canvas.height = size * 2;
  const c = canvas.getContext("2d")!;
  let seed = 77;
  const roll = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const span = (a: number, b: number) => a + (b - a) * roll();
  c.lineCap = "round";
  /** A blade from its foot, `lean` to one side, `long` in the picture's points, and thinner toward its tip. */
  const blade = (x: number, lean: number, long: number, wide: number, hue: string) => {
    const steps = 9;
    let [px, py, a] = [x, 255, lean * 0.45];
    c.strokeStyle = hue;
    for (let i = 0; i < steps; i++) {
      const [nx, ny] = [px + (Math.sin(a) * long) / steps, py - (Math.cos(a) * long) / steps];
      c.lineWidth = wide * (1 - (0.8 * i) / steps);
      c.beginPath();
      c.moveTo(px, py);
      c.lineTo(nx, ny);
      c.stroke();
      // The load at each point is what hangs beyond it.
      a += lean * 0.34 * (1 - i / steps);
      [px, py] = [nx, ny];
    }
    return [px, py, a] as const;
  };
  const cell = (i: number, work: () => void) => {
    for (const drift of [0, 1]) {
      c.save();
      c.beginPath();
      c.rect(i * size, (1 - drift) * size, size, size);
      c.clip();
      c.translate(i * size, (1 - drift) * size);
      if (!drift) work();
      else for (let j = 0; j < 7; j++) {
        c.save();
        const s = span(0.62, 1);
        c.translate(((j + 0.5) / 7) * 208 + span(-8, 8) - 8, size * (1 - s));
        c.scale(s / 4, s);
        work();
        c.restore();
      }
      c.restore();
    }
  };
  for (const [i, long, n] of [[0, 165, 90], [1, 210, 120]] as const) cell(i, () => {
    for (let j = 0; j < n; j++) {
      const green = roll() < 0.72;
      blade(span(58, 198), span(-0.85, 0.85), span(long * 0.45, long), span(2.4, 4.4), green ? `hsl(${span(66, 88)} ${span(24, 38)}% ${span(17, 36)}%)` : `hsl(${span(42, 54)} ${span(26, 40)}% ${span(32, 50)}%)`);
    }
    if (i) return;
    // Bahia grass carries its seed on two arms in a V.
    for (let j = 0; j < 8; j++) {
      const [x, y, a] = blade(span(80, 176), span(-0.32, 0.32), span(150, 205), 2, "hsl(52 28% 40%)");
      for (const s of [-1, 1]) {
        c.strokeStyle = "hsl(46 30% 46%)";
        c.lineWidth = 3;
        c.beginPath();
        c.moveTo(x, y);
        c.lineTo(x + Math.sin(a + s * 0.42) * 34, y - Math.cos(a + s * 0.42) * 34);
        c.stroke();
      }
    }
  });
  // Broomsedge: stiff stems in a tight foot, copper in winter, with white down on the upper half.
  cell(2, () => {
    for (let j = 0; j < 84; j++) {
      const lean = span(-0.5, 0.5);
      const foot = 128 + lean * 52 + span(-12, 12);
      const [x, y] = blade(foot, lean, span(120, 236), span(1.8, 3.4), `hsl(${span(30, 44)} ${span(20, 36)}% ${span(26, 50)}%)`);
      if (j % 3) continue;
      c.fillStyle = "rgb(226 214 194 / .45)";
      for (let q = 0; q < 6; q++) {
        c.beginPath();
        c.arc(x + (foot - x) * q * 0.075 + span(-3, 3), y + (255 - y) * q * 0.075, span(1.2, 2.6), 0, 7);
        c.fill();
      }
    }
  });
  // Dog fennel: a few tall stems feathered all the way up.
  cell(3, () => {
    for (let j = 0; j < 5; j++) {
      const [foot, lean, long] = [span(96, 160), span(-0.22, 0.22), span(175, 240)];
      const [x, y] = blade(foot, lean, long, 3.6, "hsl(34 26% 30%)");
      for (let q = 0; q < 80; q++) {
        const t = 0.16 + 0.84 * roll();
        const [px, py] = [foot + (x - foot) * t ** 1.3, 255 + (y - 255) * t];
        const [s, l] = [roll() < 0.5 ? -1 : 1, span(12, 34) * (1.1 - t * 0.75)];
        c.strokeStyle = `hsl(${span(64, 90)} ${span(20, 32)}% ${span(20, 38)}%)`;
        c.lineWidth = 1.7;
        c.beginPath();
        c.moveTo(px, py);
        c.quadraticCurveTo(px + s * l * 0.6, py - l * 0.35, px + s * l, py - l * 0.95);
        c.stroke();
      }
    }
  });
  const t = new CanvasTexture(canvas);
  t.minFilter = LinearMipmapLinearFilter;
  t.anisotropy = 4;
  return t;
}

const card = (at: number[]) => {
  const g = new InstancedBufferGeometry();
  g.setAttribute("position", new BufferAttribute(new Float32Array(at), 3)).setIndex([0, 1, 2, 0, 2, 3]);
  return g;
};

export interface Sward {
  mesh: Mesh;
  all: number;
  geometry: InstancedBufferGeometry;
  /** The wind at ten metres [m/s], and how far the air has gone by since the page opened [m]. */
  wind: { value: Vector2 };
  gone: { value: Vector2 };
}
type Uniforms = Record<string, { value: unknown }>;
export function sown(g: Grass, time: { value: number }, day: Uniforms): Sward {
  const geometry = card([-0.5, 0, 0, 0.5, 0, 0, 0.5, 1, 0, -0.5, 1, 0]);
  geometry.setAttribute("spot", new InstancedBufferAttribute(g.spot, 4)).setAttribute("size", new InstancedBufferAttribute(g.size, 3)).setAttribute("glow", new InstancedBufferAttribute(g.glow, 3));
  geometry.instanceCount = g.count;
  const [wind, gone] = [{ value: new Vector2() }, { value: new Vector2() }];
  const mesh = new Mesh(geometry, new ShaderMaterial({ vertexShader: GRASS.vertex, fragmentShader: GRASS.fragment, uniforms: { ...day, clumps: { value: sward() }, wind, gone, time }, side: DoubleSide, alphaToCoverage: true }));
  mesh.frustumCulled = false;
  return { mesh, all: g.count, geometry, wind, gone };
}

/** One tree to be photographed: its meshes' maker, given a turn, and how high it is. */
export interface Sitter {
  stand(turn: number): Mesh[];
  height: number;
  wide: number;
  /** The tree as it stands for each of its two pictures. Every new hour photographs the same two. */
  poses?: Scene[];
}
/** Room for a picture of each tree from two sides. */
const [w, h] = [256, 512];
export function empty(): WebGLRenderTarget {
  const album = new WebGLRenderTarget(w * PICTURES, h, { type: HalfFloatType, generateMipmaps: true, minFilter: LinearMipmapLinearFilter, magFilter: LinearFilter });
  album.texture.anisotropy = 4;
  return album;
}
/** Width and height of each picture in the album [m]. */
export const framed = (sitters: Sitter[]) => sitters.flatMap((s) => [s.wide, s.height, s.wide, s.height]);
/** Takes the pictures of one tree, against nothing, in the daylight of the hour. A new hour needs new ones. The first wipes the album. */
export function photographed(renderer: WebGLRenderer, sitters: Sitter[], album: WebGLRenderTarget, i: number) {
  const s = sitters[i]!;
  const [was, cover] = [renderer.autoClear, renderer.getClearAlpha()];
  renderer.autoClear = false;
  renderer.setClearAlpha(0);
  if (!i) {
    // The last picture of an earlier set left its own window open: the whole sheet has to be wiped.
    album.scissorTest = false;
    album.viewport.set(0, 0, album.width, album.height);
    renderer.setRenderTarget(album);
    renderer.clear();
  }
  s.poses ??= [0, 1].map((side) => new Scene().add(...s.stand(side * 1.9 + 0.3)));
  s.poses.forEach((scene, side) => {
    const camera = new OrthographicCamera(-s.wide / 2, s.wide / 2, s.height, 0, 1, 90);
    camera.position.set(0, 0, 45);
    camera.updateMatrixWorld();
    album.viewport.set((i * 2 + side) * w, 0, w, h);
    album.scissor.set((i * 2 + side) * w, 0, w, h);
    album.scissorTest = true;
    renderer.setRenderTarget(album);
    renderer.render(scene, camera);
  });
  renderer.setRenderTarget(null);
  renderer.autoClear = was;
  renderer.setClearAlpha(cover);
}
export function planted(w: Woods, album: Texture, sizes: number[], day: Uniforms): Mesh {
  const geometry = card([-0.5, 0, 0, 0.5, 0, 0, 0.5, 1, 0, -0.5, 1, 0]);
  geometry.setAttribute("spot", new InstancedBufferAttribute(w.spot, 4)).setAttribute("deep", new InstancedBufferAttribute(w.deep, 2));
  geometry.instanceCount = w.count;
  const mesh = new Mesh(
    geometry,
    new ShaderMaterial({
      vertexShader: WOODS.vertex, fragmentShader: WOODS.fragment, side: DoubleSide, transparent: true, depthWrite: false,
      blending: CustomBlending, blendEquation: AddEquation, blendSrc: OneFactor, blendDst: OneMinusSrcAlphaFactor,
      uniforms: { ...day, album: { value: album }, sizes: { value: Array.from({ length: PICTURES }, (_, i) => new Vector2(sizes[i * 2], sizes[i * 2 + 1])) } },
    }),
  );
  mesh.frustumCulled = false;
  // Behind everything that is see-through.
  mesh.renderOrder = -0.5;
  return mesh;
}
