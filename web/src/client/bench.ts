/**
 * The cutaway machines. One canvas shows one machine at a time: `plant3d/machines.ts` draws its parts in the worker,
 * and the physics crate says where each part is. Nothing here is keyframed. A visitor turns the machine by hand,
 * picks a view, and sets the load it has to carry.
 */
import { ACESFilmicToneMapping, CircleGeometry, DirectionalLight, InstancedMesh, Mesh, PCFSoftShadowMap, PerspectiveCamera, PMREMGenerator, Scene, ShadowMaterial, SRGBColorSpace, Vector2, Vector3, type Object3D } from "three";
import { exhibits, type Exhibit, type Name } from "../exhibits";
import { BLOW, COMP } from "../plant3d/machines";
import { FLOOR, SLAB } from "../plant3d/turbine";
import { reformer } from "./beds";
import { cracking } from "./cracking";
import { crusted } from "./crust";
import { firebox } from "./firebox";
import { spinning } from "./wheels";
import { gasworks } from "./gasworks";
import { crude } from "./trays";
import { blower, compressor, cooler, FLAME_STEPS, furnace, spill, sulfur, type Build, type Shown } from "./builds";
import { chip } from "./chip";
import { Fade, frame as nextFrame, linked, loaded, pause, sliced } from "./fade";
import { CLEAR, crevices, Crevices, shades, studio } from "./metal";
import { facts, fill, filled, machine, override, POSE, SHOWS, turn, watch, type Moved } from "./motion";

const TAU = Math.PI * 2;
const BAR = 1e5;
/** The layer that the camera looks at when it tries a new machine. `CLEAR` is the one of things that let light through. */
const TRIAL = 2;

/** How each machine is run: which physics, how fast against real time, and which supply its slider sets. */
const SLOW = { compressor: 1 / 8, blower: 1 / 60, cooler: 1 / 8 };
const RUNS: Record<Name, { build: Build; shows: number; slow: [number, number, number]; flame: number; sets?: "hydrogen" | "steam" | "air" | "recovered"; floor: number; dim?: number }> = {
  compressor: { build: compressor, shows: SHOWS.compressor, slow: [SLOW.compressor, 0, 0], flame: 0, sets: "hydrogen", floor: COMP.floor - 0.2 },
  blower: { build: blower, shows: SHOWS.blower, slow: [0, SLOW.blower, 0], flame: 0, sets: "air", floor: BLOW.floor - 0.275 },
  flame: { build: furnace, shows: SHOWS.flame, slow: [0, 0, 0], flame: FLAME_STEPS, sets: "air", floor: -1.89, dim: 0.42 },
  cooler: { build: cooler, shows: SHOWS.cooler, slow: [0, 0, SLOW.cooler], flame: 0, sets: "steam", floor: -2.35 },
  sulfur: { build: sulfur, shows: SHOWS.sulfur, slow: [0, 0, 0], flame: 0, sets: "recovered", floor: 0 },
  crude: { build: crude, shows: 0, slow: [0, 0, 0], flame: 0, floor: -0.3 },
  cracker: { build: cracking, shows: 0, slow: [0, 0, 0], flame: 0, floor: -0.3 },
  gas: { build: gasworks, shows: 0, slow: [0, 0, 0], flame: 0, floor: -0.3 },
  reformer: { build: reformer, shows: 0, slow: [0, 0, 0], flame: 0, floor: -0.3 },
  steam: { build: firebox, shows: 0, slow: [0, 0, 0], flame: 0, floor: -0.3, dim: 0.6 },
  exchanger: { build: crusted, shows: 0, slow: [0, 0, 0], flame: 0, floor: 0 },
  turbine: { build: spinning, shows: 0, slow: [0, 0, 0], flame: 0, floor: FLOOR - SLAB },
};

/**
 * Wires the section up, in parts, so that the page can move in between. It sets up its canvas at once, which stops the page
 * for a moment, and draws its first machine when it is `wanted`. It rests whenever it is off the screen.
 */
export async function bench(root: HTMLElement, calm: boolean, wanted: Promise<unknown>, open: (id: string) => void) {
  const stage = root.querySelector<HTMLElement>(".bench-stage")!;
  const canvas = stage.querySelector("canvas")!;
  const tabs = [...root.querySelectorAll<HTMLButtonElement>("[role=tab]")];
  const small = matchMedia("(max-width: 899px)").matches;
  const renderer = chip({ canvas, alpha: true });
  renderer.outputColorSpace = SRGBColorSpace;
  renderer.toneMapping = ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.05;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFSoftShadowMap;
  renderer.setClearAlpha(0);
  const fade = new Fade(renderer);
  const scene = new Scene();
  await nextFrame();
  const env = new PMREMGenerator(renderer);
  scene.environment = env.fromScene(studio(), 0.02).texture;
  env.dispose();
  await nextFrame();
  const camera = new PerspectiveCamera(30, 1, 0.02, 200);
  camera.layers.enable(CLEAR);
  // Phones do without the shade in the corners.
  const corners = small ? undefined : new Crevices(renderer);
  const picture = new Vector2();
  const sun = new DirectionalLight(0xfff1df, 2.5);
  sun.castShadow = true;
  sun.shadow.mapSize.setScalar(small ? 1024 : 2048);
  sun.shadow.radius = 4;
  scene.add(sun, sun.target);
  const rim = new DirectionalLight(0xcfe0ff, 1.1);
  scene.add(rim, rim.target, spill);
  // The floor fades into the page, so the machine stands on it and not in a box.
  const floor = new Mesh(new CircleGeometry(1, 72).rotateX(-Math.PI / 2), new ShadowMaterial({ transparent: true }));
  floor.material.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, crevices);
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec2 vR;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvR = position.xz;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec2 vR; uniform sampler2D shade; uniform vec2 frame; uniform float deep;")
      .replace("#include <tonemapping_fragment>", "float lit = getShadowMask() * mix(1., texture2D(shade, gl_FragCoord.xy / frame).r, deep), rim = pow(smoothstep(1., .1, length(vR)), 1.6); gl_FragColor = vec4(mix(vec3(.0035, .003, .006), vec3(.036, .029, .056), lit), rim * mix(.92, .8, lit));\n#include <tonemapping_fragment>");
  };
  floor.receiveShadow = true;
  scene.add(floor);

  // What draws the shadows and the corners' depth, for shapes that stand alone and for those that come in numbers.
  scene.add(shades);
  for (const [target, o] of [[corners?.depth ?? null, shades], [null, floor], [null, fade.quad]] as const) {
    renderer.setRenderTarget(target);
    renderer.compile(o, camera, scene);
    renderer.setRenderTarget(null);
  }
  corners?.compile();
  // The lights shine in this layer too: it is where a new machine is tried.
  for (const light of [sun, rim, spill]) light.layers.enable(TRIAL);

  /* ---------- Machines, each built the first time it is asked for ---------- */
  const built = new Map<Name, Promise<Shown>>();
  /** The machine on the canvas, and the one whose tab is open. They differ while the next one is being built. */
  let now: { is: Exhibit; shown?: Shown } = { is: exhibits[0]! };
  let asked = now.is;
  let view = 0;
  let latest: Moved | undefined;
  /** The machine on the canvas has just changed, and waits for its first pose. */
  let fresh = false;
  let clock = 0;
  const eye = { yaw: 0, pitch: 0, far: 1, at: new Vector3() };
  const want = { yaw: 0, pitch: 0, far: 1, at: new Vector3() };
  let sway = 0;
  let held = calm;
  const panelOf = (id: Name) => root.querySelector<HTMLElement>(`#bench-${id}`)!;
  const tags = [...stage.querySelectorAll<HTMLElement>("[data-of]")].map((el) => ({ el, text: el.querySelector("b")!, of: el.dataset.of as Name, at: new Vector3(...(JSON.parse(el.dataset.at!) as [number, number, number])), wide: 0, tall: 0, step: 0, dx: "", up: "" }));
  const loop = stage.querySelector<SVGElement>(".loop");

  /** Some views go along with the slider. */
  function ride() {
    const v = now.is.views[view]!;
    if (!v.rides || !now.shown?.level) return;
    want.at.y = now.shown.level();
    want.at.x = v.at[0] + (now.shown.across?.() ?? 0);
  }
  function aim(to: number, jump: boolean) {
    view = to;
    stage.classList.toggle("near", view > 0);
    for (const b of panelOf(asked.id).querySelectorAll<HTMLElement>("[data-view]")) b.setAttribute("aria-pressed", String(Number(b.dataset.view) === view));
    // A view of a machine that is still on its way waits for it.
    if (now.is !== asked) return;
    const v = now.is.views[view]!;
    want.yaw = v.yaw;
    want.pitch = v.pitch;
    want.far = v.far;
    want.at.set(...v.at);
    ride();
    if (jump) {
      eye.yaw = v.yaw;
      eye.pitch = v.pitch;
      eye.far = v.far;
      eye.at.copy(want.at);
    }
  }
  /**
   * Draws one part of each kind into a single point of the canvas. The graphics card makes its last preparations at the first
   * draw of a kind, and no frame that anyone sees should wait for that.
   */
  function* tried(group: Object3D): Generator<void, void> {
    const kinds = new Map<string, Mesh>();
    group.traverse((o) => {
      if (o instanceof Mesh) kinds.set([o.material.uuid, o instanceof InstancedMesh, Object.keys(o.geometry.attributes), o.castShadow].join(), o);
    });
    let looked = false;
    for (const o of kinds.values()) {
      const [culled, sees, shown] = [o.frustumCulled, camera.layers.mask, now.shown?.group];
      o.frustumCulled = false;
      o.layers.enable(TRIAL);
      camera.layers.set(TRIAL);
      if (shown) shown.visible = false;
      group.visible = true;
      renderer.setScissor(0, 0, 1, 1);
      renderer.setScissorTest(true);
      // The corners' picture has the whole machine in it.
      if (!looked) corners?.look(scene, camera, renderer.getDrawingBufferSize(picture), 0.1);
      looked = true;
      renderer.render(scene, camera);
      renderer.setScissorTest(false);
      group.visible = false;
      if (shown) shown.visible = true;
      camera.layers.mask = sees;
      o.layers.disable(TRIAL);
      o.frustumCulled = culled;
      draw();
      yield;
    }
  }
  /** Draws a machine up and puts it on the graphics card, a part in each frame. Nothing of it shows yet. */
  const make = (id: Name) => {
    let machined = built.get(id);
    if (!machined) {
      machined = (async () => {
        const [known, drawn] = await Promise.all([facts(), machine(id, id === "cooler" ? (small ? 0.78 : 1) : small ? 1.2 : 1.5)]);
        await nextFrame();
        const shown = await RUNS[id].build(drawn, known, small);
        shown.group.visible = false;
        await nextFrame();
        scene.add(shown.group);
        renderer.compile(shown.group, camera, scene);
        await linked(renderer);
        await sliced(loaded(renderer, shown.group));
        await sliced(tried(shown.group));
        return shown;
      })();
      built.set(id, machined);
      machined.catch(() => built.delete(id));
    }
    return machined;
  };
  async function show(id: Name) {
    const is = (asked = exhibits.find((e) => e.id === id)!);
    const ready = make(id);
    stage.classList.add("waiting");
    open(id);
    view = 0;
    aim(0, false);
    const slider = panelOf(id).querySelector<HTMLInputElement>("[data-load]")!;
    load(slider);
    const run = RUNS[id];
    // The last machine runs on until this one stands ready, and its names have gone by then.
    const [shown] = await Promise.all([ready, id === "cooler" && filled(), now.shown && pause(160)]);
    if (asked !== is) return;
    if (now.shown) {
      draw();
      if (width && latest) fade.keep();
      now.shown.group.visible = false;
      spill.intensity = 0;
    }
    now = { is, shown };
    load(slider);
    latest = undefined;
    fresh = true;
    for (const t of tags) [t.el.hidden, t.wide, t.step] = [t.of !== id, 0, 0];
    if (loop) loop.toggleAttribute("hidden", id !== "compressor");
    held = calm;
    sway = 0;
    aim(view, true);
    shown.group.visible = true;
    // Light, shadow and floor to the size of what stands there.
    const big = is.views[0]!.far * 0.42;
    const [cx, cy, cz] = is.views[0]!.at;
    // The furnace has a light of its own, so the studio's is turned down for it.
    const dim = run.dim ?? 1;
    [sun.intensity, rim.intensity, scene.environmentIntensity] = [2.5 * dim, 1.1 * dim, dim];
    sun.target.position.set(cx, cy, cz);
    sun.position.set(cx + big * 0.9, cy + big * 2.2, cz + big * 1.5);
    const c = sun.shadow.camera;
    c.left = c.bottom = -big * 1.15;
    c.right = c.top = big * 1.15;
    c.near = big * 0.4;
    c.far = big * 6;
    c.updateProjectionMatrix();
    sun.shadow.normalBias = big * 0.004;
    rim.target.position.copy(sun.target.position);
    rim.position.set(cx - big * 1.6, cy + big * 0.9, cz - big * 1.8);
    floor.position.set(cx, run.floor, cz);
    floor.scale.setScalar(big * 3.1);
    if (calm) {
      for (let i = 0; i < 6; i++) setTimeout(() => turn(performance.now()), i * 40);
    }
    wake();
  }

  /* ---------- Load ---------- */
  function load(slider: HTMLInputElement) {
    const at = Number(slider.value) / 100;
    // The track starts at 5, so its fill does too.
    slider.style.setProperty("--at", `${((at - 0.05) / 0.0095).toFixed(1)}%`);
    const { sets } = RUNS[asked.id];
    override(sets ? { [sets]: at } : {});
    // A machine that is still being built hears of it when it comes on.
    if (now.is === asked) {
      now.shown?.load?.((at - 0.05) / 0.95);
      ride();
      if (calm) wake();
    }
    if (calm) for (let i = 0; i < 6; i++) setTimeout(() => turn(performance.now()), i * 40);
  }

  /* ---------- Frame ---------- */
  let [width, height] = [0, 0];
  const p = new Vector3();
  function resize() {
    const box = stage.getBoundingClientRect();
    if (!box.width || !box.height) return;
    [width, height] = [box.width, box.height];
    const ratio = Math.min(devicePixelRatio || 1, small ? 1.75 : 2);
    // Every new size wipes the canvas, so it is set once, and only if it is one.
    if (canvas.width !== Math.floor(width * ratio) || canvas.height !== Math.floor(height * ratio)) renderer.setDrawingBufferSize(width, height, ratio);
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
    draw();
  }
  function draw() {
    if (!width) return;
    if (!now.shown || !latest) {
      // The next machine has not moved yet, so the last one's picture stands.
      if (fade.on) {
        renderer.clear();
        fade.draw();
      }
      return;
    }
    // Narrow screens stand further back, so the machine keeps its whole width.
    const fit = Math.max(1, (now.is.slim ?? 1.62) / camera.aspect);
    const yaw = eye.yaw + Math.sin(sway * 0.24) * 0.17;
    const far = eye.far * fit;
    camera.position.set(eye.at.x + Math.sin(yaw) * Math.cos(eye.pitch) * far, eye.at.y + Math.sin(eye.pitch) * far, eye.at.z + Math.cos(yaw) * Math.cos(eye.pitch) * far);
    camera.position.y = Math.max(camera.position.y, RUNS[now.is.id].floor + 0.05);
    camera.lookAt(eye.at);
    camera.near = far * 0.04;
    // Close to one part, what stands behind it still belongs in the picture.
    camera.far = far * 12 + now.is.views[0]!.far;
    camera.updateProjectionMatrix();
    camera.updateMatrixWorld();
    corners?.look(scene, camera, renderer.getDrawingBufferSize(picture), Math.min(0.4, far * 0.055));
    renderer.render(scene, camera);
    fade.draw();
    names();
  }
  /** Puts each part's name over it: inside the frame, and on a longer leader where two names would meet. */
  function names() {
    const taken: [left: number, top: number, right: number, bottom: number][] = [];
    for (const t of tags) {
      if (t.of !== now.is.id) continue;
      if (!t.wide) [t.wide, t.tall] = [t.text.offsetWidth, t.text.offsetHeight];
      p.copy(t.at).project(camera);
      const [x, y] = [((p.x + 1) / 2) * width, ((1 - p.y) / 2) * height];
      const left = Math.max(6, Math.min(width - 6 - t.wide, x - t.wide / 2));
      const top = (step: number) => y - 14 - t.tall - step * (t.tall + 4);
      const free = (step: number, room: number) => taken.every(([l, u, r, d]) => left - room > r || left + t.wide + room < l || top(step) - room > d || top(step) + t.tall + room < u);
      // A name keeps its place while that is free, and comes down only when there is room to spare.
      if (!free(t.step, 2) || (t.step > 0 && free(t.step - 1, 9))) t.step = [0, 1, 2, 3].find((s) => free(s, 4)) ?? 0;
      taken.push([left, top(t.step), left + t.wide, top(t.step) + t.tall]);
      // The leader of a raised name runs behind the names below it.
      t.el.style.transform = `translate(${x.toFixed(1)}px, ${y.toFixed(1)}px)`;
      const [dx, up] = [`${(left + t.wide / 2 - x).toFixed(1)}px`, `${t.step * (t.tall + 4)}px`];
      // Only a new value is written: each of these has the browser lay the name out and paint it again.
      if (t.dx !== dx) t.text.style.setProperty("--dx", (t.dx = dx));
      if (t.up === up) continue;
      t.text.style.setProperty("--up", (t.up = up));
      t.el.style.zIndex = String(4 - t.step);
    }
  }
  /** Pressure against volume in the head end of the right-hand cylinder, and where the gas is on it now. */
  function trace(m: Moved) {
    if (!loop || !m.indicator) return;
    const [ratio, n] = [COMP.crank / COMP.rod, m.indicator.length];
    const spot = (theta: number, bar: number) => {
      const x = COMP.crank * Math.cos(theta) + COMP.rod * Math.sqrt(1 - (ratio * Math.sin(theta)) ** 2);
      const swept = (COMP.crank + COMP.rod - x) / (2 * COMP.crank);
      return `${(30 + swept * 146).toFixed(1)} ${(104 - ((bar - 15) / 50) * 90).toFixed(1)}`;
    };
    const line = Array.from(m.indicator, (bar, i) => spot(((i + 0.5) / n) * TAU, bar));
    loop.querySelector(".line")!.setAttribute("d", `M${line.join("L")}Z`);
    const [cx, cy] = spot(m.pose[POSE.crank]!, m.pose[POSE.ends]! / BAR).split(" ");
    const dot = loop.querySelector("circle")!;
    dot.setAttribute("cx", cx!);
    dot.setAttribute("cy", cy!);
  }
  let told = 0;
  function moved(m: Moved, dt: number, shows: number) {
    const needs = RUNS[now.is.id].shows;
    if (!now.shown || (shows & needs) !== needs) return;
    latest = m;
    now.shown.pose(m, dt);
    if (now.is.id === "compressor") trace(m);
    const t = performance.now();
    if (t - told > 140 || calm || fresh) {
      told = t;
      const out = panelOf(now.is.id).querySelectorAll("[data-read]");
      now.shown.read(m).forEach((v, i) => (out[i]!.textContent = typeof v === "number" ? v.toLocaleString("en-US") : v));
    }
    if (fresh) {
      fresh = false;
      if (now.is === asked) stage.classList.remove("waiting");
      if (!used()) override({});
      stage.classList.add("live");
      // Out of sight there are no frames for a dissolve. The last machine would wait there, and show when the reader comes back.
      if (onScreen) fade.release(0.45);
      else settle();
      wake();
    }
    if (calm) draw();
  }
  let frame = 0;
  let onScreen = false;
  /** The panels whose slider and readings are in sight. On a phone they stand so far below the machine that it may be gone by then. */
  const hands = new Set<Element>();
  const used = () => onScreen || hands.size > 0;
  /** Ends a dissolve that nobody sees. */
  const settle = () => {
    fade.drop();
    draw();
  };
  // A machine that has just come on gets its first picture and its readings also when the reader has scrolled on to its words.
  const wake = () => {
    if (!frame && (used() || fresh) && now.shown && !document.hidden) frame = requestAnimationFrame(tick);
  };
  function tick(t: number) {
    frame = 0;
    const dt = Math.min(0.05, (t - clock) / 1000 || 0.016);
    clock = t;
    if (!calm) turn(t);
    // Out of sight only the readings go on, and nothing is drawn.
    if (!onScreen && !fresh) return void (calm || wake());
    fade.step(dt);
    if (!held) sway += dt;
    const ease = 1 - Math.exp(-dt * 6);
    eye.yaw += (want.yaw - eye.yaw) * ease;
    eye.pitch += (want.pitch - eye.pitch) * ease;
    eye.far += (want.far - eye.far) * ease;
    eye.at.lerp(want.at, ease);
    draw();
    const settled = Math.abs(want.yaw - eye.yaw) + Math.abs(want.pitch - eye.pitch) + Math.abs(want.far - eye.far) + want.at.distanceTo(eye.at) < 1e-3;
    if (!calm || !settled || fade.on) wake();
  }
  watch({
    ask: () => {
      if (!(used() || fresh) || !now.shown) return undefined;
      const { shows, slow, flame } = RUNS[now.is.id];
      return { shows, slow, flame };
    },
    moved,
  });

  /* ---------- Hands ---------- */
  const touches = new Map<number, [number, number]>();
  let spread = 0;
  stage.addEventListener("pointerdown", (e) => {
    if ((e.target as Element).closest("button, input")) return;
    // The slow turn hands over where it is, without a jump.
    if (!held) {
      eye.yaw += Math.sin(sway * 0.24) * 0.17;
      want.yaw = eye.yaw;
      sway = 0;
      held = true;
    }
    touches.set(e.pointerId, [e.clientX, e.clientY]);
    canvas.setPointerCapture(e.pointerId);
    stage.classList.add("held");
  });
  stage.addEventListener("pointermove", (e) => {
    const was = touches.get(e.pointerId);
    if (!was) return;
    const [dx, dy] = [e.clientX - was[0], e.clientY - was[1]];
    touches.set(e.pointerId, [e.clientX, e.clientY]);
    if (touches.size === 2) {
      const [a, b] = [...touches.values()];
      const d = Math.hypot(a![0] - b![0], a![1] - b![1]);
      if (spread) zoom(spread / d);
      spread = d;
      return;
    }
    want.yaw -= dx * 0.006;
    // A finger that moves up or down scrolls the page.
    if (e.pointerType !== "touch") want.pitch = Math.max(-0.35, Math.min(1.35, want.pitch + dy * 0.005));
    wake();
  });
  const release = (e: PointerEvent) => {
    touches.delete(e.pointerId);
    spread = 0;
    if (!touches.size) stage.classList.remove("held");
  };
  for (const type of ["pointerup", "pointercancel", "lostpointercapture"] as const) stage.addEventListener(type, release);
  const zoom = (by: number) => {
    const base = now.is.views[0]!.far;
    want.far = Math.max(base * 0.06, Math.min(base * 1.35, want.far * by));
    wake();
  };
  canvas.addEventListener("keydown", (e) => {
    const act: Record<string, () => void> = {
      ArrowLeft: () => (want.yaw -= 0.18), ArrowRight: () => (want.yaw += 0.18),
      ArrowUp: () => (want.pitch = Math.min(1.35, want.pitch + 0.12)), ArrowDown: () => (want.pitch = Math.max(-0.35, want.pitch - 0.12)),
      "+": () => zoom(0.85), "=": () => zoom(0.85), "-": () => zoom(1.18),
    };
    if (!act[e.key]) return;
    e.preventDefault();
    held = true;
    act[e.key]!();
    wake();
  });
  root.addEventListener("click", (e) => {
    const b = (e.target as Element).closest<HTMLElement>("[data-machine],[data-view],[data-zoom]");
    if (!b) return;
    if (b.dataset.machine) {
      if (b.dataset.machine !== asked.id) void show(b.dataset.machine as Name).catch(off);
    }
    else if (b.dataset.zoom) zoom(b.dataset.zoom === "in" ? 0.75 : 1.33);
    else {
      aim(Number(b.dataset.view), false);
      wake();
    }
  });
  root.addEventListener("input", (e) => {
    const slider = e.target as HTMLInputElement;
    if ("load" in slider.dataset) load(slider);
  });
  function off(error: unknown) {
    stage.classList.remove("waiting", "live");
    root.classList.add("still");
    open(exhibits[0]!.id);
    console.info("The cutaway machines are off:", error);
  }

  new ResizeObserver(resize).observe(stage);
  /** The machine or its readings have come into sight or left it. */
  const sighted = () => {
    clock = performance.now();
    if (!used()) override({});
    else if (now.shown) load(panelOf(asked.id).querySelector<HTMLInputElement>("[data-load]")!);
    wake();
  };
  new IntersectionObserver(([e]) => {
    onScreen = e!.isIntersecting;
    if (!onScreen && fade.on && !fresh) settle();
    sighted();
  }).observe(stage);
  const near = new IntersectionObserver((all) => {
    for (const e of all) hands[e.isIntersecting ? "add" : "delete"](e.target);
    sighted();
  });
  for (const e of root.querySelectorAll(".bench-hands")) near.observe(e);
  document.addEventListener("visibilitychange", wake);
  canvas.addEventListener("webglcontextlost", () => off("the graphics card was taken away"));
  try {
    await wanted;
    await show(tabs.find((t) => t.getAttribute("aria-selected") === "true")!.dataset.machine as Name);
    void fill();
    // A computer has the room to keep the other machines ready, and then a click on a tab shows one at once.
    if (!small) for (const { id } of exhibits) {
      await pause(300);
      // One that fails here is built again when its tab is opened.
      await make(id).catch(() => {});
    }
  } catch (error) {
    off(error);
  }
}
